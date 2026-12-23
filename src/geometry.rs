//! Portable portrait geometry produced by the WebGL mesh builder.
use crate::material_ids;
use crate::sculpt::Painted;
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub material: u8,
}

#[derive(Debug)]
pub struct Part {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub flexibility: Vec<f32>,
}

fn word(bytes: &mut &[u8]) -> Result<[u8; 4], &'static str> {
    let (word, rest) = bytes.split_first_chunk().ok_or("truncated geometry")?;
    *bytes = rest;
    Ok(*word)
}
fn integer(bytes: &mut &[u8]) -> Result<u32, &'static str> {
    Ok(u32::from_le_bytes(word(bytes)?))
}
fn scalar(bytes: &mut &[u8]) -> Result<f32, &'static str> {
    let value = f32::from_le_bytes(word(bytes)?);
    if value.is_finite() {
        Ok(value)
    } else {
        Err("nonfinite geometry value")
    }
}
fn vector(bytes: &mut &[u8]) -> Result<[f32; 3], &'static str> {
    Ok([scalar(bytes)?, scalar(bytes)?, scalar(bytes)?])
}

/// The number of pigments a record holds.
const RECORDED: usize = material_ids::NOSTRIL as usize + 1;

pub struct Aperture {
    pub half_width: f32,
    pub edges: Vec<[f32; 2]>,
}

#[derive(Clone, Copy)]
pub struct EyeGuide {
    pub offset: [f32; 2],
    pub width: f32,
    pub opening: [[f32; 2]; 17],
}

#[derive(Clone, Copy)]
pub struct BeardGuide {
    pub style: u32,
    pub skin_columns: usize,
    pub rest_y: f32,
    pub step_y: f32,
    pub half_width: f32,
    pub lips: [[f32; 2]; 49],
}

pub struct Appearance {
    pub pigments: [[u8; 3]; material_ids::COUNT],
    pub outfit: u8,
    pub hat: u8,
    pub clay: bool,
    pub freckles: bool,
    pub eyes: [[f32; 2]; 2],
    pub nose: [f32; 4],
    pub seed: f32,
    pub eye_guides: Option<[EyeGuide; 2]>,
    pub beard: Option<BeardGuide>,
    /// Not in the byte format: a decoded record has none of it.
    pub painted: Painted,
}

pub struct Geometry {
    pub parts: Vec<Part>,
    pub aperture: Option<Aperture>,
    pub appearance: Option<Appearance>,
}

/// Decode body, skin, facial details, hair, and accessories, in that order.
pub fn decode_geometry(bytes: &[u8]) -> Result<Vec<Part>, &'static str> {
    Ok(decode_record(bytes)?.parts)
}

