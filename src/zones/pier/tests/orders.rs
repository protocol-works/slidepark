//! The things of today used in the wrong order, given away, and left in either year: there is always a
//! way on, and what the room says is so.

use super::*;
use crate::interact::film::Year;
use state::GENTLEMAN;

impl Room {
    /// Water from `item`, and the player at the lighthouse in 1936.
    fn wet_with(&mut self, item: usize) {
        self.take(item);
        self.film(true);
        self.feet = Vec3::new(-0.9, 0.0, 5.0);
        self.run(0.2);
        self.let_go(item, Vec3::new(4.0, 1.0, -1.0));
        self.until("the boat", 30.0, |pier| pier.ferry.along < 0.1);
        assert!(self.did(state::STEP_WATER));
        self.feet = landing(0);
        self.run(0.5);
    }

    /// Gives the colour of the held `item` to the lighthouse, as the game does it.
    fn light_with(&mut self, item: usize) {
        assert_eq!(
            self.now.pass_colour(item, Taker::Spot(LIGHTHOUSE)),
            Some(true)
        );
        self.done |= 1 << state::STEP_LIGHT;
        self.until("the light on the moon", 40.0, |pier| {
            pier.lamp == state::Lamp::Resting
        });
    }

    /// What the player is told now.
    pub(super) fn told(&mut self) -> &'static str {
        self.tick();
        self.truly();
        let film = self.now.film.as_ref().expect("it is a film set");
        film.acts.objective.unwrap_or_default()
    }

    /// Panics if what the room says is not so.
    pub(super) fn truly(&self) {
        let film = self.now.film.as_ref().expect("it is a film set");
        let Some(line) = film.acts.objective else {
            assert!(self.pier.borrow().through(), "nothing is said");
            return;
        };
        let items = &self.now.items;
        let grey = |item: usize| !film.tints[item].colour;
        let held = [LIFEBUOY, BEACH_BALL]
            .into_iter()
            .find(|i| items[*i].is_held());
        let holds_moon = items[PAPER_MOON].is_held();
        let today = |item: usize| film.tints[item].year == Year::Today;
        let near = |item: usize| {
            let at = items[item].pose.position;
            !items[item].is_held() && at.distance(self.game.items[item].home.position) < 1.0
        };
        let so = [
            ("What you hold has a colour", held.is_some_and(|i| !grey(i))),
            ("Its colour is gone", held.is_some_and(grey)),
            ("a lifebuoy hangs", today(LIFEBUOY) && near(LIFEBUOY)),
            ("a beach ball lies", today(BEACH_BALL) && near(BEACH_BALL)),
            ("The lifebuoy has a colour", !grey(LIFEBUOY)),
            ("The beach ball has a colour", !grey(BEACH_BALL)),
            (
                "Lifebuoy and ball are grey",
                grey(LIFEBUOY) && grey(BEACH_BALL),
            ),
            ("What you hold is just as round", held == Some(BEACH_BALL)),
            (
                "Something of today is just as round",
                held != Some(BEACH_BALL) && !grey(BEACH_BALL),
            ),
            ("The red boat goes", self.pier.borrow().ferry.afloat()),
            (
                "is filling up",
                self.done & 1 != 0 && !self.pier.borrow().ferry.afloat(),
            ),
            (
                "hold the grey ball",
                held == Some(BEACH_BALL) && grey(BEACH_BALL),
            ),
            (
                "The ball is as grey as the moon",
                held.is_none_or(|i| i != BEACH_BALL) && grey(BEACH_BALL),
            ),
            (
                "Throw the ball in the sea",
                held == Some(BEACH_BALL) && !grey(BEACH_BALL),
            ),
            (
                "Bring the ball. The sea washes",
                held != Some(BEACH_BALL) && !grey(BEACH_BALL),
            ),
            (
                "Only the lifebuoy and the ball",
                !grey(LIFEBUOY) && !grey(BEACH_BALL),
            ),
            ("Take the moon,", !holds_moon),
            ("Take the moon along", holds_moon),
            ("Fetch the moon", !holds_moon),
            ("Carry the moon", holds_moon),
            ("Throw the moon", holds_moon),
            ("throw the moon", holds_moon),
            (
                "stopped on the moon",
                self.pier.borrow().lamp == state::Lamp::Resting,
            ),
        ];
        for (words, so) in so {
            assert!(!line.contains(words) || so, "it is not so: {line:?}");
        }
    }

    /// Lets a while pass, and hears both what is said at first and what is said to who is stuck.
    pub(super) fn waits(&mut self) -> &'static str {
        for _ in 0..155 {
            self.run(1.0);
            self.truly();
        }
        self.told()
    }
}

