//! The greenhouse, where the lens falls, and the picture house.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::{Head, Used};

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // In every room: a thing is held up to its double, and with a cut in the film it is the other.
    voice(
        "held-up",
        1.0,
        &[t(0.0, PaperWhirl, Used, 0.35).at_rate(1.5)],
    ),
    voice(
        "lookalikes-cut",
        1.5,
        &[
            t(0.0, ToyClick, Used, 0.9).at_rate(1.5),
            t(0.02, FilmOff, Used, 0.4).at_rate(1.8),
        ],
    ),
    // The greenhouse: something of brass and glass comes down on the tiles of the pool.
    voice(
        "lens",
        2.0,
        &[
            t(0.0, SplashSmall, Used, 1.0).at_rate(0.75),
            t(0.25, GlassClink, Used, 0.7).at_rate(1.2),
            t(0.6, BellRing, Used, 0.25).at_rate(1.7),
        ],
    ),
    // Before that it is a light that runs along the vault, as thin as the rim of a glass.
    voice(
        "lens-glint",
        4.0,
        &[
            t(0.0, GlassClink, Used, 0.35).at_rate(1.9),
            t(0.12, BellRing, Used, 0.14).at_rate(2.0),
        ],
    ),
    voice(
        "lens-slips",
        4.0,
        &[
            t(0.0, ToyClick, Used, 0.6).at_rate(0.7),
            t(0.05, GlassClink, Used, 0.6).at_rate(0.8),
            t(0.3, Throw, Used, 0.5).at_rate(0.6),
        ],
    ),
    // The picture house. The fire shutter, on its rope of sandbags.
    // They get heavy all at once, and the rope takes it with a groan.
    voice(
        "bags-sink",
        2.5,
        &[
            t(0.0, BarrierCreak, Used, 0.8).at_rate(0.7),
            t(0.35, ImpactSoft, Used, 0.6).at_rate(0.7),
            t(0.5, ChainSwing, Used, 0.35).at_rate(0.8),
        ],
    ),
    // Up in three seconds (`CREEPS`), as loud as such a thing is.
    voice(
        "shutter-rises",
        4.0,
        &[
            t(0.0, LeverClank, Used, 0.6).at_rate(0.8),
            t(0.1, ShutterUp, Used, 1.0).at_rate(0.85),
        ],
    )
    .spaced(1.5),
    voice(
        "shutter-top",
        3.0,
        &[
            t(0.0, ImpactMetal, Used, 0.8).at_rate(0.9),
            t(0.05, ChainSwing, Used, 0.5).at_rate(1.2),
        ],
    ),
    voice(
        "shutter-slam",
        4.0,
        &[
            t(0.0, ImpactMetal, Used, 1.0).at_rate(0.6),
            t(0.0, LeverClank, Used, 0.7).at_rate(0.75),
            t(0.15, ChainSwing, Used, 0.4).at_rate(0.9),
        ],
    ),
    // It drops all at once, which is to say one by one and very fast.
    voice("popcorn", 2.0, &[t(0.0, Flakes, Used, 1.0).at_rate(1.25)]).spaced(0.35),
    voice(
        "door-opens",
        2.5,
        &[
            t(0.0, ToyClick, Used, 0.8).at_rate(0.8),
            t(0.1, BarrierCreak, Used, 0.9).at_rate(1.15),
        ],
    ),
    voice(
        "reel-falls",
        2.5,
        &[
            t(0.0, FilmCan, Used, 1.0).at_rate(0.9),
            t(0.35, Castors, Used, 0.8).at_rate(1.3),
        ],
    ),
    // Up in 2.6 s (`RIDE`).
    voice(
        "hoist-goes",
        2.5,
        &[
            t(0.0, LeverClank, Used, 0.6).at_rate(1.2),
            t(0.2, HoistChain, Used, 1.0).at_rate(1.15),
        ],
    ),
    voice(
        "projector-starts",
        5.0,
        &[
            t(0.0, LeverClank, Used, 0.5).at_rate(1.3),
            t(0.1, ProjectorStart, Used, 1.0),
        ],
    ),
    // It creaks lower the larger it gets, and is a door after 1.3 s (`GROWS`).
    voice(
        "door-grows",
        3.0,
        &[
            t(0.0, BarrierCreak, Used, 0.5).at_rate(1.95),
            t(0.3, BarrierCreak, Used, 0.7).at_rate(1.4),
            t(0.7, BarrierCreak, Used, 0.8).at_rate(0.95),
            t(1.25, ImpactWood, Used, 1.0).at_rate(0.6),
            t(1.3, BoardTwang, Used, 0.5).at_rate(0.9),
        ],
    ),
    voice(
        "ball-caught",
        2.0,
        &[
            t(0.0, ClapGlove, Used, 0.9),
            t(0.02, ImpactBall, Used, 0.35).at_rate(1.15),
        ],
    ),
    // The colour runs out of the ball into something else, and later back again.
    voice(
        "ball-drains",
        2.0,
        &[
            t(0.0, PaperWhirl, Used, 0.5).at_rate(1.3),
            t(0.1, Drip, Used, 0.6).at_rate(1.3),
            t(0.45, Drip, Used, 0.45).at_rate(1.0),
            t(0.9, Drip, Used, 0.3).at_rate(0.75),
        ],
    ),
    voice(
        "colour-back",
        2.0,
        &[
            t(0.0, Drip, Used, 0.3).at_rate(0.8),
            t(0.3, Drip, Used, 0.45).at_rate(1.1),
            t(0.6, Drip, Used, 0.6).at_rate(1.45),
            t(0.65, PaperWhirl, Used, 0.4).at_rate(1.6),
        ],
    ),
    // The desert behind the toy door.
    voice(
        "sand-runs",
        1.0,
        &[
            t(0.0, BarrierCreak, Used, 0.25).at_rate(2.0),
            t(0.2, Flakes, Used, 0.5).at_rate(1.9),
        ],
    ),
    // From glove to glove over the hats.
    voice(
        "reel-handed",
        2.0,
        &[
            t(0.0, ClapGlove, Used, 0.6).at_rate(0.85),
            t(0.03, FilmCan, Used, 0.3).at_rate(1.4),
        ],
    ),
    // It comes out of the slide by itself and sets off for the hoist.
    voice(
        "reel-rolls",
        2.5,
        &[
            t(0.0, FilmCan, Used, 0.6).at_rate(1.15),
            t(0.15, Castors, Used, 0.9).at_rate(1.2),
        ],
    ),
    // Round and round on its rim, faster and lower, as a coin does.
    voice(
        "reel-lies-down",
        2.0,
        &[
            t(0.0, FilmCan, Used, 0.4).at_rate(1.0),
            t(0.22, FilmCan, Used, 0.35).at_rate(1.1),
            t(0.38, FilmCan, Used, 0.3).at_rate(1.2),
            t(0.5, FilmCan, Used, 0.25).at_rate(1.3),
        ],
    ),
    voice(
        "flower-thrown",
        2.0,
        &[
            t(0.0, Throw, Used, 0.5).at_rate(1.1),
            t(0.05, PaperWhirl, Used, 0.3).at_rate(1.6),
        ],
    ),
    voice(
        "flower-caught",
        2.0,
        &[
            t(0.0, ClapGlove, Used, 0.5).at_rate(1.15),
            t(0.05, PaperWhirl, Used, 0.3).at_rate(1.8),
        ],
    ),
    // A screening. The house lights go down one row after the other, and what is new is shown.
    voice(
        "lamps-down",
        6.0,
        &[
            t(0.0, KnifeSwitch, Used, 0.45).at_rate(0.8),
            t(0.35, ToyClick, Used, 0.35).at_rate(0.8),
            t(0.7, ToyClick, Used, 0.3).at_rate(0.72),
            t(1.05, ToyClick, Used, 0.25).at_rate(0.65),
        ],
    ),
    voice(
        "new-scenes",
        6.0,
        &[
            t(1.2, FilmOn, Used, 0.7).at_rate(0.9),
            t(1.5, PaperWhirl, Used, 0.3).at_rate(1.3),
        ],
    ),
    // Opening night. How loud they clap is `director/film.rs`'s affair: these are the ones who
    // are heard above the rest once everybody is on their feet.
    voice(
        "applause",
        6.0,
        &[
            t(0.0, ClapGlove, Used, 1.0).at_rate(0.9),
            t(0.31, ClapGlove, Used, 0.9),
            t(0.64, ClapGlove, Used, 0.8).at_rate(1.1),
        ],
    ),
    voice("colour-comes", 8.0, &[t(0.0, TitleSting, Head, 1.0)]),
    // They are thrown one after the other, and the first land after two seconds.
    voice(
        "flowers-fly",
        3.0,
        &[
            t(0.9, PaperWhirl, Used, 0.6).at_rate(1.5),
            t(1.0, Throw, Used, 0.35).at_rate(0.8),
            t(1.5, Throw, Used, 0.3).at_rate(0.9),
            t(2.2, ImpactSoft, Used, 0.25).at_rate(1.6),
            t(2.6, ImpactSoft, Used, 0.2).at_rate(1.8),
        ],
    ),
    // It closes round the ball, waits, and shuts at 4.3 s (`IRIS`); the lights are out at 5.6 s.
    voice(
        "iris",
        6.0,
        &[
            t(0.0, TitleWhoosh, Used, 0.7).at_rate(0.7),
            t(3.3, ToyClick, Used, 0.6).at_rate(0.7),
            t(3.9, FilmOff, Used, 0.9),
        ],
    ),
];
