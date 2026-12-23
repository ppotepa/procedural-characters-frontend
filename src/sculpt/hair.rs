//! The hair: a shell over the scalp plus swept strands, in the order of the seeded draws.
use super::hats::hair_cuff;
use super::head::Head;
use super::mesh::{bump, cross, direction, mix, smooth, Mesh};
use crate::character::{random_source, Cut, Gender, Hat, Person};
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// The shape of one strand.
struct Lock {
    width: f64,
    depth: f64,
    weight: f64,
    phase: f64,
    rows: usize,
    cols: usize,
}

/// Sample a centreline once, transporting the cross section along the guide. The first ring collapses to a
/// scalp point. The fourth coordinate is a static influence for later motion, never an offset to the rest.
fn strand(mesh: &mut Mesh, lock: Lock, guide: impl Fn(f64) -> [f64; 3]) {
    let rows = lock.rows;
    let path: Vec<[f64; 3]> = (0..=rows).map(|i| guide(i as f64 / rows as f64)).collect();
    let mut axis: Option<[f64; 3]> = None;
    let rings: Vec<_> = (0..=rows)
        .map(|i| {
            let p = path[i];
            let a = path[i.saturating_sub(1)];
            let b = path[(i + 1).min(rows)];
            let along = direction([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
            let previous = axis.unwrap_or_else(|| {
                let normal = direction([p[0] - 200.0, (p[1] - 217.0).min(0.0), p[2] + 10.0]);
                let parallel: f64 = (0..3).map(|k| normal[k] * along[k]).sum();
                if parallel.abs() <= 0.96 {
                    normal
                } else if along[1].abs() < 0.9 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                }
            });
            let across = direction(cross(along, previous));
            let normal = cross(across, along);
            axis = Some(normal);
            (p, across, normal)
        })
        .collect();
    mesh.grid_flex(material::HAIR, lock.cols, rows, |u, t| {
        let (p, across, normal) = rings[(t * rows as f64).round() as usize];
        let angle = TAU * u;
        let taper = smooth(t / 0.23) * (1.0 - smooth((t - 0.58) / 0.42)).powf(0.45);
        let size = taper * (1.0 + 0.07 * (4.0 * angle + lock.phase + 4.0 * t).cos());
        let a = size * lock.width * angle.cos();
        let b = size * lock.depth * angle.sin();
        let [x, y, z] = std::array::from_fn(|k| p[k] + a * across[k] + b * normal[k]);
        [x, y, z, lock.weight * smooth((t - 0.35) / 0.65)]
    });
}

/// The choices of one head of hair, shared by the shell and the roots of every strand.
struct Scalp<'a> {
    head: &'a Head,
    cut: Cut,
    hat: Option<Hat>,
    start: f64,
    clear: f64,
    phase: f64,
    sign: f64,
    part: f64,
    lift: f64,
    front_y: f64,
    temple: f64,
    offset: f64,
}

