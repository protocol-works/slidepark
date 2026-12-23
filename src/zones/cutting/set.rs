//! What there is to be seen of the first take: the corner of the pool, the water in the air, and the
//! ball.

use std::f32::consts::TAU;
use std::sync::Arc;

use relic::prelude::*;

use super::gust;
use super::mats::{Works, place, slab};
use super::plan::{Bay, DEEP as BACK, GATE};
use super::state::{BALL, Cutting, FLYERS};
use super::take::{self, BOARD, CLOTS, DEEP, DROPS, ENTRY, POOL, RIM, RINGS, WIDE};
use crate::interact::kit::{Parts, plain};
use crate::zone::Collider;

/// How thick what one stands on is, for the feet.
const THICK: f32 = 0.10;

/// How much water one looks through in a lump, from afar.
const DEPTH: f32 = 0.7;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Set {
    clots: [NodeId; CLOTS],
    /// The bright edge of each, by which one sees from above where it ends.
    lips: [NodeId; CLOTS],
    drops: NodeId,
    rings: [NodeId; RINGS],
    ball: [NodeId; 2],
    surface: NodeId,
}

const LEVEL: Quat = Quat::IDENTITY;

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

/// What is solid of thing `index` of those that bear somebody, with the middle of its upper side at the
/// origin.
pub fn solid(index: usize) -> Collider {
    if index >= FLYERS && index != FLYERS + gust::PARASOL {
        let half = if index == FLYERS + gust::TOWEL {
            gust::CLOTH
        } else {
            gust::BED
        };
        return Collider::cuboid_yaw(
            Vec3::NEG_Y * THICK * 0.5,
            Vec3::new(half.x * 2.0, THICK, half.y * 2.0),
            gust::heading(index - FLYERS),
        );
    }
    if index == FLYERS + gust::PARASOL {
        // As its canopy is: one walks up it from the rim, and nobody finds a hole next to its crown.
        // It ends a little before the cloth does, or it would lift whoever stands on the bed.
        const ENDS: f32 = 0.85;
        let wide = gust::CANOPY.0;
        let low = -gust::droops(ENDS) - 0.08;
        let mut profile = vec![(0.0, low), (wide * ENDS, low)];
        profile.extend((0..=6).rev().map(|k| {
            let v = ENDS * k as f32 / 6.0;
            (wide * v, -gust::droops(v))
        }));
        let mut canopy = Parts::new();
        canopy.turned(&profile, 24, Vec3::ZERO, LEVEL);
        return Collider::Mesh {
            mesh: Arc::new(canopy.mesh()),
            position: Vec3::ZERO,
            rotation: LEVEL,
            scale: Vec3::ONE,
        };
    }
    let wide = match index {
        BALL => 0.30,
        index if index < RIM => WIDE.0,
        _ => WIDE.1,
    };
    Collider::cylinder(Vec3::NEG_Y * THICK, wide, THICK)
}

