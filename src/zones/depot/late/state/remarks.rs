//! What whoever looks at something gets to hear that plays no part, or not yet: everybody who waits, what is empty, or
//! shut, or in the wrong year.

use relic::prelude::*;

use super::super::super::puzzle::BOARD_Z;
use super::super::super::{HALF_W, TRACKS, tram};
use super::super::queue::{CHILD, DANCER, DOORS};
use super::super::{lost, stage};
use super::*;
use crate::interact::film::{Hand, Remark};
use crate::zones::guests::summer::Casual;

/// The board with the main switch on it.
const SWITCH: Vec3 = Vec3::new(HALF_W - 0.1, 1.3, BOARD_Z);
/// How far from the middle of somebody the reticle is still on them and not on whoever is behind, in metres.
const BODY: f32 = 0.22;

/// Where on `guest` somebody at `eye` looks who looks along `look`, or what of them is closest to that: anywhere from
/// the knees to the collar.
fn looked_at(guest: &Casual, eye: Vec3, look: Vec3) -> Vec3 {
    let (feet, head) = (guest.manner.feet(), guest.head());
    let flat = look.with_y(0.0);
    let far = (head - eye).dot(flat) / flat.length_squared().max(1e-4);
    let at = head.with_y((eye.y + look.y * far).clamp(feet.y + 0.45, head.y));
    let off = eye + look * (at - eye).dot(look).max(0.0) - at;
    at + off.clamp_length_max(BODY)
}

impl Night {
    /// Whether `who` has something on or in the hand that is not theirs.
    pub(super) fn tries(&self, who: usize) -> bool {
        (self.heads.iter()).any(|head| matches!(head, Head::Tried { who: by, .. } | Head::Offered { who: by } if *by == who))
    }

