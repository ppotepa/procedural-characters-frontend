//! Headwear: a few designs made of one fabric gradient, panels, stitches and highlights.
use super::dom::{Node, Svg};
use super::village_hats;
use crate::character::{Color, Hat, Person};

const INK: &str = "#382622";
const WARM_WHITE: [f64; 3] = [255.0, 241.0, 217.0];
const SHADOW: [f64; 3] = [34.0, 27.0, 35.0];
const PANEL: [f64; 3] = [32.0, 25.0, 34.0];

/// The group of one hat and the colours its parts are painted with.
pub(super) struct Cloth<'a> {
    svg: &'a mut Svg,
    node: Node,
    pub(super) fill: String,
    panel: Color,
    pub(super) shadow: Color,
    pub(super) light: Color,
    trim: Color,
}

impl Cloth<'_> {
    pub(super) fn outlined(&mut self, d: &str, fill: &str) {
        self.svg.add(
            self.node,
            "path",
            &[
                ("d", &d),
                ("fill", &fill),
                ("stroke", &INK),
                ("stroke-width", &4),
                ("stroke-linejoin", &"round"),
            ],
        );
    }
    pub(super) fn fabric(&mut self, d: &str) {
        let fill = self.fill.clone();
        self.outlined(d, &fill);
    }
    pub(super) fn panel(&mut self, d: &str) {
        self.outlined(d, &self.panel.to_string());
    }
    pub(super) fn shaded(&mut self, d: &str) {
        self.outlined(d, &self.shadow.to_string());
    }
    pub(super) fn line(&mut self, d: &str, stroke: &str, opacity: f64, width: f64) -> Node {
        self.svg.add(
            self.node,
            "path",
            &[
                ("d", &d),
                ("fill", &"none"),
                ("stroke", &stroke),
                ("opacity", &opacity),
                ("stroke-width", &width),
                ("stroke-linecap", &"round"),
            ],
        )
    }
    pub(super) fn stitch(&mut self, d: &str, opacity: f64, width: f64) {
        self.line(d, INK, opacity, width);
    }
    fn dashed(&mut self, d: &str, opacity: f64, width: f64, dash: &str) {
        let node = self.line(d, INK, opacity, width);
        self.svg.set(node, "stroke-dasharray", dash);
    }
    pub(super) fn highlight(&mut self, d: &str, opacity: f64, width: f64) {
        let light = self.light.to_string();
        self.line(d, &light, opacity, width);
    }
    pub(super) fn accent(&mut self, d: &str, opacity: f64) {
        self.svg.add(
            self.node,
            "path",
            &[("d", &d), ("fill", &self.trim), ("opacity", &opacity)],
        );
    }
}

fn beanie(c: &mut Cloth) {
    c.fabric("M61 207 C53 169 66 124 90 96 C117 65 154 52 200 51 C248 50 288 66 314 95 C338 122 348 172 339 207 Q201 223 61 207 Z");
    c.panel("M65 190 Q200 204 335 190 L340 220 Q200 240 60 220 Z");
    for step in 0..=26 {
        let x = f64::from(70 + step * 10);
        let arc = 1.0 - ((x - 200.0) / 140.0).powi(2);
        let d = format!(
            "M{x} {} Q{} {} {x} {}",
            194.0 + arc * 5.0,
            x + 1.0,
            206.0 + arc * 8.0,
            219.0 + arc * 8.0
        );
        c.stitch(&d, 0.28, 2.4);
    }
    c.stitch(
        "M99 175 Q113 103 166 62 M268 172 Q263 110 226 55",
        0.25,
        2.4,
    );
    c.stitch("M70 187 Q200 200 330 187", 0.38, 1.8);
}

fn cap(c: &mut Cloth) {
    c.fabric(
        "M64 205 Q60 134 99 97 Q135 60 199 58 Q271 58 309 99 Q340 134 342 208 Q207 228 64 205 Z",
    );
    c.stitch(
        "M70 195 Q200 209 338 200 M134 193 Q135 104 190 63 M255 195 Q256 105 207 63",
        0.43,
        2.3,
    );
    c.accent("M190 60 Q199 50 211 59 Q207 65 190 60 Z", 0.8);
    c.shaded("M69 203 Q154 185 247 190 Q334 194 365 211 Q384 221 374 230 Q354 239 308 226 Q199 209 74 226 Q61 220 69 203 Z");
    c.highlight("M74 208 Q174 188 269 199 Q328 205 359 219", 0.43, 2.5);
    c.dashed(
        "M75 219 Q175 203 265 215 Q317 222 348 230",
        0.24,
        1.6,
        "5 5",
    );
}

fn beret(c: &mut Cloth) {
    c.fabric("M61 202 Q47 179 56 149 Q70 103 119 74 C165 48 222 49 270 71 Q335 96 352 139 Q363 167 341 202 Q242 217 61 202 Z");
    c.accent(
        "M187 58 Q182 47 190 43 Q195 43 198 47 Q189 49 194 58 Z",
        0.72,
    );
    c.shaded("M61 193 Q175 202 250 193 Q313 188 342 185 L340 208 Q214 229 61 212 Z");
    c.stitch(
        "M63 180 Q116 109 197 99 Q264 88 311 111 M261 193 Q318 185 338 155",
        0.29,
        2.6,
    );
    c.highlight("M76 156 Q98 110 157 85 Q179 75 213 73", 0.34, 3.2);
    c.dashed("M70 207 Q206 218 333 202", 0.48, 1.8, "4 5");
}

