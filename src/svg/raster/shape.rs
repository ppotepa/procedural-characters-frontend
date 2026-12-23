//! Outlines to coverage: flattened lines, strokes as unions of convex pieces, and non-zero filling.

pub type Point = [f64; 2];

/// `x' = a x + c y + e`, `y' = b x + d y + f`, as SVG writes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix(pub [f64; 6]);

impl Matrix {
    pub const IDENTITY: Self = Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    /// The matrix that does `inner` first, then `self`.
    pub fn then(self, inner: Self) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [p, q, r, s, t, u] = inner.0;
        Self([
            a * p + c * q,
            b * p + d * q,
            a * r + c * s,
            b * r + d * s,
            a * t + c * u + e,
            b * t + d * u + f,
        ])
    }

    pub fn apply(self, [x, y]: Point) -> Point {
        let [a, b, c, d, e, f] = self.0;
        [a * x + c * y + e, b * x + d * y + f]
    }

    pub fn inverse(self) -> Option<Self> {
        let [a, b, c, d, e, f] = self.0;
        let det = a * d - b * c;
        (det.abs() > 1e-12).then(|| {
            Self([
                d / det,
                -b / det,
                -c / det,
                a / det,
                (c * f - d * e) / det,
                (b * e - a * f) / det,
            ])
        })
    }

    /// A transform list: translate, scale, rotate, skewX and matrix.
    pub fn parse(text: &str) -> Self {
        let mut out = Self::IDENTITY;
        for call in text.split(')') {
            let Some((name, values)) = call.split_once('(') else {
                continue;
            };
            let v: Vec<f64> = values
                .split([' ', ','])
                .filter_map(|n| n.parse().ok())
                .collect();
            let at = |i: usize, other: f64| v.get(i).copied().unwrap_or(other);
            let step = match name.trim_matches([' ', ',']) {
                "translate" => Self([1.0, 0.0, 0.0, 1.0, at(0, 0.0), at(1, 0.0)]),
                "scale" => Self([at(0, 1.0), 0.0, 0.0, at(1, at(0, 1.0)), 0.0, 0.0]),
                "rotate" => {
                    let (sin, cos) = at(0, 0.0).to_radians().sin_cos();
                    let (x, y) = (at(1, 0.0), at(2, 0.0));
                    Self([
                        cos,
                        sin,
                        -sin,
                        cos,
                        x - cos * x + sin * y,
                        y - sin * x - cos * y,
                    ])
                }
                "skewX" => Self([1.0, 0.0, at(0, 0.0).to_radians().tan(), 1.0, 0.0, 0.0]),
                "matrix" => Self(std::array::from_fn(|i| at(i, 0.0))),
                _ => Self::IDENTITY,
            };
            out = out.then(step);
        }
        out
    }
}

/// One run of a path in the shape's own units.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pub points: Vec<Point>,
    pub closed: bool,
}

/// The box of the points: low corner, then width and height.
pub fn extent(lines: &[Line]) -> Option<[f64; 4]> {
    let mut points = lines.iter().flat_map(|l| &l.points);
    let first = *points.next()?;
    let [low, high] = points.fold([first; 2], |[low, high], p| {
        [
            [low[0].min(p[0]), low[1].min(p[1])],
            [high[0].max(p[0]), high[1].max(p[1])],
        ]
    });
    Some([low[0], low[1], high[0] - low[0], high[1] - low[1]])
}

pub struct Pen<'a> {
    pub width: f64,
    pub round_caps: bool,
    pub round_joins: bool,
    pub dash: &'a [f64],
}

fn circle(center: Point, radius: f64) -> Vec<Point> {
    (0..12)
        .map(|i| {
            let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 12.0).sin_cos();
            [center[0] + radius * cos, center[1] + radius * sin]
        })
        .collect()
}

