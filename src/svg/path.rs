//! Path data: reading it, its bounding box, its lines, and points along its length.
use super::raster::Line;

#[derive(Clone, Copy, Debug)]
enum Segment {
    Move([f64; 2]),
    Line([f64; 2]),
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    /// Back to the start of the run.
    Close([f64; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Bounds {
    pub fn center(&self) -> [f64; 2] {
        [self.x + self.width / 2.0, self.y + self.height / 2.0]
    }
}

struct Reader<'a> {
    rest: &'a [u8],
}

impl Reader<'_> {
    fn skip(&mut self) {
        while let [b' ' | b',' | b'\n' | b'\r' | b'\t', rest @ ..] = self.rest {
            self.rest = rest;
        }
    }
    fn command(&mut self) -> Option<u8> {
        self.skip();
        let (&c, rest) = self.rest.split_first()?;
        c.is_ascii_alphabetic().then(|| {
            self.rest = rest;
            c
        })
    }
    fn has_number(&mut self) -> bool {
        self.skip();
        matches!(self.rest.first(), Some(b'0'..=b'9' | b'-' | b'+' | b'.'))
    }
    fn flag(&mut self) -> bool {
        self.skip();
        let set = self.rest.first() == Some(&b'1');
        self.rest = self.rest.get(1..).unwrap_or_default();
        set
    }
    fn number(&mut self) -> f64 {
        self.skip();
        let mut end = 0;
        let (mut dot, mut exponent) = (false, false);
        while let Some(&c) = self.rest.get(end) {
            let after_e = end > 0 && matches!(self.rest[end - 1], b'e' | b'E');
            match c {
                b'0'..=b'9' => {}
                b'-' | b'+' if end == 0 || after_e => {}
                b'.' if !dot && !exponent => dot = true,
                b'e' | b'E' if !exponent && end > 0 => exponent = true,
                _ => break,
            }
            end += 1;
        }
        let (text, rest) = self.rest.split_at(end);
        self.rest = if end == 0 { &[] } else { rest };
        std::str::from_utf8(text)
            .ok()
            .and_then(|t| t.parse().ok())
            .unwrap_or(0.0)
    }
}

fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn mirror(p: [f64; 2], about: [f64; 2]) -> [f64; 2] {
    [2.0 * about[0] - p[0], 2.0 * about[1] - p[1]]
}

fn segments(d: &str) -> Vec<Segment> {
    let mut reader = Reader { rest: d.as_bytes() };
    let mut out = Vec::new();
    let (mut at, mut start) = ([0.0; 2], [0.0; 2]);
    let mut cubic_handle = None;
    let mut quad_handle = None;
    while let Some(letter) = reader.command() {
        let relative = letter.is_ascii_lowercase();
        let mut command = letter.to_ascii_uppercase();
        if command == b'Z' {
            out.push(Segment::Close(start));
            at = start;
            (cubic_handle, quad_handle) = (None, None);
            continue;
        }
        while reader.has_number() {
            let origin = if relative { at } else { [0.0; 2] };
            let point = |r: &mut Reader| {
                let x = r.number();
                add(origin, [x, r.number()])
            };
            let (mut next_cubic, mut next_quad) = (None, None);
            match command {
                b'M' => {
                    at = point(&mut reader);
                    start = at;
                    out.push(Segment::Move(at));
                    command = b'L';
                }
                b'L' | b'H' | b'V' => {
                    at = match command {
                        b'H' => [origin[0] + reader.number(), at[1]],
                        b'V' => [at[0], origin[1] + reader.number()],
                        _ => point(&mut reader),
                    };
                    out.push(Segment::Line(at));
                }
                b'C' | b'S' => {
                    let a = if command == b'C' {
                        point(&mut reader)
                    } else {
                        cubic_handle.map_or(at, |h| mirror(h, at))
                    };
                    let b = point(&mut reader);
                    at = point(&mut reader);
                    next_cubic = Some(b);
                    out.push(Segment::Cubic(a, b, at));
                }
                b'Q' | b'T' => {
                    let q = if command == b'Q' {
                        point(&mut reader)
                    } else {
                        quad_handle.map_or(at, |h| mirror(h, at))
                    };
                    let end = point(&mut reader);
                    let toward = |p: [f64; 2]| [0, 1].map(|i| p[i] + (q[i] - p[i]) * 2.0 / 3.0);
                    out.push(Segment::Cubic(toward(at), toward(end), end));
                    at = end;
                    next_quad = Some(q);
                }
                b'A' => {
                    let radii = [reader.number(), reader.number()];
                    let angle = reader.number();
                    let (large, sweep) = (reader.flag(), reader.flag());
                    let end = point(&mut reader);
                    arc(&mut out, at, radii, angle, large, sweep, end);
                    at = end;
                }
                _ => return out,
            }
            (cubic_handle, quad_handle) = (next_cubic, next_quad);
        }
    }
    out
}

/// An elliptical arc as short chords: precise enough for boxes and lengths.
fn arc(
    out: &mut Vec<Segment>,
    from: [f64; 2],
    [rx, ry]: [f64; 2],
    degrees: f64,
    large: bool,
    sweep: bool,
    to: [f64; 2],
) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || from == to {
        out.push(Segment::Line(to));
        return;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half = [(from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0];
    let p = [
        cos * half[0] + sin * half[1],
        -sin * half[0] + cos * half[1],
    ];
    let grow = (p[0] / rx).powi(2) + (p[1] / ry).powi(2);
    if grow > 1.0 {
        rx *= grow.sqrt();
        ry *= grow.sqrt();
    }
    let below = (rx * p[1]).powi(2) + (ry * p[0]).powi(2);
    let size = (((rx * ry).powi(2) - below) / below).max(0.0).sqrt();
    let size = if large == sweep { -size } else { size };
    let c = [size * rx * p[1] / ry, -size * ry * p[0] / rx];
    let angle = |sign: f64| ((sign * p[1] - c[1]) / ry).atan2((sign * p[0] - c[0]) / rx);
    let begin = angle(1.0);
    let mut turn = angle(-1.0) - begin;
    if sweep && turn < 0.0 {
        turn += std::f64::consts::TAU;
    } else if !sweep && turn > 0.0 {
        turn -= std::f64::consts::TAU;
    }
    for i in 1..=48 {
        let (s, k) = (begin + turn * f64::from(i) / 48.0).sin_cos();
        let (x, y) = (rx * k + c[0], ry * s + c[1]);
        out.push(Segment::Line([
            cos * x - sin * y + (from[0] + to[0]) / 2.0,
            sin * x + cos * y + (from[1] + to[1]) / 2.0,
        ]));
    }
}

fn cubic(p: [f64; 4], t: f64) -> f64 {
    let s = 1.0 - t;
    s * s * s * p[0] + 3.0 * s * s * t * p[1] + 3.0 * s * t * t * p[2] + t * t * t * p[3]
}

/// Where a cubic turns back along one axis.
fn turns(p: [f64; 4]) -> [Option<f64>; 2] {
    let a = -p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3];
    let b = 2.0 * (p[0] - 2.0 * p[1] + p[2]);
    let c = p[1] - p[0];
    let inside = |t: f64| (t > 0.0 && t < 1.0).then_some(t);
    if a.abs() < 1e-12 {
        return [if b == 0.0 { None } else { inside(-c / b) }, None];
    }
    let root = (b * b - 4.0 * a * c).sqrt();
    if root.is_nan() {
        return [None, None];
    }
    [
        inside((-b + root) / (2.0 * a)),
        inside((-b - root) / (2.0 * a)),
    ]
}

/// The runs of a path with its curves as chords, short enough for a picture with `scale` pixels to a unit.
pub(super) fn lines(d: &str, scale: f64) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut at = [0.0; 2];
    for segment in segments(d) {
        if let Segment::Move(p) = segment {
            out.push(Line {
                points: vec![p],
                closed: false,
            });
            at = p;
            continue;
        }
        // Drawing on after a close starts a new run where the last one began.
        if out.last().is_none_or(|l| l.closed) {
            out.push(Line {
                points: vec![at],
                closed: false,
            });
        }
        let run = out.last_mut().expect("a run was just made");
        match segment {
            Segment::Move(p) | Segment::Line(p) => {
                run.points.push(p);
                at = p;
            }
            Segment::Cubic(a, b, end) => {
                let polygon = [at, a, b, end];
                let length: f64 = polygon
                    .windows(2)
                    .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
                    .sum();
                let steps = ((length * scale).sqrt() * 1.7).ceil().clamp(2.0, 32.0) as u32;
                for i in 1..=steps {
                    let t = f64::from(i) / f64::from(steps);
                    run.points
                        .push([0, 1].map(|k| cubic([at[k], a[k], b[k], end[k]], t)));
                }
                at = end;
            }
            Segment::Close(p) => {
                run.closed = true;
                at = p;
            }
        }
    }
    out
}

