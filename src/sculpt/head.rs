//! The cranium and face as cross-sections with sculpted relief, in local head space: +Y down, +Z to the viewer.
use super::jaw::Jaw;
use super::mesh::{bump, smooth, unit};
use super::skin::SkinSurface;
use crate::character::{cheek_action, Anatomy, CheekAction, Person, Pose};
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::PI;

/// Elevation, half-width, frontal depth, rear depth and the plane of the side contour. At the mandible the
/// back curves forward under the chin.
const SKULL: [[f64; 5]; 17] = [
    [95.0, 0.0, -12.0, -12.0, -12.0],
    [100.0, 39.0, 33.0, -59.0, -12.0],
    [118.0, 79.0, 70.0, -100.0, -13.0],
    [150.0, 112.0, 96.0, -133.0, -15.0],
    [191.0, 132.0, 110.0, -151.0, -13.0],
    [231.0, 137.0, 116.0, -155.0, -12.0],
    [270.0, 136.0, 116.0, -154.0, -10.0],
    [307.0, 132.0, 110.0, -147.0, -8.0],
    [340.0, 136.0, 110.0, -132.0, -5.0],
    [372.0, 132.0, 109.0, -108.0, -2.0],
    [406.0, 121.0, 112.0, -78.0, 2.0],
    [433.0, 110.0, 111.0, -46.0, 13.0],
    [454.0, 96.0, 108.0, -15.0, 28.0],
    [475.0, 76.0, 108.0, 20.0, 50.0],
    [492.0, 49.0, 103.0, 54.0, 76.0],
    [499.0, 27.0, 96.0, 72.0, 84.0],
    [502.0, 0.0, 86.0, 86.0, 86.0],
];

fn section(y: f64, k: usize, rows: &[[f64; 5]]) -> f64 {
    let mut i = 0;
    while i < rows.len() - 2 && y > rows[i + 1][0] {
        i += 1;
    }
    let a = rows[i.saturating_sub(1)];
    let (b, c) = (rows[i], rows[i + 1]);
    let d = rows[(i + 2).min(rows.len() - 1)];
    let span = c[0] - b[0];
    let t = unit((y - b[0]) / span);
    let m = span * (c[k] - a[k]) / (c[0] - a[0]);
    let n = span * (d[k] - b[k]) / (d[0] - b[0]);
    b[k] + t * (m + t * (3.0 * (c[k] - b[k]) - 2.0 * m - n + t * (2.0 * (b[k] - c[k]) + m + n)))
}

/// One horizontal cross-section.
#[derive(Clone, Copy)]
pub(super) struct Profile {
    pub width: f64,
    pub center: f64,
    pub front: f64,
    pub back: f64,
    pub side: f64,
}

#[derive(Clone, Copy)]
pub(super) struct EyeAnchor {
    pub sign: f64,
    pub x: f64,
    pub y: f64,
    pub cheek_lift: f64,
}

#[derive(Clone, Copy)]
pub(super) struct NosePlace {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub length: f64,
}

