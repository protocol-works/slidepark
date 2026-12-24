//! The Other Yous: a tiled hall, in which everything rings a little.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // A ball goes into the ball of water, and the tiles say it again.
    voice(
        "yous-splash",
        6.0,
        &[
            t(0.0, SplashSmall, Used, 0.9).at_rate(0.8),
            t(0.16, Drip, Used, 0.4).at_rate(0.8),
            t(0.42, Drip, Used, 0.22).at_rate(0.95),
        ],
    )
    .spaced(0.2),
    voice(
        "yous-bounce",
        4.0,
        &[
            t(0.0, ImpactBall, Used, 0.7).at_rate(1.2),
            t(0.09, ImpactBall, Used, 0.18).at_rate(1.25),
        ],
    )
    .spaced(0.1),
    // Into the bowl.
    voice(
        "yous-bowl",
        6.0,
        &[
            t(0.0, SocketClunk, Used, 0.8).at_rate(1.2),
            t(0.02, GlassClink, Used, 0.6).at_rate(0.5),
            t(0.3, ChainSwing, Used, 0.6),
        ],
    )
    .spaced(0.4),
    // The bridge lies.
    voice(
        "yous-bridge",
        8.0,
        &[
            t(0.0, TimberLaid, Used, 1.0).at_rate(0.6),
            t(0.02, ImpactWood, Used, 0.8).at_rate(0.6),
            t(0.15, ChainSwing, Used, 0.5).at_rate(0.8),
        ],
    )
    .spaced(0.5),
    // A plate gives way under somebody's feet with a low note, their colour runs along the wall, and when it has come to
    // the lamp there is the same note, higher: one for each.
    voice(
        "yous-lamp-pink",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.6).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.375),
            t(0.9, GlassClink, Used, 0.7).at_rate(0.75),
            t(0.9, PianoNote, Used, 0.35).at_rate(0.75),
        ],
    )
    .spaced(0.3),
    voice(
        "yous-lamp-green",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.6).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.4725),
            t(0.9, GlassClink, Used, 0.7).at_rate(0.945),
            t(0.9, PianoNote, Used, 0.35).at_rate(0.945),
        ],
    )
    .spaced(0.3),
    voice(
        "yous-lamp-blue",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.6).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.562),
            t(0.9, GlassClink, Used, 0.7).at_rate(1.124),
            t(0.9, PianoNote, Used, 0.35).at_rate(1.124),
        ],
    )
    .spaced(0.3),
    // Two hands of the same person.
    voice(
        "yous-clap",
        3.0,
        &[
            t(0.0, ClapGlove, Used, 1.0).at_rate(1.0),
            t(0.02, ClapGlove, Used, 0.8).at_rate(1.2),
            t(0.18, ClapGlove, Used, 0.2).at_rate(1.0),
        ],
    )
    .spaced(0.4),
    // The clock is back at the top.
    voice(
        "yous-begins",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.7).at_rate(0.8),
            t(0.03, GlassClink, Used, 0.5).at_rate(0.5),
        ],
    )
    .spaced(0.5),
    // The weight at the cage goes past a mark.
    voice(
        "yous-weight",
        7.0,
        &[t(0.0, ToyClick, Used, 1.0).at_rate(0.5)],
    )
    .spaced(0.05),
    // It ticks while it hurries or comes to its end.
    voice(
        "yous-tick",
        8.0,
        &[t(0.0, ToyClick, Used, 0.7).at_rate(0.8)],
    )
    .spaced(0.06),
    // The tap runs.
    Voice {
        name: "yous-pours",
        list: &[],
        size: 3.0,
        gap: 0.0,
        keeps: Some(LoopWater),
    },
];
