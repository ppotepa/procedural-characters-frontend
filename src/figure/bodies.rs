//! What each work does with the body and the hands, and what stands there for it.
use super::actor::{Action, Actor};
use super::blow::{blow, At, Part};
use super::clothes::{Clothes, Coat};
use super::math::{
    add, app, bump, clamp, dot, len, mix, mixv, mul, step, sub, unit, Curve, ROUND, V3,
};
use super::pose::{Fingers, Pose, L, R};
use super::tools::reach_of;
use super::work::{
    self, clumsy, hand_for, line, own_lot, stray, Bench, Dough, Grasp, Measures, Sack, Stitch, Tool,
};
use std::f64::consts::{PI, TAU};

mod serve;
pub use serve::serve;
#[cfg(test)]
pub use serve::{EDGE, STRIP};

/// The places of the station of a work, from the body's measures, in the figure's own space.
fn station(action: Action, m: &Measures) -> Bench {
    let s = m.body.k;
    let far = |x: f64| m.off + x * s;
    match action {
        Action::Hammer => {
            let (z, top) = (far(0.31), 0.41 * s);
            Bench::Hammer {
                top,
                z,
                piece: [-0.035 * s, top + 0.016 * s, z],
                grip: [0.12 * s, top + 0.1 * s, z - 0.13 * s],
            }
        }
        Action::Dig => {
            let z = far(0.56);
            Bench::Dig {
                at: [-0.04 * s, 0.0, z],
                spot: [-0.05 * s, 0.02 * s, z],
            }
        }
        Action::Chop => {
            // under a very big head the arms reach less far
            let z = far(0.67) - (m.body.h - 0.28).max(0.0);
            Bench::Chop {
                z,
                stump: 0.17 * s,
                top: 0.36 * s,
                spot: [-0.01 * s, 0.357 * s, z],
            }
        }
        Action::Saw => {
            let (z, top) = (far(0.36), 0.4 * s);
            Bench::Saw {
                z,
                top,
                cut: [-0.07 * s, top, z],
            }
        }
        Action::Tend => {
            let z = far(0.32);
            Bench::Tend {
                z,
                top: 0.465 * s,
                dough: [0.0, 0.465 * s, z + 0.005],
            }
        }
        Action::Sew => Bench::Sew {
            stitch: [
                0.012,
                m.body.hip_y + m.body.trunk * 0.5,
                m.depth + 0.085 * s,
            ],
        },
        _ => Bench::Haul,
    }
}

/// The work as it is at this moment: the places, the body, the hands and what is in them.
pub fn work(p: &mut Pose, who: &Actor, m: &Measures, beat: f64, clock: f64) {
    let bench = station(who.action, m);
    p.work.get_or_insert_default().bench = Some(bench);
    let time = [beat, clock];
    match bench {
        Bench::Hammer { piece, grip, .. } => hammer(p, who, m, piece, grip, time),
        Bench::Dig { spot, .. } => dig(p, who, m, spot, time),
        Bench::Chop { spot, .. } => {
            blow(p, who, m, At::Block, spot, time);
            work::look(p, m, spot);
        }
        Bench::Saw { z, top, cut } => saw(p, who, m, [z, top], cut, beat),
        Bench::Tend { z, top, dough } => tend(p, who, m, [z, top], dough, beat),
        Bench::Sew { stitch } => sew(p, who, m, stitch, time),
        Bench::Haul => haul(p, who, m, beat),
    }
}

/// What a work adds to the body: hips (down or up, forward, aside), the bow of spine, chest and head, and how chest
/// and head turn.
#[derive(Default)]
struct Lean {
    hip: f64,
    fwd: f64,
    side: f64,
    spine: f64,
    chest: f64,
    turn: f64,
    head: f64,
    look: f64,
}
fn lean(p: &mut Pose, by: Lean) {
    p.hip = add(p.hip, [by.side, by.hip, by.fwd]);
    p.spine[0] += by.spine;
    p.chest[0] += by.chest;
    p.chest[1] += by.turn;
    p.head[0] += by.head;
    p.head[1] += by.look;
}
fn stance(p: &mut Pose, [left, right]: [[f64; 2]; 2]) {
    p.foot = [left, right].map(|[out, ahead]| [out, 0.0, ahead, 0.0]);
}

