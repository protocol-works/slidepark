//! What a ride does to somebody who wears the headset: it carries them along and turns them with
//! its course, about the vertical, and that is all.

use std::path::PathBuf;

use relic::prelude::*;
use slidepark::app::playthrough::{Playthrough, Route, TICK};
use slidepark::bake::BakeQuality;
use slidepark::files::Files;
use slidepark::game::Mode;
use slidepark::links::{AWAY, BACK, MATINEE};
use slidepark::script::wrap_angle;
use slidepark::world::{LoadOptions, World};

use crate::rig::{Head, Rig};

/// What the space the player sits in goes through on one ride.
#[derive(Clone, Copy, Debug, Default)]
struct Felt {
    /// How far its upright is off the vertical at most, in radians.
    tilt: f32,
    /// The fastest it turns, in radians per second, and how suddenly it begins to, per second.
    turns: f32,
    starts: f32,
    /// How far the picture of the flat game is tilted at most, which must not get through.
    camera: f32,
    /// How far it jumps in a tick at most, in metres.
    jumps: f32,
}

fn ride(link: usize) -> Felt {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-vr-hands-tests"),
        only_link: Some(link),
        max_texels: Some(64 * 64),
        files: Files::disk(&assets),
        ..LoadOptions::default()
    })
    .expect("the ride loads");
    let mut run = Playthrough::new(world, Route::Link(link)).expect("starts");
    let mut rig: Option<Rig> = None;
    let mut felt = Felt::default();
    let mut before: Option<(Vec3, f32, f32)> = None;
    let mut come_so_far = 0.0;
    loop {
        let done = run.advance().expect("the ride goes on").done;
        if !matches!(run.game.mode(), Mode::Ride { .. }) {
            if done {
                return felt;
            }
            continue;
        }
        // Without the room it leads to it begins again from the top.
        let come = run.game.ride_progress().unwrap_or_default();
        if come < come_so_far {
            return felt;
        }
        come_so_far = come;
        let camera = run.game.view(1.0).expect("a view").camera;
        let way = camera.target - camera.eye;
        let origin = rig
            .get_or_insert_with(|| Rig::along(way, Head::default()))
            .origin(camera.eye, way, true);
        let up = origin.orientation * Vec3::Y;
        felt.tilt = felt.tilt.max(up.angle_between(Vec3::Y));
        let side = way.cross(camera.up).normalize_or(Vec3::X);
        felt.camera = felt.camera.max(side.y.abs().min(1.0).asin());
        let ahead = origin.orientation * Vec3::NEG_Z;
        let yaw = (-ahead.x).atan2(-ahead.z);
        if let Some((at, was, turned)) = before {
            let turns = wrap_angle(yaw - was) / TICK;
            felt.turns = felt.turns.max(turns.abs());
            felt.starts = felt.starts.max((turns - turned).abs() / TICK);
            felt.jumps = felt.jumps.max(at.distance(origin.position));
            before = Some((origin.position, yaw, turns));
        } else {
            before = Some((origin.position, yaw, 0.0));
        }
        if done {
            return felt;
        }
    }
}

#[test]
fn no_ride_of_the_third_lap_tilts_or_spins_the_player() {
    // What the slides of the first lap do, which are known to be ridden well.
    let known = ride(0);
    println!("first slide: {known:?}");
    let mut bad = Vec::new();
    for link in [MATINEE].into_iter().chain(AWAY).chain(BACK) {
        let felt = ride(link);
        println!("ride {link}: {felt:?}");
        if felt.tilt > 1e-3
            || felt.turns > known.turns.max(1.6) * 1.1
            || felt.jumps > 0.4
        {
            bad.push((link, felt));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
