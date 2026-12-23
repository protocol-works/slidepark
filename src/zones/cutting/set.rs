//! What there is to be seen of the take: the grey corner of the pool, the water in the air, the ball,
//! the diver, and the wheel.

use std::f32::consts::TAU;

use relic::glam::Vec3Swizzles;
use relic::prelude::*;

use super::HUB;
use super::state::{BALL, Cutting};
use super::take::{self, BOARD, CLOTS, DEEP, DROPS, ENTRY, POOL, RIM, RINGS, WIDE};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zone::{BuildCtx, BuildResult, Collider, Zone};

/// Radius of the wheel's rim.
pub const RIM_WIDE: f32 = 0.5;
/// How high the ledge is, and from corner to corner over the floor.
pub const LEDGE: f32 = 2.2;
pub const LEDGE_AT: (Vec2, Vec2) = (Vec2::new(-0.5, -8.0), Vec2::new(4.5, -0.5));
/// How thick what one stands on is, for the feet.
const THICK: f32 = 0.10;

/// How much water one looks through in a lump, from afar.
const DEPTH: f32 = 0.7;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Set {
    pub wheel: NodeId,
    clots: [NodeId; CLOTS],
    drops: NodeId,
    rings: [NodeId; RINGS],
    ball: NodeId,
    diver: NodeId,
    surface: NodeId,
}

const LEVEL: Quat = Quat::IDENTITY;

/// The blocks of the floor, with the hole for the pool, and the ledge: middle and size of each.
pub fn floor() -> [(Vec3, Vec3); 6] {
    use crate::zones::platform::HALF;
    let slab = |low: Vec2, high: Vec2, from: f32, to: f32| {
        let (a, b) = (low.extend(from).xzy(), high.extend(to).xzy());
        (a.midpoint(b), b - a)
    };
    let (low, high) = (POOL.0.xz(), POOL.1.xz());
    let under = -DEEP - 0.3;
    [
        slab(Vec2::new(-HALF.x, high.y), HALF, under, 0.0),
        slab(
            Vec2::new(-HALF.x, low.y),
            Vec2::new(low.x, high.y),
            under,
            0.0,
        ),
        slab(-HALF, Vec2::new(HALF.x, low.y), under, 0.0),
        slab(
            Vec2::new(high.x, low.y),
            Vec2::new(HALF.x, high.y),
            under,
            0.0,
        ),
        slab(low, high, under, -DEEP),
        slab(LEDGE_AT.0, LEDGE_AT.1, 0.0, LEDGE),
    ]
}

/// The steps out of the pool, in the corner next to the ledge: low and high corner of each.
pub fn steps() -> [(Vec3, Vec3); 3] {
    std::array::from_fn(|k| {
        let near = POOL.1.z - 0.35 * k as f32;
        let top = -0.3 * (k + 1) as f32;
        (
            Vec3::new(POOL.1.x - 1.1, -DEEP, near - 0.35),
            Vec3::new(POOL.1.x, top, near),
        )
    })
}

/// What is solid when the water stands still: its surface, and what hangs over it. Each is built where
/// it would be at the height of the floor in the middle of the room, and put in its place by the machine.
pub fn surface() -> Collider {
    Collider::aabb(POOL.0 - Vec3::Y * 0.2, POOL.1)
}

/// What is solid of lump `index`, or of the ball, with the middle of its upper side at the origin.
pub fn solid(index: usize) -> Collider {
    let wide = match index {
        BALL => 0.30,
        index if index < RIM => WIDE.0,
        _ => WIDE.1,
    };
    Collider::cylinder(Vec3::NEG_Y * THICK, wide, THICK)
}

