//! The Other Yous: the same room for everybody the player might be, each with a wall of their own for a
//! floor.
//!
//! A bare platform for now.

use relic::prelude::*;

use crate::interact::film::{Acts, Facts, Machine, Story};
use crate::neon::{Neon, Shape, Turns};
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Pose, Zone};
use crate::zones::platform::{HALF, Platform, walk_to};

/// What goes on here: nothing yet.
#[derive(Debug, Default)]
struct Yous;

impl Machine for Yous {
    fn reset(&mut self) {}

    fn restore(&mut self, _done: u8, _story: Story) {}

    fn step(&mut self, _dt: f32, _facts: &Facts<'_>, _acts: &mut Acts) {}
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut room = Platform::new(ctx, 0x05070f, 0x5a6a80)?;
    room.way_out(Vec3::new(0.0, 0.0, -HALF.y), Vec3::NEG_Z);
    let arrival = Pose::new(Vec3::new(0.0, 0.0, HALF.y - 1.6), 0.0);
    room.way_in(arrival);
    let mut zone = room.finish("Other Yous", arrival, &Shared::new(Yous));
    hang(&mut zone);
    zone.script = zone.exits.first().map_or_else(Vec::new, walk_to);
    Ok(zone)
}

/// One of every kind of neon, all round the platform, until the room is built.
fn hang(zone: &mut Zone) {
    let mut neon = Neon::default();
    let mut put =
        |shape: &Shape, thick: f32, at: [f32; 3], turn: Quat, round: Vec3, seconds: f32| {
            let place = Transform {
                rotation: turn,
                ..Transform::from_translation(Vec3::from_array(at))
            };
            neon.hang(
                &mut zone.scene,
                shape,
                thick,
                place,
                Turns { round, seconds },
            );
            neon.shine(&mut zone.scene, shape, 3, 30.0, 16.0);
        };
    let level = Quat::IDENTITY;
    // A tunnel past the way out, in three lengths that turn against each other.
    for (i, seconds) in [44.0, -36.0, 52.0].into_iter().enumerate() {
        let tunnel = Shape::tunnel(7.5, 9.0, 7, 12, 0.5, 0.3 * i as f32);
        let at = [0.0, 3.0, -17.0 - 10.0 * i as f32];
        put(&tunnel, 0.07, at, level, Vec3::Z, seconds);
    }
    let funnel = Shape::spiral(6.0, 5, 2.5, -14.0, 0.55);
    put(
        &funnel,
        0.09,
        [0.0, 3.0, -48.0],
        Quat::from_rotation_y(0.0),
        Vec3::Z,
        30.0,
    );
    let web = Shape::web(6.5, 16, 11, 0.7);
    put(
        &web,
        0.035,
        [-13.0, 5.0, -8.0],
        Quat::from_rotation_y(0.9),
        Vec3::Z,
        70.0,
    );
    let lattice = Shape::lattice([4, 4, 4], 1.7, 0.0);
    put(
        &lattice,
        0.05,
        [14.0, 6.0, -9.0],
        Quat::from_rotation_z(0.6),
        Vec3::Y,
        40.0,
    );
    let cage = Shape::cage(3.2, 0.5);
    put(
        &cage,
        0.06,
        [0.0, 11.5, -11.0],
        level,
        Vec3::new(0.3, 1.0, 0.1),
        -34.0,
    );
    zone.animate = Some(Box::new(move |scene, time| neon.run(scene, time, 1.0)));
}
