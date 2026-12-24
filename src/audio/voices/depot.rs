//! The late tram: a gate, a bell, a car that lets go of its rails, and the music they wait with.

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{Keeps, Voice, keeps, voice};
use Anchor::Used;

/// What the room calls out.
pub const VOICES: &[Voice] = &[
    voice("depot-takes", 1.0, &[t(0.0, Pickup, Used, 0.9)]),
    voice(
        "depot-hangs",
        1.5,
        &[
            t(0.0, SocketClunk, Used, 0.35).at_rate(1.2),
            t(0.12, ChainSwing, Used, 0.4),
        ],
    ),
    voice(
        "depot-gate",
        3.0,
        &[
            t(0.0, SocketClunk, Used, 0.27),
            t(0.2, GateSlide, Used, 0.6),
        ],
    ),
    voice("depot-bell", 6.0, &[t(0.0, TramBell, Used, 0.35)]),
    voice(
        "depot-lifts",
        6.0,
        &[
            t(0.5, BarrierCreak, Used, 0.8).at_rate(0.7),
            t(1.2, TitleWhoosh, Used, 0.5).at_rate(0.6),
        ],
    ),
    voice(
        "depot-rails",
        14.0,
        &[
            t(0.0, IronGroan, Used, 0.35).at_rate(0.55),
            t(1.2, TitleWhoosh, Used, 0.6).at_rate(0.5),
        ],
    ),
    keeps("depot-boombox", 3.0, Keeps::Loop(SummerSong)),
    // The same song as the others hear it out of two small pads of foam.
    keeps("depot-walkman", 1.0, Keeps::Loop(SummerThin)),
    voice("depot-press", 1.0, &[t(0.0, ToyClick, Used, 0.9)]),
    voice(
        "depot-shutter",
        1.0,
        &[t(0.0, ToyClick, Used, 0.8).at_rate(0.7)],
    ),
    voice("depot-ball", 1.5, &[t(0.0, ImpactBall, Used, 1.0)]),
];
