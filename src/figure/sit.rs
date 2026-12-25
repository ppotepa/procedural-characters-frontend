//! A body on a seat: the pelvis on it, the thighs forward, the shins down and the feet flat, the trunk a little
//! forward, the hands on the thighs or on a table. What the standing body does with its head, its breath and, when it
//! talks, its right hand stays.
use super::actor::{Actor, Body};
use super::clothes::Clothes;
use super::math::{add, clamp, ease, mix, mixv, step, sub, unit, V3};
use super::pose::{Fingers, Pose, Skeleton, L, LEG, R, SIDE};

/// What a person sits on. Heights are over the floor, in heights of a grown person, as [`Actor::at`] counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    /// The top of the seat.
    pub top: f64,
    /// The top of the table before them, if there is one.
    pub table: Option<f64>,
    /// The right hand goes from the table to the mouth and back.
    pub eats: bool,
}

/// How far the hip joint lies over the seat it rests on, for a thigh of plain thickness.
pub(super) const BUTT: f64 = 0.055;
/// Where the hands lie on a table, before the middle of the hips.
const REACH: f64 = 0.19;

/// How far a thigh goes down from the seat to feet on the floor at most, as a share of its length.
const STEEP: f64 = 0.65;
/// By this much more the seat is so high that the legs hang as they like.
const HANGING: f64 = 0.15;
/// Where feet hang then: before the hips and under them, in lengths of a thigh.
const HANGS: [f64; 2] = [1.34, 1.04];

/// The height of the hips over the floor on this seat, in the body's own heights.
pub(super) fn hips(seat: &Seat, m: &Body, size: f64) -> f64 {
    seat.top / size + BUTT * m.thick
}

/// Puts a standing pose on the seat.
pub(super) fn seated(p: &mut Pose, who: &Actor, seat: &Seat) {
    let m = Body::new(who.person, who.style);
    let size = who.person.size();
    let py = hips(seat, &m, size);
    p.work = None;
    p.both = None;
    p.aim = None;
    p.hip = [0.0, (py - m.hip_y) / m.leg, 0.0];
    p.pelvis = [0.0; 3];
    p.spine = [0.05 + 0.3 * p.spine[0].clamp(-0.1, 0.2), p.spine[1], 0.0];
    p.chest = [0.02 + 0.3 * p.chest[0].clamp(-0.1, 0.2), p.chest[1], 0.0];
    // the thigh goes from the hip to a knee over the ankle, the shin down to the floor
    let bone = LEG * m.leg;
    let drop = py - (m.ankle + bone);
    // legs too short for the floor hang over the edge of the seat, the shins a little forward of the knees
    let rise = drop / bone;
    let steep = rise.clamp(-1.0, STEEP);
    let hangs = step(STEEP, STEEP + HANGING, rise);
    let ahead = mix((1.0 - steep * steep).sqrt(), HANGS[0], hangs) * bone;
    let lift = (rise - steep + hangs * (1.0 + steep - HANGS[1])).max(0.0) * bone;
    for n in [L, R] {
        p.foot[n] = [0.025, lift / m.leg, ahead / m.leg, 0.0];
    }
    p.toes = [-0.08; 2];
    p.shoulder = [[-0.015, 0.0]; 2];
    p.seat = Some(py);
    hands(p, who, &m, seat, size);
}

/// The hands on the table, or on the lap.
fn hands(p: &mut Pose, who: &Actor, m: &Body, seat: &Seat, size: f64) {
    let table = seat.table.map(|t| t / size);
    if table.is_some() {
        p.spine[0] += 0.07;
        p.head[0] -= 0.04;
    }
    // who eats looks down at the plate
    if seat.eats && table.is_some() {
        p.head[0] += 0.03;
    }
    let free = Pose {
        grip: [None; 2],
        ..p.clone()
    };
    let same = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let k = Skeleton::new(m, &free, &same);
    // the hand lies on what covers the thigh: the trousers, or a skirt with its folds
    let clothes = Clothes::of(who.person.outfit);
    let cover = if clothes.hem < -0.3 {
        (0.075 * clothes.wide + 0.022) * m.w + 0.012
    } else {
        0.0
    };
    let over = (0.055 * m.thick).max(cover).max(if cover > 0.0 {
        0.072 * m.thick + cover / 3.0
    } else {
        0.0
    }) + 0.016 * m.thick;
    for n in [L, R] {
        let s = SIDE[n];
        // on the thigh the hand lies as the thigh does, whether that rises to the knee or falls
        let [_, up, ahead] = unit(sub(k.j.knee[n], k.j.hip[n]));
        let lap: V3 = add(
            mixv(k.j.hip[n], k.j.knee[n], 0.58),
            [s * 0.006, over * ahead, -over * up],
        );
        let slope = table.map_or(up / ahead.max(0.2), |_| -0.12);
        let mut at = match table {
            Some(top) => [s * 0.07 * m.wide, top + 0.018 * m.thick, REACH],
            None => lap,
        };
        let mut fingers = Fingers::Flat([-s * 0.25, slope, 1.0], [0.0, -1.0, slope]);
        if seat.eats && n == R {
            if let Some(top) = table {
                // up to the mouth in the middle of each round, and at rest on the table between
                let t = who.time() + 0.5 * who.lot(640.0, 0.0);
                let on = ease(clamp(1.0 - (t - t.floor() - 0.5).abs() * 4.0, 0.0, 1.0));
                let plate = [-0.05, top + 0.042, REACH + 0.01];
                let mouth = add(k.j.head, [-0.03, -0.3 * m.h, 1.0 * m.h]);
                at = mixv(plate, mouth, on);
                fingers = Fingers::Curl(0.55);
            }
        }
        // who talks lifts the right hand off what it rested on and moves it as they speak
        if who.talk && n == R {
            let t = std::f64::consts::TAU * (who.time() * 0.9 + who.lot(641.0, 0.0));
            at = add(at, [0.012 * t.cos(), 0.075 + 0.025 * t.sin(), 0.0]);
            fingers = Fingers::Flat([0.0, 0.35, 1.0], [-s * 0.6, 0.6, 0.0]);
        }
        p.grip[n] = Some(at);
        p.fingers[n] = Some(fingers);
    }
}
