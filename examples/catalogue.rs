//! Every variant of one feature side by side, at the size a small game portrait has, and how far each is from its
//! nearest neighbour: `catalogue <flat|solid> <feature> <out.png> [scale] [only,these,names]`.
//!
//! Features: cut, hat, beard, outfit, weave, over, neck, mark, hurt, mood, years, shape (each pair compared end to end). The sheet shows the same row of variants for a
//! man, a woman and a heavier man. A pixel is changed when its channels differ by more than 48 in sum.
use procedural_characters::character::*;
use procedural_characters::Window;

const SIZE: [usize; 2] = [42, 60];
const GROUND: [u32; 3] = [196, 180, 150];
const ACROSS: usize = 10;

/// A name, the change it makes to a person and the face they pull.
type Variant = (String, Box<dyn Fn(&mut Person)>, Pose);

/// Sets one choice of the features.
type End = fn(&mut Shape, f64);

fn variant(name: &str, change: impl Fn(&mut Person) + 'static) -> Variant {
    (name.to_owned(), Box::new(change), Pose::default())
}

fn variants(feature: &str) -> Option<(f64, Vec<Variant>)> {
    let percent = |share: f64| share / 100.0 * (SIZE[0] * SIZE[1]) as f64;
    Some(match feature {
        "cut" => {
            use Cut::*;
            let all = [
                Buzz, Crop, SidePart, Pixie, CloseCurls, Curls, Bowl, Undercut, Long, Waves,
                Ringlets, CentrePart, HalfUp, Bob, Ponytail, HighTail, Braid, TwinBraids, Crown,
                LowBun, Bun, Receding, Tonsure, Forelock, Shaved,
            ];
            let of = |cut: Cut| variant(cut.name(), move |p| p.cut = cut);
            (percent(6.0), all.into_iter().map(of).collect())
        }
        "hat" => {
            use Hat::*;
            let all = [
                Coif, Kerchief, Headscarf, Hood, FeltCap, Beret, Brimmed, Straw, Helmet,
            ];
            let of = |hat: Hat| variant(hat.name(), move |p| p.hat = Some(hat));
            let bare = variant("none", |p| p.hat = None);
            (
                percent(6.0),
                std::iter::once(bare)
                    .chain(all.into_iter().map(of))
                    .collect(),
            )
        }
        "beard" => {
            use Beard::*;
            let all = [
                Stubble,
                Moustache,
                LongMoustache,
                Sideburns,
                Goatee,
                Trimmed,
                Full,
                Long,
                Braided,
            ];
            let of = |beard: Beard| variant(&format!("{beard:?}"), move |p| p.beard = Some(beard));
            let bare = variant("none", |p| p.beard = None);
            (
                percent(2.0),
                std::iter::once(bare)
                    .chain(all.into_iter().map(of))
                    .collect(),
            )
        }
        "outfit" => {
            use Outfit::*;
            let all = [
                Plain(Neckline::Crew),
                Tunic,
                LacedShirt,
                Kaftan,
                Gown,
                Robe,
                FurCoat,
                Jerkin,
                Mail,
            ];
            let of = |outfit: Outfit| variant(&format!("{outfit:?}"), move |p| p.outfit = outfit);
            (percent(2.0), all.into_iter().map(of).collect())
        }
        "weave" => {
            use Weave::*;
            let of = |weave: Weave| variant(&format!("{weave:?}"), move |p| p.wear.weave = weave);
            (
                percent(2.0),
                [Plain, Stripes, Check, Patches]
                    .into_iter()
                    .map(of)
                    .collect(),
            )
        }
        "over" => {
            use Over::*;
            let of = |over: Over| variant(&format!("{over:?}"), move |p| p.wear.over = Some(over));
            let all = [Apron, LeatherApron, Smock, Tabard, Waistcoat];
            let bare = variant("none", |p| p.wear.over = None);
            (
                percent(2.0),
                std::iter::once(bare)
                    .chain(all.into_iter().map(of))
                    .collect(),
            )
        }
        "neck" => {
            use Neckwear::*;
            let of =
                |neck: Neckwear| variant(&format!("{neck:?}"), move |p| p.wear.neck = Some(neck));
            let bare = variant("none", |p| p.wear.neck = None);
            let all = [Scarf, Tape, Chain, Strap];
            (
                percent(2.0),
                std::iter::once(bare)
                    .chain(all.into_iter().map(of))
                    .collect(),
            )
        }
        "mark" => {
            use Dirt::*;
            let dirt = |kind: Dirt| {
                variant(&format!("{kind:?}"), move |p| {
                    p.marks.dirt = 1.0;
                    p.marks.dirt_kind = kind;
                })
            };
            let mut all = vec![
                variant("none", |_| {}),
                variant("scar", |p| p.marks.scar = 1.0),
                variant("bandage", |p| p.marks.bandage = 1.0),
                variant("bruise", |p| p.marks.bruise = 1.0),
                variant("pallor", |p| p.marks.pallor = 1.0),
                variant("rings", |p| p.marks.rings = 1.0),
                variant("hollow", |p| p.marks.hollow = 1.0),
                variant("flush", |p| p.marks.flush = 1.0),
                variant("wet", |p| p.marks.wet = 1.0),
            ];
            all.extend([Soot, Flour, Clay, Sawdust, Ink, Soil].map(dirt));
            (10.0, all)
        }
        "mood" => {
            use Feeling::*;
            let of = |name: &str, pose| (name.to_owned(), Box::new(|_: &mut Person| {}) as _, pose);
            let rest = Pose::default();
            let mut all: Vec<Variant> = vec![
                of("none", rest),
                of(
                    "joy",
                    Pose {
                        smile: 95.0,
                        lids: -14.0,
                        cheek: 60.0,
                        open: 14.0,
                        ..rest
                    },
                ),
                of(
                    "anger",
                    Pose {
                        smile: -85.0,
                        worry: -100.0,
                        brow: -40.0,
                        tension: 40.0,
                        ..rest
                    },
                ),
                of(
                    "surprise",
                    Pose {
                        brow: 95.0,
                        worry: 60.0,
                        lids: 70.0,
                        open: 55.0,
                        jaw: Some(60.0),
                        round: 40.0,
                        ..rest
                    },
                ),
            ];
            all.extend(
                [Pain, Fear, Sadness, Shame, Weariness].map(|f| of(&format!("{f:?}"), Pose::of(f))),
            );
            (10.0, all)
        }
        "hurt" => {
            use Healing::*;
            let of = |name: &str, kind, part, side, healing| {
                variant(name, move |p| {
                    p.marks.hurts[0] = Hurt {
                        kind,
                        part,
                        side,
                        depth: 0.67,
                        healing,
                    }
                })
            };
            let (cut, gore, bruise) = (HurtKind::Cut, HurtKind::Gore, HurtKind::Bruise);
            let (brow, cheek, jaw) = (HurtPart::Brow, HurtPart::Cheek, HurtPart::Jaw);
            let mut all = vec![variant("none", |_| {})];
            for (part, name) in [(cheek, "cheek"), (brow, "brow"), (jaw, "jaw")] {
                for healing in [Fresh, Dressed, Scab, Fading, Scar] {
                    all.push(of(
                        &format!("{name} {healing:?}"),
                        gore,
                        part,
                        -1.0,
                        healing,
                    ));
                }
            }
            all.push(of("cut", cut, cheek, -1.0, Fresh));
            all.push(of("bruise", bruise, cheek, -1.0, Fresh));
            all.push(of("far side", gore, cheek, 1.0, Fresh));
            all.push(variant("sling", |p| {
                (p.marks.sling, p.marks.sling_side) = (1.0, -1.0)
            }));
            (10.0, all)
        }
        "shape" => {
            let of = |name: &str, set: End, end: f64| {
                variant(&format!("{name}{end:+}"), move |p| {
                    // A short cut, so that no hair hides the ears.
                    p.cut = Cut::Crop;
                    set(&mut p.face.shape, end)
                })
            };
            let all: [(&str, End); 5] = [
                ("bridge", |s, v| s.bridge = v),
                ("lips", |s, v| s.lips = v),
                ("tilt", |s, v| s.eye_tilt = v),
                ("chin", |s, v| s.chin = v),
                ("ears", |s, v| s.ears = v),
            ];
            let ends = all
                .into_iter()
                .flat_map(|(name, set)| [-1.0, 1.0].map(|end| of(name, set, end)));
            (10.0, ends.collect())
        }
        "years" => {
            let of = |years: u32| {
                variant(&years.to_string(), move |p| {
                    p.aging = Aging::at(f64::from(years), &p.identity)
                })
            };
            (
                10.0,
                [8, 13, 20, 35, 45, 55, 65, 75, 88]
                    .into_iter()
                    .map(of)
                    .collect(),
            )
        }
        _ => return None,
    })
}

