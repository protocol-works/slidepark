use relic::prelude::*;

use super::state::{COME, GROWS, HANDLE, HINGE, LAY, LOOK, LastDoor, OPEN, STANDS, SWINGS, Stage};
use super::{BEHIND, DOOR, FAR, FLOOR, band};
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

    /// In the tunnel, once it has begun.
    fn inside() -> Self {
        let mut walker = Self::new(Year::Today);
        walker.walk(Vec3::ZERO, 0.1);
        walker.year = Year::Beside;
        walker.walk(Vec3::ZERO, 3.2);
        assert!(walker.acts.steps & (1 << LOOK) != 0);
        walker
    }

    fn walk(&mut self, velocity: Vec3, seconds: f32) {
        for _ in 0..(seconds / TICK) as u32 {
            self.feet += velocity * TICK;
            (self.acts.carry, self.acts.onward) = (Vec3::ZERO, false);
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
        }
    }

    /// How far before the door they are.
    fn before(&self) -> f32 {
        self.feet.z - DOOR.z
    }
}

/// The door holds back like a rubber band while all of the tunnel goes by, and in the end it gives.
#[test]
fn the_tunnel_goes_by_and_then_the_door_is_there() {
    let mut walker = Walker::inside();
    let pace = 2.8;
    walker.walk(Vec3::NEG_Z * pace, 31.0);
    assert!(walker.before() > FAR * 0.8, "{}", walker.before());
    // By then they have come through all there is, and the ribbons are back round the door.
    assert!(walker.door.passed > 21.0, "{}", walker.door.passed);
    assert!(walker.door.heat() > 0.99 && walker.door.walked > 65.0);
    assert!(walker.acts.steps & (1 << COME) == 0);
    walker.walk(Vec3::NEG_Z * pace, 3.7);
    assert!(walker.before() < 3.4, "{}", walker.before());
    assert!(walker.acts.steps & (1 << COME) != 0);
    assert!(walker.door.passed > 23.0, "{}", walker.door.passed);
    // There it is as in any other room.
    let was = walker.feet;
    walker.walk(Vec3::new(-0.5, 0.0, -0.5), 1.0);
    assert!((walker.feet - was - Vec3::new(-0.5, 0.0, -0.5)).length() < 0.03);
    // And whoever steps back to look at it goes no farther than they walk.
    walker.walk(Vec3::Z * 1.4, 2.0);
    assert!(
        (walker.feet.z - was.z - 2.3).abs() < 0.05,
        "{}",
        walker.feet
    );
}

/// Which frame the walker is just going through: the frames come towards them, and they go towards the door.
fn goes_through(walker: &Walker) -> f32 {
    let far = (FAR + BEHIND) / (walker.before() + BEHIND);
    walker.door.passed + far.ln() / GROWS.ln()
}

/// The frames go by faster than ever while the door comes, and with it they come to rest.
#[test]
fn it_all_rushes_past_in_the_end() {
    let mut walker = Walker::inside();
    let mut paces = Vec::new();
    while walker.acts.steps & (1 << COME) == 0 {
        let was = goes_through(&walker);
        walker.walk(Vec3::NEG_Z * 2.8, 0.101);
        paces.push((walker.before(), (goes_through(&walker) - was) / 0.1));
        assert!(paces.len() < 400);
    }
    let most = |near: std::ops::Range<f32>| {
        (paces.iter().filter(|(at, _)| near.contains(at)))
            .fold(0.0, |most, (_, pace)| pace.max(most))
    };
    let (walk, rush) = (most(13.5..FAR), most(3.0..12.9));
    assert!(rush > walk * 1.6, "{rush} after {walk}");
    // Never so many that it flickers.
    assert!(rush < 2.8, "{rush}");
    assert!(paces[paces.len() - 1].1 < walk, "{:?}", paces.last());
}

/// Whoever runs sees all of it too.
#[test]
fn nobody_gets_through_it_faster_by_running() {
    let mut walker = Walker::inside();
    walker.walk(Vec3::NEG_Z * 5.2, 30.0);
    assert!(walker.before() > FAR * 0.7, "{}", walker.before());
    walker.walk(Vec3::NEG_Z * 5.2, 4.7);
    assert!(walker.acts.steps & (1 << COME) != 0);
}

