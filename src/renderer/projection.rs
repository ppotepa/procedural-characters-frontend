//! From the portrait to the pixels: the turn of a vertex, the camera and the canvas.
use super::{smoothstep, View};
use crate::geometry::Vertex;

pub(super) struct Projected {
    pub(super) local: [f32; 3],
    pub(super) world: [f32; 3],
    pub(super) xy: [f32; 2],
    pub(super) depth: f32,
    pub(super) inverse_w: f32,
    pub(super) normal: [f32; 3],
}

pub(super) fn turn(a: f32, b: f32, angle: f32) -> [f32; 2] {
    turn_radians(a, b, angle.to_radians())
}

pub(super) fn turn_radians(a: f32, b: f32, angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    [a * cos + b * sin, -a * sin + b * cos]
}

pub(super) fn rotate([mut x, mut y, mut z]: [f32; 3], yaw: f32, pitch: f32, roll: f32) -> [f32; 3] {
    [y, z] = turn(y, z, pitch);
    [x, z] = turn(x, z, yaw);
    [x, y] = turn(x, y, roll);
    [x, y, z]
}

pub(super) fn transform(
    vertex: &Vertex,
    body: bool,
    flexibility: f32,
    view: View,
) -> ([f32; 3], [f32; 3]) {
    let [mut x, mut y, mut z] = vertex.position;
    let [mut nx, mut ny, mut nz] = vertex.normal;
    if flexibility > 0.0 {
        let w = flexibility
            * (0.2 + 0.8 * smoothstep(260.0, 360.0, y))
            * (1.0 - smoothstep(484.0, 545.0, y));
        let horizontal = w * view.hair_swing[0];
        let vertical = w * view.hair_swing[1];
        [x, z] = turn_radians(x - 200.0, z + 10.0, horizontal);
        x += 200.0;
        z -= 10.0;
        [y, z] = turn_radians(y - 340.0, z + 10.0, vertical);
        y += 340.0;
        z -= 10.0;
        [nx, nz] = turn_radians(nx, nz, horizontal);
        [ny, nz] = turn_radians(ny, nz, vertical);
    }
    let (yaw, pitch, roll, offset) = if body {
        (view.body, 0.0, 0.0, view.breath)
    } else {
        (view.yaw, view.pitch, view.roll, view.nod)
    };
    [x, y, z] = rotate([x - 200.0, y - 418.0, z], yaw, pitch, roll);
    y += 418.0 + offset;
    if flexibility > 0.0 && y > 490.0 {
        let limit = 511.0 + 0.27 * (x.hypot(z) - 102.0).max(0.0);
        let distance = y - limit;
        let bend = distance.max(0.0) + (12.0 - distance.abs()).max(0.0).powi(2) / 48.0;
        y -= bend;
        let norm = (x + 0.001).hypot(z);
        if norm > 0.0 {
            x += (x + 0.001) / norm * bend * 0.36;
            z += z / norm * bend * 0.36;
        }
    }
    ([x, y, z], rotate([nx, ny, nz], yaw, pitch, roll))
}

/// The pixels of a picture and where the portrait lies on them.
#[derive(Clone, Copy)]
pub(super) struct Canvas {
    pub(super) size: [usize; 2],
    /// Pixels to a unit at the depth of the middle of the head.
    pub(super) scale: f32,
    /// The point of the portrait in the middle of the picture, from the axis of the head.
    pub(super) middle: [f32; 2],
}

/// The part of the scale that the perspective adds at the face.
pub(super) fn near(distance: f32) -> f32 {
    1.0 - 110.0 / distance
}

impl Canvas {
    pub(super) fn square(size: usize, view: &View) -> Self {
        let distance = view.distance.clamp(1200.0, 4200.0);
        let half = (370.0 - 145.0 * view.crop) * near(1700.0) / near(distance);
        Self {
            size: [size; 2],
            scale: size as f32 * 0.5 / half,
            middle: [0.0, 390.0 - 78.0 * view.crop],
        }
    }

    pub(super) fn window(window: &crate::window::View, samples: usize, view: &View) -> Self {
        let size = window.size.map(|n| n * samples);
        let distance = view.distance.clamp(1200.0, 4200.0);
        let width = window.width as f32;
        let height = width * size[1] as f32 / size[0] as f32;
        Self {
            size,
            scale: size[0] as f32 / width * near(distance),
            middle: [
                window.x as f32 + width * 0.5 - 200.0,
                window.y as f32 + height * 0.5,
            ],
        }
    }
}

pub(super) fn project(
    vertex: &Vertex,
    body: bool,
    flexibility: f32,
    view: View,
    canvas: &Canvas,
) -> Projected {
    let ([x, y, z], normal) = transform(vertex, body, flexibility, view);
    let distance = view.distance.clamp(1200.0, 4200.0);
    let inverse_w = 1.0 / (1.0 - z / distance);
    let scale = inverse_w * canvas.scale;
    let [width, height] = canvas.size.map(|n| n as f32 * 0.5);
    Projected {
        local: vertex.position,
        world: [x, y, z],
        xy: [
            width + (x - canvas.middle[0]) * scale,
            height + (y - canvas.middle[1]) * scale,
        ],
        depth: z * inverse_w,
        inverse_w,
        normal,
    }
}
