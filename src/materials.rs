//! Linear-light material shading for the native renderer.
use crate::material_ids;
use crate::renderer::{dot, smoothstep, unit};
use crate::sculpt::{self, beard_coverage, Painted, Spot};

#[derive(Clone, Copy, Default)]
pub enum Outfit {
    #[default]
    Plain,
    Stripes,
    Zip,
    Sweater,
}

#[derive(Clone, Copy, Default)]
pub enum Hat {
    #[default]
    Plain,
    Fedora,
    Beanie,
    Cap,
    Bucket,
}

#[derive(Clone, Copy)]
pub struct FaceDetail {
    pub eyes: [[f32; 2]; 2],
    pub nose: [f32; 4],
    pub freckles: bool,
    pub seed: f32,
    pub eye_guides: Option<[crate::geometry::EyeGuide; 2]>,
    pub beard: Option<crate::geometry::BeardGuide>,
}

#[derive(Clone, Copy)]
pub struct Lighting {
    pub fill: f32,
    /// The lines of an old face, 0 to 1: across the forehead, under the eyes, from the nose to the mouth.
    pub creases: f32,
    pub clay: bool,
    pub outfit: Outfit,
    pub hat: Hat,
    pub face: Option<FaceDetail>,
    pub painted: Painted,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            fill: 0.43,
            creases: 0.0,
            clay: false,
            outfit: Outfit::Plain,
            hat: Hat::Plain,
            face: None,
            painted: Painted::default(),
        }
    }
}

pub(crate) struct Surface {
    pub kind: u8,
    pub part: usize,
    pub local: [f32; 3],
    pub rest_y: f32,
    pub normal: [f32; 3],
    pub eye: [f32; 3],
    pub key: [f32; 3],
    pub exposed: f32,
}