#[cfg(feature = "flat")]
fn flat(person: &Person, pose: &Pose, window: &Window) -> Vec<u8> {
    use procedural_characters::svg::{Options, Portrait, Style};
    let mut portrait = Portrait::new(person, &Options::default());
    portrait.set_style(&Style {
        eyes: 1.14,
        mouth: 1.12,
        saturation: 1.0,
        contrast: 1.12,
        ..Style::NATURAL
    });
    portrait.draw(pose);
    portrait.paint(window)
}
#[cfg(not(feature = "flat"))]
fn flat(_: &Person, _: &Pose, _: &Window) -> Vec<u8> {
    panic!("built without the flat portrait")
}

#[cfg(feature = "solid")]
fn solid(person: &Person, pose: &Pose, window: &Window) -> Vec<u8> {
    use procedural_characters::renderer::View;
    use procedural_characters::sculpt::{SculptOptions, Sculpture};
    let options = SculptOptions {
        detail: 0.35,
        ..SculptOptions::default()
    };
    let mut portrait = Sculpture::new(person, &options);
    let yaw = -18.0 * person.part_side as f32;
    portrait.set_camera(View {
        yaw,
        body: yaw * 0.5,
        crop: 1.0,
        shadows: true,
        ..View::default()
    });
    portrait.draw(pose);
    portrait.paint(window)
}
#[cfg(not(feature = "solid"))]
fn solid(_: &Person, _: &Pose, _: &Window) -> Vec<u8> {
    panic!("built without the solid portrait")
}

