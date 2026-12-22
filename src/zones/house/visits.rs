//! What is different every time one comes back to the picture house: a reel to send up to the
//! booth, and another way out. The second time the door is only in the film, and has to be fetched
//! from there. The third time there is an audience in front of it, which is glad to help.

use relic::prelude::*;

use super::lost;
use super::relay::{Goal, Got, Hands, Relay};
use super::rig::DOOR;
use super::roll::{Roll, Way};
use super::state::{BALL, CRADLE_HOIST, CRADLE_WALL, DOORLET, PROGRAMMES, REEL, SPOT_DOOR};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::runtime::ItemState;
use crate::interact::spec::Pose3;
use crate::zones::cinema::reel;

/// Metres per second squared.
const GRAVITY: f32 = 9.81;
/// Where the reel comes out of the slide.
pub const SLIDE: Vec3 = Vec3::new(3.0, 2.15, -7.85);
/// Seconds the player is there before that.
const LATE: f32 = 0.35;
/// The first of them goes away behind the player's back: seconds until it is heard in the slide, until
/// it comes out for somebody who looks at the mouth of that, and until it comes out anyway.
const HEARD: f32 = 0.5;
const COMES: (f32, f32) = (1.1, 3.6);
/// How straight one has to look at it.
const MOUTH: f32 = 0.9;
/// Where a reel lies on the tray of the hoist, and how far that goes up.
pub const TRAY: Vec3 = Vec3::new(1.2, 2.49, 10.71);
pub const LIFT: f32 = 1.62;
/// Seconds it takes to get there, and to come down again.
const RIDE: f32 = 2.6;
/// Seconds of that in which what was put on the tray settles.
const SETTLES: f32 = 0.35;
/// Seconds a door takes to grow.
const GROWS: f32 = 1.3;

/// The reel and the hoist.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Feed {
    /// There is nothing to send up, or it has been done. The tray is on its way down for so long.
    Empty(f32),
    /// The player has brought a reel, and has been here for so many seconds.
    #[default]
    Due,
    /// See [`Self::Due`].
    Coming(f32),
    /// It has come out of the slide.
    Spilled,
    /// It has landed on its rim and rolls away.
    Rolls(Roll),
    /// It lies about, or somebody has it.
    Loose,
    /// The audience hands it on, from glove to glove.
    Handed(Relay),
    /// This one of them holds it out by the hoist, for the player.
    Kept(usize),
    /// It is on its way up to the booth, for so many seconds.
    Rising(f32),
}

impl Feed {
    /// The reel's way while the audience hands it on.
    pub fn handed(self) -> Option<Relay> {
        match self {
            Self::Handed(relay) => Some(relay),
            _ => None,
        }
    }

