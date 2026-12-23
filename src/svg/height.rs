//! Head-space heights of the frontal face in portrait units, as broad Gaussian patches.
use super::style::Style;
use crate::character::{cheek_action, mouth_landmarks, Person, Pose};

pub(super) struct HeightInput<'a> {
    pub person: &'a Person,
    pub style: &'a Style,
    pub eyes: [[f64; 2]; 2],
    pub nose: [f64; 2],
    pub mouth: [f64; 2],
    /// Samples along one side of the square field.
    pub size: usize,
}

/// The row-major field being written and the scratch of one separable patch.
struct Field<'a> {
    pitch: f64,
    size: usize,
    xs: Vec<f32>,
    ys: Vec<f32>,
    gx: Vec<f32>,
    gy: Vec<f32>,
    out: &'a mut [f32],
}

impl Field<'_> {
    /// Each axis is computed once, then only the 3 sigma box is touched.
    fn gaussian(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, amplitude: f64) {
        if amplitude == 0.0 || rx <= 0.0 || ry <= 0.0 {
            return;
        }
        let last = self.size as f64 - 1.0;
        let min_x = ((cx - rx * 3.0 + 40.0) / self.pitch).ceil().max(0.0);
        let max_x = ((cx + rx * 3.0 + 40.0) / self.pitch).floor().min(last);
        let min_y = ((cy - ry * 3.0 - 60.0) / self.pitch).ceil().max(0.0);
        let max_y = ((cy + ry * 3.0 - 60.0) / self.pitch).floor().min(last);
        if min_x > max_x || min_y > max_y {
            return;
        }
        let across = min_x as usize..=max_x as usize;
        let down = min_y as usize..=max_y as usize;
        for i in across.clone() {
            let d = (f64::from(self.xs[i]) - cx) / rx;
            self.gx[i] = (-d * d).exp() as f32;
        }
        for j in down.clone() {
            let d = (f64::from(self.ys[j]) - cy) / ry;
            self.gy[j] = ((-d * d).exp() * amplitude) as f32;
        }
        for j in down {
            let row = j * self.size;
            let yv = f64::from(self.gy[j]);
            for i in across.clone() {
                let sum = f64::from(self.out[row + i]) + yv * f64::from(self.gx[i]);
                self.out[row + i] = sum as f32;
            }
        }
    }

    /// The convex skull under everything else.
    fn skull(&mut self, radius: f64, lower_length: f64) {
        for i in 0..self.size {
            let t = (f64::from(self.xs[i]) - 200.0) / radius;
            self.gx[i] = (62.0 - t * t * (50.0 + 21.0 * t * t)) as f32;
        }
        for j in 0..self.size {
            let t = (f64::from(self.ys[j]) - 296.0) / (248.0 + lower_length);
            let falloff = t * t * (46.0 + 12.0 * t * t);
            for i in 0..self.size {
                self.out[j * self.size + i] = (f64::from(self.gx[i]) - falloff) as f32;
            }
        }
    }
}

