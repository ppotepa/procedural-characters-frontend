//! What is in a hand. A tool lies along the skeleton's tool; the work says where its striking end is.
use super::build::Build;
use super::cloth::{capped, tube, Curved, Tube};
use super::coat::material;
use super::math::{add, cross, dot, len, mix, mul, noise, step, sub, unit, ROUND, V3};
use super::scene::{Hit, Scene, Sheet, Stuff};
use super::work::Tool;

/// Where the striking end of a tool lies along it and to the side, for a tool of the usual size.
pub fn reach_of(tool: Tool) -> Option<[f64; 2]> {
    match tool {
        Tool::Hammer => Some([0.15, 0.036]),
        Tool::Hoe => Some([0.44, 0.068]),
        Tool::Axe => Some([0.3, 0.052]),
        Tool::Saw => Some([0.2, 0.038]),
        Tool::Needle => Some([0.05, 0.0]),
        Tool::Sword | Tool::Knife | Tool::Spear | Tool::Bow | Tool::Dough | Tool::Load => None,
    }
}

/// A tool in the hand: the wrist, the way it lies and across it, its size and its materials.
struct Held {
    d: V3,
    t: V3,
    x: V3,
    y: V3,
    /// The side a tool strikes with, fixed to the figure so that it looks the same from every side.
    face: V3,
    across: V3,
    size: f64,
    a: f64,
    f: f64,
    butt: Option<f64>,
    wood: usize,
    steel: usize,
    iron: usize,
    wrap: usize,
    gold: usize,
}

impl Held {
    fn new(scene: &mut Scene, b: &Build, t: V3, d: V3, tool: Option<Tool>) -> Self {
        let work = b.pose.work.as_deref();
        let size = work
            .and_then(|w| w.tool_s)
            .filter(|s| *s != 0.0)
            .unwrap_or(1.0);
        let x = unit(cross(t, [0.2, 0.3, 1.0]));
        let c = &b.colors;
        let grain =
            |u: f64, v: f64, hit: &mut Hit| hit.light += (noise(u * 0.06, v * 3.0) - 0.5) * 0.3;
        let wood = material(scene, c.wood, Stuff::Cloth, 1.0, Some(Box::new(grain)));
        let shine =
            |u: f64, v: f64, hit: &mut Hit| hit.light += (noise(u * 0.05, v * 20.0) - 0.5) * 0.08;
        let steel = material(scene, c.steel, Stuff::Metal, 1.0, Some(Box::new(shine)));
        let iron = material(scene, [0x4e, 0x50, 0x5c], Stuff::Metal, 1.0, None);
        let turns = |u: f64, v: f64, hit: &mut Hit| {
            hit.light += if (v * 7.0 + u / 360.0) % 1.0 < 0.3 {
                -0.2
            } else {
                0.05
            };
        };
        let wrap = material(scene, c.leather, Stuff::Leather, 1.0, Some(Box::new(turns)));
        let gold = material(scene, c.metal, Stuff::Metal, 1.0, None);
        let face = unit(cross(b.put([1.0, 0.0, 0.0]), t));
        let usual = tool
            .and_then(reach_of)
            .map_or([0.0; 2], |r| r.map(|x| x * size));
        Self {
            d,
            t,
            x,
            y: cross(t, x),
            face,
            across: cross(t, face),
            size,
            a: work
                .and_then(|w| w.tool_a)
                .filter(|a| *a != 0.0)
                .unwrap_or(usual[0]),
            f: work.and_then(|w| w.tool_f).unwrap_or(usual[1]),
            butt: work.and_then(|w| w.tool_butt),
            wood,
            steel,
            iron,
            wrap,
            gold,
        }
    }

    fn at(&self, k: f64) -> V3 {
        add(self.d, mul(self.t, k))
    }

