//! The solid things of a work place: boxes with sharp edges, round blocks and lumps, and what they are made of.
use super::actor::Actor;
use super::build::{blend, Build};
use super::coat::material;
use super::math::{add, app, cross, mix, mixv, mul, noise, unit, M3, V3};
use super::person::Rgb;
use super::pose::Pose;
use super::scene::{Drawing, Hit, Scene, Sheet, Stuff};

/// The materials of the stations.
#[derive(Clone, Copy)]
pub struct Makes {
    pub wood: usize,
    pub dark: usize,
    pub cut: usize,
    pub bark: usize,
    pub iron: usize,
    pub hot: usize,
    pub earth: usize,
    pub clod: usize,
    pub dough: usize,
    pub flour: usize,
    pub sacking: usize,
    pub cord: usize,
    pub linen: usize,
    pub thread: usize,
}

fn rough(scene: &mut Scene, color: Rgb, stuff: Stuff, more: fn(f64, f64) -> f64) -> usize {
    let drawing: Drawing = Box::new(move |u, v, hit: &mut Hit| hit.light += more(u, v));
    material(scene, color, stuff, 1.0, Some(drawing))
}

fn planed(u: f64, v: f64) -> f64 {
    (noise(u * 0.05, v * 0.5) - 0.5) * 0.3 + (noise(u * 0.4, v * 0.03) - 0.5) * 0.12
}

fn materials(scene: &mut Scene, b: &Build) -> Makes {
    let c = &b.colors;
    let wood = rough(scene, c.wood, Stuff::Cloth, planed);
    let dark = rough(
        scene,
        blend(c.wood, [0x24, 0x12, 0x08], 0.35),
        Stuff::Cloth,
        planed,
    );
    let cut = rough(
        scene,
        blend(c.wood, [0xe8, 0xc8, 0x90], 0.45),
        Stuff::Cloth,
        |u, v| {
            let rings = if (v * 11.0) % 1.0 < 0.28 { -0.2 } else { 0.05 };
            rings + (noise(u * 0.03, v * 9.0) - 0.5) * 0.2
        },
    );
    let bark = rough(
        scene,
        blend(c.wood, [0x3a, 0x24, 0x18], 0.45),
        Stuff::Cloth,
        |u, v| {
            let furrow = if (u / 21.0 + noise(u * 0.02, v * 6.0)) % 1.0 < 0.16 {
                0.22
            } else {
                0.0
            };
            (noise(u * 0.09, v * 3.0) - 0.5) * 0.45 - furrow
        },
    );
    let iron = rough(scene, [0x56, 0x58, 0x66], Stuff::Metal, |u, v| {
        (noise(u * 0.1, v * 9.0) - 0.5) * 0.16
    });
    // steel of a station: made with the others though nothing is made of it
    rough(scene, c.steel, Stuff::Metal, |u, v| {
        (noise(u * 0.05, v * 20.0) - 0.5) * 0.1
    });
    let hot = rough(scene, [0xff, 0x8a, 0x24], Stuff::Cloth, |u, v| {
        0.6 + (noise(u * 0.2, v * 30.0) - 0.5) * 0.3
    });
    scene.materials[hot].weight = 3.0;
    let earth = rough(scene, [0x6a, 0x4a, 0x30], Stuff::Cloth, |u, v| {
        (noise(u * 0.13, v * 40.0) - 0.5) * 0.6
    });
    let clod = rough(scene, [0x4e, 0x34, 0x24], Stuff::Cloth, |u, v| {
        (noise(u * 0.2, v * 30.0) - 0.5) * 0.3
    });
    let dough = rough(scene, [0xe6, 0xcf, 0x9c], Stuff::Skin, |u, v| {
        (noise(u * 0.03, v * 9.0) - 0.5) * 0.14
    });
    let flour = rough(scene, [0xef, 0xe6, 0xcf], Stuff::Cloth, |u, v| {
        (noise(u * 0.3, v * 30.0) - 0.5) * 0.2
    });
    let sacking = rough(
        scene,
        blend(c.linen, [0x8a, 0x6a, 0x40], 0.45),
        Stuff::Cloth,
        |u, v| {
            let weave = if (u + 720.0) % 9.0 < 2.0 { -0.07 } else { 0.0 };
            (noise(u * 0.5, v * 55.0) - 0.5) * 0.2 + weave
        },
    );
    let cord = material(scene, c.leather, Stuff::Leather, 1.0, None);
    let linen = rough(scene, blend(c.linen, c.cloth, 0.3), Stuff::Cloth, |u, v| {
        (noise(u * 0.05, v * 18.0) - 0.5) * 0.12
    });
    scene.materials[linen].weight = 1.6;
    let thread = material(scene, c.ribbon, Stuff::Cloth, 2.0, None);
    Makes {
        wood,
        dark,
        cut,
        bark,
        iron,
        hot,
        earth,
        clod,
        dough,
        flour,
        sacking,
        cord,
        linen,
        thread,
    }
}

/// Where stations are built: the scene, who works there, and how their figure is seen.
pub struct Props<'a> {
    pub scene: &'a mut Scene,
    pub who: &'a Actor<'a>,
    pub pose: &'a Pose,
    pub view: M3,
    /// Toward the eye.
    pub out: V3,
    /// The size of the body.
    pub s: f64,
    /// How deep the folds are drawn.
    pub folds: f64,
    pub mats: Makes,
}

const UPRIGHT: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

