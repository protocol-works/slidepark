//! The slide of the third take: its platform, its mouth, the water, the valve and the chain.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::mats::{Works, place, plank, slab};
use super::plan::{Bay, TOP, TOP_AT, WAY_OUT};
use super::state::Cutting;
use super::tower::{self, VALVE};
use super::{fittings, lawn};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

const LEVEL: Quat = Quat::IDENTITY;
/// The middle of the mouth, and its radius.
const MOUTH: Vec3 = Vec3::new(WAY_OUT.x, TOP + 1.12, WAY_OUT.z);
pub const BORE: f32 = 0.86;
/// Where the steps up to the platform are cut off, by the edge of the picture.
pub const STAIRS: Vec3 = Vec3::new(8.25, 3.3, -6.2);
const CUT: f32 = 8.35;
/// The gutter at the front of the platform that the water comes down from, and how wide the fall is.
const SPILL: Vec3 = Vec3::new(7.05, TOP + 0.02, -4.52);
const FALL: f32 = 0.95;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Slide {
    chain: [NodeId; 2],
    pub valve: NodeId,
    /// The water: what falls, what runs into the slide, and the pool of it on the ground.
    fall: NodeId,
    run: NodeId,
    splash: NodeId,
}

/// Builds it.
pub fn build(works: &mut Works<'_>) -> Slide {
    let m = works.m;
    let (low, high) = TOP_AT;
    // The platform, on posts with braces.
    let mut deck = Parts::new();
    const PLANKS: u32 = 27;
    let deep = (high.y - low.y) / PLANKS as f32;
    for k in 0..PLANKS {
        plank(
            &mut deck,
            Vec3::new(
                (low.x + high.x) * 0.5,
                TOP + 0.002 * shash(k, 82),
                low.y + deep * (k as f32 + 0.5),
            ),
            Vec3::new(high.x - low.x, 0.05, deep - 0.008),
            k + 60,
        );
    }
    works.fix(deck, m.planks, "cutting-platform");
    works.solid(
        Vec3::new(low.x, TOP - 0.22, low.y - 0.6),
        Vec3::new(high.x, TOP, high.y),
    );
    let mut frame = Parts::new();
    for x in [low.x + 0.1, high.x - 0.1] {
        slab(
            &mut frame,
            Vec3::new(x - 0.06, TOP - 0.24, low.y),
            Vec3::new(x + 0.06, TOP - 0.05, high.y),
        );
    }
    for z in [low.y + 0.1, (low.y + high.y) * 0.5, high.y - 0.08] {
        slab(
            &mut frame,
            Vec3::new(low.x, TOP - 0.24, z - 0.06),
            Vec3::new(high.x, TOP - 0.05, z + 0.06),
        );
    }
    let posts = [
        Vec3::new(low.x + 0.1, 0.0, low.y + 0.1),
        Vec3::new(high.x - 0.1, 0.0, low.y + 0.1),
        Vec3::new(low.x + 0.1, 0.0, high.y - 0.08),
        Vec3::new(high.x - 0.1, 0.0, high.y - 0.08),
    ];
    for at in posts {
        frame.rod(at, at + Vec3::Y * (TOP - 0.2), 0.075, 16);
        frame.turned(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.17, 0.03),
                (0.085, 0.05),
                (0.0, 0.05),
            ],
            20,
            at,
            LEVEL,
        );
        works.solid(
            at - Vec3::new(0.09, 0.0, 0.09),
            at + Vec3::new(0.09, TOP - 0.2, 0.09),
        );
    }
    for (a, b) in [
        (posts[0], posts[2]),
        (posts[1], posts[3]),
        (posts[0], posts[1]),
    ] {
        frame.rod(a + Vec3::Y * 0.4, b + Vec3::Y * (TOP - 0.5), 0.025, 8);
        frame.rod(b + Vec3::Y * 0.4, a + Vec3::Y * (TOP - 0.5), 0.025, 8);
    }
    works.fix(frame, m.white, "cutting-tower");
    // Rails, with a gap towards the deck.
    let mut rail = Parts::new();
    let run = |rail: &mut Parts, works: &mut Works<'_>, points: &[Vec3]| {
        for at in points {
            rail.rod(*at, *at + Vec3::Y * 1.0, 0.024, 10);
        }
        for pair in points.windows(2) {
            for y in [0.98, 0.66, 0.34] {
                rail.rod(pair[0] + Vec3::Y * y, pair[1] + Vec3::Y * y, 0.017, 8);
            }
            let edge = Vec3::new(0.03, 0.0, 0.03);
            works.solid(
                pair[0].min(pair[1]) - edge,
                pair[0].max(pair[1]) + edge + Vec3::Y,
            );
        }
    };
    let y = TOP;
    run(
        &mut rail,
        works,
        &[
            Vec3::new(low.x + 0.06, y, high.y - 0.9),
            Vec3::new(low.x + 0.06, y, high.y - 0.06),
            Vec3::new(5.9, y, high.y - 0.06),
            Vec3::new(high.x - 0.06, y, high.y - 0.06),
            Vec3::new(high.x - 0.06, y, -5.6),
        ],
    );
    run(
        &mut rail,
        works,
        &[
            Vec3::new(high.x - 0.06, y, -6.8),
            Vec3::new(high.x - 0.06, y, low.y + 0.05),
            Vec3::new(WAY_OUT.x + 1.0, y, low.y + 0.05),
        ],
    );
    run(
        &mut rail,
        works,
        &[
            Vec3::new(WAY_OUT.x - 1.0, y, low.y + 0.05),
            Vec3::new(low.x + 0.06, y, low.y + 0.05),
        ],
    );
    works.trinket(rail, plain(0xd8432c, 0.35, 0.1), "cutting-tower-rail");
    // The steps up to it, as far as they are in the picture.
    let mut steps = Parts::new();
    for k in 0..3 {
        let (x, y) = (high.x + 0.02 + 0.27 * k as f32, TOP - 0.2 * (k + 1) as f32);
        let end = (x + 0.29).min(CUT);
        if end > x + 0.02 {
            slab(
                &mut steps,
                Vec3::new(x, y - 0.04, -6.75),
                Vec3::new(end, y, -5.65),
            );
        }
    }
    for z in [-6.8, -5.6] {
        steps.add(
            &strut(
                Vec3::new(high.x, TOP - 0.3, z),
                Vec3::new(CUT, TOP - 0.63, z),
            ),
            Mat4::IDENTITY,
        );
    }
    works.trinket(steps, m.white, "cutting-steps");
    works.solid(
        Vec3::new(high.x - 0.02, TOP - 0.5, -6.8),
        Vec3::new(high.x + 0.45, TOP + 1.2, -5.6),
    );

    mouth(works);
    let valve = fittings::pipe(works);
    let chain = fittings::chain(works);
    fittings::chair(works);

    // The water that does not fit into the slide comes down at the front.
    let look = StandardMaterial::refractive_glass(0xe6f6f5, 1.33, 0.05)
        .with_thickness(0.12)
        .with_double_sided(true)
        .with_clearcoat(1.0, 0.05)
        .with_emissive(0.04)
        .with_rim(0.5);
    let mut fall = Parts::new();
    const STRANDS: u32 = 6;
    for k in 0..STRANDS {
        let id = k + 300;
        let from = (k as f32 + 0.5) / STRANDS as f32 - 0.5;
        // It leaves the gutter as one sheet, and tears into strands that come together again further
        // down, each with necks of its own and an end where it has turned into drops.
        let ends = 0.86 + 0.14 * hash(id, 1);
        fall.sheet(12, 72, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            let drop = v * ends;
            let tears = (drop / 0.16).min(1.0);
            let wide = FALL / STRANDS as f32 * (0.62 - 0.30 * tears - 0.12 * drop);
            let necks = 0.18 * (drop * 23.0 + 6.0 * hash(id, 2)).sin() * tears;
            let thick = 0.014 + 0.030 * tears * (1.0 - 0.4 * drop);
            let tip = (1.0 - ((v - 0.96) / 0.04).max(0.0).powi(2)).max(0.0).sqrt();
            let sways = 0.05 * drop * (drop * 5.0 + 6.3 * hash(id, 3)).sin();
            let x = from * FALL * (1.0 - 0.38 * drop.powf(0.7)) + sways;
            let out = 0.62 * drop.sqrt() + 0.07 * drop * shash(id, 4);
            let round = Vec2::new(-c * wide, s * thick) * (1.0 + necks) * tip;
            (
                Vec3::new(x + round.x, -drop * (TOP - 0.02), out + round.y),
                [u, v],
            )
        });
    }
    let fall = works.mover(fall, look, "cutting-fall", SPILL);
    // It lies in the bottom of the bore, and goes round the bend with it.
    let mut run = Parts::new();
    run.sheet(28, 170, |u, v| {
        let across = 2.0 * u - 1.0;
        let runs = 1.0 - (1.0 - v / 0.03).max(0.0).powi(2);
        // As a skin of water that climbs the wall a little on the outside of the bend.
        let wide = runs * (0.74 + 0.025 * (v * 23.0).sin() + 0.012 * (v * 61.0).sin());
        let a = across * wide - 0.16 * (v / 0.3).min(1.0);
        let (at, side, up) = bore(0.36 * v);
        let deep = (1.0 - across.powi(4)).max(0.0);
        let waves = 0.007 * (v * 150.0 + 4.0 * across * across).sin()
            + 0.005 * (v * 83.0 + across * 9.0).sin()
            + 0.006 * (across * 13.0 + (v * 17.0).sin() * 2.0).sin();
        let r = BORE - 0.084 - deep * (0.022 + waves);
        let (s, c) = a.sin_cos();
        (at - MOUTH + side * (r * s) - up * (r * c), [u, v])
    });
    let run = works.mover(run, look, "cutting-run", MOUTH);
    let mut splash = Parts::new();
    splash.sheet(48, 10, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let edge = 1.0 + 0.10 * (3.0 * u * TAU).sin() + 0.06 * (7.0 * u * TAU + 1.0).sin();
        let r = 0.95 * (1.0 - v) * edge;
        let wave = 0.02 * ((1.0 - v) * 26.0).sin() * v;
        (Vec3::new(s * r, 0.012 + 0.02 * v + wave, c * r), [u, v])
    });
    let splash = works.mover(
        splash,
        look,
        "cutting-puddle",
        SPILL.with_y(0.0) + Vec3::Z * 0.62,
    );
    for node in [fall, run, splash] {
        works.unshaded(node);
    }
    Slide {
        chain,
        valve,
        fall,
        run,
        splash,
    }
}