/// The tongs hand holds still, and turns the piece a little every few blows.
fn hammer(p: &mut Pose, who: &Actor, m: &Measures, piece: V3, grip: V3, time: [f64; 2]) {
    let (s, bad, beat) = (m.body.k, clumsy(who), time[0]);
    let chain = blow(p, who, m, At::Anvil, piece, time);
    let turn = step(0.0, 0.5, own_lot(who, 406.0, beat) * 0.5 + 0.5);
    let left = add(
        grip,
        [
            0.0,
            0.008 * s * turn * clamp(1.0 - chain.v(Part::Tool), 0.0, 1.0)
                + 0.006 * bad * own_lot(who, 407.0, beat),
            0.004 * s * chain.give,
        ],
    );
    p.grip[L] = Some(left);
    let end = add(piece, [0.075 * s, -0.008 * s, 0.0]);
    p.work.get_or_insert_default().tongs = Some(end);
    p.fingers = [Some(Fingers::Round(sub(end, left))), None];
    work::reach(p, m, 0.3);
    work::look(p, m, piece);
}

/// The blade is in the ground: a pull toward the body drags the earth, then it is levered out.
fn dig(p: &mut Pose, who: &Actor, m: &Measures, spot: V3, time: [f64; 2]) {
    let s = m.body.k;
    let chain = blow(p, who, m, At::Earth, spot, time);
    let pull = step(0.04, 0.36, chain.s) * (1.0 - step(0.4, 0.72, chain.s));
    let drag = [-0.01 * s * pull, 0.008 * s * pull, -0.085 * s * pull];
    p.grip[R] = p.grip[R].map(|g| add(g, drag));
    p.aim = p.aim.map(|a| add(a, drag));
    p.hip[2] -= 0.05 * pull;
    p.hip[1] -= 0.015 * pull;
    p.spine[0] -= 0.1 * pull;
    work::near(p, m);
    work::look(p, m, spot);
}

/// Pushed from the shoulder, strong and slower; drawn back light and quicker. Now and then the dust is blown off or
/// the saw is set anew.
fn saw(p: &mut Pose, who: &Actor, m: &Measures, [z, top]: [f64; 2], cut: V3, beat: f64) {
    let (s, bad) = (m.body.k, clumsy(who));
    let (x, n) = (beat - beat.floor(), beat.floor());
    stance(p, [[0.14, 0.2], [0.16, -0.2]]);
    let r = who.lot(440.0, n);
    let blown = if r > 0.45 {
        step(0.56, 0.68, x) * (1.0 - step(0.86, 0.98, x))
    } else {
        0.0
    };
    let set = if r < -0.45 {
        step(0.6, 0.72, x) * (1.0 - step(0.84, 0.97, x))
    } else {
        0.0
    };
    let push = line(
        &[
            (0.0, 0.03, Some(0.4)),
            (0.08, 0.09, None),
            (0.25, 0.5, None),
            (0.45, 0.93, None),
            (0.57, 1.0, Some(0.0)),
            (0.74, 0.62, None),
            (0.9, 0.08, None),
            (1.0, 0.03, Some(0.4)),
        ],
        x,
    );
    let lead = line(
        &[
            (0.0, 0.1, Some(1.2)),
            (0.12, 0.4, None),
            (0.4, 1.0, Some(0.0)),
            (0.62, 0.75, None),
            (0.82, 0.05, None),
            (1.0, 0.1, Some(1.2)),
        ],
        x,
    );
    let jerk = bad * 0.02 * (TAU * x * 3.0).sin() * bump(x - 0.3, 0.14);
    let reach = 1.0 - 0.16 * bad * (0.5 + 0.5 * who.lot(409.0, n));
    lean(
        p,
        Lean {
            hip: -0.09 - 0.025 * lead,
            fwd: -0.07 + 0.16 * lead,
            spine: 0.36 + 0.24 * lead + 0.12 * blown,
            chest: 0.1 + 0.11 * lead + 0.06 * blown,
            turn: -0.34 + 0.5 * lead,
            head: -0.02 + 0.1 * bad,
            look: -0.06,
            side: 0.0,
        },
    );
    p.shoulder[R] = [0.03 - 0.08 * push, -0.11 + 0.22 * push];
    let d = unit([0.15 + 0.05 * bad * own_lot(who, 410.0, beat), -0.66, 0.74]);
    let along = (0.2 + (0.16 - 0.32 * push) * reach + jerk) * s;
    let a = 0.2 * s;
    let f = reach_of(Tool::Saw).map_or(0.0, |[_, f]| f * s);
    let spot = add(cut, [0.012 * bad * own_lot(who, 411.0, beat), 0.0, 0.0]);
    let g = add(
        hand_for(spot, d, along, f),
        [-0.02 * s * set, 0.07 * s * set, 0.0],
    );
    work::hold(p, m, Grasp { g, d, a, f });
    p.grip[L] = Some([
        0.1 * s,
        top + 0.016 * m.hand + 0.004 + 0.012 * s * blown,
        z - 0.035 * s + 0.02 * s * blown,
    ]);
    p.fingers[L] = Some(Fingers::Flat([-0.3, 0.0, 1.0], [0.0, -1.0, 0.0]));
    work::reach(p, m, 0.6);
    work::look(p, m, add(cut, [0.0, 0.05 * s * (1.0 - blown), 0.0]));
    p.neck = add(p.neck, [0.25 * blown, 0.0, 0.0]);
}

