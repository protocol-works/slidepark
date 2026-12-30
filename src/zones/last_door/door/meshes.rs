//! Meshes of the last door and its side table: raised-panel leaf, frame with architrave and cornice,
//! mortised brass hinges and lock hardware, turned-leg side table with drawer bead, and wet cuffs.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::{DOOR, FLOOR, OPENING, TABLE};
use super::{DEEP, JAMB, LEAF, TOP};
use crate::interact::kit::Parts;

/// Where the knobs are, in the middle of the leaf.
const KNOB: Vec3 = Vec3::new(OPENING.x - 0.063, 0.98, 0.0);

/// The four panels of the leaf: their middles and half sizes, from the hinge and the sill.
fn panels() -> [(Vec2, Vec2); 4] {
    let (wide, high) = (OPENING.x, OPENING.y);
    let half = (wide - 0.115 * 3.0) * 0.25;
    let (left, right) = (0.115 + half, wide - 0.115 - half);
    let (low, tall) = (0.21, 0.83);
    let upper = low + tall + 0.16;
    let rest = high - 0.12 - upper;
    [
        (
            Vec2::new(left, low + tall * 0.5),
            Vec2::new(half, tall * 0.5),
        ),
        (
            Vec2::new(right, low + tall * 0.5),
            Vec2::new(half, tall * 0.5),
        ),
        (
            Vec2::new(left, upper + rest * 0.5),
            Vec2::new(half, rest * 0.5),
        ),
        (
            Vec2::new(right, upper + rest * 0.5),
            Vec2::new(half, rest * 0.5),
        ),
    ]
}

/// Lays the paint over all of `mesh` at once, so that no two of its boards are alike.
pub(in crate::zones::last_door) fn painted(mut mesh: MeshData) -> MeshData {
    for vertex in &mut mesh.vertices {
        let [x, y, z] = vertex.pos;
        vertex.uv = [x + z, y];
    }
    mesh
}

/// The leaf, hinged at the origin and closed towards +X.
pub(in crate::zones::last_door) fn leaf() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let (wide, high) = (OPENING.x - 0.006, OPENING.y - 0.006);
    let mut bar = |x: (f32, f32), y: (f32, f32)| {
        let size = Vec3::new(x.1 - x.0, y.1 - y.0, LEAF);
        let at = Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, 0.0);
        // Where two of them meet there is a joint, and no groove.
        parts.block(size, 0.0015, at, still);
    };
    bar((0.0, 0.115), (0.006, high));
    bar((wide - 0.115, wide), (0.006, high));
    bar((0.115, wide - 0.115), (0.006, 0.21));
    bar((0.115, wide - 0.115), (1.04, 1.20));
    bar((0.115, wide - 0.115), (high - 0.12, high));
    let middle = wide * 0.5;
    bar((middle - 0.0575, middle + 0.0575), (0.21, 1.04));
    bar((middle - 0.0575, middle + 0.0575), (1.20, high - 0.12));
    for (at, half) in panels() {
        // A thin field with a raised one on it, and a bead all round.
        let place = at.extend(0.0);
        let field = Vec3::new(half.x * 2.0 + 0.01, half.y * 2.0 + 0.01, 0.014);
        parts.block(field, 0.001, place, still);
        parts.add(&raised(half - 0.035), Mat4::from_translation(place));
        for side in [-1.0_f32, 1.0] {
            for face in [-1.0_f32, 1.0] {
                // A step back from the face of the leaf, which is a line one can see, and not a hair.
                let z = face * 0.008;
                let up = Vec3::new(0.016, half.y * 2.0, 0.018);
                let on = place + Vec3::new(side * (half.x - 0.006), 0.0, z);
                parts.block(up, 0.006, on, still);
                let along = Vec3::new(half.x * 2.0, 0.016, 0.018);
                let on = place + Vec3::new(0.0, side * (half.y - 0.006), z);
                parts.block(along, 0.006, on, still);
            }
        }
    }
    parts.mesh()
}

