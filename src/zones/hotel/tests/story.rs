//! The rules of the house as the game plays them: the coconut and its palm, the piano by every way
//! the doors can stand, and that nothing anybody does leaves the room unfinished.

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::super::plan::{ADRIFT, BATH, CORD, DISH, EDGE, GALLERY, PERCH, SOUTH, WIDE};
use super::super::state::{
    BAR_NUTS, BUCKET, CRADLE_POT, DUCKS, FLAG_PALM, PALM_NUTS, PIANO, SPOT_SUGAR, STEP_DROP,
    STEP_PATH, STEP_PIANO, STEP_PLANT, TOY_CORD,
};
use super::hall;
use crate::interact::film::state::{Story, Taker};
use crate::interact::runtime::{Place, Walker, ZoneRuntime};
use crate::interact::spec::{Gameplay, Pose3, Trigger};
use crate::player::{EYE_HEIGHT, HEIGHT, RADIUS, collision_world};
use crate::zone::Zone;

const DT: f32 = 1.0 / 60.0;
const REACH: f32 = 2.2;

/// A visit to the room.
struct Visit<'a> {
    rt: ZoneRuntime,
    gameplay: &'a Gameplay,
    walkers: PhysicsWorld,
    done: u8,
    /// Where whoever visits it stands.
    feet: Vec3,
}

/// At the arrival, and at the rail of the gallery.
const BELOW: Vec3 = Vec3::new(0.0, 0.0, 4.6);
const ABOVE: Vec3 = Vec3::new(1.0, GALLERY, 4.9);

impl<'a> Visit<'a> {
    fn new(zone: &'a Zone, done: u8) -> Self {
        let gameplay = &zone.gameplay;
        let mut walkers = collision_world(&zone.colliders);
        let mut rt = ZoneRuntime::new(gameplay, &mut walkers);
        rt.restore_film(gameplay, done, 0);
        let mut visit = Self {
            rt,
            gameplay,
            walkers,
            done,
            feet: if done == 0 { BELOW } else { ABOVE },
        };
        visit.run(0.2);
        visit
    }

    fn run(&mut self, seconds: f32) {
        self.run_at(seconds, DT);
    }

    fn run_at(&mut self, seconds: f32, dt: f32) {
        for _ in 0..(seconds / dt).round() as u32 {
            let walker = Walker {
                feet: self.feet,
                velocity: Vec3::ZERO,
            };
            let eyes = (walker, self.feet + Vec3::Y * EYE_HEIGHT, Vec3::NEG_Z);
            self.rt
                .roll(dt, self.gameplay, Some(eyes), self.done, Story::default());
            self.done |= self.rt.film.as_ref().map_or(0, |film| film.acts.steps);
            self.rt
                .carry_walker(self.gameplay, &mut self.walkers, self.feet);
            self.rt.step(dt, self.gameplay, None);
        }
    }

    fn film(&mut self, on: bool) {
        self.rt.show_film(self.gameplay, on);
        self.run(0.1);
    }

    fn take(&mut self, item: usize) {
        assert!(self.rt.pick_up(item).is_some(), "nobody can take {item}");
    }

    fn at(&self, item: usize) -> Vec3 {
        self.rt.items[item].pose.position
    }

    fn is_done(&self, step: usize) -> bool {
        self.done & 1 << step != 0
    }

    fn palm(&self) -> bool {
        (self.rt.film.as_ref()).is_some_and(|film| film.holds(Trigger::Flag(FLAG_PALM)))
    }

    /// Pulls the levers until the doors stand as `open`.
    fn doors(&mut self, open: [bool; 3]) {
        for (index, open) in open.into_iter().enumerate() {
            if (self.rt.toys[index].state == 1) != open {
                self.rt.play(self.gameplay, index);
                self.run(DT);
            }
        }
        self.run(1.6);
    }

    /// Lets go of `item` past the rail.
    fn over_the_rail(&mut self, item: usize) {
        let from = Pose3::new(Vec3::new(1.9, 6.4, EDGE - 0.3), Quat::IDENTITY);
        let speed = Vec3::new(0.0, 0.5, -2.0);
        (self.rt).release(self.gameplay, item, from, speed, Vec3::ZERO);
    }

