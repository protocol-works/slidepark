//! What stands between the player and the slide: the boards over the dry river, and the netted
//! gate across the mouth that is closed until there is water.

use relic::prelude::*;

use super::kit::{self, Batch, sheet};
use super::shell::{BRIDGE_X, HALF, RIM, bank};
use super::{BACK_X, Set, WALL_Z, slides};
use crate::interact::kit::{Parts, find};
use crate::zone::Collider;

/// The boards across the channel: their top, how long and how wide they are together.
pub const DECK: f32 = RIM + 0.048 + 0.038;
pub const LONG: f32 = 4.1;
pub const WIDE: f32 = 0.93;

/// The middle of the boards and the way over them, from the front of the hall to the back.
pub fn crossing() -> (Vec3, Vec3) {
    let (middle, _, across) = bank(BRIDGE_X, 0.0);
    (middle, -across)
}

/// The gate's hinge, on the floor.
fn hinge() -> Vec3 {
    Vec3::new(BACK_X + 1.12, 0.0, -WALL_Z + slides::PROUD + 0.17)
}

/// The line the sign on the gate swings about, from the hinge: the rail it is wired to.
pub const HANGS: Vec3 = Vec3::new(-1.05, 1.58, 0.06);

/// What blocks the mouth while the gate is shut.
pub fn gate() -> Collider {
    let h = hinge();
    Collider::aabb(
        Vec3::new(h.x - 2.2, 0.0, h.z - 0.05),
        Vec3::new(h.x + 0.05, 2.2, h.z + 0.05),
    )
}

/// Builds the boards, four of them on two lengths of scaffold tube, with a rail on one side.
pub fn bridge(set: &mut Set<'_, '_>) {
    let (middle, over) = crossing();
    let side = over.cross(Vec3::Y);
    let turn = Quat::from_rotation_arc(Vec3::X, over);
    let (mut wood, mut iron, mut tube) = (Batch::new(), Batch::new(), Batch::new());
    for k in 0..4 {
        let slip = [0.06_f32, -0.04, 0.02, -0.09][k];
        let yaw = Quat::from_rotation_y([0.006_f32, -0.004, 0.009, -0.007][k]);
        let at =
            middle + side * ((k as f32 - 1.5) * 0.232) + over * slip + Vec3::Y * (DECK - 0.019);
        wood.block(Vec3::new(LONG, 0.038, 0.225), 0.005, at, yaw * turn);
        for end in [-1.0_f32, 1.0] {
            let p = at + (yaw * turn) * Vec3::X * (end * (LONG * 0.5 - 0.05));
            iron.cuboid(Vec3::new(0.028, 0.041, 0.228), p, yaw * turn);
        }
    }
    for end in [-1.0_f32, 1.0] {
        let p = middle + over * (end * (HALF + 0.14)) + Vec3::Y * (RIM + 0.024);
        tube.rod(p - side * 0.72, p + side * 0.66, 0.024, 14);
        // The rail's standards are clamped to the ends of those tubes.
        let foot = p + side * 0.58;
        tube.rod(foot - Vec3::Y * 0.02, foot.with_y(DECK + 1.08), 0.024, 14);
        for y in [RIM + 0.024, DECK + 0.52, DECK + 1.0] {
            tube.block(
                Vec3::new(0.075, 0.062, 0.085),
                0.012,
                foot.with_y(y) - side * 0.012,
                turn,
            );
        }
    }
    for y in [DECK + 0.52, DECK + 1.0] {
        let p = middle + side * (0.58 - 0.050) + Vec3::Y * y;
        tube.rod(p - over * 1.95, p + over * 1.95, 0.024, 14);
    }
    set.detail(wood, set.mats.plank, "bridge-boards");
    set.detail(iron, set.mats.galv, "bridge-iron");
    set.detail(tube, set.mats.galv, "bridge-rail");
    let yaw = (-over.z).atan2(over.x);
    set.colliders.push(Collider::cuboid_yaw(
        middle + Vec3::Y * (DECK - 0.06),
        Vec3::new(LONG, 0.12, WIDE),
        yaw,
    ));
    set.colliders.push(Collider::cuboid_yaw(
        middle + side * 0.56 + Vec3::Y * (DECK + 0.52),
        Vec3::new(3.9, 1.04, 0.06),
        yaw,
    ));
}

