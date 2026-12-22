//! What the machine does besides the puzzle: the things to play with, and the guests who watch.

use relic::prelude::*;

use super::*;
use crate::zones::pier::plan::{RAFT, WIND};

/// How far over water a plywood fish feels it: it has no weight, and has to jump.
const LEAP: f32 = 1.35;

/// Where the guests stand, and which way they look when there is nothing to look at.
pub const GUESTS: [(Vec3, f32); 3] = [
    (Vec3::new(-4.0, 0.0, 13.0), -0.7),
    (Vec3::new(-2.28, 0.0, 1.55), 0.0),
    (Vec3::new(5.4, 0.0, 13.1), 0.5),
];

impl Pier {
    /// The things to play with.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let turns = facts.toys.get(DRUM).map_or(self.cranked, ToyState::turns);
        let turned = (turns - self.cranked) * std::f32::consts::FRAC_PI_2;
        self.cranked = turns;
        let hat = self.wind.hat;
        if self.wind.step(dt, turned) {
            acts.cue("pier-wind", WIND, 1.0);
        }
        if hat == Hat::On && self.wind.hat != hat {
            acts.cue("pier-hat-flies", self.guests[2].head(), 0.7);
        }
        let shaken = facts.used == Some(THUNDER);
        self.thunder.step(dt, shaken);
        if shaken {
            acts.cue("pier-thunder", SHEET, 1.0);
        }
        let (sea, pools, level) = (self.sea, self.pools, self.tide.level);
        let wet = |at: Vec3| match sea {
            Sea::Real(front) if front > from_tower(at.x, at.z) => true,
            Sea::Flood(..) if level > FLOOR + 0.4 => true,
            _ => pools
                .iter()
                .any(|(mid, r)| Vec2::new(at.x - mid.x, at.z - mid.z).length() < *r + 1.2),
        };
        self.splash.1 = (self.splash.1 + dt).min(60.0);
        for (index, fish) in self.fish.iter_mut().enumerate() {
            let item = FISH[index];
            let Some(state) = facts.items.get(item) else {
                continue;
            };
            let at = state.pose.position;
            let loose = matches!(state.place, Place::Loose(_)) && facts.year == Year::Film;
            let over = at.x.abs() < HALL && at.z < EDGE && at.z > CLOTH;
            if *fish == Fish::Flat && loose && over && wet(at) && at.y < level + LEAP {
                *fish = Fish::Diving(at, 0.0);
                acts.cue("pier-fish", at, 0.8);
            }
            let dives = matches!(fish, Fish::Diving(..));
            fish.step(dt, matches!(sea, Sea::Real(front) if front > 12.0));
            if let Some((at, yaw)) = fish.pose(index, self.tide.level) {
                if dives && matches!(fish, Fish::Swimming(..)) {
                    self.splash = (at, 0.0);
                }
                let wag = 0.16 * (self.time * 7.0 + index as f32).sin();
                let pose = Pose3::new(at, Quat::from_rotation_y(yaw + wag));
                acts.drives.push((item, Drive::To(pose)));
            }
        }
    }

    /// What the guests do about it.
    pub(super) fn mind(&mut self, dt: f32, facts: &Facts<'_>) {
        let at = Self::at(facts);
        let next = [HOOK, LANTERN, MOON, landing(3) + Vec3::Y * 1.2, SEAM, SEAM][at];
        let moon = if self.swapped { MOON } else { next };
        // The tide lifts them, and they mind their hats.
        let stands = [0, 1, 2].map(|index| self.raft(index).0 + Vec3::Y * RAFT.1);
        for (index, guest) in self.guests.iter_mut().enumerate() {
            let (_, yaw) = GUESTS[index];
            guest.stand_at(stands[index], yaw);
            let coin = index == 1 && at <= STEP_MOON;
            guest.watch(Some(if coin { MOON } else { moon }));
            let act = if coin {
                // Held up against the moon, moved away, and again.
                let turn = (self.time * 0.16).fract();
                let off = if turn < 0.62 {
                    Vec3::ZERO
                } else {
                    Vec3::new(5.0, -4.0, 0.0)
                };
                Act::Point(MOON + off)
            } else if facts.stuck > 120.0 && index == 0 {
                match at {
                    STEP_WATER => Act::Offer(Vec3::new(0.0, REST, 6.0)),
                    _ => Act::Offer(next),
                }
            } else if facts.stuck > 60.0 {
                Act::Point(next)
            } else {
                Act::Rest
            };
            guest.act(act);
            guest.step(dt);
        }
    }
}
