//! CPU triangle rasterizer for portable portrait meshes.
use crate::geometry::{Aperture, Geometry, Part, Vertex};
use crate::material_ids;
use crate::materials::{shade, Lighting, Surface};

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

struct Projected {
    local: [f32; 3],
    world: [f32; 3],
    xy: [f32; 2],
    depth: f32,
    inverse_w: f32,
    normal: [f32; 3],
}

fn turn(a: f32, b: f32, angle: f32) -> [f32; 2] {
    turn_radians(a, b, angle.to_radians())
}

fn turn_radians(a: f32, b: f32, angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.sin_cos();
    [a * cos + b * sin, -a * sin + b * cos]
}

fn rotate([mut x, mut y, mut z]: [f32; 3], yaw: f32, pitch: f32, roll: f32) -> [f32; 3] {
    [y, z] = turn(y, z, pitch);
    [x, z] = turn(x, z, yaw);
    [x, y] = turn(x, y, roll);
    [x, y, z]
}

pub(crate) fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn transform(vertex: &Vertex, body: bool, flexibility: f32, view: View) -> ([f32; 3], [f32; 3]) {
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

fn project(vertex: &Vertex, body: bool, flexibility: f32, view: View, size: f32) -> Projected {
    let ([x, y, z], normal) = transform(vertex, body, flexibility, view);
    let distance = view.distance.clamp(1200.0, 4200.0);
    let half = (370.0 - 145.0 * view.crop) * (1.0 - 110.0 / 1700.0) / (1.0 - 110.0 / distance);
    let center = 390.0 - 78.0 * view.crop;
    let inverse_w = 1.0 / (1.0 - z / distance);
    let scale = inverse_w / half;
    Projected {
        local: vertex.position,
        world: [x, y, z],
        xy: [
            (1.0 + x * scale) * size * 0.5,
            (1.0 + (y - center) * scale) * size * 0.5,
        ],
        depth: z * inverse_w,
        inverse_w,
        normal,
    }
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
    pigments: &[[u8; 3]; material_ids::COUNT],
) -> Result<Tile, &'static str> {
    render_parts(parts, None, size, view, pigments)
}

pub fn render_record(
    record: &Geometry,
    size: usize,
    view: View,
    pigments: &[[u8; 3]; material_ids::COUNT],
) -> Result<Tile, &'static str> {
    render_parts(
        &record.parts,
        record.aperture.as_ref(),
        size,
        view,
        pigments,
    )
}

/// Use the actor appearance carried by a PCGE v3 record.
pub fn render_character(
    record: &Geometry,
    size: usize,
    mut view: View,
) -> Result<Tile, &'static str> {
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
    render_record(record, size, view, &appearance.pigments)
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

