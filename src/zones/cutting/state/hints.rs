//! What there is to do next, in one line that is always there and in three that the hint key gives, each plainer than
//! the last. It is found out from where everything stands and never from what somebody has done before, so that it is
//! right for whoever goes up first as well as for whoever takes the key first, and for whoever has fallen down again.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, TOP};
use super::super::{gust, take, tower};
use super::leads::{Climb, HANGS, LEAPS, LONGER, STANDS, TRIES, WAITS};
use super::loans::Whose;
use super::{BALL, Cutting, Hold};

/// For how long after the padlock there is more to look at than the slide.
const LOOKS: f32 = 7.0;
/// How high the key can hang for somebody on the ground to reach it.
const REACH: f32 = 2.4;

/// What there is to do next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Next {
    /// Nobody has turned a wheel yet.
    #[default]
    Wheels,
    /// Down on the ground: the key is to be found.
    Key,
    /// It hangs where one can reach it.
    Hangs,
    /// It has been put down somewhere.
    Left,
    /// The goggles are on, and time has only run back to be looked at.
    Looks,
    /// They have to get up: neither the splash nor the airbed is there,
    Neither,
    /// or only the splash is,
    Splash,
    /// or only the airbed,
    Airbed,
    /// or both are.
    Climbs,
    /// They are on the airbed, over the pool.
    Aboard,
    /// It flies with them.
    Flies,
    /// The water goes up with them, or has.
    Rises,
    /// Up on the deck: the gust has gone by, and comes back for whoever looks through the diamond.
    Gust,
    /// The same, but it has not come yet: only its wheel brings it.
    Calm,
    /// It hangs there.
    Stair,
    /// Up by the slide with the key, before the chain.
    Lock,
    /// The same without the key.
    Fetch,
    /// There is no chain, and there is no water any more,
    Dry,
    /// or not yet.
    Early,
    /// It is open.
    Open,
}

impl Next {
    /// What the hint key says of it: a nudge, the thing it is about, and exactly what to do.
    pub const fn hints(self) -> [&'static str; 3] {
        match self {
            Self::Wheels => [
                "It is one afternoon, and it can be wound.",
                "There are three wheels, one for each part of the picture.",
                "Stand at a wheel, hold E and circle the mouse. The right one runs the slide, and somebody there has a key.",
            ],
            Self::Key => [
                "Somebody had a key, and threw it.",
                "The right wheel runs that moment. At its very end the key hangs on the lifeguard's chair.",
                "Hold E on the right wheel and circle the mouse clockwise to its end. Take the key off the chair with E, with empty hands.",
            ],
            Self::Hangs => [
                "What stands still can be taken.",
                "It is the key with the red float, by the lifeguard's chair.",
                "Put down what you hold with Q, walk up to the red float by the chair on the right, and take it with E.",
            ],
            Self::Left => [
                "It keeps still for as long as nobody takes it.",
                "Nothing else opens the chain.",
                "Go back to where the key was put down, and pick it up with E, with empty hands.",
            ],
            Self::Looks => [
                "It is only for as long as we look.",
                "With the goggles off, everything goes back to where the wheels left it.",
                "Press V to take the goggles off.",
            ],
            Self::Neither => [
                "The splash holds still when its wheel does.",
                "The storm goes on. One of the airbeds comes down on the splash.",
                "Left wheel: stop where the splash stands up all round. Middle wheel: on until an airbed lies on it. Climb onto the airbed, press V and keep the goggles on.",
            ],
            Self::Splash => [
                "The splash is a stair that ends in the air.",
                "The gust over the deck goes on. One of its airbeds comes down on the splash.",
                "Turn the middle wheel on, past where everything hangs, until an airbed lies on the splash. Then climb up to it.",
            ],
            Self::Airbed => [
                "The airbed waits for something to lie on.",
                "It belongs on the splash, when that stands up all round.",
                "Turn the left wheel until the splash stands up all round under the airbed, and leave it there. Then climb up to it.",
            ],
            Self::Climbs => [
                "Water that stands still bears us.",
                "Its lumps go up round the pool, from the far left to the airbed.",
                "Leave the goggles off. Step onto the lowest lump on the far left, jump from one to the next, and onto the airbed.",
            ],
            Self::Aboard => [
                "It is too high for a jump.",
                "Time runs back for as long as the goggles are on, and the airbed with it.",
                "Stand on the airbed and press V. Keep the goggles on until it hangs over the deck.",
            ],
            Self::Flies => [
                "It knows the way.",
                "It flies for as long as the goggles are on.",
                "Keep the goggles on and stand still until it hangs over the deck. Then walk on.",
            ],
            Self::Rises => [
                "It falls back up for as long as the goggles are on.",
                "When it stands, the ball beside it is the next step.",
                "Wait until the water stands. Jump to the higher lump, from there to the ball, and from the ball to the deck.",
            ],
            Self::Gust => [
                "It all hung up here a while ago.",
                "The gust comes back for whoever looks through the goggles from the deck.",
                "Press V and keep the goggles on until everything hangs still in the air. Then walk up it.",
            ],
            Self::Calm => [
                "There is no wind up here yet.",
                "The middle wheel has the gust.",
                "Go down again. Turn the middle wheel until everything hangs in the air over the deck, and come up the same way.",
            ],
            Self::Stair => [
                "It hangs there like a stair.",
                "Airbed, towel, ring, airbed, chair, towel, parasol: each a little higher.",
                "Walk from one to the next, starting with the airbed. From the parasol, jump to the platform of the slide.",
            ],
            Self::Lock => [
                "It fits.",
                "The padlock is in the middle of the chain.",
                "Look at the padlock from close by, with the key in the hand, and press E.",
            ],
            Self::Fetch => [
                "The key was in this lock once.",
                "The red valve turns the same afternoon as the right wheel down there.",
                "Hold E on the red valve and circle the mouse until the key is in the padlock. Leave it there, and take the key out with E.",
            ],
            Self::Dry => [
                "The valve would know when it ran.",
                "The red valve turns the same afternoon as the right wheel down there.",
                "Hold E on the red valve and circle the mouse anticlockwise until the water runs. If the chain is up again, the key opens it.",
            ],
            Self::Early => [
                "The valve will know when it runs.",
                "The red valve turns the same afternoon as the right wheel down there.",
                "Hold E on the red valve and circle the mouse clockwise until the water runs.",
            ],
            Self::Open => [
                "Nothing is in the way any more.",
                "The slide is the way out.",
                "Walk into the mouth of the slide.",
            ],
        }
    }
}