/// Builds the pool.
pub fn build(works: &mut Works<'_>) -> Set {
    let m = works.m;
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
        slab(&mut lining, a, b);
        works.solid(a, b);
    }
    works.fix(lining, m.lining, "cutting-pool");
    works.solid(
        Vec3::new(low.x, -DEEP - 0.4, low.z),
        Vec3::new(high.x, -DEEP, high.z),
    );
    // The paving round it, and its rounded edge.
    let mut paving = Parts::new();
    let left = GATE.0 - 1.8;
    for (a, b) in [
        (Vec3::new(left, -1.7, BACK), Vec3::new(high.x, 0.0, low.z)),
        (Vec3::new(left, -1.7, low.z), Vec3::new(low.x, 0.0, high.z)),
        (Vec3::new(left, -1.7, high.z), Vec3::new(high.x, 0.0, 0.0)),
    ] {
        slab(&mut paving, a, b);
        works.solid(a, b);
    }
    works.fix(paving, m.paving, "cutting-paving");
    let mut edge = Parts::new();
    for (a, b) in [
        (low, low.with_x(high.x)),
        (low, low.with_z(high.z)),
        (high, high.with_x(low.x)),
    ] {
        let out = (a.midpoint(b) - middle).normalize_or(Vec3::X);
        let along = (b - a).abs() + out.abs() * 0.30 + Vec3::Y * 0.05;
        edge.block(
            along,
            0.02,
            a.midpoint(b) + out * 0.13 + Vec3::Y * 0.004,
            LEVEL,
        );
    }
    works.fix(edge, m.trim, "cutting-edge");
    // The rails by the steps.
    let mut rails = Parts::new();
    for x in [POOL.1.x - 0.14, POOL.1.x - 1.06] {
        let foot = Vec3::new(x, 0.0, -0.28);
        rails.bent(
            &[
                foot,
                foot + Vec3::new(0.0, 0.72, 0.0),
                foot + Vec3::new(0.0, 0.86, -0.18),
                foot + Vec3::new(0.0, 0.70, -0.75),
                foot + Vec3::new(0.0, -0.75, -1.25),
            ],
            0.021,
            10,
        );
        rails.turned(
            &[(0.0, 0.0), (0.05, 0.0), (0.05, 0.012), (0.0, 0.02)],
            16,
            foot,
            LEVEL,
        );
    }
    let steel = plain(0xd9dcdc, 0.22, 0.95);
    works.trinket(rails, steel, "cutting-rails");
    // The board, on its frame.
    let mut plank = Parts::new();
    plank.block(
        Vec3::new(2.5, 0.055, 0.46),
        0.018,
        BOARD + Vec3::new(-0.98, -0.028, 0.0),
        LEVEL,
    );
    works.trinket(plank, m.white.with_color_hex(0x9fd0cc), "cutting-board");
    works.solid(
        BOARD + Vec3::new(-2.23, -0.06, -0.23),
        BOARD + Vec3::new(0.27, 0.0, 0.23),
    );
    let mut frame = Parts::new();
    for z in [-0.27, 0.27] {
        let at = |x: f32, y: f32| Vec3::new(BOARD.x + x, y, BOARD.z + z);
        let top = BOARD.y - 0.07;
        frame
            .rod(at(-0.72, 0.0), at(-0.72, top), 0.03, 12)
            .rod(at(-2.0, 0.0), at(-2.0, top + 0.85), 0.03, 12)
            .rod(at(-2.0, top + 0.85), at(-0.95, top + 0.85), 0.022, 10)
            .rod(at(-0.95, top + 0.85), at(-0.95, top), 0.022, 10)
            .rod(at(-2.0, 0.25), at(-0.72, top), 0.018, 10)
            .rod(at(-2.1, top), at(-0.6, top), 0.028, 12);
    }
    for x in [-2.0, -0.72] {
        let y = BOARD.y - 0.07;
        frame.rod(
            Vec3::new(BOARD.x + x, y, BOARD.z - 0.27),
            Vec3::new(BOARD.x + x, y, BOARD.z + 0.27),
            0.028,
            12,
        );
    }
    works.trinket(frame, steel, "cutting-board-frame");
    works.solid(
        BOARD.with_y(0.0) + Vec3::new(-2.05, 0.0, -0.3),
        BOARD + Vec3::new(-0.68, -0.06, 0.3),
    );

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
        works.mover(lump(index, wide), water(DEPTH), "cutting-clot", ENTRY)
    });
    let bright = StandardMaterial::from_hex(0xf4ffff)
        .with_roughness(0.15)
        .with_emissive(0.45)
        .with_opacity(0.4);
    let lips = std::array::from_fn(|index| {
        let wide = if index < RIM { WIDE.0 } else { WIDE.1 };
        let mut lip = Parts::new();
        lip.sheet(64, 6, |u, v| {
            let (a, round) = (u * TAU, v * TAU);
            // Thick here and thin there, as light catches it.
            let thick = 0.011 + 0.006 * (2.0 * a + index as f32).sin();
            let r = wide * waver(index, a) + thick * round.cos();
            let y = -0.010 + thick * round.sin();
            (Vec3::new(a.cos() * r, y, a.sin() * r), [u, v])
        });
        let node = works.mover(lip, bright, "cutting-lips", ENTRY);
        works.unshaded(node);
        node
    });
    let mut drop = Parts::new();
    drop.egg(Vec3::ONE, Vec3::ZERO, LEVEL);
    let drops = works.scene.add_instanced_mesh(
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
        let node = works.mover(ring, look, "cutting-ring", ENTRY);
        works.unshaded(node);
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
    let surface = works.trinket(plane, look, "cutting-water");
    works.unshaded(surface);
    let ball = ball(works);
    Set {
        clots,
        lips,
        drops,
        rings,
        ball,
        surface,
    }
}

