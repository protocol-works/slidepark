//! What the hint key says in a room that has something to say about the state it is in
//! ([`super::film::Acts::hints`]): three lines, each plainer than the one before, and one more of them
//! with every press. What somebody has read already is passed over: after a step forward the first line is one that
//! says something new. A room that has none keeps its labels on the things that wait for the player.

use super::Play;
use crate::hud_state::HintLine;

/// The three lines for one state of a room, the plainest last.
pub type Set = [&'static str; 3];

/// Seconds a line stays up.
const STAYS: f32 = 14.0;
/// Seconds somebody is in such a room before they are told that there is a key, seconds they are told so,
/// and seconds until they are told again.
const OFFERS: f32 = 60.0;
const OFFERED: f32 = 12.0;
const AGAIN: f32 = 90.0;

/// The lines somebody has read, the latest [`READ`] of them.
const READ: usize = 24;

/// The line that was last asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Hint {
    /// Nobody has asked about what is going on now.
    #[default]
    Quiet,
    /// Line `level` of the set `of`, and seconds it is still up. At zero it is gone, and the next press
    /// goes on from there.
    Asked { of: Set, level: usize, left: f32 },
}

/// The hint key, as one player uses it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hints {
    hint: Hint,
    /// What the room the player is in would say.
    has: Option<Set>,
    /// Seconds in such rooms without the key; none for somebody who knows it.
    without: Option<f32>,
    /// Whether nobody is told of the key where the player is now ([`super::film::Acts::unoffered`]).
    unoffered: bool,
    /// What they have read, and how much that is.
    read: [&'static str; READ],
    count: usize,
}

impl Hints {
    /// For somebody who has never used the key.
    pub(super) fn new() -> Self {
        Self { without: Some(0.0), ..Self::default() }
    }

    /// The key: the next plainer line about what is going on now. Returns whether there is one.
    pub(super) fn ask(&mut self) -> bool {
        let Some(of) = self.has else {
            return false;
        };
        let from = match self.hint {
            Hint::Asked { of: last, level, .. } if last == of => level + 1,
            _ => 0,
        };
        // The plainest is always there to be read again.
        let level = (from..of.len()).find(|k| !self.read.contains(&of[*k])).unwrap_or(of.len() - 1);
        if !self.read.contains(&of[level]) {
            self.read[self.count % READ] = of[level];
            self.count += 1;
        }
        self.hint = Hint::Asked { of, level, left: STAYS };
        self.without = None;
        true
    }

    /// Moves on by `dt` seconds in a room that has `has` to say, and in which nobody is told of the key if it is
    /// `unoffered`: those seconds do not count either.
    pub(super) fn step(&mut self, dt: f32, has: Option<Set>, unoffered: bool) {
        (self.has, self.unoffered) = (has, unoffered);
        if let Hint::Asked { of, left, .. } = &mut self.hint {
            *left = (*left - dt).max(0.0);
            if has != Some(*of) {
                self.hint = Hint::Quiet;
            }
        }
        if let Some(t) = self.without.as_mut().filter(|_| has.is_some() && !unoffered) {
            *t += dt;
            if *t > OFFERS + OFFERED + AGAIN {
                *t = OFFERS;
            }
        }
    }

    /// Off the feet: nothing is said, and there is nothing to ask.
    pub(super) fn hush(&mut self) {
        (self.has, self.hint) = (None, Hint::Quiet);
    }

    /// What there is to read now.
    pub(super) fn line(&self) -> Option<HintLine> {
        match self.hint {
            Hint::Asked { of, level, left } if left > 0.0 => Some(HintLine {
                says: of.get(level).copied().unwrap_or_default(),
                more: level + 1 < of.len(),
            }),
            _ => (self.has.and(self.without))
                .filter(|t| !self.unoffered && (OFFERS..OFFERS + OFFERED).contains(t))
                .map(|_| HintLine { says: "", more: true }),
        }
    }
}

impl Play {
    /// The hint key. Returns whether the room the player is in has an answer; if not, the key is for its
    /// labels.
    pub fn ask(&mut self) -> bool {
        self.hints.ask()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::game::Game;
    use crate::input::Input;
    use crate::world::{LoadOptions, World};
    use crate::zones::{HOUSE, OBSERVATORY};

    const FIRST: Set = ["Look about", "The lamp", "Take the lamp with E"];
    const THEN: Set = ["And now", "The door", "Open the door with E"];

    fn says(hints: &Hints) -> Option<&'static str> {
        hints.line().map(|line| line.says)
    }

    #[test]
    fn every_press_is_plainer_and_the_last_line_stays() {
        let mut hints = Hints::new();
        hints.step(0.1, Some(FIRST), false);
        assert_eq!(hints.line(), None, "nobody has asked");
        for (level, line) in [(0, FIRST[0]), (1, FIRST[1]), (2, FIRST[2]), (2, FIRST[2])] {
            assert!(hints.ask());
            hints.step(0.1, Some(FIRST), false);
            assert_eq!(hints.line(), Some(HintLine { says: line, more: level < 2 }));
        }
    }

