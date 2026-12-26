//! The face, painted on the skin of the head. Across is measured in degrees round the head, up in head heights.
use super::build::{blend, Build};
use super::math::{clamp, hash, noise, step, RAD};
use super::person::{Brows, Eyes, Mouth, Rgb, Wound, WoundPart};
use super::scene::{Drawing, Hit, Scene, Stuff};
use super::skull::{nose_shape, NoseShape};
use super::style::EyeKind;
use super::{beard, hair, state};

/// The materials a face is painted with.
struct Paints {
    white: usize,
    iris: usize,
    pupil: usize,
    glint: usize,
    lash: usize,
    brow: usize,
    lip: usize,
    dark: usize,
    red: usize,
    rosy: usize,
    spot: usize,
    scalp: usize,
    stub: usize,
    under: usize,
    /// Cheeks hot with blood, and hollows under the eyes: only when felt.
    hot: Option<usize>,
    sunk: Option<usize>,
}

/// Everything the painting of one face needs; it owns it, as a drawing must.
struct Face {
    paints: Paints,
    scalp: hair::Scalp,
    beard: beard::OnFace,
    /// Where the eyes look beside the head, in head heights.
    look: [f64; 2],
    /// Half width, half height and tilt of an eye.
    eye: [f64; 3],
    /// How far from the middle, and how low, they stand.
    eye_at: [f64; 2],
    /// Size of the iris, and how tall it is for its width.
    iris: [f64; 2],
    /// The eyes are dots of this half width and half height.
    dots: Option<[f64; 2]>,
    /// How far large eyes push the brows up.
    lift: f64,
    /// Half width, fullness and curve of the mouth.
    mouth: [f64; 3],
    nose: NoseShape,
    /// Size of the nostrils; none under a very small nose.
    nostril: f64,
    mood: state::FaceMood,
    shut: bool,
    open: f64,
    cuts: Vec<Wound>,
    brows: Brows,
    /// How thin a child's brows are.
    thin: f64,
    age_lines: f64,
    stern: bool,
    scar: bool,
    flush: bool,
    freckles: bool,
}

fn shape(eyes: Eyes) -> [f64; 3] {
    match eyes {
        Eyes::Round => [0.074, 0.05, 0.0],
        Eyes::Almond => [0.086, 0.042, 0.1],
        Eyes::Narrow => [0.088, 0.03, 0.05],
        Eyes::Drooping => [0.082, 0.04, -0.16],
        Eyes::Wide => [0.086, 0.056, 0.0],
    }
}
pub(super) fn lips(mouth: Mouth) -> [f64; 3] {
    match mouth {
        Mouth::Plain => [0.135, 0.022, 0.0],
        Mouth::Full => [0.13, 0.034, 0.0],
        Mouth::Thin => [0.145, 0.013, 0.0],
        Mouth::Smile => [0.145, 0.02, 0.03],
        Mouth::Stern => [0.14, 0.015, -0.025],
    }
}

/// The eyes are shut for a moment, now and then twice.
fn blinks(b: &Build) -> bool {
    let who = b.who;
    if b.pose.shut {
        return true;
    }
    let x = (b.clock + 9.0 * (who.lot(95.0, 0.0) + 1.0)) / 3.3;
    let i = x.floor();
    let a = 0.42 + 0.38 * who.lot(96.0, i) * who.style.vary.min(1.0);
    let s = (x - i - a) * 3.3;
    (s > 0.0 && s < 0.13)
        || (who.style.vary > 0.0 && who.lot(97.0, i) > 0.6 && s > 0.24 && s < 0.35)
}

