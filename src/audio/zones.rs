//! What each zone sounds like: its ambience bed, its floor, the sounds of its puzzle steps,
//! what plays when the puzzle is solved, and the material of each loose item. Plain tables,
//! keyed by the zone's registry name and the puzzle's prompt verbs, so a zone that changes
//! its puzzle falls back to generic sounds rather than breaking.

use super::cue::{HILLSIDE_BED, Sound};
use super::observe::PartKind;

/// Where a puzzle sound comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The part the player just used.
    Used,
    /// The zone's exit (slide mouth, shutter, gate).
    Exit,
    /// The fixture of the zone's last puzzle step.
    Machine,
    /// The light the puzzle switches on (the projector), else the machine.
    Lamp,
}

/// A sound some time after a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timed {
    /// Seconds after the moment.
    pub delay: f32,
    /// What plays.
    pub sound: Sound,
    /// Where.
    pub anchor: Anchor,
    /// Linear gain.
    pub gain: f32,
}

const fn t(delay: f32, sound: Sound, anchor: Anchor, gain: f32) -> Timed {
    Timed {
        delay,
        sound,
        anchor,
        gain,
    }
}

/// A machine that keeps running once the puzzle is solved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Running {
    /// The loop.
    pub sound: Sound,
    /// Where it is.
    pub anchor: Anchor,
    /// Seconds after solving before it starts.
    pub delay: f32,
    /// Linear gain.
    pub gain: f32,
}

/// The floor under the player's feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// Stone, tiles, concrete.
    Stone,
    /// Boards and carpet over boards.
    Wood,
    /// Shallow standing water.
    Water,
}

impl Surface {
    /// The footstep of this surface.
    pub fn step(self) -> Sound {
        match self {
            Surface::Stone => Sound::StepStone,
            Surface::Wood => Sound::StepWood,
            Surface::Water => Sound::StepWater,
        }
    }

    /// The landing of this surface.
    pub fn land(self) -> Sound {
        match self {
            Surface::Water => Sound::LandWater,
            _ => Sound::Land,
        }
    }
}

/// The ambience bed of a zone (an index into [`super::cue::BEDS`]).
pub fn bed(zone: &str) -> usize {
    match zone {
        "observatory" => 0,
        "greenhouse" => 1,
        "cinema" => 2,
        "depot" => 3,
        _ => HILLSIDE_BED,
    }
}

/// Height of the greenhouse's standing water above its floor (`WATER_Y` in the zone).
const GREENHOUSE_WATER: f32 = 0.14;

/// The floor of `zone` under feet at height `feet_y`.
pub fn surface(zone: &str, feet_y: f32) -> Surface {
    match zone {
        "greenhouse" if feet_y < GREENHOUSE_WATER - 0.02 => Surface::Water,
        "cinema" => Surface::Wood,
        _ => Surface::Stone,
    }
}

/// What plays when a puzzle step is done with the part prompting `verb`.
pub fn step(zone: &str, verb: &str, kind: PartKind) -> &'static [Timed] {
    use Anchor::Used;
    const CLUNK: &[Timed] = &[t(0.0, Sound::SocketClunk, Used, 0.9)];
    const LEVER: &[Timed] = &[t(0.0, Sound::LeverClank, Used, 0.9)];
    const TIMBER: &[Timed] = &[t(0.0, Sound::TimberLaid, Used, 1.0)];
    const FILM: &[Timed] = &[t(0.0, Sound::FilmCan, Used, 0.9)];
    const FUSE: &[Timed] = &[t(0.0, Sound::FuseSeat, Used, 1.0)];
    const KNIFE: &[Timed] = &[t(0.05, Sound::KnifeSwitch, Used, 1.0)];
    match (zone, verb) {
        ("observatory", "Fit handwheel on") => CLUNK,
        // The squeal of the turning wheel was the sound; the solve follows at once.
        ("observatory", "Turn") => &[],
        ("greenhouse", "Lay section on") => TIMBER,
        ("greenhouse", "Pull") => LEVER,
        ("cinema", "Load") => FILM,
        ("cinema", "Send up") => LEVER,
        ("depot", "Fit fuse in") => FUSE,
        ("depot", "Throw") => KNIFE,
        _ => match kind {
            PartKind::Socket => CLUNK,
            PartKind::Fixture => LEVER,
        },
    }
}

