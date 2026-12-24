//! What every room of the last lap plays with: a glass, a piano, water, wood, a breath and a hum, at whatever rate a
//! room asks for ([`crate::interact::film::Acts::note`]), and what it keeps going
//! ([`crate::interact::film::Acts::keep`]).

use super::super::cue::Sound::*;
use super::super::zones::{Anchor, t};
use super::{AT_ONCE, Keeps, Voice, keeps, voice};
use Anchor::Used;

/// See the head of this file. The gains leave the last word to the room.
pub const VOICES: &[Voice] = &[
    // Every small answer, and something that is whole.
    voice(
        "late-note",
        8.0,
        &[t(0.0, GlassClink, Used, 0.5), t(0.0, PianoNote, Used, 0.3)],
    ),
    voice(
        "late-chord",
        12.0,
        &[
            t(0.0, GlassClink, Used, 0.5),
            t(0.0, PianoNote, Used, 0.6).at_rate(0.5),
            t(0.02, PianoNote, Used, 0.6).at_rate(0.75),
            t(0.04, PianoNote, Used, 0.6),
        ],
    ),
    // The same from far overhead: a station.
    voice(
        "late-far",
        60.0,
        &[
            t(0.0, TitleWhoosh, Used, 1.0).at_rate(0.6),
            t(0.4, GlassClink, Used, 0.6).at_rate(0.5),
            t(0.4, PianoNote, Used, 0.4).at_rate(0.5),
        ],
    ),
    // An arch of it, on its way down.
    voice(
        "late-arch",
        40.0,
        &[t(0.0, GlassClink, Used, 0.6), t(0.0, PianoNote, Used, 0.4)],
    ),
    // Something large moves, softly.
    voice("late-breath", 12.0, &[t(0.0, TitleWhoosh, Used, 1.0)]),
    // Into water, and out of it.
    voice(
        "late-under",
        12.0,
        &[
            t(0.0, Slosh, Used, 1.0).at_rate(0.8),
            t(0.1, WashPast, Used, 0.4),
        ],
    ),
    voice(
        "late-out",
        12.0,
        &[
            t(0.0, Slosh, Used, 1.0).at_rate(1.3),
            t(0.5, Drip, Used, 0.6).at_rate(1.1),
            t(1.0, Drip, Used, 0.45).at_rate(0.9),
        ],
    ),
    // The whale.
    voice("late-hum", 20.0, &[t(0.0, WhaleLook, Used, 1.0)]),
    voice("late-wash", 20.0, &[t(0.0, WashPast, Used, 1.0)]),
    // Knocks, latches, bricks, parts of a roof.
    voice("late-wood", 4.0, &[t(0.0, ImpactWood, Used, 1.0)]),
    voice("late-part", 14.0, &[t(0.0, ImpactWood, Used, 1.0)]),
    voice("late-click", 1.5, &[t(0.0, ToyClick, Used, 1.0)]),
    voice("late-land", 4.0, &[t(0.0, Land, Used, 1.0)]),
    voice("late-slosh", 6.0, &[t(0.0, Slosh, Used, 1.0)]),
    voice("late-ball", 6.0, &[t(0.0, ImpactBall, Used, 1.0)]),
    voice("late-iris", 8.0, &[t(0.0, GateSlide, Used, 1.0)]),
    voice("late-pours", 8.0, &[t(0.0, WaterStart, Used, 1.0)]),
    voice("late-rises", 6.0, &[t(0.0, GlassBrush, Used, 1.0)]),
    voice("late-sting", 8.0, &[t(0.0, TitleSting, Used, 1.0)]),
    voice("late-paper", 8.0, &[t(0.0, PaperWhirl, Used, 1.0)]),
    // The great clock, far away.
    voice("late-toll", 30.0, &[t(0.0, BellToll, Used, 0.35)]),
    // A shutter of slats goes up.
    voice(
        "yous-shutter",
        7.0,
        &[t(0.0, ShutterUp, Used, 1.0), t(0.05, ChainSwing, Used, 0.5)],
    ),
    voice("late-chain", 7.0, &[t(0.0, ChainSwing, Used, 1.0)]),
    // What goes on. The chord of the whole lap, a tone and another beside it, many slippers.
    keeps("late-glass", 12.0, Keeps::Loop(LoopGlass)),
    keeps("late-tone", 6.0, Keeps::Loop(ToneGlass)).ends(AT_ONCE),
    keeps("late-tone-2", 6.0, Keeps::Loop(ToneGlass1)).ends(AT_ONCE),
    keeps("late-robes", 10.0, Keeps::Loop(LoopRobes)),
    // The current of a station that is not quite dead.
    keeps("late-current", 12.0, Keeps::Loop(LoopHum)),
    keeps("late-motor", 8.0, Keeps::Loop(TramMotor)).ends(AT_ONCE),
    // A splash that stands in the air, and is only heard while time goes.
    keeps("cutting-crown", 6.0, Keeps::Loop(RideFlume)).ends(AT_ONCE),
    // The air of the first room, through the gap of the last door.
    keeps("late-home", 4.0, Keeps::Bed(AmbObservatory)),
    // Nothing: the gain is how much of the air is gone.
    keeps("late-hush", 1.0, Keeps::Hush).ends((0.05, 0.2)),
];