fn paints(scene: &mut Scene, b: &Build, mood: &state::FaceMood, thin: f64) -> Paints {
    let c = &b.colors;
    let mut m = |color: Rgb, stuff: Stuff, weight: f32| {
        let at = scene.material(color.map(f64::from), stuff, None);
        scene.materials[at].weight = weight;
        at
    };
    let night: Rgb = [0x1c, 0x10, 0x18];
    // a dark iris is warmed, so that it does not run into the pupil
    let [r, g, blue] = c.eyes.map(f64::from);
    let iris = if 0.299 * r + 0.587 * g + 0.114 * blue < 70.0 {
        blend(c.eyes, [0x8a, 0x62, 0x3a], 0.35)
    } else {
        c.eyes
    };
    Paints {
        white: m(blend([0xe9, 0xe2, 0xd6], c.skin, 0.12), Stuff::Skin, 1.5),
        iris: m(iris, Stuff::Leather, 2.2),
        pupil: m(blend(c.eyes, [0x0c, 0x08, 0x12], 0.8), Stuff::Leather, 2.0),
        glint: m([0xff; 3], Stuff::Cloth, 1.2),
        lash: m(blend(c.skin, night, 0.86), Stuff::Cloth, 1.7),
        // darker and browner than the hair of the head: fair brows are not yellow
        brow: m(blend(c.hair, [0x34, 0x22, 0x18], 0.4), Stuff::Cloth, 1.4),
        lip: m(blend(c.skin, [0xa0, 0x3c, 0x40], 0.5), Stuff::Skin, 1.7),
        dark: m([0x4a, 0x1c, 0x24], Stuff::Cloth, 1.5),
        red: m(blend(c.skin, [0xb0, 0x3a, 0x34], 0.65), Stuff::Skin, 1.4),
        rosy: m(blend(c.skin, [0xd2, 0x57, 0x4c], 0.3), Stuff::Skin, 1.0),
        spot: m(blend(c.skin, [0x7a, 0x40, 0x20], 0.45), Stuff::Skin, 1.0),
        // under a full head of hair no skin is seen
        scalp: if thin < 0.1 {
            m(blend(c.hair, night, 0.12), Stuff::Hair, 1.0)
        } else {
            m(blend(c.hair, c.skin, thin), Stuff::Skin, 1.0)
        },
        stub: m(blend(c.skin, c.hair, 0.42), Stuff::Skin, 1.0),
        under: m(blend(c.skin, c.hair, 0.75), Stuff::Skin, 1.0),
        hot: (mood.flush > 0.2).then(|| {
            let red = blend(c.skin, [0xc2, 0x34, 0x2c], 0.18 + 0.3 * mood.flush);
            m(red, Stuff::Skin, 1.0)
        }),
        sunk: (mood.pale > 0.3).then(|| {
            let grey = blend(c.skin, [0x6a, 0x5a, 0x72], 0.22 + 0.2 * mood.pale);
            m(grey, Stuff::Skin, 1.0)
        }),
    }
}

/// The drawing for the skin of the head; its materials are made in the scene.
pub fn drawing(scene: &mut Scene, b: &Build, mood: &state::FaceMood) -> Drawing {
    let (who, person, style) = (b.who, b.who.person, b.who.style);
    let scalp = b.growth.scalp;
    let eyes = b.pose.eyes;
    let [wide, tall, tilt] = shape(person.eyes);
    let large = style.eye_size * (1.0 + 0.16 * person.young());
    let half = [wide * large, tall * large * style.eye_tall].map(|x| x.min(0.19));
    let open = clamp(1.0 - 0.75 * mood.lid.max(b.pose.lid), 0.25, 1.3);
    let cold = clamp(who.feel.cold / 50.0, 0.0, 1.0);
    let chat = mood.open * 0.3 * cold * (b.clock * 31.0).sin().abs();
    let talk = if who.talk {
        ((b.clock * 9.0).sin() * (b.clock * 3.7).sin()).abs()
    } else {
        0.0
    };
    let cuts = who
        .feel
        .wounds
        .iter()
        .filter(|_| style.feeling != 0.0)
        .filter(|w| matches!(w.part, WoundPart::Face | WoundPart::Head));
    let face = Face {
        paints: paints(scene, b, mood, scalp.thin),
        scalp,
        beard: beard::on_face(person.whiskers),
        look: [
            clamp(eyes[0] * 0.06, -0.026, 0.026),
            clamp(eyes[1] * 0.05, -0.014, 0.014),
        ],
        eye: [half[0], half[1], tilt],
        // large eyes stand further apart
        eye_at: [0.168 + 0.8 * (half[0] - 0.125).max(0.0), style.eye_low],
        iris: [style.iris, style.eye_tall.max(1.0)],
        dots: (style.eye_kind == EyeKind::Dots).then(|| {
            let q = style.eye_size * 0.036;
            [q, q * 1.45 * style.eye_tall * open]
        }),
        lift: (half[1] - 0.076).max(0.0),
        mouth: lips(person.mouth).map(|x| x * style.mouth_size),
        nose: nose_shape(person.nose),
        nostril: if style.nose_size > 0.45 {
            style.nose_size.min(1.2)
        } else {
            0.0
        },
        mood: state::FaceMood {
            lid: mood.lid.max(b.pose.lid),
            ..*mood
        },
        shut: blinks(b),
        open: talk + mood.open * 0.45 + chat + b.pose.open,
        cuts: cuts.copied().collect(),
        brows: Brows {
            thick: style.shown(person.brows.thick, style.brow_size, Brows::THICK),
            ..person.brows
        },
        thin: 1.0 - 0.35 * person.young(),
        age_lines: step(40.0, 80.0, person.age) * style.lines,
        stern: person.mouth == Mouth::Stern,
        scar: person.scar,
        flush: person.flush,
        freckles: person.freckles,
    };
    Box::new(move |u, y, hit| face.paint(u, y, hit))
}