fn linear(value: u8) -> f32 {
    let v = f32::from(value) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb(value: f32) -> u8 {
    let value = value.max(0.0);
    let encoded = if value <= 0.0031308 {
        12.92 * value
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round() as u8
}

pub(crate) fn hash([x, y]: [f32; 2]) -> f32 {
    let value = (x * 127.1 + y * 311.7).sin() * 43_758.547;
    value - value.floor()
}

pub(crate) fn noise([x, y]: [f32; 2]) -> f32 {
    let [a, b] = [x.floor(), y.floor()];
    let t = smoothstep(0.0, 1.0, x - a);
    let u = smoothstep(0.0, 1.0, y - b);
    let mix = |x, y, t| x + (y - x) * t;
    mix(
        mix(hash([a, b]), hash([a + 1.0, b]), t),
        mix(hash([a, b + 1.0]), hash([a + 1.0, b + 1.0]), t),
        u,
    ) - 0.5
}

/// The weave of any cloth, seen only close up.
fn grain(albedo: [f32; 3], x: f32, y: f32) -> [f32; 3] {
    let speck = hash([(x * 0.85).floor(), (y * 0.85).floor()]);
    albedo.map(|v| v * (0.975 + 0.05 * speck))
}

/// The paint of what falls on a person, off the skin.
fn dusted(
    painted: Painted,
    face: &FaceDetail,
    spot: Spot,
    at: [f32; 2],
    albedo: [f32; 3],
) -> [f32; 3] {
    sculpt::marks(painted, face.eyes, face.nose, spot, at, albedo)
}

/// How deep a line of age is at a point of the face, 0 to 1.
fn age_lines(face: &FaceDetail, x: f32, y: f32) -> f32 {
    let line = |distance: f32, width: f32| (-(distance / width).powi(2)).exp();
    let [_, ey] = face.eyes[usize::from(x >= 200.0)];
    let [nx, ny, nw, _] = face.nose;
    let aside = (x - 200.0).abs();
    let forehead = (0..3)
        .map(|k| {
            let level = ey - 60.0 - 15.0 * k as f32 - 3.0 * (aside / 24.0).cos();
            line(y - level, 4.6)
        })
        .fold(0.0, f32::max)
        * (1.0 - smoothstep(38.0, 68.0, aside));
    let along = (y - ny) / 56.0;
    let fold = line((x - nx).abs() - 25.0 * nw - 19.0 * along, 5.2)
        * smoothstep(-0.05, 0.12, along)
        * (1.0 - smoothstep(0.85, 1.05, along));
    0.74 * fold.max(0.9 * forehead)
}

pub(crate) fn shade(
    surface: Surface,
    lighting: Lighting,
    pigments: &[[u8; 3]; material_ids::COUNT],
) -> [u8; 3] {
    let Surface {
        kind,
        part,
        local: [x, y, z],
        rest_y,
        normal,
        eye,
        key,
        exposed,
    } = surface;
    let Lighting {
        fill,
        creases,
        clay,
        outfit,
        hat,
        face,
        painted,
    } = lighting;
    let mut albedo = pigments[kind as usize].map(linear);
    let ndl = dot(normal, key);
    let wrapped = ((ndl + 0.105) / 1.105).max(0.0);
    let diffuse = wrapped * (0.1 + 0.9 * exposed);
    let sky = 0.5 - 0.5 * normal[1];
    let mut ambient = [0.76, 0.87, 1.0].map(|v| v * fill * (0.52 + 0.58 * sky));
    let mut direct = [1.075, 1.035, 0.985].map(|v| v * diffuse);
    let bounce = [0.115, 0.076, 0.056].map(|v| v * normal[1].max(0.0));
    let fresnel = (1.0 - dot(normal, eye).clamp(0.0, 1.0)).powi(3);
    let mut rim = dot(normal, unit([-key[0], -0.4, -0.54])).max(0.0) * fresnel;
    let half = unit(std::array::from_fn(|i| eye[i] + key[i]));
    let spec = dot(half, normal).clamp(0.0, 1.0);
    let is_eye = matches!(
        kind,
        material_ids::SCLERA | material_ids::IRIS | material_ids::PUPIL
    );
    let (exponent, gloss) = if clay {
        (27.0, 0.034)
    } else if is_eye {
        (105.0, 0.06)
    } else {
        (
            36.0,
            match kind {
                material_ids::FABRIC | material_ids::OVER | material_ids::NECK => 0.014,
                material_ids::HAIR | material_ids::PLAIT | material_ids::GREYS => 0.035,
                _ => 0.043,
            },
        )
    };
    let mut shine = spec.powf(exponent) * gloss * exposed;
    if kind == material_ids::SKIN && part == 0 {
        ambient = ambient.map(|v| v * (0.58 + 0.42 * smoothstep(435.0, 548.0, y)));
    }
    if !clay {
        match kind {
            material_ids::SKIN => {
                let wrap = ((ndl + 0.42) / 1.42).max(0.0) - wrapped;
                let penumbra = 4.0 * exposed * (1.0 - exposed) * ndl.max(0.0);
                for i in 0..3 {
                    direct[i] += [0.39, 0.119, 0.065][i] * wrap * (0.29 + 0.71 * exposed)
                        + [0.105, 0.058, 0.042][i] * penumbra;
                    ambient[i] += [0.063, 0.056, 0.055][i] * (1.0 - 0.52 * diffuse) * fill.sqrt();
                }
                shine *= 0.46;
                if let Some(face) = face.filter(|_| part != 0 && z > -32.0) {
                    let [ex, ey] = face.eyes[usize::from(x >= 200.0)];
                    let [nx, ny, nw, _] = face.nose;
                    let gaussian = |x: f32, y: f32| (-(x * x + y * y)).exp();
                    let socket = gaussian((x - ex) / 37.0, (y - ey + 4.0) / 20.0);
                    let front = smoothstep(-32.0, 35.0, z);
                    let flush = front
                        * gaussian(
                            (x - ex - (x - 200.0).signum() * 10.0) / 47.0,
                            (y - ey - 46.0) / 32.0,
                        );
                    let tip = gaussian((x - nx) / (22.0 * nw.max(0.1)), (y - ny) / 20.0);
                    let blood = 0.64 * flush + 0.67 * tip + 0.45 * socket;
                    let mottling = noise([(x + 0.21 * z) * 0.088 + face.seed, y * 0.088]);
                    let pigment = std::array::from_fn::<_, 3, _>(|i| {
                        [0.995, 1.01, 1.025][i]
                            + blood * [0.072, -0.132, -0.068][i]
                            + mottling * [0.037, 0.068, 0.071][i]
                    });
                    albedo =
                        std::array::from_fn(|i| albedo[i] * (1.0 - 0.24 * socket) * pigment[i]);
                    let old = creases.max(painted.lines);
                    if old > 0.0 && part == 1 {
                        let line = old * age_lines(&face, x, y) * front;
                        albedo = albedo.map(|v| v * (1.0 - line));
                    }
                    if face.freckles && flush > 0.05 {
                        let uv = [x / 7.0, y / 7.0];
                        let cell = uv.map(f32::floor);
                        let spot = [
                            hash(cell.map(|v| v + 17.0)) * 0.54 + 0.23,
                            hash(cell.map(|v| v + 32.0)) * 0.54 + 0.23,
                        ];
                        let d = (uv[0] - cell[0] - spot[0]).hypot(uv[1] - cell[1] - spot[1]);
                        let strength = 0.33
                            * (1.0 - smoothstep(0.055, 0.25, d))
                            * smoothstep(0.46, 0.78, hash(cell))
                            * flush;
                        albedo = albedo.map(|v| v * (1.0 - strength));
                    }
                }
                if part == 1 {
                    let hair = pigments[material_ids::HAIR as usize].map(linear);
                    albedo = sculpt::scalp(painted, [x, y, z], albedo, hair);
                }
                let spot = match part {
                    0 => Some(Spot::Neck),
                    1 => Some(Spot::Face),
                    _ if (x - 200.0).abs() > 110.0 => Some(Spot::Ear),
                    _ => None,
                };
                if let Some((face, spot)) = face.zip(spot).filter(|_| z > -32.0 || part != 1) {
                    albedo = sculpt::marks(painted, face.eyes, face.nose, spot, [x, y], albedo);
                }
                if let Some((face, guide)) = face
                    .and_then(|face| face.beard.map(|guide| (face, guide)))
                    .filter(|_| part == 1 && z > -32.0)
                {
                    let (alpha, variation) = beard_coverage(guide, [x, y, z], rest_y, face.nose);
                    let hair = pigments[material_ids::HAIR as usize].map(linear);
                    albedo = std::array::from_fn(|i| {
                        albedo[i] + (hair[i] * variation - albedo[i]) * alpha
                    });
                    shine *= 1.0 - 0.66 * alpha;
                }
                // A patch lies over the beard.
                if let Some(face) = face.filter(|_| part == 1 && z > -32.0) {
                    albedo = sculpt::patch(painted, face.eyes, [x, y], albedo);
                }
            }
            material_ids::FABRIC => {
                let seam = y - 0.083 * z + 0.00018 * (x - 200.0).powi(2);
                match outfit {
                    Outfit::Stripes => {
                        let t = smoothstep(0.39, 0.55, (seam * 0.156).cos());
                        let trim = pigments[material_ids::TRIM as usize].map(linear);
                        albedo = std::array::from_fn(|i| albedo[i] + (trim[i] - albedo[i]) * t);
                    }
                    Outfit::Zip => {
                        albedo = albedo.map(|v| {
                            v * (1.0 - 0.45 * (1.0 - smoothstep(1.7, 3.8, (x - 200.0).abs())))
                        })
                    }
                    Outfit::Sweater => {
                        albedo = albedo.map(|v| {
                            v * (0.92 + 0.045 * (x * 0.85 + 3.0 * (y * 0.045).sin()).cos())
                        })
                    }
                    Outfit::Plain => {}
                }
                if part == 0 {
                    let accent = pigments[material_ids::TRIM as usize].map(linear);
                    let leather = matches!(
                        painted.outfit,
                        Some(crate::character::Outfit::Jerkin | crate::character::Outfit::Mail)
                    );
                    if !leather {
                        albedo = sculpt::cloth(painted.weave, x, seam, albedo, accent);
                    }
                    let skin = pigments[material_ids::SKIN as usize].map(linear);
                    let (worn, steel) = sculpt::garment(painted, [x, y], albedo, accent, skin);
                    albedo = worn;
                    shine += steel * spec.powi(12) * exposed;
                }
                if let Some(face) = face {
                    albedo = dusted(painted, &face, Spot::Cloth, [x, y], albedo);
                }
                if part == 0 {
                    albedo = sculpt::sling(painted, [x, y], albedo);
                }
                albedo = grain(albedo, x, y);
            }
            material_ids::OVER => {
                let accent = pigments[material_ids::TRIM as usize].map(linear);
                albedo = sculpt::over(painted.over, [x, y], albedo, accent);
                if let Some(face) = face {
                    albedo = dusted(painted, &face, Spot::Cloth, [x, y], albedo);
                }
                albedo = grain(sculpt::sling(painted, [x, y], albedo), x, y);
            }
            material_ids::NECK => albedo = grain(albedo, x, y),
            material_ids::FUR => {
                let tuft = noise([x * 0.11, y * 0.11]);
                let hair = noise([x * 0.4 + 3.0 * tuft, y * 0.17]);
                albedo = albedo.map(|v| v * (1.0 + 0.42 * tuft + 0.2 * hair));
                shine *= 0.2;
            }
            material_ids::TEETH if part != 2 => {
                if let Some(face) = face {
                    albedo = sculpt::seeping(painted, face.eyes, [x, y], albedo);
                }
                albedo = grain(albedo, x, y);
            }
            material_ids::TEETH => {
                albedo = albedo
                    .map(|v| v * 0.94 * (1.0 - 0.47 * smoothstep(12.0, 38.0, (x - 200.0).abs())));
                shine *= 0.36;
            }
            material_ids::HAIR | material_ids::PLAIT | material_ids::GREYS => {
                let [u, v] = [x + z * 0.51, y - z * 0.24];
                let clump = noise([u * 0.052, v * 0.052]);
                let strand = noise([u * 0.57 + clump * 3.0, v * 0.095]);
                albedo = albedo.map(|v| v * (1.0 + 0.30 * clump + 0.23 * strand));
                shine = (0.009 * spec.powi(11) + 0.022 * spec.powi(52))
                    * exposed
                    * (1.0 + 0.32 * clump + 0.42 * strand);
                // Wet hair hangs in strings and catches the light sharply.
                if painted.wet > 0.0 {
                    let string = smoothstep(0.2, 0.8, (u * 0.21 + clump * 2.0).sin());
                    albedo = albedo.map(|v| v * (1.0 - 0.35 * painted.wet * string));
                    shine += 0.16 * painted.wet * spec.powi(40) * exposed * (1.0 - string);
                }
                rim *= 0.67;
                if let Some(face) = face {
                    albedo = dusted(painted, &face, Spot::Hair, [x, y], albedo);
                }
            }
            material_ids::HAT => {
                let a = (x - 200.0).atan2(z + 9.0);
                let pattern = match hat {
                    Hat::Fedora => {
                        1.0 - 0.72
                            * smoothstep(169.0, 172.0, y)
                            * (1.0 - smoothstep(198.0, 200.0, y))
                    }
                    Hat::Beanie => 0.91 + 0.12 * (89.0 * a + (y * 0.08).sin()).sin(),
                    Hat::Cap if y < 206.0 => 1.0 - 0.31 * (a * 3.0).cos().abs().powi(240),
                    Hat::Bucket => {
                        1.0 - 0.32
                            * smoothstep(157.0, 159.0, y)
                            * (1.0 - smoothstep(178.0, 180.0, y))
                    }
                    _ => 1.0,
                };
                let pattern = pattern * sculpt::hat_paint(painted.hat, [x, y, z]);
                albedo = albedo.map(|v| {
                    v * pattern * (0.97 + 0.06 * hash([(x * 1.1).floor(), (y * 1.1).floor()]))
                });
                if painted.hat == Some(crate::character::Hat::Helmet) {
                    shine = (0.12 * spec.powi(12) + 0.3 * spec.powi(70)) * exposed;
                }
            }
            _ => {}
        }
    }
    if let Some((face, guides)) = face
        .and_then(|face| face.eye_guides.map(|guides| (face, guides)))
        .filter(|_| is_eye && !clay)
    {
        let side = usize::from(x >= 200.0);
        let guide = guides[side];
        let [dx, dy] = [x - face.eyes[side][0], y - face.eyes[side][1]];
        let [ix, iy] = [dx - guide.offset[0], dy - guide.offset[1]];
        let radius = ix.hypot(iy);
        let lateral = (dx * (x - 200.0).signum() / guide.width).clamp(-1.0, 1.0);
        let index = (lateral + 1.0) * 8.0;
        let j = (index as usize).min(15);
        let blend = index - j as f32;
        let [top, bottom] = std::array::from_fn(|c| {
            guide.opening[j][c] * (1.0 - blend) + guide.opening[j + 1][c] * blend
        });
        let contact = smoothstep(-1.0, 9.0, y - top);
        let meniscus = 1.0 - smoothstep(0.0, 1.4, (bottom - y).abs());
        if kind == material_ids::SCLERA {
            let corner = smoothstep(0.33, 1.0, lateral.abs());
            for i in 0..3 {
                let clear = [0.94, 0.97, 1.0][i];
                albedo[i] *= clear + ([0.8, 0.66, 0.61][i] - clear) * corner;
            }
        }
        if kind == material_ids::IRIS {
            let ray = radius.max(0.1);
            let fibers = noise([
                17.0 * ix / ray + radius * 0.12,
                17.0 * iy / ray + radius * 0.12,
            ]);
            let factor = (0.84 + 0.42 * fibers + 0.37 * smoothstep(-5.0, 8.0, iy))
                * (1.0 - 0.47 * smoothstep(9.0, 12.4, radius))
                * (1.0 - 0.25 * smoothstep(6.0, 7.8, radius));
            albedo = albedo.map(|v| v * factor);
        }
        albedo = albedo.map(|v| v * (0.54 + 0.43 * contact));
        let d2 = (ix - 5.5 * key[0]).powi(2) + (iy - 4.5 * key[1] + 1.45).powi(2);
        shine = (0.035 * spec.powi(52) + 0.14 * spec.powi(410)) * exposed;
        shine += (0.36 + 0.64 * exposed) * (0.76 * (-d2 * 0.25).exp() + 0.06 * (-d2 * 0.045).exp());
        shine *= 0.44 + 0.56 * contact;
        shine += 0.11 * meniscus * contact * exposed * (1.0 - lateral.abs());
        rim *= 0.32;
    }
    let mut color = std::array::from_fn(|i| {
        albedo[i] * (ambient[i] + direct[i] + bounce[i])
            + shine
            + [0.37, 0.45, 0.53][i] * rim * 0.44
    });
    if !clay && kind == material_ids::SKIN {
        let peak = color.into_iter().fold(0.0_f32, f32::max);
        let high = (peak - 0.76).max(0.0);
        color = color.map(|v| v * (peak - high + high / (1.0 + high / 0.24)) / peak.max(0.00001));
    }
    color.map(srgb)
}

#[test]
fn material_shading_respects_shadow_and_fabric_trim() {
    let pigments = std::array::from_fn(|i| {
        if i == 8 {
            [230, 220, 200]
        } else {
            [105, 75, 60]
        }
    });
    let surface = || Surface {
        kind: 7,
        part: 0,
        local: [200.0, 0.0, 0.0],
        rest_y: 0.0,
        normal: [0.0, 0.0, 1.0],
        eye: [0.0, 0.0, 1.0],
        key: [0.0, 0.0, 1.0],
        exposed: 1.0,
    };
    let lit = shade(surface(), Lighting::default(), &pigments);
    let shadow = shade(
        Surface {
            exposed: 0.0,
            ..surface()
        },
        Lighting::default(),
        &pigments,
    );
    let stripe = shade(
        surface(),
        Lighting {
            outfit: Outfit::Stripes,
            ..Lighting::default()
        },
        &pigments,
    );
    assert!(shadow[0] < lit[0] && stripe[0] > lit[0]);
}

#[test]
fn an_old_face_is_lined_from_the_nose_to_the_mouth() {
    let face = FaceDetail {
        eyes: [[165.0, 320.0], [235.0, 320.0]],
        nose: [200.0, 370.0, 1.0, 1.0],
        freckles: false,
        seed: 0.0,
        eye_guides: None,
        beard: None,
    };
    let (fold, cheek) = (
        age_lines(&face, 234.5, 398.0),
        age_lines(&face, 260.0, 398.0),
    );
    assert!(fold > 0.5 && cheek < 0.05, "{fold} {cheek}");
}

#[test]
fn iris_reflection_moves_with_gaze() {
    use crate::geometry::EyeGuide;
    let surface = || Surface {
        kind: 2,
        part: 2,
        local: [235.0, 320.0, 110.0],
        rest_y: 320.0,
        normal: [0.0, 0.0, 1.0],
        eye: [0.0, 0.0, 1.0],
        key: [0.0, 0.0, 1.0],
        exposed: 1.0,
    };
    let eye = EyeGuide {
        offset: [0.0, 1.45],
        width: 25.0,
        opening: [[305.0, 335.0]; 17],
    };
    let face = |eye| FaceDetail {
        eyes: [[165.0, 320.0], [235.0, 320.0]],
        nose: [200.0, 350.0, 20.0, 5.0],
        freckles: false,
        seed: 0.0,
        eye_guides: Some([eye; 2]),
        beard: None,
    };
    let pigments = [[80, 120, 110]; material_ids::COUNT];
    let reflected = shade(
        surface(),
        Lighting {
            face: Some(face(eye)),
            ..Lighting::default()
        },
        &pigments,
    );
    let shifted = shade(
        surface(),
        Lighting {
            face: Some(face(EyeGuide {
                offset: [10.0, 1.45],
                ..eye
            })),
            ..Lighting::default()
        },
        &pigments,
    );
    assert!(reflected[0] > shifted[0]);
}
