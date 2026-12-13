//! The waterslide tube: translucent plastic sections in alternating colours, a steel hoop at
//! every joint, a film of running water along the bottom and a dark sleeve at each end where
//! the tube passes through a building's wall.
//!
//! [`add_tube`] sweeps the tube along a [`Rail`]. Every slide link uses it with its own curve
//! and [`TubeStyle`].

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::rail::Rail;

/// How a tube looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TubeStyle {
    /// Inner radius in metres.
    pub radius: f32,
    /// Length of one plastic section in metres; colours alternate per section.
    pub section_len: f32,
    /// The two plastic colours, sRGB.
    pub colors: [u32; 2],
    /// Vertices around the tube.
    pub radial_segments: u32,
    /// Length in metres of the opaque dark sleeve at each end. The zone swap is hidden here.
    pub sleeve: f32,
    /// How much light the plastic lets through, `0.0..=1.0`.
    pub translucency: f32,
    /// Whether a water film runs along the bottom.
    pub water: bool,
}

impl Default for TubeStyle {
    fn default() -> Self {
        Self {
            radius: 0.85,
            section_len: 2.4,
            colors: [0x3aa99c, 0xe07a5f],
            radial_segments: 28,
            sleeve: 6.0,
            translucency: 0.45,
            water: true,
        }
    }
}

/// The nodes [`add_tube`] created, for animation hooks.
#[derive(Clone, Debug, Default)]
pub struct TubeNodes {
    /// The water film meshes, start to end. Scroll their `uv_offset` to make the water run.
    pub water: Vec<NodeId>,
}

