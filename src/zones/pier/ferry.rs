//! The boat: a flat red punt that comes to whoever has nowhere to go, and takes them on when they step
//! aboard. It goes straight, slowly, and never turns.

use relic::prelude::*;

use super::plan::{BERTHS, BOAT, FREEBOARD, HIGH, STAIR, TOWER, ease};

/// How fast it goes, and how gently it starts and stops.
const PACE: f32 = 1.35;
const HEAVE: f32 = 0.9;
/// Seconds somebody stands in it before it leaves.
const PATIENCE: f32 = 0.7;
/// The sea is high enough for the bridge from here on, and no longer below there.
///
/// That is well under the bridge: somebody who looks down to see where they step holds the moon low,
/// and the sea goes down a little. Once they are off it comes up again.
pub const BRIDGE_FROM: f32 = HIGH - 0.95;
pub const BRIDGE_UNTIL: f32 = HIGH - 1.5;

/// How far it goes for the sky before its rope has it again.
const BOWS: f32 = 0.2;

/// Where it can take somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    /// The jetty.
    Jetty,
    /// The lighthouse, at the landing the sea has come up to.
    Tower,
    /// The painters' bridge.
    Bridge,
}

/// What it is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Duty {
    /// Nowhere: there is no water for it.
    Away,
    /// Waiting where the player is, or on its way there.
    Waiting,
    /// Somebody has been standing in it for so many seconds.
    Boarded(f32),
    /// Under way with somebody.
    Carrying(Bank),
    /// There, with somebody still in it, and whether it could have gone on to the bridge when it
    /// got there.
    Moored(Bank, bool),
}

/// Where the player is, as far as the boat is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Passenger {
    /// In it.
    Aboard,
    /// Near one of its banks.
    At(Bank),
    /// In the water, there.
    Wading(Vec2),
    /// Not in the room, or not in this year.
    Gone,
}

/// The boat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ferry {
    /// What it does.
    pub duty: Duty,
    /// How far it is along its way from the jetty, in metres, and how fast it goes.
    pub along: f32,
    speed: f32,
    /// How far it pulls away from the lighthouse at its rope, and how far towards the sky.
    pub tug: f32,
    pub bow: f32,
}

impl Default for Ferry {
    fn default() -> Self {
        Self {
            duty: Duty::Away,
            along: stop(2),
            speed: 0.0,
            tug: 0.0,
            bow: 0.0,
        }
    }
}

/// How far berth `index` is along the way.
fn stop(index: usize) -> f32 {
    (BERTHS.windows(2).take(index)).fold(0.0, |far, leg| far + leg[0].distance(leg[1]))
}

/// The point `along` the way.
pub fn point(along: f32) -> Vec2 {
    let mut left = along.max(0.0);
    for leg in BERTHS.windows(2) {
        let long = leg[0].distance(leg[1]);
        if left <= long {
            return leg[0].lerp(leg[1], left / long);
        }
        left -= long;
    }
    BERTHS[3]
}

/// How far along `bank` is while the sea stands at `level`.
fn berth(bank: Bank, level: f32) -> f32 {
    match bank {
        Bank::Jetty => 0.0,
        Bank::Tower => stop(1) + (stop(2) - stop(1)) * ease(0.9, 2.6, level),
        Bank::Bridge => stop(3),
    }
}

impl Ferry {
    /// Where the middle of its deck is while the sea stands at `level`.
    pub fn deck(&self, level: f32) -> Vec3 {
        let at = point(self.along);
        Vec3::new(at.x - self.tug, level + FREEBOARD, at.y - self.bow)
    }

    /// Whether it lies at the top of the lighthouse, with nobody in it.
    pub fn waits_at_the_top(&self) -> bool {
        self.duty == Duty::Waiting && (self.along - stop(2)).abs() < 0.1
    }