/// The gate's lower and upper rail and how far it reaches from its hinge.
const FRAME: (f32, f32, f32) = (0.46, 1.62, -2.10);
/// The middle of the board on it, which is wired on a little crooked.
const BOARD: Vec3 = Vec3::new(FRAME.2 * 0.5, 1.06, 0.105);
const CROOKED: f32 = 0.035;

/// The tubes of the gate and their clamps.
fn frame() -> Parts {
    let (low, high, far) = FRAME;
    let mut tube = Parts::new();
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let frame = [
        (p(-0.06, low), p(far, low)),
        (p(-0.06, high), p(far, high)),
        (p(-0.10, low - 0.05), p(-0.10, high + 0.05)),
        (p(far + 0.05, low - 0.05), p(far + 0.05, high + 0.05)),
        (p(-0.14, low + 0.05), p(far + 0.10, high - 0.05)),
    ];
    for (n, (a, b)) in frame.into_iter().enumerate() {
        let off = Vec3::Z
            * if n < 2 {
                0.0
            } else if n < 4 {
                0.048
            } else {
                -0.048
            };
        tube.rod(a + off, b + off, 0.0215, 14);
    }
    for (x, y) in [
        (-0.10_f32, low),
        (-0.10, high),
        (far + 0.05, low),
        (far + 0.05, high),
    ] {
        tube.block(
            Vec3::new(0.072, 0.072, 0.11),
            0.012,
            p(x, y) + Vec3::Z * 0.024,
            Quat::IDENTITY,
        );
    }
    tube
}

/// Adds the two wires the board hangs on.
fn wires(to: &mut Parts) {
    let high = FRAME.1;
    for x in [-0.42_f32, 0.42] {
        let a = BOARD + Quat::from_rotation_z(CROOKED) * Vec3::new(x, 0.20, 0.008);
        to.bent(
            &[
                a,
                a + Vec3::new(0.0, 0.10, 0.0),
                Vec3::new(a.x, high + 0.024, 0.0),
                Vec3::new(a.x + 0.02, high, -0.028),
            ],
            0.0016,
            6,
        );
    }
}

/// The board by itself.
fn board() -> Parts {
    let tilt = Quat::from_rotation_z(CROOKED);
    let mut board = Parts::new();
    board.block(Vec3::new(0.96, 0.48, 0.012), 0.002, BOARD, tilt);
    board
}

/// What is written on the board.
fn face() -> MeshData {
    let tilt = Quat::from_rotation_z(CROOKED);
    let face = |u: f32, v: f32| {
        let p = BOARD + tilt * Vec3::new((u - 0.5) * 0.95, (0.5 - v) * 0.47, 0.0066);
        (p, [0.002 + u * 0.496, 0.377 + v * 0.246])
    };
    super::shell::towards(sheet(1, 1, face), Vec3::Z)
}

/// The back of it, painted the same cream with nothing on it.
fn back() -> MeshData {
    let tilt = Quat::from_rotation_z(CROOKED);
    let back = |u: f32, v: f32| {
        let p = BOARD + tilt * Vec3::new((u - 0.5) * 0.94, (0.5 - v) * 0.46, -0.0064);
        (p, [0.258 + v * 0.080, 0.640 + u * 0.230])
    };
    super::shell::towards(sheet(1, 1, back), Vec3::NEG_Z)
}

