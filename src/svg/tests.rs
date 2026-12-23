use super::{render, Options, Style};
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
