//! The solid portrait: one person in one pose as five triangle meshes with the guides the renderer shades from.
mod beard;
mod brows;
mod bust;
mod colors;
mod eyes;
mod features;
mod garments;
mod glasses;
mod hair;
mod hats;
mod head;
mod jaw;
mod lips;
mod marks;
mod mesh;
mod over;
mod paint;
mod skin;
#[cfg(test)]
mod wear_tests;
mod whiskers;
mod wounds;
mod wraps;
mod years;

use crate::character::{Beard, Hat, HurtPart, Person, Pose};
use crate::geometry::{Aperture, Appearance, BeardGuide, EyeGuide, Geometry, Part};
use crate::renderer::View;
use eyes::Orbit;
pub(crate) use garments::garment;
use head::Head;
use lips::{Lips, LIP_SEGMENTS};
pub(crate) use marks::{marks, Spot};
use mesh::{mix, Mesh};
pub use paint::Painted;
pub(crate) use paint::{cloth, hat as hat_paint, over, scalp};
use std::f64::consts::PI;
pub(crate) use whiskers::beard_coverage;
pub(crate) use wounds::{patch, seeping, sling};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SculptOptions {
    pub hair: bool,
    /// Hat and glasses.
    pub extras: bool,
    /// `None` is the person's own beard, which goes with the hair.
    pub beard: Option<Option<Beard>>,
    pub clay: bool,
    /// The share of the steps of every grid: 1 is whole, 0.5 is enough for a picture 100 pixels wide.
    pub detail: f64,
}

impl Default for SculptOptions {
    fn default() -> Self {
        Self {
            hair: true,
            extras: true,
            beard: None,
            clay: false,
            detail: 1.0,
        }
    }
}

/// Build the whole portrait: body, skin, facial details, hair and accessories, in that order.
pub fn sculpt(person: &Person, pose: &Pose, options: &SculptOptions) -> Geometry {
    let mut solid = Sculpture::new(person, options);
    solid.draw(pose);
    solid.record
}

/// The solid portrait of one person, the counterpart of `svg::Portrait`: what does not move with the face is
/// built once, and a pose builds the rest again.
pub struct Sculpture {
    person: Person,
    options: SculptOptions,
    camera: View,
    pose: Pose,
    record: Geometry,
}

/// The places in [`Geometry::parts`].
const SKIN: usize = 1;
const FACE: usize = 2;

impl Sculpture {
    pub fn new(source: &Person, options: &SculptOptions) -> Self {
        let person = &years::fitted(source);
        let mut body = Mesh::new(options.detail);
        let mantle = person.hat.filter(|_| options.extras);
        bust::add_bust(&mut body, person, mantle);
        // Hair and accessories are fitted to the head at rest.
        let rest = Head::new(person, &Pose::default());
        let mut hair = Mesh::new(options.detail);
        if options.hair {
            let under_hat = options.extras && person.hat.is_some();
            hair::add_hair(&mut hair, &rest, person, under_hat);
        }
        let mut accessories = Mesh::new(options.detail);
        // A dressing on the brow is the bandage itself, with a knot at the side of the hurt.
        let knot = wounds::dressed(&person.marks.hurts, HurtPart::Brow);
        if person.marks.bandage > 0.0 || knot.is_some() {
            over::add_bandage(&mut accessories, &rest, &hair.part, knot);
        }
        if wounds::dressed(&person.marks.hurts, HurtPart::Jaw).is_some() {
            wounds::add_jaw_cloth(&mut accessories, &rest);
        }
        if options.extras {
            glasses::add_glasses(&mut accessories, &rest, person);
            if let Some(hat) = person.hat {
                hats::add_hat(&mut accessories, &rest, hat, person.part_side);
            }
        }
        let empty = || Mesh::new(1.0).part;
        let mut solid = Self {
            person: person.clone(),
            options: *options,
            camera: View::default(),
            pose: Pose::default(),
            record: Geometry {
                parts: vec![body.part, empty(), empty(), hair.part, accessories.part],
                aperture: None,
                appearance: None,
            },
        };
        solid.draw(&Pose::default());
        solid
    }

    /// Where the portrait is seen from and how it is lit, before the pose turns the head.
    pub fn set_camera(&mut self, camera: View) {
        self.camera = camera;
    }

    pub fn geometry(&self) -> &Geometry {
        &self.record
    }