/// Builds it into `zone`.
pub fn build(ctx: &mut BuildCtx<'_>, zone: &mut Zone) -> BuildResult<Set> {
    let scene = &mut zone.scene;
    let tile = BuildCtx {
        assets: ctx.assets,
        dir: "hall",
    }
    .material(scene, "pooltile", 1.2)?
    .with_rim(0.0);
    let mut lining = Parts::new();
    let (low, high) = POOL;
    let middle = low.midpoint(high);
    let size = high - low;
    lining.cuboid(
        Vec3::new(size.x, 0.02, size.z),
        middle - Vec3::Y * (DEEP - 0.01),
        LEVEL,
    );
    for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let at = middle + side * (size.x * 0.5 - 0.01) - Vec3::Y * (DEEP * 0.5);
        let along = Vec3::new(side.z, 0.0, side.x).abs() * size.x;
        lining.cuboid(side.abs() * 0.02 + along + Vec3::Y * DEEP, at, LEVEL);
    }
    for (a, b) in steps() {
        lining.cuboid(b - a, a.midpoint(b), LEVEL);
        zone.colliders.push(Collider::aabb(a, b));
    }
    // The edge of the pool, and the board on its block.
    lining.spawn(scene, tile, "cutting-pool", Pose3::new(Vec3::ZERO, LEVEL));
    let grey = |hex: u32| plain(hex, 0.7, 0.0).with_rim(0.0);
    let mut board = Parts::new();
    let mut box_in = |parts: &mut Parts, a: Vec3, b: Vec3| {
        parts.cuboid((b - a).abs(), a.midpoint(b), LEVEL);
        zone.colliders.push(Collider::aabb(a, b));
    };
    box_in(
        &mut board,
        BOARD + Vec3::new(-2.1, -0.06, -0.24),
        BOARD + Vec3::new(0.25, 0.0, 0.24),
    );
    box_in(
        &mut board,
        BOARD.with_y(0.0) + Vec3::new(-2.0, 0.0, -0.3),
        BOARD + Vec3::new(-1.0, -0.06, 0.3),
    );
    board.spawn(
        scene,
        grey(0xb9b4a8),
        "cutting-board",
        Pose3::new(Vec3::ZERO, LEVEL),
    );

    // The wheel on its post.
    let mut post = Parts::new();
    post.rod(HUB.with_y(0.0), HUB - Vec3::Z * 0.10, 0.045, 12);
    post.rod(HUB - Vec3::Z * 0.14, HUB, 0.05, 14);
    post.cuboid(Vec3::new(0.5, 0.05, 0.4), HUB.with_y(0.025), LEVEL);
    post.spawn(
        scene,
        grey(0x4a453d),
        "cutting-post",
        Pose3::new(Vec3::ZERO, LEVEL),
    );
    zone.colliders.push(Collider::cuboid(
        HUB.with_y(0.75),
        Vec3::new(RIM_WIDE * 2.0, 1.5, 0.16),
    ));
    let mut rim = Parts::new();
    rim.ring(Vec3::ZERO, Vec3::Z, RIM_WIDE, 0.022);
    rim.rod(Vec3::NEG_Z * 0.04, Vec3::Z * 0.05, 0.06, 16);
    for k in 0..5 {
        let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
        rim.rod(Vec3::ZERO, Vec3::new(s, c, 0.0) * RIM_WIDE, 0.013, 10);
    }
    // One handle, so that one sees it go round.
    rim.rod(
        Vec3::Y * RIM_WIDE,
        Vec3::new(0.0, RIM_WIDE, 0.13),
        0.024,
        12,
    );
    let brass = plain(0xb98a3a, 0.32, 0.9).with_rim(0.0);
    let wheel = rim.spawn(scene, brass, "cutting-wheel", Pose3::new(HUB, LEVEL));

    // The water. What stands in the air is clear, and what is behind it shows in it upside down.
    let water = |thick: f32| {
        StandardMaterial::refractive_glass(0xeaf7f6, 1.33, 0.04)
            .with_thickness(thick)
            .with_clearcoat(1.0, 0.04)
            .with_emissive(0.05)
            .with_rim(0.7)
    };
    let clots = std::array::from_fn(|index| {
        let wide = if index < RIM { WIDE.0 } else { WIDE.1 };
        lump(index, wide).spawn(
            scene,
            water(DEPTH),
            "cutting-clot",
            Pose3::new(ENTRY, LEVEL),
        )
    });
    let mut drop = Parts::new();
    drop.egg(Vec3::ONE, Vec3::ZERO, LEVEL);
    let drops = scene.add_instanced_mesh(
        InstancedMesh::new(Geometry::custom(drop.mesh()), water(0.25), DROPS)
            .with_name("cutting-drops")
            .with_pickable(false)
            .with_frustum_culled(false),
    );
    let rings = std::array::from_fn(|_| {
        let mut ring = Parts::new();
        ring.sheet(72, 5, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            let r = 0.90 + 0.14 * v;
            let high = (v * std::f32::consts::PI).sin();
            (Vec3::new(c * r, high, s * r), [u, v])
        });
        let look = StandardMaterial::from_hex(0xd6ece8)
            .with_roughness(0.05)
            .transparent(0.16)
            .with_double_sided(true)
            .with_rim(0.0);
        let node = ring.spawn(scene, look, "cutting-ring", Pose3::new(ENTRY, LEVEL));
        still(scene, node);
        node
    });
    let mut plane = Parts::new();
    plane.cuboid(
        Vec3::new(size.x - 0.02, 0.004, size.z - 0.02),
        middle - Vec3::Y * 0.006,
        LEVEL,
    );
    let look = StandardMaterial::from_hex(0x2f8f92)
        .with_roughness(0.04)
        .transparent(0.42)
        .with_rim(0.0);
    let surface = plane.spawn(scene, look, "cutting-water", Pose3::new(Vec3::ZERO, LEVEL));
    still(scene, surface);

    let mut ball = Parts::new();
    ball.egg(Vec3::splat(take::BALL), Vec3::ZERO, LEVEL);
    ball.ring(Vec3::ZERO, Vec3::Y, take::BALL, 0.012);
    ball.ring(Vec3::ZERO, Vec3::X, take::BALL, 0.012);
    let ball = ball.spawn(
        scene,
        plain(0xc8452e, 0.4, 0.0).with_rim(0.0),
        "cutting-ball",
        Pose3::new(ENTRY, LEVEL),
    );
    let mut diver = Parts::new();
    diver.egg(Vec3::new(0.20, 0.62, 0.15), Vec3::Y * -0.24, LEVEL);
    diver.egg(Vec3::new(0.11, 0.14, 0.12), Vec3::Y * 0.56, LEVEL);
    for side in [-1.0, 1.0] {
        diver.rod(
            Vec3::new(side * 0.17, 0.26, 0.0),
            Vec3::new(side * 0.06, 0.98, 0.0),
            0.042,
            10,
        );
    }
    let diver = diver.spawn(
        scene,
        grey(0xd8cfc0),
        "cutting-diver",
        Pose3::new(ENTRY, LEVEL),
    );
    Ok(Set {
        wheel,
        clots,
        drops,
        rings,
        ball,
        diver,
        surface,
    })
}

