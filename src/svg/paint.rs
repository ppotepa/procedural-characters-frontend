//! Gradients that are restyled with the light, and fills swapped in only while the light is on.
use super::dom::{Attrs, Node, Svg};
use crate::character::Color;

pub(super) struct Gradient {
    /// The `url(#id)` that paints with this gradient.
    pub fill: String,
    stops: Vec<Node>,
    node: Node,
}

impl Gradient {
    /// A gradient of one stop per offset (percent), appended to `defs`.
    pub fn new(
        svg: &mut Svg,
        defs: Node,
        id: &str,
        tag: &'static str,
        offsets: &[f64],
        attrs: Attrs,
    ) -> Self {
        let node = svg.create(tag, &[("id", &id)]);
        svg.set_all(node, attrs);
        let stops = offsets
            .iter()
            .map(|offset| svg.add(node, "stop", &[("offset", &format!("{offset}%"))]))
            .collect();
        svg.append(defs, &[node]);
        Self {
            fill: format!("url(#{id})"),
            stops,
            node,
        }
    }

    /// Colour and opacity of each stop.
    pub fn set(&self, svg: &mut Svg, values: &[(Color, f64)]) {
        for (&stop, (color, opacity)) in self.stops.iter().zip(values) {
            svg.set(stop, "stop-color", color);
            svg.set(stop, "stop-opacity", opacity);
        }
    }

    /// `[x1, y1, x2, y2]`, each followed by `unit`.
    pub fn axis(&self, svg: &mut Svg, axis: [f64; 4], unit: &str) {
        for (name, value) in ["x1", "y1", "x2", "y2"].into_iter().zip(axis) {
            svg.set(self.node, name, format_args!("{value}{unit}"));
        }
    }

    /// The focal point of a radial gradient, in percent.
    pub fn focus(&self, svg: &mut Svg, x: f64, y: f64) {
        svg.set(self.node, "fx", format_args!("{x}%"));
        svg.set(self.node, "fy", format_args!("{y}%"));
    }

    pub fn ellipse(&self, svg: &mut Svg, x: f64, y: f64, angle: f64, rx: f64, ry: f64) {
        svg.set(
            self.node,
            "gradientTransform",
            format_args!("translate({x} {y}) rotate({angle}) scale({rx} {ry})"),
        );
    }
}

/// Nodes that take one paint when enabled and their authored fill otherwise.
pub(super) struct WithPaint {
    originals: Vec<(Node, Option<String>)>,
    fill: String,
}

impl WithPaint {
    pub fn new(svg: &Svg, nodes: &[Node], fill: &str) -> Self {
        Self {
            originals: nodes
                .iter()
                .map(|&node| (node, svg.get(node, "fill").map(str::to_owned)))
                .collect(),
            fill: fill.to_owned(),
        }
    }

    pub fn apply(&self, svg: &mut Svg, enabled: bool) {
        for (node, original) in &self.originals {
            let color = if enabled {
                Some(&self.fill)
            } else {
                original.as_ref()
            };
            match color {
                Some(color) => svg.set(*node, "fill", color),
                None => svg.unset(*node, "fill"),
            }
        }
    }
}
