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
