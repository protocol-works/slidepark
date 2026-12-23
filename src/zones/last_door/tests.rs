use relic::prelude::*;

use super::state::{GROWS, HANDLE, HINGE, LAY, LastDoor, OPEN, SWINGS, Stage};
use super::{BEHIND, DOOR, FAR, FLOOR, NEAR};
use crate::interact::film::{Acts, Facts, Machine, Year};

const TICK: f32 = 1.0 / 60.0;

/// Somebody on the way, who walks at `pace` metres in a second along `way`.
struct Walker {
    feet: Vec3,
    look: Vec3,
    year: Year,
    done: u8,
    door: LastDoor,
    acts: Acts,
}

impl Walker {
    fn new(year: Year) -> Self {
        Self {
            feet: DOOR + Vec3::new(0.0, FLOOR, FAR),
            look: Vec3::NEG_Z,
            year,
            done: 0,
            door: LastDoor::default(),
            acts: Acts::default(),
        }
    }

    fn walk(&mut self, velocity: Vec3, seconds: f32) {
        for _ in 0..(seconds / TICK) as u32 {
            self.feet += velocity * TICK;
            (self.acts.put, self.acts.carry, self.acts.onward) = (None, Vec3::ZERO, false);
            let facts = Facts {
                year: self.year,
                feet: Some(self.feet),
                eye: self.feet + Vec3::Y * 1.62,
                look: self.look,
                done: self.done,
                ..Facts::default()
            };
            self.door.step(TICK, &facts, &mut self.acts);
            self.feet += self.acts.carry;
            if let Some((feet, yaw, _)) = self.acts.put {
                self.feet = feet;
                self.look = crate::zone::yaw_forward(yaw);
            }
        }
    }

    /// How far off the line of sight the door is, in radians.
    fn off(&self) -> f32 {
        let to = (DOOR - self.feet).with_y(0.0);
        self.look.with_y(0.0).angle_between(to)
    }
}

#[test]
fn with_the_diamond_nobody_gets_any_nearer() {
    let mut walker = Walker::new(Year::Beside);
    walker.walk(Vec3::NEG_Z * 3.0, 60.0);
    assert!((walker.feet.z - DOOR.z - FAR).abs() < 0.1);
    assert!(walker.door.weary() > 0.99);
    // One hundred and eighty metres: the first frames come at the pace one walks at, and the last twice as fast.
    let each = (FAR + BEHIND) * GROWS.ln();
    let passed = walker.door.passed;
    assert!((1.6..2.3).contains(&(passed * each / 180.0)), "{passed}");
    assert!((walker.door.walked - 180.0).abs() < 0.2);
    assert!(walker.door.heat() > 0.99 && walker.door.weary() > 0.99);
    // Back again, and it is as it was.
    walker.walk(Vec3::Z * 3.0, 60.0);
    assert!(walker.door.passed.abs() < 0.6, "{}", walker.door.passed);
    walker.walk(Vec3::X * 3.0, 20.0);
    assert!((1.2..3.05).contains(&walker.feet.x), "{}", walker.feet);
    // And whoever stands still stays where they are.
    let stood = walker.feet.x;
    walker.walk(Vec3::ZERO, 5.0);
    assert!((walker.feet.x - stood).abs() < 1e-3);
}

#[test]
fn without_them_it_is_six_steps_away_and_where_one_looked() {
    let mut walker = Walker::new(Year::Beside);
    walker.walk(Vec3::NEG_Z * 3.0, 5.0);
    walker.look = Vec3::new(0.4, 0.0, -1.0).normalize();
    let was = walker.off();
    walker.year = Year::Today;
    walker.walk(Vec3::ZERO, 0.1);
    let far = (walker.feet - DOOR).with_y(0.0).length();
    assert!((far - NEAR).abs() < 0.2, "{far}");
    assert!((walker.off() - was).abs() < 0.02);
    // And there is no end to the sea, nor anything else in it.
    walker.walk(Vec3::new(2.0, 0.0, 2.0), 60.0);
    assert!((walker.feet - DOOR).length() < 25.0);
    assert!(walker.door.open < 0.01, "the frames are still there");
}

#[test]
fn the_goggles_are_laid_down_and_then_it_opens() {
    let mut walker = Walker::new(Year::Beside);
    walker.walk(Vec3::ZERO, 3.2);
    walker.year = Year::Today;
    walker.walk(Vec3::ZERO, 1.0);
    assert!(!walker.acts.lays_goggles && walker.acts.open & 1 == 0);
    walker.done = 1 << LAY;
    walker.walk(Vec3::ZERO, 1.0);
    assert!(walker.acts.lays_goggles && matches!(walker.door.stage, Stage::Laid(_)));
    assert!(walker.acts.open & 1 == 0, "nobody has opened it");
    // Right before it: the leaf takes them back, and does not go through them.
    walker.feet = DOOR + Vec3::new(0.1, FLOOR, 1.0);
    walker.done |= 1 << OPEN;
    // Not before there is a star over it.
    walker.walk(Vec3::ZERO, HANDLE + 1.0);
    assert!(matches!(walker.door.stage, Stage::Tried(..)) && walker.acts.open & 1 == 0);
    walker.walk(Vec3::ZERO, 4.0 + SWINGS);
    assert!(walker.feet.z - DOOR.z > 1.1, "{}", walker.feet);
    assert!(walker.door.leaf() > 2.3 && walker.acts.open & 1 == 1);
    assert!(!walker.acts.onward);
    let mut through = false;
    for _ in 0..200 {
        walker.walk(Vec3::NEG_Z * 1.5, TICK * 1.5);
        through |= walker.acts.onward;
    }
    assert!(through, "nobody gets through it");
}

