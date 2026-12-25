//! The shape of a head: how wide the skull and the jaw are.
use super::super::math::V3;
use super::super::person::Person;
use super::super::skull::Skull;
use super::super::style::Style;

/// The game's style, as far as the head goes.
const STYLE: Style = Style {
    heads: 7.5,
    relief: 1.1,
    ..Style::PLAIN
};

/// The furthest the skull reaches to the side among its points between two heights.
fn half_width(person: &Person, low: f64, high: f64) -> f64 {
    let skull = Skull::new(person, &STYLE);
    let points = (0..skull.ys.len())
        .flat_map(|r| (0..skull.lons.len()).map(move |c| (r, c)))
        .map(|(r, c)| -> V3 { skull.point(r, c) });
    points
        .filter(|p| p[1] >= low && p[1] <= high)
        .map(|p| p[0].abs())
        .fold(0.0, f64::max)
}

#[test]
fn a_plain_head_is_as_wide_as_a_real_one() {
    for (low, high, from, to) in [
        (-1.0, 1.0, 0.345, 0.372),
        (-0.13, -0.09, 0.305, 0.345),
        (-0.36, -0.32, 0.22, 0.262),
    ] {
        let wide = half_width(&Person::PLAIN, low, high);
        assert!(
            (from..=to).contains(&wide),
            "between {low} and {high} the half width is {wide:.3}, not {from}..{to}"
        );
    }
}

#[test]
fn a_narrow_jaw_and_a_wide_one_differ() {
    let of = |jawline| {
        let person = Person {
            jawline,
            ..Person::PLAIN
        };
        half_width(&person, -0.36, -0.32)
    };
    let (narrow, wide) = (of(0.82), of(1.16));
    assert!(wide - narrow >= 0.05, "{narrow:.3} against {wide:.3}");
}