/// A place on the face: `x` across (to the person's left), `ax` from the middle, `y` up, `u` in degrees.
#[derive(Clone, Copy)]
struct Spot {
    u: f64,
    x: f64,
    ax: f64,
    y: f64,
}

impl Face {
    fn paint(&self, u: f64, y: f64, h: &mut Hit) {
        let x = u * 0.007;
        let at = Spot {
            u,
            x,
            ax: x.abs(),
            y,
        };
        h.light = (noise(u * 0.35, y * 60.0) - 0.5) * 0.035;
        if self.hair_roots(at, h) || u.abs() > 84.0 || self.wounds(at, h) {
            return;
        }
        if let Some(hot) = self.paints.hot {
            let grain = (noise(u * 0.4, y * 30.0) - 0.5) * 0.6;
            if ((at.ax - 0.23) / 0.11).hypot((y + 0.125) / 0.085) + grain < 1.0 {
                h.mat = hot;
            }
        }
        let my = self.mouth_line(at);
        if self.eyes(at, h) || self.brow(at, h) || self.nose_and_lips(at, my, h) {
            return;
        }
        self.bridge(at, h);
        if self.marks(at, h) {
            return;
        }
        self.years(at, h);
        self.stubble(at, my, h);
    }

    /// Skin under the hair.
    fn hair_roots(&self, at: Spot, h: &mut Hit) -> bool {
        let d = at.u.abs();
        let lat = clamp(at.y * 2.0, -1.0, 1.0).asin() / RAD
            + (noise(at.u * 0.5, at.y * 40.0) - 0.5) * 5.0;
        let under = self.scalp.inside(d, lat) > 0.0;
        if under {
            h.mat = self.paints.scalp;
            h.light += (noise(at.u * 1.7, at.y * 170.0) - 0.5) * 0.3;
        }
        under
    }

    /// A cut and the blood from it: on the cheek, or from under the hair down the brow.
    fn wounds(&self, at: Spot, h: &mut Hit) -> bool {
        for w in &self.cuts {
            let depth = f64::from(w.depth);
            let x = if w.right { -at.x } else { at.x };
            let up = w.part == WoundPart::Head;
            let t = if up {
                (0.26 - at.y) / 0.2
            } else {
                (-0.02 - at.y) / 0.2
            };
            let mid = if up {
                0.17 + 0.025 * (t * 7.0).sin()
            } else {
                0.2 + 0.11 * t
            };
            let q = (x - mid).abs();
            if t > 0.0 && t < 0.35 + 0.22 * depth && q < (0.008 + 0.007 * depth) * (1.0 - 0.5 * t) {
                h.mat = self.paints.red;
                h.light -= 0.12;
                return true;
            }
            if t > 0.0 && t < 1.0 && q < 0.04 + 0.008 * depth && !up {
                h.light -= 0.05 * depth;
            }
        }
        false
    }