    /// How far up the tray is, `0.0..=1.0`.
    pub fn up(self) -> f32 {
        let k = match self {
            Self::Rising(t) => (t - SETTLES) / (RIDE - SETTLES),
            Self::Empty(t) => 1.0 - t / RIDE,
            _ => 0.0,
        };
        let k = k.clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// Moves on by `dt`. Returns whether the reel has got to the booth now. `hands` are those of
    /// the audience, and `still` says for how many seconds the reel has lain where it is. The first
    /// time (`reels` is `1`) it does not wait for the player but rolls on ahead, and on opening night
    /// (`3`) the last of them leaves it to the player to put it on.
    pub fn step(
        &mut self,
        dt: f32,
        facts: &Facts<'_>,
        acts: &mut Acts,
        hands: &Hands<'_>,
        (reels, still): (u8, f32),
    ) -> bool {
        let mut there = false;
        let year = facts.tints.get(REEL).map(|t| t.year);
        let reel = facts.items.get(REEL).filter(|reel| reel.lies());
        let theirs = facts.tints.get(REEL).is_some_and(|t| t.year == Year::Film);
        let reel = reel.filter(|_| theirs && facts.year == Year::Film);
        *self = match *self {
            Self::Empty(t) => Self::Empty(t + dt),
            Self::Due if facts.feet.is_some() => Self::Coming(0.0),
            Self::Due => Self::Due,
            Self::Coming(t) if t < LATE => Self::Coming(t + dt),
            Self::Coming(t)
                if reels == 1
                    && t < COMES.1
                    && !(t > COMES.0 && lost::looks_at(facts, SLIDE, MOUTH)) =>
            {
                if t < HEARD && t + dt >= HEARD {
                    acts.cue("reel-rolls", SLIDE, 0.7);
                }
                Self::Coming(t + dt)
            }
            Self::Coming(_) => {
                let out = Pose3::new(SLIDE, Quat::from_rotation_z(1.25));
                acts.drives.push((REEL, Drive::To(out)));
                Self::Spilled
            }
            Self::Spilled => {
                acts.cue("reel-rolls", SLIDE, 0.8);
                let way = if reels == 1 { Way::House } else { Way::Stage };
                Self::Rolls(Roll::out_of(SLIDE, way))
            }
            Self::Rolls(_) if facts.holds(REEL) => Self::Loose,
            // It waits where it is while nobody can see it.
            Self::Rolls(roll) if year != Some(facts.year) => Self::Rolls(roll),
            Self::Rolls(mut roll) => {
                let seen = lost::looks_at(facts, roll.pose().position, 0.8);
                let lies = roll.step(dt, facts.feet, seen, acts);
                acts.drives.push((REEL, Drive::To(roll.pose())));
                if lies {
                    // From here on it is a thing like any other.
                    acts.drives.push((REEL, Drive::Free(Vec3::ZERO)));
                    Self::Loose
                } else {
                    Self::Rolls(roll)
                }
            }
            Self::Loose if facts.cradled.get(CRADLE_HOIST) == Some(&Some(REEL)) => {
                acts.cue("hoist-goes", TRAY, 0.8);
                Self::Rising(0.0)
            }
            // Whoever it is thrown to knows where it goes, and so does whoever finds it at their feet.
            Self::Loose => match reel.and_then(|reel| {
                let at = reel.pose.position;
                let finds = || hands.beside(at, lost::out_of_reach(at));
                let finds = || (still > lost::LEFT).then(finds).flatten();
                let who = hands.under(at).or_else(finds)?;
                Some(Relay::caught(at, who, hands, Goal::Hoist))
            }) {
                Some(relay) => {
                    acts.cue("reel-handed", relay.at(), 0.7);
                    Self::Handed(relay)
                }
                None => Self::Loose,
            },
            // The audience is only there in the film.
            Self::Handed(relay) if facts.year == Year::Today => Self::Handed(relay),
            Self::Handed(relay) => {
                match relay.step(dt, hands, reels > 2) {
                    Got::Along(on) => {
                        let to = Pose3::new(on.at(), on.turn());
                        acts.drives.push((REEL, Drive::To(to)));
                        Self::Handed(on)
                    }
                    Got::Caught(on) => {
                        acts.cue("reel-handed", on.at(), 0.45);
                        Self::Handed(on)
                    }
                    Got::Up => {
                        acts.cue("hoist-goes", TRAY, 0.8);
                        // It lies there already.
                        Self::Rising(SETTLES)
                    }
                    Got::Kept(who) => Self::Kept(who),
                }
            }
            Self::Kept(_) if facts.holds(REEL) => Self::Loose,
            Self::Kept(who) => {
                let reel = facts.items.get(REEL).map(|reel| reel.pose);
                let reel = reel.filter(|_| facts.year == Year::Film);
                if let (Some(reel), Some(palms)) = (reel, hands.palms(who)) {
                    acts.drives.push((REEL, held_out(reel, palms, dt)));
                }
                Self::Kept(who)
            }
            Self::Rising(t) if t < RIDE => {
                let up = Self::Rising(t).up();
                let at = Pose3::new(TRAY + Vec3::Y * (LIFT * up), Quat::IDENTITY);
                // It settles by itself first.
                if t >= SETTLES {
                    acts.drives.push((REEL, Drive::To(at)));
                }
                Self::Rising(t + dt)
            }
            Self::Rising(_) => {
                acts.drives.push((REEL, Drive::Away));
                acts.cue("projector-starts", TRAY + Vec3::Y * 3.0, 0.9);
                there = true;
                Self::Empty(0.0)
            }
        };
        there
    }
}

/// How `reel` is laid flat on both of somebody's `palms`, and kept there for whoever takes it.
fn held_out(reel: Pose3, palms: Vec3, dt: f32) -> Drive {
    let to = palms + Vec3::Y * (reel::THICK + 0.022);
    let up = reel.rotation * Vec3::Y;
    let flat = Vec3::Y * up.y.signum();
    if up.dot(flat) < 0.998 || reel.position.distance(to) > 0.3 {
        let k = 1.0 - (-7.0 * dt).exp();
        let turn = Quat::from_rotation_arc(up, flat) * reel.rotation;
        return Drive::To(Pose3::new(
            reel.position.lerp(to, k),
            reel.rotation.slerp(turn, k),
        ));
    }
    Drive::Free((to - reel.position) * 8.0 + Vec3::Y * (GRAVITY * dt))
}

/// The door that is only in the film.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hang {
    /// There is only a wall.
    #[default]
    Bare,
    /// It has been hung on that, and grows, for so many seconds.
    Growing(f32),
    /// It has always been there.
    Up,
}

