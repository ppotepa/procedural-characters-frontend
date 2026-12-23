//! A small SVG tree: enough of a document to build a portrait once and move its parts for every pose.
use crate::atlas::encode_png;
use std::fmt::{Display, Write};

/// A handle to an element of one [`Svg`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node(usize);

#[derive(Clone, Debug)]
struct Element {
    tag: &'static str,
    attrs: Vec<(&'static str, String)>,
    children: Vec<Node>,
    parent: Option<Node>,
    /// Side and RGBA pixels of a square `image`.
    picture: Option<(usize, Vec<u8>)>,
}

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut group = [0; 3];
        group[..chunk.len()].copy_from_slice(chunk);
        let value = u32::from_be_bytes([0, group[0], group[1], group[2]]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(DIGITS[(value >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Attribute values of a new element, in writing order.
pub type Attrs<'a> = &'a [(&'static str, &'a dyn Display)];

#[derive(Clone, Debug)]
pub struct Svg {
    elements: Vec<Element>,
}

impl Svg {
    /// A tree with an `svg` root.
    pub fn new() -> Self {
        let mut svg = Self {
            elements: Vec::new(),
        };
        let root = svg.create("svg", &[]);
        svg.set(root, "xmlns", "http://www.w3.org/2000/svg");
        svg
    }

    pub fn root(&self) -> Node {
        Node(0)
    }

    /// A new element, not yet in the tree.
    pub fn create(&mut self, tag: &'static str, attrs: Attrs) -> Node {
        let attrs = attrs.iter().map(|(k, v)| (*k, v.to_string())).collect();
        self.elements.push(Element {
            tag,
            attrs,
            children: Vec::new(),
            parent: None,
            picture: None,
        });
        Node(self.elements.len() - 1)
    }

    /// A new element with a `data-layer` name.
    pub fn layer(&mut self, tag: &'static str, name: &str, attrs: Attrs) -> Node {
        let node = self.create(tag, attrs);
        self.set(node, "data-layer", name);
        node
    }

    pub fn tag(&self, node: Node) -> &'static str {
        self.elements[node.0].tag
    }

    pub fn set(&mut self, node: Node, name: &'static str, value: impl Display) {
        let value = value.to_string();
        let attrs = &mut self.elements[node.0].attrs;
        match attrs.iter_mut().find(|(k, _)| *k == name) {
            Some((_, old)) => *old = value,
            None => attrs.push((name, value)),
        }
    }

    pub fn set_all(&mut self, node: Node, attrs: Attrs) {
        for (name, value) in attrs {
            self.set(node, name, value);
        }
    }

    /// Write an opacity, held between 0 and 1.
    pub fn opacity(&mut self, node: Node, value: f64) {
        self.set(node, "opacity", value.clamp(0.0, 1.0));
    }

    /// Give an `image` its pixels: straight RGBA, `side` pixels square.
    pub fn set_picture(&mut self, node: Node, side: usize, rgba: Vec<u8>) {
        self.elements[node.0].picture = Some((side, rgba));
    }

    pub fn picture(&self, node: Node) -> Option<(usize, &[u8])> {
        let (side, rgba) = self.elements[node.0].picture.as_ref()?;
        Some((*side, rgba))
    }

    pub fn get(&self, node: Node, name: &str) -> Option<&str> {
        let attrs = &self.elements[node.0].attrs;
        attrs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.as_str())
    }

    /// An owned copy of an attribute, empty when it is not there.
    pub fn text(&self, node: Node, name: &str) -> String {
        self.get(node, name).unwrap_or_default().to_owned()
    }

    pub fn unset(&mut self, node: Node, name: &str) {
        self.elements[node.0].attrs.retain(|(k, _)| *k != name);
    }

    pub fn children(&self, node: Node) -> &[Node] {
        &self.elements[node.0].children
    }

    pub fn first_child(&self, node: Node) -> Option<Node> {
        self.children(node).first().copied()
    }

    pub fn parent(&self, node: Node) -> Option<Node> {
        self.elements[node.0].parent
    }

    /// Take a node out of the tree. The handle stays usable and can be put back.
    pub fn remove(&mut self, node: Node) {
        if let Some(parent) = self.elements[node.0].parent.take() {
            self.elements[parent.0].children.retain(|c| *c != node);
        }
    }

    pub fn clear(&mut self, node: Node) {
        for child in std::mem::take(&mut self.elements[node.0].children) {
            self.elements[child.0].parent = None;
        }
    }

    fn insert(&mut self, parent: Node, at: usize, node: Node) {
        self.elements[parent.0].children.insert(at, node);
        self.elements[node.0].parent = Some(parent);
    }

    pub fn append(&mut self, parent: Node, nodes: &[Node]) {
        for &node in nodes {
            self.remove(node);
            let end = self.children(parent).len();
            self.insert(parent, end, node);
        }
    }

    /// Create an element as the last child of `parent`.
    pub fn add(&mut self, parent: Node, tag: &'static str, attrs: Attrs) -> Node {
        let node = self.create(tag, attrs);
        self.append(parent, &[node]);
        node
    }

    pub fn prepend(&mut self, parent: Node, node: Node) {
        self.remove(node);
        self.insert(parent, 0, node);
    }

    fn position(&self, node: Node) -> Option<(Node, usize)> {
        let parent = self.parent(node)?;
        let at = self.children(parent).iter().position(|c| *c == node)?;
        Some((parent, at))
    }

    /// Put nodes, in order, right before `mark`. Nothing happens when `mark` is not in the tree.
    pub fn before(&mut self, mark: Node, nodes: &[Node]) {
        for &node in nodes {
            self.remove(node);
            if let Some((parent, at)) = self.position(mark) {
                self.insert(parent, at, node);
            }
        }
    }

    /// Put nodes, in order, right after `mark`. Nothing happens when `mark` is not in the tree.
    pub fn after(&mut self, mark: Node, nodes: &[Node]) {
        for &node in nodes.iter().rev() {
            self.remove(node);
            if let Some((parent, at)) = self.position(mark) {
                self.insert(parent, at + 1, node);
            }
        }
    }

    pub fn replace(&mut self, old: Node, new: Node) {
        self.before(old, &[new]);
        self.remove(old);
    }

    /// Every element below `node`, in document order, without `node` itself.
    pub fn descendants(&self, node: Node) -> Vec<Node> {
        let mut out = Vec::new();
        let mut open: Vec<Node> = self.children(node).iter().rev().copied().collect();
        while let Some(next) = open.pop() {
            out.push(next);
            open.extend(self.children(next).iter().rev());
        }
        out
    }

    /// The elements of a tag below `node`, in document order.
    pub fn all(&self, node: Node, tag: &str) -> Vec<Node> {
        let mut found = self.descendants(node);
        found.retain(|n| self.tag(*n) == tag);
        found
    }

    pub fn first(&self, node: Node, tag: &str) -> Option<Node> {
        self.descendants(node)
            .into_iter()
            .find(|n| self.tag(*n) == tag)
    }

    pub fn is_layer(&self, node: Node, name: &str) -> bool {
        self.get(node, "data-layer") == Some(name)
    }

    /// The first element below `node` with this `data-layer` name.
    pub fn find(&self, node: Node, layer: &str) -> Option<Node> {
        self.descendants(node)
            .into_iter()
            .find(|n| self.is_layer(*n, layer))
    }

    /// Whether `node` or an element above it passes the test (`closest` in a browser).
    pub fn within(&self, node: Node, test: impl Fn(&Self, Node) -> bool) -> bool {
        let mut at = Some(node);
        while let Some(n) = at {
            if test(self, n) {
                return true;
            }
            at = self.parent(n);
        }
        false
    }

    /// A copy of one element without its children, outside the tree.
    pub fn copy(&mut self, node: Node) -> Node {
        let mut element = self.elements[node.0].clone();
        element.children.clear();
        element.parent = None;
        self.elements.push(element);
        Node(self.elements.len() - 1)
    }

    /// A copy of an element with everything below it, outside the tree.
    pub fn copy_deep(&mut self, node: Node) -> Node {
        let copy = self.copy(node);
        for child in self.children(node).to_vec() {
            let child = self.copy_deep(child);
            self.append(copy, &[child]);
        }
        copy
    }

    fn write(&self, node: Node, out: &mut String) {
        let element = &self.elements[node.0];
        let _ = write!(out, "<{}", element.tag);
        for (name, value) in &element.attrs {
            let _ = write!(out, " {name}=\"");
            for c in value.chars() {
                match c {
                    '&' => out.push_str("&amp;"),
                    '<' => out.push_str("&lt;"),
                    '"' => out.push_str("&quot;"),
                    _ => out.push(c),
                }
            }
            out.push('"');
        }
        if let Some((side, rgba)) = &element.picture {
            let png = base64(&encode_png(*side, *side, rgba));
            let _ = write!(out, " href=\"data:image/png;base64,{png}\"");
        }
        if element.children.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        for &child in &element.children {
            self.write(child, out);
        }
        let _ = write!(out, "</{}>", element.tag);
    }
}

impl Default for Svg {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for Svg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut out = String::new();
        self.write(self.root(), &mut out);
        f.write_str(&out)
    }
}

#[test]
fn nodes_move_in_order_and_are_escaped() {
    let mut svg = Svg::new();
    let root = svg.root();
    let a = svg.add(root, "g", &[("id", &"a&\"b")]);
    let [b, c, d] = [0; 3].map(|_| svg.create("path", &[]));
    svg.after(a, &[b, c]);
    svg.before(b, &[d]);
    assert_eq!(svg.children(root), [a, d, b, c]);
    svg.replace(d, c);
    assert_eq!(svg.children(root), [a, c, b]);
    assert!(svg.to_string().contains("<g id=\"a&amp;&quot;b\"/>"));
}
