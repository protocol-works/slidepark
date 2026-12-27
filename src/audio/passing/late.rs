//! What goes by on the rides of the last lap, to the ear. The notes are those of the old piano and of the rim of a
//! glass.

use super::super::cue::Sound::{self, *};
use super::{Row, Unit, row};
use crate::links::{ear, late};

/// One sound at `at`.
const fn one(unit: Unit, at: f32, sound: Sound, gain: f32, rate: f32) -> Row {
    Row {
        unit,
        ..row((at, at), 1, sound, 1.0, gain).at_rate(rate, rate)
    }
}

/// The same, exactly as high as it is written.
const fn note(unit: Unit, at: f32, sound: Sound, gain: f32, rate: f32) -> Row {
    Row {
        note: true,
        ..one(unit, at, sound, gain, rate)
    }
}

/// What the ball makes when a hand or the water touches it.
const fn ball(k: usize) -> Row {
    let (at, wet) = late::BALL[k];
    let row = if wet {
        one(Unit::Seconds, at, SplashSmall, 0.20, 1.5)
    } else {
        one(Unit::Seconds, at, ImpactBall, 0.35, 0.75)
    };
    Row { ahead: 2.0, ..row }
}

/// The last tram, by its seconds: she looks in and goes on, the water comes and goes and the ball is on it, and then
/// there are the petals.
const TRAM: &[Row] = &{
    const S: Unit = Unit::Seconds;
    const LOOKS: (f32, f32) = late::LOOKS_IN;
    const IN: f32 = late::WATER[0] + 2.0;
    const OUT: f32 = late::WATER[2] + 1.5;
    const P: f32 = late::PETALS[1];
    [
        one(S, LOOKS.0 + 0.2, WhaleLook, 0.80, 0.85),
        one(S, LOOKS.1 + 1.5, WashPast, 0.40, 0.70),
        one(S, IN, Slosh, 0.25, 0.80),
        one(S, IN + 0.1, WashPast, 0.10, 1.00),
        one(S, OUT, Slosh, 0.25, 1.30),
        one(S, OUT + 0.5, Drip, 0.16, 1.10),
        one(S, OUT + 1.0, Drip, 0.12, 0.90),
        ball(0),
        ball(1),
        ball(2),
        ball(3),
        ball(4),
        ball(5),
        ball(6),
        ball(7),
        ball(8),
        ball(9),
        ball(10),
        note(S, P, GlassClink, 0.15, 1.0),
        note(S, P + 1.6, GlassClink, 0.15, 1.25),
        note(S, P + 3.2, GlassClink, 0.15, 1.125),
        note(S, P + 4.8, GlassClink, 0.15, 1.5),
        note(S, P + 6.4, GlassClink, 0.15, 1.6875),
        note(S, P, PianoNote, 0.10, 0.5),
        note(S, P + 3.2, PianoNote, 0.10, 0.5625),
        note(S, P + 6.4, PianoNote, 0.10, 0.75),
    ]
};

/// Into the sea, out of it, and in for good.
const STAR: &[Row] = &{
    const S: Unit = Unit::Share;
    const D: [f32; 3] = ear::STAR_DIVES;
    [
        one(S, D[0], Slosh, 0.35, 0.80),
        one(S, D[0] + 0.001, WashPast, 0.15, 1.00),
        one(S, D[1], Slosh, 0.30, 1.30),
        one(S, D[1] + 0.008, Drip, 0.20, 1.10),
        one(S, D[1] + 0.018, Drip, 0.15, 0.90),
        one(S, D[2], Slosh, 0.35, 0.75),
        one(S, D[2] + 0.001, WashPast, 0.15, 0.90),
    ]
};

/// She breathes out, and one is out with it.
const WHALE: &[Row] = &[
    // One sits down in it.
    one(Unit::Share, 0.004, SplashSmall, 0.30, 0.80),
    one(Unit::Share, 0.055, Slosh, 0.16, 0.90),
    one(Unit::Share, ear::WITHIN.1, TitleWhoosh, 0.40, 0.60),
    one(Unit::Share, ear::WITHIN.1 + 0.004, WashPast, 0.25, 1.30),
];

/// The two teeth of the claw, the three glasses of the lens, and on the beam only the piano.
const BEAM: &[Row] = &{
    const S: Unit = Unit::Share;
    const OUT: f32 = ear::LENS[2];
    [
        one(S, ear::CLAW[0], LeverClank, 0.25, 0.60),
        one(S, ear::CLAW[1], LeverClank, 0.25, 0.62),
        note(S, ear::LENS[0], GlassClink, 0.30, 0.75),
        note(S, ear::LENS[1], GlassClink, 0.30, 0.842),
        note(S, ear::LENS[2], GlassClink, 0.30, 1.124),
        note(S, ear::LENS[0], PianoNote, 0.18, 0.75),
        note(S, ear::LENS[1], PianoNote, 0.18, 0.842),
        note(S, ear::LENS[2], PianoNote, 0.18, 1.124),
        note(S, OUT + 0.035, PianoNote, 0.16, 1.0),
        note(S, OUT + 0.065, PianoNote, 0.14, 0.842),
        note(S, OUT + 0.095, PianoNote, 0.12, 0.75),
        note(S, OUT + 0.125, PianoNote, 0.10, 0.5),
    ]
};

/// Three ways down, a note for each.
const BORE: &[Row] = &{
    const M: Unit = Unit::Metres;
    const AT: f32 = ear::BORE[1];
    [
        note(M, AT, GlassClink, 0.25, 0.75),
        note(M, AT + 2.0, GlassClink, 0.25, 1.0),
        note(M, AT + 4.0, GlassClink, 0.25, 1.25),
        note(M, AT, PianoNote, 0.14, 0.75),
        note(M, AT + 2.0, PianoNote, 0.14, 1.0),
        note(M, AT + 4.0, PianoNote, 0.14, 1.25),
    ]
};

/// What goes by on the ride of the last lap called `link`.
pub fn passing(link: &str) -> &'static [Row] {
    match link {
        "tram-depot-terminus" => TRAM,
        "slide-terminus-deep-sky" => STAR,
        "slide-deep-sky-terminus" => WHALE,
        "slide-cutting-terminus" => BEAM,
        "slide-yous-terminus" => BORE,
        _ => &[],
    }
}