fn bucket(c: &mut Cloth) {
    c.shaded(
        "M70 170 Q200 150 330 170 L371 218 Q334 229 299 226 Q200 237 100 226 Q49 229 30 219 Z",
    );
    c.fabric("M59 199 L75 155 L86 112 Q93 82 128 70 Q205 45 278 72 Q314 84 321 111 L341 199 Q214 222 59 199 Z");
    c.panel("M63 180 Q199 201 336 180 L342 201 Q201 223 58 201 Z");
    c.stitch(
        "M94 111 Q193 80 310 111 M79 157 Q192 134 323 157",
        0.42,
        2.2,
    );
    c.dashed(
        "M44 214 Q200 235 355 214 M56 207 Q200 226 344 207",
        0.52,
        1.7,
        "4 5",
    );
    c.highlight("M70 187 Q191 206 325 187", 0.38, 1.9);
    c.accent(
        "M109 138 a3.4 3.4 0 1 1 0 .1 Z M285 138 a3.4 3.4 0 1 1 0 .1 Z",
        0.55,
    );
}

fn flat_cap(c: &mut Cloth) {
    c.fabric("M56 202 Q58 158 85 120 Q112 84 156 72 Q208 58 254 74 Q320 93 340 140 Q356 174 346 203 Q219 219 56 202 Z");
    c.shaded("M59 197 Q152 202 231 189 Q311 177 356 194 Q372 201 365 211 Q340 226 293 215 Q228 205 163 212 Q103 222 58 214 Z");
    c.panel("M59 200 Q89 152 156 120 Q236 80 291 102 Q324 117 343 160 Q355 173 347 190 Q306 182 243 192 Q151 207 59 200 Z");
    c.dashed(
        "M66 197 Q157 201 241 188 Q318 177 342 186 M107 170 Q183 110 274 107",
        0.38,
        2.1,
        "5 4",
    );
    c.highlight("M86 130 Q111 91 169 77 Q220 68 258 82", 0.36, 3.1);
}

fn fedora(c: &mut Cloth) {
    c.shaded("M71 178 Q199 157 330 179 C365 188 397 201 396 213 Q394 229 332 231 Q295 234 250 224 Q204 217 167 224 Q109 235 59 228 Q7 222 5 210 Q6 192 71 178 Z");
    c.fabric("M65 192 L78 125 Q82 91 111 68 Q139 48 166 65 Q199 80 231 63 Q269 44 292 69 Q324 95 330 123 L338 190 Q248 214 65 192 Z");
    c.shaded("M67 172 Q204 197 334 171 L338 195 Q205 220 63 195 Z");
    c.accent("M68 187 Q199 212 336 186 L337 192 Q201 217 65 193 Z", 0.67);
    c.stitch(
        "M123 72 Q158 92 197 91 Q238 91 273 71 M106 116 Q111 89 129 82 M294 113 Q290 92 275 82",
        0.49,
        2.5,
    );
    c.highlight(
        "M22 213 Q89 227 151 218 M252 219 Q337 235 378 218",
        0.38,
        2.6,
    );
}

pub(super) fn draw_hat(svg: &mut Svg, head: Node, person: &Person, id: &str) {
    let Some(hat) = person.hat else {
        return;
    };
    let color = village_hats::colour(hat, person);
    let shadow = color.mix(SHADOW, 0.36);
    let fatness = person.face.fatness.clamp(0.0, 1.0);
    let scale = (120.0 + 30.0 * fatness) / 140.0;
    let node = svg.layer(
        "g",
        "headwear",
        &[(
            "transform",
            &format!("translate(200 0) scale({scale} 1) translate(-200 0)"),
        )],
    );
    svg.set(node, "data-hat", hat.name());
    let gradient_id = format!("{id}-hat-fabric");
    let defs = svg.add(node, "defs", &[]);
    let gradient = svg.add(
        defs,
        "linearGradient",
        &[
            ("id", &gradient_id),
            ("x1", &"20%"),
            ("y1", &"5%"),
            ("x2", &"75%"),
            ("y2", &"98%"),
        ],
    );
    for (offset, tone) in [
        ("0%", color.mix(WARM_WHITE, 0.23)),
        ("58%", color),
        ("100%", shadow),
    ] {
        svg.add(
            gradient,
            "stop",
            &[("offset", &offset), ("stop-color", &tone)],
        );
    }
    let mut cloth = Cloth {
        svg,
        node,
        fill: format!("url(#{gradient_id})"),
        panel: color.mix(PANEL, 0.17),
        shadow,
        light: color.mix(WARM_WHITE, 0.34),
        trim: person.accent,
    };
    match hat {
        Hat::Beanie => beanie(&mut cloth),
        Hat::Cap => cap(&mut cloth),
        Hat::Beret => beret(&mut cloth),
        Hat::Bucket => bucket(&mut cloth),
        Hat::FlatCap => flat_cap(&mut cloth),
        Hat::Fedora => fedora(&mut cloth),
        other => {
            village_hats::draw(&mut cloth, other, person);
        }
    }
    svg.append(head, &[node]);
}