/// The large ball: six gores, by turns white and red.
fn ball(works: &mut Works<'_>) -> [NodeId; 2] {
    let mut gores = [Parts::new(), Parts::new()];
    for k in 0..8 {
        let from = TAU * k as f32 / 8.0;
        gores[k % 2].sheet(8, 22, |u, v| {
            let (s, c) = (from + TAU / 8.0 * u).sin_cos();
            let (out, up) = (std::f32::consts::PI * v).sin_cos();
            // The seams lie a little deeper.
            let deep = 0.988 + 0.012 * (u * std::f32::consts::PI).sin().powf(0.4);
            let at = Vec3::new(s * out, -up, c * out) * take::BALL * deep;
            (at, [u * 0.33, v * 1.3])
        });
    }
    let [white, red] = gores;
    let shine = |hex: u32| plain(hex, 0.28, 0.0).with_clearcoat(0.6, 0.15);
    [
        works.mover(white, shine(0xf1ead9), "cutting-ball", ENTRY),
        works.mover(red, shine(0xd0402a), "cutting-ball-red", ENTRY),
    ]
}

/// How far out the edge of lump `index` goes in the direction `a`, as a share of its radius.
fn waver(index: usize, a: f32) -> f32 {
    let own = index as f32 * 1.7;
    1.0 + 0.045 * (3.0 * a + own).sin() + 0.03 * (5.0 * a - own).sin()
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
        let r = wide * out.max(0.0).powf(0.72) * waver(index, a);
        // Heavier on one side than on the other.
        let hangs = 0.21 + 0.05 * (a + own).sin() * out;
        let y = if up > 0.0 { 0.03 * up } else { hangs * up };
        (Vec3::new(c * r, y - 0.012, s * r), [u, v])
    });
    lump
}

impl Set {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.t(Bay::Pool);
        let mut ball = take::ball(t);
        ball.position.y -= room.low(BALL);
        for node in self.ball {
            place(scene, node, ball);
        }
        for (index, node) in self.clots.iter().enumerate() {
            let at = take::clot(index, t);
            scene.set_visible(*node, at.is_some());
            scene.set_visible(self.lips[index], at.is_some());
            let (Some(at), Some(place)) = (at, scene.transform_mut(*node)) else {
                continue;
            };
            place.position = at - Vec3::Y * room.low(index);
            // It spreads as it is trodden on, and comes out of the water small.
            let whole = ((at.y + 0.05) * 4.0).clamp(0.05, 1.0);
            let quiver = 0.07 * room.quiver(at);
            place.scale = Vec3::new(whole + quiver, whole * (1.0 - 2.0 * quiver), whole + quiver);
            let same = *place;
            if let Some(place) = scene.transform_mut(self.lips[index]) {
                *place = same;
            }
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
            look.opacity = 0.42 + 0.10 * room.set(Bay::Pool);
            look.roughness = 0.12 - 0.08 * room.set(Bay::Pool);
        }
    }
}
