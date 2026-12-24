//! The place of a work: block and anvil, earth, log, boards, table, the cloth being sewn and the sack being hauled.
use super::bodies::sack_at;
use super::build::Build;
use super::math::{add, app, bump, hash, mix, mixv, mul, noise, ry, step, sub, unit, V3};
use super::pose::{L, R};
use super::props::Props;
use super::scene::{Scene, Sheet};
use super::work::{Bench, Dough, Sack};

/// What stands at the work of this person, if they work.
pub fn station(scene: &mut Scene, b: &mut Build) {
    let Some(bench) = b.pose.work.as_ref().and_then(|w| w.bench) else {
        return;
    };
    let mut p = Props::new(scene, b);
    let work = b.pose.work.as_deref();
    match bench {
        Bench::Hammer { top, z, piece, .. } => anvil(&mut p, [top, z], piece),
        Bench::Dig { at, .. } => earth(&mut p, at),
        Bench::Chop {
            z,
            stump,
            top,
            spot,
        } => chopping(&mut p, [z, stump, top], spot),
        Bench::Saw { z, top, cut } => trestles(&mut p, [z, top], cut),
        Bench::Tend { z, top, .. } => {
            if let Some(dough) = work.and_then(|w| w.dough) {
                table(&mut p, [z, top], dough);
            }
        }
        Bench::Sew { stitch } => sewing(&mut p, stitch),
        Bench::Haul => {
            if let Some(load) = work.and_then(|w| w.sack) {
                sacked(&mut p, load);
            }
        }
    }
}

fn anvil(p: &mut Props, [top, z]: [f64; 2], piece: V3) {
    let s = p.s;
    let (block, at) = (top - 0.11 * s, -0.02 * s);
    let m = p.mats;
    p.post(
        "block",
        [m.bark, m.cut],
        [[at, 0.0, z], [at, block, z]],
        [0.1 * s, 0.088 * s],
        22.0,
        0.14,
    );
    p.block(
        "anvil",
        m.iron,
        [at, block + 0.012 * s, z],
        [0.06 * s, 0.012 * s, 0.046 * s],
    );
    p.block(
        "anvil",
        m.iron,
        [at, block + 0.044 * s, z],
        [0.036 * s, 0.022 * s, 0.028 * s],
    );
    p.block(
        "anvil",
        m.iron,
        [at + 0.008 * s, top - 0.022 * s, z],
        [0.092 * s, 0.022 * s, 0.04 * s],
    );
    let horn = [
        [at - 0.083 * s, top - 0.02 * s, z],
        [at - 0.17 * s, top - 0.012 * s, z],
    ];
    p.post(
        "anvil",
        [m.iron, m.iron],
        horn,
        [0.02 * s, 0.004 * s],
        14.0,
        0.0,
    );
    p.block(
        "anvil",
        m.dark,
        [at + 0.075 * s, top + 0.001, z],
        [0.009 * s, 0.0012, 0.009 * s],
    );
    let hot = [piece[0] + 0.015 * s, top + 0.008 * s, piece[2]];
    p.block("hot iron", m.hot, hot, [0.062 * s, 0.008 * s, 0.011 * s]);
    sparks(p, piece);
}

/// Sparks fly at the blow.
fn sparks(p: &mut Props, piece: V3) {
    let t = p.who.phase - 0.66;
    if !(0.0..0.09).contains(&t) {
        return;
    }
    let s = p.s;
    for i in 0..7 {
        let i = f64::from(i);
        let a = i * 2.4 + p.who.lot(430.0, i) * 2.0;
        let r = (0.04 + 0.22 * t / 0.09 * (0.6 + 0.4 * hash(i))) * s;
        let v = [a.cos(), 0.0, a.sin() * 0.8];
        let from = add(piece, add(mul(v, r), [0.0, r * 0.55 - t * t * 3.0, 0.0]));
        let to = add(
            from,
            mul(add(v, [0.0, 0.5, 0.0]), 0.022 * (1.0 - t / 0.09) * s),
        );
        let (hot, out) = (p.mats.hot, p.out);
        let pts = [p.put(from), p.put(to)];
        p.scene
            .lock("spark", hot, &pts, &[out; 2], |_| 0.0028, i, 0.3);
    }
}