/// Whoever comes in with the diamond already showing sees the empty sea first, and then how the tunnel opens.
#[test]
fn nobody_misses_the_empty_sea() {
    let mut walker = Walker::new(Year::Beside);
    walker.walk(Vec3::NEG_Z * 2.8, 2.0);
    assert!(walker.door.open == 0.0 && walker.acts.steps == 0 && !walker.acts.together);
    walker.walk(Vec3::ZERO, 7.5);
    assert!(
        (0.1..0.6).contains(&walker.door.open),
        "{}",
        walker.door.open
    );
    // Whoever has seen it does not wait.
    let mut walker = Walker::new(Year::Today);
    walker.walk(Vec3::ZERO, 0.5);
    walker.year = Year::Beside;
    walker.walk(Vec3::ZERO, 0.1);
    assert!(walker.door.open > 0.0);
}

/// Nothing moves for who stands still, and nobody is thrown, whichever way they walk and however fast.
#[test]
fn nobody_is_moved_who_does_not_move() {
    let mut walker = Walker::inside();
    for (pace, seconds) in [
        (-2.8, 33.6),
        (-5.2, 0.4),
        (2.8, 3.0),
        (-2.8, 4.5),
        (5.2, 14.0),
    ] {
        for _ in 0..(seconds / TICK) as u32 {
            let was = walker.feet;
            walker.walk(Vec3::Z * pace, TICK * 1.5);
            let went = walker.feet.distance(was);
            assert!(went < pace.abs() * TICK * 2.6, "{pace}: {went}");
        }
        let stood = (walker.feet, walker.door.passed, walker.door.walked);
        walker.walk(Vec3::ZERO, 1.0);
        assert!(walker.feet.distance(stood.0) < 1e-3, "{pace}");
        assert_eq!((walker.door.passed, walker.door.walked), (stood.1, stood.2));
    }
}

/// Whoever turns back finds the tunnel as it was.
#[test]
fn it_all_goes_backwards_too() {
    let mut walker = Walker::inside();
    walker.walk(Vec3::NEG_Z * 2.8, 35.4);
    walker.feet = DOOR + Vec3::new(0.0, FLOOR, band::distance(band::LONG));
    walker.walk(Vec3::ZERO, 0.1);
    // As far as the door is still at hand, and then all of the tunnel.
    walker.walk(Vec3::Z * 2.8, (8.0 + band::LONG) / 2.8);
    let back = walker.before() - 8.0 - FAR;
    assert!(back.abs() < 0.2, "{back}");
    assert!(walker.door.passed.abs() < 0.7, "{}", walker.door.passed);
    // Whoever keeps going has not much farther to come back.
    walker.walk(Vec3::Z * 5.2, 30.0);
    let passed = walker.door.passed;
    walker.walk(Vec3::Z * 5.2, 5.0);
    assert_eq!(passed, walker.door.passed);
    walker.walk(Vec3::NEG_Z * 2.8, 6.0 / 2.8);
    assert!(walker.door.passed.abs() < 0.9, "{}", walker.door.passed);
    // Nor does anybody get out of it at the side: the sand goes by there too.
    walker.walk(Vec3::X * 2.8, 20.0);
    assert!((1.2..3.05).contains(&walker.feet.x), "{}", walker.feet);
    let went = walker.feet.x - walker.door.drifted;
    assert!((went - 2.8 * 20.0).abs() < 0.2, "{went}");
}

/// It comes with the first look, however short, and stays when the diamond is switched off and on again.
#[test]
fn the_tunnel_comes_once_and_stays() {
    let mut walker = Walker::new(Year::Today);
    walker.walk(Vec3::NEG_Z * 2.8, 20.0);
    assert!(
        (walker.before() - FAR).abs() < 0.1,
        "nobody gets there without it"
    );
    assert!(walker.door.open == 0.0 && walker.door.passed == 0.0 && walker.door.walked > 50.0);
    assert!(!walker.acts.together);
    walker.year = Year::Beside;
    walker.walk(Vec3::ZERO, 0.2);
    walker.year = Year::Today;
    walker.walk(Vec3::ZERO, 3.2);
    assert!(walker.door.open == 1.0 && walker.door.there() == 1.0);
    for _ in 0..3 {
        walker.year = Year::Beside;
        walker.walk(Vec3::NEG_Z * 2.8, 1.0);
        walker.year = Year::Today;
        walker.walk(Vec3::NEG_Z * 2.8, 1.0);
        assert!(walker.door.open == 1.0 && walker.door.night() == 1.0);
        assert!(walker.acts.together, "the table is of no use");
    }
    assert!(walker.door.passed > 1.0);
}

