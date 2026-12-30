//! The Deep Sky: clouds that ring when somebody lands on them, each with a note of its own, and stars
//! that run up the scale when they are let go of, or down it.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, Timed, t};
use super::{Voice, voice};
use Anchor::{Head, Used};

/// A cloud: vapour that gives, and its note, `up` times as high as the low key of the old piano.
const fn cloud(up: f32) -> [Timed; 3] {
    [
        t(0.0, ImpactSoft, Used, 0.55).at_rate(0.55),
        t(0.05, TitleWhoosh, Used, 0.35).at_rate(0.9),
        t(0.10, PianoNote, Used, 0.32).at_rate(up),
    ]
}

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // Five notes that go together in any order.
    voice("sky-puff-1", 4.0, &cloud(1.0)),
    voice("sky-puff-2", 4.0, &cloud(1.125)),
    voice("sky-puff-3", 4.0, &cloud(1.25)),
    voice("sky-puff-4", 4.0, &cloud(1.5)),
    voice("sky-puff-5", 4.0, &cloud(1.6875)),
    voice(
        "sky-flank",
        6.0,
        &[
            t(0.0, ImpactSoft, Used, 0.6).at_rate(0.5),
            t(0.15, WhaleLook, Used, 0.6).at_rate(1.25),
        ],
    ),
    voice(
        "sky-roll",
        6.0,
        &[
            t(0.0, ImpactSoft, Used, 0.7).at_rate(0.5),
            t(0.1, WashPast, Used, 0.35).at_rate(0.6),
        ],
    ),
    voice(
        "sky-throw",
        6.0,
        &[
            t(0.0, TitleWhoosh, Used, 0.8).at_rate(0.8),
            t(0.05, PianoNote, Used, 0.3).at_rate(1.5),
        ],
    ),
    voice(
        "sky-take",
        1.0,
        &[
            t(0.0, GlassClink, Used, 0.45).at_rate(1.3),
            t(0.08, PianoNote, Used, 0.25).at_rate(2.0),
        ],
    ),
    voice(
        "sky-take-wet",
        1.0,
        &[
            t(0.0, GlassClink, Used, 0.4).at_rate(0.8),
            t(0.05, WaterCough, Used, 0.2).at_rate(1.7),
            t(0.08, PianoNote, Used, 0.25).at_rate(1.5),
        ],
    ),
    // Let go of, it falls: up if it was last taken hold of in the sea.
    voice(
        "sky-rises",
        8.0,
        &[
            t(0.00, GlassClink, Used, 0.30).at_rate(1.0),
            t(0.00, PianoNote, Used, 0.18).at_rate(1.0),
            t(0.35, GlassClink, Used, 0.26).at_rate(1.25),
            t(0.35, PianoNote, Used, 0.16).at_rate(1.25),
            t(0.70, GlassClink, Used, 0.22).at_rate(1.5),
            t(0.70, PianoNote, Used, 0.13).at_rate(1.5),
            t(1.05, GlassClink, Used, 0.18).at_rate(2.0),
            t(1.05, PianoNote, Used, 0.11).at_rate(2.0),
        ],
    ),
    voice(
        "sky-falls",
        8.0,
        &[
            t(0.00, GlassClink, Used, 0.30).at_rate(2.0),
            t(0.00, PianoNote, Used, 0.18).at_rate(2.0),
            t(0.35, GlassClink, Used, 0.26).at_rate(1.5),
            t(0.35, PianoNote, Used, 0.16).at_rate(1.5),
            t(0.70, GlassClink, Used, 0.22).at_rate(1.25),
            t(0.70, PianoNote, Used, 0.13).at_rate(1.25),
            t(1.05, GlassClink, Used, 0.18).at_rate(1.0),
            t(1.05, PianoNote, Used, 0.11).at_rate(1.0),
        ],
    ),
    voice(
        "sky-caught",
        8.0,
        &[
            t(0.0, WashPast, Used, 0.5).at_rate(1.2),
            t(0.2, PianoNote, Used, 0.35).at_rate(2.0),
        ],
    ),
    voice(
        "sky-streak",
        14.0,
        &[t(0.0, TitleWhoosh, Used, 0.5).at_rate(1.35)],
    ),
    voice(
        "sky-drawn",
        8.0,
        &[
            t(0.0, GlassBrush, Used, 0.5).at_rate(1.6),
            t(0.1, TitleWhoosh, Used, 0.4).at_rate(0.7),
        ],
    ),
    // Not from there: the leaves shut, two notes go down.
    voice(
        "sky-not-so",
        8.0,
        &[
            t(0.0, SocketClunk, Used, 0.3).at_rate(0.9),
            t(0.05, PianoNote, Used, 0.35).at_rate(0.9),
            t(0.45, PianoNote, Used, 0.30).at_rate(0.75),
        ],
    )
    .spaced(1.0),
    // Through a hoop: up the ladder.
    voice(
        "sky-hoop",
        6.0,
        &[
            t(0.0, GlassClink, Used, 0.35).at_rate(1.0),
            t(0.05, TitleWhoosh, Used, 0.3).at_rate(1.4),
            t(0.09, GlassClink, Used, 0.30).at_rate(1.25),
            t(0.18, GlassClink, Used, 0.25).at_rate(1.5),
        ],
    )
    .spaced(0.5),
    // It rings through all of her, and she answers in her sleep.
    voice(
        "sky-lit",
        20.0,
        &[
            t(0.0, SocketClunk, Used, 0.32).at_rate(0.7),
            t(0.05, PianoNote, Used, 0.8),
            t(0.30, PianoNote, Used, 0.6).at_rate(1.5),
            t(0.55, PianoNote, Used, 0.6).at_rate(2.0),
            t(1.2, WhaleLook, Used, 1.0),
        ],
    ),
    voice(
        "sky-tink",
        6.0,
        &[t(0.0, GlassClink, Used, 0.6).at_rate(0.7)],
    )
    .spaced(0.4),
    // The star that sinks says where it is. It is loud rather than large: what is large comes from everywhere.
    voice(
        "sky-rings",
        6.0,
        &[
            t(0.0, GlassClink, Used, 0.9).at_rate(1.0),
            t(0.04, PianoNote, Used, 0.5).at_rate(2.0),
            t(0.55, GlassClink, Used, 0.6).at_rate(1.5),
        ],
    )
    .spaced(0.4),
    voice(
        "sky-lost",
        6.0,
        &[t(0.0, TitleWhoosh, Used, 0.4).at_rate(1.2)],
    ),
    voice(
        "sky-back",
        3.0,
        &[
            t(0.0, GlassClink, Used, 0.5).at_rate(1.1),
            t(0.05, PianoNote, Used, 0.25).at_rate(2.0),
        ],
    ),
    voice(
        "sky-wakes",
        40.0,
        &[
            t(0.0, WhaleLook, Used, 0.7).at_rate(0.9),
            t(1.0, PianoNote, Head, 0.4).at_rate(0.5),
            t(1.6, PianoNote, Head, 0.35).at_rate(0.75),
            t(2.2, PianoNote, Head, 0.35),
            t(2.8, PianoNote, Head, 0.35).at_rate(1.25),
            t(3.4, PianoNote, Head, 0.35).at_rate(1.5),
        ],
    ),
    voice(
        "sky-song",
        40.0,
        &[t(0.0, WhaleAnswer, Used, 0.5).at_rate(0.85)],
    )
    .spaced(3.0),
    voice(
        "sky-moors",
        14.0,
        &[
            t(0.0, WhaleLook, Used, 1.0),
            t(0.6, ImpactWood, Used, 0.5).at_rate(0.5),
            t(0.9, WashPast, Used, 0.4).at_rate(0.7),
        ],
    ),
];