impl<'a> Props<'a> {
    pub fn new(scene: &'a mut Scene, b: &Build<'a>) -> Self {
        let mats = materials(scene, b);
        Self {
            scene,
            who: b.who,
            pose: b.pose,
            view: b.view,
            out: b.view[2],
            s: b.k.m.k,
            folds: b.who.style.folds,
            mats,
        }
    }

    pub fn put(&self, v: V3) -> V3 {
        app(&self.view, v)
    }

    /// Gives every point from `from` on the same slope: a flat face.
    fn face(&mut self, from: usize, out: V3) {
        let slope = self.put(out).map(|x| x as f32);
        for vertex in &mut self.scene.vertices[from..] {
            vertex.slope = slope;
        }
    }

    /// A box with sharp edges: its middle and its three half sides.
    pub fn block(&mut self, name: &str, mat: usize, c: V3, [x, y, z]: V3) {
        let (ax, ay, az) = ([x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]);
        let back = |v: V3| mul(v, -1.0);
        for [n, u, v] in [
            [ax, ay, az],
            [back(ax), ay, az],
            [ay, az, ax],
            [back(ay), az, ax],
            [az, ax, ay],
            [back(az), ax, ay],
        ] {
            let from = self.scene.vertices.len();
            // cut into pieces no longer than a hand, so that what lies on a board meets it in the middle too
            let (lu, lv) = (super::math::len(u), super::math::len(v));
            let nu = (lu / 0.03).ceil().max(2.0) as usize;
            let nv = (lv / 0.03).ceil().max(1.0) as usize;
            let sheet = Sheet {
                rows_at: Some(
                    (0..=nv)
                        .map(|i| i as f64 / nv as f64 * lv * 1000.0)
                        .collect(),
                ),
                cols_at: Some(
                    (0..=nu)
                        .map(|i| i as f64 / nu as f64 * lu * 1000.0)
                        .collect(),
                ),
                ..Sheet::new(0.0, 0.0)
            };
            let view = self.view;
            self.scene.surf(name, mat, &sheet, |_, _, r, k| {
                let across = mul(u, k as f64 / nu as f64 * 2.0 - 1.0);
                let along = mul(v, r as f64 / nv as f64 * 2.0 - 1.0);
                app(&view, add(add(c, n), add(across, along)))
            });
            self.face(from, unit(n));
        }
    }

    /// A round block from one end to the other, closed at both; `end` draws the cut faces.
    pub fn post(
        &mut self,
        name: &str,
        [mat, end]: [usize; 2],
        [a, b]: [V3; 2],
        [r0, r1]: [f64; 2],
        around: f64,
        lumpy: f64,
    ) {
        let d = unit(super::math::sub(b, a));
        let aside = if d[1].abs() < 0.9 {
            [0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let x = unit(cross(aside, d));
        let y = cross(d, x);
        let view = self.view;
        let ring = move |t: f64, r: f64, angle: f64| {
            let k = r * (1.0 + lumpy * (noise(angle * 5.0 + t * 3.0, a[0] * 40.0 + 3.0) - 0.5));
            let off = add(mul(x, angle.cos() * k), mul(y, angle.sin() * k));
            app(&view, add(mixv(a, b, t), off))
        };
        self.scene
            .surf(name, mat, &Sheet::new(4.0, around), |v, angle, _, _| {
                ring(v, mix(r0, r1, v), angle)
            });
        for (t, r, out) in [(0.0, r0, mul(d, -1.0)), (1.0, r1, d)] {
            let from = self.scene.vertices.len();
            self.scene
                .surf(name, end, &Sheet::new(3.0, around), |v, angle, _, _| {
                    ring(t, r * v, angle)
                });
            self.face(from, out);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn lumped(
        &mut self,
        name: &str,
        mat: usize,
        c: V3,
        size: V3,
        axes: &M3,
        lump: f64,
        [rows, cols]: [f64; 2],
    ) {
        let (view, axes) = (self.view, *axes);
        self.scene
            .surf(name, mat, &Sheet::new(rows, cols), |v, a, _, _| {
                let (s, y) = (v * std::f64::consts::PI).sin_cos();
                let k = 1.0 + lump * (noise(a * 2.2 + 9.0, v * 7.0) - 0.5);
                let local = [
                    a.sin() * s * size[0] * k,
                    y * size[1] * k,
                    a.cos() * s * size[2] * k,
                ];
                app(&view, add(c, app(&axes, local)))
            });
    }

    /// A lump of its own size, turned by `axes`.
    pub fn lump(&mut self, name: &str, mat: usize, c: V3, size: V3, axes: &M3, lump: f64) {
        self.lumped(name, mat, c, size, axes, lump, [16.0, 24.0]);
    }
    /// An upright lump, fine.
    pub fn blob(&mut self, name: &str, mat: usize, c: V3, size: V3, lump: f64) {
        self.lumped(name, mat, c, size, &UPRIGHT, lump, [16.0, 24.0]);
    }
    /// A small upright lump of so many rows and columns.
    pub fn small(&mut self, name: &str, mat: usize, c: V3, size: V3, lump: f64, grid: [f64; 2]) {
        self.lumped(name, mat, c, size, &UPRIGHT, lump, grid);
    }
    /// A crumb: small and very uneven.
    pub fn pebble(&mut self, name: &str, mat: usize, c: V3, size: V3, grid: [f64; 2]) {
        let lump = if name == "work cloth" { 0.0 } else { 0.5 };
        self.lumped(name, mat, c, size, &UPRIGHT, lump, grid);
    }
}