    fn straight(&self, a: f64, b: f64) -> impl Fn(f64) -> [V3; 2] + '_ {
        move |v| [self.at(mix(a, b, v)), self.t]
    }

    fn haft(&self, scene: &mut Scene, [a0, a1]: [f64; 2], r: f64) {
        let make = Tube::new(12.0, 8.0, self.x);
        let way = self.straight(a0, a1);
        tube(scene, "grip", self.wood, &way, &make, |v, _| {
            r * self.size * (1.0 + 0.1 * (v * 9.0).cos()) * capped(v, 0.03, 0.03)
        });
    }

    /// The head of a tool: a block at `c` as long as `along` on the tool and `thin` across.
    #[allow(clippy::too_many_arguments)]
    fn head(
        &self,
        scene: &mut Scene,
        name: &str,
        mat: usize,
        c: V3,
        along: f64,
        [out, side]: [f64; 2],
        power: f64,
    ) {
        let frame = [self.t, self.face, unit(cross(self.t, self.face))];
        scene.ball(name, mat, c, &frame, [along, out, side], power, 9.0, 14.0);
    }

    fn sword(&self, scene: &mut Scene) {
        let make = Tube::new(5.0, 8.0, self.x);
        let grip = self.straight(-0.045, 0.045);
        tube(scene, "grip", self.wrap, &grip, &make, |_, _| 0.0072);
        let pommel = self.at(-0.054);
        let frame = [self.x, self.t, self.y];
        scene.ball(
            "grip",
            self.gold,
            pommel,
            &frame,
            [0.012, 0.012, 0.009],
            2.0,
            7.0,
            10.0,
        );
        let guard = |v: f64| {
            let side = mul(self.x, mix(-0.045, 0.045, v));
            let curl = mul(self.t, 0.008 * (2.0 * v - 1.0).powi(2));
            [add(add(self.at(0.048), side), curl), self.x]
        };
        let make = Tube::new(7.0, 8.0, self.y);
        tube(scene, "guard", self.gold, &guard, &make, |v, _| {
            0.0058 + 0.003 * (2.0 * v - 1.0).powi(2)
        });
        scene.surf("blade", self.steel, &Sheet::new(14.0, 8.0), |v, a, _, _| {
            let k = if v > 0.88 {
                ((1.0 - v) / 0.12).max(0.0).sqrt()
            } else {
                1.0
            };
            let (s, q) = a.sin_cos();
            let e = 0.0135 * (1.0 - 0.35 * v) * k;
            let ridge = 1.0 - s.abs().max(1e-3);
            let flat = if s.abs() < 0.3 { 0.55 } else { 1.0 };
            let face = if q == 0.0 { 0.0 } else { q.signum() };
            let across = add(
                mul(self.x, e * s),
                mul(self.y, 0.0036 * k * face * ridge * flat),
            );
            add(self.at(mix(0.05, 0.4, v)), across)
        });
    }

    fn hammer(&self, scene: &mut Scene) {
        let (s, a, f) = (self.size, self.a, self.f);
        self.haft(scene, [-0.045 * s, a + 0.012 * s], 0.0082);
        let poll = add(self.at(a), mul(self.face, 0.001));
        self.head(
            scene,
            "hammer",
            self.steel,
            poll,
            0.022 * s,
            [f, 0.02 * s],
            7.0,
        );
        let eye = self.at(a);
        self.head(
            scene,
            "hammer",
            self.iron,
            eye,
            0.026 * s,
            [f * 0.55, 0.024 * s],
            5.0,
        );
    }

    /// The eye on the end of the haft, and the blade turned down from it.
    fn hoe(&self, scene: &mut Scene) {
        let (s, a, f) = (self.size, self.a, self.f);
        self.haft(
            scene,
            [self.butt.unwrap_or(-0.19 * s), a + 0.008 * s],
            0.0092,
        );
        let eye = self.at(a);
        self.head(
            scene,
            "hoe",
            self.iron,
            eye,
            0.015 * s,
            [0.016 * s, 0.016 * s],
            4.0,
        );
        scene.surf("hoe", self.steel, &Sheet::new(8.0, 12.0), |v, b, _, _| {
            let wide = (0.022 + 0.02 * v) * s;
            let thick = 0.0045 * (1.0 - 0.7 * v) * s;
            let down = add(self.at(a - 0.008 * s * v), mul(self.face, v * f));
            add(
                down,
                add(
                    mul(self.across, b.sin() * wide),
                    mul(self.t, b.cos() * thick),
                ),
            )
        });
    }

    fn axe(&self, scene: &mut Scene) {
        let (s, a, f) = (self.size, self.a, self.f);
        self.haft(
            scene,
            [self.butt.unwrap_or(-0.12 * s), a + 0.02 * s],
            0.0095,
        );
        scene.surf("axe", self.steel, &Sheet::new(10.0, 14.0), |v, b, _, _| {
            let q = v * f;
            let wide = (0.016 + 0.022 * step(0.45, 1.0, v)) * s;
            let thick = (0.011 * (1.0 - v) + 0.0008) * s;
            let out = add(self.at(a), mul(self.face, q - (1.0 - v) * 0.012 * s));
            add(
                out,
                add(
                    mul(self.t, b.sin() * wide),
                    mul(self.across, b.cos() * thick),
                ),
            )
        });
        let eye = self.at(a);
        self.head(
            scene,
            "axe",
            self.iron,
            eye,
            0.018 * s,
            [0.016 * s, 0.013 * s],
            4.0,
        );
    }

    /// A closed handle round the hand, the blade narrowing to its end, teeth on the striking side.
    fn saw(&self, scene: &mut Scene) {
        let (s, a, f) = (self.size, self.a, self.f);
        let handle: Vec<V3> = (0..=16)
            .map(|i| {
                let (sin, cos) = (f64::from(i) / 16.0 * ROUND).sin_cos();
                let along = self.at(0.012 * s + cos * 0.034 * s);
                add(along, mul(self.face, (0.006 + sin * 0.03) * s))
            })
            .collect();
        let make = Tube::new(30.0, 8.0, self.across);
        tube(
            scene,
            "grip",
            self.wood,
            &Curved::new(&handle, 30),
            &make,
            |_, _| 0.0085 * s,
        );
        let long = a + 0.12 * s;
        scene.surf("saw", self.steel, &Sheet::new(30.0, 8.0), |v, b, _, _| {
            let k = mix(0.035 * s, long, v);
            let (low, high) = (f, f - mix(0.07, 0.026, v) * s);
            let tooth = (1.0 - ((v * 26.0 % 1.0) * 2.0 - 1.0).abs()) * 0.005 * s;
            let q = b.cos();
            let half = (low + high) / 2.0;
            let out = if q > 0.0 {
                mix(half, low + tooth - 0.005 * s, q)
            } else {
                mix(half, high, -q)
            };
            let blade = add(self.at(k), mul(self.face, out));
            add(blade, mul(self.across, b.sin() * 0.0022))
        });
    }

    fn needle(&self, scene: &mut Scene) {
        let make = Tube::new(6.0, 6.0, self.x);
        let way = self.straight(self.a - 0.04 * self.size, self.a);
        tube(scene, "needle", self.steel, &way, &make, |v, _| {
            0.0024 * (1.0 - 0.6 * v)
        });
    }

    fn knife(&self, scene: &mut Scene) {
        self.haft(scene, [-0.04, 0.034], 0.0085);
        scene.surf("blade", self.steel, &Sheet::new(8.0, 8.0), |v, b, _, _| {
            let edge = (1.0 - v * v) * 0.0125;
            let side = add(
                mul(self.face, b.sin() * edge),
                mul(self.across, b.cos() * 0.0028),
            );
            add(self.at(mix(0.036, 0.155, v)), side)
        });
    }

    /// Held near its end for a thrust, else at the middle with the end by the foot.
    fn spear(&self, scene: &mut Scene, thrust: bool) {
        let [low, high] = if thrust { [-0.12, 0.66] } else { [-0.36, 0.55] };
        self.haft(scene, [low, high], 0.0088);
        let frame = [self.x, self.t, self.y];
        let neck = self.at(high);
        scene.ball(
            "socket",
            self.iron,
            neck,
            &frame,
            [0.011, 0.02, 0.011],
            2.0,
            6.0,
            8.0,
        );
        scene.surf("blade", self.steel, &Sheet::new(10.0, 8.0), |v, b, _, _| {
            let wide = 0.024 * (v * 3.4 + 0.25).sin().max(0.0) * (1.0 - v * v);
            let side = add(
                mul(self.x, b.sin() * wide),
                mul(self.y, b.cos() * 0.004 * (1.0 - v)),
            );
            add(self.at(high + 0.012 + 0.115 * v), side)
        });
    }

    /// The string runs before the hand, clear of the arm and the leg.
    fn bow(&self, scene: &mut Scene, b: &Build) {
        let back = b.put([0.0, 0.0, -1.0]);
        let front = unit(sub(back, mul(self.t, dot(back, self.t))));
        let stave = |v: f64| {
            let k = 2.0 * v - 1.0;
            let bend = mul(front, 0.1 * (1.0 - k * k) - 0.1);
            [add(self.at(0.33 * k), bend), self.t]
        };
        let make = Tube::new(22.0, 7.0, self.x);
        tube(scene, "bow", self.wood, &stave, &make, |v, _| {
            0.0088 * (1.0 - 0.55 * (2.0 * v - 1.0).abs()) * capped(v, 0.02, 0.02)
        });
        let string = |v: f64| [add(self.at(mix(-0.33, 0.33, v)), mul(front, -0.1)), self.t];
        let make = Tube::new(4.0, 5.0, self.x);
        tube(scene, "string", self.wrap, &string, &make, |_, _| 0.0022);
    }

    /// Both arms of the tongs, `long` from the hand, and their rivet.
    fn tongs(&self, scene: &mut Scene, long: f64) {
        let s = self.size;
        let side = |k: f64, q: f64| add(self.at(k), mul(self.x, q * s));
        for q in [-1.0, 1.0] {
            let path = [
                side(-0.05 * s, q * 0.014),
                side(0.012 * s, q * 0.007),
                side(long * 0.72, -q * 0.008),
                side(long, q * 0.011),
            ];
            let make = Tube::new(18.0, 6.0, self.y);
            tube(
                scene,
                "tongs",
                self.iron,
                &Curved::new(&path, 14),
                &make,
                |_, _| 0.0058 * s,
            );
        }
        let frame = [self.x, self.t, self.y];
        let rivet = self.at(long * 0.72);
        scene.ball(
            "tongs",
            self.iron,
            rivet,
            &frame,
            [0.009 * s; 3],
            2.0,
            6.0,
            8.0,
        );
    }
}

/// What the right hand holds at its work.
pub fn in_hand(scene: &mut Scene, b: &Build, tool: Tool, wrist: V3) {
    let held = Held::new(scene, b, b.k.tool, wrist, Some(tool));
    match tool {
        Tool::Sword => held.sword(scene),
        Tool::Hammer => held.hammer(scene),
        Tool::Hoe => held.hoe(scene),
        Tool::Axe => held.axe(scene),
        Tool::Saw => held.saw(scene),
        Tool::Needle => held.needle(scene),
        Tool::Knife => held.knife(scene),
        Tool::Spear => held.spear(scene, b.who.action.busy()),
        Tool::Bow => held.bow(scene, b),
        Tool::Dough | Tool::Load => {}
    }
}

/// The tongs in the left hand, reaching to `end`.
pub fn tongs(scene: &mut Scene, b: &Build, end: V3, wrist: V3) {
    let to = sub(b.put(end), wrist);
    let held = Held::new(scene, b, unit(to), wrist, None);
    held.tongs(scene, len(to));
}
