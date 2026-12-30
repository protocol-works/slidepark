//! What the player is told about their hands, and when: the words on the prompt's cap, and the three
//! things the summer of 1936 asks of them that nothing before it did. Each is told while it is of
//! use, until it has been done once.

use slidepark::game::Game;
use slidepark::interact::Target;
use slidepark::interact::film::Year;
use slidepark::zones::HOUSE;

use super::GrabButton;

/// What the hand has to do for what the prompt says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cue {
    /// Take hold of it, with either button.
    #[default]
    Grab,
    /// Bring the thing in the hand to it.
    Touch,
    /// Pull the trigger: the grip holds the thing.
    Trigger,
    /// Squeeze the grip: the trigger holds the thing.
    Grip,
    /// Hold the thing up to it.
    HoldUp,
    /// Throw the thing at it.
    Throw,
}

impl Cue {
    /// The word on the cap.
    pub const fn word(self) -> &'static str {
        match self {
            Self::Grab => "GRAB",
            Self::Touch => "TOUCH",
            Self::Trigger => "TRIGGER",
            Self::Grip => "GRIP",
            Self::HoldUp => "HOLD UP",
            Self::Throw => "THROW",
        }
    }

    /// The button that uses what `holds` holds.
    pub(super) const fn other(holds: GrabButton) -> Self {
        match holds {
            GrabButton::Grip => Self::Trigger,
            GrabButton::Trigger => Self::Grip,
        }
    }

    /// What somebody has to do about `target` who only looks at it, with something in a hand or not.
    pub(super) const fn looking_at(target: Target, holding: bool) -> Self {
        match target {
            Target::Swap(_) => Self::HoldUp,
            Target::Mark(_) => Self::Throw,
            Target::Item(_) | Target::Spot(_) | Target::Cradle(_) if holding => Self::Touch,
            _ => Self::Grab,
        }
    }
}

/// What a hand holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Holding {
    pub item: usize,
    pub button: GrabButton,
}

/// What there is to learn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lesson {
    /// A hand at the brow switches the goggles.
    Goggles = 0,
    /// The other button passes colour on.
    Colour = 1,
    /// A thing held up to its double changes places with it.
    Cover = 2,
}

/// What the player has learnt so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Lessons {
    learnt: u8,
}

impl Lessons {
    /// The player has done it.
    pub fn learn(&mut self, lesson: Lesson) {
        self.learnt |= 1 << lesson as u8;
    }

    fn knows(self, lesson: Lesson) -> bool {
        self.learnt & (1 << lesson as u8) != 0
    }

    /// What to tell a player in `zone` who has this in their hands and looks at `target`.
    pub fn say(
        self,
        zone: usize,
        holding: Option<Holding>,
        target: Target,
        game: &Game,
    ) -> Option<&'static str> {
        let film = game.play().film(zone)?;
        if let Some(Holding { item, button }) = holding
            && film.year() == Year::Film
        {
            if film.has_colour(item) && !self.knows(Lesson::Colour) {
                let set = game.world.zone(zone)?.zone.gameplay.film.as_ref()?;
                let bags = zone == HOUSE && !game.play().vr_is_step_done(zone, 0);
                return match button {
                    _ if set.spots.is_empty() => None,
                    GrabButton::Grip if bags => {
                        Some("Touch the sandbags with it and pull the trigger: they take its colour")
                    }
                    GrabButton::Trigger if bags => {
                        Some("Touch the sandbags with it and squeeze the grip: they take its colour")
                    }
                    GrabButton::Grip => {
                        Some("Touch something grey with it and pull the trigger: that takes its colour")
                    }
                    GrabButton::Trigger => {
                        Some("Touch something grey with it and squeeze the grip: that takes its colour")
                    }
                };
            }
            if matches!(target, Target::Swap(_))
                && !film.has_colour(item)
                && !self.knows(Lesson::Cover)
            {
                return Some("Hold it up at arm's length, so that it covers the other");
            }
        }
        // The lens put them on by itself: the picture house is the first place to take them off. By the last lap
        // whoever has come that far knows, and there is not everywhere something to see through them.
        let summer = game.route().summer();
        (summer && zone >= HOUSE && !self.knows(Lesson::Goggles)).then_some(match film.year() {
            Year::Today if holding.is_some() => {
                "Raise it to your brow and press the other button: it comes along to 1936"
            }
            Year::Today => "Raise a hand to your brow and press its trigger: the goggles go on",
            Year::Film | Year::Then | Year::Beside => {
                "Raise a hand to your brow and press its trigger: the goggles come off"
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lesson_is_told_until_it_is_learnt() {
        let mut lessons = Lessons::default();
        assert!(!lessons.knows(Lesson::Colour));
        lessons.learn(Lesson::Colour);
        lessons.learn(Lesson::Cover);
        assert!(lessons.knows(Lesson::Colour) && lessons.knows(Lesson::Cover));
        assert!(!lessons.knows(Lesson::Goggles));
    }

    #[test]
    fn the_cap_names_the_button_that_does_not_hold() {
        assert_eq!(Cue::other(GrabButton::Grip).word(), "TRIGGER");
        assert_eq!(Cue::other(GrabButton::Trigger).word(), "GRIP");
        assert_eq!(Cue::looking_at(Target::Spot(0), true), Cue::Touch);
        assert_eq!(Cue::looking_at(Target::Item(0), false), Cue::Grab);
    }
}
