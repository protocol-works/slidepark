//! Among all the poppies one thing comes down on the stage that does not grow here: white carnations
//! with a ribbon. A lady in yellow has come forward out of the front row to throw them, and stays
//! there with both hands out, for she would like them back. Whoever else gets them passes them on.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::cast;
use super::super::lost::looks_at;
use super::super::roll::Beam;
use super::super::state::{CRADLE_LADY, FLOWER};
use super::{Night, smooth};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;
use crate::zones::cinema::{STAGE_Y, floor_y, seats};
use crate::zones::guests::{Act, Dress, Hat, Manner, Style};

/// Whose flowers they are: who that is among those of opening night, and her seat, next to the one
/// that is free.
pub const OWNER: usize = 7;
const SEAT: (u32, f32, u32) = (0, 1.0, 1);
/// How far she comes forward, and how fast, per second.
const STEP: f32 = 0.66;
const WALKS: f32 = 1.1;
/// Seconds after the bow until she holds them up; how long she does at least, and at most to somebody
/// who does not look.
const SHOWN: f32 = 2.9;
const WAVES: (f32, f32) = (1.5, 6.0);
/// Seconds she takes to throw.
const SWINGS: f32 = 0.4;
/// Seconds they are in the air, how high they go, and the bounce when they come down.
const FLIGHT: f32 = 2.0;
const HIGH: f32 = 1.75;
const HOPS: (f32, f32) = (0.36, 0.11);
/// How long the thanks take.
const THANKS: f32 = 3.4;
/// Seconds after which she stands straight again.
const BOWED: f32 = 3.6;
/// How far from a hat they are still caught, and from hers.
const CATCH: (f32, f32) = (0.75, 1.15);
/// How near to somebody's feet they are picked up, and for how many seconds they have to lie there.
const FINDS: f32 = 2.2;
const LEFT: f32 = 3.0;
/// Seconds from the catch until they are where they are held.
const TAKEN: f32 = 0.7;
/// Seconds somebody has what is not theirs, and those it is on its way to her.
const LOOKS: f32 = 1.5;
const PASSES: f32 = 1.1;
/// Seconds they lie about until she gives them up.
const GIVES_UP: f32 = 90.0;
/// Seconds after which it is said more plainly where they lie, and to whom they belong: at first, then
/// what she looks like, and then where she stands.
const PLAIN: f32 = 12.0;
const LOOK: f32 = 10.0;
const PLACE: f32 = 24.0;
/// How far from them no poppy comes down.
pub const CLEAR: f32 = 0.55;

/// Where the bouquet is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Posy {
    /// Nobody has shown it.
    #[default]
    None,
    /// She holds it up, for so many seconds.
    Shown(f32),
    /// She throws it.
    Swings(f32),
    /// It is in the air for so many seconds, from one place to the other.
    Flies(f32, Vec3, Vec3),
    /// It is the player's to give back.
    Theirs {
        /// Seconds they have had it in the hand.
        held: f32,
        /// Seconds it has lain about.
        left: f32,
    },
    /// Somebody else has caught it there, so many seconds ago, and passes it on.
    Passes(usize, Vec3, f32),
    /// She has it back: from where, and for how many seconds.
    Caught(Vec3, f32),
    /// She has given it up, so many seconds ago.
    Kept(f32),
}

/// What she wears: nobody else in the front rows comes in anything like it.
pub fn dress() -> (Dress, Style) {
    let coat = 0xcf9820;
    let dress = Dress {
        hat: Hat::Cloche,
        coat,
        felt: coat,
    };
    (dress, Style::Gown)
}

/// The floor under her once she has come `forward`, `0.0..=1.0`.
fn stands(forward: f32) -> Vec3 {
    let (row, side, index) = SEAT;
    let seat = seats::place(row, side, index);
    let z = seat.z - STEP * smooth(forward);
    Vec3::new(seat.x, floor_y(z), z)
}

/// Where she takes the flowers.
pub fn gloves() -> Vec3 {
    stands(1.0) + Vec3::new(0.0, 1.17, -0.28)
}

