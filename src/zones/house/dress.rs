//! What makes a house of the cinema: whole rows of seats and a floor without a hole.

use relic::prelude::*;

use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{self, sheet};

use super::reel::canvas;

/// Half the width of the carpet in the aisle, and how wide the boards on either side of it are.
const AISLE: f32 = 0.75;
const PLANK: f32 = 0.136;

/// Builds the parts that are there only in the film.
pub fn build(
    scene: &mut Scene,
    boards: StandardMaterial,
    cloth: &cinema::seats::Cloth,
    taken: &[(u32, f32, u32)],
) -> Vec<NodeId> {
    let mut nodes = cinema::seats::whole(scene, taken, cloth);
    let white = StandardMaterial::from_hex(0x1c1c1b)
        .with_rim(0.0)
        .with_roughness(0.8);
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    nodes.push(canvas(0.0).spawn(scene, white, "new-screen", origin));
    // The same as on the stage, a little narrower.
    let deep = 8.0 * PLANK;
    let boards = boards
        .with_color_hex(0xa08468)
        .with_uv_scale(0.5, 1.0 / deep)
        .with_uv_offset(0.0, (1.0 - AISLE / deep).fract())
        .with_double_sided(true);
    // Boards under the seats, waxed, where there is bare concrete today.
    let mut floor = Parts::new();
    for side in [-1.0_f32, 1.0] {
        floor.add(
            &sheet(2, 24, |u, v| {
                let (x, z) = (side * (AISLE + 4.9 * u), -4.22 + 12.5 * v);
                let at = Vec3::new(x, cinema::floor_y(z) + 0.007, z);
                (at, [z, x])
            }),
            Mat4::IDENTITY,
        );
    }
    nodes.push(floor.spawn(scene, boards, "new-boards", origin));
    // The joints between them, which run down the house.
    let mut joints = Parts::new();
    for side in [-1.0_f32, 1.0] {
        for plank in 0..36_u8 {
            let x = side * (AISLE + PLANK * f32::from(plank));
            joints.sheet(1, 12, |u, v| {
                let z = -4.22 + 12.5 * v;
                (
                    Vec3::new(x + 0.005 * u, cinema::floor_y(z) + 0.0085, z),
                    [u, v],
                )
            });
        }
    }
    let gap = plain(0x140e0a, 0.9, 0.0).with_double_sided(true);
    nodes.push(joints.spawn(scene, gap, "new-boards-joints", origin));
    nodes
}
