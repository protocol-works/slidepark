//! The coconut in the pot, and everything small that falls through the house.

use relic::prelude::*;

use super::super::cast;
use super::super::fall::{End, Hit, JOIN, caught, hermite, smooth};
use super::super::plan::{self, EDGE, HOLLOW, PERCH, down_at};
use super::{
    BAR_NUTS, CRADLE_POT, CRADLE_TRAY, Hotel, JOINING, KEEP, NIMBLE, PALM_NUTS, Piano, SMALL,
    SPROUT, STEP_PLANT, Small,
};
use crate::interact::film::{Acts, Drive, Facts, Leak, Year};
use crate::interact::runtime::Place;
use crate::interact::spec::Pose3;

/// How far colour reaches round what falls, in metres.
const HALO: f32 = 2.7;

impl Hotel {
    /// The man at the follow spot: he goes after what falls, and otherwise minds the piano.
    pub(super) fn light(&mut self, dt: f32) {
        let falls = (0..SMALL).find_map(|index| match self.small[index] {
            Some(Small::Falls { .. }) => Some((self.was[index], 1700.0)),
            Some(Small::Caught { end, t }) if t < 3.0 => Some((caught(end), 600.0)),
            _ => None,
        });
        let (to, power) = match (self.year, self.piano, falls) {
            (Year::Today, ..) => (PERCH, 0.0),
            (_, Piano::Hangs, Some(falls)) => falls,
            (_, Piano::Hangs, None) => (PERCH, 170.0),
            (_, Piano::Beat(t), _) => (self.piano_at.position, 170.0 + 700.0 * t),
            _ => (self.piano_at.position, 760.0),
        };
        let k = 1.0 - (-9.0 * dt).exp();
        self.lit = if falls.is_some() || matches!(self.piano, Piano::Hangs) {
            self.lit.lerp(to, k)
        } else {
            to
        };
        self.beam += (power - self.beam) * k;
        if self.year == Year::Today {
            self.beam = 0.0;
        }
    }

    /// The pot: what lies in it sprouts once it has colour.
    pub(super) fn garden(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        if !self.planted {
            let nut = facts.cradled.get(CRADLE_POT).copied().flatten();
            let coloured = |index: usize| {
                facts.coloured(index)
                    && (facts.items.get(index))
                        .is_some_and(|item| item.pose.position.distance(HOLLOW) < 1.1)
            };
            let warm = film && (0..SMALL).any(coloured);
            let Some(nut) = nut.filter(|_| warm) else {
                self.warm = (self.warm - dt).max(0.0);
                return;
            };
            self.warm += dt;
            if self.warm > SPROUT {
                self.planted = true;
                acts.drives.push((nut, Drive::Away));
                acts.step(STEP_PLANT);
                acts.cue("hotel-sprout", HOLLOW, 0.9);
                acts.toast = Some("It has taken root. Give it ninety years");
            }
            return;
        }
        if film {
            self.sprout = (self.sprout + dt / 2.2).min(1.0);
        } else {
            if self.grown == 0.0 {
                acts.cue("hotel-palm-creak", Vec3::new(-3.0, 2.5, -1.0), 1.0);
            }
            self.grown += dt;
            // The nuts of ninety summers: whatever is not lying about somewhere hangs here again.
            for index in PALM_NUTS {
                if facts
                    .items
                    .get(index)
                    .is_some_and(|item| matches!(item.place, Place::Away))
                {
                    acts.drives.push((index, Drive::Home));
                }
            }
        }
    }

