# procedural-characters-frontend

Seeded people in Rust: one description drawn as a layered vector portrait (2D) and as a mesh (3D), posed by the same
speech, emotion and idle motion. No dependencies, no browser, no Node. It is translated from the JavaScript studio
[procedural-characters](https://github.com/ppotepa/procedural-characters) and is not kept in step with it.

| Module | What it does |
| --- | --- |
| `character` | people from a seed, four authored actors, or your own `Traits`; the `Pose` both renderers read |
| `scene`, `speech`, `articulation`, `emotion`, `animation` | moods, spoken lines, blinks and idle motion as frames |
| `svg` | the frontal portrait: `render` gives SVG text, `Portrait::paint` gives pixels |
| `sculpt`, `renderer` | the solid portrait: `Sculpture` poses and paints like `Portrait`; a mesh and a CPU renderer for it |
| `postfx`, `color`, `atlas` | palettes, dithers and atlases for a retro look |

```rust
use procedural_characters::character::{gallery, Pose};
use procedural_characters::svg::{Options, Portrait, Style, View};

let person = &gallery("garden")?[4];
let mut portrait = Portrait::new(person, &Options::default());
portrait.set_style(&Style::NATURAL);
portrait.draw(&Pose { smile: 40.0, ..Pose::default() });
let svg: String = portrait.to_string();
let rgba: Vec<u8> = portrait.paint(&View::whole(96));
```

Both portraits take the same `Person`, `Pose` and window, so a program can change one for the other:

```rust
use procedural_characters::character::{gallery, Pose};
use procedural_characters::sculpt::{SculptOptions, Sculpture};
use procedural_characters::{renderer, svg};

let person = &gallery("garden")?[4];
let options = SculptOptions { detail: 0.35, ..SculptOptions::default() }; // enough for a small picture
let mut portrait = Sculpture::new(person, &options);
portrait.set_camera(renderer::View { yaw: -18.0, shadows: true, ..renderer::View::default() });
portrait.draw(&Pose { smile: 40.0, ..Pose::default() });
let rgba: Vec<u8> = portrait.paint(&svg::View::whole(96));
```

`cargo run --release --example draw_character -- garden 4 out "Radość" 400` writes one person as SVG and as a 3D
picture; `cargo run --release --example paint_people -- garden 96 out` paints twenty without a browser.

`Portrait::paint` reads only what these portraits contain; it is not a general SVG renderer.

The head, eyebrow and base hair outlines in `src/svg/art.rs` come from faces.js (Apache 2.0): keep
[its notice](LICENSE-facesjs) with any use.