impl Scalp<'_> {
    fn tied(&self) -> bool {
        self.cut.is_tied()
    }

    fn edge(&self, a: f64) -> f64 {
        let f = a.cos();
        let side = a.sin();
        let angle = f.clamp(-1.0, 1.0).acos();
        let shape = self.front_y
            + side * self.offset
            + 87.0 * smooth((0.73 - f) / 0.68)
            + 98.0 * smooth(-f / 0.91);
        let temples = -self.temple * bump(angle - 0.82, 0.29) + 15.0 * bump(angle - 1.24, 0.14);
        let fringe = 6.0 * (a * 4.0 + self.phase).sin()
            + 3.0 * (a * 11.0 - self.phase).cos()
            + 2.0 * (a * 31.0 + self.phase).sin();
        let notch = if self.tied() || self.cut == Cut::Buzz {
            4.0
        } else {
            -6.0
        };
        (self.start + 1.0).max(shape + temples + fringe + notch * bump(a - self.part, 0.17))
    }

    /// The polar angle runs from the front (+Z) through the temple to the nape. Rest roots use exactly the
    /// same sampled face and occiput as the skull.
    fn root(&self, a: f64, y: f64) -> [f64; 3] {
        let row = self.head.profile(y);
        let c = a.cos();
        let x = row.center + a.sin() * row.width;
        let z = if c > 0.0 {
            self.head.depth(x, y)
        } else {
            row.side + (row.side - row.back) * c
        };
        [x, y, z]
    }

    fn shell(&self, a: f64, v: f64, amount: f64, extra: f64) -> [f64; 3] {
        let buzz = self.cut == Cut::Buzz;
        let curls = self.cut == Cut::Curls;
        let y = mix(self.start, self.edge(a), v * v);
        let [x, _, z] = self.root(a, y);
        let s = a.sin();
        let c = a.cos();
        let t = (v * PI / 2.0).sin();
        let swirl = a * 15.0 + 3.0 * (v * 3.0 + self.phase).sin() + v * self.sign * 2.0;
        let wave = 1.9 * swirl.sin()
            + 1.4 * (a * 31.0 + swirl * 0.6 + v * 5.0).cos()
            + 0.78 * (a * 62.0 + 6.0 * v).sin();
        let curl = 6.0 * (13.0 * a + v * 15.0).sin()
            + 4.0 * (18.0 * a - v * 21.0).cos()
            + 3.0 * (27.0 * a + v * 11.0).cos();
        let grain = if buzz {
            0.48 * (68.0 * a + v * 42.0).sin() + 0.45 * (50.0 * a - 19.0 * v).sin()
        } else {
            0.0
        };
        let flow =
            1.0 + 0.22 * c + 0.12 * s * self.phase.sin() + 0.12 * (3.0 * a + self.phase).cos();
        let parting = if buzz || curls || self.tied() {
            0.0
        } else {
            self.lift * 0.59 * bump(a - self.part - 0.1 * (v * 4.0).sin(), 0.072) * smooth(c)
        };
        let edge = if buzz { 0.81 } else { 0.91 };
        let width = if buzz { 0.19 } else { 0.09 };
        let taper = 1.0 - smooth((v - edge) / width);
        let rise = if let Some(hat) = self.hat {
            let band = if hat == Hat::Beret {
                210.0 + 15.0 * c.max(0.0) + 6.0 * s
            } else {
                self.start
            };
            4.0 * smooth((y - band) / (self.clear - self.start).max(14.0))
        } else {
            let texture = if curls {
                curl
            } else {
                wave * if buzz { 0.23 } else { 1.0 }
            };
            self.lift * mix(1.0, flow, t) + t * (texture + grain - parting)
        };
        let h = (rise * taper - 0.38 * (1.0 - taper)) * amount + extra;
        let outward = if self.hat.is_some() { 1.0 } else { t };
        let up = if self.hat.is_some() {
            0.0
        } else {
            h * (v * PI / 2.0).cos()
        };
        [x + s * h * outward, y - up, z + c * h * outward]
    }
}

