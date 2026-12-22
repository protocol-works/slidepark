//! Where each way out of a building leads: pure state, no engine types.
//!
//! The park has a map: the first ride in [`LINKS`] to leave a zone is the one its signs name.
//! A [`Route`] is what the ways out really do at this point of the game. On the first lap that is
//! what the map says. Once the tram has gone back up the hill the observatory's slide leads to the
//! Landing Hall instead, and the hall's nine mouths lead on only to whoever picks the right one:
//! see [`Hunt`].

use crate::goggles::View;
use crate::hud_state::{Chapter, STOP_COUNT};
use crate::links::{
    AWAY, BACK, DOWN, EVENING, LATE_TRAM, LINKS, MATINEE, ONWARD, RETURN, RIGHT, ROUND, TRAM,
};
use crate::zones::{
    CUTTING, DEEP_SKY, DEPOT, GREENHOUSE, HALL, HOUSE, LAST_DOOR, MINIATURE, OBSERVATORY, TERMINUS,
    YOUS,
};

/// Slide mouths in the Landing Hall.
pub const MOUTHS: usize = 9;
/// Wrong picks in a row after which the hall is kinder.
const PATIENCE: u8 = 2;

/// Where the player is in the story, and so which ride each way out leads to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    /// Every way out leads where the park's map says.
    #[default]
    Park,
    /// The second lap: the first slide leads under the hill, and the hall has the player until
    /// four right mouths are found.
    Astray(Hunt),
    /// Out again by the last of them, and the map is right. `looked` is how long, in
    /// milliseconds, the player has looked at the greenhouse through the goggles since.
    Home {
        /// Milliseconds.
        looked: u32,
    },
    /// The third lap: the goggles have the lens of 1936, and the picture house has the player
    /// until its three lost reels are back.
    Summer {
        /// Reels brought back so far.
        reels: u8,
    },
    /// The last lap: the film is over, and the picture house has let the player out to the depot, where
    /// the late tram goes up to Terminus. Three rooms are reached from there, and then the last door.
    Late {
        /// Constellations lit so far, one in each of the three rooms.
        lit: u8,
        /// Whether the diamond is in the goggles, which is found on the first visit to Terminus.
        diamond: bool,
    },
}

/// The constellations, and so the rooms of the last lap between the first visit to Terminus and the last
/// door.
pub const CONSTELLATIONS: usize = RETURN.len();

/// The film's lost reels, and so the rooms of the third lap besides the picture house.
pub const REELS: usize = AWAY.len();

/// How long the last look through the goggles takes, in milliseconds.
const LAST_LOOK: u32 = 13_000;

/// The search for the right mouths of the Landing Hall.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hunt {
    /// What the choices are hashed from.
    seed: u32,
    /// Right mouths found so far.
    found: u8,
    /// Times a mouth has been taken, right or wrong. The right mouth moves with every one, so
    /// ruling mouths out gets nobody anywhere.
    taken: u8,
    /// Wrong mouths since the last right one.
    missed: u8,
}

/// What the hall has to say about its right mouth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clue {
    /// Which of the four choices this is, from `0`.
    pub pick: usize,
    /// The right mouth, an index into the hall's ways out.
    pub mouth: usize,
    /// Whether the player has missed often enough to be given a plainer hint.
    pub mercy: bool,
}

/// A well-mixed hash of two numbers.
fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9e37_79b1) ^ b.wrapping_mul(0x85eb_ca77) ^ 0x5bd1_e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

impl Hunt {
    /// A search whose mouths follow from `seed`.
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    /// The right mouth now. It is never the one that was right a moment ago.
    fn right(self) -> usize {
        let mut mouth = hash(self.seed, 0) as usize % MOUTHS;
        for turn in 1..=u32::from(self.taken) {
            // One of the other eight.
            mouth = (mouth + 1 + hash(self.seed, turn) as usize % (MOUTHS - 1)) % MOUTHS;
        }
        mouth
    }

