//! What grows: a sunflower beside the post of the bucket, which shows what a colour does, and the
//! coconut in the pot.

use relic::prelude::*;

use super::super::plan::{FLOWER, HOLLOW};
use super::super::rooms::NUTS;
use super::{
    BAR_NUTS, CRADLE_POT, Hotel, PALM_NUTS, SMALL, SPOT_FLOWER, SPROUT, STEP_CLIMB, STEP_PLANT,
};
use crate::interact::film::{Acts, Drive, Facts, Leak, Year};
use crate::interact::runtime::Place;

/// How far from the pot a colour still reaches the earth in it.
const NEAR: f32 = 1.1;

impl Hotel {
    /// The sunflower stands up while there is colour in it, or next to it, and hangs its head as soon
    /// as there is none. Given some for good it has a whole family by today.
    pub(super) fn bloom(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let given = facts.given.get(SPOT_FLOWER).copied().unwrap_or_default();
        let film = facts.year == Year::Film;
        if film {
            // It feels a colour from further off than its own shows.
            let near = (0..SMALL)
                .filter(|index| facts.coloured(*index))
                .filter_map(|index| facts.items.get(index))
                .map(|item| item.pose.position.distance(FLOWER))
                .fold(f32::MAX, f32::min);
            let up = if given {
                1.0
            } else {
                1.0 - ((near - 1.6) / 0.6).clamp(0.0, 1.0)
            };
            // It overshoots a little, as whoever wakes up with a start does.
            self.stem.y += ((up - self.stem.x) * 26.0 - self.stem.y * 5.0) * dt;
            let was = self.stem.x;
            self.stem.x += self.stem.y * dt;
            if was < 0.5 && self.stem.x >= 0.5 {
                acts.cue("hotel-flower-wakes", FLOWER, 0.7);
            }
            if !given {
                let shows = Leak::new(FLOWER, 0.42).with_strength(self.stem.x.clamp(0.0, 1.0));
                acts.leaks.push(shows);
            }
        }
        if given && !film && !self.bloomed {
            self.bloomed = true;
            if !self.planted {
                acts.toast = Some("That is what a little colour does in ninety years");
            }
        }
        self.bloomed &= given;
        acts.flag(super::FLAG_BLOOM, given && !film);
    }

    /// The pot: what lies in it sprouts once it has colour.
    pub(super) fn garden(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let nut = facts.cradled.get(CRADLE_POT).copied().flatten();
        self.potted = nut.is_some();
        if film {
            self.hold_still(facts, acts);
        }
        if !self.planted {
            let coloured = |index: usize| {
                facts.coloured(index)
                    && (facts.items.get(index))
                        .is_some_and(|item| item.pose.position.distance(HOLLOW) < NEAR)
            };
            let warm = film && (0..SMALL).any(coloured);
            let Some(nut) = nut.filter(|_| warm) else {
                self.warm = (self.warm - dt).max(0.0);
                return;
            };
            self.warm += dt;
            if self.warm > SPROUT {
                self.planted = true;
                acts.drives.push((nut, Drive::Away));
                acts.step(STEP_PLANT);
                acts.cue("hotel-sprout", HOLLOW, 0.9);
                acts.toast = Some("It has taken root. Give it ninety years");
            }
            return;
        }
        if let Some(nut) = nut.filter(|_| film) {
            // There is no room for another one, and a coconut in there would be out of the game.
            let up = Vec3::new(1.1, 3.4, 1.5);
            acts.drives.push((nut, Drive::Free(up)));
            acts.cue("hotel-pot-spits", HOLLOW, 0.8);
            acts.toast = Some("One palm is plenty");
        }
        if film {
            self.sprout = (self.sprout + dt / 2.2).min(1.0);
        } else {
            if self.grown == 0.0 {
                acts.cue("hotel-palm-creak", Vec3::new(-3.0, 2.5, -1.0), 1.0);
            }
            self.grown += dt;
            // The nuts of ninety summers: whatever is not lying about somewhere hangs here again.
            for index in PALM_NUTS {
                if facts
                    .items
                    .get(index)
                    .is_some_and(|item| matches!(item.place, Place::Away))
                {
                    acts.drives.push((index, Drive::Home));
                }
            }
        }
    }

    /// The grey coconuts hang where they are, however much colour is near them, until one has a colour
    /// of its own or is taken: whoever brings the bucket wants to find them where they saw them.
    fn hold_still(&self, facts: &Facts<'_>, acts: &mut Acts) {
        for (index, home) in BAR_NUTS.into_iter().zip(NUTS) {
            let Some(item) = facts.items.get(index) else {
                continue;
            };
            let home = home + Vec3::Y * 0.02 * (self.time * 1.1 + home.x).sin();
            let off = home - item.pose.position;
            let loose = matches!(item.place, Place::Loose(_));
            if loose && !facts.coloured(index) && off.length() < 0.5 {
                acts.drives.push((index, Drive::Free(off * 5.0)));
            }
        }
    }

    /// What there is to say before there is a palm, by what one has and has done.
    pub(super) fn grows(&self, facts: &Facts<'_>) -> &'static str {
        let film = facts.year == Year::Film;
        let colour = |index: usize| facts.tints.get(index).is_some_and(|tint| tint.colour);
        let held = (0..SMALL).find(|index| facts.holds(*index));
        let nut = held.filter(|index| BAR_NUTS.contains(index));
        let alive = BAR_NUTS.into_iter().any(colour);
        match (held, nut) {
            _ if self.potted && !film => "It lies in the earth of 1936, and is grey.",
            _ if self.potted => "It lies in the earth, and is grey. It wants some colour.",
            (_, Some(nut)) if colour(nut) && !film => {
                "It is alive. In 1936 somebody waters the pot."
            }
            (_, Some(nut)) if colour(nut) => {
                "It is alive. It wants earth, and somebody with a watering can."
            }
            (_, Some(_)) => "It is as grey as everything here. Nothing grey grows.",
            _ if alive && !film => "The coconut has a colour now. In 1936 somebody waters the pot.",
            _ if alive => "The coconut has a colour now. It wants earth.",
            (Some(it), _) if !colour(it) => "It has given its colour away. Today gives it back.",
            (Some(_), _) if film => {
                "Whatever comes near this colour wakes up. Something here could grow."
            }
            (Some(_), _) => "Empty, but red. In 1936 nothing has a colour.",
            _ if film => "The stairs are only painted on. Somebody is watering an empty pot.",
            _ => "The stairs are only painted on. A palm has been forgotten here.",
        }
    }

    /// Whether there is a palm that nobody has been up yet.
    pub(super) fn waits(&self, facts: &Facts<'_>) -> bool {
        self.planted && !facts.is_done(STEP_CLIMB)
    }
}
