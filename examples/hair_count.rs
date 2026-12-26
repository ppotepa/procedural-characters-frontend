//! How many triangles the hair and the beard of every cut and beard take: `hair_count`.
use procedural_characters::figure::actor::{Action, Actor};
use procedural_characters::figure::person::{Beard, Cut, Feelings, Hat, Person, Whiskers};
use procedural_characters::figure::scene::Scene;
use procedural_characters::figure::style::ready;
use procedural_characters::figure::{build_figure, Seen};

fn count(person: &Person, fine: f64, of: &[&str]) -> usize {
    let profile = ready()
        .into_iter()
        .find(|p| p.name == "prerender")
        .expect("a profile");
    let style = profile.style(1.0);
    let calm = Feelings::default();
    let actor = Actor::new(&style, person, &calm, Action::Idle);
    let mut scene = Scene::new(fine);
    build_figure(
        &mut scene,
        &actor,
        1.0,
        &Seen {
            yaw: 0.0,
            pitch: 0.0,
        },
    );
    scene
        .triangles
        .iter()
        .filter(|t| {
            of.iter()
                .any(|name| scene.parts[usize::from(t.part)].starts_with(name))
        })
        .count()
}

fn main() {
    let mut sum = [0, 0];
    for cut in Cut::ALL {
        let mut p = Person::someone(3);
        (p.hair, p.whiskers, p.hat) = (cut.hairdo(), Whiskers::NONE, Hat::None);
        let n = [1.0, 0.8].map(|fine| count(&p, fine, &["hair", "scalp"]));
        let cap = [1.0, 0.8].map(|fine| count(&p, fine, &["scalp"]));
        println!(
            "{:<12} {:>6} {:>6}   cap {:>6} {:>6}",
            cut.word(),
            n[0],
            n[1],
            cap[0],
            cap[1]
        );
        sum = [sum[0] + n[0], sum[1] + n[1]];
    }
    println!(
        "{:<12} {:>6} {:>6}",
        "mean",
        sum[0] / Cut::ALL.len(),
        sum[1] / Cut::ALL.len()
    );
    for beard in Beard::ALL {
        let mut p = Person::someone(3);
        (p.hair, p.whiskers, p.hat) = (Cut::Buzz.hairdo(), beard.whiskers(), Hat::None);
        let n = [1.0, 0.8].map(|fine| count(&p, fine, &["beard"]));
        println!("{:<12} {:>6} {:>6}", beard.word(), n[0], n[1]);
    }
}
