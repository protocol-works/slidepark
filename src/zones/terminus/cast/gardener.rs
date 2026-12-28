//! The gardener on the front of the tower: where they stand, and how they make room.

use relic::prelude::*;

use super::super::plan;
use super::super::state::{Leaf, POT, Terminus};
use super::Cast;
use crate::zones::guests::Act;

/// Where `at` is for whoever stands on the wall: out of it is up.
fn on(at: Vec3) -> Vec3 {
    let off = at - plan::TOWER;
    Vec3::new(off.x, -off.z, off.y)
}

impl Terminus {
    /// How far the gardener is with what they do again and again.
    fn beat(&self) -> f32 {
        (self.time * 0.11).fract()
    }

    /// Whether the plant is on their lid no more.
    fn robbed(&self) -> bool {
        self.taken(POT) || self.hatch != Leaf::Shut
    }

    /// Whoever comes up is made room for, on the same side of the lid and never over it.
    pub(in super::super) fn makes_room(&mut self) {
        let stands = by_the_lid(self.robbed(), self.beat());
        self.room = match self.feet.filter(|_| self.wall).map(on) {
            Some(feet) if feet.distance(stands) < 1.25 => true,
            Some(feet) => self.room && feet.distance(stands) < 1.7,
            None => false,
        };
    }

    /// The place the gardener keeps to now, as somebody on the wall has it.
    fn keeps_to(&self) -> Vec3 {
        if self.room {
            ASIDE
        } else {
            by_the_lid(self.robbed(), self.beat())
        }
    }

    /// Where the gardener is `high` over their feet.
    pub(in super::super) fn gardener_at(&self, high: f32) -> Vec3 {
        let stands = self.keeps_to();
        let at = match self.feet.filter(|_| self.wall) {
            Some(feet) => gives_way(stands, on(feet)),
            None => stands,
        };
        plan::TOWER + Vec3::new(at.x, at.z, -high)
    }
}

impl Cast {
    /// They pour, look, and step back to see whether it has grown. When somebody takes the plant they show
    /// them where it goes.
    pub(super) fn gardens(&mut self, dt: f32, now: &Terminus) {
        let hangs = now.hatch != Leaf::Shut;
        let pot = if hangs {
            on(super::super::third::holder(now.lid()))
        } else {
            on(super::super::props::pot().position)
        };
        let (beat, taken) = (now.beat(), now.robbed());
        let stands = now.keeps_to();
        let feet = (now.feet).filter(|_| now.wall).map(on);
        // Somebody who comes up is looked at for a moment.
        let near = now.wall && on(now.eye).distance(stands) < 2.6;
        let pace = if now.room { 1.5 } else { 0.8 };
        self.gardener
            .go(stands, pace, crate::zone::yaw_towards(stands, pot));
        self.gardener.watch(Some(if near && beat > 0.62 {
            on(now.eye)
        } else {
            pot
        }));
        self.gardener.act(if taken && !hangs {
            Act::Point(on(super::super::third::holder(0.0)))
        } else if beat < 0.62 {
            Act::Offer(pot + Vec3::Y * 0.5)
        } else {
            Act::Rest
        });
        self.gardener.step(dt, 0.0);
        // And nobody gets into their jacket, however fast they walk at it.
        if let Some(feet) = feet {
            let at = self.gardener.stands().0.with_y(0.0);
            let to = gives_way(at, feet);
            if to != at {
                let step = (to - at).clamp_length_max(SKIPS * dt);
                self.gardener.slide(at + step);
            }
        }
    }
}

/// How near the gardener anybody gets, and how fast they step out of the way at most, in metres a second.
const APART: f32 = 0.85;
const SKIPS: f32 = 5.0;

/// Where the gardener at `at` steps to when somebody stands at `feet`: as short a way as there is, on the wall and never
/// on its lid.
fn gives_way(at: Vec3, feet: Vec3) -> Vec3 {
    if at.distance(feet) >= APART {
        return at;
    }
    let lid = Vec3::Z * plan::HATCH;
    (0..24)
        .map(|k| {
            let turn = Quat::from_rotation_y(k as f32 / 24.0 * std::f32::consts::TAU);
            let away = (at - feet).normalize_or(Vec3::NEG_X);
            feet + turn * away * (APART + 0.01)
        })
        .filter(|to| to.x.abs() < 2.05 && to.distance(lid) > plan::SHAFT + 0.40)
        .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        .unwrap_or(at)
}

/// Where they go when somebody wants to stand where they do.
const ASIDE: Vec3 = Vec3::new(-1.90, 0.0, plan::HATCH + 0.30);

/// Where the gardener stands on the wall, never on the lid: they know what it is.
fn by_the_lid(taken: bool, beat: f32) -> Vec3 {
    let (x, up) = match taken {
        // Out of the way, with a finger for where it goes.
        true => (-1.36, -0.92),
        false if beat < 0.7 => (-1.12, -0.86),
        false => (-1.36, -0.48),
    };
    Vec3::new(x, 0.0, plan::HATCH + up)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever somebody walks at them, there is a place for them to go to.
    #[test]
    fn nobody_stands_in_the_gardener() {
        let at = by_the_lid(false, 0.0);
        for k in 0..24 {
            for near in [0.05, 0.4, 0.8] {
                let turn = Quat::from_rotation_y(k as f32 / 24.0 * std::f32::consts::TAU);
                let feet = at + turn * Vec3::X * near;
                let to = gives_way(at, feet);
                assert!(to.distance(feet) >= APART, "from {feet} to {to}");
                assert!(to.distance(Vec3::Z * plan::HATCH) > plan::SHAFT + 0.39);
            }
        }
        let far = at + Vec3::Z * -1.0;
        assert_eq!(gives_way(at, far), at);
    }

    /// The gardener is not in the way of whoever goes down it either, wherever they go from where.
    #[test]
    fn the_gardener_keeps_off_the_lid() {
        let [a, b, c] = [(true, 0.0), (false, 0.0), (false, 0.9)].map(|(t, b)| by_the_lid(t, b));
        let places = [a, b, c, ASIDE];
        for from in places {
            for to in places {
                for k in 0..=10 {
                    let at = from.lerp(to, k as f32 / 10.0) - Vec3::Z * plan::HATCH;
                    assert!(at.length() > plan::SHAFT + 0.40, "{at}");
                }
            }
        }
    }
}