    /// Lets it pull at its rope while nobody is in it: with every step of the sea at `rising`, and with
    /// its bow towards the sky as far as `on`.
    pub fn strain(&mut self, dt: f32, time: f32, rising: f32, on: f32, manned: bool) {
        let bow = if manned { 0.0 } else { BOWS * on };
        self.bow += (bow - self.bow) * (1.0 - (-5.0 * dt).exp());
        let to = if manned {
            0.0
        } else {
            0.09 * (rising.abs() * 2.5).min(1.0) * (0.5 + 0.5 * (time * 6.0).sin())
        };
        self.tug += (to - self.tug) * (1.0 - (-7.0 * dt).exp());
    }

    /// Whether it is there at all.
    pub fn afloat(&self) -> bool {
        self.duty != Duty::Away
    }

    /// Whether somebody whose feet are at `feet` stands in it.
    pub fn carries(&self, feet: Vec3, level: f32) -> bool {
        let off = feet - self.deck(level);
        self.afloat()
            && off.x.abs() < BOAT.x + 0.12
            && off.z.abs() < BOAT.y + 0.12
            && off.y > -0.3
            && off.y < 1.2
    }

    /// Whether it is bound for the bridge or there, with somebody in it.
    pub fn for_bridge(&self) -> bool {
        matches!(
            self.duty,
            Duty::Carrying(Bank::Bridge) | Duty::Moored(Bank::Bridge, _)
        )
    }

    /// Whether somebody standing at `at` in the water would be under it.
    fn over(&self, at: Vec2, more: f32) -> bool {
        let off = (at - point(self.along)).abs();
        off.x < BOAT.x + 0.35 + more && off.y < BOAT.y + 0.35 + more
    }

    /// Lets it come, from behind the lighthouse.
    pub fn call(&mut self) {
        if self.duty == Duty::Away {
            *self = Self {
                duty: Duty::Waiting,
                ..Self::default()
            };
        }
    }

    /// Puts it somewhere else if it would come down on somebody at `at`.
    pub fn clear(&mut self, at: Vec2) {
        for index in [2, 0] {
            if self.over(at, 0.0) {
                self.along = stop(index);
                self.speed = 0.0;
            }
        }
    }

    /// Moves on by `dt`. `through` is whether the sky is open.
    pub fn step(&mut self, dt: f32, level: f32, who: Passenger, through: bool) {
        let aboard = who == Passenger::Aboard;
        let high = level > BRIDGE_FROM;
        let to = match self.duty {
            Duty::Away => return,
            Duty::Waiting if aboard => {
                self.duty = Duty::Boarded(0.0);
                None
            }
            Duty::Waiting => match who {
                Passenger::At(Bank::Bridge) if !high => Some(berth(Bank::Tower, level)),
                Passenger::At(bank) => Some(berth(bank, level)),
                Passenger::Wading(at) => (!self.over(at, 0.9)).then_some(0.0),
                Passenger::Aboard | Passenger::Gone => None,
            },
            _ if !aboard => {
                self.duty = Duty::Waiting;
                None
            }
            Duty::Boarded(t) if t < PATIENCE => {
                self.duty = Duty::Boarded(t + dt);
                None
            }
            Duty::Boarded(_) => {
                self.duty = Duty::Carrying(self.onward(high, through));
                None
            }
            Duty::Carrying(bank) => {
                let to = berth(bank, level);
                if bank == Bank::Bridge && level < BRIDGE_UNTIL && !through {
                    self.duty = Duty::Carrying(Bank::Tower);
                } else if (to - self.along).abs() < 0.02 && self.speed.abs() < 0.05 {
                    self.duty = Duty::Moored(bank, high || through);
                }
                Some(to)
            }
            Duty::Moored(bank, was) => {
                let on = match bank {
                    Bank::Bridge => (level < BRIDGE_UNTIL && !through).then_some(Bank::Tower),
                    _ => ((high || through) && !was).then_some(Bank::Bridge),
                };
                if let Some(on) = on {
                    self.duty = Duty::Carrying(on);
                }
                Some(berth(bank, level))
            }
        };
        // Off as gently as it stops.
        let way = to.map_or(0.0, |to| to - self.along);
        let pace = (2.0 * HEAVE * 0.8 * way.abs()).sqrt().min(PACE);
        let wanted = if way.abs() < 0.004 {
            0.0
        } else {
            pace * way.signum()
        };
        self.speed += (wanted - self.speed).clamp(-HEAVE * dt * 1.6, HEAVE * dt * 1.6);
        let by = self.speed * dt;
        self.along = if to.is_some() && by.abs() > way.abs() && by * way >= 0.0 {
            self.speed = 0.0;
            self.along + way
        } else {
            self.along + by
        }
        .clamp(0.0, stop(3));
    }