    fn coloured(&self, item: usize) -> bool {
        (self.rt.film.as_ref()).is_some_and(|film| film.tints.get(item).is_some_and(|t| t.colour))
    }

    /// Brings a coconut of today to the gallery and gives the piano its colour.
    fn wake(&mut self) {
        self.film(false);
        if !self.rt.items[PALM_NUTS[0]].is_held() {
            self.take(PALM_NUTS[0]);
        }
        self.film(true);
        let given = self.rt.pass_colour(PALM_NUTS[0], Taker::Item(PIANO));
        assert_eq!(given, Some(true), "the piano takes it");
    }
}

const UPSTAIRS: u8 = 0b11;

#[test]
fn a_coconut_with_colour_is_a_palm_ninety_years_on() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, 0);
    visit.take(BUCKET);
    visit.film(true);
    let nut = BAR_NUTS[0];
    // Grey, it does nothing at all.
    visit.rt.items[BUCKET].put_down(&zone.gameplay.items[BUCKET], &mut PhysicsWorld::default());
    visit.take(nut);
    assert!(visit.rt.cradle(&zone.gameplay, CRADLE_POT, nut));
    visit.run(3.0);
    assert!(!visit.is_done(STEP_PLANT), "a grey one grew");
    // The bucket's colour, given to it where it lies.
    let given = visit.rt.pass_colour(BUCKET, Taker::Item(nut));
    assert_eq!(given, Some(true));
    visit.run(3.0);
    assert!(visit.is_done(STEP_PLANT));
    assert!(!visit.palm(), "not in 1936");
    visit.film(false);
    assert!(visit.palm());
    assert!(visit.rt.there(PALM_NUTS[0]), "with coconuts of its own");
}

#[test]
fn the_piano_ends_where_the_doors_send_it_and_only_the_safe_keeps_it() {
    let (_turn, zone) = hall();
    for setting in 0..8_u8 {
        let open = [0, 1, 2].map(|k| setting & 1 << k != 0);
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.doors(open);
        visit.wake();
        visit.run(24.0);
        let right = open == [true, false, true];
        assert_eq!(visit.is_done(STEP_PIANO), right, "{open:?}");
        if right {
            assert!(visit.at(PIANO).y < 3.5);
            continue;
        }
        // It hangs on its rope with its colour, and falls again as soon as a door has moved.
        let far = visit.at(PIANO).distance(PERCH);
        assert!(far < 0.5, "{open:?}: it is {far} m from where it hangs");
        assert!(visit.coloured(PIANO), "{open:?}: it keeps its colour");
        visit.doors([true, false, true]);
        visit.run(16.0);
        assert!(visit.is_done(STEP_PIANO), "{open:?}: the second time");
    }
}

#[test]
fn the_piano_gives_its_colour_back_and_floats_again() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.wake();
    visit.run(24.0);
    visit.rt.pass_colour(PALM_NUTS[0], Taker::Item(PIANO));
    assert!(!visit.coloured(PIANO), "the coconut has it again");
    visit.doors([true, false, true]);
    visit.run(6.0);
    assert!(visit.at(PIANO).distance(PERCH) < 0.5, "it weighs nothing");
    visit.feet = BELOW;
    visit.run(8.0);
    let far = visit.at(PIANO).distance(ADRIFT);
    assert!(far < 0.5, "{far} m from where one sees it from below");
}

#[test]
fn the_same_fall_at_any_rate_of_frames() {
    let (_turn, zone) = hall();
    let ends = [60.0_f32, 90.0, 120.0].map(|rate| {
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.doors([true, false, true]);
        visit.wake();
        visit.run_at(14.0, 1.0 / rate);
        assert!(visit.is_done(STEP_PIANO), "at {rate}");
        visit.at(PIANO)
    });
    assert!(
        ends.iter().all(|end| end.distance(ends[0]) < 1e-3),
        "{ends:?}"
    );
}