#[test]
fn the_ball_on_the_sea_and_the_lifebuoy_on_the_lighthouse() {
    let mut room = Room::new(60.0);
    room.wet_with(BEACH_BALL);
    assert!(room.waits().contains("colour"));
    room.film(false);
    room.take(LIFEBUOY);
    room.film(true);
    assert!(room.waits().contains("Give it to the lantern"));
    room.light_with(LIFEBUOY);
    // Now the ring is grey, and so is the ball, which the first wave has washed.
    assert!(room.waits().contains("The ball is as grey as the moon"));
    room.let_go(LIFEBUOY, Vec3::ZERO);
    // Whoever takes it home and back has it in colour again.
    room.take(BEACH_BALL);
    room.film(false);
    room.run(0.5);
    room.film(true);
    assert!(room.waits().contains("Throw the ball in the sea"));
    assert!(room.coloured(BEACH_BALL));
    // The lighthouse takes a second colour.
    assert_eq!(
        room.now.pass_colour(BEACH_BALL, Taker::Spot(LIGHTHOUSE)),
        Some(true)
    );
    assert!(room.waits().contains("hold the grey ball up"));
    assert_eq!(room.now.swap(&room.game, 0, BEACH_BALL), Some(PAPER_MOON));
    room.done |= 1 << state::STEP_MOON;
    assert!(room.waits().contains("Carry the moon"));
    room.let_go(PAPER_MOON, Vec3::new(-1.0, 0.0, 1.0));
    assert!(room.waits().contains("Take the moon"));
}

#[test]
fn what_is_said_is_so_wherever_things_are() {
    // Each of the two in turn: left in 1936, spent on the lighthouse, left there grey, and taken home.
    for item in [LIFEBUOY, BEACH_BALL] {
        for done in [0_u8, 0b1, 0b11] {
            let mut room = Room::new(30.0);
            room.done = done;
            room.now.restore_film(&room.game, done, Story::default());
            room.waits();
            room.take(item);
            room.waits();
            room.film(true);
            room.feet = landing(0);
            room.waits();
            assert_eq!(
                room.now.pass_colour(item, Taker::Spot(LIGHTHOUSE)),
                Some(true)
            );
            if done != 0 {
                room.done |= 1 << state::STEP_LIGHT;
            }
            room.waits();
            room.let_go(item, Vec3::ZERO);
            room.waits();
            let other = LIFEBUOY + BEACH_BALL - item;
            room.film(false);
            room.waits();
            room.take(other);
            room.film(true);
            room.waits();
            // The lighthouse takes the second as well; now neither of them has any left.
            assert_eq!(
                room.now.pass_colour(other, Taker::Spot(LIGHTHOUSE)),
                Some(true)
            );
            room.waits();
            room.let_go(other, Vec3::ZERO);
            room.waits();
            room.take(item);
            room.film(false);
            room.waits();
        }
    }
}

#[test]
fn nothing_that_has_its_colour_is_said_to_be_grey() {
    // A place without a step never counts as done, and so it is called grey for ever.
    let room = Room::new(1.0);
    let film = room.game.film.as_ref().expect("it is a film set");
    assert!(film.spots.iter().all(|spot| spot.step.is_some()));
}