/// Where nobody walks while she stands there.
pub fn stand() -> (Vec3, Vec3) {
    let half = Vec3::new(0.2, 0.0, 0.12);
    let at = stands(1.0);
    (at - half, at + half + Vec3::Y * 0.9)
}

/// Where it comes down for whoever bowed at `at`: beside them on the bare boards, further back than
/// anything grows.
pub fn lands(at: Vec3) -> Vec3 {
    Vec3::new(
        if at.x > 1.4 { at.x - 0.8 } else { at.x + 0.8 },
        STAGE_Y + 0.075,
        (at.z + 0.25).clamp(-8.6, -7.05),
    )
}

/// Where `guest` holds something to their chest.
fn heart(guest: &Manner) -> Pose3 {
    let (body, turn) = guest.posture().body;
    chest(guest, body, turn)
}

/// Where their gloves go for that: whoever bows takes the arms along.
fn hands(guest: &Manner) -> Vec3 {
    let (body, turn) = guest.posture().body;
    let ahead = turn * Vec3::NEG_Z;
    let upright = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z));
    chest(guest, body, upright).position
}

/// The place in front of the chest of `guest`, whose body stands at `body` with this `turn`.
fn chest(guest: &Manner, body: Vec3, turn: Quat) -> Pose3 {
    let chest = guest.head().y - body.y - 0.42 * guest.size();
    Pose3::new(
        body + turn * Vec3::new(0.0, chest, -0.29),
        turn * Quat::from_rotation_z(-0.45) * Quat::from_rotation_x(-0.25),
    )
}

/// What whoever is no owner of flowers does with them, by their `style`.
fn declines(style: Style) -> &'static str {
    match style {
        Style::Gown => "Not hers. She passes them on",
        Style::Child => "Not for children. It passes them on",
        _ => "Not his. He passes them on",
    }
}

impl Posy {
    /// Whether there is nothing more to be done about it.
    pub fn is_over(self) -> bool {
        matches!(self, Self::Caught(_, t) if t > THANKS) || matches!(self, Self::Kept(_))
    }

    /// Whether she has them back.
    pub fn is_hers(self) -> bool {
        matches!(self, Self::Caught(..))
    }

    /// Whether she has come forward.
    pub fn is_out(self) -> bool {
        match self {
            Self::None | Self::Kept(_) => false,
            Self::Caught(_, t) => t < THANKS,
            _ => true,
        }
    }

    /// Whether guest `who` has something to do with it.
    pub fn has(self, who: usize) -> bool {
        match self {
            Self::None => false,
            Self::Passes(one, ..) if one == who => true,
            _ => who == OWNER,
        }
    }

    /// What guest `who` does about it, with `eye` looking on.
    pub fn act(self, who: usize, guest: &mut Manner, eye: Vec3) {
        guest.rise(true);
        guest.watch(Some(eye));
        if who != OWNER {
            if let Self::Passes(_, at, t) = self {
                let up = guest.head() + Vec3::Y * 0.3;
                guest.act(Act::Raise(at.lerp(up, smooth(t / TAKEN))));
                guest.watch(Some(if t < 0.6 * LOOKS { eye } else { gloves() }));
            }
            guest.hop(false);
            guest.bow(0.0);
            return;
        }
        if self.is_over() {
            // Back in her place, she sees the end like everybody.
            guest.watch(Some(super::SCREEN.0));
        }
        guest.turn_round(true);
        let over = guest.head() + Vec3::new(0.12, 0.5, 0.0);
        let far = (eye - guest.head()).with_y(0.0).length();
        let act = match self {
            Self::None | Self::Kept(_) => Act::Clap,
            // Up with it and wave it, back, and off it goes; and the hand stays out for a moment.
            Self::Shown(t) => Act::Point(over + Vec3::X * (0.3 * (t * 5.0).sin())),
            Self::Swings(_) => Act::Point(over + Vec3::Z * 0.6),
            Self::Flies(t, ..) if t < 0.7 => Act::Point(eye),
            Self::Flies(..) | Self::Theirs { .. } | Self::Passes(..) => Act::Want(eye),
            Self::Caught(at, t) if t < 0.3 => Act::Raise(at),
            Self::Caught(..) => Act::Raise(hands(guest)),
        };
        let thanks = matches!(self, Self::Caught(_, t) if t > TAKEN + 0.2);
        let bows = matches!(self, Self::Caught(_, t) if (2.1..BOWED).contains(&t));
        // Whoever has them on the far side of the stage is to see who wants them.
        let calls = matches!(self, Self::Theirs { .. }) && far > 3.4;
        guest.act(act);
        guest.hop(calls || (thanks && !bows));
        guest.bow(if bows { 0.35 } else { 0.0 });
    }

