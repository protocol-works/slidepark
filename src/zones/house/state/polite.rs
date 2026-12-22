//! What comes of turning to one of the guests: they lift the hat, and there is something to be said
//! about them, by who they are and by what the player holds out.

use relic::prelude::*;

use super::*;
use crate::zones::guests::Style;
use crate::zones::house::premiere::visitor;

/// How near one has to be, how straight one has to look, and how long, in seconds.
const NEAR: f32 = 3.0;
const STRAIGHT: f32 = 0.94;
const LONG: f32 = 0.25;
/// How far below the hat the middle of a guest is, and how wide they are.
const CHEST: f32 = 0.33;
const WIDE: f32 = 0.42;

/// The guest the player has turned to: which one, those of opening night after the others, and for
/// how many seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meets(Option<(usize, f32)>);

impl Meets {
    /// The guest whose hat goes up for that.
    pub fn greets(self) -> Option<usize> {
        self.0.filter(|(_, t)| *t > LONG).map(|(who, _)| who)
    }
}

/// What `style` of guest it is, and what they make of the player with nothing to show.
fn manners(style: Style, who: usize) -> (&'static str, &'static str) {
    match style {
        Style::Child if who.is_multiple_of(2) => (
            "child",
            "It would like to know how you do that with your head",
        ),
        Style::Child => ("child", "Nobody has told it not to stare"),
        Style::Gown if who.is_multiple_of(2) => {
            ("lady", "She inclines the hat by exactly one inch")
        }
        Style::Gown => ("lady", "Pleased to meet you, say the gloves"),
        _ if who.is_multiple_of(2) => ("gentleman", "He lifts the hat. There is nothing under it"),
        _ => ("gentleman", "Good evening, says the hat"),
    }
}

impl House {
    /// Finds whoever the player has turned to.
    pub(super) fn meet(&mut self, dt: f32, facts: &Facts<'_>) {
        let others = if self.reels > 2 {
            &self.gala.house[..]
        } else {
            &[]
        };
        let regulars =
            (self.guests.iter().enumerate()).filter(|(index, _)| cast::since(*index) <= self.reels);
        let all = regulars.chain(
            others
                .iter()
                .enumerate()
                .map(|(k, guest)| (k + GUESTS, guest)),
        );
        let there = facts.year == Year::Film && facts.feet.is_some();
        let best = all
            .filter_map(|(who, guest)| {
                let way = guest.head() - Vec3::Y * (CHEST * guest.size()) - facts.eye;
                let straight = facts.look.dot(way.normalize_or_zero());
                (way.length() < NEAR && straight > STRAIGHT).then_some((who, straight))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|_| there);
        self.meets = Meets(best.map(|(who, _)| match self.meets.0 {
            Some((same, t)) if same == who => (who, t + dt),
            _ => (who, 0.0),
        }));
    }

    /// What there is to be said about them.
    pub(super) fn introduce(&self, facts: &Facts<'_>) -> Option<Remark> {
        let (who, _) = self.meets.0?;
        let (guest, style) = if who < GUESTS {
            (self.guests.get(who)?, cast::dress(who).1)
        } else {
            (self.gala.house.get(who - GUESTS)?, visitor(who - GUESTS).1)
        };
        let (of, plain) = manners(style, who);
        let plain = match self.gala.night {
            Night::Ahead | Night::Waits => plain,
            Night::Stands(_) => "One bow, and a long look at you, as if it were your turn",
            _ => return None,
        };
        let says = if facts.holds(REEL) {
            "Both gloves come up, as if to catch it"
        } else if facts.holds(BALL) && !facts.coloured(BALL) {
            "A glove goes to where the goggles would be"
        } else if facts.holds(BALL) {
            "A long look, and a shake of the glove: it is yours"
        } else if facts.holds(FLOWER) {
            "Both gloves come up, as if to catch it"
        } else {
            plain
        };
        Some(Remark {
            of,
            says,
            at: guest.head() - Vec3::Y * (CHEST * guest.size()),
            radius: WIDE,
            reach: NEAR,
        })
    }
}
