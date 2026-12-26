//! Beards and moustaches. A beard is one field over the jaw: each of the seven zones has a soft mask over longitude
//! and height, how long the hair is at a place is the longest of what the zones give it, and the mass on the jaw ends
//! in a taper where that goes to nothing. What is longer than the mass hangs from the chin as one closed body whose
//! lower edge follows the outline, and may end in plaits. The shade of stubble on the skin reads the same field.
use super::build::Build;
use super::clump::{clump, Shape, BUNDLE, COIL, CURL, PLAIN, SPAN};
use super::hair::{free, line as hat_line, place, plait};
use super::hairdo::{Moustache, Outline, Whiskers};
use super::lying::Fall;
use super::math::{
    add, app, bump, clamp, cross, dot, len, mix, mixv, mul, noise, step, sub, unit, RAD, V3,
};
use super::person::Hat;
use super::scene::{Scene, Sheet, Vertex};
use super::skull::{outside, Skull};

/// What the face shows of a beard: the darker skin under what is grown, and the shade of stubble.
#[derive(Clone, Copy, Debug)]
pub struct OnFace {
    whiskers: Whiskers,
}
impl OnFace {
    /// How much of a place on the face, `d` degrees round from the front and at height `y`, is under a grown beard
    /// and how much of it shows stubble, each 0 to 1; `None` for a face shaven clean.
    pub fn skin(&self, d: f64, y: f64) -> Option<[f64; 2]> {
        let w = &self.whiskers;
        if !w.grown() && w.shade <= 0.0 {
            return None;
        }
        let grown = if w.grown() { field(w, d, y).cover } else { 0.0 };
        let shade = if w.shade > 0.0 { shaded(w, d, y) } else { 0.0 };
        Some([grown, shade])
    }

    /// How dark the shade of stubble is.
    pub fn shade(&self) -> f64 {
        self.whiskers.shade
    }
}

pub fn on_face(whiskers: Whiskers) -> OnFace {
    OnFace {
        whiskers: clamped(whiskers),
    }
}

/// The measures held to their ranges.
fn clamped(w: Whiskers) -> Whiskers {
    let held = |x: f64, [a, b]: [f64; 2]| if x.is_finite() { clamp(x, a, b) } else { a };
    let long = |x: f64| held(x, Whiskers::LENGTH);
    Whiskers {
        lip: held(w.lip, Whiskers::LIP),
        wide: held(w.wide, Whiskers::WIDE),
        droop: held(w.droop, Whiskers::DROOP),
        patch: long(w.patch),
        chin: long(w.chin),
        jaw: long(w.jaw),
        cheeks: long(w.cheeks),
        burns: long(w.burns),
        neck: long(w.neck),
        high: held(w.high, Whiskers::HIGH),
        shade: held(w.shade, Whiskers::SHARE),
        curl: held(w.curl, Whiskers::SHARE),
        ..w
    }
}

/// How many times finer than on the head the strands of a beard are painted.
const STRANDS: f64 = 1.5;
/// The most a beard stands as a mass on the jaw, in head heights; what is longer hangs from the chin.
const MASS: f64 = 0.2;
/// The chin longer than this hangs below itself as one closed body; a patch longer than this as a small tuft.
const HANGS: f64 = 0.06;
const TUFT: f64 = 0.05;

/// Above this much curl the beard is painted with large curls, above this much with small ones, as the hair of the
/// head is.
const CURLED: f64 = 0.35;
const COILED: f64 = 0.75;

/// The paint of a beard too curly to show strands, if it is one.
fn grain(curl: f64) -> Option<f64> {
    if curl > COILED {
        Some(COIL)
    } else {
        (curl > CURLED).then_some(CURL)
    }
}

/// Where curls are painted: `across` and up, both in head heights.
fn curls(kind: f64, across: f64, up: f64) -> [f64; 2] {
    let fine = 1.2 / BUNDLE;
    [
        across * fine,
        kind + clamp(0.5 + up * fine / SPAN, 0.0, 1.0),
    ]
}

/// Round lobes of a size, 0 between them and 1 on top of one.
fn lobes(p: V3, size: f64) -> f64 {
    let q = p.map(|x| x / size);
    let cell = q.map(f64::floor);
    let mut top: f64 = 0.0;
    for n in 0..27 {
        let c = [
            cell[0] + f64::from(n % 3) - 1.0,
            cell[1] + f64::from(n / 3 % 3) - 1.0,
            cell[2] + f64::from(n / 9) - 1.0,
        ];
        let k = c[0] * 7.13 + c[1] * 31.77 + c[2] * 113.19;
        let at = [0.0, 3.7, 8.9].map(|j| 0.2 + 0.6 * noise(k + j, k * 0.37 + j));
        let d = len(sub(q, [c[0] + at[0], c[1] + at[1], c[2] + at[2]]));
        top = top.max((1.0 - (d / 0.85).powi(2)).max(0.0).sqrt());
    }
    top
}

/// How far what is worn on the head lies over a place of the face, 0 to 1: `p` is the place from the middle of the
/// head, `d` its degrees round from the front, `under` how far it is under the jaw. Hair there is not laid.
fn worn_over(hat: Hat, chin: f64, p: V3, d: f64, under: f64) -> f64 {
    // a beard that hangs from the chin is still seen there when the mail lies over all of its sides
    let long = step(0.06, 0.16, chin);
    let lat = (p[1] / len(p).max(1e-9)).clamp(-1.0, 1.0).asin() / RAD;
    // down to which latitude it comes; hoods and mail close round the face and the neck
    let edge = match hat {
        Hat::Hood => mix(47.0, -60.0, step(42.0, 62.0, d)),
        // a little back from its own edge: what lies just behind the edge still shows
        Hat::MailCoif => mix(40.0, mix(0.0, -60.0, long), step(50.0, 68.0, d)),
        Hat::Helmet => hat_line(d, 29.0, 0.0, -20.0),
        Hat::KettleHat => 17.0,
        _ => return 0.0,
    };
    let cap = step(edge - 7.0, edge - 1.0, lat);
    match hat {
        Hat::Hood => cap.max(step(0.2, 0.6, under)),
        _ => cap,
    }
}

