//! CPU triangle rasterizer for portable portrait meshes.
use crate::geometry::{Aperture, Geometry, Part};
use crate::material_ids;
use crate::materials::{shade, Lighting, Surface};
mod light;
mod projection;

use light::LightSpace;
use projection::{project, Canvas, Projected};

#[derive(Clone, Copy)]
pub struct View {
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub body: f32,
    pub nod: f32,
    pub breath: f32,
    pub crop: f32,
    pub distance: f32,
    pub hair_swing: [f32; 2],
    pub key_light: [f32; 3],
    pub shadows: bool,
    pub lighting: Lighting,
}

impl Default for View {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            body: 0.0,
            nod: 0.0,
            breath: 0.0,
            crop: 0.0,
            distance: 2900.0,
            hair_swing: [0.0; 2],
            key_light: [-0.42, -0.36, 0.83],
            shadows: false,
            lighting: Lighting::default(),
        }
    }
}

impl View {
    /// The camera with the turn of the head, the breath and the swing of the hair of a pose.
    pub fn with_pose(mut self, pose: &crate::character::Pose) -> Self {
        self.yaw = (self.yaw + pose.follow_yaw as f32).clamp(-90.0, 90.0);
        self.pitch = (self.pitch + pose.follow_pitch as f32).clamp(-18.0, 18.0);
        self.roll -= pose.tilt as f32 * 0.075;
        self.nod = pose.nod as f32;
        self.breath = pose.breath as f32;
        self.hair_swing = pose.hair_swing.map(|v| v as f32);
        self
    }

    /// Compose a sampled pose with an explicit camera.
    pub fn with_frame(mut self, frame: &crate::scene::Frame) -> Self {
        self.yaw = (self.yaw + frame.pose.follow_yaw as f32).clamp(-90.0, 90.0);
        self.pitch = (self.pitch + frame.pose.follow_pitch as f32).clamp(-18.0, 18.0);
        self.roll -= frame.pose.activity.tilt as f32 * 0.075;
        self.nod = frame.pose.activity.nod as f32;
        self.breath = frame.pose.breath as f32;
        self.hair_swing = frame.hair_swing.unwrap_or([0.0; 2]).map(|v| v as f32);
        self
    }
}

pub struct Tile {
    pub size: usize,
    pub rgba: Vec<u8>,
    pub depth: Vec<f32>,
    pub materials: Vec<u8>,
}

pub(crate) fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])
}

/// Render material pigments with directional lighting. Larger depth is
/// nearer. Transparent pixels retain material zero and negative infinity Z.
pub fn render(
    parts: &[Part],
    size: usize,
    view: View,
    pigments: &[[u8; 3]],
) -> Result<Tile, &'static str> {
    let pigments = &all_materials(pigments);
    render_parts(
        parts,
        None,
        Canvas::square(size, &view),
        512,
        view,
        pigments,
    )
}

pub fn render_record(
    record: &Geometry,
    size: usize,
    view: View,
    pigments: &[[u8; 3]],
) -> Result<Tile, &'static str> {
    let pigments = &all_materials(pigments);
    render_parts(
        &record.parts,
        record.aperture.as_ref(),
        Canvas::square(size, &view),
        512,
        view,
        pigments,
    )
}

