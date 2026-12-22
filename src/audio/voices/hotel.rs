//! The Hotel.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    voice(
        "hotel-desk-bell",
        2.0,
        &[t(0.0, BellRing, Used, 0.9).at_rate(1.35)],
    ),
    voice(
        "hotel-tea",
        1.5,
        &[
            t(0.0, SplashSmall, Used, 0.6).at_rate(1.9),
            t(0.5, GlassClink, Used, 0.8).at_rate(1.4),
        ],
    ),
    // The water stays up there. The ducks come down, 0.9 s apart.
    voice(
        "hotel-bath-plug",
        2.0,
        &[
            t(0.0, ToyClick, Used, 0.8).at_rate(0.7),
            t(0.2, PoolDrain, Used, 0.7).at_rate(1.5),
            t(0.5, DuckSqueak, Used, 0.6),
            t(1.4, DuckSqueak, Used, 0.6).at_rate(1.12),
            t(2.3, DuckSqueak, Used, 0.6).at_rate(0.9),
        ],
    ),
    // One goes up there again by itself.
    voice(
        "hotel-bath-splash",
        2.5,
        &[
            t(0.0, SplashSmall, Used, 1.0).at_rate(1.15),
            t(0.12, DuckSqueak, Used, 0.8).at_rate(1.05),
            t(0.3, Slosh, Used, 0.4).at_rate(1.4),
        ],
    ),
    // Seven rings: somebody has been under that hat all along.
    voice(
        "hotel-porter",
        2.5,
        &[
            t(0.0, PaperWhirl, Used, 0.5).at_rate(1.5),
            t(0.35, BoardTwang, Used, 0.6).at_rate(1.3),
            t(0.75, ClapGlove, Used, 0.5),
        ],
    ),
    voice(
        "hotel-sugar",
        1.5,
        &[
            t(0.0, GlassClink, Used, 0.7).at_rate(1.7),
            t(0.18, GlassClink, Used, 0.5).at_rate(1.95),
        ],
    ),
    // Up on its rope again, in five seconds.
    voice(
        "hotel-hoist",
        5.0,
        &[
            t(0.0, LeverClank, Used, 0.5).at_rate(0.9),
            t(0.3, HoistChain, Used, 0.9).at_rate(0.8),
            t(2.4, HoistChain, Used, 0.8).at_rate(0.85),
            t(4.7, PianoGroan, Used, 0.6).at_rate(1.3),
        ],
    ),
    voice(
        "hotel-door",
        3.0,
        &[
            t(0.0, BarrierCreak, Used, 0.4).at_rate(1.5),
            t(0.35, ImpactWood, Used, 1.0).at_rate(0.6),
        ],
    ),
    // Somebody stands on the door.
    voice(
        "hotel-lever-stuck",
        2.0,
        &[
            t(0.0, LeverClank, Used, 0.6).at_rate(1.35),
            t(0.2, ImpactWood, Used, 0.35).at_rate(1.4),
        ],
    ),
    // The rope of the piano: it tightens, tears, and once it holds.
    voice(
        "hotel-rope-creak",
        3.0,
        &[t(0.0, BarrierCreak, Used, 0.35).at_rate(0.7)],
    )
    .spaced(1.0),
    voice(
        "hotel-rope-snaps",
        5.0,
        &[
            t(0.0, BoardTwang, Used, 1.0).at_rate(1.4),
            t(0.02, ImpactWood, Used, 0.5).at_rate(1.7),
            t(0.25, ChainSwing, Used, 0.3).at_rate(1.4),
        ],
    ),
    voice(
        "hotel-rope-catches",
        5.0,
        &[
            t(0.0, BoardTwang, Used, 0.9).at_rate(0.6),
            t(0.1, BarrierCreak, Used, 0.8).at_rate(0.6),
            t(0.15, PianoGroan, Used, 0.8).at_rate(0.8),
        ],
    ),
    voice(
        "hotel-stage-opens",
        4.0,
        &[
            t(0.0, LeverClank, Used, 0.6).at_rate(0.7),
            t(0.1, BarrierCreak, Used, 0.7).at_rate(1.3),
            t(0.35, TimberLaid, Used, 0.8).at_rate(0.8),
        ],
    ),
    voice("hotel-piano-groan", 3.0, &[t(0.0, PianoGroan, Used, 1.0)]),
    voice("hotel-piano-note", 3.0, &[t(0.0, PianoNote, Used, 1.0)]),
    voice(
        "hotel-piano-colour",
        3.0,
        &[
            t(0.0, TitleSting, Used, 0.6).at_rate(1.3),
            t(0.1, PianoGroan, Used, 1.0).at_rate(1.15),
        ],
    ),
    // Its strings turn over with it, all the way down.
    voice(
        "hotel-piano-falls",
        6.0,
        &[
            t(0.0, PianoNote, Used, 0.8).at_rate(0.5),
            t(0.0, TitleWhoosh, Used, 0.9).at_rate(0.6),
            t(0.3, PianoGroan, Used, 0.8).at_rate(0.7),
            t(2.2, PianoGroan, Used, 0.6).at_rate(0.6),
        ],
    ),
    // Seven beats, 0.62 s apart, and a cue for each: the first brings the whole phrase.
    voice("hotel-waltz", 4.0, &[t(0.0, PianoWaltz, Used, 1.0)]).spaced(6.0),
    // The last three seconds of it, slower and slower, and one low note to sit down on.
    voice(
        "hotel-waltz-slows",
        4.0,
        &[
            t(0.0, PianoNote, Used, 0.9),
            t(0.7, PianoNote, Used, 0.6).at_rate(1.26),
            t(1.5, PianoNote, Used, 0.55).at_rate(1.5),
            t(2.5, PianoNote, Used, 0.9).at_rate(0.5),
        ],
    ),
    // Somebody is woken by a piano, and puts the light on.
    voice(
        "hotel-bed-lamp",
        3.0,
        &[
            t(0.0, ToyClick, Used, 0.9).at_rate(1.1),
            t(0.12, BoardTwang, Used, 0.4).at_rate(1.5),
        ],
    ),
    voice(
        "hotel-conductor-stamps",
        4.0,
        &[
            t(0.0, ImpactWood, Used, 0.8).at_rate(0.8),
            t(0.26, ImpactWood, Used, 1.0).at_rate(0.72),
        ],
    ),
    voice(
        "hotel-nut-flushes",
        1.0,
        &[
            t(0.0, Drip, Used, 0.4).at_rate(0.9),
            t(0.22, Drip, Used, 0.5).at_rate(1.2),
            t(0.4, Drip, Used, 0.6).at_rate(1.6),
        ],
    ),
    voice(
        "hotel-piano-sigh",
        3.0,
        &[
            t(0.0, PianoGroan, Used, 0.7).at_rate(1.4),
            t(0.2, TitleWhoosh, Used, 0.4).at_rate(0.8),
        ],
    ),
    voice(
        "hotel-piano-crash",
        8.0,
        &[
            t(0.0, PianoCrash, Used, 1.0),
            t(0.9, Flakes, Used, 0.5).at_rate(0.8),
            t(1.6, FilmCan, Used, 0.25).at_rate(1.2),
        ],
    ),
    voice("hotel-piano-knock", 6.0, &[t(0.0, PianoKnock, Used, 1.0)]),
    voice(
        "hotel-piano-springs",
        5.0,
        &[
            t(0.0, BedSprings, Used, 1.0),
            t(0.0, PianoKnock, Used, 0.4).at_rate(0.8),
        ],
    ),
    voice(
        "hotel-sprout",
        1.5,
        &[
            t(0.0, Flakes, Used, 0.5).at_rate(1.2),
            t(0.25, BoardTwang, Used, 0.5).at_rate(1.9),
            t(0.8, DuckSqueak, Used, 0.3).at_rate(1.7),
        ],
    ),
    voice(
        "hotel-flower-wakes",
        1.5,
        &[
            t(0.0, PaperWhirl, Used, 0.25).at_rate(1.5),
            t(0.3, BoardTwang, Used, 0.3).at_rate(2.0),
            t(0.62, ClapGlove, Used, 0.25).at_rate(1.7),
        ],
    ),
    voice(
        "hotel-pot-spits",
        3.0,
        &[
            t(0.0, WetSlap, Used, 0.5).at_rate(0.7),
            t(0.06, ClapGlove, Used, 0.7).at_rate(0.55),
            t(0.1, Throw, Used, 0.6).at_rate(1.1),
        ],
    ),
    voice(
        "hotel-palm-creak",
        5.0,
        &[
            t(0.0, BarrierCreak, Used, 0.7).at_rate(0.6),
            t(0.2, PaperWhirl, Used, 0.6).at_rate(0.9),
            t(1.7, BarrierCreak, Used, 0.5).at_rate(0.75),
        ],
    ),
    voice(
        "hotel-nut-falls",
        2.0,
        &[t(0.0, Throw, Used, 0.8).at_rate(0.85)],
    ),
    voice(
        "hotel-nut-knock",
        3.0,
        &[t(0.0, ImpactWood, Used, 1.0).at_rate(1.3)],
    ),
    voice(
        "hotel-nut-caught",
        3.0,
        &[
            t(0.0, ClapGlove, Used, 1.0),
            t(0.0, ImpactWood, Used, 0.25).at_rate(1.5),
        ],
    ),
];
