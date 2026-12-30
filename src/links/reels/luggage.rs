//! What somebody left on the trolley: a suitcase with the labels of where it has been, flat on the
//! boards at the front and strapped to them, and the trolley's own number on a plate of brass.

use relic::prelude::*;

use super::look;
use super::trolley::{DECK, FRONT};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult};

/// Length along the trolley, height and width of the suitcase, and where its middle is.
const CASE: Vec3 = Vec3::new(0.44, 0.165, 0.66);
const AT: f32 = FRONT - 0.36;
/// Where the straps go round it, to either side.
const STRAPS: f32 = 0.205;
/// The part of the picture that is the lid, and the one that is the plate.
const LID: [f32; 4] = [0.0, 0.0, 1.0, 0.75];
const PLATE: [f32; 4] = [0.0, 0.7542, 0.4766, 1.0];

/// Puts all of it on the trolley's `node`.
pub(super) fn load(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    stuff: &Stuff,
    node: Group,
) -> BuildResult<()> {
    let picture = look::picture(scene, ctx, "reel_luggage.jpg", TexKind::Color)?;
    let printed = |rough: f32, metal: f32| plain(0xffffff, rough, metal).with_albedo_map(picture);
    for (parts, material, name) in [
        (body(), stuff.matt(0x6d432a), "trolley-case"),
        (lid(), printed(0.96, 0.0), "trolley-labels"),
        (straps(), stuff.matt(0x3a2418), "trolley-straps"),
        (brass(), stuff.metal(0xc6a25e, 0.24), "trolley-brass"),
        (plate(), printed(0.5, 0.15), "trolley-plate"),
    ] {
        scene.add_mesh_to(
            node,
            Mesh::new(Geometry::custom(parts.mesh()), material)
                .with_name(name)
                .with_cast_shadow(false),
        );
    }
    Ok(())
}

/// A point of the suitcase, from the middle of its bottom.
fn on(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(AT + x, DECK + 0.002 + y, z)
}