/// A window of the picture in straight RGBA with soft edges: the same window as of the vector portrait.
pub fn render_window(
    record: &Geometry,
    window: &crate::window::View,
    view: View,
) -> Result<Vec<u8>, &'static str> {
    const SAMPLES: usize = 2;
    let (view, pigments) = dressed(record, view)?;
    let canvas = Canvas::window(window, SAMPLES, &view);
    let aperture = record.aperture.as_ref();
    let fine = render_parts(&record.parts, aperture, canvas, 192, view, pigments)?;
    let [width, height] = window.size;
    let mut rgba = vec![0; width * height * 4];
    for (at, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (left, top) = (at % width * SAMPLES, at / width * SAMPLES);
        let (mut sum, mut solid) = ([0_u32; 3], 0);
        for k in 0..SAMPLES * SAMPLES {
            let i = (top + k / SAMPLES) * canvas.size[0] + left + k % SAMPLES;
            let p = &fine.rgba[i * 4..][..4];
            if p[3] != 0 {
                solid += 1;
                (0..3).for_each(|c| sum[c] += u32::from(p[c]));
            }
        }
        if solid > 0 {
            let [r, g, b] = sum.map(|v| ((v + solid / 2) / solid) as u8);
            *pixel = [r, g, b, (solid * 255 / (SAMPLES * SAMPLES) as u32) as u8];
        }
    }
    Ok(rgba)
}

/// Use the actor appearance carried by a PCGE v3 record.
pub fn render_character(record: &Geometry, size: usize, view: View) -> Result<Tile, &'static str> {
    let (view, pigments) = dressed(record, view)?;
    render_record(record, size, view, pigments)
}

type Pigments = [[u8; 3]; material_ids::COUNT];

/// A pigment for every material; a caller with a shorter list draws nothing of the later ones.
fn all_materials(given: &[[u8; 3]]) -> Pigments {
    std::array::from_fn(|i| given.get(i).copied().unwrap_or_default())
}

/// The view with what the record says of clothes, hat and face, and the record's pigments.
fn dressed(record: &Geometry, mut view: View) -> Result<(View, &Pigments), &'static str> {
    use crate::materials::{FaceDetail, Hat, Outfit};
    let appearance = record
        .appearance
        .as_ref()
        .ok_or("missing character appearance")?;
    view.lighting.clay = appearance.clay;
    view.lighting.outfit = match appearance.outfit {
        1 => Outfit::Stripes,
        2 => Outfit::Zip,
        3 => Outfit::Sweater,
        _ => Outfit::Plain,
    };
    view.lighting.hat = match appearance.hat {
        1 => Hat::Fedora,
        2 => Hat::Beanie,
        3 => Hat::Cap,
        4 => Hat::Bucket,
        _ => Hat::Plain,
    };
    view.lighting.face = Some(FaceDetail {
        eyes: appearance.eyes,
        nose: appearance.nose,
        freckles: appearance.freckles,
        seed: appearance.seed,
        eye_guides: appearance.eye_guides,
        beard: appearance.beard,
    });
    view.lighting.painted = appearance.painted;
    Ok((view, &appearance.pigments))
}

fn oral_opening(aperture: &Aperture, [x, y, z]: [f32; 3]) -> bool {
    let count = aperture.edges.len();
    if count < 2
        || aperture.half_width <= 0.0
        || z <= 45.0
        || (x - 200.0).abs() >= aperture.half_width
    {
        return false;
    }
    let center = aperture.edges[count / 2];
    if center[1] - center[0] < 0.5 {
        return false;
    }
    let coordinate =
        (0.5 + (x - 200.0) / (2.0 * aperture.half_width)).clamp(0.0, 1.0) * (count - 1) as f32;
    let k = (coordinate.floor() as usize).min(count - 2);
    let mix = coordinate - k as f32;
    let [top, bottom] = std::array::from_fn(|c| {
        aperture.edges[k][c] * (1.0 - mix) + aperture.edges[k + 1][c] * mix
    });
    y > top && y < bottom
}

pub(crate) fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(crate) fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = dot(v, v).sqrt().max(f32::EPSILON);
    v.map(|c| c / length)
}

