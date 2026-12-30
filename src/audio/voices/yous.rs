//! The Other Yous: a tiled hall, in which everything rings a little.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Keeps, Voice, keeps, voice};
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
            t(0.0, SocketClunk, Used, 0.35).at_rate(1.2),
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
            t(0.0, SocketClunk, Used, 0.27).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.5),
            t(0.9, GlassClink, Used, 0.7).at_rate(1.0),
            t(0.9, PianoNote, Used, 0.35).at_rate(1.0),
        ],
    )
    .spaced(0.3),
    voice(
        "yous-lamp-green",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.27).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.63),
            t(0.9, GlassClink, Used, 0.7).at_rate(1.26),
            t(0.9, PianoNote, Used, 0.35).at_rate(1.26),
        ],
    )
    .spaced(0.3),
    voice(
        "yous-lamp-blue",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.27).at_rate(0.6),
            t(0.02, PianoNote, Used, 0.7).at_rate(0.75),
            t(0.9, GlassClink, Used, 0.7).at_rate(1.5),
            t(0.9, PianoNote, Used, 0.35).at_rate(1.5),
        ],
    )
    .spaced(0.3),
    // All three burn together: their notes at once, and once more from the glass over them.
    voice(
        "yous-open",
        14.0,
        &[
            t(0.0, PianoNote, Used, 0.5).at_rate(0.5),
            t(0.0, PianoNote, Used, 0.5).at_rate(0.63),
            t(0.0, PianoNote, Used, 0.5).at_rate(0.75),
            t(0.9, GlassClink, Used, 0.35),
            t(0.9, GlassClink, Used, 0.35).at_rate(1.26),
            t(0.9, GlassClink, Used, 0.35).at_rate(1.5),
            t(0.9, PianoNote, Used, 0.2),
            t(0.9, PianoNote, Used, 0.2).at_rate(1.26),
            t(0.9, PianoNote, Used, 0.2).at_rate(1.5),
        ],
    ),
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
            t(0.0, SocketClunk, Used, 0.32).at_rate(0.8),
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
    // It ticks while it hurries or comes to its end, as softly at the last as at the first.
    voice(
        "yous-tick",
        8.0,
        &[t(0.0, ToyClick, Used, 0.25).at_rate(0.8)],
    )
    .spaced(0.06),
    // The tap runs.
    keeps("yous-pours", 3.0, Keeps::Loop(LoopWater)),
];
