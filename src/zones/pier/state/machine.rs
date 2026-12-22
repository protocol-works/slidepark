//! The Pier as the machine of its film set: what it tells the room every tick.

use relic::prelude::*;

use super::*;
use crate::zones::pier::plan::BRIDGE;

impl Machine for Pier {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _reels: u8) {
        let did = |step: usize| done & (1 << step) != 0;
        self.reset();
        if did(STEP_WATER) {
            self.ferry.call();
            self.ferry.along = 0.0;
            self.sea = Sea::Lane(0.0);
        }
        if did(STEP_LIGHT) {
            self.sea = Sea::Real(ALL);
            self.lamp = Lamp::Resting;
            self.boards = [1.0; 3];
        }
        if did(STEP_SKY) {
            self.sky = Sky::Torn(60.0);
            self.reel = Reel::Rolling(60.0);
            self.aim = SEAM;
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.items.len() <= FISH[2] {
            return;
        }
        self.time += dt;
        self.swapped = facts.swapped.first().copied().unwrap_or_default();
        self.spread(dt, facts, acts);
        self.follow(dt, facts, acts);
        self.play(dt, facts, acts);
        self.mind(dt, facts);
        self.glow(acts);
        self.year = facts.year;

        // The plywood is there in 1936 only, and until the water has it.
        let film = facts.year == Year::Film;
        for (index, (z, from, to)) in ROWS.iter().enumerate() {
            let far = from_tower(*from, *z).max(from_tower(*to, *z));
            let open = !film || self.front() > far;
            acts.barrier(index as u32, open);
        }
        let through = matches!(self.sky, Sky::Torn(t) if t > 1.3);
        acts.decks[3] = Vec3::Y * if through { NOWHERE } else { 0.0 };
        self.tidy(dt, facts, acts);
        // What has fallen down since is not there in 1936.
        for index in WRECK..32 {
            acts.barrier(index, film);
        }
        acts.flag(OPEN, through);
        acts.way = Some(through);
        acts.tides[0] = self.tide.level - REST;
        let deck = self.ferry.deck(self.tide.level);
        acts.decks[0] = if film && self.ferry.afloat() {
            deck
        } else {
            Vec3::Y * NOWHERE
        };
        // The boards are one floor, which is there once they all are.
        let boards = film && self.boards.iter().all(|up| *up > 0.9);
        acts.decks[1] = Vec3::Y * if boards { self.board(0).y } else { NOWHERE };
        // Whoever falls in wades, wherever it is, until the sea has set them down. This floor is
        // never put away: it would take them along. It lies under that of the tank instead.
        let under = FLOOR - 0.03;
        let wade = (self.tide.level - WADES).max(under);
        acts.decks[2] = Vec3::Y * if film { wade } else { under };
    }
}

impl Pier {
    /// Rolls what has come to lie where nobody gets to it back down to the sea.
    fn tidy(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let high = self.through() || self.tide.level > ferry::BRIDGE_FROM - 0.3;
        let up = facts.feet.is_some_and(|feet| feet.y > 3.2);
        for (index, (state, lain)) in facts.items.iter().zip(&mut self.perched).enumerate() {
            let at = state.pose.position;
            let lies = matches!(state.place, Place::Loose(_)) && at.distance(lain.0) < 0.15;
            *lain = if lies {
                (lain.0, lain.1 + dt)
            } else {
                (at, 0.0)
            };
            let bridge = at.z < BRIDGE.z + 0.9 && at.y > BRIDGE.y - 0.5 && !high && !up;
            let aloft = at.y > landing(3).y + 1.9;
            if lain.1 > 1.2 && (bridge || aloft) {
                let way = (Vec3::new(-0.5, 0.0, 1.0) - at)
                    .with_y(0.0)
                    .normalize_or(Vec3::Z);
                acts.drives
                    .push((index, Drive::Free(way * 2.4 + Vec3::Y * 1.3)));
                lain.1 = 0.0;
            }
        }
    }
}