    /// Where the light is. Whoever bowed at `at` has
    /// had it before.
    pub fn light(self, at: Vec3, facts: &Facts<'_>) -> Beam {
        let lies = facts.items.get(FLOWER).filter(|flower| flower.lies());
        match (self, lies) {
            (Self::None, _) => Beam::Above(at, true),
            (Self::Theirs { .. }, Some(flower)) => Beam::Soft(flower.pose.position),
            _ => Beam::Soft(stands(1.0) + Vec3::Y * 0.6),
        }
    }

    /// What there is to be said, if anything.
    pub fn says(self, facts: &Facts<'_>) -> Option<&'static str> {
        let flower = facts.items.get(FLOWER);
        let on_stage = flower.is_some_and(|flower| flower.pose.position.z < -6.2);
        let elsewhen = facts
            .tints
            .get(FLOWER)
            .is_some_and(|t| t.year == Year::Today);
        Some(match self {
            Self::None => "They bow back.",
            Self::Flies(t, ..) if t > 0.4 * FLIGHT => "White flowers, among the poppies.",
            Self::Shown(_) | Self::Swings(_) | Self::Flies(..) => {
                "Somebody in the front row has something for you."
            }
            Self::Theirs { held, .. } if facts.holds(FLOWER) => match held {
                ..LOOK => "Somebody in the front row would like them back.",
                ..PLACE => "The lady in yellow would like them back.",
                _ => {
                    "Give them to the lady in yellow: she stands in front of the front row, by the empty seat."
                }
            },
            Self::Theirs { .. } if elsewhen => "You have left the flowers in today.",
            Self::Theirs { held, left } if held <= 0.0 && left < PLAIN => {
                "White flowers, among the poppies."
            }
            Self::Theirs { held, .. } if held <= 0.0 => {
                "White flowers, on the stage, in the light. Pick them up."
            }
            Self::Theirs { .. } if on_stage => {
                "The white flowers lie on the stage. The lady in yellow would like them back."
            }
            Self::Theirs { .. } => {
                "The white flowers lie on the floor. The lady in yellow would like them back."
            }
            Self::Passes(..) => "They know whose flowers these are.",
            Self::Caught(..) if !self.is_over() => "She has them back.",
            Self::Kept(t) if t < 7.0 => "She lets you keep them. The picture goes on, behind you.",
            _ => return None,
        })
    }

    /// Moves on by `dt`.
    pub fn step(
        &mut self,
        dt: f32,
        night: Night,
        house: &[Manner],
        facts: &Facts<'_>,
        acts: &mut Acts,
    ) {
        let (since, bowed) = match night {
            Night::Bowed(t, at) => (t, at),
            Night::Closes(_, Some(at)) => (0.0, at),
            _ => return,
        };
        let bunch = Quat::from_rotation_z(-0.3);
        let owner = house.get(OWNER);
        let mut drive = |to: Pose3| acts.drives.push((FLOWER, Drive::To(to)));
        *self = match *self {
            Self::None if since > SHOWN && owner.is_some() => Self::Shown(0.0),
            Self::None => Self::None,
            Self::Shown(t) => {
                let palm = owner.map_or(gloves(), |lady| lady.posture().palm);
                let to = palm + Vec3::Y * 0.09;
                drive(Pose3::new(to, bunch));
                let (least, most) = WAVES;
                if t > most || t > least && looks_at(facts, to, 0.78) {
                    Self::Swings(0.0)
                } else {
                    Self::Shown(t + dt)
                }
            }
            Self::Swings(t) => {
                let palm = owner.map_or(gloves(), |lady| lady.posture().palm);
                let to = palm + Vec3::Y * 0.09;
                drive(Pose3::new(to, bunch));
                if t > SWINGS {
                    acts.cue("flower-thrown", to, 0.8);
                    Self::Flies(0.0, to, lands(bowed))
                } else {
                    Self::Swings(t + dt)
                }
            }
            Self::Flies(t, from, to) if t < FLIGHT + HOPS.0 => {
                let k = (t / FLIGHT).min(1.0);
                let hop = ((t - FLIGHT) / HOPS.0).clamp(0.0, 1.0);
                let on = Vec3::new(0.12, 0.0, -0.05) * hop;
                let hop = Vec3::Y * (HOPS.1 * 4.0 * hop * (1.0 - hop));
                // Once over in the air, and it lies on its side with its heads to the player.
                let spin = Quat::from_rotation_y(2.2)
                    * Quat::from_rotation_x(FRAC_PI_2 - (1.0 - k) * (TAU + FRAC_PI_2));
                drive(Pose3::new(arc(from, to, HIGH, k) + on + hop, spin));
                Self::Flies(t + dt, from, to)
            }
            Self::Flies(..) => {
                acts.drives.push((FLOWER, Drive::Free(Vec3::ZERO)));
                Self::Theirs {
                    held: 0.0,
                    left: 0.0,
                }
            }
            Self::Theirs { held, .. } if facts.holds(FLOWER) => Self::Theirs {
                held: held + dt,
                left: 0.0,
            },
            Self::Theirs { .. } if facts.cradled.get(CRADLE_LADY) == Some(&Some(FLOWER)) => {
                acts.cue("flower-caught", gloves(), 0.8);
                Self::Caught(gloves(), 0.0)
            }
            Self::Theirs { held, left } => {
                let here = (facts.items.get(FLOWER)).filter(|flower| flower.lies());
                let at = here.map(|flower| flower.pose.position);
                // What she has thrown herself nobody catches.
                let who = (at.filter(|_| held > 0.0))
                    .and_then(|at| Some((catcher(house, at, left > LEFT)?, at)));
                match who {
                    Some((OWNER, at)) => {
                        acts.cue("flower-caught", at, 0.8);
                        Self::Caught(at, 0.0)
                    }
                    Some((who, at)) => {
                        acts.cue("flower-caught", at, 0.6);
                        acts.toast = Some(declines(super::visitor(who).1));
                        Self::Passes(who, at, 0.0)
                    }
                    None if left > GIVES_UP => Self::Kept(0.0),
                    None => Self::Theirs {
                        held,
                        left: left + dt,
                    },
                }
            }
            Self::Passes(who, from, t) => {
                let over = house
                    .get(who)
                    .map_or(from, |guest| guest.head() + Vec3::Y * 0.42);
                if t < LOOKS {
                    drive(Pose3::new(from.lerp(over, smooth(t / TAKEN)), bunch));
                    Self::Passes(who, from, t + dt)
                } else if t < LOOKS + PASSES {
                    let k = (t - LOOKS) / PASSES;
                    let spin = bunch * Quat::from_rotation_x(-TAU * k);
                    drive(Pose3::new(arc(over, gloves(), 0.8, k), spin));
                    Self::Passes(who, from, t + dt)
                } else {
                    acts.cue("flower-caught", gloves(), 0.8);
                    Self::Caught(gloves(), 0.0)
                }
            }
            Self::Caught(from, t) => {
                if let Some(lady) = owner {
                    let to = heart(lady);
                    let ease = smooth((t - 0.15) / (TAKEN - 0.15));
                    drive(Pose3::new(from.lerp(to.position, ease), to.rotation));
                }
                Self::Caught(from, t + dt)
            }
            // It is never too late.
            Self::Kept(_) if facts.holds(FLOWER) => Self::Theirs {
                held: LOOK,
                left: 0.0,
            },
            Self::Kept(t) => Self::Kept(t + dt),
        };
    }
}

/// `k` of the way through the air from one place to the other, `high` over the line between them.
fn arc(from: Vec3, to: Vec3, high: f32, k: f32) -> Vec3 {
    from.lerp(to, k) + Vec3::Y * (high * 4.0 * k * (1.0 - k))
}

/// She comes forward, or goes back to her place: `forward` is how far she has got.
pub fn walks(forward: &mut f32, out: bool, lady: &mut Manner, dt: f32) {
    let by = if out { dt } else { -dt } * WALKS;
    *forward = (*forward + by).clamp(0.0, 1.0);
    lady.stand_at(stands(*forward), 0.0);
}

/// Who of the `house` has it once it is at `at`: whoever has caught it, or, if it has `lain` there for
/// a while, picks it up.
fn catcher(house: &[Manner], at: Vec3, lain: bool) -> Option<usize> {
    let low = at.y < floor_y(at.z) + 0.5 && at.z > -5.0 && lain;
    let far = |(who, guest): (usize, &Manner)| {
        let catches = guest.head().distance(at) / if who == OWNER { CATCH.1 } else { CATCH.0 };
        let finds = (guest.feet() - at).with_y(0.0).length() / FINDS;
        (who, if low { catches.min(finds) } else { catches })
    };
    (house.iter().enumerate().map(far))
        .filter(|(_, far)| *far < 1.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(who, _)| who)
}

/// What `guest` does who is offered the flowers and is not her: they stop clapping, and the hat turns
/// to whoever is. A hand held out now would look as if it wanted them.
pub fn nods(guest: &mut Manner) {
    guest.watch(Some(stands(1.0) + Vec3::Y * 1.3));
    guest.hop(false);
    guest.act(Act::Rest);
}

/// Whether guest `who` is the lady the flowers belong to.
pub fn is_owner(who: usize) -> bool {
    who.checked_sub(cast::GUESTS) == Some(OWNER)
}

#[cfg(test)]
mod tests {
    use super::super::super::visits::thrown;
    use super::super::{Gala, others, visitor};
    use super::*;