#[test]
fn whoever_comes_back_is_told_to_fetch_the_moon_again() {
    let mut room = Room::new(60.0);
    room.done = 0b111;
    room.now.restore_film(&room.game, 0b111, Story::default());
    room.film(true);
    assert!(room.waits().contains("Bring the ball"));
}

#[test]
fn the_gentleman_throws_a_colour_on_the_sea() {
    let mut room = Room::new(60.0);
    room.take(LIFEBUOY);
    room.film(true);
    room.feet = Vec3::new(-1.4, 0.0, 3.4);
    room.run(0.5);
    assert!(room.now.cradle(&room.game, 1, LIFEBUOY), "he takes it");
    room.until("the water", 8.0, |pier| {
        matches!(pier.sea, state::Sea::Flood(..))
    });
    let at = room.now.items[LIFEBUOY].pose.position;
    assert!(at.x > -0.3 && at.z < 1.5, "on the sea, and not at {at}");
    assert!(room.did(state::STEP_WATER));
    room.until("the boat", 30.0, |pier| pier.ferry.along < 0.1);
    assert!(reachable(&room, room.now.items[LIFEBUOY].pose.position));
}

#[test]
fn what_is_put_down_on_the_jetty_is_not_on_the_sea() {
    let mut room = Room::new(60.0);
    room.take(LIFEBUOY);
    room.film(true);
    room.feet = Vec3::new(-1.4, 0.0, 6.4);
    room.run(0.3);
    room.let_go(LIFEBUOY, Vec3::ZERO);
    room.run(4.0);
    assert_eq!(room.pier.borrow().sea, state::Sea::Painted);
}

#[test]
fn a_colour_thrown_at_the_lighthouse_stays_there() {
    // At the tower, and at the stairs next to it: what leaves the right hand goes a little to the right.
    let marks = [Vec3::new(-0.9, 2.2, 0.9), Vec3::new(-0.4, 1.0, 2.5)];
    for (item, mark) in [LIFEBUOY, BEACH_BALL]
        .into_iter()
        .flat_map(|i| marks.map(|m| (i, m)))
    {
        let mut room = Room::new(60.0);
        let other = LIFEBUOY + BEACH_BALL - item;
        room.wet_with(other);
        room.film(false);
        room.take(item);
        room.film(true);
        // From the end of the jetty, as one throws.
        room.feet = Vec3::new(-0.8, 0.0, 1.4);
        room.run(0.3);
        let hand = room.now.items[item].pose.position;
        let to = TOWER + mark;
        let long = 0.75;
        let way = (to - hand) / long + Vec3::Y * (0.5 * 9.81 * long);
        room.let_go(item, way);
        for _ in 0..60 * 3 {
            room.tick();
        }
        assert!(room.did(state::STEP_LIGHT), "{item} left nothing");
        let film = room.now.film.as_ref().expect("a film set");
        assert!(!film.tints[item].colour, "{item} still has it");
        assert!(film.warm(LIGHTHOUSE), "the lighthouse has not");
        assert!(matches!(room.now.items[item].place, Place::Loose(_)));
        room.until("the light on the moon", 40.0, |pier| {
            pier.lamp == state::Lamp::Resting
        });
        room.run(6.0);
        room.truly();
        assert!(reachable(&room, room.now.items[item].pose.position));
    }
}

#[test]
fn a_throw_from_the_jetty_is_strong_enough_for_the_lighthouse() {
    // As the hand throws it, along the look: at the foot of the tower, halfway up, at the top.
    for item in [LIFEBUOY, BEACH_BALL] {
        for high in [1.5, 3.0, 4.5, 6.0] {
            let mut room = Room::new(60.0);
            room.wet_with(LIFEBUOY + BEACH_BALL - item);
            room.film(false);
            room.take(item);
            room.film(true);
            room.feet = Vec3::new(-0.8, 0.0, 1.4);
            room.run(0.3);
            let eye = room.feet + Vec3::Y * 1.62;
            let look = (TOWER + Vec3::Y * high - eye).normalize();
            room.let_go(item, look * 5.5 + Vec3::Y * 1.3);
            room.run(3.0);
            assert!(room.did(state::STEP_LIGHT), "{item} at {high} m");
        }
    }
}

