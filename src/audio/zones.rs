//! What each zone sounds like: its ambience bed, its floor, the sounds of its puzzle steps,
//! what plays when the puzzle is solved, and the material of each loose item. Plain tables,
//! keyed by the zone's registry name and the puzzle's prompt verbs, so a zone that changes
//! its puzzle falls back to generic sounds rather than breaking.

use relic::audio::ReverbPreset;
use relic::prelude::Vec3;

use super::cue::{BATH_BED, DEEP_BED, HALL_BED, HIGH_BED, HILLSIDE_BED, SHALLOWS_BED, Sound};
use super::observe::PartKind;

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anchor {
    /// What the player just used, hit or landed on.
    Used,
    /// All round: in the head.
    Head,
    /// A place in the zone.
    At(Vec3),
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
    /// Playback rate.
    pub rate: f32,
}

pub(super) const fn t(delay: f32, sound: Sound, anchor: Anchor, gain: f32) -> Timed {
    Timed {
        delay,
        sound,
        anchor,
        gain,
        rate: 1.0,
    }
}

impl Timed {
    /// The same at `rate`.
    pub(super) const fn at_rate(mut self, rate: f32) -> Self {
        self.rate = rate;
        self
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
    /// Loose boards over a gap, which spring.
    Boards,
    /// Shallow standing water.
    Water,
    /// Tiles, for somebody in bathing slippers.
    Tiles,
}

impl Surface {
    /// The footstep of this surface.
    pub fn step(self) -> Sound {
        match self {
            Surface::Stone => Sound::StepStone,
            Surface::Wood | Surface::Boards => Sound::StepWood,
            Surface::Water => Sound::StepWater,
            Surface::Tiles => Sound::StepBare,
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
        "hall" => HALL_BED,
        "whale" => 6,
        "cistern" => 7,
        "deep-end" => DEEP_BED,
        "sea" => 9,
        // The rooms of the third lap, as they are today: the cinema itself, a studio hall like the
        // depot, a ruin with birds and drips in it, and a loft with the wind at the window.
        "house" => 2,
        "pier" => 3,
        "hotel" => 1,
        "miniature" => 0,
        // The last lap: over the clouds, a bath, and a sea a hand's breadth deep.
        "terminus" | "deep-sky" => HIGH_BED,
        "yous" => BATH_BED,
        "last-door" => SHALLOWS_BED,
        // The inside of a reel, as large as an auditorium.
        "cutting" => 2,
        _ => HILLSIDE_BED,
    }
}

/// How a place echoes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// What it is like.
    pub preset: ReverbPreset,
    /// How much of it is heard, as a part of what the engine means by that; `0.0` in the open.
    pub wet: f32,
}

impl Room {
    /// Out of doors.
    pub const OPEN: Self = Self::new(ReverbPreset::Room, 0.0);
    /// Inside a slide.
    pub const TUBE: Self = Self::new(ReverbPreset::Tunnel, 0.8);
    /// Inside the tram.
    pub const CAR: Self = Self::new(ReverbPreset::Room, 0.7);