impl Hang {
    /// How big it is, `0.0..=1.0`.
    pub fn size(self) -> f32 {
        match self {
            Self::Bare => 0.0,
            Self::Growing(t) => {
                // A little too big, and then just right.
                let k = (t / GROWS).clamp(0.0, 1.0) - 1.0;
                (1.0 + 2.4 * k * k * k + 1.4 * k * k).clamp(0.0, 1.06)
            }
            Self::Up => 1.0,
        }
    }

    /// Moves on by `dt`. Returns whether it is a door now.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) -> bool {
        match *self {
            Self::Bare if facts.cradled.get(CRADLE_WALL) == Some(&Some(DOORLET)) => {
                acts.cue("door-grows", DOOR, 0.9);
                acts.drives.push((DOORLET, Drive::Away));
                *self = Self::Growing(0.0);
            }
            Self::Growing(t) if t < GROWS => *self = Self::Growing(t + dt),
            Self::Growing(_) => {
                *self = Self::Up;
                return true;
            }
            _ => {}
        }
        false
    }
}

/// The programme a guest in the first row holds up against the screen. Today gives a programme its
/// colours, and then the film does not take it any more; so there are two of them, and whenever the
/// player has none that is any good she holds up the other, fresh from the printer's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leaflet {
    /// The guest has none to show.
    #[default]
    None,
    /// The guest has this one of [`PROGRAMMES`] in their glove.
    Shown(usize),
}

/// Whether item `index` is about in 1936 and as grey as everything there.
fn is_fresh(facts: &Facts<'_>, index: usize) -> bool {
    let there = (facts.items.get(index)).is_some_and(|item| item.is_held() || item.lies());
    there && (facts.tints.get(index)).is_some_and(|t| t.year == Year::Film && !t.colour)
}

/// The programme the player holds that is in colour, if they do.
pub fn spoilt(facts: &Facts<'_>) -> Option<usize> {
    PROGRAMMES
        .into_iter()
        .find(|index| facts.holds(*index) && !is_fresh(facts, *index))
}

impl Leaflet {
    /// The item in the guest's glove.
    pub fn item(self) -> Option<usize> {
        match self {
            Self::None => None,
            Self::Shown(index) => Some(index),
        }
    }