#[derive(Clone, Copy)]
pub(super) struct MouthPlace {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

pub(super) struct Head {
    pub eyes: [EyeAnchor; 2],
    pub nose: NosePlace,
    pub mouth: MouthPlace,
    pub jaw: Jaw,
    /// Once set, `depth` follows the drawn triangles.
    skin: Option<SkinSurface>,
    anatomy: Anatomy,
    smile: f64,
    brow: f64,
    asym: f64,
    worry: f64,
    expressions: [CheekAction; 2],
    mouth_half_width: f64,
    eye_line: f64,
    height: f64,
    squared: [[f64; 5]; 17],
    rows: RefCell<HashMap<u64, Profile>>,
}

impl Head {
    pub fn new(person: &Person, pose: &Pose) -> Self {
        let a = person.anatomy;
        let jaw = unit(pose.jaw() / 100.0);
        let smile = (pose.smile / 100.0).clamp(-1.0, 1.0);
        let expressions = [-1.0, 1.0].map(|sign| cheek_action(pose, sign));
        let eyes = [0, 1].map(|i| {
            let sign = [-1.0, 1.0][i];
            EyeAnchor {
                sign,
                x: 200.0 + sign * a.eye_half_span,
                y: 310.0 + 1.25 * a.eye_y + sign * a.eye_skew,
                cheek_lift: expressions[i].cheek_lift,
            }
        });
        let nose = NosePlace {
            x: 200.0 + a.nose_x,
            y: 370.0 + a.nose_y,
            width: a.nose_width,
            length: a.nose_length,
        };
        let mouth_half_width = a.mouth_span * (a.eye_half_span + a.eye_half_width);
        let mouth = MouthPlace {
            x: 200.0,
            y: 427.0 + a.mouth_y + a.face_length * 0.31 + a.nose_y * 0.32,
            scale: 2.0 * mouth_half_width / (70.0 * 1.04),
        };
        Self {
            eyes,
            nose,
            mouth,
            jaw: Jaw::new(jaw, mouth.y),
            skin: None,
            anatomy: a,
            smile,
            brow: pose.brow,
            asym: pose.asym,
            worry: pose.worry,
            expressions,
            mouth_half_width,
            eye_line: (eyes[0].y + eyes[1].y) * 0.5,
            height: 407.0 + a.face_length,
            squared: SKULL.map(|[y, w, front, back, side]| [y, w * w, front, back, side]),
            rows: RefCell::new(HashMap::new()),
        }
    }

    /// Sample the skin grid and attach every later `depth` lookup to it.
    pub fn attach_skin(&mut self, detail: f64) {
        let surface = SkinSurface::new(detail, |u, v| self.point(u, v));
        self.skin = Some(surface);
    }

    pub fn skin(&self) -> Option<&SkinSurface> {
        self.skin.as_ref()
    }

    pub fn profile(&self, y: f64) -> Profile {
        let key = y.to_bits();
        if let Some(row) = self.rows.borrow().get(&key) {
            return *row;
        }
        let a = &self.anatomy;
        let rest = y - a.face_length * smooth((y - 384.0) / (self.height - 289.0));
        let lower = smooth((rest - 346.0) / 110.0);
        let chin = smooth((rest - 441.0) / 56.0);
        let mut radius = section(rest, 1, &SKULL);
        // Interpolate the squared radius toward the chin, closing the contour with a rounded tangent.
        if rest > 433.0 {
            radius += smooth((rest - 433.0) / 42.0)
                * (section(rest, 1, &self.squared).max(0.0).sqrt() - radius);
        }
        let width = radius
            * a.skull_width
            * (1.0
                + (a.jaw_width - 1.0) * lower
                + chin * (a.chin_scale - 1.0)
                + a.fat * 0.15 * lower
                + a.cheek_width * bump(rest - 365.0, 58.0)
                + a.temple_width * bump(rest - 278.0, 46.0)
                + a.jaw_angle * bump(rest - 397.0, 60.0)
                - a.jaw_shape * 0.022 * bump(rest - 452.0, 39.0)
                + a.jaw_softness * smooth((rest - 353.0) / 97.0)
                + 0.025 * a.delicate * bump(rest - 360.0, 45.0));
        let front = section(rest, 2, &SKULL)
            + a.midface_projection * bump(rest - 354.0, 66.0)
            + a.chin_projection * bump(rest - 486.0, 23.0);
        let back = section(rest, 3, &SKULL) * (1.0 + a.occiput_shape * bump(rest - 232.0, 92.0));
        let row = Profile {
            width,
            center: 200.0 + a.cant * lower,
            front,
            back,
            side: section(rest, 4, &SKULL),
        };
        let mut rows = self.rows.borrow_mut();
        // Gaze and speech supply continuously changing subpixel coordinates.
        if rows.len() >= 4096 {
            rows.clear();
        }
        rows.insert(key, row);
        row
    }