/// The heels of the hands press down and away with straight arms, then fold the far edge back with bent elbows and
/// give the dough a quarter turn.
fn tend(p: &mut Pose, who: &Actor, m: &Measures, [z, table]: [f64; 2], dough: V3, beat: f64) {
    let (s, bad) = (m.body.k, clumsy(who));
    let (x, n) = (beat - beat.floor(), beat.floor());
    stance(p, [[0.1, 0.16], [0.12, -0.18]]);
    let knead = [
        (0.0, 0.3, Some(-2.0)),
        (0.14, 0.04, None),
        (0.3, 0.06, None),
        (0.48, 0.55, None),
        (0.66, 1.0, Some(0.0)),
        (0.76, 0.92, None),
        (0.9, 0.55, None),
        (1.0, 0.3, Some(-2.0)),
    ];
    let at = |d: f64| line(&knead, ((x + d) % 1.0 + 1.0) % 1.0);
    let v = [at(-0.04 - 0.07 * bad), at(0.04 + 0.07 * bad)];
    let push = (v[0] + v[1]) / 2.0;
    let rock = at(0.05);
    let uneven = v[0] - v[1];
    let side = own_lot(who, 412.0, beat) * 0.4;
    // some rounds the dough is lifted and slapped down, in others a hand goes for flour
    let r = who.lot(421.0, n);
    let lifted = if r > 0.4 || r < -0.4 {
        line(
            &[
                (0.0, 0.0, Some(0.0)),
                (0.06, 0.0, Some(0.0)),
                (0.26, 1.0, Some(0.0)),
                (0.34, 0.92, None),
                (0.46, 0.0, Some(0.0)),
                (1.0, 0.0, Some(0.0)),
            ],
            x,
        )
    } else {
        0.0
    };
    let slap = if r > 0.4 { lifted } else { 0.0 };
    let dust = if r < -0.4 { lifted } else { 0.0 };
    lean(
        p,
        Lean {
            hip: -0.07 - 0.004 * rock,
            fwd: -0.035 + 0.012 * rock - 0.008 * slap,
            side: 0.006 * uneven + 0.004 * side,
            spine: 0.25 + 0.007 * rock - 0.04 * slap,
            chest: 0.1 + 0.004 * rock,
            turn: 0.3 * uneven + side * 0.14 + 0.2 * dust,
            head: 0.02 * bad,
            look: 0.0,
        },
    );
    p.shoulder[L] = [0.02 * (1.0 - v[1]), 0.09 * (v[1] - 0.5)];
    p.shoulder[R] = [0.02 * (1.0 - v[0]), 0.09 * (v[0] - 0.5)];
    let off = stray(who, beat);
    let lift = 0.15 * s * slap;
    let top = table + s * (0.05 - 0.018 * clamp(push, 0.0, 1.0)) + lift;
    let y = top + 0.014 * m.hand;
    let mut piece = Dough {
        at: add(dough, [0.0, 0.0, -0.03 * s * (1.0 - push)]),
        top,
        press: clamp(push, 0.0, 1.0),
        up: lift,
        turn: (n + step(0.08, 0.36, x)) * PI / 2.0,
    };
    for (w, n, aside) in [(0, R, -1.0), (1, L, 1.0)] {
        let u = clamp(v[w], 0.0, 1.0);
        let fold = (1.0 - u) * (1.0 - u);
        p.grip[n] = Some([
            aside * (0.06 * s + 0.04 * s * fold) + off[0] * 0.5,
            y + 0.085 * s * fold * (1.0 - step(0.0, 0.22, slap)) * step(0.2, 0.9, 1.0 - push),
            z - 0.155 * s + 0.14 * s * u + off[2] * 0.5 - 0.02 * s * slap,
        ]);
    }
    // slapped, the dough goes up with the hands that hold it
    let held = clamp(slap * 9.0, 0.0, 1.0);
    let [right, left] = [R, L].map(|n| p.grip[n].unwrap_or_default());
    piece.at[2] = mix(piece.at[2], (right[2] + left[2]) / 2.0 + 0.02 * s, held);
    p.work.get_or_insert_default().dough = Some(piece);
    if dust > 0.0 {
        let pile = [-0.17 * s, table + 0.04 * s, z + 0.06 * s];
        let rise = 0.05 * s * (PI * clamp(dust, 0.0, 1.0)).sin()
            + 0.012 * s * dust * (TAU * x * 9.0).sin();
        p.grip[R] = Some(add(mixv(right, pile, dust), [0.0, rise, 0.0]));
    }
    let down = -0.14 - 0.5 * slap;
    p.fingers[R] = Some(Fingers::Flat([0.18, down, 1.0], [0.0, -1.0, -0.12]));
    p.fingers[L] = Some(Fingers::Flat([-0.18, down, 1.0], [0.0, -1.0, -0.12]));
    if dust > 0.5 {
        p.fingers[R] = Some(Fingers::Curl(0.6));
    }
    work::reach(p, m, 0.0);
    work::look(p, m, add(dough, [0.0, 0.0, -0.03 * s]));
}

