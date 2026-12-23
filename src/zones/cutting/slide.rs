//! The slide of the third take: its platform, its mouth, the water, the valve and the chain.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::lawn;
use super::mats::{Works, place, plank, slab};
use super::plan::{Bay, TOP, TOP_AT, WAY_OUT};
use super::state::Cutting;
use super::tower::{self, HOOK, PADLOCK, VALVE};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::zones::cinema::shash;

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
    let valve = pipe(works);
    let chain = chain(works);
    chair(works);

    // The water that does not fit into the slide comes down at the front.
    let look = StandardMaterial::refractive_glass(0xe6f6f5, 1.33, 0.05)
        .with_thickness(0.12)
        .with_double_sided(true)
        .with_clearcoat(1.0, 0.05)
        .with_emissive(0.04)
        .with_rim(0.5);
    let mut fall = Parts::new();
    fall.sheet(26, 60, |u, v| {
        // It falls outwards, gathers, and is torn into ropes further down.
        let drop = v;
        let x = (u - 0.5) * FALL * (1.0 - 0.34 * drop.powf(0.7));
        let ropes = 0.055 * drop * (u * 34.0 + 3.0 * (drop * 5.0).sin()).sin()
            + 0.03 * (u * 13.0 - drop * 9.0).sin() * drop;
        let out = 0.62 * drop.sqrt() + ropes;
        (Vec3::new(x, -drop * (TOP - 0.02), out), [u, v])
    });
    let fall = works.mover(fall, look, "cutting-fall", SPILL);
    // It lies in the bottom of the bore, and goes round the bend with it.
    let mut run = Parts::new();
    run.sheet(24, 150, |u, v| {
        let across = 2.0 * u - 1.0;
        let runs = 1.0 - (1.0 - v / 0.03).max(0.0).powi(2);
        let wide = runs * (0.30 + 0.05 * (v * 23.0).sin() + 0.02 * (v * 61.0).sin());
        let (at, side, up) = bore(0.36 * v);
        let deep = 1.0 - across * across;
        let waves = 0.010 * (v * 190.0 + 5.0 * across * across).sin()
            + 0.007 * (v * 83.0 + across * 9.0).sin()
            + 0.012 * (across * 11.0 + (v * 17.0).sin() * 2.0).sin();
        let low = -((BORE - 0.012).powi(2) - (wide * across).powi(2)).sqrt();
        let y = low + deep * (0.05 + waves);
        (at - MOUTH + side * (wide * across) + up * y, [u, v])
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

/// The pipe that feeds it, and the wheel of its valve.
fn pipe(works: &mut Works<'_>) -> NodeId {
    let mut pipe = Parts::new();
    let up = VALVE - Vec3::Z * 0.12;
    pipe.bent(
        &[
            Vec3::new(up.x, 0.0, up.z),
            Vec3::new(up.x, 2.0, up.z),
            up,
            up + Vec3::new(0.0, 0.75, 0.0),
            up + Vec3::new(-0.25, 1.15, 0.0),
            up + Vec3::new(-0.75, 1.15, 0.05),
            up + Vec3::new(-0.95, 0.95, 0.1),
        ],
        0.055,
        16,
    );
    for y in [-0.12, 0.12] {
        pipe.turned(
            &[(0.0, 0.0), (0.095, 0.0), (0.095, 0.03), (0.0, 0.03)],
            20,
            up + Vec3::Y * y,
            LEVEL,
        );
    }
    pipe.rod(up, VALVE + Vec3::Z * 0.02, 0.02, 10);
    works.trinket(pipe, works.m.white.with_color_hex(0x6fb0b4), "cutting-pipe");
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, tower::GRIP, 0.016);
    for k in 0..5 {
        let (s, c) = (TAU * k as f32 / 5.0).sin_cos();
        wheel.rod(Vec3::ZERO, Vec3::new(s, c, 0.0) * tower::GRIP, 0.009, 8);
    }
    wheel.bead(0.028, Vec3::ZERO, LEVEL);
    // One of its spokes has a knob, by which one sees how far round it is.
    wheel.rod(
        Vec3::Y * tower::GRIP,
        Vec3::new(0.0, tower::GRIP, 0.075),
        0.013,
        10,
    );
    let red = works.m.white.with_color_hex(0xc8321e);
    works.mover(wheel, red, "cutting-valve", VALVE)
}

/// The chain across the mouth: each half with its end at the origin and hanging along X, and the
/// padlock on the left one.
fn chain(works: &mut Works<'_>) -> [NodeId; 2] {
    let steel = plain(0xc8c4ba, 0.28, 0.9);
    [-1.0_f32, 1.0].map(|side| {
        let mut half = Parts::new();
        const LINKS: usize = 17;
        let far = tower::EYE.x;
        let at = |k: f32| {
            let u = k / LINKS as f32;
            Vec3::new(-side * far * u, -0.26 * (1.0 - (1.0 - u).powi(2)), 0.0)
        };
        for k in 0..LINKS {
            let (a, b) = (at(k as f32), at(k as f32 + 1.0));
            let along = (b - a).normalize_or(Vec3::X);
            let twist = if k % 2 == 0 { 0.4 } else { 0.4 + PI * 0.5 };
            let turn =
                Quat::from_axis_angle(along, twist) * Quat::from_rotation_arc(Vec3::X, along);
            let link: Vec<Vec3> = (0..=10)
                .map(|n| {
                    let (s, c) = (TAU * n as f32 / 10.0).sin_cos();
                    a.midpoint(b) + turn * Vec3::new(c * 0.039, s * 0.021, 0.0)
                })
                .collect();
            half.bent(&link, 0.0065, 6);
        }
        let end = Vec3::new(WAY_OUT.x + side * far, PADLOCK.y + tower::EYE.y, PADLOCK.z);
        if side < 0.0 {
            let lock = at(LINKS as f32) - Vec3::Y * 0.055;
            half.block(Vec3::new(0.085, 0.075, 0.032), 0.008, lock, LEVEL);
            half.bent(
                &[
                    lock + Vec3::new(-0.026, 0.03, 0.0),
                    lock + Vec3::new(-0.026, 0.07, 0.0),
                    lock + Vec3::new(0.0, 0.092, 0.0),
                    lock + Vec3::new(0.026, 0.07, 0.0),
                    lock + Vec3::new(0.026, 0.03, 0.0),
                ],
                0.007,
                8,
            );
        }
        // The eye it is fastened to.
        let mut eye = Parts::new();
        eye.ring(end, Vec3::X, 0.03, 0.008);
        eye.rod(end, end - Vec3::Z * 0.3, 0.014, 8);
        works.trinket(eye, steel, "cutting-eye");
        works.mover(half, steel, "cutting-chain", end)
    })
}

/// The lifeguard's chair, with the hook for the key.
fn chair(works: &mut Works<'_>) {
    let at = Vec3::new(4.95, 0.0, -3.15);
    let mut chair = Parts::new();
    let corner = |x: f32, z: f32, y: f32| {
        // The legs lean together.
        let k = 1.0 - 0.18 * y / 1.7;
        at + Vec3::new(x * 0.40 * k, y, z * 0.40 * k)
    };
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        chair.rod(corner(x, z, 0.0), corner(x, z, 1.72), 0.032, 10);
    }
    for k in 0..5 {
        let y = 0.28 + 0.29 * k as f32;
        chair.rod(corner(-1.0, 1.0, y), corner(1.0, 1.0, y), 0.02, 8);
        if k % 2 == 1 {
            for x in [-1.0, 1.0] {
                chair.rod(corner(x, -1.0, y), corner(x, 1.0, y), 0.018, 8);
            }
        }
    }
    chair.block(
        Vec3::new(0.62, 0.05, 0.56),
        0.015,
        at + Vec3::Y * 1.74,
        LEVEL,
    );
    chair.block(
        Vec3::new(0.62, 0.42, 0.04),
        0.015,
        at + Vec3::new(0.0, 2.10, -0.29),
        Quat::from_rotation_x(-0.16),
    );
    for x in [-0.31, 0.31] {
        chair.rod(
            at + Vec3::new(x, 1.75, 0.22),
            at + Vec3::new(x, 1.98, 0.22),
            0.016,
            8,
        );
        chair.rod(
            at + Vec3::new(x, 1.98, 0.25),
            at + Vec3::new(x, 1.98, -0.3),
            0.02,
            8,
        );
        chair.rod(
            at + Vec3::new(x * 0.95, 1.7, -0.27),
            at + Vec3::new(x * 0.95, 2.3, -0.35),
            0.018,
            8,
        );
    }
    works.trinket(chair, works.m.white, "cutting-chair");
    works.solid(at - Vec3::new(0.4, 0.0, 0.4), at + Vec3::new(0.4, 2.3, 0.4));
    let mut hook = Parts::new();
    let top = HOOK + Vec3::Y * 0.075;
    hook.bent(
        &[
            top + Vec3::new(0.03, 0.03, -0.2),
            top + Vec3::new(0.0, 0.02, -0.03),
            top + Vec3::new(0.0, -0.012, 0.0),
            top + Vec3::new(0.0, 0.015, 0.028),
        ],
        0.006,
        8,
    );
    works.trinket(hook, works.m.brass, "cutting-hook");
}

