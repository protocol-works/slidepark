//! The yard outside the doors: setts, the tracks running on, tram poles, scrub, and the valley
//! beyond as a painted backdrop.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Emit, Part, Rng, Stage};
use super::nature::{SAPLING, weed};
use super::{DOOR_HALF, HALF_L, Mats, TRACKS, WALL_T};

/// What shuts the doorway of the track at `track`.
pub(super) fn doorway(track: f32) -> (Vec3, Vec3) {
    let z = -HALF_L - WALL_T;
    (
        Vec3::new(track - DOOR_HALF - 0.2, 0.0, z - 0.3),
        Vec3::new(track + DOOR_HALF + 0.2, 7.0, z + 0.12),
    )
}

/// Builds the yard outside the doors: setts, the tracks running on, tram poles, a thicket,
/// and the valley as a painted backdrop. Also closes the doorways to the player.
/// Returns the meshes of that backdrop, those of the scrub, and the ground.
pub(super) fn build(stage: &mut Stage, mats: &Mats) -> [Vec<NodeId>; 3] {
    let mut ground = Part::new();
    let mut weeds = Part::new();
    let mut rust = Part::new();
    let mut wire = Part::new();
    let mut backdrop = Part::new();
    let mut rng = Rng::new(808);
    let z0 = -HALF_L - WALL_T;
    ground.quad(
        [
            Vec3::new(-60.0, -0.004, z0 + 0.02),
            Vec3::new(60.0, -0.004, z0 + 0.02),
            Vec3::new(60.0, -0.004, -95.0),
            Vec3::new(-60.0, -0.004, -95.0),
        ],
        [
            Vec2::new(-60.0, z0),
            Vec2::new(60.0, z0),
            Vec2::new(60.0, -95.0),
            Vec2::new(-60.0, -95.0),
        ],
    );
    // Tall grass and saplings closing in on the tracks; a wall of it straight outside so the
    // doorway reads as overgrown rather than barred.
    for _ in 0..760 {
        let z = z0 - 0.3 - rng.f().powf(1.6) * 50.0;
        let x = rng.jitter(26.0);
        let on_track = TRACKS.iter().any(|t| (x - t).abs() < 0.95);
        let near = z > z0 - 9.0;
        if on_track && !near && rng.chance(0.75) {
            continue;
        }
        let tall = rng.chance(0.14);
        let height = if tall {
            rng.range(2.4, 5.5)
        } else {
            rng.range(0.5, 1.5)
        };
        let kind = if tall {
            SAPLING
        } else {
            (rng.f() * 4.0) as usize
        };
        if on_track && height > 1.2 {
            continue;
        }
        weed(&mut weeds, Vec3::new(x, 0.0, z), height, kind, &mut rng);
    }
    // Scrub: hazel and elder closing in from both sides, and taller trees further out that
    // stand dark against the evening sky.
    let mut scrub = Part::new();
    let mut bush = |at: Vec3, size: f32, rng: &mut Rng| {
        let yaw = rng.f() * PI;
        for turn in [0.0, PI * 0.5] {
            let (s, c) = (yaw + turn).sin_cos();
            let flip = if rng.chance(0.5) { -1.0 } else { 1.0 };
            scrub.card(
                at + Vec3::Y * (size * 0.47),
                Vec3::new(c, 0.0, s) * size * 0.53 * flip,
                Vec3::Y * size * 0.5,
                [0.0, 0.0, 1.0, 1.0],
            );
        }
    };
    for _ in 0..40 {
        let z = z0 - 7.0 - rng.f().powf(1.3) * 38.0;
        let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
        let near = if z > z0 - 22.0 { 10.5 } else { 7.4 };
        let x = side * (near + rng.f() * 2.6 + rng.f().powi(2) * 20.0);
        bush(Vec3::new(x, 0.0, z), rng.range(1.8, 4.6), &mut rng);
    }
    for _ in 0..22 {
        let z = z0 - 22.0 - rng.f() * 34.0;
        let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
        let x = side * rng.range(9.0, 34.0);
        bush(Vec3::new(x, 0.0, z), rng.range(7.0, 13.0), &mut rng);
    }
    let scrub = stage.emit(scrub, mats.shrub, Emit::GHOST);
    // Tram poles with bracket arms.
    for (x, z, lean) in [
        (-5.6_f32, -27.0_f32, 0.03_f32),
        (5.9, -36.0, -0.06),
        (-5.4, -45.0, 0.1),
    ] {
        let foot = Vec3::new(x, 0.0, z);
        let top = foot + Vec3::new(lean * 7.0, 7.2, 0.0);
        rust.tube(foot, top, 0.11, 0.07, 10, true);
        let arm = top - Vec3::Y * 0.9;
        let reach = Vec3::new(-x.signum() * 3.4, 0.25, 0.0);
        rust.rod(arm, arm + reach, 0.03, 6);
        rust.rod(top - Vec3::Y * 0.1, arm + reach * 0.8, 0.012, 5);
        wire.rod(arm + reach, arm + reach - Vec3::Y * 0.9, 0.012, 5);
    }
    // The valley: a curved backdrop far beyond, lit by its own picture.
    let centre = Vec3::new(0.0, 0.0, -HALF_L);
    let radius = 88.0;
    let (height, horizon) = (58.0, 0.46);
    let sweep = 1.25;
    // The sun in the picture sits right of centre; turn the arc so it lies under the real one.
    let turn = 0.05;
    const STEPS: u32 = 24;
    for i in 0..STEPS {
        let a = |k: u32| -sweep * 0.5 + sweep * k as f32 / STEPS as f32 + turn;
        let at = |k: u32, y: f32| centre + Vec3::new(a(k).sin() * radius, y, -a(k).cos() * radius);
        let top = 1.5 + height * horizon;
        let bottom = top - height;
        let u = |k: u32| k as f32 / STEPS as f32;
        backdrop.quad(
            [at(i, bottom), at(i + 1, bottom), at(i + 1, top), at(i, top)],
            [
                Vec2::new(u(i), 1.0),
                Vec2::new(u(i + 1), 1.0),
                Vec2::new(u(i + 1), 0.0),
                Vec2::new(u(i), 0.0),
            ],
        );
    }
    // Leaf mould and moss over the setts, thickest against the shed.
    let mut litter = Part::new();
    for _ in 0..150 {
        let z = z0 - 0.2 - rng.f().powf(1.5) * 34.0;
        let x = rng.jitter(13.0);
        let size = rng.range(0.8, 2.2);
        let (s, c) = (rng.f() * 2.0 * PI).sin_cos();
        litter.card(
            Vec3::new(x, 0.012 + rng.f() * 0.01, z),
            Vec3::new(c, 0.0, s) * size,
            Vec3::new(s, 0.0, -c) * size,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    stage.emit(litter, mats.leaves, Emit::GHOST.no_mirror());
    // A screen across the far yard that only the sun sees (it faces away from the shed, so it
    // is never drawn from inside). It keeps the sun off the doorways and the near yard: the
    // light shafts would otherwise fill the whole view out of the doors with glare. The sun on
    // the floor inside the doors is baked from two lamps instead (see `door_suns`).
    let mut screen = Part::new();
    let (sz, top) = (z0 - 25.0, 18.6);
    screen.quad_facing(
        [
            Vec3::new(-45.0, 0.0, sz),
            Vec3::new(45.0, 0.0, sz),
            Vec3::new(45.0, top, sz),
            Vec3::new(-45.0, top, sz),
        ],
        [Vec2::ZERO; 4],
        Vec3::NEG_Z,
    );
    stage.emit(screen, mats.black, Emit::PROP);
    // Nobody walks out: the way on is the tram. The second doorway is shut by the film set, for it lets the late tram out.
    let (from, to) = doorway(TRACKS[0]);
    stage.solid(from, to);
    let ground = stage.emit(ground, mats.setts, Emit::GHOST.no_mirror());
    stage.emit(weeds, mats.weeds, Emit::GHOST.no_mirror());
    stage.emit(rust, mats.rust, Emit::GHOST);
    stage.emit(wire, mats.wire, Emit::GHOST.no_mirror());
    [stage.emit(backdrop, mats.valley, Emit::GHOST), scrub, ground]
}