/// Wherever somebody goes at the door, there is no glass before their eyes, neither while the goggles are on nor while
/// all of it fades.
#[test]
fn nobody_walks_into_the_glass() {
    for laid in [false, true] {
        for way in 0..24 {
            let mut walker = there();
            walker.done = u8::from(laid) << LAY;
            let way = Quat::from_rotation_y(way as f32 * 0.262) * Vec3::NEG_Z;
            for _ in 0..120 {
                walker.walk(way * 2.8, TICK * 1.5);
                let off = walker.feet - DOOR;
                let eye = Vec2::new(off.x, 1.5).length();
                let glass = 0.43 * (off.z + BEHIND);
                assert!(eye < glass || walker.door.there() < 0.06, "{off}");
            }
        }
    }
}

/// It neither shrinks nor goes out at once when the goggles are laid down, but fades.
#[test]
fn it_fades_when_the_goggles_lie_there() {
    let mut walker = there();
    walker.done = 1 << LAY;
    let mut was = 1.0;
    for _ in 0..70 {
        walker.walk(Vec3::ZERO, 0.1);
        let now = walker.door.there();
        assert!(now <= was && was - now < 0.05 && walker.door.open == 1.0);
        was = now;
    }
    assert!(was == 0.0 && walker.door.night() == 0.0);
    // And there is no end to the sea, nor anything else in it.
    walker.walk(Vec3::new(2.0, 0.0, 2.0), 60.0);
    assert!((walker.feet - DOOR).length() < 25.0);
}

/// Somebody who has come all the way to the door.
fn there() -> Walker {
    let mut walker = Walker::inside();
    walker.walk(Vec3::NEG_Z * 2.8, band::LONG / 2.8 + 0.1);
    walker.year = Year::Today;
    walker.walk(Vec3::ZERO, 0.1);
    walker
}

