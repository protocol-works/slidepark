//! The rope that has the sandbags on one end and the fire shutter on the other.

use relic::prelude::*;

use super::*;

/// How far the shutter stands open by the one bag that was never quite grey.
pub(super) const AJAR: f32 = 0.05;
/// How fast the shutter gains speed on its way up and down, in door heights per second squared, and how
/// fast it goes up at most: the bags are not much heavier than it is.
const PULL: (f32, f32) = (1.1, 5.2);
const CREEPS: f32 = 0.34;
/// Seconds the bags hesitate for somebody who does not look, and how fast they take on their weight
/// and lose it.
const HESITATES: f32 = 6.0;
const SINKS: (f32, f32) = (2.6, 7.0);
/// What the rope with the bags does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Rope {
    /// Nothing: they weigh nothing.
    #[default]
    Slack,
    /// They have got their colour, so many seconds ago, and wait for somebody to look.
    Waits(f32),
    /// It pulls.
    Pulls,
}

impl House {
    /// Moves the shutter on the rope of the bags. That is worth seeing: it begins when somebody looks.
    pub(super) fn haul(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let warm = facts.warm(SPOT_BAGS) || self.reels > 0;
        let looks = looks_at(facts, BAGS, 0.8) || looks_at(facts, DOOR, 0.8);
        self.rope = match self.rope {
            _ if !warm => Rope::Slack,
            Rope::Slack => Rope::Waits(0.0),
            Rope::Waits(t) if looks || t > HESITATES || self.shutter > 0.2 => {
                acts.cue("bags-sink", BAGS, 0.9);
                Rope::Pulls
            }
            Rope::Waits(t) => Rope::Waits(t + dt),
            Rope::Pulls => Rope::Pulls,
        };
        let (to, pace) = if self.rope == Rope::Pulls {
            (1.0, SINKS.0)
        } else {
            (0.0, SINKS.1)
        };
        self.weight += (to - self.weight) * (1.0 - (-pace * dt).exp());
        let up = self.weight > 0.6;
        if up && self.speed <= 0.0 && self.shutter <= AJAR {
            acts.cue("shutter-rises", DOOR + Vec3::Y, 1.0);
        }
        self.speed += if up { PULL.0 } else { -PULL.1 } * dt;
        if up {
            self.speed = self.speed.min(CREEPS);
        }
        self.shutter += self.speed * dt;
        if self.shutter > 1.0 {
            if self.speed > 0.25 {
                acts.cue("shutter-top", DOOR + Vec3::Y, 0.7);
            }
            self.shutter = 1.0;
            self.speed *= -0.22;
        }
        if self.shutter < AJAR {
            if self.speed < -0.4 {
                acts.cue("shutter-slam", DOOR, 1.0);
            }
            self.shutter = AJAR;
            self.speed *= -0.18;
        }
        if self.speed.abs() < 0.12 && (self.shutter <= AJAR || self.shutter >= 1.0) {
            self.speed = 0.0;
        }
    }
}