/// Whoever comes without the goggles on gets no nearer either, and it is the look through them that ends it.
#[test]
fn nobody_misses_the_frames() {
    let mut walker = Walker::new(Year::Today);
    walker.walk(Vec3::NEG_Z * 3.0, 30.0);
    assert!((walker.feet.z - DOOR.z - FAR).abs() < 0.1);
    assert!(walker.door.open < 0.01 && walker.door.passed == 0.0 && walker.door.walked > 80.0);
    walker.year = Year::Beside;
    walker.walk(Vec3::ZERO, 4.0);
    assert!(walker.door.open > 0.99);
    walker.year = Year::Today;
    walker.walk(Vec3::ZERO, 0.1);
    assert!(((walker.feet - DOOR).with_y(0.0).length() - NEAR).abs() < 0.2);
}

/// A look that is over before there was anything to be seen changes nothing.
#[test]
fn a_blink_is_not_enough() {
    let mut walker = Walker::new(Year::Today);
    walker.walk(Vec3::ZERO, 1.0);
    walker.year = Year::Beside;
    walker.walk(Vec3::ZERO, 0.6);
    walker.year = Year::Today;
    walker.walk(Vec3::NEG_Z * 3.0, 3.0);
    assert!((walker.feet.z - DOOR.z - FAR).abs() < 0.1);
}

/// Right before the door once the goggles lie there and the star is up.
fn at_the_handle(feet: Vec3) -> Walker {
    let mut walker = Walker::new(Year::Beside);
    walker.walk(Vec3::ZERO, 3.2);
    walker.year = Year::Today;
    walker.done = 1 << LAY;
    walker.walk(Vec3::ZERO, 7.0);
    walker.feet = feet;
    walker
}

/// How far somebody at `feet` is from the leaf.
fn from_leaf(walker: &Walker) -> f32 {
    let leaf = walker.door.leaf();
    let along = Vec3::new(leaf.cos(), 0.0, leaf.sin());
    let off = (walker.feet - HINGE).with_y(0.0);
    (off - along * off.dot(along).clamp(0.0, 0.88)).length()
}

/// The posts and what is shut stop somebody, as they do in the game.
fn stopped(walker: &mut Walker) {
    let free = walker.acts.open & 1 == 1 && walker.feet.x.abs() < 0.4;
    if !free && walker.feet.x.abs() < 0.83 {
        walker.feet.z = walker.feet.z.max(DOOR.z + 0.35);
    }
}

/// However impatient somebody is, the leaf does not go through them, nor they through it, and nobody gets in before
/// the room is there.
#[test]
fn nobody_walks_through_the_leaf() {
    // Whether they try the door as soon as the goggles lie there, or when the star is up.
    for early in [true, false] {
        for x in [-0.3, 0.0, 0.3, 0.6] {
            for pace in [0.0, 1.5, 2.8, 5.0] {
                let mut walker = at_the_handle(DOOR + Vec3::new(x, FLOOR, 1.1));
                if early {
                    walker.door.stage = Stage::Laid(1.0);
                }
                for tick in 0..((0.5 + 6.6 + SWINGS) / TICK) as u32 {
                    if tick == 30 {
                        walker.done |= 1 << OPEN;
                    }
                    let was = walker.feet;
                    walker.walk(Vec3::NEG_Z * pace, TICK * 1.5);
                    stopped(&mut walker);
                    assert!(from_leaf(&walker) > 0.3, "{x} {pace}: {}", walker.feet);
                    assert!(walker.feet.distance(was) < 0.12, "{x} {pace}: thrown");
                    if walker.acts.onward {
                        assert!(walker.door.glare() < 0.02);
                        break;
                    }
                }
                // Nobody ends up behind it.
                assert!(walker.feet.x > -0.31, "{x} {pace}: {}", walker.feet);
            }
        }
    }
}

/// Somebody who walks round a post, as closely as they get, is not thrown through the door.
#[test]
fn nobody_is_thrown_round_the_hinge() {
    for way in [-1.0, 1.0] {
        for round in [0.45, 0.6, 0.9, 1.3] {
            let mut walker = at_the_handle(HINGE + Vec3::new(-round, FLOOR, 0.0));
            for _ in 0..1500 {
                let was = walker.feet;
                let off = (walker.feet - HINGE).with_y(0.0);
                let out = off.normalize_or(Vec3::X);
                let to = Vec3::Y.cross(out) * way - out * (off.length() - round) * 3.0;
                walker.walk(to * 1.5, TICK * 1.5);
                assert!(walker.feet.distance(was) < 0.1, "{way} {round}: {was}");
            }
        }
    }
}

/// From behind it is an empty frame, and one comes out before it.
#[test]
fn from_behind_nothing_begins() {
    let mut walker = at_the_handle(DOOR + Vec3::new(0.0, FLOOR, -3.0));
    walker.done |= 1 << OPEN;
    walker.walk(Vec3::ZERO, HANDLE + SWINGS + 0.5);
    walker.look = Vec3::Z;
    for _ in 0..240 {
        walker.walk(Vec3::Z * 1.5, TICK * 1.5);
        assert!(!walker.acts.onward);
    }
    assert!(walker.feet.z > 2.0);
}