    /// Lets everything small with a weight fall through the house once it is over the edge.
    pub(super) fn drop_small(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let laid = facts.cradled.get(CRADLE_TRAY).copied().flatten();
        let weighs = laid.filter(|index| film && facts.coloured(*index));
        self.tray = if weighs.is_some() {
            self.tray + dt
        } else {
            0.0
        };
        let tips = weighs.is_some() && self.tray > 0.45;
        let to = f32::from(u8::from(tips));
        self.tipped += (to - self.tipped) * (1.0 - (-7.0 * dt).exp());
        for index in 0..SMALL {
            let Some(item) = facts.items.get(index) else {
                continue;
            };
            let at = item.pose.position;
            let speed = (at - self.was[index]) / dt.max(1e-4);
            self.was[index] = at;
            let end = self.way();
            match self.small[index] {
                None => {
                    let over = at.z < EDGE - 0.12 && at.y > 3.0 && at.z > plan::FRONT;
                    let loose = matches!(item.place, Place::Loose(_));
                    let tipped = laid == Some(index) && self.tray > 0.62;
                    if film && facts.coloured(index) && (over && loose || tipped) {
                        let speed = if tipped {
                            Vec3::new(0.0, 0.6, -1.6)
                        } else {
                            speed.clamp_length_max(6.0)
                        };
                        self.small[index] = Some(Small::Falls {
                            from: at,
                            speed,
                            t: 0.0,
                            end,
                        });
                        acts.drives.push((index, Drive::To(item.pose)));
                        acts.cue("hotel-nut-falls", at, 0.7);
                    }
                }
                Some(Small::Falls {
                    from,
                    speed,
                    t,
                    end,
                }) => {
                    let now = t + dt;
                    let pose = self.small_at(from, speed, now, end);
                    acts.drives.push((index, Drive::To(pose)));
                    // It is small and the house is tall: colour goes with it for all to see.
                    acts.leaks.push(Leak::new(pose.position, HALO));
                    let clock = |t: f32| JOIN + (t - JOINING) * NIMBLE;
                    let struck: Vec<(Hit, Vec3, Vec3)> = self
                        .path(end)
                        .hits(clock(t).max(JOIN), clock(now))
                        .map(|(hit, there)| (hit, there.small(0.12), there.lean))
                        .collect();
                    for (hit, at, into) in struck {
                        self.strike(at, into, 0.22, false);
                        let gain = if hit == Hit::Soft { 0.4 } else { 0.8 };
                        acts.cue("hotel-nut-knock", at, gain);
                    }
                    let over = JOINING + (self.path(end).seconds() - JOIN) / NIMBLE + 0.6;
                    self.small[index] = if now > over {
                        self.dropped = true;
                        self.found |= end == End::Safe;
                        acts.cue("hotel-nut-caught", caught(end), 0.8);
                        acts.toast = Some(match end {
                            End::Bed => "Door 1 is somebody's bed. Caught in it",
                            End::Cloud => "Out through door 2, into the clouds",
                            End::Band => "Door 3 is shut. The band has it",
                            End::Safe => "All the way down, onto the safe",
                        });
                        Some(Small::Caught { end, t: 0.0 })
                    } else {
                        Some(Small::Falls {
                            from,
                            speed,
                            t: now,
                            end,
                        })
                    };
                }
                Some(Small::Caught { end, t }) => {
                    let palm = self.guests[Self::catcher(end)].posture().palm;
                    let up = -down_at(caught(end));
                    let pose = Pose3::new(palm + up * 0.13, item.pose.rotation);
                    self.small[index] = Some(Small::Caught { end, t: t + dt });
                    let home = if film {
                        t > KEEP && BAR_NUTS.contains(&index)
                    } else {
                        !BAR_NUTS.contains(&index)
                    };
                    if home {
                        acts.drives.push((index, Drive::Away));
                        if !PALM_NUTS.contains(&index) || self.planted {
                            acts.drives.push((index, Drive::Home));
                        }
                        self.small[index] = None;
                    } else if film {
                        acts.drives.push((index, Drive::To(pose)));
                        let fades = 1.0 - smooth((t - 3.0) / 2.0);
                        acts.leaks.push(Leak::new(palm, HALO).with_strength(fades));
                    }
                }
            }
        }
    }

    /// Who catches what comes out at `end`.
    pub const fn catcher(end: End) -> usize {
        match end {
            End::Bed => cast::SLEEPLESS,
            End::Cloud => cast::HARPIST,
            End::Band => cast::CONDUCTOR,
            End::Safe => cast::GUARD,
        }
    }

    /// Where something small is `t` seconds after it went over the edge.
    pub(super) fn small_at(&self, from: Vec3, speed: Vec3, t: f32, end: End) -> Pose3 {
        let path = self.path(end);
        let spin = Quat::from_axis_angle(Vec3::new(0.6, 0.64, 0.48).normalize(), t * 7.0);
        if t < JOINING {
            let there = path.at(JOIN);
            let to = (there.small(0.12), there.speed * (NIMBLE * JOINING));
            let at = hermite((from, speed * JOINING), to, t / JOINING).0;
            return Pose3::new(at, spin);
        }
        let clock = JOIN + (t - JOINING) * NIMBLE;
        let there = path.at(clock.min(path.seconds()));
        let on = there.small(0.12);
        let late = (clock - path.seconds()) / (0.6 * NIMBLE);
        if late <= 0.0 {
            return Pose3::new(on, spin);
        }
        // A last hop, into a white glove.
        let k = smooth(late);
        let up = -down_at(on) * (0.55 * (late.min(1.0) * std::f32::consts::PI).sin());
        Pose3::new(on.lerp(caught(end), k) + up, spin)
    }
}