pub fn decode_record(mut bytes: &[u8]) -> Result<Geometry, &'static str> {
    if word(&mut bytes)? != *b"PCGE" {
        return Err("unsupported geometry format");
    }
    let [version, 0, 5, 0] = word(&mut bytes)? else {
        return Err("unsupported geometry format");
    };
    if !(1..=5).contains(&version) {
        return Err("unsupported geometry format");
    }
    let mut parts = Vec::with_capacity(5);
    for part in 0..5 {
        let vertices = integer(&mut bytes)? as usize;
        let indices = integer(&mut bytes)? as usize;
        let flexibility = integer(&mut bytes)? as usize;
        if !indices.is_multiple_of(3) || flexibility != if part == 3 { vertices } else { 0 } {
            return Err("invalid mesh counts");
        }
        let length = vertices
            .checked_mul(28)
            .and_then(|n| n.checked_add(indices.checked_mul(4)?))
            .and_then(|n| n.checked_add(flexibility.checked_mul(4)?))
            .ok_or("invalid mesh size")?;
        if length > bytes.len() {
            return Err("truncated mesh");
        }
        let mut mesh = Part {
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(indices),
            flexibility: Vec::with_capacity(flexibility),
        };
        for _ in 0..vertices {
            let position = vector(&mut bytes)?;
            let normal = vector(&mut bytes)?;
            let material = scalar(&mut bytes)?;
            if !(0.0..material_ids::COUNT as f32).contains(&material) || material.fract() != 0.0 {
                return Err("invalid material");
            }
            mesh.vertices.push(Vertex {
                position,
                normal,
                material: material as u8,
            });
        }
        for _ in 0..indices {
            let index = integer(&mut bytes)?;
            if index as usize >= vertices {
                return Err("invalid vertex index");
            }
            mesh.indices.push(index);
        }
        for _ in 0..flexibility {
            mesh.flexibility.push(scalar(&mut bytes)?);
        }
        parts.push(mesh);
    }
    let aperture = if version >= 2 {
        let half_width = scalar(&mut bytes)?;
        let count = integer(&mut bytes)? as usize;
        if count != 49 || half_width <= 0.0 {
            return Err("invalid aperture");
        }
        let mut edges = Vec::with_capacity(count);
        for _ in 0..count {
            edges.push([scalar(&mut bytes)?, scalar(&mut bytes)?]);
        }
        Some(Aperture { half_width, edges })
    } else {
        None
    };
    let appearance = if version >= 3 {
        // The format has the materials up to the nostril; no record holds cloth of a later one.
        let (colors, rest) = bytes
            .split_first_chunk::<{ 3 * RECORDED }>()
            .ok_or("truncated pigments")?;
        bytes = rest;
        let pigments = std::array::from_fn(|i| {
            colors
                .get(3 * i..3 * i + 3)
                .map_or([0; 3], |c| [c[0], c[1], c[2]])
        });
        let [outfit, hat, clay, freckles] = word(&mut bytes)?;
        if outfit > 3 || hat > 4 || clay > 1 || freckles > 1 {
            return Err("invalid appearance flags");
        }
        let eyes = [
            [scalar(&mut bytes)?, scalar(&mut bytes)?],
            [scalar(&mut bytes)?, scalar(&mut bytes)?],
        ];
        let nose = [
            scalar(&mut bytes)?,
            scalar(&mut bytes)?,
            scalar(&mut bytes)?,
            scalar(&mut bytes)?,
        ];
        let seed = scalar(&mut bytes)?;
        let eye_guides = if version >= 4 {
            fn eye(bytes: &mut &[u8]) -> Result<EyeGuide, &'static str> {
                let offset = [scalar(bytes)?, scalar(bytes)?];
                let width = scalar(bytes)?;
                if width <= 0.0 {
                    return Err("invalid eye width");
                }
                let mut opening = [[0.0; 2]; 17];
                for edges in &mut opening {
                    *edges = [scalar(bytes)?, scalar(bytes)?];
                }
                Ok(EyeGuide {
                    offset,
                    width,
                    opening,
                })
            }
            Some([eye(&mut bytes)?, eye(&mut bytes)?])
        } else {
            None
        };
        let beard = if version == 5 {
            let style = integer(&mut bytes)?;
            let skin_columns = integer(&mut bytes)? as usize;
            if style > 3 || skin_columns == 0 {
                return Err("invalid beard guide");
            }
            let rest_y = scalar(&mut bytes)?;
            let step_y = scalar(&mut bytes)?;
            let mut lips = [[0.0; 2]; 49];
            for edge in &mut lips {
                *edge = [scalar(&mut bytes)?, scalar(&mut bytes)?];
            }
            let half_width = aperture
                .as_ref()
                .ok_or("missing mouth aperture")?
                .half_width;
            (style != 0).then_some(BeardGuide {
                style,
                skin_columns,
                rest_y,
                step_y,
                half_width,
                lips,
            })
        } else {
            None
        };
        Some(Appearance {
            pigments,
            outfit,
            hat,
            clay: clay != 0,
            freckles: freckles != 0,
            eyes,
            nose,
            seed,
            eye_guides,
            beard,
            painted: Painted::default(),
        })
    } else {
        None
    };
    if !bytes.is_empty() {
        return Err("trailing geometry data");
    }
    Ok(Geometry {
        parts,
        aperture,
        appearance,
    })
}

#[test]
fn legacy_geometry_remains_readable_and_rejects_bad_indices() {
    fn record(index: u32) -> Vec<u8> {
        let mut bytes = b"PCGE".to_vec();
        bytes.extend([1, 0, 5, 0]);
        for part in 0..5 {
            let count = u32::from(part == 0);
            for n in [count, count * 3, 0] {
                bytes.extend(n.to_le_bytes());
            }
            if part == 0 {
                for n in [200.0_f32, 400.0, 100.0, 0.0, 0.0, 1.0, 0.0] {
                    bytes.extend(n.to_le_bytes());
                }
                for n in [0, 0, index] {
                    bytes.extend(n.to_le_bytes());
                }
            }
        }
        bytes
    }
    let bytes = record(0);
    let geometry = decode_record(&bytes).unwrap();
    assert!(geometry.aperture.is_none() && geometry.appearance.is_none());
    assert_eq!(geometry.parts[0].indices, [0, 0, 0]);
    assert!(decode_record(&record(1)).is_err());
    assert!(decode_record(&bytes[..bytes.len() - 1]).is_err());
}
