//! Paints the tree of a portrait into pixels, without a browser.
//!
//! It knows what the portraits use: paths and basic shapes, gradients, clips, masks, group opacity, `use`,
//! dashes, the skin picture and the root's saturation and contrast. It is not a general SVG reader.
mod ink;
mod shape;

use super::dom::{Node, Svg};
use super::path;
use ink::Ink;
pub(super) use shape::Line;
use shape::{align, cover, extent, reach, stroke, Matrix, Pen, Point};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

/// The part of the drawing to show, in portrait units, and the size of the picture in pixels.
/// The whole drawing is 670 units square from (-135, 20); the face lies around (200, 300).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: f64,
    pub y: f64,
    /// Units across the picture; its height follows from the size.
    pub width: f64,
    pub size: [usize; 2],
}

impl View {
    /// The whole portrait in a square.
    pub fn whole(size: usize) -> Self {
        Self {
            x: -135.0,
            y: 20.0,
            width: 670.0,
            size: [size; 2],
        }
    }
}

struct Tree<'a> {
    svg: &'a Svg,
    ids: BTreeMap<&'a str, Node>,
    size: [usize; 2],
    /// Pixels to a portrait unit.
    scale: f64,
    /// Clips already worked out, with the placing they were asked for.
    clips: RefCell<Vec<Clip>>,
}

type Clip = (Node, Matrix, Rc<Vec<f32>>);

/// What a shape covers: the pixels it may touch, and the share of every pixel of the picture.
struct Area {
    reach: [usize; 4],
    share: Vec<f32>,
}

/// Attributes that children take over from their group.
#[derive(Clone, Copy)]
struct State<'a> {
    fill: &'a str,
    stroke: &'a str,
    width: f64,
    fill_opacity: f32,
    stroke_opacity: f32,
    round_caps: bool,
    round_joins: bool,
    dash: &'a str,
    place: Matrix,
}

/// Premultiplied colour.
type Layer = Vec<[f32; 4]>;

/// A number, or a percentage as a fraction.
fn number(text: Option<&str>, other: f64) -> f64 {
    let Some(text) = text else { return other };
    match text.strip_suffix('%') {
        Some(percent) => percent.parse().map_or(other, |v: f64| v / 100.0),
        None => text.parse().unwrap_or(other),
    }
}

