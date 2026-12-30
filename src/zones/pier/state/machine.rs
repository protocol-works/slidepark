//! The Pier as the machine of its film set: what it tells the room every tick.

use relic::prelude::*;

use super::*;
use crate::interact::film::{Remark, Story, go_on};
use crate::zones::pier::paint::HATTED;
use crate::zones::pier::plan::{BOARD, BOAT, BRIDGE, DRIED, LANTERN, WRECKED};

impl Machine for Pier {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _story: Story) {
        let did = |step: usize| done & (1 << step) != 0;
        self.reset();
        if did(STEP_WATER) {
            self.ferry.call();
            self.ferry.along = 0.0;
            self.hail = catch::Hail::Over;
            self.sea = Sea::Flood(TOWER, 2.0 * FULL);
            self.tide.level = REST;
        }
        if did(STEP_LIGHT) {
            self.sea = Sea::Real(ALL);
            self.lamp = Lamp::Resting;
            self.boards = [1.0; BOARDS.len()];
        }
        if did(STEP_SKY) {
            self.sky = Sky::Torn(60.0);
            self.reel = Reel::Rolling(60.0);
            self.fell = Some((SEAM, 60.0));
            self.aim = SEAM;
        }
    }

    fn resume(&mut self, was: &dyn Machine) -> bool {
        go_on(self, was)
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
        self.splash_paint(dt, facts, acts);
        self.hits(dt, facts, acts);
        self.wash(dt, facts, acts);
        self.hail(dt, facts, acts);
        let need = self.need(facts);
        acts.objective = self.says(dt, need, facts);
        // At the sky one throws the moon, and nothing else, and only once the boat gets there.
        let early = !(facts.holds(PAPER_MOON) && self.reaches(facts));
        acts.early = u32::from(early);
        self.mind(dt, facts, need);
        self.catch(dt, facts, acts);
        self.remark(need, facts, acts);
        self.year = facts.year;
        self.glow(facts, acts);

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
        acts.barrier(FISH_CRATE, !film);
        for index in WRECK..FISH_CRATE {
            acts.barrier(index, film);
        }
        // The top landing ends in a rope for as long as there is nothing under it to step into.
        let high = film && (self.tide.level > landing(3).y - 1.1 || through);
        acts.barrier(GATE, high);
        let to = f32::from(u8::from(high));
        self.gate += (to - self.gate) * (1.0 - (-5.0 * dt).exp());
        acts.flag(OPEN, through);
        acts.way = Some(through);
        acts.tides[0] = self.tide.level - REST;
        let deck = (film && self.ferry.afloat()).then(|| self.ferry.deck(self.tide.level));
        let near = |half: Vec2| half + Vec2::splat(0.35);
        self.floors[0] = floor(dt, self.floors[0], deck, |at| {
            facts.feet.is_some_and(|feet| over(feet, at, near(BOAT)))
        });
        // The boards are one floor, which is there once they all are.
        let boards = film && self.boards.iter().all(|up| *up > 0.9);
        let boards = boards.then(|| Vec3::Y * self.board(0).y);
        self.floors[1] = floor(dt, self.floors[1], boards, |at| {
            let on = |board: &Vec2| at + Vec3::new(board.x, 0.0, board.y);
            (facts.feet).is_some_and(|feet| BOARDS.iter().any(|b| over(feet, on(b), near(BOARD))))
        });
        // Whoever falls in wades, wherever it is, until the sea has set them down. This floor is
        // never put away: it would take them along. It lies under that of the tank instead.
        let lift = self.climb(dt, facts);
        let wade = Vec3::Y * ((self.tide.level - WADES).max(SUNK) + lift);
        self.floors[2] = match floor(dt, self.floors[2], film.then_some(wade), |at| {
            facts
                .feet
                .is_some_and(|feet| (feet.y - at.y).abs() < 0.3 && feet.z < EDGE)
        }) {
            // This one is never further down: everybody in the tank stands over it.
            at if at.y < SUNK => Vec3::Y * SUNK,
            at => at,
        };
        for (deck, at) in acts.decks.iter_mut().zip(self.floors) {
            *deck = at - Vec3::Y * SUNK;
        }
    }
}

/// Whether somebody at `feet` stands on a floor of `half` its size with its middle at `at`.
fn over(feet: Vec3, at: Vec3, half: Vec2) -> bool {
    let off = feet - at;
    off.x.abs() < half.x && off.z.abs() < half.y && off.y.abs() < 0.3
}

