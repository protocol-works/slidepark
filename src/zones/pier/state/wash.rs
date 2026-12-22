//! What the sea does with what falls into it. Once it is water, and no longer paint, it washes the colour
//! off whatever still has one: nobody needs that any more, and the ball only passes for the moon without
//! it. And it brings whatever floats in it to where the player gets hold of it.

use relic::prelude::*;

use super::*;
use crate::zones::pier::plan::{BOAT, STAIR};

/// How high the middle of a thing may be over the sea for the sea to have it: the ring lies flat, and the
/// ball rides on it.
const DIPS: [f32; 2] = [0.09, 0.17];
/// How wide the colour spreads that it loses, how much of it stays, and seconds until each of that is so.
const SPREADS: (f32, f32) = (4.6, 0.45);
const RUNS: (f32, f32) = (2.4, 9.0);
/// Seconds something may have been in the sea for it to be news that it loses its colour there.
const NEWS: f32 = 3.0;

/// The things that are brought back: whatever is round.
const ROUND: [usize; 3] = [LIFEBUOY, BEACH_BALL, PAPER_MOON];
/// Seconds they are left alone first, metres a second they come at, and how that grows with the way.
const CALMS: f32 = 1.4;
const COMES: (f32, f32) = (1.25, 0.8);
/// How near is near enough, and how far off they have to be to set out.
const NEAR: (f32, f32) = (0.9, 1.5);
/// Between these heights over the sea something is in it: what has no weight rides well over it, and
/// higher still over what floats or stands there. This is how high it comes along, over the boat as well.
const RIDES: (f32, f32) = (-0.8, 1.75);
const OVER: f32 = 0.56;
/// How high over the sea something is that lies on the stairs or in the boat, and is to stay there.
const KEPT: f32 = 0.95;
/// How far under and over the sea somebody may stand to get at what is in it.
const REACHES: (f32, f32) = (-1.1, 1.2);
/// How much room things need beside what stands in the sea.
const ROOM: f32 = 0.42;
/// How far in among them a way is still taken for one past them.
const GRAZES: f32 = 0.14;

/// How something fares in the sea.
#[derive(Clone, Copy, Debug, Default)]
pub struct Adrift {
    /// Where it was a moment ago.
    at: Vec3,
    /// Seconds it has been in there and out of reach.
    since: f32,
    /// Seconds it has been in there.
    wet: f32,
}

/// What the sea has been given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wash {
    /// Where the lifebuoy and the ball lost their colour to it, and seconds since then.
    pub gave: [Option<(Vec3, f32)>; 2],
    adrift: [Adrift; ROUND.len()],
    /// Seconds somebody has looked at the moon with a ball that is too bright for it.
    glare: f32,
}

/// Something that stands in the sea, from corner to corner.
#[derive(Clone, Copy, Debug)]
struct Block(Vec2, Vec2);

impl Block {
    fn holds(self, at: Vec2, by: f32) -> bool {
        at.cmpgt(self.0 - by).all() && at.cmplt(self.1 + by).all()
    }

    /// The nearest places on each side of it for something at `at`.
    fn sides(self, at: Vec2) -> [Vec2; 4] {
        [
            Vec2::new(self.0.x, at.y),
            Vec2::new(self.1.x, at.y),
            Vec2::new(at.x, self.0.y),
            Vec2::new(at.x, self.1.y),
        ]
    }

