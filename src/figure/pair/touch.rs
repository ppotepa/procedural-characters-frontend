//! A hand on the shoulder, a clasp of hands.
//!
//! Both reckon the moment from the two gait numbers, the places and the clock, and so come to the same one.
use super::super::actor::Actor;
use super::super::math::{add, app, clamp, hash, len, mixv, mul, ry, step, sub, unit, V3};
use super::super::person::Bond;
use super::super::pose::{Pose, L, R};
use super::{posed, skeleton, toward};

const EVERY: f64 = 13.0;
struct Touch {
    /// How far along, 0 to 1.
    e: f64,
    clasp: bool,
    giver: bool,
}
/// How well two must be with each other to touch, 0 to 1: `bond` is what one holds toward the other, `back` the other way.
pub fn at_ease(bond: Bond, back: Bond) -> f64 {
    let ease = |s: super::Toward| {
        step(0.45, 0.7, s.like)
            * step(0.45, 0.7, s.trust)
            * (1.0 - step(0.05, 0.4, s.fear.max(s.host).max(s.grudge)))
    };
    ease(toward(bond)) * ease(toward(back))
}
fn moment(who: &Actor, clock: f64) -> Option<Touch> {
    let partner = who.partner.as_ref()?;
    let you = &*partner.other;
    let well = clamp(who.style.bonds, 0.0, 1.0) * at_ease(partner.bond, partner.back);
    if well <= 0.0 || who.action.busy() || you.action.busy() {
        return None;
    }
    let left = who.at.unwrap_or_default()[0] < you.at.unwrap_or_default()[0];
    let (first, second) = if left {
        (who.person, you.person)
    } else {
        (you.person, who.person)
    };
    let gait = first.gait * 1.31 + second.gait * 7.77;
    let lot = |channel: f64, n: f64| hash(gait * 1.713 + channel * 37.7 + n * 7.31) * 2.0 - 1.0;
    let x = clock / EVERY + (lot(340.0, 0.0) + 1.0) * 2.0;
    let i = x.floor();
    let sec = (x - i) * EVERY;
    if lot(341.0, i) > -0.4 {
        return None; // most spells pass without a touch
    }
    let from = 1.0 + (lot(342.0, i) + 1.0) * 2.5;
    let hold = 1.6 + (lot(343.0, i) + 1.0);
    let e = step(from, from + 0.8, sec) * (1.0 - step(from + 0.8 + hold, from + 1.6 + hold, sec));
    (e > 0.0).then(|| Touch {
        e: e * well,
        clasp: lot(344.0, i) > 0.0,
        giver: (lot(345.0, i) > 0.0) == left,
    })
}
/// Whether this moment of the two is one of closeness that `flow` must leave alone, and how far along it is.
pub fn close_moment(who: &Actor, clock: f64) -> Option<f64> {
    moment(who, clock).map(|m| m.e)
}
/// The hand and the place it goes to, in the figure's own space.
pub fn touch(now: &Actor, given: &Actor, p: &Pose, clock: f64) -> Option<(usize, V3)> {
    let m = moment(now, clock)?;
    if !m.clasp && !m.giver {
        return None;
    }
    let (me, you) = (given, given.other()?);
    let mine = skeleton(me, &posed(me, clock, false));
    let theirs = skeleton(&you, &posed(&you, clock, false));
    let side_of = |x: &Actor, y: &Actor| {
        let at = y.at.unwrap_or_default();
        if x.from_scene([at[0], 0.0, at[1]])[0] > 0.0 {
            L
        } else {
            R
        }
    };
    let (n, yn) = (side_of(me, &you), side_of(&you, me));
    let s = me.to_scene(mine.j.shoulder[n]);
    let ys = you.to_scene(theirs.j.shoulder[yn]);
    let arm = 0.336 * mine.m.k;
    let ahead = |x: &Actor| app(&ry(x.turn), [0.0, 0.0, 1.0]);
    let goal = if m.clasp {
        // the hands meet between the two, low and a little to the front
        let mid = mixv(s, ys, 0.5);
        let front = unit(add(ahead(me), ahead(&you)));
        let meet = add(mid, add(mul(front, 0.07), [0.0, -0.17, 0.0]));
        sub(meet, mul(unit(sub(meet, s)), 0.02))
    } else {
        // on the upper arm, a little below the shoulder, on the side turned to us
        let bone = mixv(ys, you.to_scene(theirs.j.elbow[yn]), 0.22);
        let lift = add(mul(ahead(&you), 0.5), [0.0, 0.35, 0.0]);
        let out = unit(add(unit(sub(s, bone)), lift));
        let skin = add(bone, mul(out, 0.036 * theirs.m.thick));
        sub(skin, mul(unit(sub(skin, s)), 0.024))
    };
    let at = me.from_scene(goal);
    // out of reach: the hand stays where it would be
    let e = m.e * (1.0 - step(arm * 0.97, arm * 1.06, len(sub(goal, s))));
    // from where the hand would have been, along a way that rises a little on the way
    let mut would = p.clone();
    now.layered(&mut would, clock);
    let from = skeleton(me, &would).j.hand[n];
    let rise = if m.clasp { 0.012 } else { 0.035 } * (std::f64::consts::PI * e).sin();
    Some((n, add(mixv(from, at, e), [0.0, rise, 0.0])))
}
