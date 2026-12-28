//! What comes of turning to one of the guests: they lift the hat, and there is something to be said
//! about them, by who they are and by what the player holds out.

use relic::prelude::*;

use super::*;
use crate::zones::guests::Style;
use crate::zones::house::premiere::{is_owner, visitor};

/// How near one has to be, how straight one has to look, and how long, in seconds.
const NEAR: f32 = 3.0;
const STRAIGHT: f32 = 0.94;
const LONG: f32 = 0.25;
/// How far below the hat the middle of a guest is, and how wide they are.
const CHEST: f32 = 0.33;
const WIDE: f32 = 0.42;
/// How far from the middle of a guest one still looks at them and not past them.
const BROAD: f32 = 0.3;
/// How far below it the knees are.
const KNEES: f32 = 1.15;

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

/// The part of `guest` the player looks at, from the collar to the knees: nobody is less spoken to for
/// being looked in the waistcoat.
fn seen(guest: &Manner, facts: &Facts<'_>) -> Vec3 {
    let head = guest.head();
    let way = Vec2::new(facts.look.x, facts.look.z).length().max(0.2);
    let far = (head - facts.eye).with_y(0.0).length();
    let looks = facts.eye.y + facts.look.y / way * far;
    let (low, high) = (head.y - KNEES * guest.size(), head.y - CHEST * guest.size());
    head.with_y(looks.clamp(low, high))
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
                let way = seen(guest, facts) - facts.eye;
                let straight = facts.look.dot(way.normalize_or_zero());
                let beside = facts.look.cross(way).length();
                // Whoever stands in front hides those behind.
                let rank = if beside < BROAD * guest.size() {
                    1.0 + NEAR - way.length()
                } else {
                    straight
                };
                (way.length() < NEAR && straight > STRAIGHT).then_some((who, rank))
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
        if matches!(self.gala.night, Night::Bowed(..)) {
            return self.after_the_bow(facts, who, style, seen(guest, facts));
        }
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
        } else {
            plain
        };
        Some(Remark {
            of,
            says,
            at: seen(guest, facts),
            radius: WIDE,
            reach: NEAR,
        })
    }

    /// What there is to be said about guest `who` once the player has bowed: whoever is offered the
    /// flowers knows whose they are.
    fn after_the_bow(
        &self,
        facts: &Facts<'_>,
        who: usize,
        style: Style,
        at: Vec3,
    ) -> Option<Remark> {
        let holds = facts.holds(FLOWER);
        let over = self.gala.posy.is_over();
        let (of, says) = match style {
            _ if is_owner(who) => (
                "lady in yellow",
                match (holds, over) {
                    (true, _) => "Both hands out: these are hers. Come closer, or throw them",
                    (_, true) => "The hat nods at the picture, behind you",
                    _ if self.gala.posy.is_hers() => "She holds them to where a heart would be",
                    _ => "Both hands out, and empty. The white flowers are hers",
                },
            ),
            _ if over => (
                manners(style, who).0,
                "The hat nods at the picture, behind you",
            ),
            Style::Gown if holds => ("lady", "Not hers. A nod to the lady in yellow"),
            Style::Child if holds => ("child", "Not for children. A nod to the lady in yellow"),
            _ if holds => ("gentleman", "Not his. A nod to the lady in yellow"),
            _ => (manners(style, who).0, "The hat nods at the white flowers"),
        };
        Some(Remark {
            of,
            says,
            at,
            radius: WIDE,
            reach: NEAR,
        })
    }
}