    /// Whether the straight way from `a` to `b` leads through it.
    fn bars(self, a: Vec2, b: Vec2) -> bool {
        let (low, high, way) = (self.0 + GRAZES, self.1 - GRAZES, b - a);
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        for axis in 0..2 {
            if way[axis].abs() < 1e-5 {
                if a[axis] < low[axis] || a[axis] > high[axis] {
                    return false;
                }
                continue;
            }
            let (s, t) = (
                (low[axis] - a[axis]) / way[axis],
                (high[axis] - a[axis]) / way[axis],
            );
            (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
        }
        from < to
    }
}

/// All that is in the way of what floats.
type Blocks = [Option<Block>; 3];

/// The lighthouse with its stairs, and the jetty for as long as it stands out of the sea at `level`.
///
/// Something that has its weight does not get over the boat either, which is at `boat`.
fn blocks(level: f32, boat: Option<Vec2>) -> Blocks {
    let wide = Vec2::splat(STAIR.1 + ROOM);
    let tower = Vec2::new(TOWER.x, TOWER.z);
    let jetty = Block(
        Vec2::new(JETTY.0 - ROOM, JETTY.2 - ROOM),
        Vec2::new(JETTY.1 + ROOM, EDGE + 1.0),
    );
    [
        Some(Block(tower - wide, tower + wide)),
        (level < 1.0).then_some(jetty),
        boat.map(|at| Block(at - BOAT - ROOM, at + BOAT + ROOM)),
    ]
}

/// The nearest place to `at` that is in none of them.
fn outside(at: Vec2, blocks: Blocks) -> Vec2 {
    let free = |at: Vec2| {
        // The jetty goes on to the edge of the tank.
        at.y < EDGE && !blocks.iter().flatten().any(|block| block.holds(at, -0.01))
    };
    if free(at) {
        return at;
    }
    let beside = |at: Vec2| (blocks.into_iter().flatten()).flat_map(move |block| block.sides(at));
    // Beside one of them, or in the corner between two.
    (beside(at).chain(beside(at).flat_map(beside)))
        .filter(|side| free(*side))
        .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        .unwrap_or(at)
}

/// The first leg of the shortest way over the sea from `from` to `to`, and where that ends.
fn way(from: Vec2, to: Vec2, blocks: Blocks) -> Vec2 {
    let clear = |a: Vec2, b: Vec2| !blocks.iter().flatten().any(|block| block.bars(a, b));
    if clear(from, to) {
        return to;
    }
    let mut corners = [None; 12];
    for (four, block) in corners.chunks_mut(4).zip(blocks) {
        let Some(Block(a, b)) = block else { continue };
        let all = [a, Vec2::new(b.x, a.y), Vec2::new(a.x, b.y), b];
        for (corner, at) in four.iter_mut().zip(all) {
            *corner = (at.y < EDGE - 0.3).then_some(at);
        }
    }
    let straight = |at: Vec2| {
        if clear(at, to) {
            at.distance(to)
        } else {
            f32::INFINITY
        }
    };
    let mut left = corners.map(|corner| corner.map_or(f32::INFINITY, straight));
    for _ in 0..corners.len() {
        for index in 0..corners.len() {
            let Some(at) = corners[index] else { continue };
            for (next, far) in corners.iter().zip(left) {
                if let Some(next) = next.filter(|next| clear(at, *next)) {
                    left[index] = left[index].min(at.distance(next) + far);
                }
            }
        }
    }
    (corners.iter().zip(left))
        .filter_map(|(corner, left)| Some(((*corner)?, left)))
        // At a corner the next one is what counts.
        .filter(|(at, _)| at.distance(from) > 0.12 && clear(from, *at))
        .min_by(|a, b| (a.0.distance(from) + a.1).total_cmp(&(b.0.distance(from) + b.1)))
        .map_or(to, |(at, _)| at)
}

/// Where the plywood ends that something at `at` lies between, if it does.
fn lane(at: Vec2) -> Option<Vec2> {
    ROWS.iter().find_map(|(z, from, to)| {
        let between = (at.y - z).abs() < 1.35 && at.x > from - ROOM && at.x < to + ROOM;
        let end = if *from < 0.0 { to + 0.5 } else { from - 0.5 };
        between.then_some(Vec2::new(end, at.y))
    })
}

fn flat(at: Vec3) -> Vec2 {
    Vec2::new(at.x, at.z)
}

/// Whether something at `at` is over the tank.
fn at_sea(at: Vec3) -> bool {
    at.x.abs() < HALL && at.z < EDGE && at.z > CLOTH
}

impl Pier {
    /// Whether the sea at `at` is water, and washes.
    fn washes(&self, at: Vec3) -> bool {
        at_sea(at) && matches!(self.sea, Sea::Real(front) if front > from_tower(at.x, at.z))
    }

    /// Whether the moon has been in the sea for a moment.
    pub(super) fn floats(&self) -> bool {
        self.wash.adrift[2].wet > 0.8
    }

    /// Whether something over `at` lies on the stairs or in the boat.
    fn keeps(&self, at: Vec3) -> bool {
        let boat = (flat(at) - flat(self.ferry.deck(self.tide.level))).abs();
        let stairs = (flat(at) - flat(TOWER)).abs().max_element() < STAIR.1 + 0.1;
        stairs || (self.ferry.afloat() && boat.cmplt(BOAT + 0.1).all())
    }

    /// Whether somebody who looks at the moon has seen that the ball is too bright for it.
    pub(super) fn glares(&self) -> bool {
        self.wash.glare > GLARES
    }