/// The phase at which the needle goes through.
const STITCH_AT: f64 = 0.66;

/// The needle goes through, the arm draws the thread out to its length, comes back slower and seeks the place; the
/// thread gets shorter until a new one is taken.
fn sew(p: &mut Pose, who: &Actor, m: &Measures, stitch: V3, [beat, clock]: [f64; 2]) {
    let (s, bad) = (m.body.k, clumsy(who));
    let h = beat - STITCH_AT;
    let n = h.floor();
    let x = h - n;
    let sec = clock + 30.0 * (who.lot(4.0, 0.0) + 1.0);
    stance(p, [[0.07, 0.07], [0.08, -0.05]]);
    let w = line(
        &[
            (0.0, 0.0, Some(0.0)),
            (0.07, 0.04, None),
            (0.36, 1.0, Some(0.0)),
            (0.47, 0.94, None),
            (0.76, 0.16, None),
            (0.88, 0.09, None),
            (1.0, 0.0, Some(0.0)),
        ],
        x,
    );
    let seek = bump(x - 0.86, 0.07) * (1.0 + bad);
    let used = (((n + ((who.lot(430.0, 0.0) + 1.0) * 3.0).floor()) % 6.0 + 6.0) % 6.0) / 5.0;
    let long = mix(0.48, 0.22, used) * (1.0 - 0.25 * bad * (who.lot(431.0, n) + 1.0) / 2.0);
    // now and then the work is held away to be looked at
    let see = if who.lot(432.0, n) > 0.45 {
        step(0.2, 0.46, x) * (1.0 - step(0.66, 0.93, x))
    } else {
        0.0
    };
    let away = [0.0, 0.09 * s * see, 0.09 * s * see];
    let breath = (sec * 1.9).sin();
    lean(
        p,
        Lean {
            spine: 0.05 + 0.014 * breath - 0.06 * see,
            chest: 0.06 + 0.04 * bad + 0.02 * breath,
            turn: -0.15 * w + 0.02 * who.drift(433.0, sec * 0.7),
            side: -0.022 * w + 0.012 * who.drift(434.0, sec * 0.45),
            hip: -0.006 * breath - 0.008 * w,
            fwd: -0.012 * w,
            ..Lean::default()
        },
    );
    p.shoulder[R] = [0.045 * w + 0.006 * breath, -0.03 * w];
    p.shoulder[L] = [0.006 * breath, 0.0];
    let work_at = add(stitch, away);
    let spot = add(work_at, mul(stray(who, beat), 0.55));
    let d = unit(mixv(
        [0.72, -0.34, 0.3],
        [0.9, 0.2, -0.1],
        clamp(w, 0.0, 1.0),
    ));
    let a = reach_of(Tool::Needle).map_or(0.0, |[a, _]| a * s);
    let shake = 0.006 * s * seek;
    let arc = add(
        mul([-0.58, 0.56, 0.6], long * s * w),
        [
            shake * (TAU * x * 7.0).sin(),
            shake * (TAU * x * 7.0).cos(),
            0.35 * long * s * (PI * clamp(w, 0.0, 1.0)).sin(),
        ],
    );
    let g = add(hand_for(spot, d, a, 0.0), arc);
    work::hold(p, m, Grasp { g, d, a, f: 0.0 });
    // the left hand turns the cloth on between the stitches
    let roll = who.drift(435.0, h * 0.9) + 0.5 * (TAU * x).sin();
    let left = [
        0.085 * s + 0.012 * s * roll * (PI * x).sin(),
        stitch[1] - 0.018 * s
            + 0.014 * s * (PI * x).sin().powi(2)
            + 0.006 * bad * own_lot(who, 413.0, beat),
        stitch[2] - 0.008,
    ];
    p.grip[L] = Some(add(left, away));
    p.work.get_or_insert_default().stitch = Some(Stitch {
        at: work_at,
        need: spot,
        slack: 1.0 - w,
    });
    p.fingers = [
        Some(Fingers::Round([-0.9, 0.25 + 0.3 * roll, 0.2])),
        Some(Fingers::Round(d)),
    ];
    work::near(p, m);
    let needle = add(g, mul(d, a));
    work::look(p, m, mixv(work_at, needle, 0.6 * clamp(w, 0.0, 1.0)));
    p.neck = add(p.neck, [0.14 + 0.1 * bad - 0.1 * see, 0.0, 0.0]);
    p.head = add(
        p.head,
        [
            0.1 - 0.1 * see,
            0.04 * who.drift(436.0, sec * 0.5),
            0.05 * see,
        ],
    );
}