impl Cutting {
    /// What there is to do next for whoever is here, who has the key in their hand if they `hold` it.
    pub(super) fn next(&self, hold: bool) -> Next {
        let Some(feet) = self.feet else {
            return self.next;
        };
        if self.over_bed(feet) {
            return if self.beside {
                Next::Flies
            } else {
                Next::Aboard
            };
        }
        let on = self.stood_on(feet);
        if matches!(self.hold, Hold::Rides(_))
            || on.is_some_and(|on| (take::RIM..=BALL).contains(&on))
        {
            return Next::Rises;
        }
        // In the middle of a leap nothing is different yet.
        if on.is_none() && Self::over_nothing(feet).is_some() && !Self::on_water(feet) {
            return self.next;
        }
        let left = self.loans.key.is_kept() && !hold && !self.unlocked;
        let has = hold || self.unlocked;
        let t = self.t(Bay::Tower);
        if feet.y > TOP - 0.3 {
            return match (self.chain() > 0.6, self.runs()) {
                (true, true) => Next::Open,
                _ if left => Next::Left,
                _ if !has => Next::Fetch,
                (true, false) if t < tower::WATER => Next::Early,
                (true, false) => Next::Dry,
                (false, _) => Next::Lock,
            };
        }
        if feet.y > LEDGE - 0.3 {
            return if left {
                Next::Left
            } else if self.stands_at(Bay::Deck, gust::GUST) {
                Next::Stair
            } else if self.stops(Bay::Deck, feet) > 0.0 {
                Next::Gust
            } else {
                Next::Calm
            };
        }
        self.below(left, has)
    }

    /// The same for somebody on the ground.
    fn below(&self, left: bool, has: bool) -> Next {
        let crown = self.stands_at(Bay::Pool, take::CROWN);
        let springs = self.stands_at(Bay::Pool, take::SPRING);
        // Whoever has the key has to get up, and so has whoever has begun to.
        let up = has
            || match self.leads.climb {
                Climb::Unseen(since) => (crown || springs) && since > STANDS,
                Climb::Tries(_) => true,
                Climb::Done => false,
            };
        if self.looks_back() {
            Next::Looks
        } else if left {
            Next::Left
        } else if !has && self.key_to_take().is_some() {
            Next::Hangs
        } else if !up {
            if self.used == [false; 3] {
                Next::Wheels
            } else {
                Next::Key
            }
        } else {
            match (crown, self.stands_at(Bay::Deck, gust::DOWN)) {
                (true, true) => Next::Climbs,
                (true, false) => Next::Splash,
                (false, true) => Next::Airbed,
                (false, false) => Next::Neither,
            }
        }
    }