    /// Paints an eye; true when the place is inside it or on its lid.
    fn eyes(&self, at: Spot, h: &mut Hit) -> bool {
        let p = &self.paints;
        let ([ea, eb, tilt], [look_x, look_y]) = (self.eye, self.look);
        let ([apart, down], [size, high]) = (self.eye_at, self.iris);
        let side = if at.x < 0.0 { -look_x } else { look_x };
        let dx = at.ax - apart;
        let dy = at.y + 0.022 + down - tilt * dx;
        if let Some(half) = self.dots {
            return self.dot(at, [dx, dy], half, h);
        }
        let e = 1.0 - (dx / ea) * (dx / ea);
        if let Some(sunk) = p.sunk {
            if (dx / 0.1).hypot((dy + 0.055) / 0.04) < 1.0 {
                h.mat = sunk;
            }
        }
        if e <= 0.0 {
            return false;
        }
        let lid = self.mood.lid;
        let (wide, low) = ((-lid).max(0.0), lid.max(0.0));
        let up = eb * e.powf(0.7) * (0.7 + 0.8 * wide - 0.55 * low);
        let lo = -eb * 0.6 * e * (1.0 + 0.3 * wide - 0.3 * low);
        if self.shut {
            if (dy + 0.012).abs() < 0.011 {
                h.mat = p.lash;
                return true;
            }
        } else if dy < up && dy > lo {
            let r = (at.ax - apart + 0.002 - side).hypot((dy - 0.003 - look_y) / high) / size;
            let shine = if at.x < 0.0 {
                -apart - 0.014 * size
            } else {
                apart - 0.018 * size
            };
            let g = (at.x - shine - look_x).hypot(dy - 0.02 * size * high - look_y) / size;
            h.light = if dy > up - 0.016 { -0.22 } else { 0.0 };
            if g < 0.013 {
                h.mat = p.glint;
                h.light = 0.5;
            } else if r < 0.021 {
                h.mat = p.pupil;
                h.light = -0.1;
            } else if r < 0.043 {
                h.mat = p.iris;
                h.light += 0.14 - r * 2.0 + if dy < 0.0 { 0.12 } else { 0.0 };
            } else {
                h.mat = p.white;
            }
            return true;
        }
        if dy >= up && dy < up + 0.017 + 0.5 * self.lift + 0.012 * low {
            h.mat = p.lash;
            return true;
        }
        if dy >= up + 0.017 && dy < up + 0.055 {
            h.light -= 0.1;
        }
        if dy <= lo && dy > lo - 0.012 {
            h.light -= 0.16;
        }
        if self.age_lines > 0.1 && (dy - lo + 0.045).abs() < 0.01 {
            h.light -= 0.2 * self.age_lines;
        }
        false
    }

    /// An eye that is no more than a dot with a light in it; shut, a short line.
    fn dot(&self, at: Spot, [dx, dy]: [f64; 2], [wide, tall]: [f64; 2], h: &mut Hit) -> bool {
        let [look_x, look_y] = self.look;
        let s = if at.x < 0.0 { -1.0 } else { 1.0 };
        let x = (dx - s * look_x) / wide;
        let inside = if self.shut {
            x.abs() < 1.3 && dy.abs() < 0.01
        } else {
            x * x + ((dy - look_y) / tall).powi(2) < 1.0
        };
        if inside {
            let across = at.x - s * self.eye_at[0] - look_x + 0.3 * wide;
            let shine = !self.shut && across.hypot(dy - 0.45 * wide) < 0.32 * wide;
            h.mat = self.paints.pupil;
            h.light = if shine { 0.9 } else { -0.1 };
        }
        inside
    }