struct LightSpace {
    horizontal: [f32; 3],
    vertical: [f32; 3],
    key: [f32; 3],
}
impl LightSpace {
    fn new(key: [f32; 3]) -> Self {
        let key = unit(key);
        let up = if key[1].abs() > 0.999 {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let horizontal = unit(cross(up, key));
        let vertical = cross(key, horizontal);
        Self {
            horizontal,
            vertical,
            key,
        }
    }
    fn project(&self, [x, y, z]: [f32; 3], size: usize) -> ([f32; 2], f32) {
        let q = [x, y - 400.0, z];
        let scale = size as f32 * 0.5;
        (
            [
                (1.0 + dot(self.horizontal, q) / 520.0) * scale,
                (1.0 - dot(self.vertical, q) / 520.0) * scale,
            ],
            dot(self.key, q),
        )
    }
    fn visibility(&self, map: &Tile, world: [f32; 3], cosine: f32) -> f32 {
        let ([x, y], depth) = self.project(world, map.size);
        let limit = map.size as f32;
        if x < 0.0 || y < 0.0 || x >= limit || y >= limit || depth.abs() > 680.0 {
            return 1.0;
        }
        let bias = (0.0008 + 0.0025 * (1.0 - cosine)) * 1360.0;
        let mut lit = 0.0;
        for dy in -2..=2 {
            for dx in -2..=2 {
                let sx = (x + dx as f32 * 0.00115 * limit)
                    .floor()
                    .clamp(0.0, limit - 1.0) as usize;
                let sy = (y + dy as f32 * 0.00115 * limit)
                    .floor()
                    .clamp(0.0, limit - 1.0) as usize;
                lit += f32::from(depth + bias >= map.depth[sy * map.size + sx]);
            }
        }
        lit / 25.0
    }
}

fn render_parts(
    parts: &[Part],
    aperture: Option<&Aperture>,
    size: usize,
    view: View,
    pigments: &[[u8; 3]; material_ids::COUNT],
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
            512,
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
        size,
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

fn render_pass(
    parts: &[Part],
    aperture: Option<&Aperture>,
    size: usize,
    view: View,
    pigments: &[[u8; 3]; material_ids::COUNT],
    light: &LightSpace,
    pass: Pass<'_>,
) -> Result<Tile, &'static str> {
    if !(1..=2048).contains(&size)
        || !(0.0..=1.0).contains(&view.crop)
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
    let count = size * size;
    let mut tile = Tile {
        size,
        rgba: vec![0; count * 4],
        depth: vec![f32::NEG_INFINITY; count],
        materials: vec![0; count],
    };
    let mut z_buffer = vec![f32::NEG_INFINITY; count];
    let limit = size as f32;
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
                    limit,
                );
                if shadow {
                    (p.xy, p.depth) = light.project(p.world, size);
                    p.inverse_w = 1.0;
                }
                p
            })
            .collect();
        if part.indices.len() % 3 != 0 {
            return Err("invalid triangle indices");
        }
        for &[a, b, c] in part.indices.as_chunks::<3>().0 {
            let at = |i: u32| vertices.get(i as usize).ok_or("invalid vertex index");
            let (a_p, b_p, c_p) = (at(a)?, at(b)?, at(c)?);
            let area = edge(a_p.xy, b_p.xy, c_p.xy);
            if !area.is_finite()
                || area.abs() < f32::EPSILON
                || [a_p, b_p, c_p].iter().any(|p| p.inverse_w <= 0.0)
            {
                continue;
            }
            let bounds = |d: usize| {
                let values = [a_p.xy[d], b_p.xy[d], c_p.xy[d]];
                let min = values.into_iter().fold(f32::INFINITY, f32::min);
                let max = values.into_iter().fold(f32::NEG_INFINITY, f32::max);
                min.floor().clamp(0.0, limit) as usize..max.ceil().clamp(0.0, limit) as usize
            };
            // WebGL flat varyings use the final vertex of each triangle.
            let material = part.vertices[c as usize].material;
            if material as usize >= pigments.len() {
                return Err("invalid material");
            }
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
                    let tri = [a_p, b_p, c_p];
                    let depth = (0..3).map(|k| weights[k] * tri[k].depth).sum::<f32>();
                    let i = y * size + x;
                    if depth <= z_buffer[i] || !(-depth_limit..=depth_limit).contains(&depth) {
                        continue;
                    }
                    if let Some(aperture) = aperture.filter(|_| part_index == 1) {
                        let denom = (0..3).map(|k| weights[k] * tri[k].inverse_w).sum::<f32>();
                        let local = std::array::from_fn(|c| {
                            (0..3)
                                .map(|k| weights[k] * tri[k].inverse_w * tri[k].local[c])
                                .sum::<f32>()
                                / denom
                        });
                        if oral_opening(aperture, local) {
                            continue;
                        }
                    }
                    z_buffer[i] = depth;
                    if shadow {
                        tile.depth[i] = depth;
                        continue;
                    }
                    let interpolate = |get: fn(&Projected) -> [f32; 3]| -> [f32; 3] {
                        std::array::from_fn(|c| {
                            (0..3)
                                .map(|k| weights[k] * tri[k].inverse_w * get(tri[k])[c])
                                .sum()
                        })
                    };
                    let denom = (0..3).map(|k| weights[k] * tri[k].inverse_w).sum::<f32>();
                    let world = interpolate(|p| p.world).map(|v| v / denom);
                    tile.depth[i] = world[2];
                    let local = interpolate(|p| p.local).map(|v| v / denom);
                    let camera = [
                        0.0,
                        390.0 - 78.0 * view.crop,
                        view.distance.clamp(1200.0, 4200.0),
                    ];
                    let eye = unit(std::array::from_fn(|i| camera[i] - world[i]));
                    let mut normal = unit(interpolate(|p| p.normal));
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
                        .filter(|_| part_index == 1)
                        .map_or(local[1], |guide| {
                            [a, b, c]
                                .into_iter()
                                .enumerate()
                                .map(|(k, index)| {
                                    weights[k]
                                        * tri[k].inverse_w
                                        * (guide.rest_y
                                            + (index as usize / guide.skin_columns) as f32
                                                * guide.step_y)
                                })
                                .sum::<f32>()
                                / denom
                        });
                    tile.materials[i] = material;
                    let rgb = shade(
                        Surface {
                            kind: material,
                            part: part_index,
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
                    tile.rgba[i * 4..i * 4 + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
                }
            }
        }
    }
    Ok(tile)
}