/// Cut a line into its dashes.
fn dashes(line: &Line, dash: &[f64], out: &mut Vec<Line>) {
    let mut points = line.points.clone();
    if line.closed {
        points.extend(line.points.first());
    }
    let (mut index, mut left) = (0, dash[0]);
    let mut run = vec![points[0]];
    for pair in points.windows(2) {
        let (mut from, to) = (pair[0], pair[1]);
        loop {
            let length = (to[0] - from[0]).hypot(to[1] - from[1]);
            if length <= left {
                left -= length;
                run.push(to);
                break;
            }
            let t = left / length;
            from = [0, 1].map(|k| from[k] + (to[k] - from[k]) * t);
            run.push(from);
            let done = std::mem::replace(&mut run, vec![from]);
            if index % 2 == 0 {
                out.push(Line {
                    points: done,
                    closed: false,
                });
            }
            index += 1;
            left = dash[index % dash.len()];
        }
    }
    if index % 2 == 0 {
        out.push(Line {
            points: run,
            closed: false,
        });
    }
}

/// The convex pieces whose union is the stroke of the lines.
pub fn stroke(lines: &[Line], pen: &Pen) -> Vec<Vec<Point>> {
    let mut cut = Vec::new();
    let lines = if pen.dash.is_empty() || pen.dash.iter().any(|d| *d <= 0.0) {
        lines
    } else {
        for line in lines.iter().filter(|l| !l.points.is_empty()) {
            dashes(line, pen.dash, &mut cut);
        }
        &cut
    };
    let half = pen.width / 2.0;
    let mut out = Vec::new();
    for line in lines {
        let mut points = line.points.clone();
        points.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6);
        if line.closed && points.len() > 1 && points.first() != points.last() {
            points.push(points[0]);
        }
        let sides: Vec<Point> = points
            .windows(2)
            .map(|p| {
                let (x, y) = (p[1][0] - p[0][0], p[1][1] - p[0][1]);
                let length = x.hypot(y);
                [-y / length * half, x / length * half]
            })
            .collect();
        for (p, n) in points.windows(2).zip(&sides) {
            out.push(vec![
                [p[0][0] + n[0], p[0][1] + n[1]],
                [p[1][0] + n[0], p[1][1] + n[1]],
                [p[1][0] - n[0], p[1][1] - n[1]],
                [p[0][0] - n[0], p[0][1] - n[1]],
            ]);
        }
        let mut join = |at: Point, a: Point, b: Point| {
            let dot = (a[0] * b[0] + a[1] * b[1]) / (half * half);
            if dot > 0.9999 {
                return;
            }
            if pen.round_joins && dot < 0.94 {
                out.push(circle(at, half));
                return;
            }
            // The outer side of the turn: a bevel, or a point while it is short enough.
            let turn = a[0] * b[1] - a[1] * b[0];
            let s = if turn > 0.0 { -1.0 } else { 1.0 };
            let mut piece = vec![at, [at[0] + s * a[0], at[1] + s * a[1]]];
            let reach = 1.0 + dot;
            if 2.0 / reach <= 16.0 {
                piece.push([
                    at[0] + s * (a[0] + b[0]) / reach,
                    at[1] + s * (a[1] + b[1]) / reach,
                ]);
            }
            piece.push([at[0] + s * b[0], at[1] + s * b[1]]);
            out.push(piece);
        };
        for (i, pair) in sides.windows(2).enumerate() {
            join(points[i + 1], pair[0], pair[1]);
        }
        let (Some(first), Some(last)) = (sides.first(), sides.last()) else {
            continue;
        };
        if line.closed {
            join(points[0], *last, *first);
        } else if pen.round_caps {
            out.push(circle(points[0], half));
            out.push(circle(points[points.len() - 1], half));
        }
    }
    out
}

/// Turn every piece the same way round, so that overlaps add up and never cancel.
pub fn align(pieces: &mut [Vec<Point>]) {
    for piece in pieces {
        let area: f64 = (0..piece.len())
            .map(|i| {
                let (p, q) = (piece[i], piece[(i + 1) % piece.len()]);
                p[0] * q[1] - p[1] * q[0]
            })
            .sum();
        if area < 0.0 {
            piece.reverse();
        }
    }
}

/// Lines sampled inside every row of pixels.
const ROWS: usize = 8;