    #[test]
    fn a_bouquet_thrown_anywhere_into_the_first_rows_is_caught() {
        let house = Gala::default().house;
        for x in [-4.0, -2.0, 1.6, 3.5] {
            let from = Vec3::new(-0.6, 2.7, -6.8);
            let mut way = thrown(from, Vec3::new(x, 1.3, -2.4));
            let mut at = from;
            let mut caught = false;
            while at.y > 0.2 && !caught {
                way.y -= 9.81 / 240.0;
                at += way / 240.0;
                caught = catcher(&house, at, false).is_some();
            }
            assert!(caught, "nobody catches it at {at}");
        }
        // At the feet of the front row it is picked up.
        let floor = Vec3::new(-2.0, 0.08, -4.4);
        assert!(catcher(&house, floor, false).is_none());
        assert!(catcher(&house, floor, true).is_some());
    }

    #[test]
    fn it_comes_down_beside_the_player_and_clear_of_what_grows() {
        for x in [-4.0, -0.6, 2.5] {
            for z in [-9.3, -7.3, -6.35] {
                let at = Vec3::new(x, STAGE_Y, z);
                let to = lands(at);
                assert!((to - at).with_y(0.0).length() < 1.2, "{to} for {at}");
                assert!(to.z < -7.0, "poppies grow there");
            }
        }
    }

    /// Through the bow of thanks and after it.
    #[test]
    fn she_never_lets_go_of_them() {
        let mut house = Gala::default().house;
        let lady = &mut house[OWNER];
        let eye = Vec3::new(1.0, 1.65, -6.2);
        for k in 0..60 * 8 {
            let t = k as f32 / 60.0;
            let posy = Posy::Caught(lady.head(), t);
            posy.act(OWNER, lady, eye);
            lady.step(1.0 / 60.0);
            let at = heart(lady).position;
            for palm in [lady.posture().palm, lady.left().palm] {
                assert!(t < 1.6 || palm.distance(at) < 0.26, "{palm} for {at}, {t}");
            }
        }
    }

    #[test]
    fn the_lady_has_her_seat_and_nobody_near_her_wears_yellow() {
        assert_eq!(others().position(|seat| seat == SEAT), Some(OWNER));
        assert_eq!(visitor(OWNER).0, dress().0);
        let same = |who: usize| visitor(who).0.coat == dress().0.coat;
        assert_eq!((0..60).filter(|who| same(*who)).count(), 1);
        let empty = super::super::free_seat();
        assert!(empty.distance(stands(0.0)) < 0.6);
    }
}