/// One length of tube wall between rail distances `from` and `to`.
fn wall_mesh(rail: &Rail, from: f32, to: f32, style: &TubeStyle) -> MeshData {
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 64);
    let radial = style.radial_segments.clamp(6, 96);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=rings {
        let s = from + (to - from) * (ring as f32 / rings as f32);
        let (center, (_, right, up)) = (rail.position(s), rail.frame(s));
        for k in 0..=radial {
            let a = k as f32 / radial as f32 * TAU;
            let out = right * a.cos() + up * a.sin();
            let p = center + out * style.radius;
            // UVs in metres: around the tube, then along it.
            let uv = [a * style.radius, s];
            mesh.vertices
                .push(Vertex::new(p.to_array(), out.to_array(), uv));
        }
    }
    let stride = (radial + 1) as u16;
    for ring in 0..rings as u16 {
        for k in 0..radial as u16 {
            let (a, b) = (ring * stride + k, ring * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// Flips every triangle if the first one faces against its vertex normal.
fn fix_winding(mesh: &mut MeshData) {
    let Some(first) = mesh.indices.first_chunk::<3>() else {
        return;
    };
    let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
    let n = Vec3::from(mesh.vertices[first[0] as usize].normal);
    if (p(first[1]) - p(first[0]))
        .cross(p(first[2]) - p(first[0]))
        .dot(n)
        < 0.0
    {
        for tri in mesh.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
}

/// A strip of water lying in the bottom of the tube between `from` and `to`.
fn water_mesh(rail: &Rail, from: f32, to: f32, style: &TubeStyle) -> MeshData {
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 200);
    let half_width = style.radius * 0.42;
    // The chord at this half-width sits this far below the axis; lift it a hair off the wall.
    let depth = (style.radius * style.radius - half_width * half_width).sqrt() - 0.012;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=rings {
        let s = from + (to - from) * (ring as f32 / rings as f32);
        let (center, (_, right, up)) = (rail.position(s), rail.frame(s));
        for side in [-1.0_f32, 1.0] {
            let p = center - up * depth + right * (side * half_width);
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                up.to_array(),
                [side * half_width, s],
            ));
        }
    }
    for ring in 0..rings as u16 {
        let (a, b, c, d) = (ring * 2, ring * 2 + 1, ring * 2 + 2, ring * 2 + 3);
        mesh.indices.extend([a, b, c, b, d, c]);
    }
    fix_winding(&mut mesh);
    mesh
}

/// Adds a tube swept along `rail` to `scene`.
///
/// The tube's wall is drawn from both sides, so the same meshes serve the ride inside and the
/// view from the hillside. The plastic does not cast shadow-map shadows: sunlight reaches the
/// inside the way it would through translucent fibreglass.
pub fn add_tube(scene: &mut Scene, rail: &Rail, style: &TubeStyle) -> TubeNodes {
    let length = rail.length();
    let plastic = |hex: u32| {
        StandardMaterial::from_hex(hex)
            .with_roughness(0.38)
            .with_transmission(style.translucency.clamp(0.0, 0.5), 1.45)
            .with_thickness(0.02)
            .with_clearcoat(0.5, 0.25)
            .with_double_sided(true)
    };
    let sleeve = StandardMaterial::from_hex(0x15171a)
        .with_roughness(0.85)
        .with_double_sided(true);
    let steel = StandardMaterial::from_hex(0x6d7377)
        .with_metallic(1.0)
        .with_roughness(0.45);

    let sections = (length / style.section_len.max(0.5)).ceil().max(1.0) as u32;
    let step = length / sections as f32;
    for i in 0..sections {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let mid = (from + to) * 0.5;
        let in_sleeve = mid < style.sleeve || mid > length - style.sleeve;
        let material = if in_sleeve {
            sleeve
        } else {
            plastic(style.colors[(i % 2) as usize])
        };
        scene.add(
            Mesh::new(Geometry::custom(wall_mesh(rail, from, to, style)), material)
                .with_name("tube-section")
                .with_cast_shadow(in_sleeve),
        );
        // A hoop at the joint this section starts at.
        let (tangent, _, _) = rail.frame(from);
        scene.add(
            Mesh::new(
                TorusGeometry::new(style.radius + 0.035, 0.045, 8, 32),
                steel,
            )
            .with_name("tube-hoop")
            .with_position(rail.position(from))
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, tangent)),
        );
    }

    // A black plug at each end, so the open tube never shows sky from inside the sleeve.
    let plug = StandardMaterial::from_hex(0x000000).with_roughness(1.0);
    for s in [0.0, length] {
        scene.add(
            Mesh::new(
                CylinderGeometry::new(style.radius + 0.05, style.radius + 0.05, 0.06, 28),
                plug,
            )
            .with_name("tube-plug")
            .with_position(rail.position(s))
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, rail.frame(s).0)),
        );
    }

    let mut nodes = TubeNodes::default();
    if style.water {
        let ripples = scene.add_texture(Texture2D::normal_wave(128, 3.0, 0.22));
        let water = StandardMaterial::from_hex(0xb8e6e0)
            .with_roughness(0.06)
            .with_normal_map(ripples)
            .with_uv_scale(1.4, 0.5)
            .transparent(0.32);
        // Chunks short enough for the 16-bit vertex index limit and for back-to-front sorting.
        let chunks = (length / 20.0).ceil().max(1.0) as u32;
        for i in 0..chunks {
            let (from, to) = (
                length * i as f32 / chunks as f32,
                length * (i + 1) as f32 / chunks as f32,
            );
            nodes.water.push(
                scene.add(
                    Mesh::new(Geometry::custom(water_mesh(rail, from, to, style)), water)
                        .with_name("tube-water")
                        .with_cast_shadow(false),
                ),
            );
        }
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tube_covers_its_rail_with_sections_hoops_and_water() {
        let curve = CatmullRomCurve::new(vec![
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(4.0, 8.0, -12.0),
            Vec3::new(0.0, 5.0, -24.0),
        ]);
        let rail = Rail::from_curve(&curve, 0.3);
        let mut scene = Scene::new();
        let style = TubeStyle::default();
        let nodes = add_tube(&mut scene, &rail, &style);
        let sections = (rail.length() / style.section_len).ceil() as usize;
        assert_eq!(scene.meshes().len(), sections * 2 + 2 + nodes.water.len());
        assert!(!nodes.water.is_empty());
        // Wall vertices sit one radius from the rail.
        let Geometry::Custom(wall) = &scene.meshes()[0].geometry else {
            panic!("the first mesh is a tube section");
        };
        let p = Vec3::from(wall.vertices[0].pos);
        assert!(((p - rail.position(0.0)).length() - style.radius).abs() < 1e-3);
    }
}