    /// Washes the colour off what falls in, and brings what floats there to the player.
    pub(super) fn wash(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for since in self.wash.gave.iter_mut().flatten() {
            since.1 = (since.1 + dt).min(60.0);
        }
        let film = facts.year == Year::Film;
        let level = self.tide.level;
        for (index, item) in ROUND.into_iter().enumerate() {
            let state = &facts.items[item];
            let at = state.pose.position;
            let was = self.wash.adrift[index];
            let goes = (at - was.at) / dt;
            let over = at.y - level;
            let wet = film
                && self.sea != Sea::Painted
                && level > REST - 0.3
                && matches!(state.place, Place::Loose(_))
                && at_sea(at)
                && (RIDES.0..RIDES.1).contains(&over)
                && !(over > KEPT && self.keeps(at))
                && !(level < 0.5 && on_jetty(at));
            self.wash.adrift[index] = Adrift {
                at,
                since: 0.0,
                wet: if wet { was.wet + dt } else { 0.0 },
            };
            if !wet {
                continue;
            }
            let dips = DIPS.get(index).is_some_and(|dips| over < *dips);
            if dips && facts.coloured(item) && self.washes(at) {
                self.washed(index, item, was.wet < NEWS, goes, acts);
                continue;
            }
            let Some(to) = self.brings(item, at, facts, was.since > 0.0) else {
                continue;
            };
            let since = was.since + dt;
            self.wash.adrift[index].since = since;
            if since > CALMS && goes.y.abs() < 1.2 {
                let off = to - flat(at);
                let pace = COMES.0 * ease(CALMS, CALMS + 1.5, since);
                let pace = pace.min(COMES.1 * off.length() + 0.25);
                let along = off.normalize_or_zero() * pace;
                let on = flat(goes).lerp(along, 1.0 - (-3.0 * dt).exp());
                // What has its weight goes up and down with the sea by itself.
                let up = if facts.coloured(item) {
                    goes.y
                } else {
                    ((OVER - over) * 2.0).clamp(-0.5, 0.5)
                };
                let speed = Vec3::new(on.x, up, on.y).clamp_length_max(1.8);
                acts.drives.push((item, Drive::Free(speed)));
            }
        }
        self.dazzles(dt, facts, acts);
    }

    /// The sea takes the colour of `item`.
    fn washed(&mut self, index: usize, item: usize, news: bool, goes: Vec3, acts: &mut Acts) {
        let at = self.wash.adrift[index].at.with_y(self.tide.level);
        self.wash.gave[index] = Some((at, 0.0));
        self.splash = (at, 0.0);
        acts.cue("pier-wet", at, 0.8);
        if news {
            acts.toast = Some("The sea washes the colour off");
        }
        // What is brought in 1936 has no colour: it goes and comes back in the same moment.
        acts.drives.push((item, Drive::Away));
        let on = (goes.with_y(0.0) * 0.4).clamp_length_max(1.2);
        acts.drives.push((item, Drive::Free(on)));
    }

    /// Where `item`, which floats at `at`, goes next to come within reach, unless it is there.
    fn brings(&self, item: usize, at: Vec3, facts: &Facts<'_>, under_way: bool) -> Option<Vec2> {
        if item == PAPER_MOON && (self.rests.is_some() || self.sky != Sky::Whole) {
            return None;
        }
        let place = self.shore(facts.feet?);
        let from = flat(at);
        let near = if under_way { NEAR.0 } else { NEAR.1 };
        let boat = facts.coloured(item) && self.ferry.afloat();
        let boat = boat.then(|| flat(self.ferry.deck(self.tide.level)));
        let blocks = blocks(self.tide.level, boat);
        let to = outside(place, blocks);
        if from.distance(place) < near || from.distance(to) < 0.25 {
            return None;
        }
        if matches!(self.sea, Sea::Flood(..))
            && let Some(end) = lane(from).filter(|_| (to - from).y.abs() > 0.8)
        {
            return Some(end);
        }
        // What has got in among the posts comes out of there first.
        let free = outside(from, blocks);
        Some(if free.distance(from) > 0.08 {
            free
        } else {
            way(free, to, blocks)
        })
    }