fn earth(p: &mut Props, at: V3) {
    let (s, m) = (p.s, p.mats);
    let heap = [at[0], 0.0, at[2] + 0.01 * s];
    p.blob("earth", m.earth, heap, [0.12 * s, 0.042 * s, 0.09 * s], 0.3);
    let spoil = [at[0] - 0.15 * s, 0.0, at[2] + 0.03 * s];
    p.blob(
        "earth",
        m.earth,
        spoil,
        [0.085 * s, 0.045 * s, 0.07 * s],
        0.4,
    );
    for i in 0..11 {
        let i = f64::from(i);
        let a = i * 2.4;
        let r = (0.07 + 0.09 * hash(i)) * s;
        let clod = [
            at[0] + a.cos() * r * 1.2,
            0.008 * s,
            at[2] + a.sin() * r * 0.7 + 0.03 * s,
        ];
        let size = [0.014 * s * (0.6 + hash(i + 2.0)), 0.011 * s, 0.013 * s];
        p.pebble("earth", m.clod, clod, size, [6.0, 8.0]);
    }
}

fn chopping(p: &mut Props, [z, stump, top]: [f64; 3], spot: V3) {
    let (s, m) = (p.s, p.mats);
    p.post(
        "block",
        [m.bark, m.cut],
        [[0.0, 0.0, z], [0.0, stump, z]],
        [0.105 * s, 0.095 * s],
        24.0,
        0.12,
    );
    let log = [[spot[0] + 0.01 * s, stump, z], [spot[0] + 0.01 * s, top, z]];
    p.post(
        "log",
        [m.bark, m.cut],
        log,
        [0.057 * s, 0.054 * s],
        18.0,
        0.18,
    );
    p.block(
        "log",
        m.dark,
        [spot[0], top + 0.0005, z],
        [0.003, 0.0014, 0.04 * s],
    );
    for (x, dz, a) in [
        (0.17, -0.02, 0.5_f64),
        (0.2, 0.09, -0.4),
        (-0.18, 0.07, 1.1),
    ] {
        let c = [x * s, 0.022 * s, z + dz * s];
        let d = [a.cos(), 0.0, a.sin()];
        let ends = [sub(c, mul(d, 0.06 * s)), add(c, mul(d, 0.06 * s))];
        p.post(
            "log",
            [m.bark, m.cut],
            ends,
            [0.022 * s, 0.022 * s],
            10.0,
            0.25,
        );
    }
}

fn trestles(p: &mut Props, [z, top]: [f64; 2], cut: V3) {
    let (s, m) = (p.s, p.mats);
    let half = 0.05 * s;
    let board = [0.03 * s, top - 0.016 * s, z + 0.005 * s];
    p.block("board", m.cut, board, [0.36 * s, 0.016 * s, half]);
    let kerf = [cut[0], top - 0.0005, z + 0.005 * s];
    p.block("board", m.dark, kerf, [0.004 * s, 0.0014, half * 0.8]);
    for x in [-0.24, 0.3] {
        let (x, h) = (x * s, top - 0.032 * s);
        p.block(
            "trestle",
            m.wood,
            [x, h - 0.014 * s, z],
            [0.018 * s, 0.016 * s, 0.09 * s],
        );
        for dz in [-1.0, 1.0] {
            for dx in [-1.0, 1.0] {
                let leg = [
                    [x + dx * 0.05 * s, 0.0, z + dz * 0.105 * s],
                    [x + dx * 0.008 * s, h - 0.025 * s, z + dz * 0.065 * s],
                ];
                p.post(
                    "trestle",
                    [m.wood, m.cut],
                    leg,
                    [0.012 * s, 0.011 * s],
                    8.0,
                    0.0,
                );
            }
        }
        for dz in [-1.0, 1.0] {
            let rung = [
                [x - 0.033 * s, h * 0.4, z + dz * 0.092 * s],
                [x + 0.033 * s, h * 0.4, z + dz * 0.092 * s],
            ];
            p.post(
                "trestle",
                [m.wood, m.cut],
                rung,
                [0.007 * s, 0.007 * s],
                6.0,
                0.0,
            );
        }
    }
    for i in 0..14 {
        let i = f64::from(i);
        let at = [
            cut[0] + (hash(i) - 0.5) * 0.09 * s,
            0.002,
            z + (hash(i + 3.0) - 0.5) * 0.11 * s,
        ];
        let size = [0.011 * s * (0.4 + hash(i + 1.0)), 0.004, 0.009 * s];
        p.pebble("earth", m.flour, at, size, [4.0, 6.0]);
    }
}