fn changed(a: &[u8], b: &[u8]) -> usize {
    let far = |(a, b): (&[u8], &[u8])| {
        let gap: u32 = a
            .iter()
            .zip(b)
            .map(|(a, b)| u32::from(a.abs_diff(*b)))
            .sum();
        gap > 48
    };
    a.chunks(3)
        .zip(b.chunks(3))
        .filter(|&pair| far(pair))
        .count()
}

/// A PNG with stored, not compressed, rows.
fn png(width: usize, height: usize, rgb: &[u8]) -> Vec<u8> {
    let crc = |bytes: &[u8]| {
        !bytes.iter().fold(!0_u32, |crc, &byte| {
            (0..8).fold(crc ^ u32::from(byte), |c, _| {
                (c >> 1) ^ (0xedb8_8320 & (c & 1).wrapping_neg())
            })
        })
    };
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let body = [name.as_slice(), data].concat();
        out.extend(&body);
        out.extend(crc(&body).to_be_bytes());
    };
    let mut head = [(width as u32).to_be_bytes(), (height as u32).to_be_bytes()].concat();
    head.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &head);
    let raw: Vec<u8> = rgb
        .chunks(width * 3)
        .flat_map(|row| std::iter::once(0).chain(row.iter().copied()))
        .collect();
    let mut data = vec![0x78, 1];
    let blocks = raw.chunks(65_535).count();
    for (i, block) in raw.chunks(65_535).enumerate() {
        data.push(u8::from(i + 1 == blocks));
        data.extend((block.len() as u16).to_le_bytes());
        data.extend((!(block.len() as u16)).to_le_bytes());
        data.extend(block);
    }
    let (a, b) = raw.iter().fold((1_u32, 0_u32), |(a, b), &byte| {
        let a = (a + u32::from(byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    data.extend((b << 16 | a).to_be_bytes());
    chunk(b"IDAT", &data);
    chunk(b"IEND", &[]);
    out
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mode, feature, out, rest @ ..] = args.as_slice() else {
        return Err("expected flat or solid, a feature and an output file".into());
    };
    let draw = if mode == "flat" { flat } else { solid };
    let scale: usize = rest.first().map_or(Ok(3), |s| s.parse())?;
    let only: Vec<&str> = rest.get(1).map_or(Vec::new(), |s| s.split(',').collect());
    let (least, mut all) = variants(feature).ok_or("no such feature")?;
    all.retain(|(name, _, _)| only.is_empty() || only.contains(&name.as_str()));
    let window = Window {
        x: -70.0,
        y: 312.0 - 270.0 * SIZE[1] as f64 / SIZE[0] as f64,
        width: 540.0,
        size: SIZE,
    };
    let people = &actors()[..3];
    let rows = all.len().div_ceil(ACROSS);
    let [w, h] = SIZE.map(|n| n * scale);
    let (width, height) = (all.len().min(ACROSS) * w, rows * people.len() * h);
    let mut sheet = vec![0_u8; width * height * 3];
    let mut nearest = vec![(usize::MAX, String::new()); all.len()];
    for (n, who) in people.iter().enumerate() {
        let pictures: Vec<Vec<u8>> = all
            .iter()
            .map(|(_, change, pose)| {
                let mut person = who.clone();
                (person.hat, person.glasses, person.beard) = (None, None, None);
                person.outfit = Outfit::Plain(Neckline::Crew);
                change(&mut person);
                let over = |p: &[u8]| {
                    let a = u32::from(p[3]);
                    std::array::from_fn::<u8, 3, _>(|i| {
                        ((u32::from(p[i]) * a + GROUND[i] * (255 - a)) / 255) as u8
                    })
                };
                draw(&person, pose, &window)
                    .chunks(4)
                    .flat_map(over)
                    .collect()
            })
            .collect();
        for (i, picture) in pictures.iter().enumerate() {
            let rival = |j: usize| j != i && (feature != "shape" || j / 2 == i / 2);
            for (j, other) in pictures.iter().enumerate().filter(|(j, _)| rival(*j)) {
                let gap = changed(picture, other);
                if gap < nearest[i].0 {
                    nearest[i] = (gap, format!("{} ({})", all[j].0, who.name));
                }
            }
            let (left, top) = (i % ACROSS * w, (i / ACROSS + n * rows) * h);
            for y in 0..h {
                for x in 0..w {
                    let from = (y / scale * SIZE[0] + x / scale) * 3;
                    let to = ((top + y) * width + left + x) * 3;
                    sheet[to..to + 3].copy_from_slice(&picture[from..from + 3]);
                }
            }
        }
    }
    std::fs::write(out, png(width, height, &sheet))?;
    let total = (SIZE[0] * SIZE[1]) as f64;
    for ((name, _, _), (gap, other)) in all.iter().zip(&nearest).filter(|(_, n)| n.0 != usize::MAX)
    {
        let verdict = if *gap as f64 >= least { "ok " } else { "LOW" };
        println!(
            "{verdict} {name:<16} {gap:>4} px {:>5.1}%  nearest {other}",
            *gap as f64 / total * 100.0
        );
    }
    Ok(())
}