/// The box around the fill of one or more paths, without their strokes. None when there is nothing in them.
pub fn bounds<'a>(paths: impl IntoIterator<Item = &'a str>) -> Option<Bounds> {
    let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut cover = |axis: usize, value: f64| {
        low[axis] = low[axis].min(value);
        high[axis] = high[axis].max(value);
    };
    for d in paths {
        let mut at = [0.0; 2];
        for segment in segments(d) {
            let end = match segment {
                Segment::Move(p) | Segment::Line(p) | Segment::Close(p) => p,
                Segment::Cubic(a, b, end) => {
                    for axis in 0..2 {
                        let p = [at[axis], a[axis], b[axis], end[axis]];
                        for t in turns(p).into_iter().flatten() {
                            cover(axis, cubic(p, t));
                        }
                    }
                    end
                }
            };
            cover(0, end[0]);
            cover(1, end[1]);
            at = end;
        }
    }
    (low[0] <= high[0]).then(|| Bounds {
        x: low[0],
        y: low[1],
        width: high[0] - low[0],
        height: high[1] - low[1],
    })
}

/// `count` points at equal steps along a path, from its start; the end of the path is not repeated.
pub fn points_along(d: &str, count: usize) -> Vec<[f64; 2]> {
    // chords with the length walked so far; a move adds none
    let mut walked: Vec<([f64; 2], f64)> = Vec::new();
    let (mut at, mut length) = ([0.0; 2], 0.0);
    for segment in segments(d) {
        let mut step = |p: [f64; 2], drawn: bool| {
            if drawn {
                length += (p[0] - at[0]).hypot(p[1] - at[1]);
            }
            walked.push((p, length));
            at = p;
        };
        match segment {
            Segment::Move(p) => step(p, false),
            Segment::Line(p) | Segment::Close(p) => step(p, true),
            Segment::Cubic(a, b, end) => {
                let from = walked.last().map_or([0.0; 2], |w| w.0);
                for i in 1..=64 {
                    let t = f64::from(i) / 64.0;
                    let p = [0, 1].map(|k| cubic([from[k], a[k], b[k], end[k]], t));
                    length += (p[0] - at[0]).hypot(p[1] - at[1]);
                    walked.push((p, length));
                    at = p;
                }
            }
        }
    }
    if walked.is_empty() {
        return Vec::new();
    }
    let mut next = 0;
    (0..count)
        .map(|i| {
            let goal = length * i as f64 / count as f64;
            while next + 1 < walked.len() && walked[next].1 < goal {
                next += 1;
            }
            let (end, reached) = walked[next];
            let (from, before) = walked[next.saturating_sub(1)];
            let span = reached - before;
            let t = if span > 0.0 {
                (goal - before) / span
            } else {
                1.0
            };
            [0, 1].map(|k| from[k] + (end[k] - from[k]) * t)
        })
        .collect()
}

#[test]
fn boxes_and_points_follow_the_curve() {
    let b = bounds(["M0 0h10v-5a5 5 0 0 1 10 0q5 10 10 0z"]).unwrap();
    assert!(
        (b.y + 10.0).abs() < 0.02 && (b.width - 30.0).abs() < 1e-9,
        "{b:?}"
    );
    assert!((b.height - 10.0).abs() < 0.02, "{b:?}");
    let square = points_along("M0 0H10V10H0Z", 8);
    let expected = [
        [0.0, 0.0],
        [5.0, 0.0],
        [10.0, 0.0],
        [10.0, 5.0],
        [10.0, 10.0],
        [5.0, 10.0],
        [0.0, 10.0],
        [0.0, 5.0],
    ];
    for (p, q) in square.iter().zip(expected) {
        assert!((p[0] - q[0]).hypot(p[1] - q[1]) < 1e-9, "{square:?}");
    }
    assert!(bounds([""]).is_none());
}
