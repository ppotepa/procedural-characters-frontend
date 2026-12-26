//! What the hair does over the brow, besides what its sheets do there.
use super::build::Build;
use super::cloth::smooth_path;
use super::clump::{clump, Shape, PLAIN};
use super::hair::free;
use super::hairdo::{Front, Hairdo};
use super::hats::Covered;
use super::math::{app, unit, V3};
use super::scene::Scene;
use super::skull::outside;

/// Lays what a cut has over the brow.
pub(super) fn front(scene: &mut Scene, b: &Build, cut: &Hairdo, hat: &Covered) {
    // under a hat and on a head gone bald at the brow there is none
    if hat.cover.is_some() || cut.gone >= 3.0 {
        return;
    }
    if cut.front == Front::Curtains {
        curtains(scene, b);
    }
}

/// Two lobes over the brow from a parting in the middle, each with a smaller one behind it over the temple.
fn curtains(scene: &mut Scene, b: &Build) {
    let (h, head) = (b.k.m.h, b.k.f.head);
    let lobes: [(&[V3], f64); 2] = [
        (
            &[
                [0.025, 0.37, 0.3],
                [0.11, 0.35, 0.43],
                [0.25, 0.17, 0.42],
                [0.34, 0.0, 0.31],
                [0.345, -0.13, 0.25],
            ],
            0.085,
        ),
        (
            &[
                [0.1, 0.39, 0.24],
                [0.24, 0.32, 0.33],
                [0.345, 0.14, 0.26],
                [0.375, -0.05, 0.15],
            ],
            0.07,
        ),
    ];
    for s in [-1.0, 1.0] {
        for (k, (path, wide)) in lobes.iter().enumerate() {
            let path: Vec<V3> = path.iter().map(|p| [p[0] * s, p[1], p[2]]).collect();
            let mid = smooth_path(&path, 9);
            let pts: Vec<V3> = mid
                .iter()
                .map(|p| free(b, outside(&b.skull, *p, 1.04)))
                .collect();
            let outs: Vec<V3> = mid
                .iter()
                .map(|p| app(&head, unit([p[0], (p[1] - 0.1) * 0.6, p[2] + 0.03])))
                .collect();
            let shape = Shape {
                wide: wide * h,
                head: h,
                thick: 0.5,
                blunt: 0.1,
                merged: 0.6,
                id: 800.0 + k as f64 * 2.0 + (s + 1.0),
                kind: PLAIN,
            };
            clump(scene, "hair", b.mats.mane, &pts, &outs, shape);
        }
    }
}
