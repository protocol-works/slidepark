//! What still has its colour and gets into the sea leaves it there; what floats comes within reach; and
//! whatever is used first, and for what, the moon can be had.

use super::*;
use crate::interact::film::Year;
use state::{GENTLEMAN, HIS_HAND};

/// How far from the eye the middle of a ball may be to be taken: an arm's length, and its radius.
const ARM: f32 = 2.1 + 0.3;

impl Room {
    pub(super) fn coloured(&self, item: usize) -> bool {
        self.now.film.as_ref().expect("a film set").tints[item].colour
    }

    /// Lets `seconds` pass and collects what is said meanwhile.
    pub(super) fn listens(&mut self, seconds: f32) -> Vec<&'static str> {
        let mut said = Vec::new();
        for _ in 0..(seconds / self.dt) as u32 {
            self.tick();
            said.extend(self.now.film.as_ref().and_then(|film| film.acts.toast));
        }
        said
    }

    pub(super) fn at(&self, item: usize) -> Vec3 {
        self.now.items[item].pose.position
    }

    /// Fetches `item` from today or from where it lies in 1936.
    pub(super) fn fetch(&mut self, item: usize) {
        let film = self.now.film.as_ref().expect("a film set");
        let today = film.tints[item].year == Year::Today;
        self.film(!today);
        self.take(item);
        self.film(true);
        self.tick();
    }

    /// A sea of water, lit with the lifebuoy that made it, and the ball in the hand, in colour.
    pub(super) fn bright_ball(&mut self) {
        self.fetch(LIFEBUOY);
        self.pour(LIFEBUOY, false);
        self.fetch(LIFEBUOY);
        self.lights(LIFEBUOY);
        self.let_go(LIFEBUOY, Vec3::ZERO);
        self.fetch(BEACH_BALL);
        assert!(self.coloured(BEACH_BALL));
    }

    /// Water from the held `item`, thrown or handed to the gentleman.
    pub(super) fn pour(&mut self, item: usize, handed: bool) {
        self.feet = Vec3::new(-1.3, 0.0, 3.2);
        self.run(0.3);
        if handed {
            assert!(self.now.cradle(&self.game, HIS_HAND, item));
        } else {
            self.let_go(item, Vec3::new(4.0, 1.5, -2.0));
        }
        self.until("the boat", 40.0, |pier| pier.ferry.along < 0.1);
        assert!(self.did(state::STEP_WATER));
        self.run(3.0);
    }

    /// Gives the lighthouse the colour of the held `item`, and lets the sea turn.
    fn lights(&mut self, item: usize) {
        self.feet = landing(0);
        self.tick();
        assert_eq!(
            self.now.pass_colour(item, Taker::Spot(LIGHTHOUSE)),
            Some(true)
        );
        self.done |= 1 << state::STEP_LIGHT;
        self.until("the sea", 40.0, |pier| {
            pier.front() > 26.0 && pier.lamp == state::Lamp::Resting
        });
    }

    /// Why a thing in colour does not change places with the moon, if the room has its own words.
    fn reason(&self) -> Option<&'static str> {
        self.now.film.as_ref().and_then(|film| film.acts.bright)
    }

    /// Whether somebody who stands where the player is, or a step from there, gets hold of `item`.
    pub(super) fn at_hand(&self, item: usize) -> bool {
        let at = self.at(item);
        let off = (at - self.feet).with_y(0.0);
        let steps = off.normalize_or_zero() * off.length().min(0.35);
        (self.feet + steps + Vec3::Y * 1.62).distance(at) < ARM
    }
}

#[test]
fn a_ball_thrown_at_the_moon_comes_back_grey() {
    let mut room = Room::new(60.0);
    room.bright_ball();
    // Looking up at it with the ball in hand one is told what would help.
    let eye = room.feet + Vec3::Y * 1.62;
    room.look = (plan::MOON - eye).normalize();
    room.run(1.0);
    assert!(room.reason().is_some_and(|why| why.contains("wash it off")));
    assert!(room.told().contains("wash its colour off"));
    let way = (plan::MOON - eye).normalize() * 8.0 + Vec3::Y;
    room.let_go(BEACH_BALL, way);
    let said = room.listens(6.0);
    assert!(
        said.contains(&"The sea washes the colour off"),
        "{said:?}, at {}",
        room.at(BEACH_BALL)
    );
    assert!(!room.coloured(BEACH_BALL));
    let gave = room.pier.borrow().tinted()[1].expect("the sea has the colour");
    assert!(gave.1 > 3.0 && gave.2 > 0.5, "{gave:?}");
    room.run(16.0);
    assert!(room.at_hand(BEACH_BALL), "it is at {}", room.at(BEACH_BALL));
    // One is told by then where it has got to.
    assert!(room.told().contains("The ball is as grey as the moon. It "));
    room.take(BEACH_BALL);
    assert_eq!(room.now.swap(&room.game, 0, BEACH_BALL), Some(PAPER_MOON));
    // What the sea was given does not go again.
    room.run(20.0);
    assert!(room.pier.borrow().tinted()[1].is_some_and(|gave| gave.2 > 0.2));
}