/// The height of the lower edge of the jaw at a longitude away from the front.
fn edge(d: f64) -> f64 {
    mix(-0.47, -0.33, step(25.0, 90.0, d))
}

/// The height of the upper line of a beard on the cheeks.
fn line(d: f64, high: f64) -> f64 {
    0.5 * (mix(-31.0, high, step(20.0, 72.0, d)) * RAD).sin()
}

/// 1 outside the lips, 0 on them: the mouth stays free.
fn clear_of_mouth(d: f64, y: f64) -> f64 {
    step(0.85, 1.3, (d / 20.0).hypot((y + 0.332) / 0.043))
}

/// Where each zone lies, 0 to 1: patch, chin, jaw, cheeks, burns, neck. The sideburns reach lower the longer they are.
fn masks(w: &Whiskers, d: f64, y: f64) -> [f64; 6] {
    let e = edge(d);
    let big = clamp(w.patch / 0.2, 0.0, 1.0);
    let half = mix(6.0, 13.0, big);
    let patch = step(half + 4.0, half - 3.0, d)
        * step(-0.358, -0.376, y)
        * step(mix(-0.425, -0.47, big), mix(-0.392, -0.43, big), y);
    let chin = step(33.0, 20.0, d) * step(-0.35, -0.385, y);
    // a band along the edge of the jaw, which rises before the ear to the sideburn
    let band = step(e + 0.11, e + 0.06, y) * step(e - 0.09, e - 0.045, y) * step(98.0, 86.0, d);
    let riser =
        step(66.0, 76.0, d) * step(98.0, 86.0, d) * step(-0.02, -0.1, y) * step(e, e + 0.04, y);
    let top = line(d, w.high);
    let cheeks = step(top + 0.03, top - 0.02, y)
        * step(15.0, 27.0, d)
        * step(96.0, 84.0, d)
        * step(e - 0.03, e + 0.03, y);
    let low = mix(-0.04, -0.3, clamp(w.burns / 0.13, 0.0, 1.0));
    // the sideburn is widest at the temple and narrows to its end
    let half = mix(3.0, 11.0, step(low, 0.03, y));
    let burns = step(half + 6.0, half - 4.0, (d - 77.0).abs())
        * step(low - 0.045, low + 0.035, y)
        * step(0.095, 0.045, y);
    let burns = if flares(w) {
        burns.max(flared(w, low, d, y) * step(0.0, 0.15, w.flare))
    } else {
        burns
    };
    let neck = step(e + 0.04, e - 0.01, y) * step(84.0, 56.0, d);
    [patch, chin, band.max(riser), cheeks, burns, neck]
}

/// Whether the sideburns widen: only those that have a length.
fn flares(w: &Whiskers) -> bool {
    w.flare > 0.0 && w.burns > 0.0
}

/// How far forward a sideburn that flares reaches at its lower end, in degrees round from the front.
fn fore(w: &Whiskers) -> f64 {
    66.0 - 40.0 * w.flare
}

/// A sideburn that widens on its way down: its front runs forward over the cheek toward the corner of the mouth, and
/// its lower edge is round. `low`: the height of its lower end.
fn flared(w: &Whiskers, low: f64, d: f64, y: f64) -> f64 {
    let down = clamp((0.03 - y) / (0.03 - low), 0.0, 1.0);
    let front = mix(66.0, fore(w), down.powf(1.5));
    let back = 88.0;
    // the lower edge: lowest in the middle of its width, rising to both sides
    let aside = ((d - 0.5 * (fore(w) + back)) / (0.5 * (back - fore(w))))
        .abs()
        .min(1.2);
    let under = low - 0.01 + 0.08 * w.flare * aside.powi(4);
    step(front - 5.0, front + 4.0, d)
        * step(back + 6.0, back - 3.0, d)
        * step(under - 0.04, under + 0.03, y)
        * step(0.095, 0.045, y)
}

/// What the zones give a place of the jaw.
#[derive(Clone, Copy)]
struct Place {
    /// Whether hair grows there, 0 to 1.
    cover: f64,
    /// How long it is there.
    long: f64,
    /// How much of that is the chin's.
    chin: f64,
}

fn field(w: &Whiskers, d: f64, y: f64) -> Place {
    let [patch, chin, jaw, cheeks, burns, neck] = masks(w, d, y);
    let mut zones = vec![
        (w.patch, patch),
        (w.chin, chin),
        (w.jaw, jaw),
        (w.cheeks, cheeks),
        (w.burns, burns),
        (w.neck, neck),
    ];
    // a moustache and a beard join at the corners of the mouth, as far as they are let
    if w.lip > 0.0 && w.join > 0.0 {
        let corner = step(16.0, 21.0, d) * step(37.0, 29.0, d) * step(-0.262, -0.29, y);
        zones.push((
            w.chin.max(w.cheeks).min(0.12) * w.join,
            corner * step(-0.43, -0.39, y),
        ));
    }
    let (mut cover, mut long) = (0.0_f64, 0.0_f64);
    for (length, mask) in zones {
        let grows = mask * clamp(length / 0.025, 0.0, 1.0);
        cover = cover.max(grows);
        long = long.max(length * mask);
    }
    let free_lips = clear_of_mouth(d, y);
    Place {
        cover: cover * free_lips,
        long: long * free_lips,
        chin: w.chin * chin * free_lips,
    }
}

