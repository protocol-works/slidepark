//! The late tram: a gate, a bell, a car that lets go of its rails, and the music they wait with.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Voice, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    voice("depot-takes", 1.0, &[t(0.0, Pickup, Used, 0.9)]),
    voice(
        "depot-hangs",
        1.5,
        &[
            t(0.0, SocketClunk, Used, 0.9).at_rate(1.2),
            t(0.12, ChainSwing, Used, 0.4),
        ],
    ),
    voice(
        "depot-gate",
        3.0,
        &[t(0.0, SocketClunk, Used, 0.6), t(0.2, GateSlide, Used, 1.0)],
    ),
    voice("depot-bell", 6.0, &[t(0.0, TramBell, Used, 1.0)]),
    voice(
        "depot-lifts",
        6.0,
        &[
            t(0.5, BarrierCreak, Used, 0.8).at_rate(0.7),
            t(1.2, IronGroan, Used, 0.9).at_rate(0.8),
        ],
    ),
    voice(
        "depot-rails",
        14.0,
        &[
            t(0.0, IronGroan, Used, 1.0).at_rate(0.55),
            t(2.0, IronGroan, Used, 0.7).at_rate(0.7),
        ],
    ),
    voice("depot-boombox", 3.0, &[t(0.0, SummerSong, Used, 1.0)]),
    // The same song as the others hear it out of two small pads of foam.
    voice("depot-walkman", 0.8, &[t(0.0, SummerThin, Used, 1.0)]),
    voice("depot-press", 0.8, &[t(0.0, ToyClick, Used, 0.9)]),
    voice(
        "depot-shutter",
        0.8,
        &[t(0.0, ToyClick, Used, 0.8).at_rate(0.7)],
    ),
    voice("depot-ball", 1.5, &[t(0.0, ImpactBall, Used, 1.0)]),
];
