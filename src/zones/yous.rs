//! The Other Yous: the same room for everybody the player might be, each with a wall of their own for a
//! floor.
//!
//! A bare platform for now.

use relic::prelude::*;

use crate::interact::film::{Acts, Facts, Machine, Story};
use crate::neon::{Neon, Turns};
use crate::shared::Shared;
use crate::vision::{Bloom, Stuff, without_ghosts};
use crate::zone::{BuildCtx, BuildResult, Pose, Shot, Zone};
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
    hang(ctx, &mut zone)?;
    zone.post = without_ghosts(zone.post);
    zone.shots.extend([
        Shot::new(
            "rose",
            Vec3::new(2.0, 1.6, 2.0),
            Vec3::new(-13.0, 5.0, -8.0),
        ),
        Shot::new("dome", Vec3::new(0.0, 1.6, 6.0), Vec3::new(0.0, 14.0, -6.0)),
    ]);
    zone.script = zone.exits.first().map_or_else(Vec::new, walk_to);
    Ok(zone)
}

/// One of every kind of vision, all round the platform, until the room is built.
fn hang(ctx: &mut BuildCtx<'_>, zone: &mut Zone) -> BuildResult<()> {
    let mut neon = Neon::default();
    let stuff = Stuff::new(ctx, &mut zone.scene)?;
    let mut put =
        |bloom: &Bloom, thick: f32, every: usize, at: [f32; 3], turn: Quat, seconds: f32| {
            let place = Transform {
                rotation: turn,
                ..Transform::from_translation(Vec3::from_array(at))
            };
            let round = Vec3::Z;
            let turns = Turns { round, seconds };
            let look = (thick, every, 1.1);
            let (_, leading) = bloom.raise(&mut zone.scene, &mut neon, &stuff, look, place, turns);
            neon.shine(&mut zone.scene, &leading, 4, 40.0, 18.0);
        };
    let level = Quat::IDENTITY;
    for (i, seconds) in [84.0, -66.0].into_iter().enumerate() {
        let hue = 0.3 * i as f32;
        let tunnel = Bloom::tunnel(6.5, 14.0, 18, 0.25, (hue, hue + 0.3));
        put(
            &tunnel,
            0.03,
            1,
            [0.0, 3.0, -18.0 - 15.0 * i as f32],
            level,
            seconds,
        );
    }
    let funnel = Bloom::funnel(9.0, 16.0, 24, 0.3, (0.55, 1.2));
    put(&funnel, 0.04, 1, [0.0, 3.0, -42.0], level, 90.0);
    let rose = Bloom::rose(6.5, 24, (0.62, 1.05));
    put(
        &rose,
        0.03,
        1,
        [-13.0, 5.0, -8.0],
        Quat::from_rotation_y(0.9),
        100.0,
    );
    put(
        &rose,
        0.03,
        2,
        [13.0, 5.0, -8.0],
        Quat::from_rotation_y(-0.9),
        -100.0,
    );
    let dome = Bloom::dome(16.0, 36, (0.1, 0.7));
    put(
        &dome,
        0.05,
        1,
        [0.0, 6.0, 0.0],
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        120.0,
    );
    zone.animate = Some(Box::new(move |scene, time| neon.run(scene, time, 1.0)));
    Ok(())
}