    /// Take the pose. For eyes that meet the camera whatever way the head is turned, give the pose the target of
    /// [`contact_target`].
    pub fn draw(&mut self, pose: &Pose) {
        let (face, aperture, appearance) = face(&self.person, pose, &self.options);
        let [skin, features] = face;
        self.record.parts[SKIN] = skin;
        self.record.parts[FACE] = features;
        self.record.aperture = Some(aperture);
        self.record.appearance = Some(appearance);
        self.pose = *pose;
    }

    /// The pixels of a window of the picture, straight RGBA. A window shows what the same window of the vector
    /// portrait shows, as far as the two agree.
    pub fn paint(&self, window: &crate::window::View) -> Vec<u8> {
        crate::renderer::render_window(&self.record, window, self.camera.with_pose(&self.pose))
            .expect("the camera and the window are finite")
    }
}

/// The parts that move with the face, and the guides the renderer shades them from.
fn face(
    person: &Person,
    pose: &Pose,
    options: &SculptOptions,
) -> ([Part; 2], Aperture, Appearance) {
    // Old lids come down, a child's eyes are wide open.
    let pose = &Pose {
        lids: pose.lids - 22.0 * person.aging.lids + 14.0 * person.aging.youth,
        ..*pose
    };
    // Brow planes move the skin in steps of two.
    let planes = Pose {
        brow: (pose.brow * 0.5 + 0.5).floor() * 2.0,
        ..*pose
    };
    let mut head = Head::new(person, &planes);
    head.attach_skin(options.detail);
    let orbits = head
        .eyes
        .map(|anchor| Orbit::new(&head, anchor, person, pose));
    let lips = Lips::new(&head, person, pose);
    let mut face = Mesh::new(options.detail);
    eyes::add_eyes(&mut face, &head, person, pose, &orbits);
    features::add_features(&mut face, &head, pose, &lips, years::shape_of(person).ears);
    let style = options
        .beard
        .unwrap_or(if options.hair { person.beard } else { None });
    if let Some(style) = style {
        beard::add_beard(&mut face, &head, style);
        // Only the hair part moves by itself.
        face.part.flexibility.clear();
    }

    let half_width = lips.half as f32;
    let mouth: [lips::Bounds; LIP_SEGMENTS + 1] =
        std::array::from_fn(|i| lips.bounds(i as f64 / LIP_SEGMENTS as f64));
    let edges = mouth.map(|b| [b.top as f32, b.bottom as f32]);
    let eye_guides = orbits.each_ref().map(|orbit| EyeGuide {
        offset: orbit.offset.map(|v| v as f32),
        width: orbit.width as f32,
        opening: std::array::from_fn(|i| (orbit.bounds)(i as f64 / 8.0 - 1.0).map(|v| v as f32)),
    });

    let skin = head.skin();
    let beard = style.zip(skin).map(|(style, skin)| {
        let (skin_columns, rest_y, step_y) = skin.grid();
        BeardGuide {
            style: match style {
                Beard::Full => 1,
                Beard::Goatee => 2,
                Beard::Stubble => 3,
                Beard::Moustache => 4,
                Beard::LongMoustache => 5,
                Beard::Sideburns => 6,
                Beard::Trimmed => 7,
                Beard::Long | Beard::Braided => 1,
            },
            skin_columns,
            rest_y: rest_y as f32,
            step_y: step_y as f32,
            half_width,
            lips: mouth.map(|b| [(b.top - b.upper) as f32, (b.bottom + b.lower) as f32]),
        }
    });
    let appearance = Appearance {
        pigments: colors::pigments(person, options.clay),
        outfit: person.outfit.shading(),
        hat: match person.hat {
            Some(Hat::Fedora) => 1,
            Some(Hat::Beanie) => 2,
            Some(Hat::Cap) => 3,
            Some(Hat::Bucket) => 4,
            _ => 0,
        },
        clay: options.clay,
        freckles: person.freckles,
        eyes: head.eyes.map(|eye| [eye.x as f32, eye.y as f32]),
        nose: [head.nose.x, head.nose.y, head.nose.width, head.nose.length].map(|v| v as f32),
        seed: person.identity.phase as f32,
        eye_guides: Some(eye_guides),
        beard,
        painted: paint::Painted::of(person),
    };
    let skin = skin.map_or_else(
        || Mesh::new(1.0).part,
        |skin| Part {
            vertices: skin.part.vertices.clone(),
            indices: skin.part.indices.clone(),
            flexibility: Vec::new(),
        },
    );
    let aperture = Aperture {
        half_width,
        edges: edges.to_vec(),
    };
    ([skin, face.part], aperture, appearance)
}