fn render_parts(
    parts: &[Part],
    aperture: Option<&Aperture>,
    canvas: Canvas,
    shadow_size: usize,
    view: View,
    pigments: &Pigments,
) -> Result<Tile, &'static str> {
    if !(0.0..=1.0).contains(&view.lighting.fill)
        || view.key_light.iter().any(|v| !v.is_finite())
        || dot(view.key_light, view.key_light) <= f32::EPSILON
    {
        return Err("invalid key light");
    }
    let light = LightSpace::new(view.key_light);
    let shadow_map = if view.shadows {
        Some(render_pass(
            parts,
            aperture,
            Canvas::square(shadow_size, &view),
            view,
            pigments,
            &light,
            Pass::Shadow,
        )?)
    } else {
        None
    };
    render_pass(
        parts,
        aperture,
        canvas,
        view,
        pigments,
        &light,
        Pass::Camera(shadow_map.as_ref()),
    )
}

enum Pass<'a> {
    Shadow,
    Camera(Option<&'a Tile>),
}

/// The nearest triangle at a pixel.
#[derive(Clone, Copy)]
struct Hit {
    part: u32,
    triangle: u32,
    weights: [f32; 3],
}

/// The perspective-correct value of a property at a point of a triangle.
fn blend(tri: [&Projected; 3], weights: [f32; 3], get: fn(&Projected) -> [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|c| {
        (0..3)
            .map(|k| weights[k] * tri[k].inverse_w * get(tri[k])[c])
            .sum()
    })
}

