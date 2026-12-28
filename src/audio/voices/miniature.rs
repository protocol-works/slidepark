//! The Miniature: what is small on the table is huge outside the window.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::{Head, Used};

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    voice(
        "jug-pours",
        1.5,
        &[t(0.0, WaterStart, Used, 0.7).at_rate(1.6)],
    ),
    voice(
        "jug-pours-giant",
        10.0,
        &[
            t(0.0, BucketTip, Used, 1.0).at_rate(0.6),
            t(0.5, PoolDrain, Used, 0.8).at_rate(0.6),
        ],
    ),
    voice(
        "snow-hush",
        8.0,
        &[
            t(0.0, TitleWhoosh, Used, 0.8).at_rate(0.5),
            t(0.7, GlassClink, Used, 0.25).at_rate(1.9),
        ],
    ),
    voice(
        "roof-tap",
        2.0,
        &[
            t(0.0, ImpactWood, Used, 1.0).at_rate(0.5),
            t(0.1, Flakes, Used, 0.3).at_rate(1.1),
        ],
    ),
    voice("tiny-tap", 1.0, &[t(0.0, ToyClick, Used, 1.0).at_rate(1.9)]),
    // Somebody shows how it is done.
    voice(
        "ball-thrown",
        2.0,
        &[
            t(0.0, ClapGlove, Used, 0.4).at_rate(0.9),
            t(0.05, Throw, Used, 0.8).at_rate(0.85),
        ],
    ),
    voice(
        "tree-cracks",
        2.0,
        &[
            t(0.0, ImpactWood, Used, 0.9).at_rate(1.4),
            t(0.07, BoardTwang, Used, 0.5).at_rate(1.6),
            t(0.3, ImpactWood, Used, 0.5).at_rate(1.8),
            t(0.5, Flakes, Used, 0.4),
        ],
    ),
    voice(
        "film-leader",
        3.0,
        &[
            t(0.0, ToyClick, Used, 0.9).at_rate(0.8),
            t(0.06, FilmCan, Used, 0.15).at_rate(1.6),
        ],
    ),
    voice(
        "tin-slips",
        1.5,
        &[t(0.0, GlassClink, Used, 0.35).at_rate(0.6)],
    ),
    voice(
        "tin-lands",
        2.0,
        &[
            t(0.0, FilmCan, Used, 0.9).at_rate(0.85),
            t(0.24, FilmCan, Used, 0.4).at_rate(1.05),
            t(0.4, FilmCan, Used, 0.2).at_rate(1.2),
        ],
    ),
    voice("tram-bell", 8.0, &[t(0.0, TramBell, Used, 1.0)]).spaced(1.0),
    voice(
        "model-bell",
        1.5,
        &[t(0.0, TramBell, Used, 0.8).at_rate(2.0)],
    )
    .spaced(0.8),
    voice(
        "colour-pours",
        2.0,
        &[
            t(0.0, WaterStart, Used, 0.5).at_rate(1.3),
            t(0.1, TitleSting, Used, 0.5).at_rate(1.5),
        ],
    ),
    voice(
        "colour-pours-giant",
        10.0,
        &[
            t(0.0, WaterStart, Used, 0.9).at_rate(0.6),
            t(0.3, SeaRise, Used, 0.6).at_rate(1.3),
        ],
    ),
    // What is poured arrives, thick or thin, and outside it does so from a great height.
    voice(
        "paint-lands",
        1.5,
        &[
            t(0.0, SplashSmall, Used, 0.7).at_rate(0.7),
            t(0.3, Drip, Used, 0.4).at_rate(0.7),
            t(0.55, Drip, Used, 0.35).at_rate(0.6),
        ],
    ),
    voice(
        "paint-lands-giant",
        10.0,
        &[
            t(0.0, BucketTip, Used, 1.0).at_rate(0.5),
            t(0.15, ImpactSoft, Used, 0.8).at_rate(0.5),
            t(0.8, SplashSmall, Used, 0.5).at_rate(0.5),
        ],
    ),
    voice(
        "water-lands",
        1.5,
        &[t(0.0, SplashSmall, Used, 0.6).at_rate(1.3)],
    ),
    voice(
        "water-lands-giant",
        10.0,
        &[
            t(0.0, BucketTip, Used, 0.9).at_rate(0.7),
            t(0.4, SplashSmall, Used, 0.5).at_rate(0.6),
        ],
    ),
    voice(
        "bloom",
        8.0,
        &[
            t(0.0, TitleSting, Head, 1.0),
            t(0.8, PaperWhirl, Used, 0.6).at_rate(0.8),
        ],
    ),
    // The boards go through the room as a wave.
    voice(
        "mouth-opens",
        2.5,
        &[
            t(0.0, BarrierCreak, Used, 0.6).at_rate(0.8),
            t(0.3, TimberLaid, Used, 0.7),
            t(0.65, TimberLaid, Used, 0.6).at_rate(0.92),
            t(1.0, TimberLaid, Used, 0.6).at_rate(0.84),
            t(1.4, TimberLaid, Used, 0.7).at_rate(0.76),
        ],
    ),
    voice("drop-falls", 1.5, &[t(0.0, Drip, Used, 1.0).at_rate(1.2)]),
    voice(
        "giant-flower",
        8.0,
        &[
            t(0.0, Drip, Used, 0.8).at_rate(0.5),
            t(0.1, TitleWhoosh, Used, 0.4).at_rate(1.6),
        ],
    ),
    voice(
        "giant-thud",
        10.0,
        &[
            t(0.0, ImpactBall, Used, 1.0).at_rate(0.5),
            t(0.02, ImpactWood, Used, 0.5).at_rate(0.5),
        ],
    )
    .spaced(0.12),
    voice(
        "model-pat",
        1.0,
        &[t(0.0, ImpactBall, Used, 0.6).at_rate(1.6)],
    )
    .spaced(0.12),
    Voice {
        name: "giant-roll",
        list: &[],
        size: 10.0,
        gap: 0.0,
        keeps: Some(LoopRoll),
    },
    voice(
        "tree-rolls",
        10.0,
        &[
            t(0.0, BarrierCreak, Used, 0.6).at_rate(0.5),
            t(0.3, PaperWhirl, Used, 0.4).at_rate(1.4),
            t(0.5, ImpactWood, Used, 1.0).at_rate(0.5),
            t(0.75, TimberLaid, Used, 0.8).at_rate(0.6),
        ],
    ),
    voice(
        "wheel-rattles",
        1.5,
        &[
            t(0.0, ToyClick, Used, 0.8).at_rate(0.8),
            t(0.13, ToyClick, Used, 0.6).at_rate(0.85),
            t(0.32, ToyClick, Used, 0.7).at_rate(0.78),
        ],
    ),
    // The tram runs up against the tree that lies across its rails, over and over.
    voice(
        "tram-bumps",
        8.0,
        &[
            t(0.0, ImpactWood, Used, 0.7).at_rate(0.6),
            t(0.04, ImpactMetal, Used, 0.35).at_rate(0.55),
            t(0.25, BarrierCreak, Used, 0.3).at_rate(0.6),
        ],
    )
    .spaced(0.5),
    // Spoke by spoke, on the tiny cinema.
    voice(
        "reel-ticks",
        1.0,
        &[t(0.0, ToyClick, Used, 0.5).at_rate(1.7)],
    )
    .spaced(0.08),
    voice(
        "reel-threads",
        2.0,
        &[
            t(0.0, FilmCan, Used, 0.8).at_rate(1.1),
            t(0.3, ToyClick, Used, 0.6).at_rate(1.2),
            t(0.6, ProjectorStart, Used, 1.0),
        ],
    ),
    // The picture tries to jump on, and there is no film to do it with.
    voice(
        "projector-rattles",
        2.0,
        &[
            t(0.0, LeverClank, Used, 0.35).at_rate(1.6),
            t(0.15, ToyClick, Used, 0.5).at_rate(1.0),
            t(0.29, ToyClick, Used, 0.4).at_rate(0.9),
        ],
    )
    .spaced(1.0),
    // It jumps off the projector and is down the way out before anybody else.
    voice(
        "reel-leaves",
        2.5,
        &[
            t(0.0, FilmCan, Used, 0.7).at_rate(1.2),
            t(0.2, Castors, Used, 0.9).at_rate(1.4),
        ],
    ),
];