/// What plays when the puzzle of `zone` is solved; the delays follow the zone's effects.
pub fn solved(zone: &str) -> &'static [Timed] {
    use Anchor::{Exit, Lamp, Machine, Used};
    // Water through the pipes, then the barrier boom swings up (0.5 s, for 1.6 s).
    const OBSERVATORY: &[Timed] = &[
        t(0.0, Sound::ValveOpen, Machine, 1.0),
        t(0.5, Sound::BarrierCreak, Exit, 0.8),
    ];
    // Water down the flume from 0.6 s, the chain barrier swings away at 1.8 s.
    const GREENHOUSE: &[Timed] = &[
        t(0.6, Sound::WaterStart, Exit, 0.9),
        t(1.8, Sound::ChainSwing, Exit, 0.7),
    ];
    // The hoist lifts the reel (0.4 s, for 2.4 s), the projector starts (3.2 s), the shutter
    // rolls up (3.8 s, for 2.6 s).
    const CINEMA: &[Timed] = &[
        t(0.4, Sound::HoistChain, Used, 0.9),
        t(3.2, Sound::ProjectorStart, Lamp, 1.0),
        t(3.8, Sound::ShutterUp, Exit, 0.9),
    ];
    // Pilot and lamps come on (0.3 s to 1.4 s), the gate folds open (1.3 s).
    const DEPOT: &[Timed] = &[
        t(0.3, Sound::PowerOn, Machine, 1.0),
        t(1.3, Sound::GateSlide, Exit, 0.8),
    ];
    const OTHER: &[Timed] = &[t(0.0, Sound::SocketClunk, Exit, 0.8)];
    match zone {
        "observatory" => OBSERVATORY,
        "greenhouse" => GREENHOUSE,
        "cinema" => CINEMA,
        "depot" => DEPOT,
        _ => OTHER,
    }
}

/// The machine that keeps running in `zone` once solved, if any.
pub fn running(zone: &str) -> Option<Running> {
    let run = |sound, anchor, delay, gain| Running {
        sound,
        anchor,
        delay,
        gain,
    };
    match zone {
        "observatory" => Some(run(Sound::LoopWater, Anchor::Exit, 1.0, 0.7)),
        "greenhouse" => Some(run(Sound::LoopWater, Anchor::Exit, 1.6, 0.8)),
        "cinema" => Some(run(Sound::LoopProjector, Anchor::Lamp, 3.8, 0.8)),
        "depot" => Some(run(Sound::LoopHum, Anchor::Machine, 0.8, 0.6)),
        _ => None,
    }
}

/// The impact sound of a loose item, by its name.
pub fn impact(item: &str) -> Sound {
    match item {
        "handwheel" | "tin mug" | "film reel" | "oil can" => Sound::ImpactMetal,
        "flume section" => Sound::ImpactWood,
        "flowerpot" | "fuse" => Sound::ImpactCeramic,
        _ => Sound::ImpactSoft,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::ZONES;

    #[test]
    fn every_zone_has_its_own_bed_and_a_solve() {
        let mut beds: Vec<usize> = ZONES.iter().map(|z| bed(z.name)).collect();
        beds.dedup();
        assert_eq!(beds.len(), ZONES.len(), "a bed per zone");
        assert!(!beds.contains(&HILLSIDE_BED));
        for zone in &ZONES {
            assert!(!solved(zone.name).is_empty(), "{}", zone.name);
            assert!(running(zone.name).is_some(), "{}", zone.name);
        }
    }

    #[test]
    fn unknown_parts_fall_back_to_generic_sounds() {
        assert_eq!(
            step("nowhere", "Poke", PartKind::Socket)[0].sound,
            Sound::SocketClunk
        );
        assert_eq!(
            step("nowhere", "Poke", PartKind::Fixture)[0].sound,
            Sound::LeverClank
        );
        assert_eq!(
            step("greenhouse", "Lay section on", PartKind::Socket)[0].sound,
            Sound::TimberLaid
        );
    }

    #[test]
    fn the_greenhouse_floor_is_wet_below_the_waterline() {
        assert_eq!(surface("greenhouse", 0.0), Surface::Water);
        assert_eq!(surface("greenhouse", 0.4), Surface::Stone);
        assert_eq!(surface("cinema", 0.0), Surface::Wood);
        assert_eq!(surface("depot", 0.0).step(), Sound::StepStone);
    }
}