fn render_pass(
    parts: &[Part],
    aperture: Option<&Aperture>,
    canvas: Canvas,
    view: View,
    pigments: &Pigments,
    light: &LightSpace,
    pass: Pass<'_>,
) -> Result<Tile, &'static str> {
    let [width, height] = canvas.size;
    if !(1..=2048).contains(&width)
        || !(1..=2048).contains(&height)
        || !(0.0..=1.0).contains(&view.crop)
        || !canvas.scale.is_finite()
        || [
            view.yaw,
            view.pitch,
            view.roll,
            view.body,
            view.nod,
            view.breath,
            view.distance,
            view.hair_swing[0],
            view.hair_swing[1],
        ]
        .iter()
        .any(|v| !v.is_finite())
    {
        return Err("invalid tile size or camera");
    }
    let shadow = matches!(pass, Pass::Shadow);
    let depth_limit = if shadow { 680.0 } else { 900.0 };
    let count = width * height;
    let mut z_buffer = vec![f32::NEG_INFINITY; count];
    let mut hits: Vec<Option<Hit>> = vec![None; if shadow { 0 } else { count }];
    let mut projected = Vec::with_capacity(parts.len());
    // First the nearest triangle of every pixel, then the shading of what is seen.
    for (part_index, part) in parts.iter().enumerate() {
        let vertices: Vec<_> = part
            .vertices
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let mut p = project(
                    v,
                    part_index == 0,
                    part.flexibility.get(i).copied().unwrap_or(0.0),
                    view,
                    &canvas,
                );
                if shadow {
                    (p.xy, p.depth) = light.project(p.world, width);
                    p.inverse_w = 1.0;
                }
                p
            })
            .collect();
        if part.indices.len() % 3 != 0 {
            return Err("invalid triangle indices");
        }
        for (triangle, &[a, b, c]) in part.indices.as_chunks::<3>().0.iter().enumerate() {
            let at = |i: u32| vertices.get(i as usize).ok_or("invalid vertex index");
            let tri = [at(a)?, at(b)?, at(c)?];
            let [a_p, b_p, c_p] = tri;
            let area = edge(a_p.xy, b_p.xy, c_p.xy);
            if !area.is_finite()
                || area.abs() < f32::EPSILON
                || tri.iter().any(|p| p.inverse_w <= 0.0)
            {
                continue;
            }
            if part.vertices[c as usize].material as usize >= pigments.len() {
                return Err("invalid material");
            }
            let bounds = |d: usize| {
                let limit = canvas.size[d] as f32;
                let values = [a_p.xy[d], b_p.xy[d], c_p.xy[d]];
                let min = values.into_iter().fold(f32::INFINITY, f32::min);
                let max = values.into_iter().fold(f32::NEG_INFINITY, f32::max);
                min.floor().clamp(0.0, limit) as usize..max.ceil().clamp(0.0, limit) as usize
            };
            for y in bounds(1) {
                for x in bounds(0) {
                    let point = [x as f32 + 0.5, y as f32 + 0.5];
                    let weights = [
                        edge(b_p.xy, c_p.xy, point) / area,
                        edge(c_p.xy, a_p.xy, point) / area,
                        edge(a_p.xy, b_p.xy, point) / area,
                    ];
                    if weights.iter().any(|&v| v < 0.0) {
                        continue;
                    }
                    let depth = (0..3).map(|k| weights[k] * tri[k].depth).sum::<f32>();
                    let i = y * width + x;
                    if depth <= z_buffer[i] || !(-depth_limit..=depth_limit).contains(&depth) {
                        continue;
                    }
                    if let Some(aperture) = aperture.filter(|_| part_index == 1) {
                        let denom = (0..3).map(|k| weights[k] * tri[k].inverse_w).sum::<f32>();
                        let local = blend(tri, weights, |p| p.local).map(|v| v / denom);
                        if oral_opening(aperture, local) {
                            continue;
                        }
                    }
                    z_buffer[i] = depth;
                    if !shadow {
                        hits[i] = Some(Hit {
                            part: part_index as u32,
                            triangle: triangle as u32,
                            weights,
                        });
                    }
                }
            }
        }
        projected.push(vertices);
    }
    if shadow {
        return Ok(Tile {
            size: width,
            rgba: Vec::new(),
            depth: z_buffer,
            materials: Vec::new(),
        });
    }
    let mut tile = Tile {
        size: width,
        rgba: vec![0; count * 4],
        depth: vec![f32::NEG_INFINITY; count],
        materials: vec![0; count],
    };
    let camera = [
        0.0,
        390.0 - 78.0 * view.crop,
        view.distance.clamp(1200.0, 4200.0),
    ];
    for (i, hit) in hits.iter().enumerate() {
        let Some(Hit {
            part,
            triangle,
            weights,
        }) = *hit
        else {
            continue;
        };
        let part = part as usize;
        let corners = parts[part].indices.as_chunks::<3>().0[triangle as usize];
        let tri = corners.map(|k| &projected[part][k as usize]);
        // WebGL flat varyings use the final vertex of each triangle.
        let material = parts[part].vertices[corners[2] as usize].material;
        let denom = (0..3).map(|k| weights[k] * tri[k].inverse_w).sum::<f32>();
        let world = blend(tri, weights, |p| p.world).map(|v| v / denom);
        let local = blend(tri, weights, |p| p.local).map(|v| v / denom);
        let eye = unit(std::array::from_fn(|i| camera[i] - world[i]));
        let mut normal = unit(blend(tri, weights, |p| p.normal));
        if dot(normal, eye) < 0.0 {
            normal = normal.map(|v| -v);
        }
        let cosine = dot(normal, light.key).max(0.0);
        let exposed = if let Pass::Camera(Some(map)) = pass {
            light.visibility(map, world, cosine)
        } else {
            1.0
        };
        let rest_y = view
            .lighting
            .face
            .and_then(|face| face.beard)
            .filter(|_| part == 1)
            .map_or(local[1], |guide| {
                (0..3)
                    .map(|k| {
                        let row = corners[k] as usize / guide.skin_columns;
                        weights[k] * tri[k].inverse_w * (guide.rest_y + row as f32 * guide.step_y)
                    })
                    .sum::<f32>()
                    / denom
            });
        let [r, g, b] = shade(
            Surface {
                kind: material,
                part,
                local,
                rest_y,
                normal,
                eye,
                key: light.key,
                exposed,
            },
            view.lighting,
            pigments,
        );
        tile.depth[i] = world[2];
        tile.materials[i] = material;
        tile.rgba[i * 4..i * 4 + 4].copy_from_slice(&[r, g, b, 255]);
    }
    Ok(tile)
}

#[cfg(test)]
mod tests;