/// Hangs the board on its own wires, which swing with it, and gives it a back: the gate is seen
/// from behind once it is open. Runs after the bake, which had the wires on the frame.
pub fn hang_the_board(scene: &mut Scene) {
    let tilt = Quat::from_rotation_z(CROOKED);
    // Its edges are too thin for their rounding to be seen, which the battens cost instead.
    let mut all = Parts::new();
    all.cuboid(Vec3::new(0.96, 0.48, 0.012), BOARD, tilt);
    wires(&mut all);
    // Two battens that keep it flat, screwed on, and the ends of the wires bent over.
    for x in [-0.36_f32, 0.36] {
        let foot = |y: f32, z: f32| BOARD + tilt * Vec3::new(x, y, z);
        let along = tilt * Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        all.cuboid(Vec3::new(0.43, 0.046, 0.010), foot(0.0, -0.0105), along);
        for y in [-0.17_f32, 0.0, 0.17] {
            all.rod(foot(y, -0.0150), foot(y, -0.0170), 0.0052, 8);
        }
        let hole = foot(0.20, -0.0065) + tilt * Vec3::X * (x.signum() * 0.06);
        all.rod(hole, hole - Vec3::Y * 0.045, 0.0016, 5);
    }
    let mut sign = Parts::new();
    sign.add(&face(), Mat4::IDENTITY);
    sign.add(&back(), Mat4::IDENTITY);
    for (name, mesh) in [
        ("gate-frame", frame().mesh()),
        ("gate-board", all.mesh()),
        ("gate-sign", sign.mesh()),
    ] {
        let mesh = Geometry::custom(mesh);
        for node in find(scene, name) {
            if let Some(part) = scene.mesh_mut(node) {
                part.geometry = mesh.clone();
            }
        }
    }
}

/// Builds the gate: a frame of tube with netting and a board on it, hung from a post. Returns the
/// group that swings, at the hinge.
pub fn barrier(set: &mut Set<'_, '_>, net: StandardMaterial, signs: StandardMaterial) -> NodeId {
    let h = hinge();
    let group: NodeId = set.scene.add_group(
        "slide-gate",
        Transform {
            position: h,
            ..Transform::IDENTITY
        },
    );
    let (low, high, far) = FRAME;
    // The netting, tied on and pulling between its ties.
    let cloth = |u: f32, v: f32| {
        let x = -0.10 + (far + 0.15) * u;
        let tie = (u * 7.0 * std::f32::consts::PI).sin().abs() * 0.028;
        let (top, bottom) = (high - 0.02 - tie, low + 0.02 + tie * 0.7);
        let y = top + (bottom - top) * v;
        let belly = 0.05 * (v * std::f32::consts::PI).sin() * (0.6 + 0.4 * (u * 9.0).sin());
        (Vec3::new(x, y, 0.026 + belly), [x * 1.0, y * 1.0])
    };
    let net_mesh = super::shell::towards(sheet(60, 16, cloth), Vec3::Z);
    let mut tube = frame();
    wires(&mut tube);
    for (mesh, look, name, shadow) in [
        (tube.mesh(), set.mats.galv, "gate-frame", true),
        (net_mesh, net, "gate-netting", true),
        (board().mesh(), set.mats.ply, "gate-board", true),
        (face(), signs, "gate-sign", false),
    ] {
        let mesh = Mesh::new(Geometry::custom(mesh), look)
            .with_name(name)
            .with_cast_shadow(shadow);
        let node = kit::child(&mut set.scene, group, mesh);
        set.probe_lit.push(node);
    }
    // The post it hangs from, braced back to the wall, and the prop its other end rests on.
    let mut post = Batch::new();
    post.rod(h, h.with_y(1.95), 0.024, 16);
    post.block(
        Vec3::new(0.15, 0.007, 0.15),
        0.002,
        h + Vec3::Y * 0.0035,
        Quat::IDENTITY,
    );
    for y in [low, high] {
        post.block(
            Vec3::new(0.085, 0.066, 0.075),
            0.012,
            h + Vec3::new(-0.03, y, 0.0),
            Quat::IDENTITY,
        );
    }
    let back = Vec3::new(h.x, 1.88, -WALL_Z + 0.004);
    post.rod(h.with_y(1.88), back, 0.024, 14);
    post.block(Vec3::new(0.13, 0.13, 0.008), 0.003, back, Quat::IDENTITY);
    let stop = Vec3::new(h.x + far - 0.04, 0.0, h.z - 0.05);
    post.rod(stop, stop.with_y(1.30), 0.024, 16);
    post.block(
        Vec3::new(0.15, 0.007, 0.15),
        0.002,
        stop + Vec3::Y * 0.0035,
        Quat::IDENTITY,
    );
    post.rod(
        stop.with_y(1.22),
        Vec3::new(stop.x, 1.22, -WALL_Z + 0.004),
        0.024,
        14,
    );
    set.detail(post, set.mats.galv, "gate-post");
    set.colliders.push(Collider::aabb(
        h - Vec3::new(0.04, 0.0, 0.04),
        h + Vec3::new(0.04, 1.95, 0.04),
    ));
    group
}