    /// Moves on in 1936, with the guest's `palm` where it is. The picture is towards the player.
    pub fn step(&mut self, dt: f32, wanted: bool, palm: Vec3, facts: &Facts<'_>, acts: &mut Acts) {
        let mut bring = |index: usize| {
            // Whatever has become of it: it is taken away, and comes back grey.
            acts.drives.push((index, Drive::Away));
            acts.drives.push((index, Drive::Home));
            Self::Shown(index)
        };
        *self = match *self {
            Self::None if wanted && !PROGRAMMES.iter().any(|index| is_fresh(facts, *index)) => {
                (PROGRAMMES.into_iter())
                    .find(|index| !facts.holds(*index))
                    .map_or(Self::None, &mut bring)
            }
            Self::None => Self::None,
            Self::Shown(index) if facts.holds(index) => Self::None,
            // Somebody has left their colour with it.
            Self::Shown(index) if facts.tints.get(index).is_some_and(|t| t.colour) => bring(index),
            Self::Shown(index) => {
                if let Some(item) = facts.items.get(index) {
                    acts.drives.push((index, shown(item, palm, facts.eye, dt)));
                }
                Self::Shown(index)
            }
        };
    }
}

/// How something flat is held up by its lower edge in `palm`, so that `eye` sees what is on it. It is
/// turned only when it is far from that, and otherwise stays a thing that can be taken.
fn shown(item: &ItemState, palm: Vec3, eye: Vec3, dt: f32) -> Drive {
    const TURNS: (f32, f32) = (0.5, 0.05);
    const CLOSE: f32 = 2.5;
    let at = item.pose.position;
    let way = eye - at;
    // In front of the glove, which would hide the picture.
    let to = palm + Vec3::Y * 0.1 + way.with_y(0.0).normalize_or_zero() * 0.035;
    // It is printed on both sides, so the nearer one will do.
    let front = Quat::from_rotation_y(way.x.atan2(way.z));
    let back = front * Quat::from_rotation_y(std::f32::consts::PI);
    let turn = item.pose.rotation;
    let best = if turn.angle_between(front) < turn.angle_between(back) {
        front
    } else {
        back
    };
    let off = turn.angle_between(best);
    // What is turned does not lie anywhere.
    let turning = !item.lies() && off > TURNS.1;
    if turning || (off > TURNS.0 && way.length() > CLOSE) {
        let k = 1.0 - (-6.0 * dt).exp();
        return Drive::To(Pose3::new(at.lerp(to, k), turn.slerp(best, k)));
    }
    Drive::Free((to - at) * 7.0)
}

/// Where the ball goes, from glove to glove: over the heads, and to the door.
pub const OVER: [Vec3; 4] = [
    Vec3::new(-4.95, 2.12, -5.25),
    Vec3::new(-5.55, 2.2, -5.5),
    Vec3::new(-6.15, 2.14, -5.15),
    Vec3::new(-6.6, 1.45, -5.3),
];
/// Seconds from one to the next, and what they toss it up by.
const HANDS: f32 = 0.62;
const TOSS: f32 = 0.32;
/// Seconds they hold it to the door.
const HOLDS: f32 = 1.3;
/// Where the crowd stands, as a wall nobody climbs, and how high up it still catches something.
pub const CROWD: (Vec3, Vec3) = (Vec3::new(-6.95, 0.0, -6.15), Vec3::new(-4.62, 3.2, -4.15));
const CATCH: f32 = 2.7;
/// Seconds in which they do not catch what they have just thrown.
const LETS_GO: f32 = 2.2;
/// Seconds they take to make room.
const MAKES_ROOM: f32 = 2.9;
/// The part of that until the door is clear, and where they stand from then on.
const CLEAR: f32 = 2.5;
pub const ASIDE: (Vec3, Vec3) = (Vec3::new(-6.95, 0.0, -3.85), Vec3::new(-5.75, 3.4, -1.4));

/// The audience in front of the door.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pass {
    /// There is none.
    #[default]
    Nobody,
    /// They wait, and pass a hat about meanwhile.
    Waiting,
    /// They have the ball, for so many seconds, from where they caught it.
    Over(f32, Vec3),
    /// They hold it to the door.
    There(f32),
    /// It comes back the same way.
    Back(f32),
    /// They have given it back as it was, and wait for a better one, for so many seconds.
    Returned(f32),
    /// They have made room, for so many seconds.
    Parted(f32),
}

