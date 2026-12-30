//! What there is to do next, in one line that is always there and in three that the hint key gives, each plainer than
//! the last. It is found out from where everything stands and never from what somebody has done before, so that it is
//! right for whoever goes up first as well as for whoever takes the key first, and for whoever has fallen down again.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, TOP};
use super::super::{gust, take, tower};
use super::leads::{Climb, HANGS, LEAPS, NEAR, STANDS, TRIES, WAITS};
use super::loans::Whose;
use super::looks::Glance;
use super::reel::moment;
use super::{BALL, Cutting, Hold};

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
    /// The same, and the right wheel has been turned, but not as far as to where somebody has it.
    Throw,
    /// It hangs where one can reach it.
    Hangs,
    /// It has been put down somewhere.
    Left,
    /// The goggles are on in the picture, and time has only run back to be looked at.
    Looks,
    /// They are on before the picture, where nothing runs back.
    Outside,
    /// They have to get up, and nothing has come down from there yet,
    Neither,
    /// but the splash stands, which is no way up by itself.
    Splash,
    /// The airbed has come down, and floats on the water,
    Airbed,
    /// or lies on the splash.
    Rests,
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
    /// What the hint key says of it: the next step, what does it and how, and exactly what to do.
    pub const fn hints(self) -> [&'static str; 3] {
        match self {
            Self::Wheels => [
                "Each of the three wheels winds a part of it.",
                "What a wheel winds is on its dial: the diver, the wind, or the lifeguard and the key.",
                "Stand at a wheel, hold E and circle the mouse. With the right one the lifeguard gets a key.",
            ],
            Self::Key => [
                "The throw comes late. Wind the right wheel to its very end.",
                "Somebody throws the key down to them from the tower. In the end it hangs on the lifeguard's chair.",
                "Hold E on the right wheel and circle the mouse clockwise to its end. Take the key off the chair with E, with empty hands.",
            ],
            Self::Throw => [
                "The bead over its rim has to get to the bar at the end.",
                "Somebody throws the key down to them from the tower. In the end it hangs on the lifeguard's chair.",
                "Hold E on the right wheel and circle the mouse clockwise to its end. Take the key off the chair with E, with empty hands.",
            ],
            Self::Hangs => [
                "It is by the lifeguard's chair, on the right.",
                "It is the key with the red float. It takes an empty hand.",
                "Put down what you hold with Q, walk up to the red float by the chair on the right, and take it with E.",
            ],
            Self::Left => [
                "Nothing else opens the chain, so go back for it.",
                "It is the key with the red float, and it has not moved.",
                "Go back to where the key was put down, and pick it up with E, with empty hands.",
            ],
            Self::Looks => [
                "Goggles off, and it all comes down again.",
                "What has come down takes along whoever stands on it. The airbed does.",
                "Press V to take the goggles off. Climb onto what came down from the deck, and only then press V.",
            ],
            Self::Outside => [
                "Goggles off, and into the picture.",
                "What has come down in there goes back up with whoever stands on it.",
                "Press V to take the goggles off. Walk into the picture, climb onto the airbed on the pool, and press V there.",
            ],
            Self::Neither => [
                "The wind of the middle wheel brings something down.",
                "The wind blows an airbed off the sun deck and onto the pool. Stood on, it goes back up when V is pressed.",
                "Hold E on the middle wheel and circle the mouse clockwise until an airbed lies on the pool. Climb onto it and press V.",
            ],
            Self::Splash => [
                "The splash is too low. The middle wheel has more.",
                "The wind blows an airbed off the sun deck and onto the splash. Stood on, it goes back up when V is pressed.",
                "Hold E on the middle wheel and circle the mouse clockwise until an airbed lies on the splash. Climb onto it and press V.",
            ],
            Self::Airbed => [
                "Go and stand on it.",
                "The airbed goes back up to the deck when V is pressed, and takes along whoever stands on it.",
                "Go to the edge of the pool, look at the airbed and climb on with E. Then press V, and stand still until it is over the deck.",
            ],
            Self::Rests => [
                "Go and stand on it. The splash bears us.",
                "The airbed goes back up to the deck when V is pressed, and takes along whoever stands on it.",
                "Go up to the splash, look at the airbed on it and climb on with E. Then press V, and stand still until it is over the deck.",
            ],
            Self::Aboard => [
                "Time runs back with the goggles on.",
                "Press V, and the airbed goes back up to the sun deck with us.",
                "Press V, and keep the goggles on until the airbed hangs over the deck. Then walk off it.",
            ],
            Self::Flies => [
                "Stand still, and keep the goggles on.",
                "The airbed stops by itself over the sun deck.",
                "Do not press V before the airbed hangs still over the deck. Then walk off it.",
            ],
            Self::Rises => [
                "Up here the ball is the next step.",
                "It falls back up for as long as V keeps the goggles on. When it stands, the ball beside it is the next step.",
                "Wait until the water stands. Jump to the higher lump, from there to the ball, and from the ball to the deck.",
            ],
            Self::Gust => [
                "The wind comes back when time runs back.",
                "Press V up here, and everything the wind took hangs in the air again.",
                "Press V and keep the goggles on until everything hangs still. Then walk up it, starting with the airbed.",
            ],
            Self::Calm => [
                "The middle wheel has the wind.",
                "What the wind takes up from this deck hangs in the air like steps, up to the slide.",
                "Go down again. Turn the middle wheel until an airbed lies on the pool, climb onto it and press V.",
            ],
            Self::Stair => [
                "The airbed is the first step. It bears us.",
                "Airbed, towel, ring, airbed, chair, towel, parasol: each a step higher, up to the slide.",
                "Walk from one to the next, starting with the airbed. From the parasol, jump to the platform of the slide.",
            ],
            Self::Lock => [
                "The padlock hangs in the middle of the chain.",
                "The key with the red float fits the padlock.",
                "Look at the padlock from close by, with the key in the hand, and press E.",
            ],
            Self::Fetch => [
                "There is a red valve on this platform.",
                "The red valve winds the same moments as the right wheel down there. The key was in the lock in one of them.",
                "Hold E on the red valve and circle the mouse until the key is in the padlock. Leave it there, and take the key out with E.",
            ],
            Self::Dry => [
                "Time runs back up here too when V is pressed.",
                "With the goggles on it is earlier up here, and the water runs. The red valve does the same by hand.",
                "Press V and keep the goggles on until the water runs. If the chain is up again, the key opens it.",
            ],
            Self::Early => [
                "The red valve can wind it on.",
                "The red valve winds the same moments as the right wheel down there. In one of them the water runs.",
                "Hold E on the red valve and circle the mouse clockwise until the water runs.",
            ],
            Self::Open => [
                "Nothing is in the way any more.",
                "The mouth of the slide is behind where the chain was.",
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
            // From the moment the padlock is open: what water there is not yet comes by itself.
            if self.unlocked {
                return Next::Open;
            }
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

    /// Where the take of `bay` stands, or stood before somebody only looked back: what there is to do does not
    /// change by that.
    fn stood(&self, bay: Bay) -> Option<f32> {
        match self.glances[bay as usize] {
            Glance::From(to) => Some(moment(to, bay.moments())),
            _ => self.stands(bay).then(|| self.t(bay)),
        }
    }

    /// What the goggles do now for whoever is on the ground and does not go back with it: it runs back only to be
    /// looked at, or not at all.
    pub(super) fn aside(&self) -> Option<Next> {
        let feet = self.feet?;
        if feet.y > LEDGE - 0.3 || self.hold != Hold::Firm || self.over_bed(feet) {
            None
        } else if self.looks_beside && !self.beside {
            Some(Next::Outside)
        } else {
            self.looks_back().then_some(Next::Looks)
        }
    }

    /// The same as [`Self::next`] for somebody on the ground.
    fn below(&self, left: bool, has: bool) -> Next {
        let stood = |bay: Bay, at: f32| self.stood(bay).is_some_and(|t| (t - at).abs() < NEAR);
        let crown = stood(Bay::Pool, take::CROWN);
        let springs = stood(Bay::Pool, take::SPRING);
        let down = self.stood(Bay::Deck).is_some_and(Self::lies_at);
        // It hangs there again as soon as nobody looks back any more.
        let looks = matches!(self.glances[Bay::Tower as usize], Glance::From(_));
        let key = if looks && !self.loans.key.is_kept() {
            let key = self.stood(Bay::Tower).and_then(tower::key);
            key.is_some_and(|key| key.position.y < REACH)
        } else {
            self.key_to_take().is_some()
        };
        // Whoever has the key has to get up, and so has whoever has begun to.
        let up = has
            || match self.leads.climb {
                Climb::Unseen(since) => (crown || springs) && since > STANDS,
                Climb::Tries(_) => true,
                Climb::Done => false,
            };
        if left {
            Next::Left
        } else if !has && key {
            Next::Hangs
        } else if !up {
            if self.used == [false; 3] {
                Next::Wheels
            } else if self.used[Bay::Tower as usize] {
                Next::Throw
            } else {
                Next::Key
            }
        } else {
            match (crown, down) {
                (true, true) => Next::Rests,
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

    /// What the goggles do, said the first time that it matters: of each of these once, and never in the place of the
    /// line for what there is to do.
    pub(super) fn tells(&mut self, aside: Next) -> Option<&'static str> {
        let (index, says) = match aside {
            Next::Looks if self.bed_has_gone() => {
                (2, "It goes back where it came from, without us on it.")
            }
            Next::Looks => (1, "It all goes back where it came from."),
            _ => (0, "It only runs back with us in the picture."),
        };
        let told = &mut self.leads.told[index];
        (!std::mem::replace(told, true)).then_some(says)
    }

    /// The line for what there is to do next: what it is about, and not how it is done.
    pub(super) fn says(&self, hold: bool) -> &'static str {
        let leads = &self.leads;
        match self.next {
            Next::Wheels => "The way out is up in the picture.",
            Next::Key => "The slide is chained up. The lifeguard gets the key.",
            // Two turns are not all of it: an ice cream falls, and both arms go up for nothing yet.
            Next::Throw => "The throw comes late. Wind the right wheel to its very end.",
            Next::Hangs => "There hangs the key, for whoever takes it.",
            Next::Left => "The key is still where we put it down.",
            // These two are no task ([`Self::aside`]).
            Next::Looks | Next::Outside => "",
            Next::Neither | Next::Splash if self.hangs_long() => {
                "Turn the middle wheel on, and the airbed up there comes down."
            }
            Next::Splash if matches!(leads.climb, Climb::Tries(since) if since > TRIES) => {
                "It ends a long way under the deck."
            }
            Next::Neither | Next::Splash if self.unlocked => {
                "The chain is off. Up again, by way of the sun deck."
            }
            Next::Neither | Next::Splash if hold => {
                "Up to the chain on the tower, by way of the sun deck."
            }
            Next::Neither | Next::Splash => "The chain is up there, by way of the sun deck.",
            Next::Airbed | Next::Rests => "That airbed on the pool came down from the sun deck.",
            Next::Aboard if leads.waits > WAITS || leads.leaps >= LEAPS => {
                "It goes back up when time runs back."
            }
            Next::Aboard => "This came from up there.",
            Next::Flies => "It goes back where it came from.",
            Next::Rises => "It falls back up.",
            Next::Stair if self.unlocked => "What hangs there goes up to the slide.",
            Next::Stair => "What hangs there goes up to the chain.",
            Next::Gust if hold || self.unlocked => {
                "One floor up from here, but the wind has gone by."
            }
            Next::Calm if hold || self.unlocked => {
                "One floor up from here, but there is no wind yet."
            }
            Next::Gust | Next::Calm => "The chain is one floor up from here.",
            Next::Lock => "A key, and the chain it belongs to.",
            Next::Fetch => "Somebody had a key to this chain.",
            Next::Dry => "The slide ran earlier.",
            Next::Early => "The slide runs a little later.",
            Next::Open => "The slide is open.",
        }
    }

    /// Whether the airbed had come down, and has gone back up with nobody on it because somebody looks.
    fn bed_has_gone(&self) -> bool {
        matches!(self.glances[Bay::Deck as usize], Glance::From(to) if Self::lies_at(to))
    }

    /// Whether the airbed has hung in the air for long, and does so now, and nobody has got up on the deck.
    fn hangs_long(&self) -> bool {
        self.leads.hung > HANGS && self.leads.climb != Climb::Done && self.bed_hangs()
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
                (take::CROWN, gust::DOWN, Next::Rests),
            ] {
                let mut room = room([pool, deck, tower], FLOOR);
                room.loans.key = Whose::Kept;
                room.next = room.next(true);
                assert_eq!(room.next, next, "{tower}, {pool}, {deck}");
                let says = room.says(true);
                assert!(!says.contains("slide"), "{says}");
                let [first, thing, plainly] = room.next.hints();
                assert_ne!(first, says);
                // The thing and what is done with it, and then with which hand.
                assert!(thing.contains("airbed") && thing.contains("V is pressed"));
                assert!(plainly.contains("airbed") && plainly.contains("press V"));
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
        // With the padlock open there is one thing to do, whatever the water does.
        room.unlocked = true;
        for (at, dropped) in [(take::LONG, 1.0), (0.5, 1.0), (tower::WATER, 0.0)] {
            room.reels[2] = Reel::at(at);
            room.dropped = dropped;
            room.next = room.next(false);
            assert_eq!(room.next, Next::Open, "{at}");
            assert_eq!(room.says(false), "The slide is open.");
        }
        // And whoever has fallen down again has to get up again.
        room.feet = Some(FLOOR);
        assert_eq!(room.next(false), Next::Splash);
    }

    #[test]
    fn a_key_that_hangs_there_is_said_to_and_only_where_one_reaches_it() {
        for (at, next) in [
            (tower::REACHED, Next::Hangs),
            (take::LONG, Next::Hangs),
            (tower::MOMENTS[1], Next::Throw),
            (tower::MOMENTS[2], Next::Throw),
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
            Next::Throw,
            Next::Hangs,
            Next::Left,
            Next::Looks,
            Next::Outside,
            Next::Neither,
            Next::Splash,
            Next::Airbed,
            Next::Rests,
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
    fn whoever_is_on_the_airbed_is_told_to_press_the_key_and_whoever_looks_from_outside_to_go_in() {
        let mut room = room([13.0, gust::DOWN, tower::WATER], FLOOR);
        room.feet = Some(room.bed().position);
        room.next = room.next(true);
        assert_eq!(room.next, Next::Aboard);
        assert_eq!(room.says(true), "This came from up there.");
        assert!(room.next.hints()[1].starts_with("Press V"));
        room.feet = Some(FLOOR);
        let before = room.next(true);
        room.looks_beside = true;
        assert_eq!(room.aside(), Some(Next::Outside));
        assert_eq!(room.next(true), before, "that is not what there is to do");
        // It is said once.
        assert!(
            room.tells(Next::Outside)
                .is_some_and(|says| says.contains("in the picture"))
        );
        assert_eq!(room.tells(Next::Outside), None);
    }

    #[test]
    fn the_line_stays_while_somebody_only_looks_back() {
        for (at, next) in [
            (gust::DOWN, Next::Airbed),
            (gust::MOMENTS[0], Next::Neither),
        ] {
            let mut room = room([take::MOMENTS[0], at, take::LONG], FLOOR);
            room.loans.key = Whose::Kept;
            assert_eq!(room.next(true), next);
            // It is on its way back, and was there a moment ago.
            room.glances[Bay::Deck as usize] = Glance::From(room.reels[1].turned());
            room.reels[1] = Reel::at(at * 0.6);
            assert_eq!(room.next(true), next, "{at}");
        }
        // The key as well, while nobody has it.
        let mut room = room([take::MOMENTS[0], gust::MOMENTS[0], take::LONG], FLOOR);
        room.glances[Bay::Tower as usize] = Glance::From(take::LONG);
        room.reels[2] = Reel::at(5.0);
        assert_eq!(room.next(false), Next::Hangs);
    }

    #[test]
    fn a_leap_changes_nothing_of_what_there_is_to_do() {
        let mut room = room([take::CROWN, gust::DOWN, tower::WATER], FLOOR);
        room.leads.climb = Climb::Tries(0.0);
        let lump = take::clot(2, take::CROWN).unwrap_or_default();
        for feet in [stand(Bay::Pool), lump, lump + Vec3::Y * 0.6] {
            room.feet = Some(feet);
            room.next = room.next(false);
            assert_eq!(room.next, Next::Rests, "{feet}");
        }
        // Nor does one on the airbed, or on the deck.
        let bed = room.bed().position;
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