#[test]
fn a_coconut_falls_the_same_way_and_somebody_catches_it() {
    let (_turn, zone) = hall();
    for (open, found) in [
        ([true, true, false], false),
        ([false, true, false], false),
        ([true, false, false], false),
        ([true, false, true], true),
    ] {
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.doors(open);
        visit.film(false);
        let nut = PALM_NUTS[1];
        visit.take(nut);
        visit.film(true);
        visit.feet = BELOW;
        visit.over_the_rail(nut);
        visit.run(14.0);
        assert!(visit.is_done(STEP_DROP), "{open:?}");
        assert_eq!(visit.is_done(STEP_PATH), found, "{open:?}");
        // Caught: it stays in that glove while there is nobody to throw it to.
        let at = visit.at(nut);
        visit.run(1.0);
        assert!(at.distance(visit.at(nut)) < 0.4, "{open:?} moves on");
        // And comes back up, with its colour, as soon as there is.
        visit.feet = ABOVE;
        visit.run(7.0);
        let far = visit.at(nut).distance(DISH);
        assert!(far < 0.6, "{open:?}: {far} m from the dish");
        assert!(visit.coloured(nut), "{open:?}");
        visit.take(nut);
        visit.over_the_rail(nut);
        visit.run(3.0);
        assert!(visit.at(nut).distance(DISH) > 1.0, "{open:?}: once more");
        // Today it hangs on its tree again.
        visit.film(false);
        visit.run(0.5);
        let home = zone.gameplay.items[nut].home.position;
        let far = visit.at(nut).distance(home);
        assert!(visit.rt.there(nut) && far < 0.6, "{open:?}: {far} m away");
    }
}

#[test]
fn a_duck_with_a_colour_falls_up_into_its_bath() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, 0);
    visit.film(true);
    visit.rt.play(&zone.gameplay, TOY_CORD);
    visit.run(8.0);
    let duck = DUCKS[0];
    assert!(visit.at(duck).y < 1.6, "let out, at {}", visit.at(duck));
    visit.take(duck);
    visit.film(false);
    visit.film(true);
    assert!(visit.coloured(duck));
    let from = Pose3::new(Vec3::new(BATH.x - 0.3, 1.4, CORD.z), Quat::IDENTITY);
    (visit.rt).release(&zone.gameplay, duck, from, Vec3::ZERO, Vec3::ZERO);
    visit.run(3.0);
    let at = visit.at(duck);
    assert!(at.distance(BATH) < 1.0 && at.y > 3.6, "it is at {at}");
    visit.film(false);
    visit.run(1.0);
    visit.film(true);
    visit.run(1.0);
    assert!(visit.at(duck).distance(BATH) < 1.0, "and at home there");
}

#[test]
fn a_lump_of_sugar_takes_the_colour_of_a_coconut() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(false);
    visit.take(PALM_NUTS[0]);
    visit.film(true);
    let given = (visit.rt).pass_colour(PALM_NUTS[0], Taker::Spot(SPOT_SUGAR));
    assert_eq!(given, Some(true));
    assert!(!visit.coloured(PALM_NUTS[0]));
}

#[test]
fn whoever_comes_back_finds_the_room_as_far_as_they_had_got() {
    let (_turn, zone) = hall();
    for count in 0..=6_u32 {
        let done = ((1_u32 << count) - 1) as u8;
        let mut visit = Visit::new(&zone, done);
        assert_eq!(visit.palm(), count >= 1, "after {count} steps");
        visit.film(true);
        visit.run(3.0);
        let landed = visit.at(PIANO).z < -5.0;
        assert_eq!(landed, count >= 5, "after {count} steps");
        assert_eq!(visit.rt.way(), Some(count >= 6), "after {count} steps");
    }
}

/// How high one stands at `(x, z)` coming down from `from`, if there is room for somebody.
fn stands(world: &PhysicsWorld, from: f32, x: f32, z: f32) -> Option<f32> {
    let top = Vec3::new(x, from, z);
    let hit = world.sweep_sphere(top, RADIUS, Vec3::NEG_Y, from + 1.0, None)?;
    if hit.normal.y < 0.69 {
        return None;
    }
    let feet = from - hit.distance - RADIUS;
    let head = Vec3::new(x, feet + RADIUS + 0.03, z);
    let room = HEIGHT - 2.0 * RADIUS;
    (world.sweep_sphere(head, RADIUS - 0.02, Vec3::Y, room, None))
        .is_none()
        .then_some(feet)
}

