//! The solid portrait: one person in one pose as five triangle meshes with the guides the renderer shades from.
mod bust;
mod colors;
mod eyes;
mod features;
mod glasses;
mod hair;
mod hats;
mod head;
mod jaw;
mod lips;
mod mesh;
mod skin;

use crate::character::{Beard, Hat, Person, Pose};
use crate::geometry::{Aperture, Appearance, BeardGuide, EyeGuide, Geometry, Part};
use crate::renderer::View;
use eyes::Orbit;
use head::Head;
use lips::{Lips, LIP_SEGMENTS};
use mesh::{mix, Mesh};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SculptOptions {
    pub hair: bool,
    /// Hat and glasses.
    pub extras: bool,
    /// `None` is the person's own beard, which goes with the hair.
    pub beard: Option<Option<Beard>>,
    pub clay: bool,
}

impl Default for SculptOptions {
    fn default() -> Self {
        Self {
            hair: true,
            extras: true,
            beard: None,
            clay: false,
        }
    }
}

/// Build the whole portrait: body, skin, facial details, hair and accessories, in that order.
pub fn sculpt(person: &Person, pose: &Pose, options: &SculptOptions) -> Geometry {
    let mut body = Mesh::new();
    bust::add_bust(&mut body, person);

    // Brow planes move the skin in steps of two.
    let planes = Pose {
        brow: (pose.brow * 0.5 + 0.5).floor() * 2.0,
        ..*pose
    };
    let mut head = Head::new(person, &planes);
    head.attach_skin();
    let orbits = head
        .eyes
        .map(|anchor| Orbit::new(&head, anchor, person, pose));
    let lips = Lips::new(&head, person, pose);
    let mut face = Mesh::new();
    eyes::add_eyes(&mut face, &head, person, pose, &orbits);
    features::add_features(&mut face, &head, pose, &lips);

    // Hair and accessories are fitted to the head at rest.
    let rest = Head::new(person, &Pose::default());
    let mut hair = Mesh::new();
    if options.hair {
        let under_hat = options.extras && person.hat.is_some();
        hair::add_hair(&mut hair, &rest, person, under_hat);
    }
    let mut accessories = Mesh::new();
    if options.extras {
        glasses::add_glasses(&mut accessories, &rest, person);
        if let Some(hat) = person.hat {
            hats::add_hat(&mut accessories, &rest, hat);
        }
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

    let style = options
        .beard
        .unwrap_or(if options.hair { person.beard } else { None });
    let skin = head.skin();
    let beard = style.zip(skin).map(|(style, skin)| {
        let (skin_columns, rest_y, step_y) = skin.grid();
        BeardGuide {
            style: match style {
                Beard::Full => 1,
                Beard::Goatee => 2,
                Beard::Stubble => 3,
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
    };
    let skin_part = skin.map_or_else(
        || Mesh::new().part,
        |skin| Part {
            vertices: skin.part.vertices.clone(),
            indices: skin.part.indices.clone(),
            flexibility: Vec::new(),
        },
    );
    Geometry {
        parts: vec![body.part, skin_part, face.part, hair.part, accessories.part],
        aperture: Some(Aperture {
            half_width,
            edges: edges.to_vec(),
        }),
        appearance: Some(appearance),
    }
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
}
