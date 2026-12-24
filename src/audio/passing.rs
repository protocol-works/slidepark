//! What goes by on the slides under the hill and the rides of film, to the ear: single sounds that are tied to places
//! along a ride, as the things are that make them, so that they fit however fast somebody is. All
//! of them are quiet: the water in the slide is the loud thing there. Those of the last lap are in
//! `passing/late.rs`.

mod late;

use super::cue::Sound;

/// What the places along a ride are told in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Unit {
    /// Fractions of the ride.
    #[default]
    Share,
    /// Metres along it.
    Metres,
    /// Seconds of the last tram.
    Seconds,
}

/// One sound, or a row of the same, evenly spread along a ride.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// Where the first one is and where the one after the last would be.
    pub along: (f32, f32),
    /// How many there are.
    pub times: u8,
    /// What plays.
    pub sound: Sound,
    /// How far ahead of the rider it comes from, in metres.
    pub ahead: f32,
    /// Linear gain.
    pub gain: f32,
    /// The playback rate of the first, and what it runs to by the end of the row.
    pub rate: (f32, f32),
    /// Whether what makes it is only there in 1936.
    pub film: bool,
    /// What [`Self::along`] is told in.
    pub unit: Unit,
    /// Whether it is a note, which is played exactly as it is written.
    pub note: bool,
}

impl Row {
    /// Where number `k` is, and its playback rate.
    pub fn nth(&self, k: u8) -> (f32, f32) {
        let on = f32::from(k) / f32::from(self.times.max(1));
        let mix = |(from, to): (f32, f32)| from + (to - from) * on;
        (mix(self.along), mix(self.rate))
    }
}

const fn row(along: (f32, f32), times: u8, sound: Sound, ahead: f32, gain: f32) -> Row {
    Row {
        along,
        times,
        sound,
        ahead,
        gain,
        rate: (1.0, 1.0),
        film: false,
        unit: Unit::Share,
        note: false,
    }
}

/// The platform and the first bend before the straight of a ride of film.
const BEFORE: f32 = 8.1;
/// The second bend and the run into the room after it.
const AFTER: f32 = 9.6;

/// How long all of a ride of film is whose straight is `long`, in metres.
pub const fn course(long: f32) -> f32 {
    BEFORE + long + AFTER
}

/// The same for a ride of film whose straight is `long` metres: its places are metres along that,
/// as they are where the ride is built.
const fn on(long: f32, along: (f32, f32), times: u8, sound: Sound, ahead: f32, gain: f32) -> Row {
    let all = course(long);
    let along = ((BEFORE + along.0) / all, (BEFORE + along.1) / all);
    row(along, times, sound, ahead, gain)
}

impl Row {
    const fn at_rate(mut self, from: f32, to: f32) -> Self {
        self.rate = (from, to);
        self
    }

    const fn in_film(mut self) -> Self {
        self.film = true;
        self
    }
}