/// Whether somebody on the floor or, if `up`, on the gallery can take hold of what lies at `at`.
fn fetched(world: &PhysicsWorld, at: Vec3, up: bool) -> bool {
    (0..48).any(|k| {
        let (s, c) = (k as f32 / 16.0 * std::f32::consts::TAU).sin_cos();
        let off = 0.4 + 0.5 * (k / 16) as f32;
        let (x, z) = (at.x + off * c, at.z + off * s);
        [at.y + 0.6, at.y + 1.6].into_iter().any(|from| {
            let Some(feet) = stands(world, from, x, z) else {
                return false;
            };
            let floor = feet < 0.9 || up && (feet - GALLERY).abs() < 0.3 && z > 4.3;
            let eye = Vec3::new(x, feet + EYE_HEIGHT, z);
            let to = at - eye;
            let clear = to.length() - 0.2;
            let seen = clear <= 0.0 || world.raycast(&Ray::new(eye, to), clear, None).is_none();
            floor && x.abs() < WIDE && z < SOUTH && to.length() - 0.15 <= REACH && seen
        })
    })
}

#[test]
fn nothing_thrown_from_anywhere_is_lost() {
    let (_turn, zone) = hall();
    let home = |index: usize| zone.gameplay.items[index].home.position;
    let mut wrong = Vec::new();
    let feet = [
        Vec3::new(0.0, 0.0, 3.0),
        Vec3::new(-4.6, 0.0, -3.4),
        Vec3::new(4.4, 0.0, -3.6),
        Vec3::new(-6.0, 0.0, 5.6),
        Vec3::new(0.0, 0.0, -4.4),
        Vec3::new(-4.0, GALLERY, 5.4),
        Vec3::new(1.0, GALLERY, 4.9),
        Vec3::new(5.0, GALLERY, 5.6),
    ];
    for (k, feet) in feet.into_iter().enumerate() {
        let up = feet.y > 1.0;
        for j in 0..24_u32 {
            let yaw = (j as f32 + 0.13 * k as f32) / 8.0 * std::f32::consts::TAU;
            let pitch = [0.75_f32, 0.1, -0.6][j as usize % 3];
            let way = Vec3::new(
                yaw.cos() * pitch.cos(),
                pitch.sin(),
                yaw.sin() * pitch.cos(),
            );
            let from = feet + Vec3::Y * 1.35 + way * 0.4;
            // Either year, and with its colour or without.
            let (film, item) = match (j % 4, up) {
                (0, _) => (false, BUCKET),
                (1, _) => (true, BUCKET),
                (2, false) => (true, BAR_NUTS[0]),
                (2, true) => (false, PALM_NUTS[0]),
                (_, false) => (true, BAR_NUTS[1]),
                (_, true) => (true, PALM_NUTS[2]),
            };
            let mut visit = Visit::new(&zone, if up { UPSTAIRS } else { 0 });
            let real = item == BUCKET || PALM_NUTS.contains(&item);
            if real {
                visit.take(item);
                visit.film(film);
            } else {
                visit.film(film);
                visit.take(item);
            }
            let speed = (way * 5.5 + Vec3::Y * 1.3).clamp_length_max(6.5);
            let pose = Pose3::new(from, Quat::IDENTITY);
            visit
                .rt
                .release(&zone.gameplay, item, pose, speed, Vec3::ZERO);
            visit.run(20.0);
            let at = visit.at(item);
            let there = visit.rt.there(item) && at.distance(home(item)) < 0.4;
            // In a glove it comes back with today.
            let caught = film && {
                visit.film(false);
                visit.run(0.5);
                let back = visit.at(item).distance(home(item)) < 0.6;
                visit.film(true);
                visit.run(9.0);
                back || visit.at(item).distance(home(item)) < 0.6
            };
            let held = matches!(visit.rt.items[item].place, Place::Held);
            if !there && !caught && !held && !fetched(&visit.walkers, at, up) {
                wrong.push(format!("{item} from {feet} along {way} lies at {at}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