/// A lump of water as it hangs in the air: nearly flat on top, round at its edge and full underneath,
/// and no two alike.
fn lump(index: usize, wide: f32) -> Parts {
    let own = index as f32 * 1.7;
    let mut lump = Parts::new();
    lump.sheet(56, 20, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let (out, up) = (v * std::f32::consts::PI).sin_cos();
        let a = u * TAU;
        let edge = 1.0 + 0.045 * (3.0 * a + own).sin() + 0.03 * (5.0 * a - own).sin();
        let r = wide * out.max(0.0).powf(0.72) * edge;
        // Heavier on one side than on the other.
        let hangs = 0.21 + 0.05 * (a + own).sin() * out;
        let y = if up > 0.0 { 0.03 * up } else { hangs * up };
        (Vec3::new(c * r, y - 0.012, s * r), [u, v])
    });
    lump
}

/// Lets `node` cast no shadow.
fn still(scene: &mut Scene, node: NodeId) {
    if let Some(mut node) = scene.node_mut_by_id(node) {
        node.set_cast_shadow(false);
    }
}

impl Set {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.t();
        let place = |scene: &mut Scene, node: NodeId, pose: Pose3| {
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (pose.position, pose.rotation);
            }
        };
        let turned = Quat::from_rotation_z(-room.wheel());
        place(scene, self.wheel, Pose3::new(HUB, turned));
        let mut ball = take::ball(t);
        ball.position.y -= room.low(BALL);
        place(scene, self.ball, ball);
        place(scene, self.diver, take::diver(t));
        for (index, node) in self.clots.iter().enumerate() {
            let at = take::clot(index, t);
            scene.set_visible(*node, at.is_some());
            let (Some(at), Some(place)) = (at, scene.transform_mut(*node)) else {
                continue;
            };
            place.position = at - Vec3::Y * room.low(index);
            // It spreads as it is trodden on, and comes out of the water small.
            let whole = ((at.y + 0.05) * 4.0).clamp(0.05, 1.0);
            let quiver = 0.07 * room.quiver(at);
            place.scale = Vec3::new(whole + quiver, whole * (1.0 - 2.0 * quiver), whole + quiver);
            // What it would bend into sight from beside the picture is not known, so it bends little
            // when it is right under the eyes.
            if let Some(look) = scene.material_mut(*node) {
                look.thickness = DEPTH * ((room.near(at) - 1.4) / 1.6).clamp(0.1, 1.0);
            }
        }
        for (index, node) in self.rings.iter().enumerate() {
            let ring = take::ring(index, t);
            scene.set_visible(*node, ring.is_some());
            if let (Some((at, radius, high)), Some(place)) = (ring, scene.transform_mut(*node)) {
                place.position = at;
                place.scale = Vec3::new(radius, high, radius);
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.drops) {
            mesh.refit_matrices(|slot, matrix| {
                let hidden = Mat4::from_scale_rotation_translation(
                    Vec3::splat(1e-4),
                    LEVEL,
                    ENTRY - Vec3::Y * 0.5,
                );
                *matrix = take::drop(slot, t).map_or(hidden, |drop| {
                    let size = Vec3::new(drop.size, drop.size * drop.long, drop.size);
                    let turn = Quat::from_rotation_arc(Vec3::Y, drop.along);
                    Mat4::from_scale_rotation_translation(size, turn, room.nudged(drop.at))
                });
            });
        }
        // What stands still shines like glass, and what moves is duller.
        if let Some(look) = scene.material_mut(self.surface) {
            look.opacity = 0.42 + 0.10 * room.set();
            look.roughness = 0.12 - 0.08 * room.set();
        }
    }
}