/// Root rows sit just inside each brim or cuff; longer lengths emerge only below the overhang. No dome or
/// raised parting is made inside hats.
pub(super) fn add_hair(mesh: &mut Mesh, head: &Head, person: &Person, under_hat: bool) {
    let mut random = random_source(&format!("hair3d/{}", person.identity.phase));
    let mut rand = move || random.next();
    let cut = person.cut;
    let (curls, buzz) = (cut == Cut::Curls, cut == Cut::Buzz);
    let tied = cut.is_tied();
    let hanging = matches!(cut, Cut::Bob | Cut::Long | Cut::Waves);
    let hat = under_hat.then(|| person.hat.unwrap_or(Hat::Cap));
    let start = hat.map_or(95.0, hair_cuff);
    let clear = match hat {
        Some(Hat::Bucket) => 253.0,
        Some(_) => start + 20.0,
        None => 95.0,
    };
    // The phase and the parting side are the person's own, but their draws keep their places.
    let _ = (rand(), rand());
    let (phase, sign) = (person.hair_phase, person.part_side);
    let part = sign * (if cut == Cut::SidePart { 0.45 } else { 0.06 } + rand() * 0.41);
    let lift = (0.78 + rand() * 0.43)
        * match cut {
            Cut::Buzz => 4.0,
            Cut::Curls => 26.0,
            Cut::Pixie => 17.0,
            Cut::Crop => 12.0,
            Cut::SidePart => 23.0,
            Cut::Waves => 21.0,
            Cut::Bob => 19.0,
            Cut::Long => 16.0,
            Cut::Bun => 11.0,
            Cut::Ponytail | Cut::Braid | Cut::TwinBraids => 12.0,
            // `stand_in` lets none of the others come here.
            _ => 12.0,
        };
    let front_y = if tied {
        200.0
    } else if buzz {
        216.0
    } else if curls {
        213.0
    } else {
        207.0
    } + rand() * 22.0
        - 11.0;
    let temple = 9.0 + rand() * 19.0;
    let offset = rand() * 12.0 - 6.0;
    let scalp = Scalp {
        head,
        cut,
        hat,
        start,
        clear,
        phase,
        sign,
        part,
        lift,
        front_y,
        temple,
        offset,
    };
    mesh.grid(material::HAIR, if buzz { 192 } else { 160 }, 52, |u, v| {
        scalp.shell(TAU * (u - 0.5), v, 1.0, 0.0)
    });

    // Baby hairs and short temple hairs interrupt the hairline, including on close cuts. Their short tips
    // stay fixed under a hat.
    let fine = if buzz { 118 } else { 51 };
    for i in 0..fine {
        let a = (f64::from(i) + rand()) / f64::from(fine) * 2.96 - 1.48;
        if hat.is_some() && scalp.edge(a) < clear + 3.0 {
            continue;
        }
        let width = if buzz {
            0.9 + rand() * 1.7
        } else {
            1.05 + rand() * 2.2
        };
        let offset =
            if a > part { 1.0 } else { -1.0 } * (0.04 + rand() * if buzz { 0.05 } else { 0.18 });
        let length = if buzz { 3.0 } else { 4.0 } + rand() * if buzz { 6.0 } else { 11.0 };
        let arc = rand() * TAU;
        let lock = Lock {
            width,
            depth: width * 0.55,
            weight: if hat.is_some() || buzz { 0.0 } else { 0.08 },
            phase: arc,
            rows: 8,
            cols: 6,
        };
        strand(mesh, lock, |t| {
            let az = a + offset * t;
            let mut p = scalp.shell(
                az,
                0.85 + 0.15 * t,
                smooth(t * 3.0),
                t * if buzz { 1.7 } else { 4.0 },
            );
            p[1] += length * t * t;
            p
        });
    }
    if buzz {
        return;
    }

    if curls && hat.is_none() {
        add_curls(mesh, &scalp, &mut rand);
    } else if hat.is_none() && !tied {
        add_sweeps(mesh, &scalp, &mut rand);
    }
    if hanging {
        add_hanging(mesh, &scalp, person.gender, &mut rand);
    }
    if tied && hat.is_none() {
        add_bands(mesh, &scalp, &mut rand);
    }
    if cut == Cut::Bun && hat.is_none() {
        add_bun(mesh, &scalp, &mut rand);
    }
    if cut == Cut::Ponytail {
        add_ponytail(mesh, &scalp, &mut rand);
    }
    if matches!(cut, Cut::Braid | Cut::TwinBraids) {
        add_plait(mesh, &scalp, sign);
    }
    if cut == Cut::TwinBraids {
        add_plait(mesh, &scalp, -sign);
    }
}