/// How long the slide is, about, to where it goes into the hill.
pub const LONG: f32 = 38.0;

/// Where the middle of the slide goes: away from the mouth, round to the right, down and back.
pub fn course(share: f32) -> Vec3 {
    const M: Vec3 = MOUTH;
    const POINTS: [Vec3; 9] = [
        M,
        Vec3::new(M.x + 0.1, M.y - 0.1, M.z - 3.0),
        Vec3::new(M.x + 1.9, M.y - 0.5, M.z - 6.4),
        Vec3::new(M.x + 5.6, M.y - 1.1, M.z - 8.4),
        Vec3::new(M.x + 9.4, M.y - 2.0, M.z - 10.2),
        Vec3::new(M.x + 10.0, M.y - 3.0, M.z - 14.4),
        Vec3::new(M.x + 6.2, M.y - 4.0, M.z - 17.2),
        Vec3::new(M.x + 1.4, M.y - 5.2, M.z - 18.0),
        Vec3::new(M.x - 2.6, M.y - 7.0, M.z - 19.6),
    ];
    lawn::along(&POINTS, share)
}

/// The same with what is to its side and what is up there.
pub fn bore(share: f32) -> (Vec3, Vec3, Vec3) {
    let ahead = (course(share + 0.004) - course(share - 0.004)).normalize_or(Vec3::NEG_Z);
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    (course(share), side, side.cross(ahead))
}