#[test]
fn what_leaves_a_hand_on_the_stairs_has_not_hit_them_yet() {
    for velocity in [Vec3::ZERO, Vec3::new(1.0, 2.0, 7.0)] {
        let mut room = Room::new(60.0);
        room.wet_with(LIFEBUOY);
        room.film(false);
        room.take(BEACH_BALL);
        room.film(true);
        room.feet = landing(1);
        room.run(0.3);
        room.let_go(BEACH_BALL, velocity);
        room.run(0.15);
        assert!(!room.did(state::STEP_LIGHT), "{velocity}");
    }
}

#[test]
fn what_is_put_down_at_the_lighthouse_keeps_its_colour() {
    let mut room = Room::new(60.0);
    room.wet_with(LIFEBUOY);
    room.film(false);
    room.take(BEACH_BALL);
    room.film(true);
    room.feet = TOWER + Vec3::new(-2.2, 0.0, 2.3);
    room.run(0.3);
    room.let_go(BEACH_BALL, Vec3::ZERO);
    room.run(3.0);
    assert!(!room.did(state::STEP_LIGHT));
}

#[test]
fn the_boat_is_greeted_once() {
    let mut room = Room::new(60.0);
    room.wet_with(LIFEBUOY);
    assert!(room.pier.borrow().hails(), "it has only just come");
    room.run(6.0);
    assert!(!room.pier.borrow().hails());
}

#[test]
fn the_gentleman_throws_whatever_he_is_given_on_the_sea() {
    for (item, spent) in [(BEACH_BALL, false), (BEACH_BALL, true), (LIFEBUOY, false)] {
        let mut room = Room::new(60.0);
        room.wet_with(LIFEBUOY + BEACH_BALL - item);
        room.film(false);
        room.take(item);
        room.film(true);
        room.feet = Vec3::new(-1.4, 0.0, 2.2);
        room.run(0.5);
        if spent {
            room.now.pass_colour(item, Taker::Spot(LIGHTHOUSE));
        }
        assert!(room.now.cradle(&room.game, 1, item), "he takes it");
        room.run(0.8);
        let palm = room.pier.borrow().guests[GENTLEMAN].posture().palm;
        assert!(palm.distance(room.now.items[item].pose.position) < 0.35);
        // Nobody gets stuck by looking away: he waits.
        room.film(false);
        room.run(6.0);
        room.film(true);
        room.until("the throw", 9.0, |pier| !pier.busy());
        let at = room.now.items[item].pose.position;
        assert!(at.x > 0.2, "on the sea, and not at {at}");
        // And the sea brings it back to whoever gave it to him.
        room.run(12.0);
        // Beside the boat, if it does not get past that: one step to the end of the jetty.
        if !room.at_hand(item) {
            room.feet = Vec3::new(-0.6, 0.0, 1.2);
        }
        assert!(
            room.at_hand(item),
            "at {}",
            room.now.items[item].pose.position
        );
        let state = &room.now.items[item];
        assert!(matches!(state.place, Place::Loose(_)), "{state:?}");
        assert!(reachable(&room, state.pose.position), "{state:?}");
        let film = room.now.film.as_ref().expect("a film set");
        assert_eq!(film.tints[item].colour, !spent, "it is as it was");
        assert!(!room.pier.borrow().busy(), "his hand is free again");
    }
}

