//! Terminus, where the last lap comes back to.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, Timed, t};
use super::{Voice, voice};
use Anchor::Used;

/// The beat of a step of the stair, on a note of its own.
const fn beat(name: &'static str, note: &'static [Timed]) -> Voice {
    voice(name, 7.0, note).spaced(0.12)
}

/// A row of lamps that comes on overhead.
const fn row(name: &'static str, note: &'static [Timed]) -> Voice {
    voice(name, 16.0, note).spaced(0.2)
}

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // The spring of the trolley pole lets go, and it nods until it hangs still.
    voice(
        "terminus-pole",
        5.0,
        &[
            t(0.0, LeverClank, Used, 0.32).at_rate(0.8),
            t(0.25, BarrierCreak, Used, 0.8).at_rate(0.75),
            t(0.9, BoardTwang, Used, 0.8).at_rate(0.6),
        ],
    ),
    // What it caught knocks against the iron, politely.
    voice(
        "terminus-knock",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.6).at_rate(0.8),
            t(0.32, GlassClink, Used, 0.5).at_rate(0.84),
        ],
    )
    .spaced(3.0),
    voice(
        "terminus-diamond",
        2.5,
        &[
            t(0.0, GlassClink, Used, 0.7).at_rate(1.5),
            t(0.18, GlassClink, Used, 0.6).at_rate(1.9),
            t(0.4, FilmOn, Used, 0.5).at_rate(1.3),
        ],
    ),
    // The jellyfish answer whoever comes near, each on a note of its own.
    voice(
        "terminus-jelly-low",
        9.0,
        &[
            t(0.0, WhaleAnswer, Used, 0.35).at_rate(1.45),
            t(0.25, BellRing, Used, 0.22).at_rate(0.52),
        ],
    )
    .spaced(1.5),
    voice(
        "terminus-jelly-mid",
        9.0,
        &[
            t(0.0, WhaleAnswer, Used, 0.32).at_rate(1.74),
            t(0.25, BellRing, Used, 0.20).at_rate(0.62),
        ],
    )
    .spaced(1.5),
    voice(
        "terminus-jelly-high",
        9.0,
        &[
            t(0.0, WhaleAnswer, Used, 0.30).at_rate(2.0),
            t(0.25, BellRing, Used, 0.18).at_rate(0.70),
        ],
    )
    .spaced(1.5),
    voice(
        "terminus-basket",
        8.0,
        &[
            t(0.0, BarrierCreak, Used, 0.6).at_rate(1.1),
            t(0.6, HoistChain, Used, 0.35).at_rate(0.7),
            t(1.9, BarrierCreak, Used, 0.7).at_rate(0.6),
            t(3.8, ImpactMetal, Used, 0.23).at_rate(0.6),
        ],
    ),
    // A step comes off the ground, and one finds its place.
    voice(
        "terminus-rises",
        3.0,
        &[t(0.0, TimberLaid, Used, 0.4).at_rate(1.5)],
    ),
    voice(
        "terminus-step",
        3.5,
        &[
            t(0.0, ImpactWood, Used, 0.8).at_rate(0.7),
            t(0.04, GlassClink, Used, 0.3).at_rate(0.6),
        ],
    ),
    // On its way up the stair counts, and the landing is the last note.
    beat(
        "terminus-beat-1",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(0.75),
            t(0.0, ToyClick, Used, 0.35).at_rate(0.8),
        ],
    ),
    beat(
        "terminus-beat-2",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(0.844),
            t(0.0, ToyClick, Used, 0.35).at_rate(0.85),
        ],
    ),
    beat(
        "terminus-beat-3",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(0.945),
            t(0.0, ToyClick, Used, 0.35).at_rate(0.9),
        ],
    ),
    beat(
        "terminus-beat-4",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(1.0),
            t(0.0, ToyClick, Used, 0.35).at_rate(0.95),
        ],
    ),
    beat(
        "terminus-beat-5",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(1.125),
            t(0.0, ToyClick, Used, 0.35).at_rate(1.0),
        ],
    ),
    beat(
        "terminus-beat-6",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(1.26),
            t(0.0, ToyClick, Used, 0.35).at_rate(1.05),
        ],
    ),
    beat(
        "terminus-beat-7",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(1.414),
            t(0.0, ToyClick, Used, 0.35).at_rate(1.1),
        ],
    ),
    beat(
        "terminus-beat-8",
        &[
            t(0.0, BellRing, Used, 0.3).at_rate(1.5),
            t(0.0, ToyClick, Used, 0.35).at_rate(1.15),
        ],
    ),
    beat(
        "terminus-beat-9",
        &[
            t(0.0, BellRing, Used, 0.55).at_rate(2.0),
            t(0.0, ToyClick, Used, 0.35).at_rate(1.2),
        ],
    ),
    // Stopped too early it strains upwards, too late it sags.
    voice(
        "terminus-early",
        3.5,
        &[
            t(0.1, BarrierCreak, Used, 0.7).at_rate(1.25),
            t(0.95, ImpactWood, Used, 0.4).at_rate(0.8),
        ],
    ),
    voice(
        "terminus-late",
        3.5,
        &[
            t(0.1, BarrierCreak, Used, 0.5).at_rate(0.75),
            t(0.95, ImpactWood, Used, 0.4).at_rate(0.6),
        ],
    ),
    voice(
        "terminus-lid",
        4.0,
        &[t(0.0, ImpactWood, Used, 0.9).at_rate(0.5)],
    ),
    // The great clock has heard something.
    voice(
        "terminus-stroke",
        18.0,
        &[t(0.0, BellToll, Used, 0.35).at_rate(1.0)],
    )
    .spaced(1.0),
    // The hall over it: a row of lamps after the other, each a little higher.
    row(
        "terminus-row-0",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.7),
            t(0.03, GlassClink, Used, 0.35).at_rate(0.62),
        ],
    ),
    row(
        "terminus-row-1",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.76),
            t(0.03, GlassClink, Used, 0.35).at_rate(0.698),
        ],
    ),
    row(
        "terminus-row-2",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.82),
            t(0.03, GlassClink, Used, 0.35).at_rate(0.786),
        ],
    ),
    row(
        "terminus-row-3",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.88),
            t(0.03, GlassClink, Used, 0.35).at_rate(0.886),
        ],
    ),
    row(
        "terminus-row-4",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.94),
            t(0.03, GlassClink, Used, 0.35).at_rate(0.997),
        ],
    ),
    row(
        "terminus-row-5",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(1.0),
            t(0.03, GlassClink, Used, 0.35).at_rate(1.123),
        ],
    ),
    row(
        "terminus-row-6",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(1.06),
            t(0.03, GlassClink, Used, 0.35).at_rate(1.265),
        ],
    ),
    row(
        "terminus-row-7",
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(1.12),
            t(0.03, GlassClink, Used, 0.35).at_rate(1.424),
        ],
    ),
    // What a visit brings comes up out of the cloud.
    voice(
        "terminus-comes-up",
        30.0,
        &[
            t(0.0, TitleWhoosh, Used, 0.8).at_rate(0.5),
            t(0.2, Castors, Used, 0.5).at_rate(0.5),
            t(3.4, GrateDrag, Used, 0.20).at_rate(0.5),
            t(6.2, ImpactWood, Used, 0.5).at_rate(0.5),
        ],
    )
    .spaced(5.0),
    voice(
        "terminus-hatch",
        4.0,
        &[
            t(0.0, HoistChain, Used, 0.27).at_rate(1.4),
            t(0.0, KnifeSwitch, Used, 0.27).at_rate(0.8),
            t(0.15, BarrierCreak, Used, 0.8).at_rate(0.9),
            t(1.3, ImpactMetal, Used, 0.35).at_rate(0.55),
        ],
    ),
    // Half an ice cream on a cobble.
    voice(
        "terminus-scoop",
        1.5,
        &[
            t(0.0, ImpactSoft, Used, 0.6).at_rate(1.5),
            t(0.03, SplashSmall, Used, 0.12).at_rate(1.9),
        ],
    ),
    // It pulls at the lid, and somebody stands on that.
    voice(
        "terminus-strain",
        3.0,
        &[
            t(0.0, HoistChain, Used, 0.23).at_rate(1.2),
            t(0.15, BarrierCreak, Used, 0.6).at_rate(0.7),
        ],
    ),
    // Leaf over leaf.
    voice(
        "terminus-iris",
        8.0,
        &[
            t(0.2, HoistChain, Used, 0.32).at_rate(1.3),
            t(0.3, ShutterUp, Used, 0.7).at_rate(1.2),
            t(2.5, LeverClank, Used, 0.35).at_rate(0.6),
        ],
    ),
    // The tram overhead has a bell of its own.
    voice(
        "terminus-answer",
        30.0,
        &[t(0.9, TramBell, Used, 0.27).at_rate(0.84)],
    )
    .spaced(1.0),
    // The bell of the one that stands here. On top of itself it is no louder.
    voice("terminus-bell", 8.0, &[t(0.0, TramBell, Used, 0.35)]).spaced(0.6),
    // What was the wall is the floor: the world goes round, and one lands.
    voice(
        "terminus-tips",
        8.0,
        &[
            t(0.0, TitleWhoosh, Used, 0.5).at_rate(0.8),
            t(0.0, GlassClink, Used, 0.13),
            t(0.0, PianoNote, Used, 0.10),
            t(0.45, Land, Used, 0.3),
        ],
    ),
    voice(
        "terminus-clap",
        1.5,
        &[
            t(0.0, ClapGlove, Used, 1.0).at_rate(0.9),
            t(0.02, ClapGlove, Used, 0.8).at_rate(1.1),
        ],
    ),
    voice(
        "terminus-flaps",
        3.0,
        &[
            t(0.0, Flakes, Used, 0.8).at_rate(1.2),
            t(0.25, ToyClick, Used, 0.6).at_rate(1.3),
            t(0.45, ToyClick, Used, 0.6).at_rate(1.5),
        ],
    )
    .spaced(0.5),
];
