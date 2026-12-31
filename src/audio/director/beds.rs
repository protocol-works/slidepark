//! The air of a place: which bed is heard, how loud, and how one goes over into the next.

use super::super::cue::{DEEP_BED, HALL_BED, HIGH_BED, HILLSIDE_BED};
use super::super::mix::{crossfade, equal_power};
use super::super::observe::{Snapshot, Where};
use super::super::zones;
use super::{Director, film, rides};

/// Seconds an ambience crossfade takes.
pub const BED_FADE: f32 = 2.5;
/// Level of the hillside bed heard from inside a slide's tube.
pub(super) const TUBE_HILLSIDE: f32 = 0.4;
/// Seconds it takes to go under water or to come up.
const DIVES: f32 = 0.4;
/// How loud the deep is round a swimmer.
const DEEP: f32 = 0.8;
/// Seconds until the first room is all there again for whoever comes into it through the last door.
const HOME: f32 = 1.0;
/// How much louder or softer a bed gets in a second while it is the one that is heard.
const FOLLOWS: f32 = 1.0;

/// The air of a place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Air {
    /// Which of [`super::super::cue::BEDS`] it is.
    bed: Option<usize>,
    /// How loud that is.
    level: f32,
    /// Whether the place is one of the last lap's, where every bed has a level of its own.
    late: bool,
}

impl Air {
    /// Bed `index` of one of the first three laps, with the level of whatever is outside of a room.
    const fn of(index: usize, level: f32) -> Self {
        Self {
            bed: Some(index),
            level,
            late: false,
        }
    }

    const fn late(index: usize, level: f32) -> Self {
        Self {
            late: true,
            ..Self::of(index, level)
        }
    }
}

/// How the place round the player of `snap` echoes.
fn room(snap: &Snapshot) -> zones::Room {
    match snap.place {
        // Under water nothing does, and the rides to the open air have their own walls.
        Where::Nowhere => zones::Room::OPEN,
        _ if snap.swims || snap.flooded() => zones::Room::OPEN,
        Where::Title { .. } | Where::Walk { .. } | Where::Enter { .. } => {
            zones::room(film::air(snap))
        }
        Where::Ride(ride) if ride.tram => zones::Room::CAR,
        Where::Ride(_) => zones::Room::TUBE,
    }
}

/// The air round the player of `snap`.
fn air(snap: &Snapshot) -> Air {
    match snap.place {
        Where::Nowhere => Air {
            bed: None,
            level: 1.0,
            late: false,
        },
        // Climbing in, one is still in the room.
        Where::Walk { .. } | Where::Enter { .. } if zones::speaks(snap.zone_name) => {
            if snap.swims {
                Air::late(DEEP_BED, DEEP)
            } else {
                Air::late(zones::bed(snap.zone_name), 1.0)
            }
        }
        // Under the sea, until it goes down.
        Where::Walk { .. } if snap.flooded() => Air::of(zones::bed("deep-end"), 1.0),
        Where::Title { .. } | Where::Walk { .. } => Air::of(zones::bed(film::air(snap)), 1.0),
        // Between the rooms of film one hears the one and then the other, through the wall
        // (`film_bed`).
        Where::Enter { .. } if zones::filmed(snap.zone_name) => {
            Air::of(zones::bed(film::air(snap)), 1.0)
        }
        // Climbing in: the room fades as the camera enters the tube.
        Where::Enter { .. } if zones::under(snap.zone_name) => Air::of(HALL_BED, TUBE_HILLSIDE),
        Where::Enter { .. } => Air::of(HILLSIDE_BED, TUBE_HILLSIDE),
        Where::Ride(ride) => match rides::reel_of(&ride) {
            Some(reel) if reel.film => Air::of(zones::bed(reel.heard), 1.0),
            Some(reel) => Air::late(zones::bed(reel.heard), reel.air),
            None if ride.under => Air::of(zones::bed(ride.heard), TUBE_HILLSIDE),
            None => Air::of(HILLSIDE_BED, if ride.tram { 1.0 } else { TUBE_HILLSIDE }),
        },
    }
}

/// `now` a step nearer to `goal`.
fn towards(now: f32, goal: f32, step: f32) -> f32 {
    now + (goal - now).clamp(-step, step)
}

impl Director {
    /// The ambience: the zone's bed, or the hillside while riding, crossfaded.
    pub(super) fn beds(&mut self, snap: &Snapshot, dt: f32) {
        let air = air(snap);
        self.mix.room = room(snap);
        let came_home = self.prev.is_some_and(|prev| {
            prev.zone_name == "last-door" && matches!(prev.place, Where::Walk { .. })
        }) && snap.zone_name == "observatory";
        if came_home {
            // Through a doorway: what is behind it stops, and what was heard through the gap is all round.
            let heard = air
                .bed
                .map_or(0.0, |bed| self.mix.beds[bed].clamp(0.0, 1.0));
            self.bed_weights = std::array::from_fn(|bed| {
                if Some(bed) == air.bed {
                    heard.asin() / std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                }
            });
            self.bed_fade = HOME;
        } else if self.bed_target != air.bed {
            let dives = [self.bed_target, air.bed].contains(&Some(DEEP_BED));
            self.bed_fade = if air.late && dives { DIVES } else { BED_FADE };
        }
        self.bed_target = air.bed;
        if self.prev.is_none() {
            // The first frame starts at its bed rather than fading in from nothing.
            crossfade(&mut self.bed_weights, air.bed, 1.0, 0.0);
        }
        if !air.late {
            for (i, level) in self.bed_levels.iter_mut().enumerate().take(HIGH_BED) {
                *level = if i == HILLSIDE_BED || i >= HALL_BED {
                    air.level
                } else {
                    1.0
                };
            }
        } else if let Some(bed) = air.bed {
            let silent = self.bed_weights[bed] <= 0.0;
            let level = &mut self.bed_levels[bed];
            let step = if silent { f32::MAX } else { FOLLOWS * dt };
            *level = towards(*level, air.level, step);
        }
        crossfade(&mut self.bed_weights, air.bed, dt, self.bed_fade);
        let levels = self.bed_weights.iter().zip(self.bed_levels);
        for (gain, (weight, level)) in self.mix.beds.iter_mut().zip(levels) {
            *gain = equal_power(*weight) * level;
        }
    }
}
