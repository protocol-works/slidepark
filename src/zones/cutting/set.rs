//! What there is to be seen of the first take: the corner of the pool with its water, the board, and the
//! ball. What the diver makes of the water is in [`super::splash`].

use std::f32::consts::TAU;
use std::sync::Arc;

use relic::prelude::*;

use super::gust;
use super::mats::{Works, place, slab};
use super::plan::{Bay, DEEP as BACK, GATE, LEDGE, LEDGE_AT};
use super::splash::Splash;
use super::state::{BALL, Cutting, FLYERS};
use super::take::{self, ARM, BOARD, DEEP, ENTRY, POOL, RIM, WIDE};
use crate::interact::kit::{Parts, plain};
use crate::zone::Collider;

/// How thick what one stands on is, for the feet.
const THICK: f32 = 0.10;

/// How much lower the water stands than the paving round it.
pub const LOWER: f32 = 0.03;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Set {
    splash: Splash,
    ball: [NodeId; 2],
    water: NodeId,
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

/// What bears the feet of whoever climbs out over the edge of the pool where there are no steps: along the hall, along
/// the hedge on the left, next to the splash, and on both sides of its arm behind the board. Nobody sees any of it.
fn edges() -> impl Iterator<Item = (Vec3, Vec3)> {
    let (low, high) = POOL;
    let (end, beside) = (ARM.0.z, ARM.1.x);
    (0..3).flat_map(move |k| {
        let far = 0.35 * (k + 1) as f32;
        let top = -0.3 * (k + 1) as f32;
        [
            (
                Vec3::new(low.x, -DEEP, high.z - far),
                Vec3::new(high.x - 1.1, top, high.z),
            ),
            (
                Vec3::new(low.x, -DEEP, end),
                Vec3::new(low.x + far, top, high.z),
            ),
            // These two go round the corner between them.
            (
                Vec3::new(beside - far, -DEEP, low.z),
                Vec3::new(high.x, top, low.z + far),
            ),
            (
                Vec3::new(beside - far, -DEEP, end),
                Vec3::new(beside, top, low.z),
            ),
        ]
    })
}

/// What is solid when the water stands still: its surface, and what hangs over it. Each is built where
/// it would be at the height of the floor in the middle of the room, and put in its place by the machine.
pub fn surface() -> Collider {
    let mut both = Parts::new();
    for (low, high) in [POOL, ARM] {
        slab(&mut both, low - Vec3::Y * 0.2, high);
    }
    Collider::Mesh {
        mesh: Arc::new(both.mesh()),
        position: Vec3::ZERO,
        rotation: LEVEL,
        scale: Vec3::ONE,
    }
}

/// What is solid of thing `index` of those that bear somebody, with the middle of its upper side at the
/// origin.
pub fn solid(index: usize) -> Collider {
    if index == FLYERS + gust::TUBE {
        return Collider::cylinder(Vec3::NEG_Y * THICK, gust::HOOP, THICK);
    }
    if let Some(half) = index.checked_sub(FLYERS).and_then(gust::half) {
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
    // It goes on under the hedge and out of the picture.
    for (low, high) in [POOL, ARM] {
        slab(
            &mut lining,
            Vec3::new(low.x, -DEEP, low.z),
            Vec3::new(high.x, 0.02 - DEEP, high.z),
        );
        works.solid(
            Vec3::new(low.x, -DEEP - 0.4, low.z),
            Vec3::new(high.x, -DEEP, high.z),
        );
    }
    let mut wet = Parts::new();
    let (end, beside) = (ARM.0.z, ARM.1.x);
    for (a, b) in [
        (high.with_z(end).with_x(low.x), high.with_x(low.x)),
        (high.with_x(low.x), high),
        (high, low.with_x(high.x)),
        (low.with_x(high.x), low.with_x(beside)),
        (low.with_x(beside), low.with_x(beside).with_z(end)),
        (low.with_x(beside).with_z(end), low.with_z(end)),
    ] {
        let along = (b - a).normalize_or(Vec3::X);
        // They go round it with the water on their left.
        let off = Vec3::Y.cross(along) * 0.01;
        let size = |thick: f32, tall: f32| {
            along.abs() * a.distance(b) + off.abs() * thick * 100.0 + Vec3::Y * tall
        };
        lining.cuboid(
            size(0.02, DEEP),
            a.midpoint(b) + off - Vec3::Y * (DEEP * 0.5),
            LEVEL,
        );
        // Where the water has been up to a moment ago the tiles are dark.
        wet.cuboid(
            size(0.006, 0.026),
            a.midpoint(b) + off * 2.1 - Vec3::Y * 0.017,
            LEVEL,
        );
    }
    for (a, b) in steps() {
        slab(&mut lining, a, b);
        works.solid(a, b);
    }
    // And everywhere else one gets out over its edge as easily, whichever way one walks at it.
    for (low, high) in edges() {
        works.solid(low, high);
    }
    works.fix(lining, m.lining, "cutting-pool");
    // And so are those on the wall next to it, before which the splash stands.
    // Their edge is a little before that of the wall they are on.
    let (wall, foot) = (LEDGE_AT.0, LEDGE_AT.1.y - 0.15 + 0.006);
    slab(
        &mut wet,
        Vec3::new(wall.x + 0.036, 0.0, wall.y),
        Vec3::new(wall.x + 0.06, LEDGE - 0.24, foot),
    );
    let dark = m.lining.with_color_hex(0x35727a).with_roughness(0.10);
    works.trinket(wet, dark, "cutting-wet");
    // The paving round it, and its rounded edge.
    let mut paving = Parts::new();
    let left = GATE.0 - 1.8;
    for (a, b) in [
        (Vec3::new(left, -1.7, BACK), Vec3::new(low.x, 0.0, low.z)),
        (Vec3::new(beside, -1.7, BACK), Vec3::new(high.x, 0.0, low.z)),
        (Vec3::new(left, -1.7, low.z), Vec3::new(low.x, 0.0, high.z)),
        (Vec3::new(left, -1.7, high.z), Vec3::new(high.x, 0.0, 0.0)),
    ] {
        slab(&mut paving, a, b);
        works.solid(a, b);
    }
    works.fix(paving, m.paving, "cutting-paving");
    let mut edge = Parts::new();
    for (a, b) in [
        (low.with_x(high.x), low.with_x(beside)),
        (low.with_x(beside), low.with_x(beside).with_z(end)),
        (low.with_z(end), low.with_z(high.z)),
        // Its far end, on the other side of the hedge.
        (low.with_x(beside).with_z(end), low.with_z(end)),
        (high.with_x(low.x), high),
    ] {
        let out = (b - a).cross(Vec3::Y).normalize_or(Vec3::X);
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
                // Down again close to the edge, clear of what lies on the water there.
                foot,
                foot + Vec3::new(0.0, 0.70, 0.0),
                foot + Vec3::new(0.0, 0.84, -0.12),
                foot + Vec3::new(0.0, 0.76, -0.38),
                foot + Vec3::new(0.0, -0.75, -0.50),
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
    let chrome = plain(0xdce2e4, 0.20, 0.82);
    works.trinket(rails, chrome, "cutting-rails");
    // The board, on its frame, with subtle non-slip grip ribs along the springing end.
    let mut plank = Parts::new();
    plank.block(
        Vec3::new(2.5, 0.055, 0.46),
        0.018,
        BOARD + Vec3::new(-0.98, -0.028, 0.0),
        LEVEL,
    );
    for z in [-0.14, 0.0, 0.14] {
        plank.cuboid(
            Vec3::new(1.05, 0.004, 0.045),
            BOARD + Vec3::new(-0.32, 0.001, z),
            LEVEL,
        );
    }
    works.trinket(
        plank,
        m.white.with_color_hex(0x9fd0cc).with_roughness(0.42),
        "cutting-board",
    );
    works.solid(
        BOARD + Vec3::new(-2.23, -0.06, -0.23),
        BOARD + Vec3::new(0.27, 0.0, 0.23),
    );
    let mut frame = Parts::new();
    let top = BOARD.y - 0.07;
    for z in [-0.27, 0.27] {
        let at = |x: f32, y: f32| Vec3::new(BOARD.x + x, y, BOARD.z + z);
        frame
            .rod(at(-0.72, 0.0), at(-0.72, top), 0.03, 12)
            .rod(at(-2.0, 0.0), at(-2.0, top + 0.85), 0.03, 12)
            .rod(at(-2.0, top + 0.85), at(-0.95, top + 0.85), 0.022, 10)
            .rod(at(-0.95, top + 0.85), at(-0.95, top), 0.022, 10)
            .rod(at(-2.0, 0.25), at(-0.72, top), 0.018, 10)
            .rod(at(-2.1, top), at(-0.6, top), 0.028, 12);
        // Anchored deck flanges at the base of each vertical post.
        for x in [-2.0, -0.72] {
            frame.turned(
                &[(0.0, 0.0), (0.065, 0.0), (0.065, 0.014), (0.038, 0.026), (0.0, 0.026)],
                12,
                at(x, 0.0),
                LEVEL,
            );
        }
    }
    for x in [-2.0, -0.72] {
        frame.rod(
            Vec3::new(BOARD.x + x, top, BOARD.z - 0.27),
            Vec3::new(BOARD.x + x, top, BOARD.z + 0.27),
            0.028,
            12,
        );
    }
    // Fulcrum roller & adjustment wheel under the springboard.
    frame.rod(
        Vec3::new(BOARD.x - 0.72, top + 0.015, BOARD.z - 0.24),
        Vec3::new(BOARD.x - 0.72, top + 0.015, BOARD.z + 0.24),
        0.040,
        14,
    );
    frame.ring(
        Vec3::new(BOARD.x - 0.72, top + 0.015, BOARD.z + 0.30),
        Vec3::Z,
        0.085,
        0.011,
    );
    let steel = m
        .white
        .with_color_hex(0xdce2e0)
        .with_roughness(0.30)
        .with_metallic(0.48);
    works.trinket(frame, steel, "cutting-board-frame");
    works.solid(
        BOARD.with_y(0.0) + Vec3::new(-2.05, 0.0, -0.3),
        BOARD + Vec3::new(-0.68, -0.06, 0.3),
    );

    // Its water has the time of the take: the ripples stand when that does, and so does the net of
    // light on the tiles.
    let size = Vec3::new(high.x - low.x, 0.0, high.z - end);
    let water = works.scene.add_water(
        Water::new(size.x - 0.02, size.z - 0.02)
            .with_name("cutting-water")
            .with_position(Vec3::new(middle.x, -LOWER, high.z - 0.5 * size.z))
            .with_surface(
                WaterSurface::lake()
                    .with_layer(
                        0,
                        WaveLayer::new(Vec2::new(1.0, 0.4), 2.3, 0.10).with_strength(0.30),
                    )
                    .with_layer(
                        1,
                        WaveLayer::new(Vec2::new(-0.5, 1.0), 0.9, 0.07).with_strength(0.20),
                    )
                    .with_clock(0.0)
                    .with_behind_glass(true)
                    .with_distortion(0.6)
                    .with_colors_hex(0x86dcd2, 0x0f6a72)
                    .with_clarity(3.2)
                    .with_shore_softness(0.0)
                    .with_reflectivity(0.03)
                    .with_roughness(0.06)
                    .with_planar_reflection(true)
                    .with_resolution_scale(0.5)
                    .with_max_draw_distance(26.0)
                    .with_cache_motion_threshold(0.01, 0.005)
                    .with_redraw_interval(2)
                    .with_caustics(0.22)
                    // Seen from afar, its edges and what it mirrors flicker otherwise.
                    .with_taa_reactivity(0.0)
                    .with_shoreline_foam(0.0),
            ),
    );
    let splash = super::splash::build(works);
    let ball = ball(works);
    Set {
        splash,
        ball,
        water,
    }
}

/// The large ball: eight gores, by turns white and red.
pub fn gores() -> [Parts; 2] {
    let mut gores = [Parts::new(), Parts::new()];
    for k in 0..8 {
        let from = TAU * k as f32 / 8.0;
        gores[k % 2].sheet(8, 22, |u, v| {
            let (s, c) = (from + TAU / 8.0 * u).sin_cos();
            let (out, up) = (std::f32::consts::PI * v).sin_cos();
            // The seams lie a little deeper.
            let deep = 0.988 + 0.012 * (u * std::f32::consts::PI).sin().max(0.0).powf(0.4);
            let at = Vec3::new(s * out, -up, c * out) * take::BALL * deep;
            (at, [u * 0.33, v * 1.3])
        });
    }
    gores
}

fn ball(works: &mut Works<'_>) -> [NodeId; 2] {
    let [white, red] = gores();
    let shine = |hex: u32| plain(hex, 0.28, 0.0).with_clearcoat(0.6, 0.15);
    [
        works.mover(white, shine(0xf1ead9), "cutting-ball", ENTRY),
        works.mover(red, shine(0xd0402a), "cutting-ball-red", ENTRY),
    ]
}

impl Set {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.shown(Bay::Pool);
        let mut ball = take::ball(t);
        ball.position.y -= room.low(BALL);
        for node in self.ball {
            place(scene, node, ball);
        }
        self.splash.draw(scene, room);
        if let Some(water) = scene.water_mut(self.water) {
            water.surface.clock = Some(t);
        }
    }
}
