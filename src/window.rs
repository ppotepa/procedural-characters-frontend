/// The part of the drawing to show, in portrait units, and the size of the picture in pixels. Both portraits take it.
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