/// Spirals in the tangent plane of the skull; the distal arc folds inward again to keep a soft scalloped
/// outline instead of spikes.
fn add_curls(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let count = 78 + (rand() * 16.0).floor() as u32;
    for i in 0..count {
        let a = f64::from(i) * 2.39996323 + rand() * 0.3;
        let centre = 0.23 + 0.69 * ((f64::from(i) + 0.5) / f64::from(count)).sqrt();
        let radius = 9.0 + rand() * 11.0;
        let turns = (0.68 + rand() * 0.61) * TAU;
        let phase = rand() * TAU;
        let way = if rand() < 0.25 { -1.0 } else { 1.0 };
        let size = 5.8 + rand() * 6.1;
        let thickness = 8.0 + rand() * 12.0;
        let lock = Lock {
            width: size,
            depth: size * 0.86,
            weight: 0.11,
            phase,
            rows: 21,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let angle = phase + t * turns * way;
            let az = a + angle.cos() * radius / (45.0 + 90.0 * centre);
            let v = centre + angle.sin() * radius / (2.0 * centre * (scalp.edge(az) - 95.0));
            let growth = smooth(t * 3.4);
            let h = thickness * (PI * t).sin() * growth;
            scalp.shell(az, v.clamp(0.09, 1.0), growth, h)
        });
    }
}

/// Broad sweeps; the lighter side of the part has a different length.
fn add_sweeps(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let crop = scalp.cut == Cut::Crop;
    let pixie = scalp.cut == Cut::Pixie;
    let phase = scalp.phase;
    for s in [-1.0, 1.0] {
        let across = s == -scalp.sign;
        let n = if across { 19 } else { 12 };
        for j in 0..n {
            let d = (f64::from(j) + 0.75 * rand()) / f64::from(n);
            let root = scalp.part + 0.035 * s + 0.09 * (phase + 2.0 * d).sin();
            let sweep = if crop {
                0.55
            } else if pixie {
                1.25
            } else if across {
                1.92
            } else {
                1.13
            } * (0.65 + 0.53 * rand());
            let from = 0.21 + 0.57 * d;
            let to = 0.58 + 0.39 * d + 0.07 * rand();
            let height = if crop {
                9.0
            } else if pixie {
                15.0
            } else {
                19.0
            } * (0.56 + 0.66 * rand());
            let width = 7.0 + rand() * 11.0;
            let bend = rand() * TAU;
            let lock = Lock {
                width,
                depth: width * 0.54,
                weight: if crop { 0.11 } else { 0.18 },
                phase: bend,
                rows: 19,
                cols: 10,
            };
            strand(mesh, lock, |t| {
                let a = root + s * sweep * t + 0.045 * (bend + 7.0 * t).sin();
                let f = (PI * t).sin();
                let stray = if pixie {
                    0.13 * d
                } else if crop {
                    0.06
                } else {
                    -0.04
                };
                let v = mix(from, to, t) + f * stray + 0.024 * (bend + 5.0 * t).sin();
                scalp.shell(a, v.min(1.0), smooth(t * 4.0), f * height)
            });
        }
    }
}