fn table(p: &mut Props, [z, top]: [f64; 2], d: Dough) {
    let (s, m) = (p.s, p.mats);
    let back = z + 0.042 * s;
    p.block(
        "table",
        m.wood,
        [0.0, top - 0.014 * s, back],
        [0.24 * s, 0.014 * s, 0.113 * s],
    );
    p.block(
        "table",
        m.dark,
        [0.0, top - 0.043 * s, back],
        [0.2 * s, 0.016 * s, 0.08 * s],
    );
    let leg = (top - 0.06 * s) / 2.0;
    for dx in [-1.0, 1.0] {
        for dz in [-1.0, 1.0] {
            let at = [dx * 0.205 * s, leg, back + dz * 0.085 * s];
            p.block("table", m.wood, at, [0.016 * s, leg, 0.016 * s]);
        }
    }
    p.block(
        "table",
        m.flour,
        [0.0, top + 0.0004, z],
        [0.15 * s, 0.0009, 0.09 * s],
    );
    let high = d.top - top - d.up;
    let kneaded = [d.at[0], top + d.up + high * 0.12, d.at[2]];
    let size = [
        (0.09 + 0.022 * d.press) * s,
        high * 0.95,
        (0.064 + 0.01 * d.press) * s,
    ];
    p.lump("dough", m.dough, kneaded, size, &ry(d.turn), 0.2);
    let spare = [-0.17 * s, top + 0.012 * s, z + 0.07 * s];
    let size = [0.034 * s, 0.028 * s, 0.034 * s];
    p.small("dough", m.dough, spare, size, 0.15, [10.0, 14.0]);
    let pin = [
        [0.135 * s, top + 0.012 * s, z - 0.06 * s],
        [0.21 * s, top + 0.012 * s, z + 0.09 * s],
    ];
    p.post(
        "table",
        [m.cut, m.cut],
        pin,
        [0.012 * s, 0.012 * s],
        10.0,
        0.0,
    );
}

