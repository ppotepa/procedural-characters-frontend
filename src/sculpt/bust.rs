//! Neck, shoulders, garment and the outfit pieces that sit on it.
use super::garments::add_garment;
use super::mesh::{bump, mix, Mesh};
use super::over;
use crate::character::{random_source, Build, Hat, Outfit, Over, Person};
use crate::material_ids as material;
use std::f64::consts::{PI, TAU};

/// The fixed closed neckline, a single ring common to skin, trim and cloth.
#[derive(Clone, Copy)]
pub(super) struct Neckring {
    pub collar: f64,
    pub drop: f64,
}

impl Neckring {
    /// The height of the neckline in front, at a distance from the middle.
    pub fn height(self, aside: f64) -> f64 {
        let a = (aside / self.collar).clamp(-1.0, 1.0).asin();
        self.point(a)[1]
    }

    pub fn point(self, a: f64) -> [f64; 3] {
        let f = a.cos().max(0.0);
        [
            200.0 + self.collar * a.sin(),
            526.0 + self.drop * f.powf(1.65),
            87.0 * a.cos() - 6.0,
        ]
    }
}

/// Cubic sections share tangents through the shoulder cap.
pub(super) struct Garment {
    stations: [[f64; 4]; 8],
    asym: f64,
    phase: f64,
    shoulder: f64,
}

impl Garment {
    fn interpolate(&self, v: f64, k: usize) -> f64 {
        let n = self.stations.len() - 1;
        let i = ((v * n as f64).floor() as usize).min(n - 1);
        let t = v * n as f64 - i as f64;
        let a = self.stations[i.saturating_sub(1)][k];
        let b = self.stations[i][k];
        let c = self.stations[i + 1][k];
        let d = self.stations[(i + 2).min(n)][k];
        b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
    }

    pub fn cloth(&self, a: f64, v: f64) -> [f64; 3] {
        let sn = a.sin();
        let cs = a.cos();
        let f = cs.max(0.0);
        let x = self.interpolate(v, 0) * sn;
        let y = self.interpolate(v, 2) + self.interpolate(v, 3) * f.powf(1.65);
        let slope = sn * self.asym * (v * PI * 0.85).sin();
        let side = x.abs();
        let roll = 4.0 * (10.0 * v + self.phase + sn * 2.0).sin() * bump(side - 170.0, 93.0);
        let sleeve = side - (self.shoulder - 101.0) + 0.16 * (y - 680.0) + sn * 8.0;
        let folds = -14.0 * bump(sleeve, 13.0) + 6.0 * bump(sleeve - 19.0, 20.0)
            - 5.0 * bump(sleeve + 33.0, 11.0);
        let chest = 11.0 * bump(side - 130.0, 85.0) * bump(y - 700.0, 83.0)
            - 5.0 * bump(x, 22.0) * bump(y - 680.0, 96.0);
        let wrinkles = 3.5 * (21.0 * v + sn * 7.0 + self.phase).sin() * bump(v - 0.24, 0.17);
        let z = self.interpolate(v, 1) * cs - 6.0
            + (5.0 * v).min(1.0) * f * (roll + chest + wrinkles + folds * bump(y - 722.0, 94.0));
        [200.0 + x, y + slope, z]
    }