/// Overlapping bundles around the occiput. A common wave field connects neighbouring locks, while each
/// layer has its own hemline.
fn add_hanging(mesh: &mut Mesh, scalp: &Scalp, gender: Gender, rand: &mut impl FnMut() -> f64) {
    let bob = scalp.cut == Cut::Bob;
    let waves = scalp.cut == Cut::Waves;
    let (hat, clear, phase) = (scalp.hat.is_some(), scalp.clear, scalp.phase);
    let bottom = if bob {
        458.0
    } else if waves {
        if gender == Gender::Male {
            384.0
        } else {
            484.0
        }
    } else {
        532.0
    } + rand() * 36.0
        - 18.0;
    let slope = rand() * 44.0 - 22.0;
    let width = rand() * 12.0 + 9.0;
    let fringe = 1.04 + rand() * 0.16;
    let count = 51;
    for i in 0..count {
        let fraction = (f64::from(i) + 0.65 * rand()) / f64::from(count);
        let a = mix(fringe, TAU - fringe, fraction);
        let side = a.sin();
        let depth = if i % 3 == 0 { 1.0 } else { 0.45 * rand() };
        let around = rand() * 0.15 - 0.075;
        let sway = rand() * 0.6 + phase;
        let start_y = if hat {
            scalp.start + 4.0
        } else {
            149.0 + rand() * 65.0
        };
        let fall = bottom + slope * side + rand() * if bob { 22.0 } else { 47.0 }
            - 17.0
            - if bob { 23.0 } else { 38.0 } * depth
            + (a * 4.0 + phase).cos() * if bob { 11.0 } else { 18.0 };
        // Shorten the side layers above the shoulder; keep extra length behind the collar.
        let end_y = fall.min(528.0 + 39.0 * smooth(-a.cos()) + 0.23 * (fall - bottom));
        let thickness = rand() * 7.0 + 10.0;
        let reach = if i % 3 == 0 { 0.73 } else { 0.97 } * if bob { 0.66 } else { 1.0 };
        let root = scalp.root(a, start_y);
        let radius = scalp.head.profile(268.0).width;
        let lock = Lock {
            width: thickness,
            depth: thickness * 0.86,
            weight: reach,
            phase: sway,
            rows: 24,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            if t == 0.0 {
                return root;
            }
            let y = mix(start_y, end_y, t);
            let turn = a
                + around * t
                + 0.066 * (phase + a * 4.0 + 5.0 * t).sin() * smooth((t - 0.52) / 0.48);
            let sn = turn.sin();
            let cs = turn.cos();
            let arc = (t * PI).sin();
            let wave = if waves {
                14.0 * (10.0 * t + sway + a * 3.0).sin()
            } else {
                5.0 * (6.0 * t + sway + 4.0 * a).sin()
            };
            let curl = if bob {
                -18.0
            } else {
                14.0 * (phase + a * 6.0 + around * 15.0).sin()
            } * smooth((t - 0.7) / 0.3);
            let outward = width + 20.0 * depth + 10.0 * arc + wave + curl;
            let x = 200.0 + sn * (radius + outward);
            let z = -10.0
                + cs * (153.0 + outward * 0.9)
                + if waves { 10.0 } else { 4.0 } * (7.0 * t + sway).sin()
                - 13.0 * t;
            let h = if hat {
                smooth((y - clear) / 40.0)
            } else {
                smooth(t / 0.36)
            };
            if h >= 1.0 {
                return [x, y, z];
            }
            let [sx, _, sz] = scalp.root(turn, y);
            [mix(sx, x, h), y, mix(sz, z, h)]
        });
    }
    // Looser temple wisps near the ears taper in front of the side mass.
    for side in [-1.0, 1.0] {
        for _ in 0..6 {
            let a = side * (0.98 + rand() * 0.23);
            let y0 = if hat {
                clear + 3.0
            } else {
                181.0 + rand() * 34.0
            };
            let root = scalp.root(a, y0);
            let wave = rand() * TAU;
            let end_y = bottom - (26.0 + rand() * 65.0);
            let tip = rand() * 23.0;
            let lock = Lock {
                width: 3.0 + rand() * 4.0,
                depth: 3.0,
                weight: 0.83,
                phase: wave,
                rows: 17,
                cols: 7,
            };
            strand(mesh, lock, |t| {
                let arc = (t * PI).sin();
                [
                    root[0] + side * (33.0 * arc + tip * t + 6.0 * (t * 7.0 + wave).sin() * arc),
                    mix(y0, end_y, t),
                    root[2] + 9.0 * arc + 10.0 * (wave + t * 5.0).sin() * t,
                ]
            });
        }
    }
}

/// Brushed bands run upward from the hairline to the gathering point.
fn add_bands(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    for i in 0..29 {
        let a = TAU * ((f64::from(i) + rand() * 0.4) / 29.0 - 0.5);
        let turn = a.signum() * (0.34 + rand() * 0.42);
        let lock = Lock {
            width: 6.0 + rand() * 10.0,
            depth: 4.0,
            weight: 0.0,
            phase: a,
            rows: 16,
            cols: 8,
        };
        strand(mesh, lock, |t| {
            scalp.shell(
                a + t * turn,
                0.97 - t * 0.75,
                smooth(t * 5.0),
                (t * PI).sin() * 4.0,
            )
        });
    }
}