    /// What the hall asks for now: the same thing every time, but it keeps count.
    fn objective(self) -> &'static str {
        match (self.missed, self.clue().pick) {
            (0, 0) => "Nine slides. One of them is open today.",
            (0, 1) => "Nine slides again. A different one is open.",
            (0, 2) => "Nine slides. Nothing to tell them apart today.",
            (0, _) => "Nine slides. The last one to find.",
            _ => "Round again. Now a different slide is open.",
        }
    }

    /// What the hall shows now.
    pub fn clue(self) -> Clue {
        Clue {
            pick: usize::from(self.found).min(RIGHT.len() - 1),
            mouth: self.right(),
            mercy: self.missed >= PATIENCE,
        }
    }

    /// The ride behind mouth `exit` of the hall.
    fn behind(self, exit: usize) -> usize {
        let clue = self.clue();
        if exit == clue.mouth {
            RIGHT[clue.pick]
        } else {
            ROUND
        }
    }
}

/// A place in the story to start from, for looking at it without playing what comes before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Later {
    /// The second lap, with so many of the hall's right mouths found.
    LapTwo(u8),
    /// The third lap, with so many reels brought back.
    Summer(u8),
    /// The last lap, with so many constellations lit.
    Late(u8),
}

impl Later {
    /// The room it starts in: the last slide of the second lap ends in the greenhouse, and the reels
    /// are brought to the picture house, where the last lap begins; whoever has lit something is back at
    /// Terminus.
    pub fn starts_in(self) -> usize {
        match self {
            Self::LapTwo(found) if usize::from(found) >= RIGHT.len() => GREENHOUSE,
            Self::LapTwo(_) => OBSERVATORY,
            Self::Summer(_) | Self::Late(0) => HOUSE,
            Self::Late(_) => TERMINUS,
        }
    }
}

impl Route {
    /// The route of a game that starts at `later`.
    pub fn later(later: Later) -> Self {
        match later {
            Later::LapTwo(found) => Self::lap_two(found),
            Later::Summer(reels) => Self::Summer {
                reels: reels.min(REELS as u8),
            },
            Later::Late(lit) => Self::late(lit),
        }
    }

    /// The last lap with `lit` constellations. The first of them is not lit without the diamond.
    pub fn late(lit: u8) -> Self {
        Self::Late {
            lit: lit.min(CONSTELLATIONS as u8),
            diamond: lit > 0,
        }
    }

    /// The route of a game that starts in `zone`: as early in the story as it can be there.
    pub fn starting(zone: usize) -> Self {
        match zone {
            0..STOP_COUNT => Self::Park,
            STOP_COUNT..HOUSE => Self::lap_two(0),
            // The rooms of the film come in the order of their reels.
            HOUSE..=MINIATURE => Self::Summer {
                reels: (zone.saturating_sub(HOUSE + 1) as u8).min(REELS as u8),
            },
            // And the others in that of the sky.
            DEEP_SKY => Self::Late {
                lit: 0,
                diamond: true,
            },
            CUTTING => Self::late(1),
            YOUS => Self::late(2),
            LAST_DOOR => Self::late(3),
            _ => Self::late(0),
        }
    }

    /// This route for a player put straight into `zone`, or where the story has to be for that.
    pub fn moved_to(self, zone: usize) -> Self {
        let there = Self::starting(zone);
        match there {
            Self::Astray(_) if !matches!(self, Self::Astray(_)) => there,
            // The last lap goes through three rooms at more than one point of the story.
            _ if self.is_late() && [HOUSE, DEPOT, TERMINUS].contains(&zone) => self,
            Self::Summer { .. } | Self::Late { .. } => there,
            _ => self,
        }
    }

