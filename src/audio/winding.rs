//! What is heard while a wheel goes round under the hand, besides its own squeal and its pawl: single
//! sounds that are tied to how far it has gone, not to the clock, for the hand may rest.

use super::cue::Sound;
use crate::zones::WHALE_GAPS;

/// A sound at a place on a wheel's way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    /// How far round, `0.0..=1.0` of all of it.
    pub at: f32,
    /// What plays.
    pub sound: Sound,
    /// Linear gain.
    pub gain: f32,
    /// Playback rate.
    pub rate: f32,
}

const fn at(at: f32, sound: Sound, gain: f32, rate: f32) -> Mark {
    Mark {
        at,
        sound,
        gain,
        rate,
    }
}

/// What the wheel at `x` along the room `zone` does that is worked with `verb`.
pub fn winding(zone: &str, verb: &str, x: f32) -> &'static [Mark] {
    use Sound::{ImpactMetal, IronGroan, PipeKnock, ToyClick, WaterCough, WaterStart};
    // The gate lets go of its sill, and what stands behind it comes under it.
    const GATE: &[Mark] = &[
        at(0.02, IronGroan, 0.35, 1.25),
        at(0.06, WaterStart, 0.45, 0.85),
    ];
    // The three joints of the pipe (`TEMPER` in the whale hall's `draw`). In one the water knocks
    // as the run closes up.
    const KNOCKS: &[Mark] = &[
        at(0.30, PipeKnock, 0.70, 0.90),
        at(0.52, PipeKnock, 0.50, 1.06),
        at(0.74, ToyClick, 0.35, 1.30),
        at(0.80, PipeKnock, 0.65, 0.96),
        at(0.88, ToyClick, 0.35, 1.22),
    ];
    // One sits in paint and rust and comes in jerks, five of them.
    const STIFF: &[Mark] = &[
        at(0.05, IronGroan, 0.30, 1.75),
        at(0.15, ImpactMetal, 0.22, 1.30),
        at(0.35, ImpactMetal, 0.24, 1.22),
        at(0.45, IronGroan, 0.28, 1.95),
        at(0.55, ImpactMetal, 0.26, 1.28),
        at(0.75, ImpactMetal, 0.26, 1.18),
        at(0.95, ImpactMetal, 0.30, 1.10),
    ];
    // And one breathes out what has been in there for years.
    const BREATHES: &[Mark] = &[
        at(0.28, WaterCough, 0.35, 0.60),
        at(0.74, ToyClick, 0.35, 1.26),
        at(0.88, ToyClick, 0.35, 1.34),
    ];
    // The plug comes out of its seat: air comes up round it, and then the pipe takes a first mouthful.
    const PLUG: &[Mark] = &[
        at(0.10, IronGroan, 0.25, 1.60),
        at(0.36, WaterCough, 0.25, 1.35),
        at(0.63, WaterCough, 0.35, 1.10),
        at(0.88, WaterCough, 0.50, 0.85),
    ];
    match (zone, verb) {
        ("cistern", "Wind up") => GATE,
        ("deep-end", "Open") => PLUG,
        ("whale", "Draw home") => {
            let near = |gap: f32| (x - gap).abs() < 1.0;
            match WHALE_GAPS.map(near) {
                [true, _, _] => KNOCKS,
                [_, true, _] => STIFF,
                _ => BREATHES,
            }
        }
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_joint_has_a_voice_of_its_own_and_in_order() {
        let lists = WHALE_GAPS.map(|x| winding("whale", "Draw home", x + 0.3));
        assert!(lists[0] != lists[1] && lists[1] != lists[2] && lists[0] != lists[2]);
        let others = [("cistern", "Wind up"), ("deep-end", "Open")];
        let others = others.map(|(zone, verb)| winding(zone, verb, 0.0));
        for list in lists.iter().chain(&others) {
            assert!(!list.is_empty());
            assert!(list.windows(2).all(|w| w[0].at < w[1].at));
            assert!(list.iter().all(|m| 0.0 < m.at && m.at < 1.0));
            assert!(list.iter().all(|m| (0.5..=2.0).contains(&m.rate)));
        }
        assert!(winding("whale", "Open", 8.4).is_empty());
    }
}