#[test]
fn before_the_lighthouse_has_its_colour_the_sea_takes_none() {
    let mut room = Room::new(60.0);
    room.fetch(LIFEBUOY);
    room.pour(LIFEBUOY, false);
    room.fetch(BEACH_BALL);
    room.feet = Vec3::new(-0.8, 0.0, 1.6);
    room.run(0.2);
    room.let_go(BEACH_BALL, Vec3::new(3.0, 2.0, 1.0));
    room.run(12.0);
    for item in [LIFEBUOY, BEACH_BALL] {
        assert!(room.coloured(item), "{item} is needed yet");
    }
    assert_eq!(room.reason(), None, "the sea is no help yet");
    // What still floats there when the first wave comes gives it what it has.
    room.fetch(LIFEBUOY);
    room.lights(LIFEBUOY);
    room.run(3.0);
    assert!(!room.coloured(BEACH_BALL));
}

#[test]
fn he_waits_with_his_throw_until_somebody_looks() {
    let throws = |room: &Room| room.now.items[LIFEBUOY].lies();
    for looks in [true, false] {
        let mut room = Room::new(60.0);
        room.fetch(LIFEBUOY);
        room.feet = Vec3::new(-1.4, 0.0, 3.4);
        room.look = Vec3::Z;
        room.run(0.5);
        assert!(room.now.cradle(&room.game, HIS_HAND, LIFEBUOY));
        let said = room.listens(3.0);
        assert!(said.contains(&"He draws back his arm"), "{said:?}");
        assert!(!throws(&room), "nobody has seen it");
        if looks {
            let head = room.pier.borrow().guests[GENTLEMAN].head();
            room.look = (head - room.feet - Vec3::Y * 1.62).normalize();
            room.run(0.2);
        } else {
            room.run(3.6);
        }
        assert!(throws(&room), "looks: {looks}");
        room.until("the water", 5.0, |pier| {
            matches!(pier.sea, state::Sea::Flood(..))
        });
    }
}

/// How the ball loses its colour in the end.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Drains {
    Thrown,
    Handed,
    Dropped,
    Lighthouse,
    Ring,
}

#[test]
fn whatever_is_used_first_the_moon_can_be_had() {
    use Drains::{Dropped, Handed, Lighthouse, Ring, Thrown};
    for first in [LIFEBUOY, BEACH_BALL] {
        for handed in [false, true] {
            for second in [LIFEBUOY, BEACH_BALL] {
                for drains in [Thrown, Handed, Dropped, Lighthouse, Ring] {
                    let what = format!("{first} {handed} {second} {drains:?}");
                    let mut room = Room::new(60.0);
                    room.fetch(first);
                    room.pour(first, handed);
                    // The one that made the sea floats there and still has its colour.
                    assert!(room.coloured(first), "{what}");
                    room.fetch(second);
                    assert!(room.coloured(second), "{what}");
                    room.lights(second);
                    room.let_go(second, Vec3::ZERO);
                    room.run(4.0);
                    room.fetch(BEACH_BALL);
                    if room.coloured(BEACH_BALL) {
                        room.feet = Vec3::new(-1.3, 0.0, 2.6);
                        room.run(0.3);
                        match drains {
                            Thrown => room.let_go(BEACH_BALL, Vec3::new(-4.0, 3.0, -5.0)),
                            Handed => assert!(room.now.cradle(&room.game, HIS_HAND, BEACH_BALL)),
                            Dropped => {
                                room.feet = room.deck();
                                room.hand.x = 1.2;
                                room.run(0.2);
                                room.let_go(BEACH_BALL, Vec3::X * 0.8);
                                room.hand.x = 0.0;
                            }
                            Lighthouse | Ring => {
                                let taker = if drains == Ring {
                                    Taker::Item(LIFEBUOY)
                                } else {
                                    Taker::Spot(LIGHTHOUSE)
                                };
                                let gone = room.now.pass_colour(BEACH_BALL, taker);
                                assert!(gone.is_some(), "{what}");
                                room.let_go(BEACH_BALL, Vec3::ZERO);
                            }
                        }
                        room.feet = Vec3::new(-1.3, 0.0, 2.6);
                        for _ in 0..26 {
                            room.run(1.0);
                            room.truly();
                        }
                        assert!(
                            room.at_hand(BEACH_BALL) || reachable(&room, room.at(BEACH_BALL)),
                            "{what}: {}",
                            room.at(BEACH_BALL)
                        );
                        room.fetch(BEACH_BALL);
                    }
                    assert!(!room.coloured(BEACH_BALL), "{what}");
                    let gives = room.now.swap(&room.game, 0, BEACH_BALL);
                    assert_eq!(gives, Some(PAPER_MOON), "{what}");
                }
            }
        }
    }
}