    /// The second lap with `found` of the right mouths already behind the player, or with all of
    /// them the end of it.
    pub fn lap_two(found: u8) -> Self {
        if usize::from(found) >= RIGHT.len() {
            return Self::Home { looked: 0 };
        }
        Self::Astray(Hunt {
            found,
            taken: found,
            ..Hunt::new(1988)
        })
    }

    /// Whether the way out `exit` of `zone` leads anywhere now.
    pub fn opens(self, zone: usize, exit: usize) -> bool {
        self.leads(zone, exit).is_some()
    }

    /// The ride (an index into [`LINKS`]) that the way out `exit` of `zone` leads to, or `None`
    /// when nothing leaves that zone there now.
    pub fn leads(self, zone: usize, exit: usize) -> Option<usize> {
        match self {
            Self::Astray(_) if zone == OBSERVATORY => Some(DOWN),
            Self::Astray(hunt) if zone == HALL => Some(hunt.behind(exit)),
            Self::Summer { .. } if zone == GREENHOUSE => Some(MATINEE),
            Self::Summer { reels } if zone == HOUSE => {
                AWAY.get(usize::from(reels).min(REELS - 1)).copied()
            }
            Self::Late { .. } if zone == HOUSE => Some(EVENING),
            Self::Late { .. } if zone == DEPOT => Some(LATE_TRAM),
            // Of its ways out one is open at a time.
            Self::Late { lit, .. } if zone == TERMINUS => ONWARD
                .get(exit)
                .copied()
                .filter(|_| exit == usize::from(lit)),
            _ => on_the_map(zone),
        }
    }

    /// The story moves on: the player is on `link` and can no longer see the room it left.
    /// `clock` is the number of ticks the game has run, which seeds the second lap.
    pub fn ridden(&mut self, link: usize, clock: u32) {
        *self = match *self {
            Self::Park | Self::Home { .. } if link == TRAM => Self::Astray(Hunt::new(clock)),
            Self::Astray(hunt) if link == ROUND => Self::Astray(Hunt {
                taken: hunt.taken.saturating_add(1),
                missed: hunt.missed.saturating_add(1),
                ..hunt
            }),
            Self::Astray(hunt) if RIGHT.contains(&link) => {
                if usize::from(hunt.found) + 1 >= RIGHT.len() {
                    Self::Home { looked: 0 }
                } else {
                    Self::Astray(Hunt {
                        found: hunt.found + 1,
                        taken: hunt.taken.saturating_add(1),
                        missed: 0,
                        ..hunt
                    })
                }
            }
            Self::Summer { reels } if BACK.contains(&link) => Self::Summer {
                reels: (reels + 1).min(REELS as u8),
            },
            Self::Late { lit, .. } if RETURN.contains(&link) => Self::late(lit + 1),
            same => same,
        };
    }

    /// The lens of 1936 is in the goggles: the third lap begins.
    pub fn fit_lens(&mut self) {
        if !self.summer() {
            *self = Self::Summer { reels: 0 };
        }
    }

    /// The film is over and the lights are up again: the last lap begins.
    pub fn film_over(&mut self) {
        *self = Self::late(0);
    }

    /// The diamond is in the goggles. Returns whether it was not before.
    pub fn fit_diamond(&mut self) -> bool {
        match self {
            Self::Late { diamond, .. } if !*diamond => {
                *diamond = true;
                true
            }
            _ => false,
        }
    }

