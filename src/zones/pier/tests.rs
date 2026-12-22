//! Tests of the whole room, with its real walls and weights.

use relic::physics::PhysicsWorld;

use super::*;
use crate::assets::Assets;
use crate::interact::film::state::{Story, Taker};
use crate::interact::runtime::{Place, Walker, ZoneRuntime};
use crate::player::collision_world;
use plan::HIGH;
use state::{BEACH_BALL, LIFEBUOY, LIGHTHOUSE, PAPER_MOON};

mod moonrise;
mod orders;
mod pockets;
mod sky;
mod underfoot;
mod upstairs;
mod washing;
mod words;

/// The room as the game has it, without its light. The player stands where a test puts them.
struct Room {
    game: Gameplay,
    walkers: PhysicsWorld,
    now: ZoneRuntime,
    pier: Shared<Pier>,
    done: u8,
    feet: Vec3,
    look: Vec3,
    /// Where the hand is, from the feet.
    hand: Vec3,
    /// How fast the player walks, for what lies in the way.
    pace: Vec3,
    dt: f32,
}

impl Room {
    fn new(rate: f32) -> Self {
        let mut assets = Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "pier",
        };
        let (mut zone, pier) = raise(&mut ctx).expect("the pier builds");
        let furnish = zone.puzzle.take().expect("it has a puzzle");
        let game = furnish(&mut zone.scene);
        let mut walkers = collision_world(&zone.colliders);
        let now = ZoneRuntime::new(&game, &mut walkers);
        Self {
            game,
            walkers,
            now,
            pier,
            done: 0,
            feet: script::ARRIVAL,
            look: Vec3::NEG_Z,
            hand: Vec3::new(0.0, 1.24, -0.5),
            pace: Vec3::ZERO,
            dt: 1.0 / rate,
        }
    }

    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / self.dt).round() as u32 {
            self.tick();
        }
    }

    /// One tick in the order the game has it.
    fn tick(&mut self) {
        let walker = Walker {
            feet: self.feet,
            velocity: self.pace,
        };
        let eye = self.feet + Vec3::Y * 1.62;
        let eyes = Some((walker, eye, self.look));
        self.now
            .roll(self.dt, &self.game, eyes, self.done, Story::default());
        if let Some(film) = &self.now.film {
            self.done |= film.acts.steps;
        }
        self.now.step(self.dt, &self.game, Some(walker));
        self.now.attend(self.dt, &self.game, &mut self.walkers);
        self.feet += self
            .now
            .carry_walker(&self.game, &mut self.walkers, self.feet);
        // What is in a hand is in front of the player.
        let hand = self.feet + self.hand;
        for state in &mut self.now.items {
            if state.is_held() {
                state.pose.position = hand;
            }
        }
    }

    /// Waits, at most `seconds`, for something to be so.
    fn until(&mut self, what: &str, seconds: f32, so: impl Fn(&Pier) -> bool) {
        for _ in 0..(seconds / self.dt) as u32 {
            if so(&self.pier.borrow()) {
                return;
            }
            self.tick();
        }
        panic!("{what}: not in {seconds} s, {:?}", self.pier.borrow());
    }

    fn take(&mut self, item: usize) {
        self.now
            .pick_up(item)
            .unwrap_or_else(|| panic!("{item} is not to be had: {:?}", self.now.items[item].place));
    }

    fn let_go(&mut self, item: usize, velocity: Vec3) {
        let pose = self.now.items[item].pose;
        (self.now).release(&self.game, item, pose, velocity, Vec3::ZERO);
    }

    fn deck(&self) -> Vec3 {
        let pier = self.pier.borrow();
        pier.ferry.deck(pier.tide.level)
    }

    fn did(&self, step: usize) -> bool {
        self.done & (1 << step) != 0
    }

    fn film(&mut self, film: bool) {
        self.now.show_film(&self.game, film);
    }

    /// Water, light and the moon in the hand, on the first landing.
    fn fetch_the_moon(&mut self) {
        self.take(LIFEBUOY);
        self.film(true);
        self.feet = Vec3::new(-0.9, 0.0, 9.0);
        self.run(0.2);
        self.let_go(LIFEBUOY, Vec3::new(4.0, 1.0, -4.0));
        self.until("the boat", 30.0, |pier| pier.ferry.along < 0.1);
        assert!(self.did(state::STEP_WATER));
        self.film(false);
        self.take(BEACH_BALL);
        self.film(true);
        self.feet = self.deck();
        self.until("the crossing", 20.0, |pier| {
            matches!(pier.ferry.duty, ferry::Duty::Moored(..))
        });
        self.feet = landing(0);
        self.tick();
        assert_eq!(
            self.now.pass_colour(BEACH_BALL, Taker::Spot(LIGHTHOUSE)),
            Some(true)
        );
        self.done |= 1 << state::STEP_LIGHT;
        self.until("the sea", 30.0, |pier| pier.front() > 26.0);
        assert_eq!(self.now.swap(&self.game, 0, BEACH_BALL), Some(PAPER_MOON));
        self.done |= 1 << state::STEP_MOON;
    }

    /// Up the stairs and over to the bridge.
    fn reach_the_bridge(&mut self) {
        for index in 0..4 {
            self.feet = landing(index);
            self.run(4.0);
        }
        self.feet = self.deck();
        self.until("the bridge", 25.0, |pier| {
            matches!(pier.ferry.duty, ferry::Duty::Moored(ferry::Bank::Bridge, _))
                && pier.tide.level > HIGH - 0.1
        });
        assert!(self.did(state::STEP_TIDE));
    }
}