/// A field of twice `half`, raised to either side: flat, with a slope all round that is wide enough to be seen from
/// across a room.
fn raised(half: Vec2) -> MeshData {
    const SLOPE: f32 = 0.025;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let corners = [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for face in [-1.0_f32, 1.0] {
        let low = corners.map(|(x, y)| Vec3::new(x * half.x, y * half.y, face * 0.005));
        let top = half - SLOPE;
        let high = corners.map(|(x, y)| Vec3::new(x * top.x, y * top.y, face * 0.014));
        let mut quad = |q: [Vec3; 4]| {
            let normal = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Z) * face;
            let base = mesh.vertices.len() as u16;
            for at in q {
                (mesh.vertices).push(Vertex::new(at.to_array(), normal.to_array(), [0.0; 2]));
            }
            // From behind it is wound the other way round.
            let order = if face > 0.0 {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            mesh.indices.extend(order.map(|k| base + k));
        };
        quad(high);
        for k in 0..4 {
            let next = (k + 1) % 4;
            quad([low[k], low[next], high[next], high[k]]);
        }
    }
    mesh
}

/// The knobs, with a rose under each.
pub(in crate::zones::last_door) fn knobs() -> MeshData {
    let mut parts = Parts::new();
    for face in [-1.0_f32, 1.0] {
        let out = Quat::from_rotation_x(face * PI * 0.5);
        let from = KNOB + Vec3::Z * face * LEAF * 0.5;
        let foot = [
            (0.0, 0.0),
            (0.026, 0.0),
            (0.024, 0.005),
            (0.011, 0.008),
            (0.009, 0.026),
        ];
        let bulb = (3..=16).map(|k| {
            let round = k as f32 / 16.0 * PI;
            (0.0275 * round.sin(), 0.048 - 0.021 * round.cos())
        });
        let line: Vec<(f32, f32)> = foot.into_iter().chain(bulb).collect();
        parts.turned(&line, 28, from, out);
    }
    parts.mesh()
}

/// The rest of its brass: keyhole escutcheons, mortise lock faceplate and latch bolt, and three mortised butt hinges.
pub(in crate::zones::last_door) fn hinges() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let wide = OPENING.x - 0.006;
    for face in [-1.0_f32, 1.0] {
        let from = KNOB + Vec3::Z * face * LEAF * 0.5;
        let plate = from - Vec3::Y * 0.11;
        // Bevelled keyhole escutcheon plate with raised rim.
        parts.block(Vec3::new(0.024, 0.056, 0.004), 0.0015, plate, still);
        parts.block(
            Vec3::new(0.016, 0.046, 0.005),
            0.001,
            plate + Vec3::Z * face * 0.0006,
            still,
        );
    }
    // Mortise lock faceplate and bevelled latch bolt on the lock stile edge.
    let lock_y = KNOB.y - 0.035;
    parts.block(
        Vec3::new(0.003, 0.165, 0.022),
        0.001,
        Vec3::new(wide + 0.0008, lock_y, 0.0),
        still,
    );
    // Latch bolt protruding cleanly from the faceplate.
    parts.block(
        Vec3::new(0.012, 0.020, 0.011),
        0.002,
        Vec3::new(wide + 0.005, KNOB.y, 0.0),
        still,
    );
    // Deadbolt below the latch.
    parts.block(
        Vec3::new(0.005, 0.024, 0.010),
        0.001,
        Vec3::new(wide + 0.002, KNOB.y - 0.075, 0.0),
        still,
    );
    // Three mortised butt hinges: knuckle barrel, finial tips, and mortised leaf plate on the hinge stile.
    for y in [0.24, 1.0, 1.8] {
        let on = Vec3::new(-0.006, y, LEAF * 0.5 + 0.004);
        parts.rod(on - Vec3::Y * 0.05, on + Vec3::Y * 0.05, 0.0075, 12);
        for end in [-1.0, 1.0] {
            parts.egg(
                Vec3::new(0.008, 0.007, 0.008),
                on + Vec3::Y * end * 0.053,
                still,
            );
        }
        // Mortised hinge leaf flush on the hinge edge of the door.
        parts.block(
            Vec3::new(0.003, 0.098, LEAF - 0.006),
            0.0008,
            Vec3::new(-0.0008, y, 0.0),
            still,
        );
    }
    parts.mesh()
}