    /// What the goggles have to show in `zone` besides the park as it is, in the order a switch goes
    /// through it.
    pub fn views(self, zone: usize) -> &'static [View] {
        match self {
            Self::Summer { .. } => &[View::Film],
            Self::Late { .. } if zone == DEPOT => &[View::Film, View::Then],
            Self::Late { diamond: true, .. } if zone >= TERMINUS => &[View::Beside],
            // The show is over, and what the goggles are to show next has yet to be found.
            Self::Late { .. } => &[],
            _ => &[View::Then],
        }
    }

    /// Whether the picture stays on for a ride on `link`: the film of the third lap runs on by itself, and
    /// the last ride of all is one through the diamond.
    pub fn runs_on(self, link: usize) -> bool {
        self.summer() || self.is_late() && ONWARD.last() == Some(&link)
    }

    /// Whether this is the last lap.
    pub fn is_late(self) -> bool {
        matches!(self, Self::Late { .. })
    }

    /// Constellations lit so far.
    pub fn lit(self) -> u8 {
        match self {
            Self::Late { lit, .. } => lit,
            _ => 0,
        }
    }

    /// Whether this is the third lap, when the goggles show the summer of 1936.
    pub fn summer(self) -> bool {
        matches!(self, Self::Summer { .. })
    }

    /// Reels brought back so far.
    pub fn reels(self) -> u8 {
        match self {
            Self::Summer { reels } => reels,
            Self::Late { .. } => REELS as u8,
            _ => 0,
        }
    }

    /// Whether the game has said goodbye, a little early.
    pub fn farewell(self) -> bool {
        self.chapter().0 == Chapter::Farewell
    }

    /// Whether the park has stopped keeping to its map.
    pub fn astray(self) -> bool {
        matches!(self, Self::Astray(_))
    }

    /// What the hall shows, while the player is looking for its right mouths.
    pub fn clue(self) -> Option<Clue> {
        match self {
            Self::Astray(hunt) => Some(hunt.clue()),
            _ => None,
        }
    }

    /// Whether the player has been under the hill and out again.
    pub fn home(self) -> bool {
        matches!(self, Self::Home { .. })
    }

    /// The player has looked at `zone` through the goggles for another `seconds`.
    pub fn look(&mut self, zone: usize, seconds: f32) {
        if let (Self::Home { looked }, GREENHOUSE) = (self, zone) {
            *looked = looked.saturating_add((seconds * 1000.0).round() as u32);
        }
    }

    /// Whether the player is home: until they have found the lens, the way out of the greenhouse is
    /// shut.
    pub fn last_look(self) -> bool {
        self.home()
    }

    /// How far the story has come, and how many of the hall's right mouths are found, or constellations
    /// lit.
    pub fn chapter(self) -> (Chapter, u8) {
        match self {
            Self::Park => (Chapter::Park, 0),
            Self::Astray(hunt) => (Chapter::Astray, hunt.found),
            Self::Home { looked } if looked < LAST_LOOK => (Chapter::Home, 0),
            Self::Home { .. } => (Chapter::Farewell, 0),
            Self::Summer { reels } => (Chapter::Summer, reels),
            Self::Late { lit, .. } => (Chapter::Late, lit),
        }
    }

    /// What there is to do in `zone` where the story has more to say than the room.
    pub fn objective(self, zone: usize) -> Option<&'static str> {
        if let (Self::Astray(hunt), HALL) = (self, zone) {
            return Some(hunt.objective());
        }
        match self.chapter().0 {
            Chapter::Home if zone == GREENHOUSE => Some("Put the goggles on for one last look."),
            Chapter::Farewell if zone == GREENHOUSE => Some("Stay as long as you like."),
            Chapter::Summer if zone == GREENHOUSE => {
                Some("Season 1936. What you hold keeps its colour.")
            }
            _ => None,
        }
    }
}