    /// Where the key hangs, while somebody on the ground can take it out of its take.
    pub fn key_to_take(&self) -> Option<Vec3> {
        let key = tower::key(self.t(Bay::Tower))?.position;
        (self.loans.key == Whose::Offered && key.y < REACH).then_some(key)
    }

    /// The line for what there is to do next: what it is about, and not how it is done.
    pub(super) fn says(&self, hold: bool) -> &'static str {
        let leads = &self.leads;
        match self.next {
            Next::Wheels => "The way out is up in the picture.",
            Next::Key => "Somebody had a key to that chain.",
            Next::Hangs => "There it hangs, for whoever takes it.",
            Next::Left => "The key is still where we put it down.",
            Next::Looks => "It runs back while we look.",
            Next::Neither | Next::Splash if self.hangs_long() => {
                "It hangs well up there. One of them comes down again."
            }
            Next::Splash if matches!(leads.climb, Climb::Tries(since) if since > TRIES) => {
                "Something might come down on it."
            }
            Next::Neither | Next::Splash
                if matches!(leads.climb, Climb::Unseen(since) if since > STANDS)
                    && (self.stands_at(Bay::Pool, take::CROWN)
                        || self.stands_at(Bay::Pool, take::SPRING)) =>
            {
                "The splash stands there like a stair."
            }
            Next::Neither | Next::Splash if self.unlocked => {
                "The chain is off, and we are down here."
            }
            Next::Neither | Next::Splash if hold => "A key, and no steps up to the chain.",
            Next::Neither | Next::Splash => "There are no steps up to that chain.",
            Next::Airbed => "It lies on a splash that is not there.",
            Next::Aboard
                if leads.waits > LONGER
                    || leads.leaps >= LEAPS
                    || !self.stands_at(Bay::Deck, gust::DOWN) =>
            {
                "It would go back up, if the afternoon did."
            }
            Next::Aboard if leads.waits > WAITS => "It came down from up there.",
            Next::Climbs | Next::Aboard => "The airbed lies on the splash.",
            Next::Flies => "It goes back up.",
            Next::Rises => "It falls back up.",
            Next::Gust | Next::Calm | Next::Stair if self.unlocked => {
                "The chain is off, one floor up."
            }
            Next::Gust | Next::Calm | Next::Stair if hold => {
                "A key, and the chain is one floor up."
            }
            Next::Gust | Next::Calm | Next::Stair => "The chain is one floor up.",
            Next::Lock => "A key, and the chain it belongs to.",
            Next::Fetch => "Somebody had a key to this chain.",
            Next::Dry => "The slide ran earlier.",
            Next::Early => "The slide runs a little later.",
            // First there is something to be seen.
            Next::Open if self.lets_go < LOOKS => "The afternoon lets go.",
            Next::Open => "The slide is open.",
        }
    }

    /// Whether the gust has hung over the deck for long, and does so now, and nobody has got up there.
    fn hangs_long(&self) -> bool {
        self.leads.hung > HANGS
            && self.leads.climb != Climb::Done
            && self.stands_at(Bay::Deck, gust::GUST)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::plan::{LEDGE_AT, stand};
    use super::super::reel::Reel;
    use super::*;

    /// The room with its takes standing at these moments, somebody at `feet`, and wheels that have been turned.
    fn room(at: [f32; 3], feet: Vec3) -> Cutting {
        Cutting {
            reels: at.map(Reel::at),
            used: [true; 3],
            feet: Some(feet),
            ..Cutting::default()
        }
    }

    const FLOOR: Vec3 = Vec3::new(0.0, 0.0, 4.0);
    const DECK: Vec3 = Vec3::new(0.15, LEDGE, -2.5);
    const TOP_OF_IT: Vec3 = Vec3::new(4.8, TOP, -6.5);

    #[test]
    fn whoever_has_the_key_is_led_up_and_not_back_to_the_slide() {
        for tower in [tower::REACHED, take::LONG, tower::WATER] {
            for (pool, deck, next) in [
                (take::MOMENTS[0], gust::MOMENTS[0], Next::Neither),
                (take::CROWN, gust::MOMENTS[0], Next::Splash),
                (take::CROWN, gust::GUST, Next::Splash),
                (12.0, gust::DOWN, Next::Airbed),
                (take::CROWN, gust::DOWN, Next::Climbs),
            ] {
                let mut room = room([pool, deck, tower], FLOOR);
                room.loans.key = Whose::Kept;
                room.next = room.next(true);
                assert_eq!(room.next, next, "{tower}, {pool}, {deck}");
                let says = room.says(true);
                assert!(!says.contains("slide"), "{says}");
                let [.., plainly] = room.next.hints();
                assert!(plainly.contains("airbed"), "{plainly}");
            }
        }
    }

    #[test]
    fn whoever_goes_up_first_is_told_of_the_valve_and_whoever_has_the_key_of_the_lock() {
        let mut room = room([take::CROWN, gust::GUST, tower::WATER], DECK);
        assert_eq!(room.next(false), Next::Stair);
        room.reels[1] = Reel::at(13.0);
        assert_eq!(room.next(false), Next::Gust);
        room.reels[1] = Reel::at(gust::MOMENTS[0]);
        assert_eq!(room.next(false), Next::Calm);
        room.feet = Some(TOP_OF_IT);
        assert_eq!(room.next(false), Next::Fetch);
        room.loans.key = Whose::Kept;
        assert_eq!(room.next(true), Next::Lock);
        assert_eq!(room.next(false), Next::Left);
        // It is off, but only because it was so late then.
        room.reels[2] = Reel::at(take::LONG);
        assert_eq!(room.next(true), Next::Dry);
        room.unlocked = true;
        room.dropped = 1.0;
        assert_eq!(room.next(false), Next::Dry);
        room.reels[2] = Reel::at(0.5);
        assert_eq!(room.next(false), Next::Early);
        room.reels[2] = Reel::at(tower::WATER);
        assert_eq!(room.next(false), Next::Open);
        // And whoever has fallen down again has to get up again.
        room.feet = Some(FLOOR);
        assert_eq!(room.next(false), Next::Splash);
    }

    #[test]
    fn a_key_that_hangs_there_is_said_to_and_only_where_one_reaches_it() {
        for (at, next) in [
            (tower::REACHED, Next::Hangs),
            (take::LONG, Next::Hangs),
            (tower::MOMENTS[1], Next::Key),
            (tower::MOMENTS[2], Next::Key),
        ] {
            let mut room = room([take::MOMENTS[0], gust::MOMENTS[0], at], FLOOR);
            room.loans.key = Whose::Offered;
            assert_eq!(room.next(false), next, "{at}");
        }
    }

    #[test]
    fn every_state_has_three_lines_that_name_what_to_do_at_last() {
        for next in [
            Next::Wheels,
            Next::Key,
            Next::Hangs,
            Next::Left,
            Next::Looks,
            Next::Neither,
            Next::Splash,
            Next::Airbed,
            Next::Climbs,
            Next::Aboard,
            Next::Flies,
            Next::Rises,
            Next::Gust,
            Next::Calm,
            Next::Stair,
            Next::Lock,
            Next::Fetch,
            Next::Dry,
            Next::Early,
            Next::Open,
        ] {
            let lines = next.hints();
            assert!(
                lines
                    .iter()
                    .all(|line| line.ends_with('.') && line.len() < 170),
                "{next:?}"
            );
            assert!(lines[0].len() < 60, "{next:?} starts with a nudge");
        }
    }

    #[test]
    fn a_leap_changes_nothing_of_what_there_is_to_do() {
        let mut room = room([take::CROWN, gust::DOWN, tower::WATER], FLOOR);
        room.leads.climb = Climb::Tries(0.0);
        let lump = take::clot(2, take::CROWN).unwrap_or_default();
        for feet in [stand(Bay::Pool), lump, lump + Vec3::Y * 0.6] {
            room.feet = Some(feet);
            room.next = room.next(false);
            assert_eq!(room.next, Next::Climbs, "{feet}");
        }
        // Nor does one on the airbed, or on the deck.
        let bed = gust::flyer(gust::CARPET, gust::DOWN).position;
        for high in [0.0, 0.4, 0.8] {
            room.feet = Some(bed + Vec3::Y * high);
            assert_eq!(room.next(false), Next::Aboard, "{high}");
        }
        assert!(LEDGE_AT.0.x < DECK.x);
        room.next = Next::Gust;
        room.feet = Some(DECK + Vec3::Y * 0.7);
        assert_eq!(room.next(false), Next::Gust);
    }
}
