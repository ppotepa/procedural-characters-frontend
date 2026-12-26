//! Cloth on the head: the coif, kerchief, headscarf and hood, what goes on from them over the shoulders, and a
//! bandage.
use super::build::{blend, Build};
use super::cloth::{reach, ridge, smooth_path, taut, Row};
use super::coat::{grain, grained};
use super::hair::{place, Hairline};
use super::hats::{bare, button, cap, colored, drawn, held, ribbon, Cloths};
use super::math::{
    add, apart, bump, clamp, dot, len, mix, mixv, mul, noise, step, sub, unit, Curve, RAD, V3,
};
use super::person::Over;
use super::scene::{Scene, Sheet, Stuff};
use super::trunk::axis;

pub(super) fn coif(scene: &mut Scene, b: &Build, c: &Cloths, low: Hairline) {
    let linen = drawn(scene, c.color, Stuff::Cloth, |u, v, hit| {
        grain(u, v, hit);
        if u.abs() < 1.6 || (u.abs() - 62.0).abs() < 1.6 {
            hit.light -= 0.14;
        }
        hit.light += (ridge(noise(u * 0.05, v * 3.0)) - 0.4) * 0.12;
    });
    cap(
        scene,
        b,
        (linen, "hat"),
        (16.0, 30.0),
        low,
        |d, lat, _, v| {
            // the ears lie under it
            let ear = 0.09 * bump(d - 94.0, 34.0) * bump(lat + 8.0, 30.0);
            1.1 + ear + 0.03 * bump(v - 0.93, 0.05) - 0.03 * step(0.97, 1.0, v)
        },
    );
    // the strap goes round the jaw, close enough in its places that no jaw comes out between them
    let strap = Curve::<3, 4>([
        [0.0, 74.0, -14.0],
        [1.0, 66.0, -32.0],
        [2.0, 48.0, -50.0],
        [3.0, 14.0, -66.0],
    ]);
    for s in [-1.0, 1.0] {
        let pts: [V3; 13] = std::array::from_fn(|i| {
            let [l, lat] = strap.at::<2>(i as f64 / 4.0);
            // it comes from the edge of the cap
            mul(
                b.skull.on(s * l, lat),
                mix(1.13, 1.055, step(0.0, 5.0, i as f64)),
            )
        });
        ribbon(scene, b, (c.felt, "hat"), &pts, 0.022, 0.3);
    }
    button(
        scene,
        b,
        c.felt,
        [0.0, -0.52, 0.2],
        [0.04, 0.03, 0.03],
        2.0,
        (6.0, 8.0),
    );
    for s in [-1.0, 1.0] {
        let pts = [
            [0.0, -0.53, 0.23],
            [s * 0.05, -0.62, 0.25],
            [s * 0.07, -0.74, 0.25],
        ];
        ribbon(scene, b, (c.felt, "hat"), &pts, 0.02, 0.3);
    }
}

/// A kerchief knotted at the back, or, with a `wrap`, a headscarf knotted under the chin.
pub(super) fn kerchief(
    scene: &mut Scene,
    b: &mut Build,
    c: &Cloths,
    low: Hairline,
    wrap: Option<f64>,
) {
    let spots = bare(
        scene,
        blend(c.color, [0xff, 0xf0, 0xd0], 0.5),
        Stuff::Cloth,
        1.4,
    );
    let cloth = drawn(scene, c.color, Stuff::Cloth, move |u, v, hit| {
        grain(u, v, hit);
        let (a, row) = ((u + 720.0) / 22.0, v * 7.0);
        let i = row.floor();
        let x = a + if i as i64 & 1 == 1 { 0.5 } else { 0.0 };
        if ((x - x.floor() - 0.5) * 1.3).hypot(row - i - 0.5) < 0.2 {
            hit.mat = spots;
        }
        if v > 0.95 {
            hit.light -= 0.12;
        }
    });
    let tied = wrap.is_none();
    let folds = b.who.style.folds;
    cap(
        scene,
        b,
        (cloth, "hat"),
        (20.0, 30.0),
        low,
        |d, lat, l, v| {
            let lie = ridge(noise(
                l * 0.03 + if tied { lat * 0.03 } else { 0.0 },
                lat * 0.02 + 3.0,
            ));
            let knot = if tied {
                0.05 * bump(d - 180.0, 30.0) * bump(lat + 10.0, 22.0)
            } else {
                0.0
            };
            1.135 + folds * 0.028 * (lie - 0.3) * step(0.1, 0.5, v) + knot
                - 0.025 * step(0.96, 1.0, v)
        },
    );
    let Some(down) = wrap else {
        button(
            scene,
            b,
            c.felt,
            [0.0, -0.03, -0.55],
            [0.065, 0.05, 0.045],
            2.4,
            (7.0, 10.0),
        );
        for s in [-1.0, 1.0] {
            let pts = [
                [0.0, -0.03, -0.56],
                [s * 0.08, -0.16, -0.6],
                [s * 0.12, -0.34, -0.6],
                [s * 0.13, -0.52, -0.58],
            ];
            ribbon(scene, b, (cloth, "hat"), &pts, 0.062, 0.3);
        }
        return;
    };
    hat_wrap(scene, b, cloth, down, 0.012, false);
    button(
        scene,
        b,
        c.felt,
        [0.0, -0.57, 0.305],
        [0.06, 0.05, 0.045],
        2.4,
        (7.0, 10.0),
    );
    for s in [-1.0, 1.0] {
        let pts = [
            [0.0, -0.57, 0.325],
            [s * 0.07, -0.72, 0.38],
            [s * 0.1, -0.92, 0.38],
        ];
        hanging(scene, b, cloth, &pts, 0.05);
    }
}