/// Where a floor that was at `was` is next: at `to`, or away if there is none. A floor takes along
/// whoever stands on it, so it does not go from under them all at once: it sets them down in the
/// tank.
fn floor(dt: f32, was: Vec3, to: Option<Vec3>, borne: impl Fn(Vec3) -> bool) -> Vec3 {
    match to {
        Some(to) => to,
        None if borne(was) => was.with_y((was.y - LOWERS * dt).max(SUNK)),
        None => STOWED,
    }
}

/// How far round the painted lantern one asks about it, and round the gentleman.
const ASKS: (f32, f32) = (0.34, 0.42);
/// From how far away one asks about most things, and about the seam: from wherever one could throw something at it.
const NEAR: f32 = 2.4;
const SEEN: f32 = 13.0;

/// Where the lantern hangs on the boat, from the middle of its deck, and what is said about it.
const LAMP: Vec3 = Vec3::new(0.35, 1.47, -1.12);
const BECKONS: &str = "It is lit for whoever steps in. The boat sails by itself";

impl Pier {
    /// Answers for whoever looks at something that is not what it looks like.
    fn remark(&self, need: Need, facts: &Facts<'_>, acts: &mut Acts) {
        let remark = |of, says, at, radius| Remark {
            of,
            says,
            at,
            radius,
            reach: NEAR,
        };
        if facts.year == Year::Today {
            let lid = DRIED + Vec3::Y * 0.15;
            // It draws the eye from down in the tank, long before one is on the rock.
            let lantern = Remark {
                reach: 6.0,
                ..remark("lantern", "It is only painted on", LANTERN, ASKS.0)
            };
            acts.remarks.extend([
                lantern,
                remark("pot of paint", "It dried up long ago", lid, 0.3),
                Remark {
                    reach: 4.5,
                    ..remark("boat", "It has a hole, and there is no water", WRECKED, 0.8)
                },
            ]);
            return;
        }
        // From the steps and the jetty as well: it looks like something one could use.
        let pot = Remark {
            reach: 6.0,
            ..remark(
                "pot of paint",
                "Paint of 1936 is as grey as the rest",
                self.pot() + Vec3::Y * 0.15,
                0.3,
            )
        };
        // Each has its place in the list whether it has something to say or not: what the player looks at
        // is known by that, from one tick to the next.
        let says = |of, says, at, radius, reach, so: bool| Remark {
            of,
            says,
            at,
            radius,
            reach: if so { reach } else { NOWHERE },
        };
        let chest = |index: usize| self.raft(index).0 + Vec3::Y * 1.3;
        let shows = if matches!(need, Need::Water(Colour::Held)) {
            "Not for him. He shows where it goes: out on the waves"
        } else {
            "He throws something out on the waves, and holds nothing"
        };
        let paints = matches!(need, Need::Water(_));
        // He holds his hand out for a ball, but not for this one.
        let brings = facts.holds(LIFEBUOY) || facts.holds(BEACH_BALL);
        let bounces = "He bounces one of his own, and points at the one who throws";
        let moon = facts.holds(PAPER_MOON);
        let throws = "He throws whatever he is handed, out on the sea";
        // The seam asks to be pulled at, and thrown at too early.
        let seen = self.shows > 0.5 && self.sky == Sky::Whole;
        let sewn = if moon {
            "The sea is still too low for it"
        } else {
            "Sewn too well for hands. It is as big as the moon"
        };
        let ready = moon && self.reaches(facts);
        let lamp = self.ferry.deck(self.tide.level) + LAMP;
        acts.remarks.extend([
            pot,
            says("man at the hook", shows, chest(0), ASKS.1, NEAR, paints),
            says(
                "man with the goggles",
                bounces,
                chest(HATTED),
                ASKS.1,
                NEAR,
                brings && !self.busy(),
            ),
            says("gentleman", throws, chest(GENTLEMAN), ASKS.1, NEAR, !moon),
            says("lantern", BECKONS, lamp, 0.26, NEAR, self.ferry.afloat()),
            says("seam in the sky", sewn, SEAM, 1.0, SEEN, seen && !ready),
        ]);
    }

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
                if index == PAPER_MOON {
                    self.rests = None;
                }
            }
        }
    }
}
