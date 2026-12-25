//! Serving at a counter: four movements of the hands on its top, one a cycle, each from the same pose and back to it.
use super::{lean, stance, Lean};
use crate::figure::actor::Actor;
use crate::figure::math::{add, clamp, len, mix, mixv, mul, step, sub, V3};
use crate::figure::pose::{Fingers, Pose, L, R, SIDE};
use crate::figure::work::{self, line, Measures};
use std::f64::consts::TAU;

/// How far before the feet the near edge of the counter is, in heights of a grown person.
pub const EDGE: f64 = 0.25 / 1.75;
/// How far beyond the edge the hands go on the top, in the same heights: goods stand further in.
#[cfg(test)]
pub const STRIP: f64 = 0.11;

/// Whoever serves stands at the counter with both hands on its edge, and in turn leans on it, wipes it, sets something
/// down and offers something over it. `top`: the top of the counter, in the body's own heights.
pub fn serve(p: &mut Pose, who: &Actor, m: &Measures, top: f64, beat: f64) {
    let (s, size) = (m.body.k, who.person.size());
    let (n, x) = (beat.floor(), beat - beat.floor());
    // a round of four cycles; the order of the movements is the person's own
    let cycle = n.rem_euclid(4.0);
    let first = ((who.lot(450.0, 0.0) + 1.0) * 2.0).floor().min(3.0);
    let way = if who.lot(451.0, 0.0) > 0.0 { 1.0 } else { -1.0 };
    let what = (first + way * cycle).rem_euclid(4.0) as u8;
    let lot = |channel: f64| who.lot(channel, cycle);
    // the time within a movement is uneven, its ends stay
    let t = x + 0.5 * lot(452.0) * x * (1.0 - x);
    let on = step(0.0, 0.24, t) * (1.0 - step(0.74, 1.0, t));
    let much = 1.0 + 0.12 * lot(453.0);

    stance(p, [[0.06, 0.04], [0.07, -0.05]]);
    let edge = EDGE / size;
    let rest_y = top + 0.014 * m.hand;
    // far enough on the top that the elbows do not have to go back far
    let rest_z = edge + 0.055 / size;
    let at = |side: f64, aside: f64| [side * aside * s, rest_y, rest_z];
    let mut grip = [at(SIDE[L], 0.085), at(SIDE[R], 0.085)];
    // the fingers point ahead and a little inward, the palms down
    let flat = |side: f64| [[-0.18 * side, -0.05, 1.0], [0.0, -1.0, 0.0]];
    let mut hands = [flat(SIDE[L]), flat(SIDE[R])];
    let mut by = Lean {
        fwd: 0.015,
        spine: 0.09,
        chest: 0.03,
        head: -0.06,
        ..Lean::default()
    };
    let eyes = m.body.hip_y + m.body.trunk + m.body.neck + 0.3 * m.body.h;
    let mut gaze: V3 = [0.12 * who.drift(454.0, beat * 0.8), eyes, 1.3];
    match what {
        // weight on both hands, the head up
        0 => {
            by.fwd += 0.03 * on;
            by.spine += 0.05 * on;
            by.head -= 0.05 * on;
            by.side = 0.012 * on * lot(455.0);
        }
        // the right wipes the top in arcs, the left takes the weight
        1 => {
            let round = TAU * step(0.14, 0.86, t) * 2.0;
            let swing = round.sin() * on;
            grip[R][0] += 0.1 * s * much.min(1.0) * swing;
            grip[R][2] += 0.04 / size * (0.5 - 0.5 * (2.0 * round).cos()) * on;
            grip[L][0] += 0.03 * s * on;
            hands[R][0][0] += 0.25 * swing;
            by.side = 0.012 * on;
            by.spine += 0.08 * on;
            by.turn = 0.12 * swing;
            gaze = mixv(gaze, grip[R], on);
        }
        // both set something down: lifted, down to the top, let go and back
        2 => {
            let key = |high: f64, far: f64, close: f64| [high, far, close];
            let keys = [
                (0.0, key(0.0, 0.0, 0.0)),
                (0.24, key(1.0, 0.3, 1.0)),
                (0.48, key(0.0, 1.0, 1.0)),
                (0.6, key(0.0, 1.0, 1.0)),
                (0.74, key(0.12, 0.9, 0.0)),
                (1.0, key(0.0, 0.0, 0.0)),
            ];
            let [high, far, close] =
                std::array::from_fn(|i| line(&keys.map(|(at, k)| (at, k[i], Some(0.0))), t));
            for (n, hand) in grip.iter_mut().enumerate() {
                hand[0] -= SIDE[n] * 0.04 * s * close;
                hand[1] += 0.085 * s * much * high;
                hand[2] += 0.04 / size * far;
                // the palms face each other round what they hold
                hands[n] = [
                    mixv(hands[n][0], [-0.05 * SIDE[n], 0.0, 1.0], close),
                    mixv(hands[n][1], [-SIDE[n], -0.25, 0.0], close),
                ];
            }
            by.spine += 0.07 * far;
            by.head += 0.08 * close;
            gaze = mixv(gaze, mixv(grip[L], grip[R], 0.5), 0.7 * close);
        }
        // one hand stays, the other offers something over the counter and comes back
        _ => {
            let n = if lot(456.0) > 0.3 { L } else { R };
            let chest = (m.body.hip_y + 0.45 * m.body.trunk).max(top + 0.15);
            let up = 1.0 - (1.0 - on) * (1.0 - on);
            grip[n] = [
                mix(grip[n][0], SIDE[n] * 0.05 * s, on),
                mix(rest_y, chest, up),
                rest_z + 0.11 / size * much.min(1.0) * on * on,
            ];
            hands[n] = [
                mixv(hands[n][0], [-0.1 * SIDE[n], 0.0, 1.0], on),
                mixv(hands[n][1], [-0.3 * SIDE[n], 1.0, 0.0], on),
            ];
            by.spine += 0.05 * on;
            by.turn = -0.14 * SIDE[n] * on;
        }
    }
    lean(p, by);
    p.shoulder = [[0.0, 0.015]; 2];
    p.wrist = [[0.0; 2]; 2];
    p.grip = grip.map(Some);
    p.fingers = hands.map(|[way, palm]| Some(Fingers::Flat(way, palm)));
    work::reach(p, m, 0.45);
    within_reach(p, m, edge);
    work::look(p, m, gaze);
}

/// Short arms keep to the edge: the hand comes aside and back to it before it would leave the top, and only an arm
/// that cannot get there at all stays in the air before the counter.
fn within_reach(p: &mut Pose, m: &Measures, edge: f64) {
    let k = m.skeleton(p);
    let most = 0.96 * m.body.arm;
    for (n, grip) in p.grip.iter_mut().enumerate() {
        let Some(at) = grip else { continue };
        let from = k.j.shoulder[n];
        if len(sub(*at, from)) <= most {
            continue;
        }
        let left = |x: f64, y: f64| (most * most - x * x - y * y).max(0.0).sqrt();
        let up = at[1] - from[1];
        let aside = at[0] - from[0];
        at[2] = at[2].min((from[2] + left(aside, up)).max(edge));
        let ahead = at[2] - from[2];
        let room = left(ahead, up);
        at[0] = from[0] + clamp(aside, -room, room);
        let to = sub(*at, from);
        if len(to) > most + 1e-9 {
            *at = add(from, mul(to, most / len(to)));
        }
    }
}