/// Coils emerge at the crown and wrap a raised, asymmetric knot.
fn add_bun(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let cx = 200.0 + scalp.sign * (17.0 + rand() * 27.0);
    let cy = 90.0 + rand() * 17.0;
    let r = 48.0 + rand() * 13.0;
    for i in 0..19 {
        let a = TAU * f64::from(i) / 19.0;
        let root = scalp.root(PI + 0.33 * a.sin(), 119.0 + 9.0 * a.cos());
        let radius = r * (0.81 + 0.22 * rand());
        let lock = Lock {
            width: 13.0,
            depth: 11.0,
            weight: 0.0,
            phase: a,
            rows: 20,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let angle = a + 1.86 * t;
            let phi = t * PI;
            let arc = radius * phi.sin();
            let h = smooth(t / 0.36);
            [
                mix(root[0], cx + arc * angle.cos(), h),
                mix(root[1], cy + radius * 0.84 * phi.cos(), h),
                mix(root[2], -91.0 + arc * 0.83 * angle.sin(), h),
            ]
        });
    }
}

/// Three locks cross over one another down a line from the nape, round the neck and on to the chest.
fn add_plait(mesh: &mut Mesh, scalp: &Scalp, side: f64) {
    let start = scalp.root(PI - side * 0.75, 318.0);
    let turns = 2.6;
    // Down behind the ear, forward over the shoulder, then on the chest.
    let line = [
        start,
        [200.0 + side * 150.0, 440.0, -10.0],
        [200.0 + side * 200.0, 490.0, 235.0],
        [200.0 + side * 116.0, 670.0, 238.0],
    ];
    let centre = |t: f64| -> [f64; 3] {
        let s = 1.0 - t;
        let weight = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        std::array::from_fn(|k| line.iter().zip(weight).map(|(p, w)| p[k] * w).sum())
    };
    for i in 0..3 {
        let phase = TAU * f64::from(i) / 3.0;
        let lock = Lock {
            width: 23.0,
            depth: 19.0,
            weight: 0.35,
            phase,
            rows: 64,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let angle = TAU * turns * t + phase;
            let [x, y, z] = centre(t);
            // A figure of eight across the line: the lock that crosses in front goes over the other two.
            let open = smooth(t / 0.12);
            [
                x + 22.0 * open * angle.sin(),
                y,
                z + 13.0 * open * (2.0 * angle).sin(),
            ]
        });
    }
}

fn add_ponytail(mesh: &mut Mesh, scalp: &Scalp, rand: &mut impl FnMut() -> f64) {
    let hat = scalp.hat.is_some();
    let y0 = if hat {
        scalp.clear + 8.0
    } else {
        210.0 + rand() * 48.0
    };
    let tie = scalp.sign * (93.0 + rand() * 50.0);
    // Long enough to come round the neck and lie on the shoulder, as on the vector portrait.
    let length = 262.0 + rand() * 57.0;
    for _ in 0..19 {
        let phase = rand() * TAU;
        let width = 10.0 + rand() * 11.0;
        let root = scalp.root(PI + 0.12 * phase.sin(), y0 + 8.0 * phase.cos());
        let drop = length + rand() * 63.0 - 30.0;
        let curl = rand() * 30.0;
        let lock = Lock {
            width,
            depth: width * 0.82,
            weight: 1.0,
            phase,
            rows: 23,
            cols: 10,
        };
        strand(mesh, lock, |t| {
            let arc = (PI * t).sin();
            let radius = (32.0 + curl * 0.42) * smooth(t / 0.38);
            [
                root[0] + tie * (1.8 * t - 0.8 * t * t) + radius * (phase + 2.0 * t).cos(),
                root[1] + drop * t - if hat { 0.0 } else { 54.0 } * arc,
                root[2] - 55.0 * arc + radius * (phase + 2.0 * t).sin() + 150.0 * t * t,
            ]
        });
    }
}
