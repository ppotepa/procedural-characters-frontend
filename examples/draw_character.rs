//! Draw one person both ways: `draw_character <seed-or-actor-name> <index> <output-folder> [mood] [milliseconds]`.
//! With a mood the person speaks a line, and the picture is that moment of it.
use procedural_characters::{
    articulation::Activity,
    character::{actors, gallery, Pose},
    renderer::{render_character, View},
    scene::{Scene, SceneSampler, SceneSettings},
    sculpt::{sculpt, SculptOptions},
    speech::Language,
    svg::{render, Options, Style},
};
use std::{fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let source = args.next().ok_or("expected a seed or an actor name")?;
    let index: usize = args.next().ok_or("expected an index")?.parse()?;
    let folder = PathBuf::from(args.next().ok_or("expected an output folder")?);
    // An actor's name picks that actor, whatever the index.
    let person = match actors().into_iter().find(|p| p.name == source) {
        Some(actor) => actor,
        None => gallery(&source)?
            .into_iter()
            .nth(index)
            .ok_or("no person at that index")?,
    };
    let mut view = View {
        shadows: true,
        ..View::default()
    };
    let mut pose = Pose::default();
    if let Some(mood) = args.next() {
        let time = args.next().map_or(Ok(0.0), |t| t.parse())?;
        let scene = Scene::new(SceneSettings {
            mood: &mood,
            activity: Some(Activity::Speech),
            text: "Hello! Have you seen the baker this morning?",
            language: Language::English,
            ..SceneSettings::default()
        })?;
        let sampler = SceneSampler::new(person.identity.resting(), person.actor_index)?;
        let frame = sampler.sample(&scene, time, 0.0)?;
        pose = Pose::from(&frame);
        view = view.with_frame(&frame);
    }
    fs::create_dir_all(&folder)?;
    let options = Options {
        size: Some(512),
        ..Default::default()
    };
    let portrait = render(&person, &pose, &Style::NATURAL, &options);
    fs::write(folder.join("portrait.svg"), portrait)?;

    let record = sculpt(&person, &pose, &SculptOptions::default());
    let tile = render_character(&record, 512, view)?;
    let mut file = std::io::BufWriter::new(fs::File::create(folder.join("portrait.ppm"))?);
    write!(file, "P6\n{} {}\n255\n", tile.size, tile.size)?;
    for pixel in tile.rgba.as_chunks::<4>().0 {
        if pixel[3] == 0 {
            file.write_all(&[49, 66, 76])?;
        } else {
            file.write_all(&pixel[..3])?;
        }
    }
    file.flush()?;
    Ok(())
}