/// A place on the way of the ball, `t` seconds after `from` was left.
fn along(from: Vec3, t: f32) -> Vec3 {
    let stops = |k: usize| {
        if k == 0 {
            from
        } else {
            OVER[(k - 1).min(OVER.len() - 1)]
        }
    };
    let at = (t / HANDS).max(0.0);
    let (k, part) = (at as usize, at.fract());
    if k >= OVER.len() {
        return OVER[OVER.len() - 1];
    }
    let ease = part * part * (3.0 - 2.0 * part);
    stops(k).lerp(stops(k + 1), ease) + Vec3::Y * (TOSS * 4.0 * part * (1.0 - part))
}

/// Seconds it is on its way.
const WAY: f32 = HANDS * OVER.len() as f32;

impl Pass {
    /// Whether `at` is where they stand, or just over the edge of that.
    pub fn among(at: Vec3) -> bool {
        let (low, high) = CROWD;
        let along = at.x > low.x - 0.1 && at.x < high.x + 0.25;
        along && at.z > low.z - 0.2 && at.z < high.z + 0.35
    }

    /// Whether they have the ball.
    pub fn busy(self) -> bool {
        matches!(self, Self::Over(..) | Self::There(_) | Self::Back(_))
    }

    /// Whether they stand in the way.
    pub fn crowded(self) -> bool {
        !matches!(self, Self::Nobody | Self::Parted(_))
    }

    /// Whether somebody is still on their way out of it.
    pub fn leaves(self) -> bool {
        matches!(self, Self::Parted(t) if t < CLEAR)
    }

    /// How far they have stepped aside, `0.0..=1.0`.
    pub fn parted(self) -> f32 {
        match self {
            Self::Parted(t) => {
                let k = (t / MAKES_ROOM).clamp(0.0, 1.0);
                k * k * (3.0 - 2.0 * k)
            }
            _ => 0.0,
        }
    }

    /// Where the hat is that they pass about at `time`, or at rest.
    pub fn hat(time: f32) -> Vec3 {
        // There and back, with a rest at either end.
        let round = WAY - HANDS;
        let k = (time / (round + 1.4)).rem_euclid(2.0);
        let k = if k > 1.0 { 2.0 - k } else { k };
        along(
            OVER[0],
            HANDS + (k * (round + 1.4) - 0.7).clamp(0.0, round - 0.01),
        )
    }