/// The key of the chain: large, of brass, on a red cork float, as keys are at a pool.
pub fn key(scene: &mut Scene, brass: StandardMaterial, home: Pose3) -> Item {
    let (key, float) = key_parts();
    let parts = vec![
        key.spawn(scene, brass, "cutting-key", home),
        float.spawn(scene, plain(0xd23a22, 0.6, 0.0), "cutting-key-float", home),
    ];
    Item {
        name: "key",
        parts,
        half: Vec3::new(0.07, 0.085, 0.03),
        home,
        mass: 0.12,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// Its brass and its float.
pub fn key_parts() -> (Parts, Parts) {
    let mut key = Parts::new();
    key.ring(Vec3::Y * 0.045, Vec3::Z, 0.032, 0.007)
        .rod(Vec3::Y * 0.014, Vec3::Y * -0.075, 0.0075, 12)
        .block(
            Vec3::new(0.034, 0.012, 0.008),
            0.002,
            Vec3::new(0.018, -0.066, 0.0),
            LEVEL,
        )
        .block(
            Vec3::new(0.026, 0.012, 0.008),
            0.002,
            Vec3::new(0.014, -0.046, 0.0),
            LEVEL,
        );
    let mut float = Parts::new();
    float
        .egg(
            Vec3::new(0.030, 0.052, 0.030),
            Vec3::new(-0.052, -0.02, 0.012),
            Quat::from_rotation_z(-0.4),
        )
        .bent(
            &[
                Vec3::new(0.0, 0.070, 0.0),
                Vec3::new(-0.03, 0.068, 0.010),
                Vec3::new(-0.036, 0.026, 0.012),
            ],
            0.0025,
            6,
        );
    (key, float)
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
