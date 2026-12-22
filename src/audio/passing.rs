//! What goes by on the slides under the hill and the rides of film, to the ear: single sounds that are tied to places
//! along a ride, as the things are that make them, so that they fit however fast somebody is. All
//! of them are quiet: the water in the slide is the loud thing there.

use super::cue::Sound;

/// One sound, or a row of the same, evenly spread along a ride.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// Where the first one is and where the one after the last would be, as fractions of the ride.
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
}

impl Row {
    /// Where number `k` is, as a fraction of the ride, and its playback rate.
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
    }
}

impl Row {
    const fn at_rate(mut self, from: f32, to: f32) -> Self {
        self.rate = (from, to);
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
        // A splice goes through the gate, and then the film stands up like a wave and goes over.
        "film-house-pier" => {
            const ROWS: &[Row] = &[
                row((0.50, 0.50), 1, ToyClick, 1.0, 0.40).at_rate(1.20, 1.20),
                row((0.57, 0.57), 1, TitleWhoosh, 1.0, 0.40).at_rate(0.70, 0.70),
            ];
            ROWS
        }
        // Two waiters with trays, the second on the ceiling. Where the corridor twists, it creaks.
        "corridor-house-hotel" => {
            const ROWS: &[Row] = &[
                row((0.29, 0.29), 1, GlassClink, 2.0, 0.40).at_rate(1.20, 1.20),
                row((0.32, 0.45), 2, BarrierCreak, 2.0, 0.20).at_rate(0.60, 0.70),
                row((0.54, 0.66), 2, BarrierCreak, 2.0, 0.20).at_rate(0.55, 0.65),
                row((0.66, 0.66), 1, GlassClink, 2.0, 0.40).at_rate(1.35, 1.35),
            ];
            ROWS
        }
        // The film catches twice, and stands; it burns; and then one is through.
        "beam-miniature-house" => {
            const ROWS: &[Row] = &[
                row((0.37, 0.45), 2, LeverClank, 3.0, 0.30).at_rate(1.40, 1.20),
                row((0.44, 0.44), 1, FilmOff, 3.0, 0.40),
                row((0.50, 0.58), 2, Flakes, 3.0, 0.30).at_rate(0.70, 0.60),
                row((0.58, 0.58), 1, TitleWhoosh, 1.0, 0.40).at_rate(0.60, 0.60),
            ];
            ROWS
        }
        _ => &[],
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
    use super::*;
    use crate::links::LINKS;

    #[test]
    fn what_goes_by_is_quiet_and_in_order() {
        let with = (LINKS.iter()).filter(|link| !passing(link.name).is_empty());
        assert_eq!(with.count(), 10, "seven under the hill and three of film");
        for row in LINKS.iter().flat_map(|link| passing(link.name)) {
            assert!(row.times > 0 && row.gain <= 0.4, "{row:?}");
            assert!(0.0 < row.along.0 && row.along.0 <= row.along.1 && row.along.1 < 1.0);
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