/// Paint the tree: straight RGBA, row by row.
pub fn paint(svg: &Svg, view: &View) -> Vec<u8> {
    let root = svg.root();
    let scale = view.size[0] as f64 / view.width;
    let tree = Tree {
        svg,
        ids: svg
            .descendants(root)
            .into_iter()
            .filter_map(|n| Some((svg.get(n, "id")?, n)))
            .collect(),
        size: view.size,
        scale,
        clips: RefCell::default(),
    };
    let state = State {
        fill: "#000",
        stroke: "none",
        width: 1.0,
        fill_opacity: 1.0,
        stroke_opacity: 1.0,
        round_caps: false,
        round_joins: false,
        dash: "",
        place: Matrix([scale, 0.0, 0.0, scale, -view.x * scale, -view.y * scale]),
    };
    let mut layer = vec![[0.0; 4]; view.size[0] * view.size[1]];
    for &child in svg.children(root) {
        tree.draw(child, state, None, &mut layer);
    }
    let style = svg.get(root, "style").unwrap_or_default();
    let factor = |name: &str| {
        let value = style.split_once(name).and_then(|(_, v)| v.split_once(')'));
        value.and_then(|(v, _)| v.parse().ok()).unwrap_or(1.0_f32)
    };
    let (saturation, contrast) = (factor("saturate("), factor("contrast("));
    layer
        .into_iter()
        .flat_map(|[r, g, b, a]| {
            let c = [r, g, b].map(|v| if a > 0.0 { v / a } else { 0.0 });
            let gray = 0.213 * c[0] + 0.715 * c[1] + 0.072 * c[2];
            let [r, g, b] = c.map(|v| {
                let v = (gray + (v - gray) * saturation).clamp(0.0, 1.0);
                (v - 0.5) * contrast + 0.5
            });
            [r, g, b, a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        })
        .collect()
}

fn multiply(into: &mut Option<Vec<f32>>, by: &[f32]) {
    match into {
        Some(cover) => cover.iter_mut().zip(by).for_each(|(a, b)| *a *= b),
        None => *into = Some(by.to_vec()),
    }
}

impl<'a> Tree<'a> {
    fn named(&self, value: Option<&str>) -> Option<Node> {
        let id = value?.strip_prefix("url(#")?.strip_suffix(')')?;
        self.ids.get(id).copied()
    }

    fn inherit(&self, node: Node, mut state: State<'a>) -> State<'a> {
        let get = |name| self.svg.get(node, name);
        state.fill = get("fill").unwrap_or(state.fill);
        state.stroke = get("stroke").unwrap_or(state.stroke);
        state.width = number(get("stroke-width"), state.width);
        state.fill_opacity = number(get("fill-opacity"), state.fill_opacity.into()) as f32;
        state.stroke_opacity = number(get("stroke-opacity"), state.stroke_opacity.into()) as f32;
        state.round_caps = get("stroke-linecap").map_or(state.round_caps, |v| v == "round");
        state.round_joins = get("stroke-linejoin").map_or(state.round_joins, |v| v == "round");
        state.dash = get("stroke-dasharray").unwrap_or(state.dash);
        if let Some(own) = get("transform") {
            state.place = state.place.then(Matrix::parse(own));
        }
        state
    }

    /// The outline of a shape in its own units; empty for anything else.
    fn outline(&self, node: Node) -> Vec<Line> {
        let at = |name| number(self.svg.get(node, name), 0.0);
        let ring = |x: f64, y: f64, rx: f64, ry: f64| {
            let points = (0..48).map(|i| {
                let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 48.0).sin_cos();
                [x + rx * cos, y + ry * sin]
            });
            vec![Line {
                points: points.collect(),
                closed: true,
            }]
        };
        match self.svg.tag(node) {
            "path" => path::lines(self.svg.get(node, "d").unwrap_or_default(), self.scale),
            "circle" => ring(at("cx"), at("cy"), at("r"), at("r")),
            "ellipse" => ring(at("cx"), at("cy"), at("rx"), at("ry")),
            "rect" => {
                let (x, y, w, h) = (at("x"), at("y"), at("width"), at("height"));
                let r = at("rx").max(at("ry")).min(w / 2.0).min(h / 2.0);
                let corners = [
                    (x + w - r, y + h - r),
                    (x + r, y + h - r),
                    (x + r, y + r),
                    (x + w - r, y + r),
                ];
                let steps = if r > 0.0 { 6 } else { 0 };
                let points = corners.iter().enumerate().flat_map(|(k, &(cx, cy))| {
                    (0..=steps).map(move |i| {
                        let part = k as f64 + f64::from(i) / f64::from(steps.max(1));
                        let (sin, cos) = (part * std::f64::consts::FRAC_PI_2).sin_cos();
                        [cx + r * cos, cy + r * sin]
                    })
                });
                vec![Line {
                    points: points.collect(),
                    closed: true,
                }]
            }
            _ => Vec::new(),
        }
    }

    fn fill_cover(&self, lines: &[Line], place: Matrix) -> Area {
        let placed: Vec<Vec<Point>> = lines
            .iter()
            .map(|l| l.points.iter().map(|p| place.apply(*p)).collect())
            .collect();
        self.area(&placed)
    }

    fn area(&self, pieces: &[Vec<Point>]) -> Area {
        Area {
            reach: reach(pieces.iter().flatten(), self.size),
            share: cover(pieces.iter().map(Vec::as_slice), self.size),
        }
    }

    fn stroke_cover(&self, lines: &[Line], state: &State) -> Area {
        let dash: Vec<f64> = state
            .dash
            .split([' ', ','])
            .filter_map(|v| v.parse().ok())
            .collect();
        let pen = Pen {
            width: state.width,
            round_caps: state.round_caps,
            round_joins: state.round_joins,
            dash: &dash,
        };
        let mut pieces = stroke(lines, &pen);
        for point in pieces.iter_mut().flatten() {
            *point = state.place.apply(*point);
        }
        align(&mut pieces);
        self.area(&pieces)
    }

    /// What a clip path leaves visible, in the units of the element that asks for it.
    fn clip(&self, clip: Node, place: Matrix) -> Rc<Vec<f32>> {
        let known = |c: &&Clip| c.0 == clip && c.1 == place;
        if let Some((_, _, cover)) = self.clips.borrow().iter().find(known) {
            return cover.clone();
        }
        let cover = Rc::new(self.work_out_clip(clip, place));
        self.clips.borrow_mut().push((clip, place, cover.clone()));
        cover
    }

    fn work_out_clip(&self, clip: Node, place: Matrix) -> Vec<f32> {
        let mut out = vec![0.0; self.size[0] * self.size[1]];
        for &child in self.svg.children(clip) {
            self.clip_shape(child, place, &mut out);
        }
        if let Some(outer) = self.named(self.svg.get(clip, "clip-path")) {
            let outer = self.clip(outer, place);
            out.iter_mut().zip(outer.iter()).for_each(|(a, b)| *a *= b);
        }
        out
    }

    fn clip_shape(&self, node: Node, place: Matrix, out: &mut [f32]) {
        let svg = self.svg;
        if svg.get(node, "display") == Some("none") {
            return;
        }
        let place = place.then(Matrix::parse(
            svg.get(node, "transform").unwrap_or_default(),
        ));
        let mut own = vec![0.0; out.len()];
        if svg.tag(node) == "use" {
            if let Some(&target) = self.used(node) {
                self.clip_shape(target, place, &mut own);
            }
        } else {
            own = self.fill_cover(&self.outline(node), place).share;
        }
        if let Some(clip) = self.named(svg.get(node, "clip-path")) {
            let clip = self.clip(clip, place);
            own.iter_mut().zip(clip.iter()).for_each(|(a, b)| *a *= b);
        }
        out.iter_mut().zip(own).for_each(|(a, b)| *a = a.max(b));
    }

    fn used(&self, node: Node) -> Option<&Node> {
        let id = self.svg.get(node, "href")?.strip_prefix('#')?;
        self.ids.get(id)
    }

    /// The brightness of a mask's drawing, times its opacity.
    fn mask(&self, mask: Node, state: State<'a>) -> Vec<f32> {
        let mut layer = vec![[0.0; 4]; self.size[0] * self.size[1]];
        let state = State {
            fill: "#000",
            stroke: "none",
            ..state
        };
        let bounds = self.svg.get(mask, "width").map(|_| {
            let at = |name| number(self.svg.get(mask, name), 0.0);
            let (x, y, w, h) = (at("x"), at("y"), at("width"), at("height"));
            let points = vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
            let frame = Line {
                points,
                closed: true,
            };
            self.fill_cover(&[frame], state.place).share
        });
        for &child in self.svg.children(mask) {
            self.draw(child, state, bounds.as_deref(), &mut layer);
        }
        layer
            .iter()
            .map(|[r, g, b, _]| 0.2126 * r + 0.7152 * g + 0.0722 * b)
            .collect()
    }

    fn draw(&self, node: Node, state: State<'a>, clip: Option<&[f32]>, layer: &mut Layer) {
        let svg = self.svg;
        let tag = svg.tag(node);
        let hidden = matches!(
            tag,
            "defs" | "clipPath" | "mask" | "linearGradient" | "radialGradient"
        );
        let opacity = number(svg.get(node, "opacity"), 1.0).clamp(0.0, 1.0) as f32;
        if hidden || opacity == 0.0 || svg.get(node, "display") == Some("none") {
            return;
        }
        let mut state = self.inherit(node, state);
        // A shape with one paint needs no layer of its own to be see-through.
        let mut opacity = opacity;
        if !matches!(tag, "g" | "use" | "image") && (state.fill == "none" || state.stroke == "none")
        {
            state.fill_opacity *= opacity;
            state.stroke_opacity *= opacity;
            opacity = 1.0;
        }
        let state = state;
        let mut cover = clip.map(<[f32]>::to_vec);
        if let Some(own) = self.named(svg.get(node, "clip-path")) {
            multiply(&mut cover, &self.clip(own, state.place));
        }
        let mask = self.named(svg.get(node, "mask"));
        if let Some(mask) = mask {
            multiply(&mut cover, &self.mask(mask, state));
        }
        let children = |layer: &mut Layer, cover: Option<&[f32]>| match tag {
            "g" => {
                for &child in svg.children(node) {
                    self.draw(child, state, cover, layer);
                }
            }
            "use" => {
                if let Some(&target) = self.used(node) {
                    self.draw(target, state, cover, layer);
                }
            }
            "image" => self.picture(node, &state, cover, layer),
            _ => self.shape(node, &state, cover, layer),
        };
        if opacity == 1.0 && (mask.is_none() || !matches!(tag, "g" | "use")) {
            children(layer, cover.as_deref());
            return;
        }
        // See-through or masked as one: painted apart, then laid on.
        let mut apart = vec![[0.0; 4]; layer.len()];
        children(&mut apart, None);
        for (i, (under, over)) in layer.iter_mut().zip(apart).enumerate() {
            let part = opacity * cover.as_ref().map_or(1.0, |c| c[i]);
            lay(under, over.map(|v| v * part));
        }
    }

    fn shape(&self, node: Node, state: &State<'a>, clip: Option<&[f32]>, layer: &mut Layer) {
        let lines = self.outline(node);
        let Some(extent) = extent(&lines) else {
            return;
        };
        if state.fill != "none" && state.fill_opacity > 0.0 {
            if let Some(ink) = Ink::new(self, state.fill, state.place, extent) {
                let area = self.fill_cover(&lines, state.place);
                self.pour(&ink, state.fill_opacity, &area, clip, layer);
            }
        }
        if state.stroke != "none" && state.stroke_opacity > 0.0 && state.width > 0.0 {
            if let Some(ink) = Ink::new(self, state.stroke, state.place, extent) {
                let area = self.stroke_cover(&lines, state);
                self.pour(&ink, state.stroke_opacity, &area, clip, layer);
            }
        }
    }

    fn pour(&self, ink: &Ink, opacity: f32, area: &Area, clip: Option<&[f32]>, layer: &mut Layer) {
        let [left, top, right, bottom] = area.reach;
        for y in top..bottom {
            for x in left..right {
                let i = y * self.size[0] + x;
                let part = area.share[i].min(1.0) * opacity * clip.map_or(1.0, |c| c[i]);
                if part > 0.0 {
                    let (color, own) = ink.at(x, y);
                    let a = part * own;
                    lay(&mut layer[i], [color[0] * a, color[1] * a, color[2] * a, a]);
                }
            }
        }
    }

    fn picture(&self, node: Node, state: &State, clip: Option<&[f32]>, layer: &mut Layer) {
        let Some((side, pixels)) = self.svg.picture(node) else {
            return;
        };
        let at = |name| number(self.svg.get(node, name), 0.0);
        let frame = Matrix([at("width"), 0.0, 0.0, at("height"), at("x"), at("y")]);
        let Some(back) = state.place.then(frame).inverse() else {
            return;
        };
        let texel = |x: f64, y: f64| {
            let hold = |v: f64| v.clamp(0.0, side as f64 - 1.0) as usize;
            let p = &pixels[(hold(y) * side + hold(x)) * 4..][..4];
            let a = f32::from(p[3]) / 255.0;
            let c = |i: usize| f32::from(p[i]) / 255.0 * a;
            [c(0), c(1), c(2), a]
        };
        // Pixels wider than a texel are sampled more than once.
        let [a, b, ..] = back.0;
        let taps = (a.hypot(b) * side as f64).ceil().clamp(1.0, 8.0) as usize;
        for (i, under) in layer.iter_mut().enumerate() {
            let part = clip.map_or(1.0, |c| c[i]) / (taps * taps) as f32;
            if part == 0.0 {
                continue;
            }
            let mut sum = [0.0; 4];
            for tap in 0..taps * taps {
                let inside = |t: usize| (t as f64 + 0.5) / taps as f64;
                let [u, v] = back.apply([
                    (i % self.size[0]) as f64 + inside(tap % taps),
                    (i / self.size[0]) as f64 + inside(tap / taps),
                ]);
                if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                    continue;
                }
                let (x, y) = (u * side as f64 - 0.5, v * side as f64 - 0.5);
                let (fx, fy) = ((x - x.floor()) as f32, (y - y.floor()) as f32);
                for (dx, dy, w) in [
                    (0.0, 0.0, (1.0 - fx) * (1.0 - fy)),
                    (1.0, 0.0, fx * (1.0 - fy)),
                    (0.0, 1.0, (1.0 - fx) * fy),
                    (1.0, 1.0, fx * fy),
                ] {
                    let c = texel(x.floor() + dx, y.floor() + dy);
                    (0..4).for_each(|k| sum[k] += c[k] * w * part);
                }
            }
            lay(under, sum);
        }
    }
}

/// Premultiplied source over what is there.
fn lay(under: &mut [f32; 4], over: [f32; 4]) {
    for i in 0..4 {
        under[i] = over[i] + under[i] * (1.0 - over[3]);
    }
}