#[test]
fn it_ends_the_same_at_any_rate() {
    for rate in [60.0, 120.0] {
        let mut room = Room::new(rate);
        room.fetch_the_moon();
        room.reach_the_bridge();
        let way = (SEAM - room.now.items[PAPER_MOON].pose.position).normalize();
        room.let_go(PAPER_MOON, way * 8.0);
        room.until("the sky", 8.0, Pier::through);
        room.run(2.0);
        assert_eq!(room.done, 0b1_1111, "at {rate}");
        assert_eq!(room.now.way(), Some(true));
    }
}

/// Where things are thrown from, and which ways.
fn throws() -> Vec<(Vec3, Vec3)> {
    let mut all = Vec::new();
    let from = [
        script::ARRIVAL,
        Vec3::new(-1.0, 0.0, 6.0),
        landing(0),
        landing(1),
        landing(3),
        BRIDGE,
    ];
    for from in from {
        for k in 0..6_u8 {
            let turn = f32::from(k) * 1.05 + 0.2;
            all.push((from, Vec3::new(turn.sin() * 7.0, 3.0, turn.cos() * 7.0)));
        }
    }
    all
}

#[test]
fn nothing_thrown_anywhere_is_lost() {
    let mut lost = Vec::new();
    for item in [LIFEBUOY, BEACH_BALL, PAPER_MOON] {
        for (from, velocity) in throws() {
            let mut room = Room::new(60.0);
            if item == PAPER_MOON {
                room.fetch_the_moon();
            } else {
                room.take(item);
                room.film(true);
            }
            room.feet = from;
            room.run(0.2);
            room.let_go(item, velocity);
            room.run(3.0);
            // The player walks off; the sea and everything on it come to rest.
            room.feet = landing(0);
            for _ in 0..40 {
                room.run(1.0);
                if reachable(&room, room.now.items[item].pose.position) {
                    break;
                }
            }
            let state = &room.now.items[item];
            let at = state.pose.position;
            if room.pier.borrow().through() {
                continue;
            }
            // What leaves the room is back where it was found.
            if at.distance(room.game.items[item].home.position) < 0.1 {
                continue;
            }
            assert!(
                matches!(state.place, Place::Loose(_)),
                "{item} from {from} {velocity}: {state:?}"
            );
            if !reachable(&room, at) {
                let level = room.pier.borrow().tide.level;
                lost.push(format!(
                    "{item} from {from:.1} at {velocity:.1}: {at:.2}, sea {level:.2}"
                ));
            }
        }
    }
    assert!(lost.is_empty(), "out of reach:\n{}", lost.join("\n"));
}