/// The point both eyes must look at to meet the camera, for [`Pose::target`].
pub fn contact_target(view: &View, pose: &Pose) -> [f64; 3] {
    let crop = f64::from(view.crop);
    let distance = f64::from(view.distance);
    let distance = if distance.is_finite() {
        distance.clamp(1200.0, 4200.0)
    } else {
        2900.0
    };
    let height = 390.0 - 78.0 * crop;
    let yaw = (f64::from(view.yaw) + pose.follow_yaw).clamp(-90.0, 90.0);
    let pitch = (f64::from(view.pitch) + pose.follow_pitch).clamp(-18.0, 18.0);
    let roll = f64::from(view.roll) - pose.tilt * 0.075;
    // The camera stays in world space: undo roll, yaw and pitch around the renderer pivot.
    let inverse = |a: f64, b: f64, degrees: f64| {
        let t = degrees * PI / 180.0;
        let (s, c) = t.sin_cos();
        [c * a - s * b, s * a + c * b]
    };
    let [x, y] = inverse(0.0, height - 418.0 - pose.nod, roll);
    let [x, z] = inverse(x, distance, yaw);
    let [y, z] = inverse(y, z, pitch);
    // Release eye contact on the way to profile: a target behind the temple must never make the eyes snap
    // to their opposite limits.
    let blend = 1.0 - mesh::smooth((yaw.abs() - 22.0) / 44.0);
    let depth = mix(distance, z, blend);
    let range = depth - 110.0;
    let dx = x * blend / range + 0.00385 * pose.gaze;
    let dy = (y + 110.0) * blend / range + 0.00265 * pose.vertical;
    let limit = |v: f64, edge: f64, tail: f64| {
        if v.abs() < edge {
            v
        } else {
            v.signum() * (edge + tail * ((v.abs() - edge) / tail).tanh())
        }
    };
    [
        200.0 + range * limit(dx, 0.305, 0.08),
        308.0 + range * limit(dy, 0.32, 0.06),
        depth,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::{actors, gallery};

    #[test]
    fn every_person_is_sculpted_whole_and_the_same_twice() {
        for person in actors().into_iter().chain(gallery("garden").unwrap()) {
            let build = || sculpt(&person, &Pose::default(), &SculptOptions::default());
            let (first, second) = (build(), build());
            assert_eq!(first.parts.len(), 5);
            for (a, b) in first.parts.iter().zip(&second.parts) {
                assert!(a.indices.iter().all(|&i| (i as usize) < a.vertices.len()));
                assert!(a.vertices.iter().all(|v| v
                    .position
                    .iter()
                    .chain(&v.normal)
                    .all(|c| c.is_finite())));
                assert_eq!(a.indices, b.indices);
                assert_eq!(a.flexibility, b.flexibility);
                assert_eq!(a.vertices.len(), b.vertices.len());
                assert!(a.vertices.iter().zip(&b.vertices).all(|(v, w)| {
                    v.position == w.position && v.normal == w.normal && v.material == w.material
                }));
            }
            assert_eq!(
                first.parts[3].flexibility.len(),
                first.parts[3].vertices.len()
            );
        }
    }

    #[test]
    fn a_pose_taken_and_left_is_the_portrait_built_at_rest() {
        let person = &gallery("garden").unwrap()[4];
        let options = SculptOptions {
            detail: 0.35,
            ..SculptOptions::default()
        };
        let window = crate::window::View::whole(48);
        let mut solid = Sculpture::new(person, &options);
        let still = solid.paint(&window);
        let open = Pose {
            open: 80.0,
            follow_yaw: 20.0,
            ..Pose::default()
        };
        solid.draw(&open);
        assert_ne!(solid.paint(&window), still);
        solid.draw(&Pose::default());
        assert_eq!(solid.paint(&window), still);
    }

    #[cfg(feature = "flat")]
    #[test]
    fn both_portraits_of_a_person_fill_the_same_place_in_a_window() {
        use crate::svg::{Options, Portrait, View};
        let window = View {
            x: -70.0,
            y: 42.0,
            width: 540.0,
            size: [60, 60],
        };
        for person in &gallery("harbour").unwrap()[..6] {
            let flat = Portrait::new(person, &Options::default()).paint(&window);
            let solid = Sculpture::new(person, &SculptOptions::default()).paint(&window);
            let (mut both, mut either) = (0, 0);
            for (a, b) in flat.chunks(4).zip(solid.chunks(4)) {
                both += usize::from(a[3] > 127 && b[3] > 127);
                either += usize::from(a[3] > 127 || b[3] > 127);
            }
            assert!(
                both * 100 > either * 80,
                "{}: {both} of {either}",
                person.name
            );
        }
    }
}
