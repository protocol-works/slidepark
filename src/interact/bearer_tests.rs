use super::super::runtime::{Place, ZoneRuntime};
use super::super::spec::{Item, Nature, Toy};
use super::*;
use crate::player::collision_world;
use crate::zone::Collider;

const DT: f32 = 1.0 / 60.0;
const HIGH: f32 = 3.0;

/// A tray on a rope: called, it stands still for two seconds.
#[derive(Debug, Default)]
struct Tray {
    x: f32,
    stands: f32,
    laden: Vec<bool>,
}

impl Bearer for Tray {
    fn reset(&mut self) {
        *self = Self::default();
    }
    fn step(&mut self, dt: f32, called: bool, laden: bool) {
        if called {
            self.stands = 2.0;
        }
        if self.stands > 0.0 {
            self.stands -= dt;
        } else {
            self.x += dt;
        }
        self.laden.push(laden);
    }
    fn seat(&self) -> Pose3 {
        Pose3::new(Vec3::new(self.x, HIGH, 0.0), Quat::IDENTITY)
    }
    fn bearing(&self) -> Bearing {
        if self.stands > 0.0 {
            Bearing::Here
        } else {
            Bearing::Away
        }
    }
}

struct Room {
    gameplay: Gameplay,
    runtime: ZoneRuntime,
    tray: Rc<RefCell<Tray>>,
}

fn room() -> Room {
    let tray = Rc::new(RefCell::new(Tray::default()));
    let item = |x: f32| Item {
        name: "box",
        parts: Vec::new(),
        half: Vec3::new(0.15, 0.1, 0.2),
        home: Pose3::new(Vec3::new(x, 0.1, 5.0), Quat::IDENTITY),
        mass: 2.0,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    };
    let bell = Toy {
        name: "bell",
        verb: "Ring",
        focus: Vec3::ZERO,
        radius: 0.2,
        parts: Vec::new(),
        states: 2,
        start: 0,
        wheel: None,
    };
    let gameplay = Gameplay {
        items: vec![item(0.0), item(2.0)],
        toys: vec![bell],
        bearers: vec![Carrier {
            item: 0,
            calls: vec![Trigger::Struck(0), Trigger::Toy { toy: 0, state: 1 }],
            passing: "It does not stop for you",
            by: tray.clone(),
        }],
        ..Gameplay::default()
    };
    let mut walkers = collision_world(&[Collider::floor(0.0, 0.0, 60.0, 60.0, 0.0)]);
    let runtime = ZoneRuntime::new(&gameplay, &mut walkers);
    Room {
        gameplay,
        runtime,
        tray,
    }
}

impl Room {
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            self.runtime.step(DT, &self.gameplay, None);
        }
    }

    fn why(&self, eye: f32) -> Option<&'static str> {
        (self.runtime).withheld(&self.gameplay, 0, Vec3::new(0.0, eye, 0.0))
    }
}

#[test]
fn what_lies_on_it_goes_where_it_goes() {
    let mut room = room();
    room.run(1.5);
    let at = room.runtime.items[0].pose.position;
    assert_eq!(at, room.tray.borrow().seat().position);
    assert!(at.x > 1.0 && !room.runtime.busy());
    assert!(room.tray.borrow().laden.iter().all(|laden| *laden));
    // The other box knows nothing of all this.
    assert!(matches!(room.runtime.items[1].place, Place::Loose(_)));
    assert_eq!(room.why(9.0), Some("It does not stop for you"));
    assert_eq!(room.runtime.withheld(&room.gameplay, 1, Vec3::ZERO), None);
}

#[test]
fn it_is_called_by_a_moment_and_by_a_toy_that_comes_into_its_state() {
    for toy in [false, true] {
        let mut room = room();
        room.run(0.5);
        let call = |room: &mut Room| {
            if toy {
                room.runtime.play(&room.gameplay, 0);
            } else {
                room.runtime.fire(&room.gameplay, Trigger::Struck(0));
            }
        };
        call(&mut room);
        room.run(0.5);
        assert_eq!(room.why(HIGH + 0.5), None, "toy: {toy}");
        assert_eq!(room.why(1.6), Some("Out of reach"));
        assert_eq!(room.runtime.heard.bearing.0, Bearing::Here);
        room.run(3.0);
        assert!(room.why(9.0).is_some());
        assert_eq!(room.runtime.heard.bearings, 2);
        call(&mut room);
        room.run(0.5);
        // The bell has gone back to its other state, which does not call.
        assert_eq!(room.why(9.0).is_none(), !toy);
        // Something that does not call it.
        room.runtime.fire(&room.gameplay, Trigger::Struck(1));
        room.run(3.0);
        assert!(room.why(9.0).is_some());
    }
}

#[test]
fn it_can_be_taken_off_and_is_back_on_it_when_lost() {
    let mut room = room();
    room.runtime.fire(&room.gameplay, Trigger::Struck(0));
    room.run(0.2);
    let from = room.runtime.pick_up(0).expect("it lies still");
    assert_eq!(from.position.y, HIGH);
    assert!(room.runtime.pick_up(0).is_none(), "twice");
    room.run(1.0);
    assert!(!room.tray.borrow().laden.last().expect("stepped"));
    // Put down on the floor it stays there.
    let put = Pose3::new(Vec3::new(4.0, 0.3, 4.0), Quat::IDENTITY);
    (room.runtime).release(&room.gameplay, 0, put, Vec3::ZERO, Vec3::ZERO);
    room.run(4.0);
    assert!(room.runtime.items[0].pose.position.y < 0.2);
    assert!(matches!(room.runtime.items[0].place, Place::Loose(_)));
    // Over the edge of the world it is lost, and rides again.
    room.runtime.pick_up(0);
    let off = Pose3::new(Vec3::new(90.0, 1.0, 0.0), Quat::IDENTITY);
    (room.runtime).release(&room.gameplay, 0, off, Vec3::ZERO, Vec3::ZERO);
    room.run(4.0);
    assert!(matches!(room.runtime.items[0].place, Place::Riding));
    let seat = room.tray.borrow().seat().position;
    assert_eq!(room.runtime.items[0].pose.position, seat);
    assert!(*room.tray.borrow().laden.last().expect("stepped"));
}

#[test]
fn starting_over_puts_it_back_at_its_start() {
    let mut room = room();
    room.run(2.0);
    assert!(room.tray.borrow().x > 1.0);
    let mut walkers = collision_world(&[Collider::floor(0.0, 0.0, 60.0, 60.0, 0.0)]);
    room.runtime = ZoneRuntime::new(&room.gameplay, &mut walkers);
    assert_eq!(room.tray.borrow().x, 0.0);
    assert!(matches!(room.runtime.items[0].place, Place::Riding));
}

#[test]
fn tidying_up_leaves_it_where_it_rides_and_brings_it_back_from_the_floor() {
    let mut room = room();
    room.run(1.0);
    let x = room.tray.borrow().x;
    room.runtime.tidy(&room.gameplay);
    assert_eq!(room.tray.borrow().x, x);
    room.runtime.pick_up(0);
    let put = Pose3::new(Vec3::new(4.0, 0.3, 4.0), Quat::IDENTITY);
    (room.runtime).release(&room.gameplay, 0, put, Vec3::ZERO, Vec3::ZERO);
    room.runtime.tidy(&room.gameplay);
    assert!(matches!(room.runtime.items[0].place, Place::Riding));
}