/// The pixels a shape may touch, as `[left, top, right, bottom]` with the last two outside.
pub fn reach<'a>(points: impl Iterator<Item = &'a Point>, size: [usize; 2]) -> [usize; 4] {
    let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in points {
        for k in 0..2 {
            low[k] = low[k].min(p[k]);
            high[k] = high[k].max(p[k]);
        }
    }
    let hold = |v: f64, k: usize| v.clamp(0.0, size[k] as f64) as usize;
    [
        hold(low[0].floor(), 0),
        hold(low[1].floor(), 1),
        hold(high[0].ceil(), 0),
        hold(high[1].ceil(), 1),
    ]
}

/// The share of every pixel that the closed polygons cover (non-zero rule).
pub fn cover<'a>(
    polygons: impl Iterator<Item = &'a [Point]>,
    [width, height]: [usize; 2],
) -> Vec<f32> {
    let rows = height * ROWS;
    let mut crossings: Vec<Vec<(f32, i8)>> = vec![Vec::new(); rows];
    for polygon in polygons {
        for i in 0..polygon.len() {
            let (p, q) = (polygon[i], polygon[(i + 1) % polygon.len()]);
            let (top, bottom, way) = if p[1] < q[1] { (p, q, 1) } else { (q, p, -1) };
            let row = |y: f64| (y * ROWS as f64 - 0.5).ceil().clamp(0.0, rows as f64) as usize;
            let slope = (bottom[0] - top[0]) / (bottom[1] - top[1]);
            for (at, line) in crossings
                .iter_mut()
                .enumerate()
                .take(row(bottom[1]))
                .skip(row(top[1]))
            {
                let y = (at as f64 + 0.5) / ROWS as f64;
                line.push(((top[0] + (y - top[1]) * slope) as f32, way));
            }
        }
    }
    let mut out = vec![0.0; width * height];
    let share = 1.0 / ROWS as f32;
    for (at, line) in crossings.iter_mut().enumerate() {
        line.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let pixels = &mut out[at / ROWS * width..][..width];
        let (mut winding, mut start) = (0, 0.0);
        for &(x, way) in line.iter() {
            let before = winding;
            winding += i32::from(way);
            if before == 0 {
                start = x;
            } else if winding == 0 {
                let (from, to) = (start.max(0.0), x.min(width as f32));
                if from < to {
                    let (first, last) = (from as usize, (to.ceil() as usize).min(width));
                    for (i, pixel) in pixels.iter_mut().enumerate().take(last).skip(first) {
                        let i = i as f32;
                        *pixel += (to.min(i + 1.0) - from.max(i)) * share;
                    }
                }
            }
        }
    }
    out
}

#[test]
fn coverage_is_the_area_and_overlaps_do_not_add() {
    let square = |x: f64, y: f64, s: f64| vec![[x, y], [x + s, y], [x + s, y + s], [x, y + s]];
    let two = [square(0.5, 1.0, 2.0), square(1.0, 1.0, 2.0)];
    let c = cover(two.iter().map(Vec::as_slice), [4, 4]);
    assert_eq!(c[4..8], [0.5, 1.0, 1.0, 0.0]);
    assert!((c.iter().sum::<f32>() - 5.0).abs() < 1e-4);
    // a bent stroke of width 2: two arms, the corner filled once
    let line = Line {
        points: vec![[1.0, 1.0], [5.0, 1.0], [5.0, 5.0]],
        closed: false,
    };
    let pen = Pen {
        width: 2.0,
        round_caps: false,
        round_joins: false,
        dash: &[],
    };
    let mut pieces = stroke(&[line], &pen);
    align(&mut pieces);
    let area: f32 = cover(pieces.iter().map(Vec::as_slice), [8, 8]).iter().sum();
    assert!((area - 16.0).abs() < 1e-3, "{area}");
}

#[test]
fn transforms_run_right_to_left_and_invert() {
    let m = Matrix::parse("translate(10 5) rotate(90) scale(2,3)");
    let p = m.apply([1.0, 1.0]);
    assert!((p[0] - 7.0).hypot(p[1] - 7.0) < 1e-9, "{p:?}");
    let back = m.inverse().unwrap().apply(p);
    assert!((back[0] - 1.0).hypot(back[1] - 1.0) < 1e-9);
    let turned = Matrix::parse("rotate(180 4 4)").apply([4.0, 0.0]);
    assert!((turned[0] - 4.0).hypot(turned[1] - 8.0) < 1e-9);
}