#[test]
fn the_goggles_are_laid_down_and_then_it_opens() {
    let mut walker = there();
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
    walker.walk(Vec3::ZERO, STANDS - HANDLE - 1.0 + SWINGS);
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

/// Right before the door once the goggles lie there and the star is up.
fn at_the_handle(feet: Vec3) -> Walker {
    let mut walker = there();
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
                for tick in 0..((0.5 + STANDS + SWINGS) / TICK) as u32 {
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

/// The hint key has an answer wherever somebody is, and nothing here comes by itself.
#[test]
fn the_door_only_speaks_when_asked() {
    let hints = |walker: &Walker| walker.acts.hints.expect("there always are some");
    let mut walker = Walker::new(Year::Today);
    walker.walk(Vec3::NEG_Z * 2.8, 5.0);
    assert!(hints(&walker)[2].starts_with("Press V"));
    let mut walker = Walker::inside();
    assert_eq!(hints(&walker)[2], "Keep walking towards it.");
    // All the way, as slowly as they like, and whatever they do with the goggles meanwhile.
    for seconds in 0..60 {
        walker
            .door
            .goggles([Year::Beside, Year::Today][seconds / 10 % 2]);
        walker.walk(Vec3::NEG_Z * if seconds < 10 { 0.0 } else { 2.8 }, 1.0);
        assert!(walker.acts.unoffered && walker.acts.objective.is_none());
        if walker.acts.steps & (1 << COME) != 0 {
            break;
        }
    }
    assert!(walker.acts.steps & (1 << COME) != 0);
    walker.walk(Vec3::ZERO, 0.1);
    assert!(hints(&walker)[2].contains("clean patch"));
    // Whoever thinks that it is the switch finds out about the table.
    walker.door.goggles(Year::Beside);
    walker.door.goggles(Year::Today);
    walker.walk(Vec3::ZERO, 0.1);
    assert_eq!(
        walker.acts.objective,
        Some("There is a clean patch on the table.")
    );
    walker.done |= 1 << LAY;
    walker.walk(Vec3::ZERO, 0.2);
    assert_eq!(walker.acts.objective, None);
    assert!(hints(&walker)[2].contains("Look at the door"));
    walker.done |= 1 << OPEN;
    walker.walk(Vec3::ZERO, 0.2);
    assert!(hints(&walker)[2].contains("walk through") && walker.acts.unoffered);
}

/// Whoever walks at the open door from in front gets through, straight at it from beside its middle or across, and with
/// the leaf, the posts, the table and the sill in the way as they are in the game.
#[test]
fn whoever_walks_at_the_opening_gets_through() {
    use crate::input::Input;
    use crate::player::{Player, collision_world};
    use crate::zone::Pose;
    let world = collision_world(&super::solids());
    let ahead = Input { forward: 1.0, ..Input::default() };
    let go = |start: Vec3, yaw: f32, sprint: bool| {
        let mut walker = at_the_handle(start);
        walker.done |= 1 << OPEN;
        walker.walk(Vec3::ZERO, HANDLE + SWINGS + 0.5);
        let mut player = Player::at(Pose::new(start, yaw));
        // Nobody is taken anywhere who stands before it.
        assert!(walker.feet.distance(start) < 0.02, "{start}: {}", walker.feet);
        for tick in 0..300 {
            let was = player.feet;
            player.step(TICK, &Input { sprint, ..ahead }, &world);
            walker.feet = player.feet;
            walker.walk(Vec3::ZERO, TICK * 1.5);
            player.feet = walker.feet;
            assert!(player.feet.distance(was) < 0.15, "{start} {yaw}: thrown");
            assert!((player.yaw - yaw).abs() < 1e-4, "nobody is turned");
            if walker.acts.onward {
                return Some(tick);
            }
        }
        None
    };
    for sprint in [false, true] {
        for off in [-1.1, -0.8, -0.6, -0.45, -0.3, -0.15, 0.0, 0.15, 0.3, 0.45, 0.6, 0.8] {
            for far in [1.6, 2.4, 4.0] {
                // Straight ahead, and to either side as far as the middle of the opening.
                let start = DOOR + Vec3::new(off, FLOOR, far);
                let across = (off / far).atan();
                for yaw in [0.0, across * 0.5, across, across * 1.2] {
                    assert!(go(start, yaw, sprint).is_some(), "{start} {yaw}: stopped");
                }
            }
        }
    }
    // Whoever walks past it is left alone.
    for off in [-1.9, 2.1] {
        assert!(go(DOOR + Vec3::new(off, FLOOR, 2.4), 0.0, false).is_none(), "{off}");
    }
}

/// Whoever opens it and holds the key to walk on from there gets through as soon as the room is to be seen, and is not
/// held by anything in an open door. Until then the door moves nobody's eye by itself but gently, away from the leaf.
#[test]
fn whoever_walks_on_while_it_opens_is_not_held_in_the_open_door() {
    use crate::input::Input;
    use crate::player::{Player, collision_world};
    use crate::zone::Pose;
    let world = collision_world(&super::solids());
    for off in [-0.3, 0.0, 0.3] {
        for far in [0.8, 1.2, 1.8] {
            let start = DOOR + Vec3::new(off, FLOOR, far);
            // They have come there on their own feet, as close as the leaf lets them.
            let away = start.with_z(DOOR.z + 2.6);
            let mut walker = at_the_handle(away);
            walker.walk(Vec3::ZERO, 0.1);
            walker.walk(start - away, 1.01);
            let mut player = Player::at(Pose::new(walker.feet, 0.0));
            walker.done |= 1 << OPEN;
            let (mut seen, from) = (0.0, walker.feet);
            for tick in 0..1200 {
                let was = player.feet;
                let shut = walker.door.glare() > 0.0;
                if !shut {
                    seen += TICK;
                    player.step(TICK, &Input { forward: 1.0, ..Input::default() }, &world);
                }
                walker.feet = player.feet;
                walker.walk(Vec3::ZERO, TICK * 1.5);
                player.feet = walker.feet;
                let went = player.feet.distance(was);
                // Out of the way of the leaf, no faster than one steps back, and never up or down.
                assert!(!shut || went < TICK * 1.0, "{start}: moved {went} by the door at {tick}");
                assert!(!shut || (player.feet - from).with_y(0.0).length() < 1.1, "{start}: {}", player.feet);
                assert!(!shut || player.feet.y - from.y < 0.01, "{start}: lifted to {}", player.feet);
                if walker.acts.onward {
                    break;
                }
            }
            assert!(walker.acts.onward, "{start}: stopped at {}", player.feet);
            assert!(seen < 2.6, "{start}: held for {seen} s");
        }
    }
}