    const fn new(preset: ReverbPreset, wet: f32) -> Self {
        Self { preset, wet }
    }
}

/// How `zone` echoes.
pub fn room(zone: &str) -> Room {
    use ReverbPreset::{Cathedral, Hall, Room as Chamber, Tunnel};
    match zone {
        // A dome of sheet metal; plush and carpet; brick with its windows out.
        "observatory" => Room::new(Hall, 0.9),
        "cinema" => Room::new(Hall, 0.5),
        "depot" => Room::new(Hall, 1.0),
        // Glass, but full of leaves.
        "greenhouse" => Room::new(Hall, 0.45),
        // Low and of concrete.
        "hall" => Room::new(Tunnel, 0.6),
        "whale" => Room::new(Cathedral, 0.6),
        "cistern" => Room::new(Cathedral, 1.0),
        // Tiles and water.
        "deep-end" => Room::new(Cathedral, 0.7),
        "yous" => Room::new(Tunnel, 0.9),
        "house" => Room::new(Hall, 0.5),
        "pier" => Room::new(Hall, 0.7),
        "hotel" => Room::new(Hall, 0.6),
        "miniature" => Room::new(Chamber, 1.0),
        "cutting" => Room::new(Hall, 0.6),
        _ => Room::OPEN,
    }
}

/// Whether `zone` is one of the rooms under the hill.
pub fn under(zone: &str) -> bool {
    matches!(zone, "hall" | "whale" | "cistern" | "deep-end" | "sea")
}

/// Whether `zone` is one of the rooms of the last lap, whose machines say themselves whatever there is to be
/// heard of them.
pub fn speaks(zone: &str) -> bool {
    matches!(
        zone,
        "terminus" | "deep-sky" | "cutting" | "yous" | "last-door"
    )
}

/// How loud a footstep in `zone` is, as a part of what it is elsewhere.
pub fn tread(zone: &str) -> f32 {
    match zone {
        "last-door" => 0.7,
        // Up there nothing else is as near.
        "terminus" => 0.63,
        _ => 1.0,
    }
}

/// Whether `zone` is one of the rooms of the third lap, which have a second year.
pub fn filmed(zone: &str) -> bool {
    matches!(zone, "house" | "pier" | "hotel" | "miniature")
}

/// Height of the greenhouse's standing water above its floor (`WATER_Y` in the zone).
const GREENHOUSE_WATER: f32 = 0.14;

/// The loose boards of the whale hall's deck, as two corners (`BOARDS_X`, `TOP` and `GAP` in its
/// `deck`).
const BOARDS: (Vec3, Vec3) = (Vec3::new(-13.5, 2.9, -2.1), Vec3::new(-12.5, 3.3, 0.6));

/// How far below the edge of the bath of the Other Yous somebody stands who stands in what is left in it.
const YOUS_WATER: f32 = -0.3;

/// The floor of `zone` under `feet`, at the hall's choice number `pick`.
pub fn surface(zone: &str, pick: Option<usize>, feet: Vec3) -> Surface {
    match zone {
        // At the second of its visits all of its floor is under a hand's breadth of water.
        "hall" if pick == Some(1) => Surface::Water,
        "greenhouse" if feet.y < GREENHOUSE_WATER - 0.02 => Surface::Water,
        "whale" if feet.cmpge(BOARDS.0).all() && feet.cmple(BOARDS.1).all() => Surface::Boards,
        "cinema" => Surface::Wood,
        // Parquet up to the edge of the picture, and boards up in it.
        "cutting" if feet.z > 0.0 || feet.y > 2.0 => Surface::Wood,
        "yous" if feet.y < YOUS_WATER => Surface::Water,
        "yous" => Surface::Tiles,
        "last-door" => Surface::Water,
        _ => Surface::Stone,
    }
}

/// What plays when a puzzle step is done with the part prompting `verb`.
pub fn step(zone: &str, verb: &str, kind: PartKind) -> &'static [Timed] {
    use Anchor::Used;
    const CLUNK: &[Timed] = &[t(0.0, Sound::SocketClunk, Used, 0.9)];
    const LEVER: &[Timed] = &[t(0.0, Sound::LeverClank, Used, 0.9)];
    // A length of pipe swings up in its slings and knocks against the run after 1.25 s (`HOME` in
    // its `fit`), where it hangs askew.
    const HUNG: &[Timed] = &[
        t(0.22, Sound::ImpactMetal, Used, 0.25).at_rate(0.8),
        t(0.36, Sound::HoistChain, Used, 0.35).at_rate(1.6),
        t(1.25, Sound::ImpactMetal, Used, 0.45).at_rate(0.85),
    ];
    // The last of its gap closes, the bolts take up, and one more drop falls.
    const HOME: &[Timed] = &[
        t(0.0, Sound::SocketClunk, Used, 0.95).at_rate(0.85),
        t(0.14, Sound::ToyClick, Used, 0.55).at_rate(1.20),
        t(0.30, Sound::ToyClick, Used, 0.60).at_rate(1.05),
        t(1.70, Sound::Drip, Used, 0.45),
    ];
    const TIMBER: &[Timed] = &[t(0.0, Sound::TimberLaid, Used, 1.0)];
    const FILM: &[Timed] = &[t(0.0, Sound::FilmCan, Used, 0.9)];
    const FUSE: &[Timed] = &[t(0.0, Sound::FuseSeat, Used, 1.0)];
    const KNIFE: &[Timed] = &[t(0.05, Sound::KnifeSwitch, Used, 1.0)];
    match (zone, verb) {
        _ if speaks(zone) => &[],
        ("observatory", "Fit handwheel on") => CLUNK,
        // The squeal of the turning wheel was the sound; the solve follows at once.
        ("observatory", "Turn") => &[],
        ("greenhouse", "Lay section on") => TIMBER,
        ("greenhouse", "Pull") => LEVER,
        ("cinema", "Load") => FILM,
        ("cinema", "Send up") => LEVER,
        ("depot", "Fit fuse in") => FUSE,
        ("depot", "Throw") => KNIFE,
        ("cistern", "Fit the handwheel") => CLUNK,
        // The wheels of all three squeal while they turn.
        ("cistern", "Wind up") | ("deep-end" | "whale", "Open") => &[],
        ("whale", "Draw home") => HOME,
        ("whale", _) if matches!(kind, PartKind::Socket) => HUNG,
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
    // The gate has come up with the winding and knocks against its stop.
    const CISTERN: &[Timed] = &[t(0.0, Sound::BarrierCreak, Exit, 0.7)];
    // The valve lets the water into the run. It knocks each length about as it comes to it (its
    // `water` has the times), coughs, and comes out of the jets over the slide after 7.9 s; the
    // gate swings aside (7.0 s, for 1.7 s) and the lamp over it catches.
    const fn run(x: f32) -> Anchor {
        Anchor::At(Vec3::new(x, 1.15, -11.48))
    }
    const WHALE: &[Timed] = &[
        t(0.0, Sound::ValveOpen, Used, 1.0),
        t(0.9, Sound::PipeKnock, run(9.0), 0.9),
        t(1.35, Sound::PipeKnock, run(8.4), 0.6).at_rate(1.12),
        t(1.7, Sound::WaterCough, run(7.8), 0.45).at_rate(1.4),
        t(3.3, Sound::PipeKnock, run(4.0), 0.9).at_rate(0.94),
        t(3.75, Sound::PipeKnock, run(3.4), 0.6).at_rate(1.06),
        t(4.1, Sound::WaterCough, run(2.8), 0.45).at_rate(1.5),
        t(5.7, Sound::PipeKnock, run(-1.3), 0.9),
        t(6.15, Sound::PipeKnock, run(-1.9), 0.6).at_rate(1.15),
        t(6.6, Sound::WaterCough, Exit, 0.8),
        t(7.0, Sound::GateSlide, Exit, 0.7),
        t(7.9, Sound::WaterStart, Exit, 0.9),
        t(8.1, Sound::TubeCatch, Exit, 0.5),
        // The gate stands open, against the wall.
        t(8.7, Sound::ImpactMetal, Exit, 0.35).at_rate(1.15),
    ];
    // The pool runs out, which is heard for itself, and the gates over the slide open under the
    // last of it (22.4 s, for 3.2 s).
    const DEEP_END: &[Timed] = &[t(22.4, Sound::GrateDrag, Exit, 0.9)];
    const OTHER: &[Timed] = &[t(0.0, Sound::SocketClunk, Exit, 0.8)];
    match zone {
        "observatory" => OBSERVATORY,
        "greenhouse" => GREENHOUSE,
        "cinema" => CINEMA,
        "depot" => DEPOT,
        "whale" => WHALE,
        "cistern" => CISTERN,
        "deep-end" => DEEP_END,
        // Their machines say themselves what there is to be heard.
        _ if filmed(zone) || speaks(zone) => &[],
        _ => OTHER,
    }
}

/// What the water of `zone` sounds like, running out: the Deep End's takes its time.
pub fn drains(zone: &str) -> Sound {
    if zone == "deep-end" {
        Sound::PoolWhirl
    } else {
        Sound::PoolDrain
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
        "whale" => Some(run(Sound::LoopWater, Anchor::Exit, 8.4, 0.7)),
        _ => None,
    }
}

/// The impact sound of a loose item, by its name.
pub fn impact(item: &str) -> Sound {
    match item {
        "handwheel"
        | "tin mug"
        | "film reel"
        | "oil can"
        | "bucket"
        | "iron weight"
        | "lantern"
        | "length of pipe"
        | "wheel of the sluice"
        | "fire bucket"
        | "can" => Sound::ImpactMetal,
        "flume section" | "offcut" | "decoy" | "coconut" | "small door" | "plywood fish"
        | "cartwheel" => Sound::ImpactWood,
        "paint tin" | "tin can" => Sound::ImpactTin,
        "flowerpot" | "fuse" | "bottle" | "brick" | "jug" | "snow globe" => Sound::ImpactCeramic,
        "beach ball" | "water polo ball" | "playball" => Sound::ImpactBall,
        "rubber ring" | "rubber duck" | "kickboard" | "chair" | "lifebuoy" | "diving brick"
        | "hard hat" | "cone" | "mop bucket" | "dive ring" | "dive stick" | "torpedo buoy" => {
            Sound::ImpactPlastic
        }
        _ => Sound::ImpactSoft,
    }
}

#[cfg(test)]
mod tests {
    use super::super::cue::FILM_BED;
    use super::*;
    use crate::zone::ZoneDef;
    use crate::zones::{MINIATURE, ZONES};