/// Where stubble shows: everywhere a beard would grow, and the upper lip.
fn shaded(w: &Whiskers, d: f64, y: f64) -> f64 {
    let all = Whiskers { burns: 0.1, ..*w };
    let [patch, chin, jaw, cheeks, burns, neck] = masks(&all, d, y);
    let lip = step(29.0, 20.0, d) * step(-0.232, -0.262, y) * step(-0.345, -0.31, y);
    let front = step(36.0, 22.0, d) * step(-0.34, -0.37, y);
    let neck = if w.neck > 0.0 { neck } else { 0.0 };
    [patch, chin, jaw, cheeks, burns, neck, lip, front]
        .into_iter()
        .fold(0.0, f64::max)
        * clear_of_mouth(d, y)
}

pub fn beard(scene: &mut Scene, b: &mut Build) {
    let b: &Build = b;
    let w = clamped(b.who.person.whiskers);
    if w.grown() {
        mass(scene, b, &w);
    }
    let hung = (w.chin > HANGS).then(|| hanging(scene, b, &w));
    if w.patch > TUFT {
        tuft(scene, b, &w);
    }
    if w.lip > 0.0 {
        moustache(scene, b, &w);
    }
    let plaits = w.plaits.min(2);
    if plaits > 0 && w.grown() {
        let from = hung.unwrap_or(-0.5).min(-0.5);
        let asides: &[f64] = if plaits == 1 { &[0.0] } else { &[-1.0, 1.0] };
        for s in asides {
            let x = s * 0.085;
            let z = 0.38 - 0.02 * s.abs();
            let path = [
                [x * 0.7, from + 0.08, z],
                [x, from - 0.08, z + 0.04],
                [x * 1.15, from - 0.36, z + 0.04],
            ];
            let r = if plaits == 1 { 0.075 } else { 0.058 };
            plait(scene, b, &path, r, 2.6, false);
        }
    }
}

/// The turns of a mass of hair: at the front closer together than at the sides, for the mouth.
fn columns() -> Vec<f64> {
    let mut half = vec![0.0];
    let mut l = 0.0_f64;
    while l < 100.0 {
        l += if l < 34.0 { 4.0 } else { 6.0 };
        half.push(l.min(100.0));
    }
    let mut all: Vec<f64> = half.iter().skip(1).rev().map(|x| -x).collect();
    all.extend(half);
    all
}

/// Where each column of the mass lies across the strands. On the chin they are counted by the turn round the face; on
/// the cheek, where hair is short, the count all but stands and only goes a little to and fro from one column to the
/// next, so that the strands are fine and faint and no broad ribs run along the jaw.
fn across(lons: &[f64]) -> Vec<f64> {
    let middle = lons.len() / 2;
    let mut half = vec![0.0];
    let mut at = 0.0;
    for k in 1..=middle {
        let d = lons[middle + k];
        let calm = step(24.0, 48.0, d);
        at += (d - lons[middle + k - 1]) * RAD * mix(STRANDS / BUNDLE, 2.5, calm);
        let to_and_fro = if k % 2 == 0 { 0.3 } else { -0.3 };
        half.push(at + calm * to_and_fro * (0.6 + 0.8 * noise(d * 0.37, 5.0)));
    }
    let mut all: Vec<f64> = half.iter().skip(1).rev().map(|x| -x).collect();
    all.extend(half);
    all
}

/// The upper end of a column of the mass: the line on the cheek, rising before the ear to where the sideburn or the
/// strap of the jaw begins.
fn upper(w: &Whiskers, d: f64) -> f64 {
    let cheek = line(d, w.high);
    let strap = mix(
        cheek,
        -0.05,
        step(62.0, 74.0, d) * clamp(w.jaw / 0.025, 0.0, 1.0),
    );
    let top = mix(
        cheek.max(strap),
        0.07,
        step(56.0, 68.0, d) * clamp(w.burns / 0.015, 0.0, 1.0),
    );
    if !flares(w) || d >= 66.0 {
        return top;
    }
    // before the sideburn the column begins where the front of the flare passes it
    let low = mix(-0.04, -0.3, clamp(w.burns / 0.13, 0.0, 1.0));
    let down = clamp((66.0 - (d + 4.0)) / (66.0 - fore(w)), 0.0, 1.0).powf(1.0 / 1.5);
    let flare = mix(0.03, low, down);
    mix(top, top.max(flare), step(0.0, 0.15, w.flare))
}