#[test]
fn one_gets_out_of_the_water_at_the_lighthouse_the_boards_and_the_jetty() {
    use crate::input::Input;
    use crate::player::Player;
    use crate::zone::Pose;

    let shore = |room: &Room, what: usize| {
        let boards = room.pier.borrow().board(2);
        let west = TOWER.x - plan::STAIR.1;
        [
            // Where one starts in the water, and the point one walks towards.
            (
                Vec3::new(west - 1.4, 0.0, -4.6),
                Vec3::new(west + 0.5, 0.0, -4.6),
            ),
            (boards + Vec3::new(-2.0, 0.0, 0.0), boards),
            (Vec3::new(-4.2, 0.0, 6.4), Vec3::new(-1.5, 0.0, 6.4)),
            (Vec3::new(5.0, 0.0, 9.0), Vec3::new(5.0, 0.0, 12.6)),
        ][what]
    };
    for what in 0..4 {
        let mut room = Room::new(60.0);
        room.fetch_the_moon();
        room.let_go(PAPER_MOON, Vec3::ZERO);
        room.feet = script::ARRIVAL;
        // Whatever it hangs over, the sea is somewhere under it.
        room.run(12.0);
        let (from, to) = shore(&room, what);
        let wades = room.pier.borrow().tide.level - tide::WADES;
        let start = from.with_y(wades.max(FLOOR) + 0.05);
        let mut player = Player::at(Pose::facing(start, to));
        let forward = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut out = false;
        for _ in 0..60 * 9 {
            player.step(room.dt, &forward, &room.walkers);
            room.feet = player.feet;
            room.look = player.look_dir();
            room.tick();
            player.feet = room.feet;
            let level = room.pier.borrow().tide.level;
            if player.feet.y > level && player.grounded {
                out = true;
                break;
            }
        }
        assert!(out, "shore {what}: still in the water at {}", player.feet);
    }
}

#[test]
fn the_goggles_come_off_in_shallow_water_and_go_on_out_of_it() {
    use crate::input::Input;
    use crate::player::Player;
    use crate::zone::Pose;

    let mut room = Room::new(60.0);
    room.wet_with(BEACH_BALL);
    let wades = room.pier.borrow().tide.level - tide::WADES;
    let mut player = Player::at(Pose::facing(
        Vec3::new(-6.0, wades + 0.02, 3.0),
        Vec3::new(-6.0, wades, -3.0),
    ));
    for (film, floor) in [(true, wades), (false, FLOOR), (true, wades)] {
        room.film(film);
        for _ in 0..180 {
            player.step(room.dt, &Input::default(), &room.walkers);
            room.feet = player.feet;
            room.tick();
            player.feet = room.feet;
        }
        assert!(
            (player.feet.y - floor).abs() < 0.12,
            "stands at {} and not at {floor}",
            player.feet.y
        );
        // On the bottom of the tank they stay off: one would stand in open water.
        let on = room.now.film.as_ref().expect("a film set");
        assert_eq!(on.acts.refuses.is_some(), !film);
    }
    room.film(false);
    for (feet, dry) in [
        (Vec3::new(0.3, FLOOR, 8.7), false),
        (Vec3::new(0.3, -0.6, 10.6), true),
        (Vec3::new(0.3, 0.0, 12.8), true),
        (Vec3::new(-1.5, 0.0, 6.0), true),
    ] {
        room.feet = feet;
        room.run(0.3);
        let film = room.now.film.as_ref().expect("a film set");
        assert_eq!(film.acts.refuses.is_none(), dry, "{feet}");
    }
}

#[test]
fn the_top_landing_is_roped_off_until_the_sea_is_up() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    let shut = |room: &Room| {
        let film = room.now.film.as_ref().expect("a film set");
        film.acts.open & (1 << state::GATE) == 0
    };
    assert!(shut(&room));
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.feet = landing(3);
    room.run(3.0);
    assert!(shut(&room), "there is nothing under it");
    room.take(PAPER_MOON);
    room.until("high water", 20.0, |pier| pier.tide.level > HIGH - 0.2);
    assert!(!shut(&room));
}

#[test]
fn a_ball_that_is_grey_when_the_light_comes_on_is_ready() {
    let mut room = Room::new(60.0);
    room.wet_with(LIFEBUOY);
    room.film(false);
    room.take(BEACH_BALL);
    room.film(true);
    room.light_with(BEACH_BALL);
    assert!(room.told().contains("What you hold is just as round"));
    room.let_go(BEACH_BALL, Vec3::new(-1.0, 0.5, 1.0));
    assert!(room.waits().contains("The ball is as grey as the moon"));
}
