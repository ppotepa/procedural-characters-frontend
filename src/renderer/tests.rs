//! The rasterizer, the transforms and the shadow map.
use super::projection::transform;
use super::*;
use crate::geometry::Vertex;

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
