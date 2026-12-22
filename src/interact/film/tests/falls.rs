//! Things that weigh what their room says, and fall where it says.

use super::*;
use crate::interact::fall::Fall;
use crate::interact::spec::Water;

/// An empty room, eight metres each way and walled on every side, with a box and a ball hanging in the
/// middle of it.
fn cell(waters: Vec<Water>) -> (Gameplay, PhysicsWorld, Shared<Told>) {
    let told = Shared::new(Told::default());
    let set = FilmSet {
        machine: Some(run_by(&told)),
        ..FilmSet::default()
    };
    let gameplay = Gameplay {
        items: vec![
            // Beside the box, whichever way they fall.
            thing("ball", Vec3::new(-1.0, 5.0, -1.0), Nature::BALL),
            thing("box", Vec3::new(1.0, 4.0, 0.0), Nature::PLAIN),
        ],
        film: Some(set),
        waters,
        ..Gameplay::default()
    };
    let wall = |axis: Vec3| {
        let out = Vec3::new(0.0, 4.0, 0.0) + axis * 4.5;
        Collider::cuboid(out, Vec3::splat(10.0) - axis.abs() * 9.0)
    };
    let walls: Vec<Collider> = AXES.into_iter().map(wall).collect();
    (gameplay, collision_world(&walls), told)
}

const AXES: [Vec3; 6] = [
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::Z,
    Vec3::NEG_Z,
];

/// Has the machine say in its next tick how both things fall.
fn say(told: &Shared<Told>, fall: Option<Fall>) {
    let falls = vec![(0, fall), (1, fall)];
    told.borrow_mut().acts = Some(Acts {
        falls,
        ..Acts::default()
    });
}

/// How far along `way` something is from the middle of the cell.
fn along(rt: &ZoneRuntime, item: usize, way: Vec3) -> f32 {
    (at(rt, item) - Vec3::new(0.0, 4.0, 0.0)).dot(way)
}

/// Whichever wall is down, a thing falls to it as fast as it does to a floor, lies still on it and goes
/// to sleep there; and it goes to another when the room says so, from its sleep.
#[test]
fn things_fall_to_any_wall_and_come_to_rest_there() {
    for (index, way) in AXES.into_iter().enumerate() {
        let (gameplay, mut walkers, told) = cell(Vec::new());
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        say(&told, Some(Fall::new(way, 1.0)));
        run(&mut rt, &gameplay, 0.5, DT);
        let fallen = along(&rt, 1, way) - Vec3::X.dot(way);
        assert!(
            (1.0..1.35).contains(&fallen),
            "{way}: {fallen} in half a second"
        );
        run(&mut rt, &gameplay, 12.0, DT);
        assert!(!rt.busy(), "{way}: still not asleep");
        let lies = [along(&rt, 0, way), along(&rt, 1, way)];
        assert!(
            lies.iter().all(|far| (3.8..3.9).contains(far)),
            "{way}: {lies:?}"
        );
        // Asleep it does not creep.
        let before = [at(&rt, 0), at(&rt, 1)];
        run(&mut rt, &gameplay, 5.0, DT);
        assert_eq!(before, [at(&rt, 0), at(&rt, 1)]);
        let next = AXES[(index + 2) % 6];
        say(&told, Some(Fall::new(next, 1.0)));
        run(&mut rt, &gameplay, 12.0, DT);
        assert!(along(&rt, 1, next) > 3.8 && !rt.busy(), "{way} then {next}");
        // And as it did at first.
        say(&told, None);
        run(&mut rt, &gameplay, 12.0, DT);
        assert!(along(&rt, 1, Vec3::NEG_Y) > 3.8);
    }
}

/// Half the weight falls half as far, none hangs, and less than none goes up.
#[test]
fn a_thing_weighs_what_the_room_says() {
    let far = |weight: f32| {
        let (gameplay, mut walkers, told) = cell(Vec::new());
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        say(&told, Some(Fall::down(weight)));
        run(&mut rt, &gameplay, 0.5, DT);
        along(&rt, 1, Vec3::NEG_Y)
    };
    let whole = far(1.0);
    assert!((far(0.5) / whole - 0.5).abs() < 0.03);
    assert!((far(-0.5) / whole + 0.5).abs() < 0.03);
    assert!(far(0.0).abs() < 0.05);
}

/// In water a thing swims as deep as its weight asks for: heavier than usual it lies deeper, and one
/// that falls up shoots out of it to the ceiling.
#[test]
fn water_carries_what_there_is_to_carry() {
    let high = |weight: f32| {
        let water = Water {
            min: Vec3::new(-4.0, 0.0, -4.0),
            max: Vec3::new(4.0, 3.0, 4.0),
            flipped: false,
            follows: None,
        };
        let (gameplay, mut walkers, told) = cell(vec![water]);
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        say(&told, Some(Fall::down(weight)));
        run(&mut rt, &gameplay, 20.0, DT);
        at(&rt, 0).y
    };
    let usual = high(1.0);
    assert!((3.0..3.2).contains(&usual), "{usual}");
    let heavy = high(4.0);
    assert!((2.9..usual - 0.04).contains(&heavy), "{heavy}");
    assert!(high(12.0) < 0.3, "it is heavier than the water");
    assert!(high(-0.4) > 7.7);
}

/// Through a hole in any wall a thing that falls that way is lost, and is back where it started, as it
/// was; the same whichever way it left.
#[test]
fn what_falls_out_of_the_room_comes_back() {
    for way in AXES {
        let (mut gameplay, _, told) = cell(Vec::new());
        // No walls at all, but the room says how large it is.
        gameplay.bounds = Some((Vec3::new(-4.0, 0.0, -4.0), Vec3::new(4.0, 8.0, 4.0)));
        let mut walkers = collision_world(&[]);
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        let home = at(&rt, 1);
        say(&told, Some(Fall::new(way, 1.0)));
        run(&mut rt, &gameplay, 0.8, DT);
        assert!(along(&rt, 1, way) > 2.0);
        run(&mut rt, &gameplay, 1.2, DT);
        assert_eq!((at(&rt, 1), rt.items[1].fall), (home, None), "{way}");
    }
}

/// A grey thing whose fall is said has that weight and no other, and the same things done twice come out
/// the same to the last bit.
#[test]
fn what_is_said_goes_before_colour_and_replays_exactly() {
    let play = || {
        let (mut gameplay, mut walkers, told) = cell(Vec::new());
        gameplay.film.as_mut().expect("a film set").things = vec![Thing::prop(1.0); 2];
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.show_film(&gameplay, true);
        assert!(!rt.is_real(1));
        for way in [Vec3::X, Vec3::NEG_Z, Vec3::Y] {
            say(&told, Some(Fall::new(way, 0.7)));
            run(&mut rt, &gameplay, 1.3, DT);
        }
        run(&mut rt, &gameplay, 3.0, DT);
        [0, 1].map(|item| rt.items[item].pose)
    };
    let poses = play();
    assert!(poses[1].position.y > 7.7);
    assert_eq!(poses, play());
}