/// The beard on cheeks, jaw and chin as one mass: the skin moved out by how long the hair is there.
fn mass(scene: &mut Scene, b: &Build, w: &Whiskers) {
    let (head, skull) = (b.k.f.head, &b.skull);
    // rows down the face from the upper line to the edge of the jaw, then three that go under it to the throat
    const ROWS: usize = 19;
    const UNDER: usize = 3;
    let hat = b.who.person.hat;
    let lons = columns();
    let nc = lons.len();
    let nr = ROWS + UNDER;
    let sheet = Sheet {
        rows_at: Some((0..nr).map(|r| r as f64).collect()),
        cols_at: Some(lons.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let mut bare = Vec::with_capacity(nr * nc);
    let mut outward = Vec::with_capacity(nr * nc);
    let mut heights = Vec::with_capacity(nr * nc);
    let made = scene.triangles.len();
    let start = scene.surf("beard", b.mats.beard, &sheet, |_, _, r, c| {
        let lon = lons[c];
        let d = lon.abs();
        // the first row lies just over the upper line and the second just under it, so that the line is the mesh's own
        let top = upper(w, d);
        let bottom = (edge(d) - 0.03).max(-0.494);
        let on_skull = |y: f64| skull.on(lon, (2.0 * y).asin() / RAD);
        let (p, y, under) = if r < ROWS {
            let y = if r == 0 {
                top + 0.022
            } else {
                mix(top - 0.016, bottom, (r - 1) as f64 / (ROWS - 2) as f64)
            };
            (on_skull(y), y, 0.0)
        } else {
            let t = (r - ROWS + 1) as f64 / UNDER as f64;
            // straight in toward the neck, a little lower: the underside of a beard is all but level
            let jaw = on_skull(bottom);
            let k = (0.205 / jaw[0].hypot(jaw[2] + 0.04)).min(1.0);
            let lower = 0.02 + 0.9 * w.neck.min(0.15) * step(80.0, 40.0, d);
            // hair of the neck stands out from it as one low wedge
            let wedge = step(84.0, 56.0, d) * clamp(w.neck / 0.025, 0.0, 1.0);
            let k = k + wedge * 0.3 * w.neck.min(0.15) / jaw[0].hypot(jaw[2] + 0.04).max(0.1);
            let lower = lower + wedge * 0.35 * w.neck.min(0.15);
            let throat = [jaw[0] * k, jaw[1] - lower, (jaw[2] + 0.04) * k - 0.04];
            (mixv(jaw, throat, t), bottom - 0.1 * t, t)
        };
        // under the jaw the beard wraps a little way and goes into the throat; a neck beard goes further
        let at = if under > 0.0 {
            let rim = field(w, d, bottom + 0.035);
            let grows = step(84.0, 56.0, d) * clamp(w.neck / 0.025, 0.0, 1.0);
            let wraps = rim.cover * step(0.4, 0.08, under);
            let downy = grows * step(1.05, 0.7, under);
            Place {
                cover: wraps.max(downy),
                long: if downy > wraps { w.neck } else { rim.long },
                chin: rim.chin,
            }
        } else {
            field(w, d, y)
        };
        let taper = step(0.0, 0.8, at.cover);
        let low = step(-0.36, -0.47, y);
        let aside = unit([p[0], -0.35, p[2] + 0.04]);
        let out = unit(mixv(
            unit([p[0], p[1] * 0.3 - 0.35 * low, p[2]]),
            aside,
            step(0.0, 0.6, under),
        ));
        // what grows under the jaw takes the light from before, as one low mass, not as the underside of the jaw
        let low_neck =
            step(0.0, 0.6, under) * clamp(w.neck / 0.025, 0.0, 1.0) * step(84.0, 56.0, d);
        let before = unit([p[0], -0.05, p[2] + 0.2]);
        outward.push(app(&head, unit(mixv(out, before, 0.65 * low_neck))));
        heights.push(y);
        bare.push(at.cover < 0.08);
        // lumps that neighbours share
        let lumps = 0.92 + 0.16 * noise(lon * 0.04 + 3.0, y * 8.0);
        let chin = at.chin.min(MASS);
        // curls swell in round lobes, larger on a longer beard, and stand further off
        let swell = if w.curl > 0.0 {
            let size = mix(0.075, 0.12, step(0.05, 0.3, at.long));
            let much = 0.022 + 0.1 * at.long.min(MASS);
            w.curl * (0.006 + much * (lobes(p, size) - 0.35))
        } else {
            0.0
        };
        // where it ends it goes into the skin, gradually
        let thick = mix(
            -0.012,
            (0.008 + 0.22 * at.long.min(MASS) + 0.04 * chin) * lumps + swell,
            taper,
        );
        // where a body hangs from the chin it is the chin's hair, and the mass under it lies flat: no rim round its top
        let covered = (1.0 - w.curl)
            * step(HANGS, HANGS + 0.08, w.chin)
            * step(30.0, 16.0, d)
            * step(-0.35, -0.39, y);
        let thick = mix(thick, thick.min(0.006), covered);
        let hatted = worn_over(hat, w.chin, p, d, under);
        if hatted > 0.9 {
            *bare.last_mut().expect("a place was just put") = true;
        }
        let mut q = add(p, mul(out, mix(thick, -0.014, hatted)));
        if w.outline == Outline::Square {
            // full corners
            let corner = bump(d - 30.0, 13.0) * low;
            q = add(q, mul(out, 0.2 * chin * corner));
        }
        free(b, outside(skull, q, mix(0.9, 1.02, taper)))
    });
    let strands = across(&lons);
    // the light takes it mostly as one with the head
    for (i, out) in outward.iter().enumerate() {
        let v = &mut scene.vertices[start + i];
        let mut n = v.slope.map(f64::from);
        if dot(n, *out) < 0.0 {
            n = mul(n, -1.0);
        }
        v.slope = unit(mixv(n, *out, 0.8)).map(|x| x as f32);
        let on = [
            strands[i % nc],
            PLAIN + clamp((-0.05 - heights[i]) / 0.5, 0.0, 1.0),
        ];
        let on = match grain(w.curl) {
            Some(kind) => curls(kind, lons[i % nc] * RAD * 0.36, heights[i]),
            None => on,
        };
        v.on = on.map(|x| x as f32);
    }
    // a beard is only where it grows: what lies wholly in the skin is none
    let grown: Vec<_> = scene
        .triangles
        .drain(made..)
        .filter(|t| t.of.iter().any(|&i| !bare[i as usize - start]))
        .collect();
    scene.triangles.extend(grown);
}

/// Points at equal steps along a way.
fn resample(way: &[V3], n: usize) -> Vec<V3> {
    let mut at = vec![0.0];
    for k in 1..way.len() {
        at.push(at[k - 1] + len(sub(way[k], way[k - 1])));
    }
    let long = at[at.len() - 1];
    let mut k = 0;
    (0..n)
        .map(|i| {
            let s = long * i as f64 / (n - 1) as f64;
            while k + 2 < way.len() && at[k + 1] < s {
                k += 1;
            }
            let t = clamp((s - at[k]) / (at[k + 1] - at[k]).max(1e-9), 0.0, 1.0);
            mixv(way[k], way[k + 1], t)
        })
        .collect()
}

/// What a beard of some length has below the chin: one closed, solid body that begins inside the chin, stands before
/// it and ends in the outline. Its front runs down and a little forward; front, back, sides and end meet, so that no
/// inside is seen. Gives the height its lowest point would have, hanging free.
fn hanging(scene: &mut Scene, b: &Build, w: &Whiskers) -> f64 {
    const ROWS: usize = 12;
    const COLS: usize = 20;
    let (h, head) = (b.k.m.h, b.k.f.head);
    // curls hang shorter and stand wider
    let drop = (w.chin - HANGS) * 0.95 * (1.0 - 0.28 * w.curl);
    let grow = step(HANGS, HANGS + 0.08, w.chin);
    let side = w.jaw.max(w.cheeks).min(0.2);
    let short = w.chin.min(MASS);
    let wide = (0.095 + 0.22 * side + 0.08 * short + 0.02 * drop.min(0.5))
        * mix(0.6, 1.0, grow)
        * (1.0 + 0.18 * w.curl)
        * if w.outline == Outline::Square {
            1.3
        } else {
            1.0
        };
    // half its depth
    let deep =
        (0.07 + 0.12 * short + 0.04 * side + 0.01 * drop.min(0.6)) * grow * (1.0 + 0.12 * w.curl);
    // curls on a short chin beard are as wide as the chin and lie close on it, not a ball before it
    let close = w.curl * step(0.35, 0.05, drop);
    let wide = wide * (1.0 + 0.25 * close);
    let deep = deep * (1.0 - 0.4 * close);
    // where its middle lies before the chin, so that its front stands before whatever grows there
    let middle = 0.335 + 0.09 * short - 0.03 * close;
    // how far each place across reaches below the chin, and how wide the beard is there on the way
    let reach = |x: f64| -> f64 {
        let x = x.abs();
        let share = match w.outline {
            Outline::Round => 1.0 - 0.42 * x * x,
            // full below, its corners round, rising toward the jaw
            Outline::Square => 1.0 - 0.1 * x * x - 0.3 * x.powi(6),
            Outline::Point => 1.2 - 0.8 * x,
            Outline::Fork => 0.5 + 0.7 * bump(x - 0.55, 0.28),
        };
        // curls end in no point and no straight line
        let share = mix(share, 1.0 - 0.3 * x * x, w.curl);
        (drop + 0.015) * share
    };
    let spread = |t: f64| -> f64 {
        match w.outline {
            Outline::Round => 1.0 + 0.1 * (t * 2.6).sin() - 0.45 * t.powi(3),
            Outline::Square => 1.04 - 0.1 * t - 0.16 * t.powi(4),
            Outline::Point => 1.02 - 0.8 * t.powf(1.5),
            Outline::Fork => 1.0 + 0.04 * t - 0.25 * t.powi(4),
        }
    };
    let mut ways: Vec<([Vec<V3>; 2], f64)> = Vec::with_capacity(COLS + 1);
    let mut lowest = 0.0_f64;
    for c in 0..=COLS {
        let x = ((c as f64 / COLS as f64 * 360.0 - 180.0) * RAD).sin();
        // the lower edge of curls is scalloped: every second column hangs a lobe
        let around = (c as f64 / COLS as f64 * 360.0 - 180.0) * RAD;
        let bottom =
            -0.5 - reach(x) - w.curl * (0.004 + 0.06 * drop.min(0.5)) * (10.0 * around).cos();
        lowest = lowest.min(bottom);
        let pts: Vec<V3> = (0..9)
            .map(|k| {
                let t = f64::from(k) / 8.0;
                // out of the chin at the top, then down before it and a little forward
                let swells = 1.0 + 0.16 * w.curl * (t * 13.0).sin();
                let across = x * wide * spread(t) * mix(0.75, 1.0, step(0.0, 0.3, t)) * swells;
                let forward = mix(0.3, middle, step(0.0, 0.2, t)) - 0.06 * x * x + 0.035 * t;
                free(
                    b,
                    [
                        across,
                        mix(-0.376, bottom, t) - 0.012 * x * x * (1.0 - t),
                        forward,
                    ],
                )
            })
            .collect();
        let out = app(&head, unit([x * 0.45, -0.05, 1.0]));
        let fall = Fall {
            gap: (0.75 * deep + 0.012) * h,
            part: 0.0,
        };
        let [way, outs] = b.lying.hang(&pts, &vec![out; pts.len()], fall);
        ways.push(([resample(&way, ROWS), resample(&outs, ROWS)], x));
    }
    let sheet = Sheet {
        rows_at: Some((0..ROWS).map(|r| r as f64 / (ROWS - 1) as f64).collect()),
        cols_at: Some(
            (0..=COLS)
                .map(|c| c as f64 / COLS as f64 * 360.0 - 180.0)
                .collect(),
        ),
        ..Sheet::new(0.0, 0.0)
    };
    let mut outward = Vec::with_capacity(ROWS * (COLS + 1));
    let start = scene.surf("beard", b.mats.beard, &sheet, |t, around, r, c| {
        let ([way, outs], x) = &ways[c];
        let (p, out) = (way[r], unit(outs[r]));
        let along = unit(sub(way[(r + 1).min(ROWS - 1)], way[r.saturating_sub(1)]));
        let across = unit(cross(along, out));
        let face = around.cos();
        // full in the middle, closed at the sides and at the end
        let full = (1.0 - t.powi(5)).max(0.0).sqrt() * step(0.0, 0.1, t);
        let lumps = 0.85 + 0.3 * noise(x * 3.3 + 7.0, t * 4.0);
        let lumps = if w.curl > 0.0 {
            let at = [x * wide, mix(-0.376, lowest, t), face * deep];
            lumps * (1.0 + mix(0.45, 0.9, step(0.1, 0.5, drop)) * w.curl * (lobes(at, 0.11) - 0.45))
        } else {
            lumps
        };
        let off = deep * h * full * lumps * if face > 0.0 { face } else { face * 0.75 };
        let way_out = add(mul(out, face), mul(across, around.sin() * -0.7));
        outward.push(unit(add(way_out, mul(along, step(0.6, 1.0, t)))));
        add(p, mul(out, off))
    });
    for (i, out) in outward.iter().enumerate() {
        let v = &mut scene.vertices[start + i];
        let mut n = v.slope.map(f64::from);
        if dot(n, *out) < 0.0 {
            n = mul(n, -1.0);
        }
        let (r, c) = (i / (COLS + 1), i % (COLS + 1));
        let x = ways[c].1;
        // the front takes the light as the mass on the chin does, so that the two read as one
        let around = (c as f64 / COLS as f64 * 360.0 - 180.0) * RAD;
        let radial = app(&head, unit([x * 0.45, -0.3, 1.0]));
        let merged = 0.8 * around.cos().max(0.0) * step(0.95, 0.55, r as f64 / (ROWS - 1) as f64);
        let mut n = unit(mixv(n, radial, merged));
        // the sides and the back take the light as the hair on the jaw beside them does, not as the inside of a cup
        let turned = step(0.6, -0.2, around.cos());
        let beside = app(&head, unit([x * 0.5, 0.3, 0.6]));
        n = unit(mixv(n, beside, 0.75 * turned));
        v.slope = n.map(|x| x as f32);
        // the strands run on from those of the mass: counted by the way round the face, shaded by the height
        let t = r as f64 / (ROWS - 1) as f64;
        let round = (x * wide / 0.36).atan();
        let y = mix(-0.376, lowest, t);
        let on = [
            round * STRANDS / BUNDLE,
            PLAIN + clamp((-0.05 - y) / 0.5, 0.0, 1.0),
        ];
        let on = match grain(w.curl) {
            Some(kind) => curls(kind, round * 0.36, y),
            None => on,
        };
        v.on = on.map(|x| x as f32);
    }
    lowest
}

/// A patch that has grown long: a flat, narrow tuft from under the lower lip, lying down the middle of the chin; what
/// is longer than the chin hangs from it.
fn tuft(scene: &mut Scene, b: &Build, w: &Whiskers) {
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    let long = (w.patch - TUFT).min(0.6);
    let grow = step(TUFT, TUFT + 0.08, w.patch);
    let half = mix(0.018, 0.05, clamp(long / 0.25, 0.0, 1.0)) * mix(0.5, 1.0, grow);
    // it lies over whatever grows on the chin
    let over = 0.008 + 0.15 * w.chin.min(MASS) + if w.chin > HANGS { 0.012 } else { 0.0 };
    // the front of the chin at a height, above where it turns under
    let skin = |y: f64| skull.on(0.0, (2.0 * y.max(-0.465)).asin() / RAD)[2];
    let pts: Vec<V3> = (0..8)
        .map(|k| {
            let t = f64::from(k) / 7.0;
            let y = -0.385 - (0.03 + 0.55 * long) * t;
            let z = skin(y) + over * step(0.0, 0.3, t) + 0.006;
            place(b, [0.0, y, z])
        })
        .collect();
    let outs = vec![app(&head, [0.0, 0.0, 1.0]); pts.len()];
    let shape = Shape {
        wide: half * h,
        head: h,
        thick: 0.35,
        blunt: 0.5,
        merged: 0.6,
        id: 420.0,
        kind: PLAIN,
    };
    clump(scene, "beard", b.mats.beard, &pts, &outs, shape);
}

/// A moustache: one clump to each side from under the nose, in the form that is named.
fn moustache(scene: &mut Scene, b: &Build, w: &Whiskers) {
    let (h, head, skull) = (b.k.m.h, b.k.f.head, &b.skull);
    let (lip, wide, droop) = (w.lip, w.wide, w.droop);
    let thick = lip.sqrt();
    if w.moustache == Moustache::Chevron {
        chevron(scene, b, w);
        return;
    }
    // half its width at the widest, how flat it is and how blunt its end
    let (half, flat, blunt) = match w.moustache {
        Moustache::Plain => (0.028, 0.75, 0.0),
        Moustache::Drooping => (0.025, 0.75, 0.0),
        Moustache::Walrus => (0.045, 0.8, 0.45),
        Moustache::Handlebar => (0.031, 0.9, 0.0),
        Moustache::Pencil => (0.014, 0.8, 0.2),
        Moustache::Horseshoe => (0.031, 0.7, 0.45),
        Moustache::Chevron | Moustache::Points => (0.04, 0.8, 0.0),
    };
    // ends that hang far are two locks on the sides of the chin, not threads
    let hangs = matches!(w.moustache, Moustache::Drooping | Moustache::Horseshoe);
    let long_ends = if hangs { step(0.2, 0.36, droop) } else { 0.0 };
    let blunt = blunt * (1.0 - long_ends);
    let half = mix(half, half.max(0.042 / thick.max(0.5)), long_ends);
    // over a beard the heavy one lies on it as one mass with it
    let heavy = if w.moustache == Moustache::Walrus {
        step(0.02, 0.1, w.chin.max(w.cheeks).max(w.jaw))
    } else {
        0.0
    };
    let flat = mix(flat, 0.5, heavy);
    // the points are thick only so far, so that their middle stays over the lips
    let flat = if w.moustache == Moustache::Points {
        0.35
    } else {
        flat
    };
    let thick = if w.moustache == Moustache::Points {
        thick.min(1.05)
    } else {
        thick
    };
    const POINTS: usize = 8;
    for s in [-1.0, 1.0] {
        // out from the middle along the skin, and up from the middle of the head; its far end is `wide` from the middle
        let out = |t: f64| 0.006 + (wide - 0.006) * t;
        let course = |t: f64| -> [f64; 2] {
            match w.moustache {
                Moustache::Plain => [out(t), -0.27 - 0.02 * t - (droop + 0.045) * t * t],
                Moustache::Drooping => {
                    let fall = (droop + 0.02) * step(0.3, 1.0, t).powf(1.2);
                    [out(t), -0.268 - 0.04 * t - fall]
                }
                Moustache::Walrus => [out(t), -0.278 - 0.016 * t - (droop + 0.025) * t * t],
                Moustache::Handlebar => {
                    let up = 0.02 - droop * 1.3;
                    let x = out(t);
                    // it dips only past the middle of the mouth
                    let dip = 0.034 * (t * 2.9).sin().max(0.0) * step(0.02, 0.09, x);
                    [x, -0.272 - dip + up * step(0.5, 1.0, t)]
                }
                Moustache::Pencil => [out(t), -0.284 - (droop + 0.02) * t * t],
                // one straight line from under the nose to the point
                Moustache::Points | Moustache::Chevron => {
                    [out(t), (-0.262 - 0.4 * droop * t).max(-0.375)]
                }
                Moustache::Horseshoe => {
                    // along the lip to the corner of the mouth, then straight down
                    let bottom = -0.37 - 0.33 * clamp(droop, 0.0, 0.4);
                    if t < 0.4 {
                        let u = t / 0.4;
                        [out(u), -0.272 - 0.04 * u * u]
                    } else {
                        let u = (t - 0.4) / 0.6;
                        [wide * (1.0 - 0.1 * u), mix(-0.312, bottom.max(-0.49), u)]
                    }
                }
            }
        };
        let (mut pts, mut outs): (Vec<V3>, Vec<V3>) = (Vec::new(), Vec::new());
        for k in 0..POINTS {
            let t = k as f64 / (POINTS - 1) as f64;
            let [x, y] = course(t);
            // the heavy one does not hang down over a beard
            let y = mix(y, y.max(-0.37), heavy);
            // below the lips the chin draws in; ends that hang far go in with it and keep to its sides, and none of them
            // under it
            let y = mix(y, y.max(-0.47), long_ends);
            let lat = (2.0 * y.max(mix(-0.33, -0.47, long_ends))).asin() / RAD;
            // the points run straight out to the side as seen from before; the others follow the cheek
            let straight = w.moustache == Moustache::Points;
            let lon = if straight && droop < 0.16 {
                beside(skull, x, lat)
            } else if long_ends > 0.0 {
                let mouth = round(skull, x, (2.0 * y.max(-0.33)).asin() / RAD);
                let sides = mouth.min(mix(65.0, 34.0, step(-0.34, -0.46, y)));
                mix(round(skull, x, lat), sides, long_ends)
            } else {
                round(skull, x, lat)
            };
            let r = skull.on(lon * s, lat);
            let u = unit([r[0], 0.0, r[2]]);
            // it lies on the lip, or on the beard that is there
            let at = field(w, lon, y);
            let on_beard = if at.cover > 0.1 {
                (0.008 + 0.22 * at.long.min(MASS)) * at.cover
            } else {
                0.0
            };
            let lies = if straight {
                0.55
            } else {
                mix(1.0, 0.45, long_ends * t)
            };
            let mut gap =
                0.004 + lies * (0.003 + 0.5 * half * thick * flat) * (1.0 - 0.7 * t * t) + on_beard;
            if w.moustache == Moustache::Handlebar {
                gap += 0.02 * step(0.55, 1.0, t);
            }
            let mut q = [r[0] + u[0] * gap, y, r[2] + u[2] * gap];
            if straight {
                // where the face turns away under them they go on, and leave it
                let line = skull.on(0.0, lat)[2] + gap - 0.7 * x * t.sqrt();
                let straight_out = [s * x.max(r[0].abs()), y, q[2].max(line)];
                // points that droop keep to the face, or they would hang in the air and shade the neck
                q = mixv(straight_out, q, step(0.08, 0.24, droop));
            }
            pts.push(place(b, q));
            outs.push(app(&head, if straight { [0.0, 0.0, 1.0] } else { u }));
        }
        let shape = Shape {
            wide: half * thick * h,
            head: h,
            thick: flat,
            blunt,
            merged: mix(0.45, 0.8, heavy),
            id: 300.0 + s,
            kind: PLAIN,
        };
        let start = scene.vertices.len();
        clump(scene, "beard", b.mats.beard, &pts, &outs, shape);
        // the points thin evenly from the middle on; so do the ends of a plain one that reaches far
        let thins = match w.moustache {
            Moustache::Points => 0.85,
            Moustache::Plain => step(0.24, 0.34, wide),
            _ => 0.0,
        };
        if thins > 0.0 {
            taper(&mut scene.vertices[start..], &pts, thins);
        }
        if w.curl > 0.0 {
            curly(&mut scene.vertices[start..], &pts, w.curl);
        }
    }
}

/// Curls on a clump: it swells in lobes below, past its middle part, and is painted as the beard is.
fn curly(vertices: &mut [Vertex], pts: &[V3], curl: f64) {
    let n = pts.len();
    for v in vertices {
        let t = clamp(f64::from(v.on[1]) - PLAIN, 0.0, 1.0);
        let x = t * (n - 1) as f64;
        let i = (x.floor() as usize).min(n - 2);
        let way = mixv(pts[i], pts[i + 1], x - i as f64);
        let mut at = v.at.map(f64::from);
        if at[1] < way[1] {
            let swell = 0.45 * curl * (t * 10.0).sin().abs() * step(0.2, 0.4, t);
            at = mixv(way, at, 1.0 + swell);
            v.at = at.map(|x| x as f32);
        }
        if let Some(kind) = grain(curl) {
            let across = f64::from(v.on[0]) * BUNDLE;
            v.on = curls(kind, across, t * 0.3).map(|x| x as f32);
        }
    }
}

/// Draws a clump in toward its way, so that its width falls evenly from the root to a point.
fn taper(vertices: &mut [Vertex], pts: &[V3], much: f64) {
    let n = pts.len();
    for v in vertices {
        let t = clamp(f64::from(v.on[1]) - PLAIN, 0.0, 1.0);
        let x = t * (n - 1) as f64;
        let i = (x.floor() as usize).min(n - 2);
        let way = mixv(pts[i], pts[i + 1], x - i as f64);
        let even = if t > 0.999 {
            1.0 / 2.4
        } else {
            (1.0 - t) / (1.0 - t.powf(2.4))
        };
        let at = mixv(way, v.at.map(f64::from), mix(1.0, even, much));
        v.at = at.map(|x| x as f32);
    }
}

/// How far round the face the skin lies that is so far from the middle, measured along the skin.
fn round(skull: &Skull, far: f64, lat: f64) -> f64 {
    let (mut lon, mut gone, mut last) = (0.0, 0.0, skull.on(0.0, lat));
    while lon < 110.0 {
        let next = skull.on(lon + 1.0, lat);
        let step = (next[0] - last[0]).hypot(next[2] - last[2]);
        if gone + step >= far {
            return lon + (far - gone) / step.max(1e-9);
        }
        (lon, gone, last) = (lon + 1.0, gone + step, next);
    }
    lon
}

/// How far round the face the skin lies that is so far to the side, as seen from before; no further than the cheek.
fn beside(skull: &Skull, far: f64, lat: f64) -> f64 {
    let mut lon = 0.0;
    while lon < 65.0 && skull.on(lon + 1.0, lat)[0] < far {
        lon += 1.0;
    }
    let (here, next) = (skull.on(lon, lat)[0], skull.on(lon + 1.0, lat)[0]);
    lon + clamp((far - here) / (next - here).max(1e-9), 0.0, 1.0)
}

/// A full, heavy moustache in one piece: it fills the upper lip from under the nose, is cut level over the mouth, and
/// past the corners its ends slant down and stop.
fn chevron(scene: &mut Scene, b: &Build, w: &Whiskers) {
    const COLS: usize = 16;
    const AROUND: usize = 8;
    let (head, skull) = (b.k.f.head, &b.skull);
    let thick = w.lip.sqrt();
    let grow = step(0.0, 0.2, w.lip);
    // its height in the middle, and how far it stands out
    let tall = (0.05 + 0.03 * thick) * mix(0.5, 1.0, grow);
    let deep = (0.022 + 0.034 * thick) * grow;
    let cols: Vec<f64> = (0..=COLS)
        .map(|c| c as f64 / COLS as f64 * 2.0 - 1.0)
        .collect();
    let sheet = Sheet {
        rows_at: Some((0..=AROUND).map(|r| r as f64).collect()),
        cols_at: Some(cols.clone()),
        ..Sheet::new(0.0, 0.0)
    };
    let mut on = Vec::with_capacity((AROUND + 1) * (COLS + 1));
    let start = scene.surf("beard", b.mats.beard, &sheet, |_, _, r, c| {
        let x = cols[c];
        let (s, k) = (x.signum(), x.abs());
        let far = k * w.wide;
        // the lower edge is level over the mouth and falls toward the end; the upper one slants down to meet it
        let fall = 0.45 * (w.droop + 0.05) * step(0.45, 1.0, k);
        // over curls its lower edge is lobed, past the middle of the mouth
        let lobed = w.curl * 0.014 * (k * 9.4).sin().abs() * step(0.3, 0.45, k);
        let low = -0.297 - fall - lobed;
        let high = tall * (1.0 - 0.38 * step(0.15, 1.0, k));
        let around = r as f64 / AROUND as f64 * std::f64::consts::TAU;
        let (sin, cos) = around.sin_cos();
        let y = low + high * (0.5 + 0.5 * sin.signum() * sin.abs().powf(0.6));
        let lat = (2.0 * y.max(-0.33)).asin() / RAD;
        let lon = round(skull, far, lat);
        let p = skull.on(lon * s, lat);
        let u = unit([p[0], 0.0, p[2]]);
        let at = field(w, lon, y);
        let on_beard = if at.cover > 0.1 {
            (0.008 + 0.22 * at.long.min(MASS)) * at.cover
        } else {
            0.0
        };
        // full below, going into the skin under the nose; the ends are thinner
        let full = (1.0 - 0.55 * k.powi(3)) * (1.0 - 0.35 * sin.max(0.0));
        let out = if cos > 0.0 {
            deep * cos.powf(0.6) * full
        } else {
            0.3 * deep * cos
        };
        // all of it stands clear of the lip and the foot of the nose
        let gap = 0.022 * grow + on_beard + out;
        on.push(match grain(w.curl) {
            Some(kind) => curls(kind, s * far, y),
            None => [
                s * far * STRANDS / BUNDLE + 320.0,
                PLAIN + clamp((-0.262 - y) / 0.12 + 0.3, 0.0, 1.0),
            ],
        });
        place(b, [p[0] + u[0] * gap, y, p[2] + u[2] * gap])
    });
    for (i, (v, on)) in scene.vertices[start..].iter_mut().zip(on).enumerate() {
        let (r, c) = (i / (COLS + 1), i % (COLS + 1));
        let (sin, cos) = (r as f64 / AROUND as f64 * std::f64::consts::TAU).sin_cos();
        let out = app(&head, unit([cols[c] * 0.6, sin, cos.max(-0.2) + 0.2]));
        let mut n = v.slope.map(f64::from);
        if dot(n, out) < 0.0 {
            n = mul(n, -1.0);
        }
        v.slope = unit(mixv(n, out, 0.5)).map(|x| x as f32);
        v.on = on.map(|x| x as f32);
    }
}