/// A slanting beam from `a` to `b`.
fn strut(a: Vec3, b: Vec3) -> MeshData {
    let mut parts = Parts::new();
    let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X));
    parts.cuboid(Vec3::new(a.distance(b), 0.2, 0.05), a.midpoint(b), turn);
    parts.mesh()
}

/// The mouth of the slide: a flared collar of coral gelcoat, and the bore behind it.
fn mouth(works: &mut Works<'_>) {
    let m = works.m;
    let along = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    let mut collar = Parts::new();
    collar.turned(
        &[
            (BORE + 0.02, -0.5),
            (BORE + 0.05, -0.04),
            (BORE + 0.16, 0.03),
            (BORE + 0.22, 0.02),
            (BORE + 0.23, -0.03),
            (BORE + 0.12, -0.10),
            (BORE + 0.09, -0.5),
        ],
        56,
        MOUTH,
        along.inverse(),
    );
    works.fix(collar, m.coral, "cutting-mouth");
    // Inside, as far as one can look into it, and outside all the way. The sun comes through the wall.
    let mut inner = Parts::new();
    inner.sheet(48, 48, |u, v| {
        let (at, side, up) = bore(0.42 * v);
        let (s, c) = (u * TAU).sin_cos();
        // It comes out from behind the collar.
        let r = BORE + 0.05 * (1.0 - v / 0.05).max(0.0);
        let spot = at + (side * s + up * c) * r;
        (spot, [u * TAU * BORE, 0.42 * v * LONG])
    });
    let mut shines = m.coral.with_double_sided(true);
    if let Some(map) = shines.albedo_map {
        shines = shines.with_emissive_map(map).with_emissive(0.20);
    }
    works.fix(inner, shines, "cutting-bore");
    let mut outer = Parts::new();
    outer.sheet(40, 110, |u, v| {
        let (at, side, up) = bore(v);
        let (s, c) = (u * TAU).sin_cos();
        let joint = (v * LONG / 2.4).fract();
        let r = BORE + 0.09 + if joint < 0.05 { 0.06 } else { 0.0 };
        let spot = at + (side * -s + up * c) * r;
        (spot, [u * TAU * r, v * LONG])
    });
    works.trinket(outer, m.coral.with_double_sided(true), "cutting-tube");
    // The saddles it lies in.
    let mut saddle = Parts::new();
    for k in 0..9 {
        let (at, side, _) = bore(0.012 + 0.092 * k as f32);
        if at.y < 1.2 {
            continue;
        }
        for x in [-0.8, 0.8] {
            let foot = at + side * x;
            saddle.rod(foot.with_y(-0.3), foot.with_y(at.y - 0.55), 0.05, 12);
        }
        let low = at - Vec3::Y * (BORE + 0.14);
        saddle.rod(low - side * 0.82, low + side * 0.82, 0.045, 10);
    }
    works.trinket(saddle, m.white, "cutting-saddle");
    // Nobody walks in, and nothing is thrown in: the ride begins in front of the mouth.
    works.solid(
        Vec3::new(TOP_AT.0.x, TOP, MOUTH.z - 0.5),
        Vec3::new(TOP_AT.1.x, TOP + 2.6, MOUTH.z - 0.05),
    );
}

