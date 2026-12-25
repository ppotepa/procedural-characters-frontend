//! Nobody is bald who should not be: over the hairline of a cut the outermost thing on the head is hair.
use super::super::actor::{Action, Actor};
use super::super::cuts::style_of;
use super::super::math::{cross, dot, sub, RAD, V3};
use super::super::person::{Cut, Feelings, Person};
use super::super::scene::Scene;
use super::super::style::Style;
use super::super::{build_figure, Seen};

/// How far along a line from `from` a triangle is met.
fn met([a, b, c]: [V3; 3], from: V3, way: V3) -> Option<f64> {
    let (u, v) = (sub(b, a), sub(c, a));
    let p = cross(way, v);
    let area = dot(u, p);
    if area.abs() < 1e-14 {
        return None;
    }
    let t = sub(from, a);
    let x = dot(t, p) / area;
    let q = cross(t, u);
    let y = dot(way, q) / area;
    let far = dot(v, q) / area;
    (x >= 0.0 && y >= 0.0 && x + y <= 1.0 && far > 0.0).then_some(far)
}

/// The share of the places well over the hairline where the skull is further out than all hair, and the first such
/// place: degrees up and around.
fn bare(cut: Cut, strands: f64) -> (f64, Option<[i32; 2]>) {
    let style = Style {
        strands,
        ..Style::PLAIN
    };
    let person = Person {
        cut,
        ..Person::PLAIN
    };
    let feel = Feelings::default();
    let one = Actor::new(&style, &person, &feel, Action::Idle);
    let mut scene = Scene::new(0.8);
    let marks = build_figure(&mut scene, &one, 0.0, &Seen::default());
    let of = |name: &str| -> Vec<[V3; 3]> {
        let part = scene.parts.iter().position(|p| p == name);
        let mine = scene
            .triangles
            .iter()
            .filter(|t| Some(t.part as usize) == part);
        mine.map(|t| t.of.map(|i| scene.vertices[i as usize].place()))
            .collect()
    };
    let (skull, mut hair) = (of("head"), of("hair"));
    hair.extend(of("scalp"));
    let furthest = |all: &[[V3; 3]], way: V3| {
        all.iter()
            .filter_map(|t| met(*t, marks.head, way))
            .fold(0.0, f64::max)
    };
    let low = style_of(cut).low;
    let (mut asked, mut seen, mut first) = (0, 0, None);
    for lat in (-20..=88).step_by(6) {
        for lon in (-180..180).step_by(12) {
            // the head nods and turns a little as it stands, and it is no ball: a place counts when it is over the
            // hairline a little to either side as well
            let d = f64::from(lon).abs();
            let line = low(d)
                .max(low((d - 18.0).max(0.0)))
                .max(low((d + 18.0).min(180.0)));
            if f64::from(lat) < line + 14.0 {
                continue;
            }
            let ((s, c), (y, r)) = (
                (f64::from(lon) * RAD).sin_cos(),
                (f64::from(lat) * RAD).sin_cos(),
            );
            let way = [s * r, y, c * r];
            asked += 1;
            if furthest(&skull, way) > furthest(&hair, way) {
                seen += 1;
                first.get_or_insert([lat, lon]);
            }
        }
    }
    assert!(asked > 40, "{cut:?}: {asked} places");
    (f64::from(seen as u32) / f64::from(asked), first)
}

#[test]
fn no_skull_shows_through_a_full_head_of_hair() {
    // however few locks a style draws (without the mass under the locks more than half of a cropped head is bare)
    for strands in [0.3, 1.0, 2.0] {
        for &cut in Cut::ALL {
            let style = style_of(cut);
            // those that show skin by what they are: thin on top, shaven at the sides
            let balding = matches!(
                cut,
                Cut::Receding | Cut::Tonsure | Cut::Forelock | Cut::Undercut
            );
            if style.count == 0.0 || style.high.is_some() || balding {
                continue;
            }
            let (share, first) = bare(cut, strands);
            assert!(
                share < 0.03,
                "{cut:?}, {strands}: {:.0}%, first at {first:?}",
                share * 100.0
            );
        }
    }
}