/// Whether somebody could take what lies at `at`: there is something to stand on not far under it
/// that one gets to.
fn reachable(room: &Room, at: Vec3) -> bool {
    let inside = at.x.abs() < HALL && at.z < 19.0 && at.z > CLOTH;
    let level = room.pier.borrow().tide.level;
    let wade = at.z < EDGE && at.y < (FLOOR + 3.4).max(level + 0.6);
    let jetty = at.x > -4.0 && at.x < 1.0 && at.z > 0.0;
    let floor = (at.z >= EDGE || jetty) && at.y < 2.2;
    // Everything one can stand on, one can reach over; the bridge only while the sea is high.
    let stairs = (at.x - 4.4).abs() < 3.4 && (at.z + 4.0).abs() < 3.4 && at.y < 6.0;
    let bridge = at.z < -11.8 && at.y < 6.4 && level > 2.7;
    inside && (wade || floor || stairs || bridge)
}

#[test]
fn the_sea_follows_the_moon_without_a_jump() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    let mut last = room.pier.borrow().tide.level;
    for (index, seconds) in [(1, 4.0), (3, 5.0), (0, 3.0), (2, 3.0)] {
        room.feet = landing(index);
        for _ in 0..(seconds * 60.0) as u32 {
            room.tick();
            let level = room.pier.borrow().tide.level;
            assert!((level - last).abs() < 2.4 / 60.0, "{last} to {level}");
            last = level;
        }
        assert!(last < landing(index).y + 0.3);
        assert!(
            index == 0 || last > landing(index).y - 0.8,
            "{last} at landing {index}"
        );
    }
}

#[test]
fn whoever_comes_back_can_go_on() {
    for done in [0b1_u8, 0b11, 0b111, 0b1111, 0b1_1111] {
        let mut room = Room::new(60.0);
        room.done = done;
        room.now.restore_film(&room.game, done, Story::default());
        room.film(true);
        room.run(2.0);
        if done == 0b1_1111 {
            assert_eq!(room.now.way(), Some(true));
            continue;
        }
        assert!(room.pier.borrow().ferry.afloat(), "no boat after {done:b}");
        room.film(false);
        room.take(BEACH_BALL);
        room.film(true);
        room.feet = landing(0);
        room.run(1.0);
        // The lighthouse has its colour already, or else gets it now: it takes a second one too.
        let passed = room.now.pass_colour(BEACH_BALL, Taker::Spot(LIGHTHOUSE));
        assert_eq!(passed, Some(true), "after {done:b}");
        room.done |= 0b10;
        room.until("the sea", 40.0, |pier| pier.front() > 26.0);
        assert_eq!(room.now.swap(&room.game, 0, BEACH_BALL), Some(PAPER_MOON));
        room.done |= 0b100;
        room.reach_the_bridge();
        let way = (SEAM - room.now.items[PAPER_MOON].pose.position).normalize();
        room.let_go(PAPER_MOON, way * 8.0);
        room.until("the sky", 8.0, Pier::through);
    }
}

#[test]
fn the_man_at_the_hook_shows_how_one_throws() {
    let mut room = Room::new(60.0);
    room.film(true);
    room.run(5.0);
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for _ in 0..60 * 8 {
        room.tick();
        let palm = room.pier.borrow().guests[0].posture().palm;
        (low, high) = (low.min(palm), high.max(palm));
    }
    assert!((high - low).y > 0.3, "{low} to {high}");
    assert!((high - low).z > 0.3, "{low} to {high}");
}

#[test]
fn taking_the_goggles_off_afloat_sets_one_down() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    for (what, high) in [("low", 0), ("high", 3)] {
        room.film(true);
        for index in 0..=high {
            room.feet = landing(index);
            room.run(4.0);
        }
        // In the boat, on the boards and in the water.
        let boards = room.pier.borrow().board(1);
        let level = room.pier.borrow().tide.level;
        let water = Vec3::new(-5.0, level - tide::WADES, 3.0);
        for from in [room.deck(), boards, water] {
            room.film(true);
            room.run(0.5);
            room.feet = from;
            room.tick();
            room.film(false);
            let mut last = room.feet;
            for _ in 0..180 {
                room.tick();
                let by = last.distance(room.feet);
                assert!(by < 0.1, "{what}: carried {by:.2} m at once from {last}");
                last = room.feet;
            }
            assert!(last.y > FLOOR - 0.1, "{what}: {from} ended at {last}");
            room.feet = landing(high);
        }
    }
}
