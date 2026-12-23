//! The Cutting Room.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    // The wheel comes by a moment that is worth stopping at.
    voice(
        "cutting-moment",
        3.0,
        &[
            t(0.0, ToyClick, Used, 0.9).at_rate(0.72),
            t(0.05, SocketClunk, Used, 0.25).at_rate(1.5),
        ],
    )
    .spaced(0.12),
    // Time stands still, and all of the water with it.
    voice(
        "cutting-stands",
        4.0,
        &[
            t(0.0, GlassClink, Used, 0.32).at_rate(0.55),
            t(0.05, GlassClink, Used, 0.16).at_rate(1.65),
        ],
    )
    .spaced(0.5),
    // The chain before the slide falls to its foot, or back up.
    voice(
        "cutting-chain",
        5.0,
        &[
            t(0.0, SocketClunk, Used, 0.5).at_rate(1.3),
            t(0.03, ChainSwing, Used, 0.8),
        ],
    )
    .spaced(0.4),
    // Film running through a gate, for as long as a wheel turns.
    Voice {
        name: "cutting-film",
        list: &[],
        size: 3.0,
        gap: 0.0,
        keeps: Some(LoopGate),
    },
    // The slide, while it runs.
    Voice {
        name: "cutting-water",
        list: &[],
        size: 5.0,
        gap: 0.0,
        keeps: Some(LoopWater),
    },
    // Somebody goes into the pool, or comes out of it feet first.
    voice(
        "cutting-dive",
        6.0,
        &[t(0.0, SplashSmall, Used, 1.0).at_rate(0.72)],
    )
    .spaced(0.25),
    // The gust takes everything along.
    voice("cutting-gust", 6.0, &[t(0.0, PaperWhirl, Used, 0.8)]).spaced(1.0),
    // The lumps of water one climbs on, from the lowest up.
    voice(
        "cutting-note-1",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.8).at_rate(0.75),
            t(0.0, PianoNote, Used, 0.22).at_rate(0.75),
        ],
    ),
    voice(
        "cutting-note-2",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.8).at_rate(0.842),
            t(0.0, PianoNote, Used, 0.22).at_rate(0.842),
        ],
    ),
    voice(
        "cutting-note-3",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.8).at_rate(0.945),
            t(0.0, PianoNote, Used, 0.22).at_rate(0.945),
        ],
    ),
    voice(
        "cutting-note-4",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.8).at_rate(1.124),
            t(0.0, PianoNote, Used, 0.22).at_rate(1.124),
        ],
    ),
    voice(
        "cutting-note-5",
        5.0,
        &[
            t(0.0, GlassClink, Used, 0.85).at_rate(1.261),
            t(0.0, PianoNote, Used, 0.24).at_rate(1.261),
        ],
    ),
];