    /// Brows: short hairs that thin out to the side; the lines of a frown and of raised brows.
    fn brow(&self, at: Spot, h: &mut Hit) -> bool {
        let Spot { u, x, ax, y } = at;
        let mood = &self.mood;
        let stern = if self.stern { (ax - 0.16) * 0.35 } else { 0.0 };
        let own = &self.brows;
        // the two ends of a brow; between two that meet the line runs level over the nose
        let (inner, outer) = (own.apart, 0.07 + 0.192 * own.long);
        let along = ax.max(0.07);
        let by = y - 0.08 + self.eye_at[1]
            - 1.4 * self.lift
            - mood.brow_up * 0.032
            - mood.brow_in * (0.175 - ax) * 0.6
            - stern
            - own.slant * (along - 0.166) / 0.192
            + ((along - 0.15) / 0.1).powi(2) * own.arch;
        let wide = 0.0175
            * own.thick
            * self.thin
            * (1.0 - 0.55 * step(outer - 0.092, outer - 0.002, ax))
            * (0.55 + 0.45 * step(0.02, 0.07, ax))
            * (1.0 + own.bushy * 0.9 * (noise(u * 46.0, 7.0) - 0.35))
            * (1.0 + 0.45 * mood.brow_in.abs().min(1.0));
        let frown = (-mood.brow_in).max(0.0);
        if frown > 0.3 && ax > 0.022 && ax < 0.048 && y > 0.04 && y < 0.05 + 0.09 * frown {
            h.light -= 0.26 * frown;
        }
        if mood.brow_up > 0.45 && ax < 0.19 && (y - 0.19 - 0.01 * (x * 18.0).cos()).abs() < 0.007 {
            h.light -= 0.2 * mood.brow_up;
        }
        let hairs = ax > inner
            && ax < outer
            && by.abs() < wide
            && noise(u * 1.1 + by * 160.0, y * 50.0) > 0.22 - 0.1 * own.thick - 0.12 * own.bushy;
        if hairs {
            h.mat = self.paints.brow;
            h.light += (noise(u * 2.0, y * 80.0) - 0.5) * 0.2;
        }
        hairs
    }

    /// How far a place is above the line between the lips.
    fn mouth_line(&self, at: Spot) -> f64 {
        let [wide, _, curve] = self.mouth;
        let bend = curve + self.mood.curve * 0.05;
        let wd = wide * (1.0 + 0.14 * (-self.mood.curve).max(0.0));
        at.y + 0.327 - bend * ((at.x / wd).powi(2) * 1.5 - 0.35)
    }

    fn nose_and_lips(&self, at: Spot, my: f64, h: &mut Hit) -> bool {
        let Spot { x, ax, y, .. } = at;
        let p = &self.paints;
        let ny = self.nose.low;
        if ((ax - 0.026 - self.nose.wings * 0.25) / 0.011).hypot((y - ny + 0.042) / 0.0065)
            < self.nostril
        {
            h.light -= 0.3;
            return true;
        }
        let [wide, full, curve] = self.mouth;
        let bend = curve + self.mood.curve * 0.05;
        let wd = wide * (1.0 + 0.14 * (-self.mood.curve).max(0.0));
        let k = 1.0 - (x / wd) * (x / wd);
        if self.mood.curve < -0.3
            && ax > wd * 0.92
            && ax < wd * 1.2
            && (y + 0.327 - bend * 1.3 + (ax - wd) * 0.6).abs() < 0.008
        {
            h.mat = p.dark;
            return true;
        }
        if k <= 0.0 {
            return false;
        }
        let gap = 0.004 + 0.045 * self.open.min(1.0) * k;
        if my.abs() < gap + 0.0015 {
            // a closed mouth parts its lips by a shade of them, an open one shows the dark inside
            if self.open < 0.05 {
                h.mat = p.lip;
                h.light -= 0.26;
            } else {
                h.mat = p.dark;
            }
            return true;
        }
        let upper = gap + 0.006 + full * 1.05 * k.powf(0.6) * if ax < 0.018 { 0.8 } else { 1.0 };
        if my > 0.0 && my < upper {
            h.mat = p.lip;
            h.light -= 0.07;
            return true;
        }
        if my < 0.0 && my > -gap - 0.008 - full * 1.35 * k.powf(0.7) {
            h.mat = p.lip;
            h.light += 0.05;
            return true;
        }
        false
    }