    fn relief(&self, x: f64, y: f64) -> f64 {
        let a = &self.anatomy;
        let (nose, mouth, smile) = (self.nose, self.mouth, self.smile);
        let side = usize::from(x >= 200.0);
        let eye = self.eyes[side];
        let dx = (x - eye.x) * eye.sign;
        let dy = y - eye.y;
        let sagittal_y = y - self.eye_line;
        // The brow and root need opposite curvatures along the midline, and the orbital rim turns less
        // abruptly than an elliptical skull.
        let center_line = x - nose.x;
        let glabella =
            (4.8 + 2.6 * a.brow) * bump(center_line, 23.0) * bump(sagittal_y + 32.0, 20.0);
        let radix = -(4.25 + 2.5 * a.root) * bump(center_line, 17.0) * bump(sagittal_y + 1.0, 19.0);
        let outside = dx * a.rim_slope * bump(dx, 44.0) * bump(dy + 3.0, 38.0);
        let zygoma = (3.2 + 2.5 * a.arch) * bump(dx - 28.0, 34.0) * bump(dy - 36.0, 36.0);
        let infraorbital = 2.15 * bump(dx + 20.0, 26.0) * bump(dy - 22.0, 22.0);
        let midface = outside + zygoma + infraorbital;
        let cheek_y = dy - 43.0 + smile * 9.0;
        let arch =
            dy + 29.0 + self.brow * 0.13 + eye.sign * self.asym * 0.10 - dx * self.worry * 0.002;
        let orbit = -a.orbital_depth * bump(dx, 41.0) * bump(dy, 25.0)
            + (7.0 - 3.0 * a.delicate) * bump(dx, 43.0) * bump(arch + 0.007 * dx * dx, 17.0)
            + 3.5 * bump(dx, 29.0) * bump(dy - 17.0, 10.0);
        let cheek = (a.cheek_height + smile * 4.0 + a.fat * 9.0 + a.delicate * 2.0)
            * bump(dx - 9.0, 46.0)
            * bump(cheek_y, 42.0)
            - (1.6 - a.fat * 8.0) * bump(dx - 30.0, 37.0) * bump(cheek_y - 55.0, 48.0);
        // Broad zygomatic activation keeps the cheek attached to the orbit and the muzzle; independent
        // image-side controls avoid a pinched seam.
        let expression = self.expressions[side];
        let cheek_raise = (4.8 * expression.drive + 1.6 * expression.cheek)
            * bump(dx - 10.0, 40.0)
            * bump(dy - 46.0 + smile * 8.0, 40.0);
        let cheek_lower =
            2.2 * expression.frown * bump(dx - 10.0, 39.0) * bump(dy - 44.0 + smile * 8.0, 36.0);
        let temple = -7.0 * bump(dx - 49.0, 19.0) * bump(dy + 35.0, 47.0);
        let u = (x - nose.x) / nose.width;
        let v = (y - nose.y) / nose.length;
        // Let the bridge widen into the tip and paired alae without a crease where the axis crosses the tip.
        let bridge_width = a.bridge_span + 3.6 * bump(v + 3.0, 28.0);
        let bridge = 0.89
            * a.bridge_height
            * a.nose_projection
            * bump(u, bridge_width)
            * bump(v + 21.0, 41.0)
            * (0.63 + 0.37 * smooth((sagittal_y + 5.0) / 26.0));
        let tip = (21.0 + 5.0 * a.nose_size)
            * nose.length
            * a.nose_projection
            * bump(u, 21.0 + 2.0 * a.fat)
            * bump(v - 1.0, 17.9);
        let wings = 12.8 * (bump(u - 20.0, 12.0) + bump(u + 20.0, 12.0)) * bump(v - 9.0, 13.0)
            - 1.5 * bump(u.abs() - 31.0, 7.0) * bump(v - 11.0, 14.0);
        let columella = 6.0 * bump(u, 9.5) * bump(v - 15.0, 11.0)
            - 4.0 * bump(u.abs() - 12.0, 5.5) * bump(v - 15.0, 5.0);
        let (mx, my) = (x - mouth.x, y - mouth.y);
        let muzzle = 11.8 * bump(mx, 65.0) * bump(my + 6.0, 38.0)
            - 1.2 * bump(mx, 26.0) * bump(my + 33.0, 9.0);
        let philtrum =
            (0.85 * bump(mx.abs() - 6.3, 5.3) - 0.69 * bump(mx, 6.0)) * bump(my + 22.0, 13.0);
        let chin = (11.0 - 3.0 * a.delicate)
            * bump(mx, 43.0)
            * bump(my - 45.0 - a.face_length * 0.4, 23.0)
            - 3.0 * bump(mx, 32.0) * bump(my - 23.0, 11.0);
        let smile_lift = smile.max(0.0);
        let fold = -(0.45 + 2.7 * smile_lift)
            * bump(mx.abs() - (30.0 + 0.49 * (my + 40.0)), 9.0)
            * bump(my + 20.0, 22.0);
        // Glabellar furrows compress under a frown; smile creases fan out at the external canthus.
        let tension = (-self.worry / 75.0).max(0.0);
        let furrow = -1.85
            * tension
            * bump(mx.abs() - 8.0 + 0.15 * (dy + 40.0), 3.7)
            * bump(dy + 43.0, 19.0);
        let creases = -1.1
            * smile_lift
            * bump(dx - 39.0, 11.0)
            * (bump(dy - 0.32 * (dx - 31.0), 2.3) + bump(dy + 0.24 * (dx - 31.0) + 3.0, 2.1));
        let lower_lid = -0.96
            * bump(dx + 4.0, 26.0)
            * bump(dy - 21.0 + 0.009 * dx * dx + 5.0 * smile_lift, 4.7);
        let corner = -2.2
            * smile_lift
            * bump(mx.abs() - self.mouth_half_width, 8.0)
            * bump(my + smile_lift * 14.0, 9.0);
        let turn = if expression.corner >= 0.0 { 4.2 } else { 2.5 };
        let corner_lift = turn
            * expression.corner
            * bump(mx - eye.sign * 35.0 * mouth.scale / 1.32, 16.0)
            * bump(my + 3.0, 18.0);
        let bilateral = (midface + orbit + cheek + cheek_raise - cheek_lower
            + temple
            + creases
            + lower_lid
            + corner_lift)
            * smooth(mx.abs() / 30.0);
        bilateral
            + glabella
            + radix
            + bridge
            + tip
            + wings
            + columella
            + muzzle
            + philtrum
            + chin
            + fold
            + furrow
            + corner
    }