/// What goes by on the slide called `link`.
pub fn passing(link: &str) -> &'static [Row] {
    use Sound::*;
    match link {
        // Somebody swims along over the glass, before the bath and after it.
        "slide-hall-deep-end" => {
            const ROWS: &[Row] = &[
                row((0.18, 0.31), 3, Slosh, 3.0, 0.22).at_rate(0.80, 0.86),
                row((0.70, 0.92), 5, Slosh, 3.0, 0.24).at_rate(0.84, 0.76),
            ];
            ROWS
        }
        // Somebody walks along outside the boards, with a lantern.
        "slide-hall-whale" => {
            const ROWS: &[Row] = &[row((0.70, 0.94), 9, StepWood, 3.2, 0.30).at_rate(0.74, 0.70)];
            ROWS
        }
        // And back with them; then a lamp swings on its flex that somebody has just let go.
        "slide-whale-hall" => {
            const ROWS: &[Row] = &[
                row((0.24, 0.47), 6, StepWood, 3.2, 0.30).at_rate(0.70, 0.74),
                row((0.80, 0.91), 2, ChainSwing, 3.0, 0.32).at_rate(1.30, 1.10),
            ];
            ROWS
        }
        // The lamp on its rail runs into the stop; behind the ports somebody large is overtaken.
        "slide-hall-cistern" => {
            const ROWS: &[Row] = &[
                row((TROLLEY.1, TROLLEY.1), 1, PipeKnock, 2.0, 0.40).at_rate(1.35, 1.35),
                row((0.69, 0.69), 1, WashPast, 0.0, 0.30).at_rate(0.85, 0.85),
            ];
            ROWS
        }
        // A lamp comes on over every joint; what drips goes up, and so does its note; and at the
        // open hatch a rope of water leaves the slide.
        "slide-cistern-hall" => {
            const ROWS: &[Row] = &[
                row((0.19, 0.43), 5, ToyClick, 6.0, 0.18).at_rate(1.45, 1.60),
                row((0.25, 0.49), 8, Drip, 1.5, 0.30).at_rate(0.75, 1.70),
                row((0.86, 0.86), 1, WaterStart, 3.0, 0.28).at_rate(1.35, 1.35),
            ];
            ROWS
        }
        // Her young come to meet the duck, and one is late.
        "slide-deep-end-hall" => {
            const ROWS: &[Row] = &[
                row((0.74, 0.87), 6, DuckSqueak, 4.0, 0.26).at_rate(1.50, 1.75),
                row((0.93, 0.93), 1, DuckSqueak, 2.0, 0.30).at_rate(1.65, 1.65),
            ];
            ROWS
        }
        // Wet feet run on ahead along the ceiling, and drip.
        "slide-hall-hall" => {
            const ROWS: &[Row] = &[
                row((0.713, 0.928), 10, StepBare, 4.5, 0.36).at_rate(1.00, 1.12),
                row((0.77, 0.95), 3, Drip, 1.0, 0.28).at_rate(1.00, 1.20),
            ];
            ROWS
        }
        // A splice goes through the gate, and then the film stands up like a wave and goes over. It is
        // cranked, in 1936 by two people: a pawl clicks for every notch of the roller.
        "film-house-pier" => {
            const L: f32 = 70.0;
            const ROWS: &[Row] = &[
                on(L, (37.0, 37.0), 1, ToyClick, 1.0, 0.40).at_rate(1.20, 1.20),
                on(L, (42.0, 42.0), 1, TitleWhoosh, 1.0, 0.40).at_rate(0.70, 0.70),
                on(L, (54.0, 54.0), 1, Slosh, 2.0, 0.40).at_rate(0.60, 0.60),
                on(L, (43.0, 57.0), 12, LeverClank, 4.0, 0.16).at_rate(1.70, 1.60),
            ];
            ROWS
        }
        // Two waiters with trays, the second on the ceiling, whose wine goes up into the glass.
        // Where the corridor twists, it creaks, and at its end the keys of all the rooms swing. In 1936
        // somebody shuts a door again.
        "corridor-house-hotel" => {
            const L: f32 = 75.0;
            const ROWS: &[Row] = &[
                on(L, (13.5, 13.5), 1, GlassClink, 2.0, 0.40).at_rate(1.20, 1.20),
                on(L, (17.0, 35.0), 3, BarrierCreak, 2.0, 0.22).at_rate(0.60, 0.70),
                on(L, (38.0, 56.0), 3, BarrierCreak, 2.0, 0.22).at_rate(0.55, 0.65),
                on(L, (53.0, 56.5), 5, Drip, 2.5, 0.22).at_rate(0.80, 1.60),
                on(L, (55.5, 55.5), 1, GlassClink, 2.0, 0.40).at_rate(1.35, 1.35),
                // Room keys, on two rails.
                on(L, (59.5, 70.5), 9, GlassClink, 1.5, 0.13).at_rate(1.75, 2.00),
                on(L, (15.5, 15.5), 1, GateSlide, 3.0, 0.14)
                    .at_rate(1.60, 1.60)
                    .in_film(),
                on(L, (17.0, 17.0), 1, ImpactWood, 1.5, 0.40)
                    .at_rate(0.70, 0.70)
                    .in_film(),
            ];
            ROWS
        }
        // A tree is stood on the hill, in 1936 by two gloved hands, which pat the ground round it.
        "model-house-miniature" => {
            const ROWS: &[Row] = &[
                row((0.57, 0.57), 1, ImpactSoft, 6.0, 0.40).at_rate(0.60, 0.60),
                row((0.59, 0.63), 2, ClapGlove, 6.0, 0.24)
                    .at_rate(0.70, 0.65)
                    .in_film(),
            ];
            ROWS
        }
        // The rows of the audience, where in 1936 somebody claps with gloves on now and then.
        "beam-pier-house" | "beam-hotel-house" => {
            const L: f32 = 63.0;
            const ROWS: &[Row] = &[on(L, (14.0, 44.0), 7, ClapGlove, 1.5, 0.20)
                .at_rate(0.95, 0.85)
                .in_film()];
            ROWS
        }
        // The film catches in its gate four times, and stands, and so does the trolley, at 25.6 m; it
        // burns, and there is a hole; and those behind it get up from their seats, and clap.
        "beam-miniature-house" => {
            const L: f32 = 57.0;
            const ROWS: &[Row] = &[
                on(L, (11.0, 15.0), 2, ClapGlove, 1.5, 0.20).in_film(),
                on(L, (16.0, 20.8), 4, LeverClank, 4.0, 0.32).at_rate(1.40, 1.00),
                on(L, (20.5, 20.5), 1, FilmOff, 4.0, 0.40),
                on(L, (23.6, 25.9), 4, Flakes, 3.0, 0.32).at_rate(0.75, 0.55),
                on(L, (25.5, 25.5), 1, BarrierCreak, 0.5, 0.26).at_rate(0.80, 0.80),
                on(L, (25.6, 25.6), 1, TitleWhoosh, 3.0, 0.40).at_rate(0.60, 0.60),
                on(L, (25.7, 25.7), 1, LeverClank, 0.5, 0.30).at_rate(0.75, 0.75),
                on(L, (26.2, 30.6), 5, ImpactSoft, 5.0, 0.16)
                    .at_rate(1.30, 1.55)
                    .in_film(),
                on(L, (31.0, 41.0), 5, ClapGlove, 1.5, 0.20)
                    .at_rate(0.98, 0.88)
                    .in_film(),
            ];
            ROWS
        }
        _ => late::passing(link),
    }
}