    /// What there is to be said about `who`, who waits: what they miss, or that they miss nothing.
    fn about(&self, who: usize) -> &'static str {
        let has = |index: usize| matches!(self.heads[index], Head::Worn(_));
        match who {
            _ if self.tries(who) => "",
            LISTENER if has(0) => "Hears nothing but the tune now",
            LISTENER => "She has a Walkman, and no headphones",
            LIFEGUARD if has(1) => "Sees everything now, and stays up there",
            LIFEGUARD => "The sun is in his eyes, wherever those are",
            CONDUCTOR if has(2) => "Complete, down to the cap",
            CONDUCTOR => "He is feeling for a cap that is not there",
            DANCER if self.music.plays() => "Has her music now, and needs nothing else",
            _ => idles(who),
        }
    }

    /// Answers for whoever looks at something that is empty, or shut, or in the wrong year.
    pub(super) fn remarks(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        let film = facts.year == Year::Film;
        let mut say = |of, says, at, radius, reach| {
            acts.remarks.push(Remark { of, says, at, radius, reach });
        };
        let missing = |index: usize| matches!(self.heads[index], Head::Missing);
        if summer && self.call == Call::Waits {
            // Whoever is pointed there looks for it there, thirty years too soon.
            if missing(0) || missing(1) {
                say("lost property", "Nothing here yet. It is only 1988", SHELF, 0.6, 2.5);
            }
            if missing(2) {
                let lamp = lost::homes()[2].position;
                say("lamp of No. 9", "Nothing on it yet. It is only 1988", lamp, 0.35, 2.5);
            }
        }
        if facts.year == Year::Today && self.found(2, facts) == words::Found::AtHome && missing(2) {
            // The card there is too small to be read from where one stands.
            say("mark of a cap", "No longer here. It hangs on the lamp of the green tram, No. 9", lost::print() + Vec3::Y * 0.1, 0.24, 3.2);
        }
        if summer && facts.holds(SHADES) && missing(1) && !self.in_reach(1, facts.eye) {
            let head = self.queue.all[LIFEGUARD].head();
            say(called(LIFEGUARD), "Too far to throw. A few steps closer", head, 0.8, 24.0);
        }
        let waits = self.call == Call::Waits;
        let ball = BALLS.iter().any(|ball| facts.holds(*ball));
        if summer && waits && (ball || facts.holds(SKY) || facts.holds(PHONES) || facts.holds(CAP)) && missing(1) {
            let head = self.queue.all[LIFEGUARD].head();
            let why = if ball { "He bats it back. He has the sun in his eyes" } else { "Not his. He has the sun in his eyes" };
            say(called(LIFEGUARD), why, head, 0.7, 6.0);
        }
        if summer && waits && ball {
            for who in (0..CAST).filter(|who| *who != LIFEGUARD && self.queue.waits(*who)) {
                let why = if who == CONDUCTOR { "That is no cap. The queue would play, for fun" } else { "Throw it, just for fun. They all want to play" };
                say(called(who), why, self.queue.all[who].head() - Vec3::Y * 0.35, 0.45, 4.0);
            }
        }
        if summer && waits && Self::in_hand(facts).is_some() {
            // Whoever something can be handed to is who the reticle is on, wherever they have stepped, and it says who.
            for cradle in 0..HANDS {
                let who = hands_of(cradle);
                let at = looked_at(&self.queue.all[who], facts.eye, facts.look);
                acts.hands.push(Hand { cradle, at, says: self.about(who) });
            }
        }
        if summer && !ball && Self::in_hand(facts).is_none() {
            // Everybody who waits has something to be said about them, so that nobody is looked at for nothing.
            for who in (0..CAST).filter(|who| waits && self.queue.waits(*who) && !self.tries(*who)) {
                if HEADS.iter().all(|(_, owner)| *owner != who) {
                    let why = if self.plays_ball() { "Only plays. Nobody here is missing a ball" } else { self.about(who) };
                    say(called(who), why, self.queue.all[who].head() - Vec3::Y * 0.35, 0.40, 3.2);
                }
            }
            // Three of them miss something, and so does whoever was given the wrong thing.
            for (index, head) in self.heads.iter().enumerate() {
                let (item, owner) = HEADS[index];
                match *head {
                    Head::Tried { who, .. } | Head::Offered { who } => {
                        let why = if item == CAP {
                            "Wrong collar. It wants to go to somebody else"
                        } else {
                            "Wrong collar. They want to go to somebody else"
                        };
                        say(called(who), why, self.queue.all[who].head() - Vec3::Y * 0.2, 0.65, 3.2);
                    }
                    // To whoever comes with the board he says himself what he thinks of that.
                    Head::Missing if !self.tries(owner) && !(owner == LIFEGUARD && facts.holds(SKY)) => {
                        let reach = if owner == LIFEGUARD { 6.0 } else { 3.6 };
                        say(called(owner), self.about(owner), self.queue.all[owner].head() - Vec3::Y * 0.15, 0.45, reach);
                    }
                    Head::Worn(_) if waits => {
                        say(called(owner), self.about(owner), self.queue.all[owner].head() - Vec3::Y * 0.15, 0.40, 3.6);
                    }
                    _ => {}
                }
            }
        }
        // What was wanted here on another lap, and what only stands there for the film.
        if !self.up() {
            say("main switch", "It is on, and may stay on. The tram is waiting for people", SWITCH, 0.55, 2.8);
        }
        if film {
            say("film camera", "Their film is finished. This may stay here", stage::CAMERA + Vec3::Y * 0.1, 0.36, 2.8);
            for (at, height) in stage::LAMPS {
                say("film lamp", "Cold. Nobody films here tonight", at + Vec3::Y * height, 0.32, 3.2);
                say("lamp stand", "Cold. Nobody films here tonight", at + Vec3::Y * height * 0.45, 0.30, 2.2);
            }
        }
        // The bracket is none of anybody's business before the tram needs a board.
        if !self.named && !self.up() && (self.queue.called() || facts.holds(SKY)) {
            for end in ENDS {
                if !facts.holds(SKY) {
                    say("bracket", "Empty. It held a board once", end, 0.40, 3.0);
                } else if !summer {
                    // Where it can be hung the bracket itself answers.
                    say("bracket", "Nobody is here to ride it. They wait in August 1988", end, 1.2, 2.2);
                }
            }
        }
        if !summer || self.call == Call::Waits {
            let why = if summer {
                "Shut until everybody is complete"
            } else {
                "Shut. The late tram ran in August 1988"
            };
            for z in DOORS {
                let gate = Vec3::new(TRACKS[1] - tram::HALF_WID - 0.075, tram::FLOOR + 0.9, z);
                say("gate", why, gate, 0.6, 2.5);
            }
        }
        if film
            && self.kept
            && let Some(state) = facts.items.get(SKY)
        {
            say("tram board", "Our hands are full. That goes down first", state.pose.position, 0.35, 2.2);
        }
    }
}

/// What `who` is called in a prompt.
pub fn called(who: usize) -> &'static str {
    match who {
        CONDUCTOR => "conductor",
        LIFEGUARD => "lifeguard",
        LISTENER => "the one with the Walkman",
        _ => "guest",
    }
}

/// What there is to be said about somebody in the queue who misses nothing.
const fn idles(who: usize) -> &'static str {
    match who {
        2 => "First in the queue, and has told everybody",
        3 => "Has the exact fare ready. Has had it ready for an hour",
        4 => "Came for the ball. The tram is extra",
        5 => "Smells of sun cream and chips",
        6 => "Complete, as far as anybody can tell",
        7 => "Would like to know who is pushing",
        DANCER => "Would like the radio on, the one at the back",
        9 => "Has been down the big slide eleven times",
        12 => "Misses nothing but the last bus",
        CHILD => "Is not tired. Not tired at all",
        _ => "Has promised one last ride. For the third time",
    }
}