/// A filled sack: narrow at the neck, sagging wide and flat below. By the share from the top down, how wide it is.
const SACK: Curve<2, 7> = Curve([
    [-0.0, 0.2],
    [-0.14, 0.42],
    [-0.34, 0.76],
    [-0.62, 1.02],
    [-0.82, 1.06],
    [-0.94, 0.82],
    [-1.0, 0.0],
]);
/// A place on a sack of half sizes `size`, `v` from the top down, `a` round it (0: the front).
pub fn sack_at(size: V3, v: f64, a: f64) -> V3 {
    let [wide] = SACK.at::<1>(-v);
    let q = |x: f64| x.abs().powf(0.82).copysign(x);
    [
        q(a.sin()) * wide * size[0],
        size[1] * (1.0 - 2.0 * v.powf(1.15)),
        q(a.cos()) * wide * size[2],
    ]
}

/// A sack in both arms before the chest; `beat` gives its swing, and now and then it is hitched up with a jerk.
fn haul(p: &mut Pose, who: &Actor, m: &Measures, beat: f64) {
    let (s, w, t) = (m.body.k, who.style.weight, who.phase);
    let n = beat.floor();
    let x = beat - n;
    let on = if who.lot(441.0, n) > 0.2 { 1.0 } else { 0.0 };
    let (dip, jerk) = (on * bump(x - 0.3, 0.1), on * bump(x - 0.52, 0.09));
    lean(
        p,
        Lean {
            spine: -0.21 + 0.02 * (4.0 * PI * (t - 0.12)).cos() - 0.07 * jerk,
            chest: -0.14,
            head: 0.3,
            hip: -0.012 + (-0.05 * dip + 0.025 * jerk) * w,
            ..Lean::default()
        },
    );
    p.pelvis[0] += -0.06;
    for foot in &mut p.foot {
        foot[0] += 0.055;
    }
    p.shoulder = [[-0.08, 0.01]; 2];
    let k = m.skeleton(p);
    let chest = k.f.chest;
    let size = [0.108 * s * m.body.w.min(1.25), 0.108 * s, 0.062 * s];
    let stout = match Clothes::of(who.person.outfit).coat {
        Coat::Plate => 0.03,
        Coat::Mail => 0.022,
        _ => 0.008,
    } + 0.012 * (m.body.w - 1.0).max(0.0);
    // the sack comes a moment after the body: it sinks as each step lands and swings a little to the side
    let swing = [
        0.012 * s * w * (ROUND * (t - 0.2)).sin(),
        s * w * (-0.017 * (4.0 * PI * (t - 0.17)).cos() - 0.012 * dip + 0.055 * jerk),
        0.008 * s * jerk,
    ];
    let ahead = m.depth + 0.096 * s + stout + 0.07 * (m.body.wide - m.body.w).max(0.0);
    let before = app(&chest, [0.0, -0.27 * m.body.trunk, ahead]);
    let mut at = add(add(k.j.chest, before), swing);
    // hands under the bottom of the sack, on its outer side
    for (n, side) in [(R, -1.0), (L, 1.0)] {
        let first = add(at, app(&chest, sack_at(size, 0.93, side * 1.15)));
        let shy = len(sub(k.j.shoulder[n], first)) - 0.9 * m.body.arm;
        let at0 = sack_at(size, 0.93, side * (1.15 + (14.0 * shy.max(0.0)).min(0.75)));
        let out = unit([
            at0[0] / size[0].powi(2),
            -0.7 / size[1],
            at0[2] / size[2].powi(2),
        ]);
        p.grip[n] = Some(add(at, app(&chest, add(at0, mul(out, 0.018 * m.hand)))));
    }
    let near = closer(p, &k.j.shoulder, &chest, m);
    at = add(at, near);
    p.grip = p.grip.map(|g| g.map(|g| add(g, near)));
    p.work.get_or_insert_default().sack = Some(Sack {
        at,
        frame: chest,
        size,
    });
    let flat = |way: V3, look: V3| Some(Fingers::Flat(app(&chest, way), app(&chest, look)));
    p.fingers = [
        flat([-0.75, 0.25, 0.6], [-0.55, 0.8, -0.2]),
        flat([0.75, 0.25, 0.6], [0.55, 0.8, -0.2]),
    ];
}

/// Short arms hold the sack closer, never back into the body: up instead.
fn closer(p: &Pose, shoulders: &[V3; 2], chest: &[V3; 3], m: &Measures) -> V3 {
    let mut near = [0.0; 3];
    let ahead = chest[2];
    for _ in 0..5 {
        for n in [R, L] {
            let d = sub(shoulders[n], add(p.grip[n].unwrap_or_default(), near));
            let over = (len(d) - 0.98 * m.body.arm).max(0.0);
            near = add(
                near,
                add(mul(unit(d), 0.8 * over), mul(chest[1], 0.5 * over)),
            );
            near = sub(near, mul(ahead, (dot(near, ahead) + 0.006).min(0.0)));
        }
    }
    near
}