/// An end of cloth that hangs over the wrap: it keeps its way down and across, and where the wrap reaches further
/// forward than it was tied it lies on the wrap, so it does not go into what is on the chest.
fn hanging(scene: &mut Scene, b: &Build, mat: usize, pts: &[V3], wide: f64) {
    let Some(range) = b.wrapped.clone() else {
        return;
    };
    let [across, up, ahead] = b.k.f.chest;
    let placed: Vec<V3> = pts.iter().map(|p| place(b, *p)).collect();
    let width = wide * b.k.m.h;
    let (mut way, mut outs) = (Vec::new(), Vec::new());
    for p in smooth_path(&placed, 9) {
        let mut near = [(f64::MAX, 0.0, ahead); 3];
        for v in &scene.vertices[range.clone()] {
            let n = v.slope.map(f64::from);
            if dot(n, ahead) <= 0.0 {
                continue;
            }
            let d = sub(v.place(), p);
            let off = dot(d, across).powi(2) + dot(d, up).powi(2);
            if off < near[2].0 {
                near[2] = (off, dot(d, ahead), n);
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
        }
        let (mut sum, mut all, mut n) = (0.0, 0.0, [0.0; 3]);
        for (off, deep, slope) in near.into_iter().filter(|q| q.0 < f64::MAX) {
            let much = 1.0 / (off + 1e-6);
            (sum, all) = (sum + deep * much, all + much);
            n = add(n, mul(slope, much));
        }
        if all > 0.0 {
            // only ever forward, out of the cloth: drawn back it would go behind the chin
            let deep = (sum / all + width * 0.3 + 0.004).max(0.0);
            way.push(add(p, mul(ahead, deep)));
            outs.push(unit(n));
        }
    }
    scene.lock("hat", mat, &way, &outs, |_| width, 0.0, 0.3);
}

pub(super) fn hood(scene: &mut Scene, b: &mut Build, c: &Cloths, low: Hairline, wrap: Option<f64>) {
    let wool = drawn(scene, c.color, Stuff::Cloth, |u, v, hit| {
        grain(u, v, hit);
        hit.light += (noise(u * 0.8, v * 40.0) - 0.5) * 0.1;
        if apart(u, 180.0) < 1.6 {
            hit.light -= 0.16;
        }
    });
    let inside = grained(
        scene,
        blend(c.color, [0x12, 0x0c, 0x18], 0.5),
        Stuff::Cloth,
        1.0,
    );
    let folds = b.who.style.folds;
    cap(
        scene,
        b,
        (wool, "hat"),
        (22.0, 36.0),
        low,
        |d, lat, l, v| {
            1.2 + 0.32 * bump(d - 180.0, 34.0) * bump(lat - 22.0, 26.0)
                + folds * 0.03 * (ridge(noise(l * 0.03, lat * 0.03 + 8.0)) - 0.3)
                + 0.045 * bump(v - 0.94, 0.05)
                - 0.02 * step(0.98, 1.0, v)
        },
    );
    cap(
        scene,
        b,
        (inside, "hat lining"),
        (12.0, 24.0),
        |d| low(d) + 1.0,
        |_, _, _, _| 1.145,
    );
    if let Some(down) = wrap {
        hat_wrap(scene, b, wool, down, 0.016, true);
    }
}

/// How many steps round the body a wrap is measured in.
const ROUND_STEPS: usize = 40;

/// How much higher than its number says a row of the trunk lies: the rows near the neck move with the slope of the
/// shoulders. Taken at the side.
pub(super) fn rise(b: &Build, y: f64) -> f64 {
    let side = sub(b.trunk.at(90.0, y)[0], axis(&b.k, b.up, y));
    dot(side, b.k.f.chest[1])
}

/// Cloth from the head down round the neck and over the shoulders; a cloak goes over it.
pub(super) fn hat_wrap(
    scene: &mut Scene,
    b: &mut Build,
    mat: usize,
    mut low: f64,
    lift: f64,
    mut jag: bool,
) {
    if b.who.person.over == Over::Cloak {
        (low, jag) = (0.955, false);
    }
    let chest = b.k.f.chest;
    let rows: Vec<Row> = (0..=16)
        .map(|i| {
            let y = mix(1.07, low - 0.12, f64::from(i) / 16.0);
            // the rows of the trunk near the neck lie higher or lower than their number says: taken at the side
            let c = axis(&b.k, b.up, y);
            let c = add(c, mul(chest[1], rise(b, y)));
            let dirs = (0..=ROUND_STEPS)
                .map(|k| {
                    let angle = (k * 360 / ROUND_STEPS) as f64 - 180.0;
                    let s = sub(b.trunk.at(angle, y)[0], c);
                    unit(sub(s, mul(chest[1], dot(s, chest[1]))))
                })
                .collect();
            Row {
                y,
                c,
                x: chest[0],
                z: chest[2],
                dirs,
                ..Row::default()
            }
        })
        .collect();
    let worn = b.worn().map(|r| (r, 9.0));
    let sleeves = b.sleeves.iter().map(|r| (r.clone(), 0.22));
    let ranges: Vec<_> = worn.into_iter().chain(sleeves).collect();
    let mut need = reach(scene, &ranges, &rows, chest[1], |_| 0.17, false);
    for r in &mut need {
        taut(r, ROUND_STEPS, true);
    }
    let folds = b.who.style.folds;
    let start = scene.vertices.len();
    let under: &Build = b;
    scene.surf("hat wrap", mat, &Sheet::new(20.0, 40.0), |v, a, _, _| {
        let angle = a / RAD;
        let d = angle.abs();
        if v < 0.35 {
            let t = v / 0.35;
            let p = under.at(
                a.sin() * mix(0.36, 0.3, t),
                mix(-0.24 - 0.14 * bump(d, 50.0), -0.52, t),
                -0.03 + a.cos() * mix(if d < 90.0 { 0.34 } else { 0.44 }, 0.33, t),
            );
            let [on, n] = under.trunk.at(angle, 1.06);
            return mixv(p, add(on, mul(n, lift + 0.014)), step(0.45, 1.0, t));
        }
        let points = if jag {
            0.05 * (a * 7.0).cos() * step(0.8, 1.0, v)
        } else {
            0.0
        };
        let y = mix(1.06, low + points - 0.05 * bump(d, 50.0), (v - 0.35) / 0.65);
        let on = under.trunk.at(angle, y)[0];
        let c = axis(&under.k, under.up, y);
        let c = add(c, mul(chest[1], rise(under, y)));
        let q = sub(on, c);
        let flat = sub(q, mul(chest[1], dot(q, chest[1])));
        let i = clamp((1.07 - y) / (1.19 - low) * 16.0, 0.0, 15.999);
        let k = clamp(
            (angle + 180.0) / 360.0 * ROUND_STEPS as f64,
            0.0,
            ROUND_STEPS as f64 - 1e-6,
        );
        let (ai, bi) = (i as usize, k as usize);
        let (fu, fv) = (i - ai as f64, k - bi as f64);
        let out = mix(
            mix(need[ai][bi], need[ai][bi + 1], fv),
            mix(need[ai + 1][bi], need[ai + 1][bi + 1], fv),
            fu,
        );
        let r = len(flat).max(out)
            + lift * 0.6
            + 0.007
            + folds * 0.009 * ridge(noise(angle * 0.04, y * 4.0 + angle * 0.01));
        // as high as the cloth under it, which dips before the throat and is bowed behind
        let high = mul(chest[1], dot(q, chest[1]));
        add(add(c, high), mul(unit(flat), r))
    });
    b.wrapped = Some(start..scene.vertices.len());
}

pub fn bandage(scene: &mut Scene, b: &mut Build) {
    let blood = bare(scene, [0x8f, 0x2f, 0x2c], Stuff::Cloth, 1.3);
    scene.materials[blood].drawing = Some(Box::new(grain));
    let linen = drawn(scene, b.colors.linen, Stuff::Cloth, move |u, v, hit| {
        grain(u, v, hit);
        let y = v * 3.0 + 0.35 * (u * RAD * 2.0).sin();
        if y - y.floor() < 0.14 {
            hit.light -= 0.24;
        }
        let spread = (noise(u * 0.2, v * 9.0) - 0.5) * 0.5;
        if ((u + 48.0) / 15.0).hypot((v - 0.5) / 0.34) + spread < 1.0 {
            hit.mat = blood;
        }
    });
    let over_hat = colored(b.who.person.hat);
    let b: &Build = b;
    scene.surf("bandage", linen, &Sheet::new(6.0, 36.0), |v, a, _, _| {
        let [top, bottom] = held(a);
        let p = b.skull.on(a / RAD, mix(top, bottom, v));
        let g = if over_hat {
            1.06
        } else {
            1.16 - 0.025 * (2.0 * v - 1.0).powi(4)
        };
        b.at(p[0] * g, p[1] * g, p[2] * g)
    });
}
