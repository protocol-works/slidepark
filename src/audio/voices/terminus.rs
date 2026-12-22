//! Terminus, where the last lap comes back to.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // The spring of the trolley pole lets go, and it nods until it hangs still.
    voice(
        "terminus-pole",
        5.0,
        &[
            t(0.0, LeverClank, Used, 0.7).at_rate(0.8),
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
    voice(
        "terminus-basket",
        6.0,
        &[
            t(0.0, HoistChain, Used, 0.9).at_rate(0.7),
            t(1.2, BarrierCreak, Used, 0.7).at_rate(0.6),
            t(2.9, ImpactMetal, Used, 0.5).at_rate(0.6),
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
    voice(
        "terminus-hatch",
        4.0,
        &[
            t(0.0, KnifeSwitch, Used, 0.7).at_rate(0.8),
            t(0.15, BarrierCreak, Used, 0.8).at_rate(0.9),
            t(1.3, ImpactMetal, Used, 0.8).at_rate(0.55),
        ],
    ),
    // Leaf over leaf.
    voice(
        "terminus-iris",
        8.0,
        &[
            t(0.2, HoistChain, Used, 0.7).at_rate(1.3),
            t(0.3, ShutterUp, Used, 0.7).at_rate(1.2),
            t(2.5, LeverClank, Used, 0.9).at_rate(0.6),
        ],
    ),
    // The tram overhead has a bell of its own.
    voice(
        "terminus-answer",
        30.0,
        &[t(0.9, TramBell, Used, 0.6).at_rate(0.84)],
    )
    .spaced(1.0),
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