/// The frame: two posts, a head with a small cornice, and a worn sill in the water.
pub(in crate::zones::last_door) fn frame() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let (half, high) = (OPENING.x * 0.5, OPENING.y);
    for side in [-1.0_f32, 1.0] {
        let x = side * (half + JAMB * 0.5);
        let size = Vec3::new(JAMB, high + 0.25, DEEP);
        parts.block(size, 0.004, Vec3::new(x, high * 0.5 - 0.125, 0.0), still);
        for face in [-1.0_f32, 1.0] {
            // The architrave, and the plinth it stands on.
            // They sit deep in the post, or the round of their backs would show beside it.
            let z = face * (DEEP * 0.5 + 0.001);
            let at = Vec3::new(side * (half + JAMB * 0.62), high * 0.5, z);
            parts.block(Vec3::new(0.075, high + 0.1, 0.030), 0.012, at, still);
            let foot = Vec3::new(side * (half + JAMB * 0.6), 0.05, z + face * 0.005);
            parts.block(Vec3::new(0.09, 0.34, 0.040), 0.004, foot, still);
        }
        // What the leaf shuts against; on the side of the hinges there is no light through the crack.
        let deep = if side < 0.0 { 0.062 } else { 0.03 };
        let stop = Vec3::new(side * (half - 0.006), high * 0.5, deep * 0.5 - 0.027);
        parts.block(Vec3::new(0.012, high, deep), 0.002, stop, still);
    }
    let across = OPENING.x + JAMB * 2.0;
    let head = Vec3::Y * (high + JAMB * 0.5);
    parts.block(Vec3::new(across, JAMB, DEEP), 0.004, head, still);
    for (wide, tall, deep, y, round) in [
        (across + 0.012, 0.085, DEEP + 0.032, JAMB * 0.55, 0.012),
        (across + 0.034, 0.016, DEEP + 0.056, JAMB * 1.02, 0.005),
    ] {
        let at = Vec3::Y * (high + y);
        parts.block(Vec3::new(wide, tall, deep), round, at, still);
    }
    parts.mesh()
}

/// The soaked lower cuffs of the door posts and table legs, hugging the plinth profile cleanly without overhang.
pub(super) fn wet_cuffs() -> [MeshData; 2] {
    let still = Quat::IDENTITY;
    let half = OPENING.x * 0.5;
    let mut parts = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = side * (half + JAMB * 0.5);
        parts.block(
            Vec3::new(JAMB + 0.005, 0.13, DEEP + 0.005),
            0.003,
            Vec3::new(x, -0.03, 0.0),
            still,
        );
        for face in [-1.0_f32, 1.0] {
            let z = face * (DEEP * 0.5 + 0.006);
            let foot = Vec3::new(side * (half + JAMB * 0.6), -0.03, z);
            parts.block(Vec3::new(0.094, 0.13, 0.044), 0.003, foot, still);
        }
    }
    let mut legs = Parts::new();
    for (x, z) in [(1.0_f32, 1.0_f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let out = Vec3::new(x * (TOP.x * 0.5 - 0.05), 0.0, z * (TOP.z * 0.5 - 0.05));
        let at = (TABLE + out).with_y(DOOR.y);
        legs.rod(at - Vec3::Y * 0.12, at + Vec3::Y * 0.025, 0.0232, 16);
    }
    [parts.mesh(), legs.mesh()]
}