    /// Where the player gets at what floats: where they stand, if that is not far over the sea, and else
    /// at the nearest place that is not.
    fn shore(&self, feet: Vec3) -> Vec2 {
        let level = self.tide.level;
        let low = |y: f32| (REACHES.0..REACHES.1).contains(&(y - level));
        let here = flat(feet);
        if low(feet.y) && feet.z < EDGE + 0.4 {
            return here;
        }
        let half = BOAT * 0.5;
        let deck = flat(self.ferry.deck(level));
        let boat = (self.ferry.afloat()).then(|| here.clamp(deck - half, deck + half));
        let boards = (0..BOARDS.len())
            .filter(|index| self.boards[*index] > 0.9)
            .map(|index| BOARDS[index]);
        let stairs = (0..4).map(landing).filter(|at| low(at.y)).map(flat);
        // The end of the jetty, and the edge of the tank.
        let dry = [
            Vec2::new((JETTY.0 + JETTY.1) * 0.5, JETTY.2),
            Vec2::new(here.x.clamp(1.0 - HALL, HALL - 1.0), EDGE - 0.3),
        ];
        (boat.into_iter().chain(boards).chain(stairs))
            .chain(dry.into_iter().filter(|_| low(0.0)))
            .min_by(|a, b| a.distance(here).total_cmp(&b.distance(here)))
            .unwrap_or(here)
    }

    /// Says what would help whoever holds a ball up to the moon that is too bright for it, and
    /// notices that they have seen it.
    fn dazzles(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let bright = facts.tints.get(BEACH_BALL).is_some_and(|t| t.colour);
        if !bright || self.swapped || self.sea == Sea::Painted {
            self.wash.glare = 0.0;
            return;
        }
        if matches!(self.sea, Sea::Real(_)) {
            acts.bright = Some("The colour gives it away. The sea would wash it off");
        }
        let to = MOON - facts.eye;
        let looks = facts.feet.is_some()
            && facts.year == Year::Film
            && facts.holds(BEACH_BALL)
            && matches!(self.sea, Sea::Real(_))
            && to.angle_between(facts.look) < 0.6 * (MOON_RADIUS / to.length().max(0.1)).atan();
        if looks {
            self.wash.glare = (self.wash.glare + dt).min(60.0);
        } else if self.wash.glare <= GLARES {
            self.wash.glare = 0.0;
        }
    }

    /// The colour the sea has been given: it spreads, and some of it stays, but for high water. That is
    /// too much sea for it, and the moon hangs near.
    pub(super) fn tints(&self) -> impl Iterator<Item = Leak> {
        self.tinted()
            .into_iter()
            .flatten()
            .map(|(at, far, strength)| Leak::new(at, far).with_strength(strength))
    }

    /// Where that is, how far it goes, and how strong it is.
    pub fn tinted(&self) -> [Option<(Vec3, f32, f32)>; 2] {
        let level = self.tide.level;
        self.wash.gave.map(|gave| {
            let (at, t) = gave?;
            let far = 0.5 + SPREADS.0 * ease(-0.3, RUNS.0, t);
            let thins = 1.0 - ease(HIGH - 3.0, HIGH - 1.2, level);
            let strength = thins * (1.0 - (1.0 - SPREADS.1) * ease(RUNS.0, RUNS.1, t));
            Some((at.with_y(level), far, strength))
        })
    }
}

/// Seconds one looks at the moon with a bright ball until that is noticed.
const GLARES: f32 = 0.45;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_round_what_stands_in_the_sea() {
        for (level, boat) in [
            (REST, None),
            (HIGH, None),
            (REST, Some(Vec2::new(0.49, 2.3))),
        ] {
            let blocks = blocks(level, boat);
            let ends = [
                Vec2::new(-9.5, -13.4),
                Vec2::new(9.5, -13.4),
                Vec2::new(-9.5, 11.4),
                Vec2::new(9.5, 11.4),
                Vec2::new(1.2, -1.7),
                Vec2::new(0.05, 9.0),
                Vec2::new(4.4, -13.0),
                Vec2::new(9.0, -4.0),
            ];
            for from in ends {
                for to in ends {
                    let (mut at, mut far) = (from, 0.0);
                    while at.distance(to) > 0.1 {
                        let next = way(at, to, blocks);
                        let step = (next - at).clamp_length_max(0.05);
                        assert!(step.length() > 1e-4, "stops at {at} from {from} to {to}");
                        at += step;
                        far += step.length();
                        assert!(far < 45.0, "goes in circles from {from} to {to}");
                        let inside = blocks.iter().flatten().any(|b| b.holds(at, -0.2));
                        assert!(!inside, "through something at {at}");
                    }
                }
            }
        }
    }
}
