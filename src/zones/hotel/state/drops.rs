//! The coconut in the pot, and everything small that falls through the house.

use relic::prelude::*;

use super::super::cast;
use super::super::fall::{End, Hit, JOIN, caught, hermite, smooth};
use super::super::fittings::NUT;
use super::super::light::FOLLOW;
use super::super::plan::{self, BATH, CROWN, DISH, EDGE, GALLERY, LIES, down_at};
use super::{
    BALL, BAR_NUTS, BUCKET, DUCKS, Hotel, JOINING, KEEP, LIGHTS, NIMBLE, PALM_NUTS, Piano, SHOWS,
    SMALL, Small, TOSS, guide,
};
use crate::interact::film::{Acts, Drive, Facts, Leak, Year};
use crate::interact::runtime::{ItemState, Place};
use crate::interact::spec::Pose3;

/// How far colour reaches round what falls, in metres.
const HALO: f32 = 2.7;
/// The patches it leaves behind: how many, and how many seconds apart.
const TRAIL: (u8, f32) = (4, 0.17);
/// How near below the middle of the bath the ceiling is what things fall to.
const UNDER: f32 = 1.35;

/// Half the size of item `index`.
const fn half(index: usize) -> f32 {
    if index == BALL { 0.2 } else { NUT }
}

/// Where what is thrown back up lands: in one of the hollows of the dish. A ball would only jump out
/// of there again, over the rail, and so on for ever.
fn lands(index: usize, slot: usize) -> Vec3 {
    if index == BALL {
        return Vec3::new(DISH.x + 1.3, GALLERY + 0.5, EDGE + 1.1);
    }
    DISH + Vec3::new(LIES * (slot as f32 - 1.0), 0.2, 0.0)
}

/// Whether something let go at `from` with `speed` flies into a piano that hangs at `piano`.
fn meets(from: Vec3, speed: Vec3, piano: Vec3) -> bool {
    (0..24_u8).any(|k| {
        let t = f32::from(k) * 0.04;
        let at = from + speed * t - Vec3::Y * (4.9 * t * t) - piano;
        // Its case, and not what is under it.
        at.x.abs() < 1.2 && at.z.abs() < 1.2 && at.y.abs() < 0.9
    })
}

/// How far from the piano somebody on the gallery may stand to hand it something over the rail, and
/// how long that is in the air.
const HANDS: f32 = 5.2;
const LOB: f32 = 0.5;

impl Hotel {
    /// Whoever looks at the piano and lets go of something with a colour has meant it for the piano,
    /// also from further off than an arm is long.
    pub(super) fn hand_over(&mut self, facts: &Facts<'_>) {
        let had = self.had;
        self.had = (0..SMALL).find(|index| facts.holds(*index));
        let ready = facts.year == Year::Film
            && self.piano == Piano::Hangs
            && facts.is_done(super::STEP_CLIMB)
            && facts.feet.is_some_and(|feet| feet.y > GALLERY - 0.3);
        let Some(index) = had.filter(|index| ready && self.had.is_none() && facts.coloured(*index))
        else {
            return;
        };
        let loose = |item: &&ItemState| matches!(item.place, Place::Loose(_));
        let Some(from) = facts
            .items
            .get(index)
            .filter(loose)
            .map(|item| item.pose.position)
        else {
            return;
        };
        let to = self.piano_at.position - facts.eye;
        // About as wide as it looks from there.
        let wide = (1.35 / to.length().max(1.0)).atan();
        if to.length() < HANDS && to.angle_between(facts.look) < wide {
            self.small[index] = Some(Small::Handed { from, t: 0.0 });
        }
    }

