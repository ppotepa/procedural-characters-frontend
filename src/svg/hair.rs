//! The cuts that have no base art. Their paths share a 280-unit temple span; each has its own parting.
use super::dom::{Node, Svg};
use crate::character::{random_source, Cut, Person};
use std::fmt::Write;

struct Paths {
    front: &'static str,
    back: Option<&'static str>,
    locks: &'static str,
}

/// The base cuts never come here; they fall to the last arm.
fn paths(cut: Cut) -> Paths {
    match cut {
        Cut::Waves => Paths {
            back: Some("M64 172 Q-4 230 32 340 C-8 418 58 432 30 495 Q114 493 122 447 H284 Q350 487 380 453 Q332 420 366 347 Q385 257 325 159Z"),
            front: "M62 352 C18 317 43 257 34 210 Q30 148 76 129 Q86 76 151 87 Q206 48 259 87 Q330 78 349 161 Q380 196 341 320 Q328 253 315 219 Q252 238 162 169 Q153 210 79 242 Q90 308 62 352Z",
            locks: "M56 228 Q46 119 141 117 Q76 155 56 228 M135 115 Q238 36 308 145 Q241 83 135 115 M180 152 Q242 187 299 179 Q266 210 180 152",
        },
        // The front of the curls is drawn by `curly_shape`.
        Cut::Curls => Paths {
            back: Some("M48 182 Q13 248 68 309 L308 305 Q380 264 338 185Z"),
            front: "",
            locks: "M63 187 Q22 141 89 137 Q54 153 63 187 M101 133 Q94 80 152 98 Q121 100 101 133 M159 151 Q171 86 228 137 Q188 115 159 151 M233 92 Q292 77 284 135 Q269 97 233 92 M293 178 Q319 131 341 186 Q314 161 293 178",
        },
        Cut::SidePart => Paths {
            back: None,
            front: "M63 287 Q29 200 68 148 Q77 92 137 93 Q213 48 273 102 Q341 107 342 213 L333 285 L306 209 Q273 191 261 153 Q205 218 88 209Z",
            locks: "M68 187 Q123 75 250 106 Q137 106 68 187 M96 190 Q194 158 235 123 Q210 172 96 190 M280 125 Q323 143 325 200 Q307 149 280 125",
        },
        Cut::Pixie => Paths {
            back: None,
            front: "M65 300 Q28 249 54 192 L33 199 Q37 129 111 111 L86 90 Q134 71 171 88 Q238 46 298 100 L325 91 L320 127 Q378 169 339 271 L306 206 Q277 208 251 165 Q237 204 169 224 L185 199 Q139 237 88 240Z",
            locks: "M61 176 Q94 103 203 107 Q135 117 61 176 M103 212 Q199 148 227 116 Q207 173 103 212 M257 106 Q315 126 316 184 Q278 131 257 106",
        },
        Cut::Long => Paths {
            back: Some("M53 210 C3 330 65 445 9 576 L113 556 Q143 513 141 446 L252 414 Q250 544 307 592 L390 625 Q346 526 359 381 Q375 190 288 121Z"),
            front: "M51 474 Q62 388 33 293 C8 81 154 66 203 91 C307 64 379 166 351 324 Q334 405 364 524 Q299 426 322 288 Q242 259 202 157 Q178 235 79 264 Q101 372 51 474Z",
            locks: "M52 316 Q20 123 180 108 Q62 155 52 316 M222 104 Q345 121 341 271 Q309 148 222 104 M213 134 Q264 210 301 229 Q249 218 213 134",
        },
        _ => Paths {
            back: None,
            front: "M62 278 Q28 185 79 136 Q132 73 202 88 Q328 73 345 208 L338 293 Q295 196 235 190 Q139 169 85 226Z",
            locks: "M64 209 Q72 102 189 105 Q100 132 64 209 M106 182 Q149 111 203 106 Q137 150 106 182 M233 104 Q293 101 322 193 Q270 124 233 104",
        },
    }
}