/// The ride the park's own map shows leaving `zone`, whatever the way out really does.
pub fn on_the_map(zone: usize) -> Option<usize> {
    LINKS.iter().position(|link| link.from == zone)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::ZONES;

    /// Takes `exit` of `zone` and returns the zone it leads to.
    fn take(route: &mut Route, zone: usize, exit: usize) -> usize {
        let link = route.leads(zone, exit).expect("a way on");
        assert_eq!(LINKS[link].from, zone, "the ride leaves the room it is in");
        route.ridden(link, 4321);
        LINKS[link].to
    }

    /// A route that has just reached the hall for the first time.
    fn in_the_hall(seed: u32) -> Route {
        let mut route = Route::Park;
        route.ridden(TRAM, seed);
        assert_eq!(take(&mut route, OBSERVATORY, 0), HALL);
        route
    }

    #[test]
    fn the_first_lap_is_the_loop_on_the_map() {
        let mut route = Route::Park;
        let (mut zone, mut visited) = (0, Vec::new());
        for _ in 0..STOP_COUNT {
            assert_eq!(route.leads(zone, 0), on_the_map(zone));
            assert!(!route.astray());
            visited.push(zone);
            zone = take(&mut route, zone, 0);
        }
        assert_eq!(visited, [0, 1, 2, 3]);
        assert_eq!(zone, OBSERVATORY, "the tram returns to the first building");
        assert!(
            route.astray(),
            "and from then on the park does not keep to it"
        );
    }

    #[test]
    fn four_right_mouths_lead_through_every_room_and_out() {
        for seed in 0..200 {
            let mut route = in_the_hall(seed);
            let mut rooms = Vec::new();
            for pick in 0..RIGHT.len() {
                let clue = route.clue().expect("the hall has a clue");
                assert_eq!(clue.pick, pick);
                let room = take(&mut route, HALL, clue.mouth);
                rooms.push(room);
                if room != GREENHOUSE {
                    assert_eq!(take(&mut route, room, 0), HALL);
                }
            }
            let last = rooms.pop();
            assert_eq!(last, Some(GREENHOUSE));
            assert_eq!(route, Route::Home { looked: 0 });
            // Every room under the hill is on the way, and none twice.
            rooms.sort_unstable();
            let under: Vec<usize> = (HALL + 1..HOUSE).collect();
            assert_eq!(rooms, under);
        }
    }

    #[test]
    fn a_wrong_mouth_costs_only_the_ride_and_never_counts() {
        let mut route = in_the_hall(7);
        for misses in 1..=5 {
            let clue = route.clue().expect("a clue");
            for exit in (0..MOUTHS).filter(|exit| *exit != clue.mouth) {
                assert_eq!(route.leads(HALL, exit), Some(ROUND));
            }
            assert_eq!(take(&mut route, HALL, (clue.mouth + 1) % MOUTHS), HALL);
            let now = route.clue().expect("a clue");
            assert_eq!(now.pick, 0);
            assert_ne!(now.mouth, clue.mouth, "ruling a mouth out tells nothing");
            assert_eq!(now.mercy, misses >= 2);
        }
        let clue = route.clue().expect("a clue");
        take(&mut route, HALL, clue.mouth);
        let now = route.clue().expect("a clue");
        assert!(now.pick == 1 && !now.mercy);
    }

    #[test]
    fn the_right_mouth_is_never_the_same_twice_running_and_favours_none() {
        let mut seen = [0u32; MOUTHS];
        for seed in 0..900 {
            let mut route = in_the_hall(seed);
            let mut last = None;
            while let Some(clue) = route.clue() {
                assert_ne!(last, Some(clue.mouth));
                last = Some(clue.mouth);
                seen[clue.mouth] += 1;
                route.ridden(RIGHT[clue.pick], 0);
            }
        }
        // 3600 choices over nine mouths: about 400 each.
        assert!(seen.iter().all(|n| (300..500).contains(n)), "{seen:?}");
    }

    #[test]
    fn the_last_look_is_had_in_the_greenhouse_and_the_tram_starts_another_lap() {
        let mut route = Route::Home { looked: 0 };
        route.look(OBSERVATORY, 60.0);
        assert_eq!(route.chapter().0, Chapter::Home);
        assert!(route.objective(GREENHOUSE).is_some() && route.objective(HALL).is_none());
        for _ in 0..60 * 14 {
            route.look(GREENHOUSE, 1.0 / 60.0);
        }
        assert_eq!(route.chapter().0, Chapter::Farewell);
        assert!(route.home() && route.objective(GREENHOUSE).is_some());
        route.ridden(TRAM, 5);
        assert!(route.astray());
        // Nobody on the first lap has anything to look at.
        let mut route = Route::Park;
        route.look(GREENHOUSE, 60.0);
        assert_eq!(route, Route::Park);
    }

    #[test]
    fn the_halls_words_keep_count_and_notice_a_wrong_pick() {
        let said = |found, missed| {
            let hunt = Hunt {
                found,
                missed,
                ..Hunt::new(3)
            };
            Route::Astray(hunt).objective(HALL).expect("words")
        };
        let picks: Vec<_> = (0..RIGHT.len() as u8).map(|found| said(found, 0)).collect();
        for (k, words) in picks.iter().enumerate() {
            assert!(!picks[..k].contains(words), "'{words}' is said twice");
            assert_ne!(*words, said(k as u8, 1), "a wrong pick goes unnoticed");
        }
        // Elsewhere under the hill the rooms speak for themselves.
        assert_eq!(Route::Astray(Hunt::new(3)).objective(GREENHOUSE), None);
    }

    #[test]
    fn the_last_lap_goes_up_by_tram_and_out_and_back_three_times() {
        let mut route = Route::Summer { reels: 3 };
        route.film_over();
        assert_eq!(route, Route::later(Later::Late(0)));
        assert_eq!((route.reels(), route.lit()), (3, 0));
        assert!(route.views(HOUSE).is_empty());
        assert_eq!(take(&mut route, HOUSE, 0), DEPOT);
        assert_eq!(route.views(DEPOT), [View::Film, View::Then]);
        assert_eq!(take(&mut route, DEPOT, 0), TERMINUS);
        // There is nothing to be seen of the world next door before the diamond is found, once.
        assert!(route.views(TERMINUS).is_empty());
        assert!(route.fit_diamond() && !route.fit_diamond());
        for (lit, room) in [DEEP_SKY, CUTTING, YOUS].into_iter().enumerate() {
            assert_eq!(route.chapter(), (Chapter::Late, lit as u8));
            for exit in 0..ONWARD.len() {
                assert_eq!(route.opens(TERMINUS, exit), exit == lit);
            }
            assert_eq!(route, Route::starting(room), "as if one started there");
            assert_eq!(take(&mut route, TERMINUS, lit), room);
            assert_eq!(route.views(room), [View::Beside]);
            assert!(!route.runs_on(ONWARD[lit]));
            assert_eq!(take(&mut route, room, 0), TERMINUS);
        }
        assert!(route.runs_on(ONWARD[3]));
        assert_eq!(take(&mut route, TERMINUS, 3), LAST_DOOR);
        assert_eq!(route, Route::starting(LAST_DOOR));
        assert_eq!(route.leads(LAST_DOOR, 0), None);
    }

    #[test]
    fn who_is_moved_about_on_the_last_lap_stays_on_it() {
        let route = Route::late(2);
        for zone in [HOUSE, DEPOT, TERMINUS] {
            assert_eq!(route.moved_to(zone), route);
        }
        assert_eq!(route.moved_to(LAST_DOOR), Route::late(3));
        assert_eq!(Route::Park.moved_to(TERMINUS), Route::late(0));
        assert_eq!(Route::Park.moved_to(HOUSE), Route::Summer { reels: 0 });
    }

    #[test]
    fn every_zone_has_a_way_on_that_leaves_it() {
        // The last door is the end.
        assert_eq!(LAST_DOOR + 1, ZONES.len());
        for zone in 0..LAST_DOOR {
            for route in [
                Route::Park,
                Route::Astray(Hunt::new(3)),
                Route::Home { looked: 0 },
            ] {
                let link = route.leads(zone, 0).expect("a way on");
                assert_eq!(LINKS[link].from, zone);
                assert!(LINKS[link].to < ZONES.len());
            }
        }
    }
}