#[test]
fn closer_triangle_wins_independently_of_order() {
    fn triangle(z: f32, material: u8) -> Part {
        Part {
            vertices: [[100.0, 300.0, z], [300.0, 300.0, z], [200.0, 500.0, z]]
                .map(|position| Vertex {
                    position,
                    normal: [0.0, 0.0, 1.0],
                    material,
                })
                .to_vec(),
            indices: vec![0, 1, 2],
            flexibility: Vec::new(),
        }
    }
    let pigments = [[130, 140, 150]; material_ids::COUNT];
    let a = render(
        &[triangle(100.0, 1), triangle(0.0, 2)],
        64,
        View::default(),
        &pigments,
    )
    .unwrap();
    let b = render(
        &[triangle(0.0, 2), triangle(100.0, 1)],
        64,
        View::default(),
        &pigments,
    )
    .unwrap();
    assert_eq!(a.materials, b.materials);
    assert_eq!(a.materials[32 * 64 + 32], 1);
    assert_eq!(a.rgba[3], 0);
    assert!((a.depth[32 * 64 + 32] - 100.0).abs() < 0.001);
}

#[test]
fn hair_swing_moves_tips_and_bends_collar_without_moving_roots() {
    let v = |y| Vertex {
        position: [216.0, y, 14.0],
        normal: [0.0, 0.0, 1.0],
        material: 14,
    };
    let static_view = View::default();
    let swing = View {
        hair_swing: [0.08, -0.047],
        ..static_view
    };
    assert_eq!(
        transform(&v(315.0), false, 0.0, swing),
        transform(&v(315.0), false, 0.0, static_view)
    );
    let (moved, normal) = transform(&v(430.0), false, 1.0, swing);
    assert_ne!(moved, transform(&v(430.0), false, 1.0, static_view).0);
    assert_ne!(normal, [0.0, 0.0, 1.0]);
    let (collar, _) = transform(&v(535.0), false, 1.0, static_view);
    assert!(collar[1] <= 511.0 && collar[0] > 16.0);
}

#[test]
fn mouth_opening_reveals_geometry_only_when_lips_separate() {
    fn part(z: f32, material: u8) -> Part {
        Part {
            vertices: [[100.0, 300.0, z], [300.0, 300.0, z], [200.0, 500.0, z]]
                .map(|position| Vertex {
                    position,
                    normal: [0.0, 0.0, 1.0],
                    material,
                })
                .to_vec(),
            indices: vec![0, 1, 2],
            flexibility: Vec::new(),
        }
    }
    let body = Part {
        vertices: vec![],
        indices: vec![],
        flexibility: vec![],
    };
    let mut record = Geometry {
        parts: vec![body, part(110.0, 0), part(80.0, 11)],
        appearance: None,
        aperture: Some(Aperture {
            half_width: 45.0,
            edges: vec![[350.0, 430.0]; 49],
        }),
    };
    let pigments = [[130, 140, 150]; material_ids::COUNT];
    let open = render_record(&record, 64, View::default(), &pigments).unwrap();
    assert_eq!(open.materials[32 * 64 + 32], 11);
    record.aperture.as_mut().unwrap().edges.fill([390.0, 390.0]);
    let closed = render_record(&record, 64, View::default(), &pigments).unwrap();
    assert_eq!(closed.materials[32 * 64 + 32], 0);
    assert!(closed.depth[32 * 64 + 32] > open.depth[32 * 64 + 32]);
}

#[test]
fn shadow_depth_hides_a_receiver_behind_the_caster() {
    let light = LightSpace::new([0.0, 0.0, 1.0]);
    let map = Tile {
        size: 16,
        rgba: Vec::new(),
        materials: Vec::new(),
        depth: vec![100.0; 256],
    };
    assert_eq!(light.visibility(&map, [0.0, 400.0, 50.0], 1.0), 0.0);
    assert_eq!(light.visibility(&map, [0.0, 400.0, 100.0], 1.0), 1.0);
    assert_eq!(light.visibility(&map, [700.0, 400.0, 50.0], 1.0), 1.0);
}