/// The cloth hangs from the left hand past the stitch, in folds, toward the front, and the thread goes to the needle.
fn sewing(p: &mut Props, stitch: V3) {
    let (s, m) = (p.s, p.mats);
    let work = p.pose.work.as_deref().and_then(|w| w.stitch);
    let (Some(left), Some(right), Some(aim)) = (p.pose.grip[L], p.pose.grip[R], p.pose.aim) else {
        return;
    };
    let slack = work.map_or(0.0, |w| w.slack);
    let at = stitch;
    let top = [
        add(left, [0.022 * s, 0.004, 0.012]),
        add(left, [-0.012 * s, 0.008, 0.012]),
        add(at, [0.012, 0.0, 0.0]),
        add(at, [-0.085 * s, -0.01 * s, 0.004]),
    ];
    let folds = p.folds;
    let view = p.view;
    for off in [0.0, -0.004] {
        p.scene.surf(
            "work cloth",
            m.linen,
            &Sheet::new(18.0, 26.0),
            |v, a, _, _| {
                let t = (a / std::f64::consts::PI + 1.0) / 2.0;
                let x = t * 3.0;
                let i = (x.floor() as usize).min(2);
                let edge = mixv(top[i], top[i + 1], x - i as f64);
                let low = [
                    mix(0.075, -0.075, t) * s,
                    -0.15 * s * (1.0 - 0.25 * (t - 0.45).abs()),
                    0.055 * s,
                ];
                let wave = ((t * 19.0).sin() * 0.012 + (t * 7.0 + 2.0).sin() * 0.006) * v * folds;
                app(&view, add(add(edge, mul(low, v)), [0.0, 0.0, wave + off]))
            },
        );
    }
    let tail = add(at, mul(sub(right, at), 0.45));
    let pts = [
        p.put(at),
        p.put(add(tail, [0.0, -0.035 * s * slack, 0.0])),
        p.put(add(right, mul(unit(sub(aim, right)), 0.04 * s))),
    ];
    let out = p.out;
    p.scene
        .lock("thread", m.thread, &pts, &[out; 3], |_| 0.0016, 0.0, 0.3);
    for i in 0..5 {
        let i = f64::from(i);
        let knot = add(at, [0.012 + i * 0.011 * s, -0.012 - i * 0.002, 0.006]);
        p.pebble(
            "work cloth",
            m.thread,
            knot,
            [0.0035, 0.0025, 0.002],
            [4.0, 6.0],
        );
    }
}

/// The sack in the arms, and its neck, gathered and tied, the cloth standing out above the cord.
fn sacked(p: &mut Props, load: Sack) {
    let (s, m) = (p.s, p.mats);
    let Sack { at, frame, size } = load;
    let (folds, view) = (p.folds, p.view);
    p.scene.surf(
        "sack load",
        m.sacking,
        &Sheet::new(30.0, 40.0),
        |v, a, _, _| {
            let e = sack_at(size, v, a);
            let k = 1.0
                + 0.11 * (noise(a * 2.6 + 4.0, v * 7.0) - 0.5)
                + 0.07
                    * (a * 11.0 + noise(a * 2.0, v * 4.0) * 3.0).sin()
                    * folds
                    * step(0.42, 0.06, v)
                - 0.035 * bump(v - 0.5, 0.05) * noise(a * 3.0, 2.0);
            app(&view, add(at, app(&frame, [e[0] * k, e[1], e[2] * k])))
        },
    );
    let neck = add(at, app(&frame, [0.0, size[1] * 0.93, 0.0]));
    let up = |y: f64, x: f64| add(neck, app(&frame, [x, y * s, 0.0]));
    let gathered = [neck, up(0.026, 0.0)];
    p.post(
        "sack load",
        [m.sacking; 2],
        gathered,
        [0.024 * s, 0.015 * s],
        16.0,
        0.3,
    );
    let cord = [up(0.019, 0.0), up(0.031, 0.0)];
    p.post(
        "sack load",
        [m.cord; 2],
        cord,
        [0.018 * s, 0.018 * s],
        14.0,
        0.0,
    );
    let ears = [up(0.029, 0.0), up(0.066, 0.012 * s)];
    p.post(
        "sack load",
        [m.sacking; 2],
        ears,
        [0.014 * s, 0.037 * s],
        18.0,
        0.7,
    );
    let end = [
        add(up(0.024, 0.0), app(&frame, [0.005, 0.0, 0.018 * s])),
        add(up(-0.03, 0.0), app(&frame, [0.02 * s, 0.0, 0.04 * s])),
    ];
    p.post(
        "sack load",
        [m.cord; 2],
        end,
        [0.0035 * s, 0.0028 * s],
        6.0,
        0.0,
    );
}