    fn front_z(&self, row: Profile, x: f64, y: f64, c: f64) -> f64 {
        row.side
            + (row.front - row.side) * c.powf(0.78)
            + self.relief(x, y) * smooth(c * 1.6) * smooth(row.width / 40.0)
    }

    /// The surface of the head over the unit square.
    pub fn point(&self, u: f64, v: f64) -> [f64; 3] {
        let y = 95.0 + v * self.height;
        let row = self.profile(y);
        let t = 2.0 * u - 1.0;
        let a = PI * (0.32 * t + 0.68 * t * t * t);
        let c = a.cos();
        let x = row.center + row.width * a.sin();
        let z = if c > 0.0 {
            self.front_z(row, x, y, c)
        } else {
            row.side + (row.side - row.back) * c
        };
        self.jaw.skin([x, y, z])
    }

    pub fn rest_depth(&self, x: f64, y: f64) -> f64 {
        let row = self.profile(y);
        let s = (x - row.center) / row.width.max(0.001);
        self.front_z(row, x, y, (1.0 - s * s).max(0.0).sqrt())
    }

    /// The frontal surface at a point of the posed face.
    pub fn depth(&self, x: f64, y: f64) -> f64 {
        let analytic = |x, y| self.jaw.depth(x, y, |x, y| self.rest_depth(x, y));
        match &self.skin {
            Some(surface) => surface.depth(x, y, analytic),
            None => analytic(x, y),
        }
    }
}