/// Keep the temple anchors fixed. Each lock arcs out from neighbouring roots on a common dome, so varying its
/// depth never exposes the scalp.
fn curly_shape(phase: f64) -> String {
    const CROWN: [[f64; 2]; 7] = [
        [43.0, 144.0],
        [82.0, 103.0],
        [131.0, 82.0],
        [192.0, 72.0],
        [251.0, 77.0],
        [311.0, 101.0],
        [350.0, 141.0],
    ];
    const FRINGE: [[f64; 2]; 6] = [
        [317.0, 218.0],
        [284.0, 209.0],
        [233.0, 201.0],
        [193.0, 212.0],
        [131.0, 203.0],
        [83.0, 215.0],
    ];
    let mut random = random_source(&format!("curl/{phase}"));
    let mut vary = |n: f64| ((random.next() * 2.0 - 1.0) * n).round();
    let mut edge = |roots: &[[f64; 2]], side: f64| {
        let mut path = String::new();
        let [mut x, mut y] = roots[0];
        for (i, &[rx, ry]) in roots.iter().enumerate().skip(1) {
            let last = i == roots.len() - 1;
            let u = rx + if last { 0.0 } else { vary(8.0) };
            let v = ry + if last { 0.0 } else { vary(7.0) };
            let height = 22.0 + vary(9.0);
            let lean = vary(10.0);
            let slope = (v - y) * 0.35;
            let _ = write!(
                path,
                " C{} {} {} {} {u} {v}",
                x + lean + slope,
                y + side * height,
                u + lean + slope,
                v + side * (height + vary(9.0))
            );
            (x, y) = (u, v);
        }
        path
    };
    let crown = edge(&CROWN, -1.0);
    let fringe = edge(&FRINGE, 1.0);
    format!("M59 282 Q12 263 34 219 Q-3 171 43 144{crown} Q390 160 365 214 Q383 257 337 282 L317 218{fringe} Q67 250 59 282Z")
}

fn lock(svg: &mut Svg, group: Node, d: &str, person: &Person) {
    svg.add(
        group,
        "path",
        &[
            ("d", &d),
            ("fill", &person.hair_color),
            ("stroke", &"#302324"),
            ("stroke-width", &5),
            ("stroke-linejoin", &"round"),
        ],
    );
}

/// Draw a custom cut in place of the base hair and give back its highlights.
pub(super) fn custom_hair(
    svg: &mut Svg,
    hair: Node,
    hair_back: Node,
    person: &Person,
    head_anchor: [f64; 2],
) -> Node {
    let cut = person.cut;
    let hat = person.hat.is_some();
    let Paths { front, back, locks } = paths(cut);
    let front = if cut == Cut::Curls {
        curly_shape(person.hair_phase)
    } else {
        front.to_owned()
    };
    let scale = (120.0 + 30.0 * person.face.fatness) / 140.0;
    // The paths are authored around x=200 with the head pivot at y=440.
    let matrix = format!(
        "translate({} {}) scale({} 1) translate(-200 0)",
        head_anchor[0],
        head_anchor[1] - 440.0,
        person.part_side * scale
    );
    svg.unset(hair, "transform");
    svg.clear(hair);
    let front_group = svg.create("g", &[("transform", &matrix)]);
    let back_group = svg.create("g", &[("transform", &matrix)]);
    if let Some(d) = back {
        lock(svg, back_group, d, person);
    }
    if cut == Cut::Bun && !hat {
        lock(
            svg,
            back_group,
            "M207 145 C156 128 165 47 247 48 Q343 46 319 144Z",
            person,
        );
    }
    if !svg.children(back_group).is_empty() {
        svg.append(hair_back, &[back_group]);
    }
    if hat {
        // Fold the crown under the hat, keeping the longer strands at the temples.
        svg.set(
            front_group,
            "transform",
            format_args!("{matrix} translate(0 68) scale(1 .74)"),
        );
    }
    lock(svg, front_group, &front, person);
    let highlights = svg.layer("g", "hair-highlights", &[]);
    svg.add(
        highlights,
        "path",
        &[("d", &locks), ("fill", &"#ffdfae"), ("opacity", &0.34)],
    );
    svg.append(front_group, &[highlights]);
    svg.append(hair, &[front_group]);
    highlights
}
