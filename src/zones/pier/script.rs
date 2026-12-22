//! How the Pier is played, for the scripted playthrough: the way somebody would who has understood it.

use relic::prelude::*;

use super::plan::{BALL, CRATE, HOOK, LANTERN, MOON, POT, SEAM, SHEET, WIND, landing};
use super::shell::LIP;
use crate::script::Step;
use crate::zone::Shot;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Where the player lands.
pub const ARRIVAL: Vec3 = Vec3::new(LIP.x, 0.0, LIP.z - 2.4);

/// From the arrival to the open sky.
pub fn solve() -> Vec<Step> {
    use Step::{Film, Goggles, Interact, LookAt, Shot, Throw, Wait, WalkTo, Wind};
    let up = [0, 1, 2, 3].map(landing);
    let mut steps = vec![
        LookAt(v(0.0, 1.6, 0.0)),
        Wait(1.6),
        Shot("today"),
        Goggles,
        Wait(1.2),
        Shot("film-arrival"),
        // Things that are only there to be played with: a storm on a sheet of steel,
        WalkTo(v(6.4, 0.0, 16.0)),
        LookAt(SHEET),
        Wait(0.4),
        Shot("thunder-sheet"),
        Interact,
        Wait(0.6),
        Interact,
        Film {
            name: "storm",
            frames: 12,
            every: 0.3,
        },
        WalkTo(v(4.7, 0.0, 16.4)),
        LookAt(v(-1.2, 3.9, -10.0)),
        Wait(0.35),
        Shot("bolt"),
        Wait(1.7),
        Shot("rain"),
        WalkTo(v(2.4, 0.0, 16.4)),
        // fish of plywood, by a pot of paint that never went grey,
        WalkTo(v(4.3, 0.0, 14.4)),
        LookAt(CRATE + v(0.0, 1.1, 0.0)),
        Wait(0.6),
        Shot("fish-flat"),
        Interact,
        Wait(0.4),
        WalkTo(v(1.35, 0.0, 13.3)),
        LookAt(POT + v(0.1, 0.75, 0.0)),
        Wait(0.4),
        Shot("pot"),
        Film {
            name: "fish",
            frames: 22,
            every: 0.25,
        },
        Throw,
        Wait(0.95),
        Shot("fish-dives"),
        Wait(1.15),
        Shot("fish-splash"),
        Wait(2.1),
        Shot("fish-leaps"),
        Wait(0.8),
        WalkTo(v(0.2, 0.0, 12.6)),
        WalkTo(v(0.2, 0.0, 9.6)),
        WalkTo(v(0.5, 0.0, 8.7)),
        LookAt(POT),
        Wait(0.6),
        Shot("fish-swims"),
        WalkTo(v(0.3, 0.0, 9.6)),
        WalkTo(v(0.3, 0.0, 12.8)),
        // and a drum that makes wind.
        WalkTo(v(-4.6, 0.0, 15.6)),
        LookAt(WIND + v(0.86, 0.0, 0.0)),
        Wait(0.4),
        Shot("wind-machine"),
        Wind {
            turns: -7.0,
            seconds: 5.0,
        },
        LookAt(v(1.0, 4.6, -4.0)),
        Wait(0.2),
        Shot("wind-blows"),
        // The hook is empty, and somebody looks at it.
        WalkTo(v(-1.2, 0.0, 13.6)),
        LookAt(HOOK),
        Wait(0.6),
        Shot("hook-empty"),
        Goggles,
        Wait(0.7),
        WalkTo(v(-1.9, 0.0, 12.9)),
        LookAt(HOOK),
        Shot("hook-today"),
        Interact,
        Wait(0.5),
        Goggles,
        Wait(0.8),
        WalkTo(v(-1.5, 0.0, 7.7)),
        LookAt(v(1.9, -0.6, 4.2)),
        Shot("buoy-in-hand"),
        Film {
            name: "flood",
            frames: 14,
            every: 0.7,
        },
        Throw,
        Wait(3.4),
        Shot("water"),
        Wait(3.6),
        LookAt(v(0.9, -0.2, 0.0)),
        Wait(7.0),
        Shot("boat"),
        // On the way to it the boards have their colour, where somebody plays with nothing: today the
        // ball lies there.
        WalkTo(v(-1.2, 0.0, 6.2)),
        LookAt(BALL),
        Wait(0.8),
        Shot("ball-shows-through"),
        Goggles,
        Wait(0.6),
        LookAt(BALL),
        Shot("ball-today"),
        WalkTo(v(-1.3, 0.0, 5.3)),
        LookAt(BALL),
        Interact,
        Wait(0.4),
        Goggles,
        Wait(0.8),
        Shot("ball-in-1936"),
        WalkTo(v(-0.95, 0.0, 2.3)),
        LookAt(v(1.6, 1.4, -0.2)),
        Shot("jetty-end"),
        WalkTo(v(0.55, 0.0, 2.3)),
        LookAt(LANTERN),
        Wait(1.8),
        Shot("ferry"),
        Wait(5.2),
        WalkTo(landing(0) + v(0.2, 0.0, 0.0)),
        LookAt(LANTERN),
        Wait(0.6),
        Shot("lighthouse-grey"),
        Interact,
        Wait(1.4),
        Shot("lighthouse-warm"),
        // The first wave.
        LookAt(v(-1.0, 0.0, 6.0)),
        Film {
            name: "sea",
            frames: 12,
            every: 0.7,
        },
        Wait(3.4),
        Shot("sea-turns"),
        Wait(3.0),
        Shot("sea-real"),
        LookAt(v(-0.6, 1.0, -11.0)),
        Wait(0.6),
        Shot("moon-path"),
        LookAt(MOON),
        Wait(3.6),
        Shot("beam-on-moon"),
        Interact,
        Film {
            name: "moon-covered",
            frames: 9,
            every: 0.13,
        },
        Wait(1.5),
        Shot("moon-in-hand"),
    ];
    // The way up; the sea comes along.
    steps.extend([
        Film {
            name: "tide",
            frames: 14,
            every: 1.1,
        },
        WalkTo(up[0]),
        WalkTo(up[1]),
        LookAt(v(1.6, 0.4, -2.4)),
        Wait(1.6),
        Shot("landing-one"),
        WalkTo(up[2]),
        LookAt(v(0.0, 2.0, -9.0)),
        Wait(1.6),
        Shot("landing-two"),
        // One glance back down the flight: it is following.
        LookAt(v(6.1, 1.2, -1.6)),
        Wait(0.6),
        Shot("landing-two-down"),
        WalkTo(up[3]),
        LookAt(v(-4.0, 3.0, 4.0)),
        Wait(2.6),
        Shot("landing-top"),
        LookAt(v(0.9, 3.9, -6.0)),
        Wait(4.0),
        Shot("boat-at-top"),
        WalkTo(v(0.95, 0.0, -6.05)),
        Wait(1.4),
        LookAt(SEAM),
        Wait(5.6),
        Shot("seam"),
        LookAt(v(1.2, 3.4, 4.0)),
        Wait(0.6),
        Shot("from-the-bridge"),
        LookAt(SEAM),
        Wait(0.4),
        Film {
            name: "sky",
            frames: 14,
            every: 0.3,
        },
        Throw,
        Wait(1.2),
        Shot("moon-flies"),
        Wait(1.6),
        Shot("sky-tears"),
        Wait(3.0),
        LookAt(v(-1.2, 5.6, -9.0)),
        Shot("ball-in-the-sky"),
        WalkTo(v(0.9, 0.0, -13.4)),
        LookAt(v(0.9, 4.6, -17.4)),
        Wait(1.0),
        Shot("reel"),
        WalkTo(v(0.9, 0.0, -14.8)),
        LookAt(v(1.3, 5.0, -19.0)),
        Wait(0.7),
        Shot("behind"),
        WalkTo(v(1.0, 0.0, -17.3)),
        LookAt(v(-0.1, 5.5, -14.7)),
        Wait(0.7),
        Shot("back-of-the-sky"),
        LookAt(v(0.9, 5.0, -19.0)),
        WalkTo(v(0.9, 0.0, -15.2)),
        LookAt(v(1.3, 5.0, -19.0)),
        Wait(0.5),
        // Today the way is open as well.
        Goggles,
        Wait(0.9),
        Shot("behind-today"),
        LookAt(v(0.6, 0.6, 4.0)),
        Shot("today-from-above"),
        Goggles,
        Wait(0.6),
    ]);
    steps
}

/// Out through the sky.
pub fn script(exit: Vec3) -> Vec<Step> {
    vec![
        Step::WalkTo(v(0.9, 0.0, -13.2)),
        Step::WalkTo(v(0.9, 0.0, -16.2)),
        Step::WalkTo(exit),
    ]
}

/// The pictures for `--shots`, all of them of today.
pub fn shots() -> Vec<Shot> {
    vec![
        Shot::new("hall", v(-3.4, 1.7, 17.6), v(1.2, 1.4, -4.0)).with_fov(70.0),
        Shot::new("tank", v(-7.0, 0.4, 0.0), v(4.0, 1.4, -4.0)).with_fov(66.0),
        Shot::new("above", v(1.4, 6.0, -5.6), v(-0.6, -0.4, 8.0)).with_fov(70.0),
    ]
}