    /// The front of the garment at a point, so that lapels and pockets do not float.
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        let (mut lo, mut hi) = (0.0, 1.0);
        let angle = |v: f64| {
            ((x - 200.0) / self.interpolate(v, 0))
                .clamp(-0.995, 0.995)
                .asin()
        };
        for _ in 0..14 {
            let mid = (lo + hi) * 0.5;
            let sn = angle(mid).sin();
            let height = self.interpolate(mid, 2)
                + self.interpolate(mid, 3) * (1.0 - sn * sn).powf(0.825)
                + sn * self.asym * (mid * PI * 0.85).sin();
            if height < y {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        self.cloth(angle(hi), hi)[2] + 1.2
    }

    /// A patch whose third coordinate is its height over the garment.
    pub fn panel(
        &self,
        mesh: &mut Mesh,
        kind: u8,
        [cols, rows]: [usize; 2],
        shape: impl Fn(f64, f64) -> [f64; 3],
    ) {
        mesh.grid(kind, cols, rows, |u, v| {
            let p = shape(u, v);
            [p[0], p[1], self.depth(p[0], p[1]) + p[2]]
        });
    }

    fn front_band(&self, mesh: &mut Mesh, kind: u8, [y0, y1]: [f64; 2], width: f64, depth: f64) {
        mesh.grid(kind, 8, 32, |u, v| {
            let t = 2.0 * u - 1.0;
            let x = 200.0 + t * width;
            let y = y0 + (y1 - y0) * v + 1.3 * (PI * v).sin() * (1.0 - t * t);
            [
                x,
                y,
                self.depth(x, y) + depth * (1.0 - t * t).max(0.0).sqrt(),
            ]
        });
    }
}

/// The draws that shape the neck and shoulders of a person.
pub(super) struct Frame {
    pub ring: Neckring,
    build: f64,
    asym: f64,
    phase: f64,
    neck: f64,
    shoulder: f64,
}

pub(super) fn frame(person: &Person) -> Frame {
    let mut random = random_source(&format!("bust/{}", person.identity.phase));
    let mut rand = || random.next();
    let asym = rand() * 18.0 - 9.0;
    let phase = rand() * TAU;
    let build = match person.build {
        Build::Slim => -1.0,
        Build::Athletic => 0.0,
        Build::Stocky => 1.0,
    };
    // A child is narrow in the shoulders, and an old neck is thin.
    let (young, old) = (person.aging.youth, person.aging.neck);
    let thin = 1.0 - 0.18 * young - 0.14 * old;
    let neck = (61.0 + build * 7.0 + rand() * 5.0) * thin;
    let collar = (94.0 + build * 7.0) * (1.0 - 0.12 * young);
    let shoulder = (333.0 + build * 17.0 + rand() * 12.0) * (1.0 - 0.2 * young);
    let drop = 46.0 + rand() * 15.0;
    Frame {
        ring: Neckring { collar, drop },
        build,
        asym,
        phase,
        neck,
        shoulder,
    }
}

pub(super) fn add_bust(mesh: &mut Mesh, person: &Person, hat: Option<Hat>) {
    let Frame {
        ring,
        build,
        asym,
        phase,
        neck,
        shoulder,
    } = frame(person);
    let Neckring { collar, drop } = ring;
    mesh.grid(material::SKIN, 88, 36, |u, v| {
        let a = TAU * u;
        let sn = a.sin();
        let cs = a.cos();
        let f = cs.max(0.0);
        let edge = ring.point(a);
        let envelope = (PI * v).sin();
        let tendon = 4.4 * bump(sn.abs() - (0.96 - 0.68 * v), 0.17) * envelope;
        let throat = (2.0 + build) * bump(sn, 0.22) * bump(v - 0.61, 0.105);
        let dip = -6.0 * bump(sn, 0.24) * bump(v - 0.90, 0.09);
        let ridge = 4.0 * bump(v - 0.92 + 0.14 * sn.abs(), 0.052) * bump(sn.abs() - 0.54, 0.35);
        let x = 200.0 + sn * mix(neck, collar, v.powf(3.8));
        let y = mix(382.0, edge[1], v);
        let z = cs * mix(63.0 + build * 4.0, 87.0, v.powi(3)) - 6.0 - 10.0 * envelope
            + f * (tendon + throat + dip + ridge);
        [x, y, z]
    });

    let garment = Garment {
        stations: [
            [collar, 87.0, 526.0, drop],
            [collar + 34.0, 99.0, 537.0, drop - 3.0],
            [214.0 * (shoulder / 340.0).min(1.0), 119.0, 559.0, 42.0],
            [shoulder - 57.0, 132.0, 581.0, 34.0],
            [shoulder - 19.0, 142.0, 622.0, 27.0],
            [shoulder - 4.0, 149.0, 685.0, 22.0],
            [shoulder, 153.0, 758.0, 16.0],
            [shoulder + 6.0, 150.0, 855.0, 11.0],
        ],
        asym,
        phase,
        shoulder,
    };
    // Under a smock only the cloth at its wide neck is ever seen.
    let (rows, reach) = if person.wear.over == Some(Over::Smock) {
        (20, 0.27)
    } else {
        (70, 1.0)
    };
    mesh.grid(material::FABRIC, 128, rows, |u, v| {
        garment.cloth(TAU * u, v * reach)
    });
    // A gown's neck is painted wide and low: round the throat its ring is only skin.
    let collar_stuff = if person.outfit == Outfit::Gown {
        material::SKIN
    } else {
        material::TRIM
    };
    mesh.grid(collar_stuff, 96, 14, |u, v| {
        let a = u * TAU;
        let b = v * TAU;
        let [x, y, z] = ring.point(a);
        let r = 4.8 + 4.9 * b.sin();
        [x + r * a.sin(), y + 5.4 * b.cos() + 1.2, z + r * a.cos()]
    });
    // A smock hides the garment and what is sewn on it.
    if person.wear.over != Some(Over::Smock) || person.outfit == Outfit::Scarf {
        add_outfit(mesh, person.outfit, &garment, ring);
    }
    if let Some(over) = person.wear.over {
        over::add_over(mesh, over, &garment, ring);
    }
    if let Some(neck) = person.wear.neck {
        over::add_neckwear(mesh, neck, &garment, ring, person.part_side);
    }
    if matches!(hat, Some(Hat::Hood | Hat::Headscarf)) {
        over::add_mantle(mesh, &garment, hat == Some(Hat::Hood));
    }
}

fn add_outfit(mesh: &mut Mesh, outfit: Outfit, garment: &Garment, ring: Neckring) {
    let drop = ring.drop;
    match outfit {
        Outfit::Scarf => {
            over::scarf(mesh, material::TRIM, garment, ring, 2.2);
        }
        Outfit::Hoodie => {
            // The hood is a padded roll at the back and sides that tapers into the shoulder seam.
            mesh.grid(material::FABRIC, 112, 26, |u, v| {
                let a = TAU * u;
                let b = TAU * v;
                let f = a.cos().max(0.0);
                let [x, y, z] = ring.point(a);
                let r = 33.0 - 20.0 * f;
                let rr = r * (0.83 + b.cos());
                [
                    x + rr * a.sin(),
                    y + r * (1.15 * b.sin() - 0.53) + 6.0 * (a * 4.0).sin(),
                    z + rr * a.cos(),
                ]
            });
            for side in [-1.0, 1.0] {
                garment.panel(mesh, material::TRIM, [6, 24], |u, v| {
                    let x = 200.0 + side * (24.0 + 5.0 * u + 8.0 * v + 3.0 * (6.0 * v).sin());
                    [x, 578.0 + v * 87.0, 4.0 + (PI * u).sin()]
                });
            }
        }
        Outfit::Polo => {
            // Folded collar leaves flare out from the anchored neckline into a soft V.
            for side in [-1.0, 1.0] {
                garment.panel(mesh, material::TRIM, [26, 20], |u, v| {
                    let x = 200.0 + side * mix(6.0 + 84.0 * u, 48.0 + 56.0 * u, v);
                    let y = mix(524.0 + drop - 32.0 * u * u, 626.0 - 62.0 * u, v);
                    [x, y, 4.0 + 7.0 * (PI * u).sin() * (1.0 - v)]
                });
            }
            garment.front_band(mesh, material::FABRIC, [576.0, 663.0], 9.0, 3.8);
            for i in 0..3 {
                let y = 598.0 + f64::from(i) * 23.0;
                let center = [200.0, y, garment.depth(200.0, y) + 6.0];
                mesh.oval(material::TRIM, center, [4.0, 4.0, 2.0], 12);
            }
        }
        Outfit::Blazer => {
            garment.panel(mesh, material::TRIM, [28, 22], |u, v| {
                [
                    200.0 + (2.0 * u - 1.0) * 60.0 * (1.0 - v),
                    526.0 + drop + 154.0 * v,
                    1.9,
                ]
            });
            for side in [-1.0, 1.0] {
                garment.panel(mesh, material::FABRIC, [32, 26], |u, v| {
                    let x = 200.0 + side * (1.0 - v) * (56.0 + 78.0 * u);
                    let y = mix(551.0 + 38.0 * u + 14.0 * (PI * u).sin(), 737.0, v);
                    [x, y, 5.0 + 9.0 * (PI * u).sin()]
                });
                garment.panel(mesh, material::FABRIC, [22, 18], |u, v| {
                    let x = 200.0 + side * mix(58.0 + 43.0 * u, 89.0 + 40.0 * u, v);
                    let y = mix(551.0 - 12.0 * u, 625.0 - 31.0 * u, v);
                    [x, y, 10.0 + 8.0 * (PI * v).sin()]
                });
            }
        }
        Outfit::Zip => {
            garment.front_band(mesh, material::TRIM, [526.0 + drop, 781.0], 3.2, 3.3);
            let y = 552.0 + drop;
            let center = [200.0, y, garment.depth(200.0, y) + 6.0];
            mesh.oval(material::FRAME, center, [5.0, 11.0, 3.0], 12);
        }
        Outfit::Denim => {
            for side in [-1.0, 1.0] {
                garment.panel(mesh, material::FABRIC, [18, 14], |u, v| {
                    let x = 200.0 + side * (85.0 + 93.0 * u);
                    let y = 638.0 + 30.0 * v + 18.0 * v * (PI * u).sin();
                    [x, y, 3.7 + 4.0 * (PI * u).sin() * (PI * v).sin()]
                });
            }
        }
        Outfit::Sweater => {
            // A fine rib at the neck gives knitwear a distinct, softly rolled finish.
            mesh.grid(material::FABRIC, 80, 8, |u, v| {
                let a = TAU * u;
                let b = TAU * v;
                let [x, y, z] = ring.point(a);
                let r = 2.1 + 1.2 * b.sin();
                [x + r * a.sin(), y + 2.2 * b.cos(), z + r * a.cos() + 1.1]
            });
        }
        // Stripes are a fabric pattern of the material; a plain shirt has no pieces.
        Outfit::Stripes | Outfit::Plain(_) => {}
        Outfit::Tunic
        | Outfit::LacedShirt
        | Outfit::Kaftan
        | Outfit::Gown
        | Outfit::Robe
        | Outfit::FurCoat
        | Outfit::Jerkin
        | Outfit::Mail => add_garment(mesh, outfit, garment, ring),
    }
}