/// The table: a top with beaded under-lip, an apron with a front drawer panel, and four turned legs.
pub(super) fn table() -> MeshData {
    let mut parts = Parts::new();
    let still = Quat::IDENTITY;
    let top = -TOP.y * 0.5;
    parts.block(TOP, 0.008, Vec3::Y * top, still);
    // Subtle beaded moulding step under the tabletop edge.
    parts.block(
        Vec3::new(TOP.x - 0.03, 0.012, TOP.z - 0.03),
        0.004,
        Vec3::Y * (-TOP.y - 0.005),
        still,
    );
    let apron = -TOP.y - 0.045;
    for (x, z) in [(1.0_f32, 0.0_f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let size = if x == 0.0 {
            Vec3::new(TOP.x - 0.12, 0.09, 0.018)
        } else {
            Vec3::new(0.018, 0.09, TOP.z - 0.12)
        };
        let at = Vec3::new(x * (TOP.x * 0.5 - 0.05), apron, z * (TOP.z * 0.5 - 0.05));
        parts.block(size, 0.002, at, still);
    }
    // Raised drawer front panel on the +Z apron facing the player, with a tiny turned wooden pull knob.
    let front_z = TOP.z * 0.5 - 0.040;
    parts.block(
        Vec3::new(TOP.x - 0.22, 0.064, 0.006),
        0.002,
        Vec3::new(0.0, apron, front_z),
        still,
    );
    let pull = [
        (0.0, 0.0),
        (0.007, 0.0),
        (0.005, 0.008),
        (0.011, 0.014),
        (0.011, 0.020),
        (0.006, 0.024),
        (0.0, 0.025),
    ];
    parts.turned(
        &pull,
        14,
        Vec3::new(0.0, apron, front_z + 0.003),
        Quat::from_rotation_x(PI * 0.5),
    );
    let tall = TABLE.y - FLOOR + 0.03;
    for (x, z) in [(1.0_f32, 1.0_f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let at = Vec3::new(x * (TOP.x * 0.5 - 0.05), 0.0, z * (TOP.z * 0.5 - 0.05));
        parts.block(
            Vec3::new(0.046, 0.13, 0.046),
            0.003,
            at + Vec3::Y * (-TOP.y - 0.065),
            still,
        );
        let long = tall - TOP.y - 0.13;
        let turned = [
            (0.0, 0.0),
            (0.011, 0.0),
            (0.017, 0.03),
            (0.013, 0.07),
            (0.02, 0.10),
            (0.0225, 0.36),
            (0.021, 0.76),
            (0.014, 0.84),
            (0.022, 0.89),
            (0.015, 0.94),
            (0.023, 1.0),
            (0.0, 1.0),
        ]
        .map(|(r, y)| (r, if y < 0.2 { y } else { y * long }));
        parts.turned(&turned, 20, at - Vec3::Y * tall, still);
    }
    parts.mesh()
}

/// The place the goggles have kept clean: their shell and the two eyecups behind it, seen from above. Its rim lies under
/// the dust, or it would be cut out.
pub(super) fn patch() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut fan = |middle: Vec2, rim: &dyn Fn(f32) -> Vec2| {
        const SIDES: u16 = 40;
        let first = mesh.vertices.len() as u16;
        let around = (0..SIDES).map(|k| middle + rim(f32::from(k) / f32::from(SIDES) * TAU));
        for at in std::iter::once(middle).chain(around) {
            // The grain of the table goes on in it.
            let uv = (Vec2::from_angle(-0.3).rotate(at) + Vec2::new(TOP.x, TOP.z) * 0.5).to_array();
            (mesh.vertices).push(Vertex::new([at.x, 0.0, at.y], [0.0, 1.0, 0.0], uv));
        }
        for k in 0..SIDES {
            let (a, b) = (first + 1 + k, first + 1 + (k + 1) % SIDES);
            mesh.indices.extend([first, b, a]);
        }
    };
    let corner = |angle: f32| {
        let way = Vec2::from_angle(angle);
        // Nearly a box, with round corners.
        let far = ((way.x / 0.124).abs().powi(8) + (way.y / 0.062).abs().powi(8)).powf(-0.125);
        way * far
    };
    fan(Vec2::ZERO, &corner);
    for side in [-1.0, 1.0] {
        fan(Vec2::new(side * 0.034, -0.052), &|angle| {
            Vec2::from_angle(angle) * 0.047
        });
    }
    mesh
}