    /// Moves on by `dt`. Returns whether the door has its colour now.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) -> bool {
        let ball = facts.items.get(BALL);
        let at = ball.map_or(Vec3::ZERO, |ball| ball.pose.position);
        let mut opened = false;
        *self = match *self {
            Self::Waiting => {
                let over = Self::among(at) && at.y > 0.6 && at.y < CATCH;
                let theirs = facts.year == Year::Film
                    && ball.is_some_and(|ball| ball.lies())
                    && facts.tints.get(BALL).is_some_and(|t| t.year == Year::Film);
                if over && theirs {
                    acts.cue("ball-caught", at, 0.7);
                    Self::Over(0.0, at)
                } else {
                    Self::Waiting
                }
            }
            Self::Over(t, from) => {
                let to = Pose3::new(along(from, t), Quat::from_rotation_y(t * 1.7));
                acts.drives.push((BALL, Drive::To(to)));
                if (t / HANDS) as u32 != ((t + dt) / HANDS) as u32 {
                    acts.cue("ball-caught", to.position, 0.45);
                }
                if t + dt < WAY {
                    Self::Over(t + dt, from)
                } else {
                    Self::There(0.0)
                }
            }
            Self::There(t) => {
                let shake = Vec3::new(0.0, (t * 9.0).sin() * 0.01, 0.0);
                let to = Pose3::new(
                    OVER[OVER.len() - 1] + shake,
                    Quat::from_rotation_y(WAY * 1.7),
                );
                acts.drives.push((BALL, Drive::To(to)));
                if t < HOLDS {
                    Self::There(t + dt)
                } else {
                    opened = facts.warm(SPOT_DOOR) && facts.coloured(BALL);
                    if !opened {
                        acts.toast = Some("It has no colour left");
                    }
                    Self::Back(0.0)
                }
            }
            Self::Back(t) => {
                // Only as far as the first pair of gloves: from there it is thrown.
                let last = WAY - HANDS;
                if t < last {
                    let turn = Quat::from_rotation_y((WAY - t) * 1.7);
                    let to = Pose3::new(along(OVER[0], WAY - t - 0.001), turn);
                    acts.drives.push((BALL, Drive::To(to)));
                    Self::Back(t + dt)
                } else {
                    let to = facts.feet.unwrap_or(Vec3::new(-2.0, 0.0, -5.0)) + Vec3::Y * 1.2;
                    acts.drives.push((BALL, back(facts, BALL, OVER[0], to)));
                    if facts.is_done(super::state::STEP_CROWD) {
                        Self::Parted(0.0)
                    } else {
                        Self::Returned(0.0)
                    }
                }
            }
            Self::Returned(t) if t < LETS_GO => Self::Returned(t + dt),
            Self::Returned(_) => Self::Waiting,
            Self::Parted(t) => Self::Parted(t + dt),
            Self::Nobody => Self::Nobody,
        };
        opened
    }

    /// What is overhead now, for whoever is to reach for it.
    pub fn overhead(self, time: f32, ball: Vec3) -> Option<Vec3> {
        match self {
            Self::Waiting | Self::Returned(_) => Some(Self::hat(time)),
            Self::Over(..) | Self::There(_) | Self::Back(_) => Some(ball),
            Self::Nobody | Self::Parted(_) => None,
        }
    }
}

/// How somebody throws item `index` back to the player at `to`. What is grey weighs nothing: it is
/// pushed through the air, which holds it back until it hangs there within reach.
pub fn back(facts: &Facts<'_>, index: usize, from: Vec3, to: Vec3) -> Drive {
    const HELD_BACK: f32 = 1.1;
    Drive::Free(if facts.coloured(index) {
        thrown(from, to)
    } else {
        (to - from) * (0.82 * HELD_BACK)
    })
}

/// How something is thrown from `from` so that it comes down at `to`, in a high and friendly arc
/// that ends just short of whoever is there.
pub fn thrown(from: Vec3, to: Vec3) -> Vec3 {
    let far = (to - from).with_y(0.0);
    let short = from.with_y(to.y) + far * ((far.length() - 0.5) / far.length().max(0.6)).max(0.2);
    let t = 0.55 + 0.09 * far.length();
    let way = (short - from) / t;
    way + Vec3::Y * (0.5 * GRAVITY * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_passed_never_jumps() {
        let from = Vec3::new(-4.8, 1.7, -4.6);
        let mut last = along(from, 0.0);
        assert!(last.distance(from) < 1e-3);
        for tick in 1..=(WAY * 60.0) as u32 {
            let at = along(from, tick as f32 / 60.0);
            assert!(at.distance(last) < 0.12, "{last} to {at}");
            last = at;
        }
        assert!(last.distance(OVER[OVER.len() - 1]) < 0.05);
        let mut last = Pass::hat(0.0);
        for tick in 1..2000 {
            let at = Pass::hat(tick as f32 / 60.0);
            assert!(at.distance(last) < 0.12, "{last} to {at}");
            last = at;
        }
    }

    #[test]
    fn a_friendly_throw_comes_down_in_front_of_whoever_it_is_for() {
        for to in [Vec3::new(-2.0, 1.2, -5.0), Vec3::new(2.5, 1.2, -4.8)] {
            let mut way = thrown(OVER[0], to);
            let mut at = OVER[0];
            while at.y > to.y || way.y > 0.0 {
                way.y -= GRAVITY / 240.0;
                at += way / 240.0;
            }
            assert!(at.distance(to) < 0.75, "{at} for {to}");
        }
    }
}