    #[test]
    fn every_zone_has_its_own_bed_and_a_solve() {
        // The rooms of the third lap borrow theirs, but no two of them the same.
        let (film, rest): (Vec<&ZoneDef>, Vec<&ZoneDef>) =
            // (Those of the last lap have a test of their own.)
            ZONES[..=MINIATURE].iter().partition(|z| filmed(z.name));
        for rooms in [&film, &rest] {
            let mut beds: Vec<usize> = rooms.iter().map(|z| bed(z.name)).collect();
            beds.sort_unstable();
            beds.dedup();
            assert_eq!(beds.len(), rooms.len(), "a bed per zone");
            assert!(!beds.contains(&HILLSIDE_BED) && !beds.contains(&FILM_BED));
        }
        assert_eq!(film.len(), 4);
        let park = &ZONES[..crate::hud_state::STOP_COUNT];
        assert!(park.iter().chain(film).all(|z| !under(z.name)));
        let below = rest[park.len()..].iter();
        assert!(below.clone().count() > 0 && below.copied().all(|z| under(z.name)));
        for zone in park {
            assert!(!solved(zone.name).is_empty(), "{}", zone.name);
            assert!(running(zone.name).is_some(), "{}", zone.name);
        }
    }

    /// The rooms of the last lap have air of their own, and say themselves what is heard of them.
    #[test]
    fn the_rooms_of_the_last_lap_speak_for_themselves() {
        for zone in &ZONES[MINIATURE + 1..] {
            let name = zone.name;
            assert!(speaks(name) && !under(name) && !filmed(name), "{name}");
            assert_ne!(bed(name), HILLSIDE_BED, "{name}");
            assert!(solved(name).is_empty() && step(name, "Open", PartKind::Fixture).is_empty());
        }
        assert!(
            ZONES[..=MINIATURE]
                .iter()
                .all(|z| !speaks(z.name) && tread(z.name) == 1.0)
        );
        let floor = |zone, y| surface(zone, None, Vec3::Y * y).step();
        assert_eq!(floor("last-door", 0.0), Sound::StepWater);
        assert_eq!(floor("yous", 0.0), Sound::StepBare);
        assert_eq!(floor("yous", -1.0), Sound::StepWater);
        assert_eq!(floor("terminus", 0.0), Sound::StepStone);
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
        assert_eq!(surface("greenhouse", None, Vec3::ZERO), Surface::Water);
        assert_eq!(surface("greenhouse", None, Vec3::Y * 0.4), Surface::Stone);
        assert_eq!(surface("cinema", None, Vec3::ZERO), Surface::Wood);
        assert_eq!(surface("depot", None, Vec3::ZERO).step(), Sound::StepStone);
        // The boards over the gap in the deck, and the floor under them.
        let boards = Vec3::new(-13.0, 3.12, -0.75);
        assert_eq!(surface("whale", None, boards), Surface::Boards);
        assert_eq!(surface("whale", None, boards.with_y(0.0)), Surface::Stone);
    }
}
