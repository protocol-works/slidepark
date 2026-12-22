//! All six rides, built.

use relic::prelude::*;

use super::super::rail::{Rail, Rider};
use super::super::{AWAY, BACK, LINKS, Link};
use crate::assets::Assets;
use crate::input::Input;
use crate::zone::BuildCtx;

fn built(index: usize) -> Link {
    let mut assets = Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "links",
    };
    (LINKS[index].build)(&mut ctx).expect("the ride builds")
}

fn all() -> impl Iterator<Item = (&'static str, Link)> {
    AWAY.into_iter()
        .chain(BACK)
        .map(|index| (LINKS[index].name, built(index)))
}

/// Seconds from the top to the bottom of `rail`, and the least and the greatest pace.
fn ridden(link: &Link, rail: &Rail) -> (f32, f32, f32) {
    let mut rider = Rider::new(&link.ride);
    let (mut seconds, mut slow, mut fast) = (0.0, f32::MAX, 0.0_f32);
    while !rider.finished(rail) && seconds < 60.0 {
        rider.step(1.0 / 60.0, &Input::default(), rail, &link.ride);
        seconds += 1.0 / 60.0;
        slow = slow.min(rider.speed);
        fast = fast.max(rider.speed);
    }
    (seconds, slow, fast)
}

#[test]
fn a_ride_is_short_and_the_view_never_tilts() {
    for (name, link) in all() {
        let (seconds, slow, fast) = ridden(&link, &link.rail);
        println!("{name}: {seconds:.1} s, {slow:.1} to {fast:.1} m/s");
        // The bends into the rooms add some three seconds.
        assert!((9.0..18.5).contains(&seconds), "{name}: {seconds} s");
        assert!(fast < 10.0, "{name}: {fast} m/s");
        let mut rider = Rider::new(&link.ride);
        let mut askew = 0.0_f32;
        while !rider.finished(&link.rail) {
            rider.step(1.0 / 60.0, &Input::default(), &link.rail, &link.ride);
            let camera = rider.camera(&link.rail, &link.ride, 1.6);
            let side = (camera.target - camera.eye).cross(camera.up).normalize();
            // The last metres are those of the bends that join a ride to its room.
            if rider.s < link.rail.length() - 3.0 {
                askew = askew.max(side.y.abs());
            }
        }
        // The camera stands square to the slope, so a look round a bend that falls is a little
        // askew: two and a half degrees at most.
        assert!(askew < 0.044, "{name}: tilted by {askew}");
    }
}

/// How far the nearest triangle of `mesh` is from the line of the eye between two places.
fn blocks(mesh: &MeshData, world: Mat4, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let ray = Ray::new(from, way.normalize());
    mesh.raycast_world(&ray, world, true)
        .is_some_and(|hit| hit.distance < way.length())
}

/// Nothing that stands still is ever in the rider's way, a head and shoulders wide.
#[test]
fn nothing_stands_in_the_way() {
    for (name, link) in all() {
        let scene = &link.scene;
        for entry in scene.meshes() {
            let node = scene
                .graph()
                .node(entry.node)
                .map_or("", |n| n.name.as_str());
            // What moves out of the way or goes along, what is no more than light, and the dark
            // plugs that are taken out when the ride is joined to its rooms.
            if [
                "trolley",
                "waiter",
                "tube-",
                "light-",
                "film-burns",
                "guest-",
                // These have a test of their own.
                "cut-",
            ]
            .iter()
            .any(|moves| node.starts_with(moves))
            {
                continue;
            }
            let mesh = entry.geometry.to_mesh_data();
            let world = scene.world_matrix(entry.node);
            let steps = (link.rail.length() / 0.8) as u32;
            for i in 1..steps {
                let s = i as f32 * 0.8;
                let (a, b) = (link.rail.position(s), link.rail.position(s + 0.8));
                let (_, right, up) = link.rail.level_frame(s);
                for (z, y) in [(0.0, 0.27), (0.35, 0.1), (-0.35, 0.1), (0.0, -0.45)] {
                    let off = right * z + up * y;
                    assert!(
                        !blocks(&mesh, world, a + off, b + off),
                        "{name}: {node} at {s:.1} m"
                    );
                }
            }
        }
    }
}

/// The sounds along these rides are placed in metres along the straight, as things are here.
#[test]
fn the_rides_are_as_long_as_their_sounds_take_them_to_be() {
    let long = |name: &str| match name {
        "film-house-pier" => Some(70.0),
        "corridor-house-hotel" => Some(75.0),
        "beam-pier-house" | "beam-hotel-house" => Some(63.0),
        "beam-miniature-house" => Some(57.0),
        _ => None,
    };
    let mut seen = 0;
    for (name, link) in all() {
        let Some(long) = long(name) else { continue };
        let (is, heard) = (link.rail.length(), crate::audio::passing::course(long));
        assert!(
            (is - heard).abs() < 1.0,
            "{name}: {is:.1} m, not {heard:.1} m"
        );
        seen += 1;
    }
    assert_eq!(seen, 5);
}