#[test]
fn what_floats_in_the_far_corners_comes_within_reach() {
    let corners = [
        // The drapes are heaped up along the walls.
        Vec3::new(-8.8, 1.0, -13.3),
        Vec3::new(8.8, 1.0, -13.3),
        Vec3::new(-8.8, 1.0, 11.4),
        Vec3::new(8.8, 1.0, 11.4),
        Vec3::new(4.4, 1.0, -13.0),
    ];
    let mut lost = Vec::new();
    for item in [LIFEBUOY, BEACH_BALL, PAPER_MOON] {
        for corner in corners {
            for (place, stands) in [
                Vec3::new(-0.8, 0.0, 1.5),
                landing(0),
                Vec3::ZERO,
                Vec3::ONE,
                Vec3::new(-1.0, 0.0, 11.0),
            ]
            .into_iter()
            .enumerate()
            {
                let mut room = Room::new(60.0);
                if item == PAPER_MOON {
                    room.fetch_the_moon();
                } else {
                    room.bright_ball();
                    if item == LIFEBUOY {
                        room.let_go(BEACH_BALL, Vec3::ZERO);
                        room.fetch(LIFEBUOY);
                    }
                }
                room.feet = corner - Vec3::Y;
                room.hand = Vec3::Y;
                room.tick();
                room.let_go(item, Vec3::ZERO);
                // In the boat, or on one of the rafts.
                let afloat = |room: &Room| match place {
                    2 => room.deck(),
                    3 => room.pier.borrow().board(1),
                    _ => stands,
                };
                // The moon may lie down in the boat on its way: that comes as well.
                let comes = |room: &Room| {
                    let aboard = item == PAPER_MOON && room.pier.borrow().moon_aboard();
                    room.at_hand(item) || aboard
                };
                for _ in 0..60 * 34 {
                    room.feet = afloat(&room);
                    room.tick();
                    if comes(&room) {
                        break;
                    }
                }
                if !comes(&room) {
                    let (at, feet) = (room.at(item), room.feet);
                    lost.push(format!("{item} from {corner:.1} to {feet:.1}: at {at:.2}"));
                }
            }
        }
    }
    assert!(lost.is_empty(), "out of reach:\n{}", lost.join("\n"));
}

#[test]
fn at_high_water_it_comes_to_the_top_of_the_stairs() {
    for (x, z) in [(-9.0, -9.0), (9.0, 9.0), (-6.0, 6.0)] {
        let mut room = Room::new(60.0);
        room.bright_ball();
        room.pier.borrow_mut().tide.level = plan::REST;
        room.let_go(BEACH_BALL, Vec3::new(3.0, 1.0, 5.0));
        room.run(25.0);
        room.fetch(BEACH_BALL);
        assert!(!room.coloured(BEACH_BALL));
        assert_eq!(room.now.swap(&room.game, 0, BEACH_BALL), Some(PAPER_MOON));
        for index in 0..4 {
            room.feet = landing(index);
            room.run(4.0);
        }
        let level = room.pier.borrow().tide.level;
        room.let_go(PAPER_MOON, Vec3::ZERO);
        room.run(1.0);
        // The ring, which has been lying about down there, is thrown away once more from up here.
        room.fetch(LIFEBUOY);
        room.hand = Vec3::new(x, level + 0.8, z) - landing(3);
        room.tick();
        room.let_go(LIFEBUOY, Vec3::ZERO);
        room.hand = Vec3::new(0.0, 1.24, -0.5);
        let mut near = false;
        for _ in 0..60 * 34 {
            room.tick();
            near = near || room.at_hand(LIFEBUOY);
        }
        assert!(near, "from {x}, {z}: at {}", room.at(LIFEBUOY));
    }
}

#[test]
fn the_ring_that_made_the_sea_comes_past_the_boat() {
    // Wherever one stands on the jetty, whether the boat lies there or not.
    for z in [1.5, 2.5, 3.5, 5.0, 8.0] {
        let mut room = Room::new(60.0);
        room.fetch(LIFEBUOY);
        room.feet = Vec3::new(-1.3, 0.0, z);
        room.run(0.3);
        assert!(room.now.cradle(&room.game, HIS_HAND, LIFEBUOY));
        room.until("the boat", 40.0, |pier| pier.ferry.along < 0.1);
        room.run(12.0);
        let at = room.at(LIFEBUOY);
        // One goes to the edge for it, and a step along that where the boat lies.
        room.feet.x = -0.6;
        room.feet.z += (at.z - z).clamp(-1.4, 1.4);
        assert!(room.at_hand(LIFEBUOY), "from {z}: at {at}");
    }
}