fn body() -> Parts {
    let turn = Quat::IDENTITY;
    let mut parts = Parts::new();
    parts.block(CASE, 0.028, on(0.0, CASE.y * 0.5, 0.0), turn);
    // The edge where the lid shuts, piped all round.
    parts.block(
        Vec3::new(CASE.x + 0.008, 0.012, CASE.z + 0.008),
        0.005,
        on(0.0, CASE.y * 0.66, 0.0),
        turn,
    );
    // The corners are capped with thicker leather.
    for (x, z) in [(-1.0_f32, -1.0_f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        for y in [0.035, CASE.y - 0.035] {
            parts.block(
                Vec3::new(0.075, 0.078, 0.075),
                0.027,
                on(x * (CASE.x * 0.5 - 0.0345), y, z * (CASE.z * 0.5 - 0.0345)),
                turn,
            );
        }
    }
    // The grip, on the side that looks back at the rider.
    let back = -CASE.x * 0.5;
    let high = CASE.y * 0.42;
    parts.bent(
        &[
            on(back - 0.004, high, -0.085),
            on(back - 0.034, high + 0.006, -0.066),
            on(back - 0.040, high + 0.008, 0.0),
            on(back - 0.034, high + 0.006, 0.066),
            on(back - 0.004, high, 0.085),
        ],
        0.0105,
        10,
    );
    parts
}

/// The top of it, a little domed, as the rider reads it.
fn lid() -> Parts {
    let mut parts = Parts::new();
    let (long, wide) = (CASE.x - 0.05, CASE.z - 0.05);
    parts.sheet(16, 12, |u, v| {
        let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        let dome = 0.004 * (1.0 - a.powi(4)) * (1.0 - b.powi(4));
        let uv = [
            LID[0] + (LID[2] - LID[0]) * u,
            LID[3] + (LID[1] - LID[3]) * v,
        ];
        (
            on(b * long * 0.5, CASE.y + 0.0006 + dome, a * wide * 0.5),
            uv,
        )
    });
    parts
}

/// Two belts over the lid and down through the boards.
fn straps() -> Parts {
    let mut parts = Parts::new();
    let (half, top) = (CASE.x * 0.5, CASE.y);
    for side in [-1.0_f32, 1.0] {
        let z = side * STRAPS;
        let way = [
            on(-half - 0.030, -0.004, z),
            on(-half - 0.007, 0.030, z),
            on(-half - 0.006, top - 0.024, z),
            on(-half + 0.022, top + 0.007, z),
            on(0.0, top + 0.009, z),
            on(half - 0.022, top + 0.007, z),
            on(half + 0.006, top - 0.024, z),
            on(half + 0.007, 0.030, z),
            on(half + 0.030, -0.004, z),
        ];
        parts.strap(&way, Vec3::Z, 0.032, 0.005);
        // The end of it, past the buckle.
        let tail = [
            on(-half + 0.095, top + 0.014, z),
            on(-half + 0.150, top + 0.017, z),
            on(-half + 0.205, top + 0.013, z),
        ];
        parts.strap(&tail, Vec3::Z, 0.026, 0.004);
    }
    parts
}

fn brass() -> Parts {
    let mut parts = Parts::new();
    let turn = Quat::IDENTITY;
    let half = CASE.x * 0.5;
    let top = CASE.y + 0.013;
    for side in [-1.0_f32, 1.0] {
        // The buckles.
        let (x, z) = (-half + 0.085, side * STRAPS);
        for dx in [-0.016, 0.016] {
            parts.rod(
                on(x + dx, top, z - 0.024),
                on(x + dx, top, z + 0.024),
                0.0032,
                8,
            );
        }
        for dz in [-0.024, 0.024] {
            parts.rod(
                on(x - 0.016, top, z + dz),
                on(x + 0.016, top, z + dz),
                0.0032,
                8,
            );
        }
        parts.rod(
            on(x - 0.016, top + 0.003, z),
            on(x + 0.019, top, z),
            0.0024,
            6,
        );
        // The locks, keyhole hasps, and what holds the grip.
        parts.block(
            Vec3::new(0.010, 0.038, 0.056),
            0.003,
            on(-half - 0.004, CASE.y * 0.64, side * 0.135),
            turn,
        );
        parts.block(
            Vec3::new(0.012, 0.018, 0.022),
            0.002,
            on(-half - 0.007, CASE.y * 0.66, side * 0.135),
            turn,
        );
        parts.egg(
            Vec3::new(0.011, 0.014, 0.014),
            on(-half - 0.004, CASE.y * 0.42, side * 0.085),
            turn,
        );
        // Brass rivets studding the leather corner caps.
        for x_end in [-1.0_f32, 1.0] {
            for dy in [0.028, CASE.y - 0.028] {
                parts.egg(
                    Vec3::new(0.006, 0.006, 0.006),
                    on(
                        x_end * (half + 0.002),
                        dy,
                        side * (CASE.z * 0.5 - 0.025),
                    ),
                    turn,
                );
            }
        }
        // The hooks the plate hangs by.
        parts.ring(
            Vec3::new(HANGS.0, HANGS.1 + 0.043, side * 0.062),
            Vec3::Z,
            0.0165,
            0.0026,
        );
    }
    parts
}

/// Where the middle of the plate is, along and up: under the bar.
const HANGS: (f32, f32) = (FRONT - 0.052, DECK + 0.304);

/// A plate of brass under the bar, with its number.
fn plate() -> Parts {
    let mut parts = Parts::new();
    let (wide, high) = (0.19, 0.0835);
    let at = Vec3::new(HANGS.0, HANGS.1, 0.0);
    let lean = Quat::from_rotation_z(0.10);
    parts.card(
        at + lean * Vec3::X * -0.0032,
        Vec3::Z * wide,
        lean * Vec3::Y * high,
        PLATE,
    );
    // Its edges and its back show nothing but brass: the blank strip of the picture's border.
    let mut back = Parts::new();
    back.block(Vec3::new(0.005, high, wide), 0.001, at, lean);
    let mut mesh = back.mesh();
    for v in &mut mesh.vertices {
        v.uv = [
            (PLATE[0] + PLATE[2]) * 0.5,
            PLATE[1] + (PLATE[3] - PLATE[1]) * 0.05,
        ];
    }
    parts.add(&mesh, Mat4::IDENTITY);
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is low, and its number hangs clear of it.
    #[test]
    fn it_all_stays_below_the_handle() {
        let (mut top, mut low) = (f32::MIN, f32::MAX);
        for v in body()
            .mesh()
            .vertices
            .iter()
            .chain(&straps().mesh().vertices)
        {
            top = top.max(v.pos[1]);
        }
        for v in &plate().mesh().vertices {
            low = low.min(v.pos[1]);
        }
        assert!(top < DECK + 0.20 && low > top + 0.03, "{top} {low}");
    }
}