    /// The man at the follow spot: he goes after what falls, minds the piano while nothing does, and
    /// when nobody gets any further he looks for what is wrong.
    pub(super) fn light(&mut self, dt: f32, facts: &Facts<'_>) {
        if self.year == Year::Today {
            // The sun stands in a hole in the roof, over what has grown there.
            let to = CROWN + Vec3::new(-0.3, 0.3, 0.1);
            self.lit = to;
            self.beam = if self.planted { 420.0 } else { 0.0 };
            return;
        }
        let falls = self.follows();
        let idle = matches!(self.piano, Piano::Hangs | Piano::Roped { .. });
        let matter = self.matter(facts);
        let lost = idle && facts.stuck > LIGHTS && Self::spot_reaches(matter);
        let door = self.door_in_view().map(|door| guide::DOORS[door]);
        let rests = self.piano_at.position;
        let (to, lux, rate) = match (self.piano, falls) {
            // Whoever pulls a lever is shown what that did.
            (Piano::Hangs | Piano::Roped { .. }, _) if door.is_some() => {
                (door.unwrap_or(rests), 9.0, 14.0)
            }
            // Before there is a palm nobody needs to look at a piano.
            (Piano::Hangs, None) if !self.planted && !lost => (matter, 3.4, 2.4),
            // On the front of the stage, with its number and nobody on it, and dimmer with the music.
            (Piano::Rests { end: End::Band, .. }, _) => {
                let life = self.beat().map_or(0.5, |(_, life)| life);
                let front = plan::Cell::Band.at(0.0, 0.35, 0.6);
                (front, 2.2 + 3.4 * life, 6.0)
            }
            // In the bed, whoever sits up in it.
            (Piano::Rests { end: End::Bed, .. }, _) => (super::super::bed::sits(), 7.0, 9.0),
            (_, Some((at, lux))) if idle => (at, lux, 9.0),
            _ if lost => (matter, 3.4, 1.3),
            (Piano::Hangs, _) => (rests, 4.4 - 1.6 * self.comes, 2.4),
            (Piano::Roped { .. }, _) => (rests, 3.0, 2.4),
            // It shines on into the open safe.
            (Piano::Landed, _) => (rests - Vec3::Y * 0.9, 2.6, 2.0),
            _ => (rests, 4.0, 11.0),
        };
        // As bright on whatever is close to the lamp as on what is not.
        let far = to.distance(FOLLOW).clamp(5.0, 20.0);
        let power = lux * far * far;
        let k = 1.0 - (-rate * dt).exp();
        self.lit = self.lit.lerp(to, k);
        self.beam += (power - self.beam) * (1.0 - (-9.0 * dt).exp());
    }

