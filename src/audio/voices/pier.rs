//! The Pier.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::{Head, Used};

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    voice(
        "pier-wet",
        2.5,
        &[
            t(0.0, BucketTip, Used, 0.8).at_rate(0.9),
            t(0.4, Slosh, Used, 0.7),
            t(1.7, Drip, Used, 0.5),
        ],
    ),
    voice(
        "pier-boat-bell",
        3.0,
        &[
            t(0.0, BellRing, Used, 0.8).at_rate(0.85),
            t(0.55, BellRing, Used, 0.6).at_rate(0.85),
        ],
    ),
    voice(
        "pier-lamp-catches",
        4.0,
        &[
            t(0.0, TubeCatch, Used, 0.8).at_rate(0.8),
            t(0.25, PowerOn, Used, 0.9).at_rate(0.9),
        ],
    ),
    // Row by row the plywood turns over and is a wave, 2.1 m of it a second (`FRONT`), away
    // from the lighthouse to all sides.
    voice(
        "pier-sea-turns",
        5.0,
        &[
            t(0.0, TimberLaid, Used, 0.8).at_rate(0.8),
            t(0.2, SeaRise, Head, 1.0).at_rate(0.85),
            t(1.0, TimberLaid, Used, 0.65).at_rate(0.74),
            t(2.0, TimberLaid, Used, 0.5).at_rate(0.8),
            t(2.6, Slosh, Used, 0.9).at_rate(0.7),
            t(3.1, TimberLaid, Used, 0.38).at_rate(0.7),
            t(4.4, TimberLaid, Used, 0.26).at_rate(0.76),
            t(5.6, Slosh, Head, 0.6).at_rate(0.62),
            t(8.8, Slosh, Head, 0.4).at_rate(0.7),
        ],
    ),
    voice(
        "pier-moon-flies",
        4.0,
        &[
            t(0.0, Throw, Used, 0.8).at_rate(0.5),
            t(0.05, TitleWhoosh, Used, 0.9).at_rate(0.8),
        ],
    ),
    voice(
        "pier-canvas",
        4.0,
        &[
            t(0.0, ImpactSoft, Used, 1.0).at_rate(0.5),
            t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.4),
        ],
    ),
    voice(
        "pier-sky-tears",
        6.0,
        &[
            t(0.0, ImpactSoft, Used, 1.0).at_rate(0.5),
            t(0.05, CanvasRips, Used, 1.0),
        ],
    ),
    voice(
        "pier-surge",
        6.0,
        &[
            t(0.5, SeaRise, Head, 0.9).at_rate(1.15),
            t(0.9, WaterStart, Used, 0.8).at_rate(0.7),
        ],
    ),
    voice(
        "pier-tide",
        4.0,
        &[
            t(0.0, Slosh, Used, 0.9).at_rate(0.85),
            t(0.4, WaterStart, Used, 0.35).at_rate(0.8),
        ],
    ),
    voice(
        "pier-reel",
        2.0,
        &[
            t(0.0, FilmCan, Used, 1.0),
            t(0.3, Castors, Used, 0.8).at_rate(1.1),
        ],
    ),
    voice(
        "pier-wind",
        3.0,
        &[
            t(0.0, Castors, Used, 0.6).at_rate(0.6),
            t(0.1, TitleWhoosh, Used, 0.9).at_rate(0.55),
            t(2.2, TitleWhoosh, Used, 0.6).at_rate(0.5),
        ],
    ),
    voice(
        "pier-hat-flies",
        2.0,
        &[
            t(0.0, Throw, Used, 0.9).at_rate(0.7),
            t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.5),
        ],
    ),
    // The pot of red paint: a brushful flies, and lands on a wave or on a hat.
    voice(
        "pier-paint",
        2.0,
        &[
            t(0.0, WetSlap, Used, 0.6).at_rate(1.2),
            t(0.08, Throw, Used, 0.5).at_rate(1.2),
        ],
    ),
    voice(
        "pier-paint-lands",
        2.0,
        &[
            t(0.0, WetSlap, Used, 0.9).at_rate(0.85),
            t(0.35, Drip, Used, 0.4),
        ],
    ),
    voice(
        "pier-throws-back",
        2.0,
        &[
            t(0.0, ClapGlove, Used, 0.4).at_rate(0.9),
            t(0.1, Throw, Used, 0.8).at_rate(0.8),
        ],
    ),
    // Then it rains for a moment, indoors.
    voice(
        "pier-thunder",
        5.0,
        &[
            t(0.0, ThunderSheet, Used, 1.0),
            t(1.2, Flakes, Head, 0.4).at_rate(1.5),
            t(2.4, Flakes, Head, 0.35).at_rate(1.35),
        ],
    ),
    voice(
        "pier-fish",
        1.5,
        &[
            t(0.0, SplashSmall, Used, 1.0),
            t(0.25, Slosh, Used, 0.3).at_rate(1.7),
        ],
    ),
    voice(
        "pier-fish-leaps",
        1.5,
        &[t(0.0, SplashSmall, Used, 0.6).at_rate(1.5)],
    )
    .spaced(0.3),
];
