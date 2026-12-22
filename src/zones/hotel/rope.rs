//! The rope of the hoist. While the piano weighs nothing it hangs about it in a loop and holds
//! nothing at all; near colour pulls it tight; and when it tears, its end goes up to the ceiling.

use relic::prelude::*;

use super::fall::{hermite, smooth};
use super::state::{Hotel, Piano};
use crate::interact::film::Year;
use crate::interact::kit::Parts;

/// The pieces it is drawn in.
const PIECES: usize = 44;
/// Where it is tied to a piano that hangs in the air by itself: the rim on the side of the hinges.
pub const RIM: Vec3 = Vec3::new(-0.735, 0.4, -0.05);
/// Where it is once the piano is in its sling: over the middle.
const SLING: Vec3 = Vec3::new(0.0, 1.05, 0.0);

/// Builds it: one piece of three strands a metre long, as often as it takes.
pub fn build(scene: &mut Scene, hemp: StandardMaterial) -> NodeId {
    let mut piece = Parts::new();
    for strand in 0..3_u8 {
        let line: Vec<Vec3> = (0..=6_u8)
            .map(|k| {
                let t = f32::from(k) / 6.0;
                let a = (t + f32::from(strand) / 3.0) * std::f32::consts::TAU;
                Vec3::new(a.cos() * 0.0095, t, a.sin() * 0.0095)
            })
            .collect();
        for pair in line.windows(2) {
            piece.rod(pair[0], pair[1], 0.0105, 5);
        }
    }
    let hidden = Mat4::from_scale(Vec3::splat(1e-4));
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(piece.mesh()), hemp, vec![hidden; PIECES])
            .with_name("piano-rope")
            .with_cast_shadow(false)
            .with_frustum_culled(false),
    )
}

/// Whether the piano is in its sling.
pub fn slung(hotel: &Hotel) -> bool {
    match hotel.piano {
        Piano::Returns { .. } | Piano::Roped { .. } => true,
        Piano::Falls { t, .. } => hotel.swings_at(t),
        _ => false,
    }
}

/// Puts it where `hotel` has it.
pub fn draw(scene: &mut Scene, node: NodeId, hotel: &Hotel) {
    let there = hotel.year == Year::Film && hotel.rope > 0.0;
    scene.set_visible(node, there);
    if !there {
        return;
    }
    let pose = hotel.piano_at;
    let own = if matches!(hotel.piano, Piano::Hangs) {
        RIM
    } else {
        SLING
    };
    let tied = pose.position + pose.rotation * own;
    let top = hotel.hoist;
    let down = tied - top;
    let end = top + down * smooth(hotel.rope);
    let far = end - top;
    // Loose, it runs down past where it is tied and comes up to it from below and outside.
    let loose = hotel.slack * hotel.rope;
    let sway = (hotel.time * 0.7).sin() * 0.25;
    let leaves = far * (1.0 - loose) + Vec3::NEG_Y * (far.length() * 1.05 * loose);
    let comes = far * (1.0 - loose) + Vec3::new(3.2 + sway, 8.0, -1.0 + sway) * loose;
    // What has just torn, or is still on its way down, whips.
    let wild = (hotel.rope * (1.0 - hotel.rope) * 4.0).clamp(0.0, 1.0);
    let point = |k: f32| {
        let at = hermite((top, leaves), (end, comes), k).0;
        let whip = (k * 9.0 - hotel.time * 13.0).sin() * 0.28 * wild * k * k;
        at + Vec3::new(whip, 0.0, whip * 0.6)
    };
    let Some(mesh) = scene.instanced_mesh_mut(node) else {
        return;
    };
    mesh.refit_matrices(|index, matrix| {
        // Closer together towards the end, where it bends.
        let share = |i: usize| {
            let k = i as f32 / PIECES as f32;
            k * (1.7 - 0.7 * k)
        };
        let (a, b) = (point(share(index)), point(share(index + 1)));
        let way = b - a;
        let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
        let long = Vec3::new(1.0, way.length() * 1.03, 1.0);
        *matrix = Mat4::from_scale_rotation_translation(long, turn, a);
    });
}
