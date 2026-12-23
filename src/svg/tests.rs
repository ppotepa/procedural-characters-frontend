use super::{render, Options, Portrait, Style, View};
use crate::character::{actors, gallery, Pose};

#[test]
fn every_actor_and_guest_draws_in_every_style() {
    let people = actors().into_iter().chain(gallery("garden").unwrap());
    let speaking = Pose {
        open: 60.0,
        smile: 40.0,
        blink: 0.4,
        tilt: 12.0,
        breath: 1.0,
        ..Pose::default()
    };
    for person in people {
        for style in [
            Style::CLASSIC,
            Style::EDITORIAL,
            Style::PAINTED,
            Style::NATURAL,
        ] {
            let svg = render(&person, &speaking, &style, &Options::default());
            // The letters of an embedded picture spell anything: look at the drawing only.
            let mut drawn = svg.split("base64,");
            let start = drawn.next().unwrap_or_default();
            let bad = |text: &str| text.contains("NaN") || text.contains("inf");
            assert!(!bad(start), "{}", person.name);
            for part in drawn {
                let rest = part.split_once('"').map_or("", |(_, rest)| rest);
                assert!(!bad(rest), "{}", person.name);
            }
            assert_eq!(
                svg,
                render(&person, &speaking, &style, &Options::default()),
                "{}",
                person.name
            );
        }
    }
}

#[test]
fn a_portrait_is_painted_on_nothing_and_the_same_every_time() {
    let person = &actors()[0];
    let mut portrait = Portrait::new(person, &Options::default());
    portrait.set_style(&Style::NATURAL);
    portrait.draw(&Pose::default());
    let view = View::whole(64);
    let rgba = portrait.paint(&view);
    assert_eq!(rgba.len(), 64 * 64 * 4);
    assert_eq!(rgba, portrait.paint(&view));
    let at = |x: usize, y: usize| &rgba[(y * 64 + x) * 4..][..4];
    assert_eq!(at(1, 1)[3], 0, "the corner is empty");
    // the middle of the forehead is skin, lit or shaded
    let skin = at(32, 21);
    assert_eq!(skin[3], 255);
    for (channel, own) in skin.iter().zip(person.skin.0) {
        assert!(channel.abs_diff(own) < 60, "{skin:?} {:?}", person.skin);
    }
    portrait.draw(&Pose {
        blink: 1.0,
        ..Pose::default()
    });
    assert_ne!(rgba, portrait.paint(&view), "a blink shows");
}