    /// The bridge of the nose catches the light, and its sides lie in a little shade.
    fn bridge(&self, at: Spot, h: &mut Hit) {
        let Spot { ax, y, .. } = at;
        if y < self.nose.low - 0.02 || y > 0.03 {
            return;
        }
        if ax < 0.02 {
            h.light += 0.07;
        } else if ax < 0.05 {
            h.light -= 0.06;
        }
    }

    /// A scar, red cheeks and freckles.
    fn marks(&self, at: Spot, h: &mut Hit) -> bool {
        let Spot { u, x, ax, y } = at;
        if self.scar {
            let t = (y + 0.02) / -0.22;
            let sx = 0.255 + 0.05 * t + 0.006 * (t * 9.0).sin();
            if t > -0.6 && t < 1.0 && x > 0.0 {
                let q = (x - sx).abs();
                if q < 0.008 {
                    h.mat = self.paints.red;
                    h.light -= 0.05;
                    return true;
                }
                if q < 0.018 {
                    h.light += 0.08;
                }
            }
        }
        let grain = (noise(u * 0.4, y * 30.0) - 0.5) * 0.5;
        if self.flush && ((ax - 0.235) / 0.085).hypot((y + 0.135) / 0.06) + grain < 1.0 {
            h.mat = self.paints.rosy;
        }
        if self.freckles && ax < 0.3 && y < -0.04 && y > -0.21 {
            let (a, b) = ((x / 0.03).floor(), (y / 0.028).floor());
            let q = hash(a * 7.0 + b * 31.0);
            let dx = x / 0.03 - a - 0.2 - 0.6 * hash(a + b * 5.0);
            let dy = y / 0.028 - b - 0.2 - 0.6 * hash(a * 3.0 + b);
            if q > 0.45 && dx.hypot(dy) < 0.27 {
                h.mat = self.paints.spot;
            }
        }
        false
    }

    /// Lines of the years: brow, corners of the eyes, folds beside the nose.
    fn years(&self, at: Spot, h: &mut Hit) {
        let old = self.age_lines;
        if old <= 0.1 {
            return;
        }
        let Spot { x, ax, y, .. } = at;
        for (y0, s) in [(0.17, 1.0), (0.215, 0.9), (0.262, 0.6)] {
            if (y - y0 - 0.008 * (x * 22.0 + y0 * 40.0).sin()).abs() < 0.006 && ax < 0.22 * s {
                h.light -= 0.2 * old;
            }
        }
        let ny = self.nose.low;
        let fold = ax - 0.075 - (ny + 0.02 - y) * 0.42;
        if fold.abs() < 0.009 && y < ny + 0.02 && y > -0.36 {
            h.light -= 0.24 * old;
        }
        if ax > 0.26 && ax < 0.33 && ((y + 0.025).abs() - (ax - 0.25) * 0.45).abs() < 0.006 {
            h.light -= 0.18 * old;
        }
    }

    /// Where a beard grows on the cheeks: a shade of stubble, or skin under the locks.
    fn stubble(&self, at: Spot, my: f64, h: &mut Hit) {
        let Some([grown, shade]) = self.beard.skin(at.u.abs(), at.y) else {
            return;
        };
        if at.ax < 0.1 && my.abs() < 0.03 {
            return;
        }
        let n = noise(at.u * 1.6, at.y * 190.0);
        // the darker skin under a grown beard thins out at its edge as the hair does
        if grown > 0.2 + 0.6 * n {
            h.mat = self.paints.under;
            h.light += (n - 0.5) * 0.2;
            return;
        }
        let dark = self.beard.shade();
        let dense = shade * super::math::mix(0.25, 1.0, dark);
        if dense <= 0.05 {
            return;
        }
        if n > super::math::mix(0.82, 0.2, dense) {
            h.mat = self.paints.stub;
        }
        // a heavy stubble has darker points in it
        if n > super::math::mix(1.0, 0.45, (2.0 * dense - 1.0).max(0.0)) {
            h.mat = self.paints.under;
        }
        h.light += (n - 0.5) * 0.2 - 0.14 * dense;
    }
}