impl Slide {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.t(Bay::Tower);
        let open = room.chain();
        for (node, side) in self.chain.into_iter().zip([-1.0_f32, 1.0]) {
            if let Some(place) = scene.transform_mut(node) {
                // Each half swings down on its own end.
                place.rotation = tower::half(side, open);
            }
        }
        // It goes round with the take, whichever of its two handles is turned.
        let turned = Quat::from_rotation_z(-room.wheel(Bay::Tower));
        place(scene, self.valve, Pose3::new(VALVE, turned));
        let water = tower::water(t);
        for node in [self.fall, self.run, self.splash] {
            scene.set_visible(node, water > 0.02);
        }
        // It comes down as a sheet that grows, and runs a little: every moment has a shape of its own.
        let runs = (t * 7.0).sin() * 0.012;
        if let Some(place) = scene.transform_mut(self.fall) {
            place.scale = Vec3::new(0.35 + 0.65 * water, water.powf(0.3).max(0.05), 1.0 + runs);
            place.position = SPILL + Vec3::X * (0.4 * runs);
        }
        if let Some(place) = scene.transform_mut(self.run) {
            place.scale = Vec3::new(0.5 + 0.5 * water, 1.0 - 0.004 * (t * 5.0).sin(), 1.0);
        }
        if let Some(place) = scene.transform_mut(self.splash) {
            place.scale = Vec3::new(0.3 + 0.7 * water, 1.0 + 14.0 * runs, 0.3 + 0.7 * water);
        }
    }
}