    #[test]
    fn a_line_goes_after_a_while_and_the_next_press_goes_on_from_it() {
        let mut hints = Hints::new();
        hints.step(0.1, Some(FIRST), false);
        hints.ask();
        hints.step(STAYS - 0.5, Some(FIRST), false);
        assert_eq!(says(&hints), Some(FIRST[0]));
        hints.step(1.0, Some(FIRST), false);
        assert_eq!(hints.line(), None);
        hints.ask();
        assert_eq!(says(&hints), Some(FIRST[1]));
    }

    #[test]
    fn what_was_said_goes_when_it_is_done_and_the_count_begins_again() {
        let mut hints = Hints::new();
        hints.step(0.1, Some(FIRST), false);
        hints.ask();
        hints.ask();
        hints.step(0.1, Some(THEN), false);
        assert_eq!(hints.line(), None, "it is about something that is done");
        hints.ask();
        assert_eq!(says(&hints), Some(THEN[0]));
        hints.hush();
        assert_eq!(hints.line(), None);
        assert!(!hints.ask(), "there is nothing to ask on a ride");
    }

    /// After a step forward the first line is the first that says something new, and whoever has read them all gets the
    /// plainest.
    #[test]
    fn nobody_reads_a_line_twice_before_a_new_one() {
        const NEXT: Set = [FIRST[1], THEN[1], THEN[2]];
        let mut hints = Hints::new();
        let mut press = |of: Set| {
            hints.step(0.1, Some(of), false);
            assert!(hints.ask());
            says(&hints).expect("a line")
        };
        assert_eq!([press(FIRST), press(FIRST)], [FIRST[0], FIRST[1]]);
        assert_eq!([press(NEXT), press(NEXT)], [THEN[1], THEN[2]]);
        assert_eq!(press(FIRST), FIRST[2]);
        assert_eq!([press(NEXT), press(FIRST)], [THEN[2], FIRST[2]]);
    }

    #[test]
    fn somebody_who_does_not_know_the_key_is_told_of_it() {
        let mut hints = Hints::new();
        let mut told = [0; 2];
        for second in 0..600 {
            hints.step(1.0, Some(FIRST), false);
            let offers = hints.line().is_some_and(|line| line.says.is_empty());
            told[usize::from(second > 65)] += u32::from(offers);
            assert!(!offers || second > 50, "too soon");
        }
        assert!(told[0] > 0 && told[1] > 12, "{told:?}");
        hints.ask();
        for _ in 0..600 {
            hints.step(1.0, Some(FIRST), false);
            assert!(!hints.line().is_some_and(|line| line.says.is_empty()), "they know");
        }
        // In a room that has nothing to say nobody hears of it.
        let mut hints = Hints::new();
        for _ in 0..600 {
            hints.step(1.0, None, false);
            assert_eq!(hints.line(), None);
        }
    }

    /// Where a room keeps the offer to itself the key answers all the same, and the wait goes on elsewhere.
    #[test]
    fn a_room_can_leave_the_key_unoffered() {
        let mut hints = Hints::new();
        hints.step(OFFERS - 1.0, Some(FIRST), false);
        for _ in 0..600 {
            hints.step(1.0, Some(THEN), true);
            assert_eq!(hints.line(), None);
        }
        hints.step(0.5, Some(FIRST), false);
        assert_eq!(hints.line(), None, "the time in there did not count");
        hints.step(1.0, Some(FIRST), false);
        assert_eq!(says(&hints), Some(""));
        hints.step(1.0, Some(THEN), true);
        assert_eq!(hints.line(), None, "nor does it follow anybody in");
        assert!(hints.ask());
        assert_eq!(says(&hints), Some(THEN[0]));
    }

    /// From the room's machine to the HUD, and only there.
    #[test]
    fn a_room_with_something_to_say_answers_and_the_others_have_their_labels() {
        let start = |zone| {
            let world = World::load(&LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                only_zone: Some(zone),
                only_link: None,
                ..LoadOptions::default()
            })
            .expect("the zone builds");
            let mut game = Game::start_in_zone(world, zone).expect("starts");
            game.step(1.0 / 60.0, &Input::default());
            game
        };
        let mut plain = start(OBSERVATORY);
        assert!(!plain.ask() && plain.hud().hint.is_none());
        let mut game = start(HOUSE);
        let mut asked = |set: Option<Set>, press: bool| {
            let runtime = game.play_mut().zones[HOUSE].as_mut().expect("a runtime");
            runtime.film.as_mut().expect("a film set").acts.hints = set;
            game.step(1.0 / 60.0, &Input::default());
            let answers = press && game.ask();
            game.step(1.0 / 60.0, &Input::default());
            (answers, game.hud().hint.map(|line| line.says))
        };
        assert_eq!(asked(None, true), (false, None));
        for line in [FIRST[0], FIRST[1], FIRST[2], FIRST[2]] {
            assert_eq!(asked(Some(FIRST), true), (true, Some(line)));
        }
        assert_eq!(asked(Some(THEN), false), (false, None));
        assert_eq!(asked(Some(THEN), true), (true, Some(THEN[0])));
    }
}
