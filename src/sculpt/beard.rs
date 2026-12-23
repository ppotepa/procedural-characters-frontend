//! The beards that hang: a mass from the jaw down before the garment. What lies close on the face is painted.
use super::hair::{add_beard_plait, rope};
use super::head::Head;
use super::mesh::{mix, smooth, Mesh};
use crate::character::Beard;
use crate::material_ids as material;
use std::f64::consts::PI;

/// The lowest row that still lies on the chin.
const CHIN: f64 = 492.0;

/// What of a beard stands off the face, for the styles that have any.
pub(super) fn add_beard(mesh: &mut Mesh, head: &Head, style: Beard) {
    match style {
        Beard::Long => add_long_beard(mesh, head, false),
        Beard::Braided => add_long_beard(mesh, head, true),
        Beard::Moustache => add_bar(mesh, head),
        Beard::LongMoustache => {
            add_bar(mesh, head);
            let lip = head.mouth.y;
            let reach = head.mouth.scale * 26.0;
            for side in [-1.0, 1.0] {
                let ends = [[reach, lip - 6.0], [reach + 24.0, 528.0]];
                hang(mesh, head, ends.map(|[x, y]| [200.0 + side * x, y]), 12.0);
            }
        }
        // The point of the goatee stands below the chin.
        Beard::Goatee => hang(mesh, head, [[200.0, 478.0], [200.0, 536.0]], 25.0),
        // Some body below the chin and round the jaw.
        Beard::Full => add_mass(mesh, head, 540.0, 126.0),
        Beard::Stubble | Beard::Sideburns | Beard::Trimmed => {}
    }
}

/// A tapering tuft from a place on the face downward.
fn hang(mesh: &mut Mesh, head: &Head, [from, to]: [[f64; 2]; 2], radius: f64) {
    let path = |t: f64| {
        let [x, y] = [
            mix(from[0], to[0], t),
            mix(from[1], to[1], t * t * 0.4 + t * 0.6),
        ];
        let on_face = y.min(CHIN - 8.0);
        head.jaw.transform([x, y, head.depth(x, on_face) + 4.0])
    };
    rope(mesh, material::HAIR, 14, path, |t| {
        radius * (1.0 - t).powf(0.7) + 1.5
    });
}

/// The body of a moustache: thickest under the nose and tapering to the corners of the mouth.
fn add_bar(mesh: &mut Mesh, head: &Head) {
    let lip = head.mouth.y;
    let reach = head.mouth.scale * 34.0;
    let path = |u: f64| {
        let t = 2.0 * u - 1.0;
        let x = head.mouth.x + reach * t;
        let y = lip - 21.0 + 19.0 * t * t;
        [x, y, head.depth(x, y) + 3.0]
    };
    rope(mesh, material::HAIR, 24, path, |u| {
        let t = 2.0 * u - 1.0;
        11.0 * (1.0 - t * t).max(0.0).sqrt() * (0.75 + 0.25 * smooth(t.abs() * 4.0)) + 0.5
    });
}

/// A long beard, or one that ends in a plait. It follows the jaw and leaves the mouth free.
fn add_long_beard(mesh: &mut Mesh, head: &Head, plaited: bool) {
    add_mass(mesh, head, if plaited { 528.0 } else { 632.0 }, 116.0);
    if plaited {
        add_beard_plait(mesh, [200.0, 505.0, 172.0], [200.0, 628.0, 180.0]);
    }
}

/// Hair from under the lip down to `bottom`, `half` wide on each side at the jaw.
fn add_mass(mesh: &mut Mesh, head: &Head, bottom: f64, half: f64) {
    let mouth = head.mouth.y;
    mesh.grid(material::HAIR, 40, 30, |u, v| {
        let t = 2.0 * u - 1.0;
        let top = mouth + 40.0 - 66.0 * t * t * t * t;
        let end = bottom - 128.0 * t * t + 8.0 * (t * 17.0).sin();
        let y = mix(top, end, v);
        let width = mix(half, 82.0, v);
        let x = 200.0 + t * width + 4.0 * (v * 9.0 + t * 5.0).sin() * v;
        let on_face = y.min(CHIN);
        let row = head.profile(on_face);
        let within = x.clamp(row.center - 0.9 * row.width, row.center + 0.9 * row.width);
        let skin = head.depth(within, on_face);
        let hang = mix(skin, 172.0 - 55.0 * t * t, smooth((y - 455.0) / 120.0));
        let body = 17.0 * (PI * v).sin().max(0.0).sqrt() * (1.0 - 0.5 * t * t);
        let strands = 4.0 * (t * 27.0 + v * 4.0).sin() * v;
        head.jaw.transform([x, y, hang + 2.0 + body + strands])
    });
}