/// Overwrite `out`, which holds `size` squared heights.
pub(super) fn build_height(input: &HeightInput, pose: &Pose, out: &mut [f32]) {
    let &HeightInput {
        person,
        style,
        eyes,
        nose: [nx, ny],
        mouth: [mouth_x, mouth_at],
        size,
    } = input;
    let pitch = 480.0 / size as f64;
    let axis = |start: f64| -> Vec<f32> {
        (0..size)
            .map(|i| (start + i as f64 * pitch) as f32)
            .collect()
    };
    let mut field = Field {
        pitch,
        size,
        xs: axis(-40.0),
        ys: axis(60.0),
        gx: vec![0.0; size],
        gy: vec![0.0; size],
        out,
    };

    let identity = &person.identity;
    let anatomy = &person.anatomy;
    let face = &person.face;
    let fatness = face.fatness.clamp(0.2, 0.76);
    let jaw_width = identity.jaw_width.clamp(0.93, 1.07) * style.jaw;
    let nose_width = anatomy.nose_width * style.nose;
    let nose_length = anatomy.nose_length * (1.0 + (style.nose - 1.0) * 0.65);
    let mouth_width = identity.mouth_width.clamp(0.65, 1.95) * style.mouth;
    let jaw = pose.jaw().clamp(0.0, 100.0);
    let smile = pose.smile.clamp(-100.0, 100.0);
    let brow = pose.brow.clamp(-100.0, 100.0);
    let blink = pose.blink.clamp(0.0, 1.0);
    let asym = pose.asym.clamp(-100.0, 100.0) / 100.0;
    let mouth_y = mouth_at + jaw * 0.04;
    let offset = mouth_at - 436.0;
    let lips = mouth_landmarks(pose, style.mouth);

    // The skull stays convex to the temples: the sides turn from the key more steeply than the forehead.
    let lower_length = anatomy.face_length + jaw * 0.22;
    let chin_x = mouth_x + anatomy.cant;
    let chin_y = 480.0 + lower_length + 4.0 * anatomy.chin_shape;
    field.skull(164.0 * anatomy.skull_width, lower_length);
    field.gaussian(
        200.0,
        mouth_y,
        78.0 * jaw_width,
        62.0,
        6.0 + anatomy.midface_projection,
    );

    for (index, [x, y]) in eyes.into_iter().enumerate() {
        let sign = if index == 0 { -1.0 } else { 1.0 };
        let eye_scale = (face.eye_size * identity.eye_width).clamp(0.72, 1.18) * style.eyes;
        let side_variation = sign * asym;
        let brow_y = y - 40.0 - brow * 0.2 - side_variation * 14.0;
        let depth = anatomy.orbital_depth;
        // The orbital cavity persists through a blink; only the lid fills in.
        field.gaussian(x, y - 6.0, 48.0 * eye_scale, 30.0, -depth);
        field.gaussian(
            x - sign * 11.0,
            y - 15.0,
            33.0 * eye_scale,
            17.0,
            -depth * 0.42,
        );
        field.gaussian(
            x,
            y + 9.0 - blink * 10.0,
            31.0 * eye_scale,
            12.0,
            4.0 + blink * 3.0,
        );
        field.gaussian(x, y + 20.0, 38.0 * eye_scale, 12.0, 2.4);
        field.gaussian(
            x,
            brow_y,
            54.0 * eye_scale,
            22.0,
            8.0 + anatomy.brow * 5.0 + brow * 0.02,
        );
        let cheek_shape = anatomy.cheek_shape;
        let cheek_x = x + sign * (18.0 + 5.0 * cheek_shape);
        let action = cheek_action(pose, sign);
        let cheek_y =
            y + 58.0 - smile * 0.12 - action.cheek_lift * 5.0 + jaw * 0.05 - side_variation * 2.0;
        let cheek_width =
            (49.0 + fatness * 16.0 + 4.0 * cheek_shape) * (1.0 + smile.max(0.0) * 0.0014);
        let cheek_lift = (smile * (0.065 + side_variation * 0.012)).clamp(-5.0, 7.0);
        field.gaussian(
            cheek_x,
            cheek_y,
            cheek_width,
            44.0 + 12.0 * fatness,
            12.0 + cheek_lift + 4.0 * fatness + 4.8 * action.drive - 2.2 * action.frown,
        );
        field.gaussian(
            cheek_x + sign * 6.0,
            cheek_y - 15.0,
            cheek_width * 0.86,
            24.0,
            anatomy.cheek_height,
        );
        // Blend the side of the nose into the cheek and the moving lip corner.
        let corner_y = if index == 0 { lips.left } else { lips.right } + offset;
        field.gaussian(
            nx + sign * 35.0 * nose_width,
            (ny + corner_y) * 0.5,
            15.0,
            28.0,
            -2.0 - smile.max(0.0) * 0.02,
        );
        field.gaussian(
            cheek_x + sign * 19.0,
            cheek_y + 53.0,
            38.0,
            33.0,
            -6.0 * (1.0 - fatness),
        );
    }

    // The root meets the inner orbits. Tip and wings stay attached to the drawn nostrils, even when bridge
    // width and projection vary independently.
    let eye_y = (eyes[0][1] + eyes[1][1]) * 0.5;
    let span = anatomy.bridge_span * nose_width;
    let projection = anatomy.nose_projection;
    let bridge_y = (eye_y + ny) * 0.5;
    field.gaussian(
        nx,
        eye_y - 15.0,
        span * 1.65,
        31.0,
        7.0 + 4.0 * anatomy.root,
    );
    field.gaussian(
        nx,
        bridge_y,
        span * 1.8,
        48.0 * nose_length,
        8.0 * projection,
    );
    field.gaussian(
        nx,
        bridge_y + 4.0,
        span,
        (ny - bridge_y + 13.0).max(28.0),
        anatomy.bridge_height * projection,
    );
    field.gaussian(
        nx,
        ny + 2.0 * nose_length,
        18.0 * nose_width,
        17.0 * nose_length,
        25.0 * projection,
    );
    for sign in [-1.0, 1.0] {
        field.gaussian(
            nx + sign * 19.0 * nose_width,
            ny + 10.0 * nose_length,
            11.0 * nose_width,
            11.0 * nose_length,
            9.0 * projection,
        );
        field.gaussian(
            nx + sign * 28.0 * nose_width,
            ny + 9.0 * nose_length,
            8.0 * nose_width,
            15.0 * nose_length,
            -2.2,
        );
    }
    field.gaussian(
        nx,
        ny + 18.0 * nose_length,
        9.0 * nose_width,
        9.0 * nose_length,
        5.0 * projection,
    );

    let mouth_scale = mouth_width.max(0.65);
    let lip_half = lips.half * identity.mouth_width;
    let upper_y = lips.upper_mid + offset;
    let lower_y = lips.lower_mid + offset;
    field.gaussian(mouth_x, mouth_y, 49.0 * mouth_scale, 26.0, 8.0);
    field.gaussian(mouth_x, upper_y - 6.0, 29.0 * mouth_scale, 6.0, 2.0);
    field.gaussian(mouth_x, lower_y + 4.0, 25.0 * mouth_scale, 6.0, 2.5);
    // Mouth corners lift with a smile while the central lip landmark stays put.
    field.gaussian(
        mouth_x - lip_half * 0.72,
        lips.left + offset,
        12.0 * mouth_scale,
        10.0,
        2.2,
    );
    field.gaussian(
        mouth_x + lip_half * 0.72,
        lips.right + offset,
        12.0 * mouth_scale,
        10.0,
        2.2,
    );
    // A soft central groove separates the two lip ridges as the mouth opens.
    field.gaussian(
        mouth_x,
        upper_y + lips.gap * 0.58,
        (lip_half * 0.78).max(8.0),
        4.0 + lips.gap * 0.045,
        -4.0 - (lips.gap * 0.07).min(5.0),
    );
    // Keep the fold below the lower lip when jaw and gape diverge.
    let fold_y = lower_y + 16.0;
    let chin_width = 47.0 * jaw_width * anatomy.chin_scale;
    field.gaussian(mouth_x, lower_y + 7.0, 37.0 * mouth_scale, 12.0, 4.0);
    field.gaussian(mouth_x, fold_y, 30.0 * mouth_scale, 9.0, -4.5);
    field.gaussian(
        chin_x,
        (fold_y + 13.0).max(chin_y),
        chin_width,
        29.0,
        11.0 + anatomy.chin_projection,
    );
}