    /// Lets everything small with a weight fall through the house once it is over the edge.
    pub(super) fn drop_small(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let upstairs = facts.feet.is_some_and(|feet| feet.y > GALLERY - 1.4);
        for index in 0..SMALL {
            let Some(item) = facts.items.get(index) else {
                continue;
            };
            // What belongs to 1936 waits there while one is away; the rest is of today.
            let prop = BAR_NUTS.contains(&index) || DUCKS.contains(&index);
            let at = item.pose.position;
            let speed = (at - self.was[index]) / dt.max(1e-4);
            self.was[index] = at;
            let end = self.way();
            match self.small[index] {
                None => {
                    let over = at.z < EDGE - 0.12 && at.y > 3.0 && at.z > plan::FRONT;
                    let loose = matches!(item.place, Place::Loose(_));
                    let weighs = film && facts.coloured(index) && loose;
                    let aside = (at - BATH).with_y(0.0).length();
                    let hangs = self.piano == Piano::Hangs && facts.is_done(super::STEP_CLIMB);
                    let hits = || meets(at, speed, self.piano_at.position);
                    if weighs && over && hangs && hits() {
                        self.lend(index, at, acts);
                    } else if weighs && over {
                        self.call(facts, acts);
                        self.small[index] = Some(Small::Falls {
                            from: at,
                            speed: speed.clamp_length_max(6.0),
                            t: 0.0,
                            end,
                        });
                        acts.drives.push((index, Drive::To(item.pose)));
                        acts.cue("hotel-nut-falls", at, 0.7);
                    } else if weighs && aside < UNDER && at.y < BATH.y - 0.3 {
                        let slot = self.free(|small| match small {
                            Small::Rises { slot, .. } | Small::Bathes { slot, .. } => Some(slot),
                            _ => None,
                        });
                        let from = item.pose;
                        self.small[index] = Some(Small::Rises { from, t: 0.0, slot });
                        acts.drives.push((index, Drive::To(from)));
                        acts.cue("hotel-nut-falls", at, 0.7);
                    }
                }
                Some(Small::Handed { .. }) if !film => self.send_home(index, acts),
                Some(Small::Handed { from, t }) => {
                    let now = t + dt;
                    let k = (now / LOB).min(1.0);
                    // Over the rail in an arc, whatever is in the way of a hand.
                    let to = self.piano_at.position + Vec3::Y * 0.2;
                    let arc = Vec3::Y * (0.5 * (k * std::f32::consts::PI).sin());
                    let at = from.lerp(to, k) + arc;
                    let spin = Quat::from_axis_angle(Vec3::X, -now * 7.0);
                    acts.drives.push((index, Drive::To(Pose3::new(at, spin))));
                    acts.leaks.push(Leak::new(at, HALO * 0.7));
                    if k < 1.0 {
                        self.small[index] = Some(Small::Handed { from, t: now });
                    } else {
                        self.lend(index, at, acts);
                    }
                }
                Some(Small::Falls { .. }) if !film && !prop => self.send_home(index, acts),
                Some(Small::Falls {
                    from,
                    speed,
                    t,
                    end,
                }) => {
                    let now = t + dt;
                    let pose = self.small_at(index, from, speed, now, end);
                    acts.drives.push((index, Drive::To(pose)));
                    // It is small and the house is tall: colour goes with it for all to see.
                    acts.leaks.push(Leak::new(pose.position, HALO));
                    for k in 1..=TRAIL.0 {
                        let ago = f32::from(k) * TRAIL.1;
                        let share = 1.0 - f32::from(k) / f32::from(TRAIL.0 + 1);
                        if now > ago {
                            let was = self.small_at(index, from, speed, now - ago, end).position;
                            let leak = Leak::new(was, HALO * (0.45 + 0.5 * share));
                            acts.leaks.push(leak.with_strength(share.sqrt()));
                        }
                    }
                    let clock = |t: f32| JOIN + (t - JOINING) * NIMBLE;
                    let struck: Vec<(Hit, Vec3, Vec3)> = self
                        .small_path(end)
                        .hits(clock(t).max(JOIN), clock(now))
                        .map(|(hit, there)| (hit, there.small(half(index)), there.lean))
                        .collect();
                    for (hit, at, into) in struck {
                        self.strike(at, into, 0.22, false);
                        let gain = if hit == Hit::Soft { 0.4 } else { 0.8 };
                        acts.cue("hotel-nut-knock", at, gain);
                    }
                    let over = JOINING + (self.small_path(end).seconds() - JOIN) / NIMBLE + 0.6;
                    self.small[index] = if now > over {
                        self.dropped = true;
                        acts.cue("hotel-nut-caught", caught(end), 0.8);
                        acts.toast = Some(match end {
                            End::Bed => "Into the bed on door 1, and caught",
                            End::Cloud => "Out through door 2, and caught",
                            End::Band => "The conductor has it. He stays where he is",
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
                    // The glove closes on it.
                    let at = caught(end).lerp(palm + up * (half(index) + 0.012), smooth(t / 0.3));
                    let pose = Pose3::new(at, item.pose.rotation);
                    self.small[index] = Some(Small::Caught { end, t: t + dt });
                    let shown = if end == End::Safe { SHOWS * 1.5 } else { SHOWS };
                    if film && upstairs && t > shown {
                        // Up to whoever let it fall.
                        let lies = |slot: usize| DISH + Vec3::X * (LIES * (slot as f32 - 1.0));
                        let slot = (0..3)
                            .find(|slot| {
                                (facts.items.iter().enumerate()).all(|(other, item)| {
                                    let far = item.pose.position.distance(lies(*slot));
                                    other == index || other >= SMALL || far > 0.26
                                })
                            })
                            .unwrap_or(1);
                        let from = pose.position;
                        self.small[index] = Some(Small::Tossed { from, t: 0.0, slot });
                        acts.cue("hotel-nut-falls", from, 0.5);
                    } else if film == prop && (t > KEEP || !film) {
                        self.send_home(index, acts);
                    } else if film {
                        acts.drives.push((index, Drive::To(pose)));
                        let fades = 1.0 - smooth((t - 3.0) / 2.0);
                        acts.leaks.push(Leak::new(palm, HALO).with_strength(fades));
                    }
                }
                Some(Small::Tossed { .. } | Small::Rises { .. }) if !film => {
                    if !prop {
                        self.send_home(index, acts);
                    }
                }
                Some(Small::Tossed { from, t, slot }) => {
                    let to = lands(index, slot);
                    let now = t + dt;
                    let k = now / TOSS;
                    // Out through the open front, up in one long throw, and down behind the rail.
                    let rises = (to.y - from.y).max(0.0) * 1.6 + 3.0;
                    let leaves = Vec3::new(0.0, rises, 7.5) * TOSS;
                    let lands = Vec3::new(0.0, -4.0, 1.0) * TOSS;
                    let at = hermite((from, leaves), (to, lands), k.min(1.0)).0;
                    let spin = Quat::from_axis_angle(Vec3::X, now * 9.0);
                    acts.drives.push((index, Drive::To(Pose3::new(at, spin))));
                    acts.leaks.push(Leak::new(at, HALO * 0.7));
                    self.small[index] = if k >= 1.0 {
                        acts.drives
                            .push((index, Drive::Free(Vec3::new(0.0, -0.8, 0.0))));
                        acts.cue("hotel-nut-knock", to, 0.8);
                        None
                    } else {
                        Some(Small::Tossed { from, t: now, slot })
                    };
                }
                Some(Small::Rises { from, t, slot }) => {
                    let to = super::super::scenes::berth(index, slot);
                    // As fast as anything falls that far.
                    let long = (2.0 * (to.position.y - from.position.y).max(0.4) / 9.0).sqrt();
                    let now = t + dt;
                    let k = (now / long).min(1.0);
                    let level = from.position.lerp(to.position, smooth(k));
                    let high = from.position.y + (to.position.y - from.position.y) * k * k;
                    let turn = from.rotation.slerp(to.rotation, smooth(k));
                    let pose = Pose3::new(level.with_y(high), turn);
                    acts.drives.push((index, Drive::To(pose)));
                    self.small[index] = if k >= 1.0 {
                        self.splash = (to.position, 0.0);
                        acts.cue("hotel-bath-splash", to.position, 1.0);
                        Some(Small::Bathes { t: 0.0, slot })
                    } else {
                        Some(Small::Rises { from, t: now, slot })
                    };
                }
                Some(Small::Bathes { t, slot }) => {
                    let now = t + dt;
                    self.small[index] = Some(Small::Bathes { t: now, slot });
                    let duck = DUCKS.contains(&index);
                    let plug = facts.used == Some(super::TOY_CORD);
                    let long = !duck && now > 9.0;
                    if film == prop && (!film || long || duck && plug) {
                        self.send_home(index, acts);
                    } else if film {
                        // It goes under, comes up again and bobs.
                        let mut pose = super::super::scenes::berth(index, slot);
                        let dips = 0.22 * (-now * 2.2).exp() * (now * 7.0).cos();
                        pose.position.y += dips + 0.012 * (now * 1.4 + slot as f32).sin();
                        acts.drives.push((index, Drive::To(pose)));
                    }
                }
            }
        }
    }

    /// The conductor, at whom somebody throws something: he only makes room for a piano.
    fn call(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let to = self.guests[cast::CONDUCTOR].head() - Vec3::Y * 0.4 - facts.eye;
        let stands = self.aside <= 0.0 && !facts.is_done(super::STEP_PATH);
        if stands && to.angle_between(facts.look) < 0.13 {
            self.jolts[super::STAGE] = 0.0;
            acts.cue("hotel-conductor-stamps", facts.eye + to, 0.9);
            acts.toast = Some("He only makes room for a piano");
            self.blushed = false;
        }
    }

    /// Into the strings with it: that is one way to pass a colour on.
    fn lend(&mut self, index: usize, at: Vec3, acts: &mut Acts) {
        self.lent = true;
        self.send_home(index, acts);
        acts.cue("hotel-piano-groan", self.piano_at.position, 1.0);
        acts.cue("hotel-nut-knock", at, 1.0);
    }

    /// Whoever has it lets it go, and it is where it was at first.
    fn send_home(&mut self, index: usize, acts: &mut Acts) {
        self.small[index] = None;
        acts.drives.push((index, Drive::Away));
        if index == BUCKET || !PALM_NUTS.contains(&index) || self.planted {
            acts.drives.push((index, Drive::Home));
        }
    }

    /// The first of three places that is not one that `taken` finds with something.
    fn free(&self, taken: impl Fn(Small) -> Option<usize>) -> usize {
        (0..3)
            .find(|slot| (self.small.iter().flatten()).all(|small| taken(*small) != Some(*slot)))
            .unwrap_or(0)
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
    pub(super) fn small_at(
        &self,
        index: usize,
        from: Vec3,
        speed: Vec3,
        t: f32,
        end: End,
    ) -> Pose3 {
        let path = self.small_path(end);
        let spin = Quat::from_axis_angle(Vec3::new(0.6, 0.64, 0.48).normalize(), t * 7.0);
        if t < JOINING {
            let there = path.at(JOIN);
            let to = (there.small(half(index)), there.speed * (NIMBLE * JOINING));
            let at = hermite((from, speed * JOINING), to, t / JOINING).0;
            return Pose3::new(at, spin);
        }
        let clock = JOIN + (t - JOINING) * NIMBLE;
        let there = path.at(clock.min(path.seconds()));
        let on = there.small(half(index));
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