    /// Where somebody who gets in wants to go.
    fn onward(&self, high: bool, through: bool) -> Bank {
        let from_jetty = self.along < stop(1) * 0.5;
        let from_bridge = self.along > (stop(2) + stop(3)) * 0.5;
        if through {
            if from_bridge {
                Bank::Tower
            } else {
                Bank::Bridge
            }
        } else if from_jetty || from_bridge {
            Bank::Tower
        } else if high {
            Bank::Bridge
        } else {
            Bank::Jetty
        }
    }
}

/// Which bank somebody at `feet` is on.
pub fn bank(feet: Vec3) -> Bank {
    let off = (feet - TOWER).abs();
    if off.x < STAIR.1 + 0.1 && off.z < STAIR.1 + 0.1 {
        Bank::Tower
    } else if feet.z < -12.3 {
        Bank::Bridge
    } else {
        Bank::Jetty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::pier::plan::REST;

    fn sail(ferry: &mut Ferry, seconds: f32, level: f32, who: Passenger, through: bool) {
        for _ in 0..(seconds * 60.0) as u32 {
            ferry.step(1.0 / 60.0, level, who, through);
        }
    }

    #[test]
    fn it_comes_takes_one_over_and_waits_there() {
        let mut ferry = Ferry::default();
        ferry.call();
        sail(&mut ferry, 12.0, REST, Passenger::At(Bank::Jetty), false);
        assert!(ferry.along < 0.02);
        sail(&mut ferry, 8.0, REST, Passenger::Aboard, false);
        assert_eq!(ferry.duty, Duty::Moored(Bank::Tower, false));
        assert!((ferry.along - stop(1)).abs() < 0.05);
        sail(&mut ferry, 4.0, REST, Passenger::At(Bank::Tower), false);
        sail(
            &mut ferry,
            6.0,
            HIGH - 0.06,
            Passenger::At(Bank::Tower),
            false,
        );
        assert!((ferry.along - stop(2)).abs() < 0.05, "it is up at the top");
        sail(&mut ferry, 9.0, HIGH - 0.06, Passenger::Aboard, false);
        assert_eq!(ferry.duty, Duty::Moored(Bank::Bridge, true));
        sail(&mut ferry, 9.0, HIGH - 0.06, Passenger::Aboard, false);
        assert_eq!(ferry.duty, Duty::Moored(Bank::Bridge, true), "and stays");
    }

    #[test]
    fn it_never_leaves_its_way_or_jumps() {
        let mut ferry = Ferry::default();
        ferry.call();
        let banks = [Bank::Jetty, Bank::Bridge, Bank::Tower];
        for turn in 0..60_usize {
            let who = if turn % 4 == 3 {
                Passenger::Aboard
            } else {
                Passenger::At(banks[turn % 3])
            };
            let level = if turn % 5 < 2 { HIGH } else { REST };
            for _ in 0..90 {
                let before = ferry.along;
                ferry.step(1.0 / 60.0, level, who, false);
                assert!((ferry.along - before).abs() < 1.6 / 60.0);
                assert!((0.0..=stop(3)).contains(&ferry.along));
            }
        }
    }

    #[test]
    fn it_does_not_run_over_who_wades() {
        let mut ferry = Ferry::default();
        ferry.call();
        let at = Vec2::new(0.8, -1.0);
        sail(&mut ferry, 20.0, REST, Passenger::Wading(at), false);
        assert!(!ferry.over(at, 0.0));
        ferry.clear(point(ferry.along));
        assert!(!ferry.over(at, 0.0));
    }
}