/// From where to where the lamp on the rail runs ahead of the rider on the way to the Cistern.
const TROLLEY: (f32, f32) = (0.155, 0.316);

/// How loud its wheels are `at` a fraction of the slide called `link`.
pub fn trolley(link: &str, at: f32) -> f32 {
    const FADE: f32 = 0.012;
    if link != "slide-hall-cistern" {
        return 0.0;
    }
    let edge = (at - TROLLEY.0).min(TROLLEY.1 - at) / FADE;
    0.26 * edge.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::Sound::*;
    use super::*;
    use crate::links::LINKS;

    #[test]
    fn what_goes_by_is_quiet_and_in_order() {
        let with = (LINKS.iter()).filter(|link| !passing(link.name).is_empty());
        assert_eq!(
            with.count(),
            13 + 5,
            "seven under the hill, six of film and five of the last lap"
        );
        for row in LINKS.iter().flat_map(|link| passing(link.name)) {
            // What begins softly may be as loud as it is large.
            let soft = [WhaleLook, WashPast, TitleWhoosh].contains(&row.sound);
            let most = if soft { 0.8 } else { 0.4 };
            assert!(row.times > 0 && row.gain <= most, "{row:?}");
            assert!(0.0 < row.along.0 && row.along.0 <= row.along.1);
            assert!(row.unit != Unit::Share || row.along.1 < 1.0, "{row:?}");
            for k in 0..row.times {
                assert!((0.5..=2.0).contains(&row.nth(k).1), "{row:?}");
            }
        }
    }

    #[test]
    fn the_wheels_are_heard_until_the_lamp_stops() {
        assert_eq!(trolley("slide-hall-cistern", 0.10), 0.0);
        assert!(trolley("slide-hall-cistern", 0.25) > 0.2);
        assert_eq!(trolley("slide-hall-cistern", 0.33), 0.0);
        assert_eq!(trolley("slide-hall-whale", 0.25), 0.0);
    }
}
