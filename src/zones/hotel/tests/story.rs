//! The rules of the house as the game plays them: the coconut and its palm, the piano by every way
//! the doors can stand, and that nothing anybody does leaves the room unfinished.

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::super::plan::{
    ADRIFT, BATH, CORD, DISH, EDGE, GALLERY, LEVERS, PERCH, SOUTH, WIDE, knob,
};
use super::super::state::{
    BAR_NUTS, BUCKET, CRADLE_POT, DUCKS, FLAG_PALM, PALM_NUTS, PIANO, SPOT_SUGAR, START, STEP_DROP,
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
pub(super) struct Visit<'a> {
    pub(super) rt: ZoneRuntime,
    pub(super) gameplay: &'a Gameplay,
    walkers: PhysicsWorld,
    done: u8,
    /// Where whoever visits it stands.
    pub(super) feet: Vec3,
    /// Where they look.
    pub(super) look: Vec3,
    /// How the levers stand.
    open: [bool; 3],
}

/// At the arrival, and at the rail of the gallery.
pub(super) const BELOW: Vec3 = Vec3::new(0.0, 0.0, 4.6);
pub(super) const ABOVE: Vec3 = Vec3::new(1.0, GALLERY, 4.9);

impl<'a> Visit<'a> {
    pub(super) fn new(zone: &'a Zone, done: u8) -> Self {
        let gameplay = &zone.gameplay;
        let mut walkers = collision_world(&zone.colliders);
        let mut rt = ZoneRuntime::new(gameplay, &mut walkers);
        rt.restore_film(gameplay, done, Story::default());
        let mut visit = Self {
            rt,
            gameplay,
            walkers,
            done,
            feet: if done == 0 { BELOW } else { ABOVE },
            look: Vec3::NEG_Z,
            open: if done & 1 << STEP_PIANO == 0 {
                START
            } else {
                [true, false, true]
            },
        };
        visit.run(0.2);
        visit
    }

    pub(super) fn run(&mut self, seconds: f32) {
        self.run_at(seconds, DT);
    }

    pub(super) fn run_at(&mut self, seconds: f32, dt: f32) {
        for _ in 0..(seconds / dt).round() as u32 {
            let walker = Walker {
                feet: self.feet,
                velocity: Vec3::ZERO,
            };
            let eyes = (walker, self.feet + Vec3::Y * EYE_HEIGHT, self.look);
            self.rt
                .roll(dt, self.gameplay, Some(eyes), self.done, Story::default());
            self.done |= self.rt.film.as_ref().map_or(0, |film| film.acts.steps);
            self.rt
                .carry_walker(self.gameplay, &mut self.walkers, self.feet);
            self.rt.step(dt, self.gameplay, None);
        }
    }

    /// Whether `name` is to be heard within the next `seconds`.
    pub(super) fn hears(&mut self, name: &str, seconds: f32) -> bool {
        (0..(seconds / DT).round() as u32).any(|_| {
            self.run(DT);
            let film = self.rt.film.as_ref();
            film.is_some_and(|film| film.acts.cues.iter().any(|cue| cue.name == name))
        })
    }

    pub(super) fn film(&mut self, on: bool) {
        self.rt.show_film(self.gameplay, on);
        self.run(0.1);
    }

    pub(super) fn take(&mut self, item: usize) {
        assert!(self.rt.pick_up(item).is_some(), "nobody can take {item}");
    }

    pub(super) fn at(&self, item: usize) -> Vec3 {
        self.rt.items[item].pose.position
    }

    pub(super) fn is_done(&self, step: usize) -> bool {
        self.done & 1 << step != 0
    }

    pub(super) fn palm(&self) -> bool {
        (self.rt.film.as_ref()).is_some_and(|film| film.holds(Trigger::Flag(FLAG_PALM)))
    }

    /// Pulls lever `index`.
    pub(super) fn pull(&mut self, index: usize) {
        self.rt.play(self.gameplay, index);
        self.run(DT);
    }

    /// Pulls the first two levers until their doors stand as `open`.
    pub(super) fn doors(&mut self, open: [bool; 2]) {
        for (index, open) in open.into_iter().enumerate() {
            if self.open[index] != open {
                self.open[index] = open;
                self.pull(index);
            }
        }
        self.run(1.6);
    }

    /// Pulls lever 3, if there is nobody on its door.
    pub(super) fn last(&mut self) -> bool {
        let free = self.is_done(STEP_PATH);
        if free {
            self.done |= 1 << STEP_PIANO;
        }
        self.run(DT);
        free
    }

    /// Lets go of `item` past the rail.
    pub(super) fn over_the_rail(&mut self, item: usize) {
        let from = Pose3::new(Vec3::new(1.9, 6.4, EDGE - 0.3), Quat::IDENTITY);
        let speed = Vec3::new(0.0, 0.5, -2.0);
        (self.rt).release(self.gameplay, item, from, speed, Vec3::ZERO);
    }

    pub(super) fn coloured(&self, item: usize) -> bool {
        (self.rt.film.as_ref()).is_some_and(|film| film.tints.get(item).is_some_and(|t| t.colour))
    }

    /// Brings a coconut of today to the gallery and gives the piano its colour.
    pub(super) fn wake(&mut self) {
        self.film(false);
        if !self.rt.items[PALM_NUTS[0]].is_held() {
            self.take(PALM_NUTS[0]);
        }
        self.film(true);
        let given = self.rt.pass_colour(PALM_NUTS[0], Taker::Item(PIANO));
        assert_eq!(given, Some(true), "the piano takes it");
    }
}

pub(super) const UPSTAIRS: u8 = 0b11;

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

/// Seconds from a piano's drop, or a lever, until it plays on the stage.
const PLAYS: f32 = 12.0;
/// Where it plays.
const STAND: Vec3 = Vec3::new(0.0, 5.4, -5.75);

#[test]
fn the_piano_ends_where_the_doors_send_it_and_the_band_keeps_the_last_one() {
    let (_turn, zone) = hall();
    for setting in 0..4_u8 {
        let open = [0, 1].map(|k| setting & 1 << k != 0);
        let right = open == [true, false];
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.doors(open);
        assert!(
            !visit.last(),
            "while nobody plays, somebody stands on door 3"
        );
        visit.wake();
        visit.run(26.0);
        assert!(!visit.is_done(STEP_PIANO), "{open:?}");
        assert_eq!(visit.is_done(STEP_PATH), right, "{open:?}");
        assert!(visit.coloured(PIANO), "{open:?}: it keeps its colour");
        if !right {
            // It hangs on its rope with its colour, and falls again as soon as a lever has moved.
            let far = visit.at(PIANO).distance(PERCH);
            assert!(far < 0.5, "{open:?}: it is {far} m from where it hangs");
            visit.doors([true, false]);
            visit.run(PLAYS);
        }
        // However long that takes, and whatever is done to the other doors.
        assert!(visit.is_done(STEP_PATH), "{open:?}: it plays");
        visit.doors([false, true]);
        visit.run(40.0);
        assert!(
            visit.at(PIANO).distance(STAND) < 1.2,
            "{open:?}: and plays on"
        );
        assert!(visit.last());
        visit.run(12.0);
        assert!(visit.at(PIANO).y < 3.5, "{open:?}: and the stage opens");
    }
}

#[test]
fn a_piano_falls_the_instant_it_has_its_colour() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    visit.run(6.0);
    let from = visit.at(PIANO).y;
    visit.wake();
    visit.run(0.35);
    let fell = from - visit.at(PIANO).y;
    assert!(fell > 0.2, "{fell} m after a third of a second");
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
    visit.doors([true, false]);
    visit.run(6.0);
    assert!(visit.at(PIANO).distance(PERCH) < 0.6, "it weighs nothing");
    visit.feet = BELOW;
    visit.run(8.0);
    let far = visit.at(PIANO).distance(ADRIFT);
    assert!(far < 0.6, "{far} m from where one sees it from below");
}

#[test]
fn the_same_fall_at_any_rate_of_frames() {
    let (_turn, zone) = hall();
    let ends = [60.0_f32, 90.0, 120.0].map(|rate| {
        let mut visit = Visit::new(&zone, UPSTAIRS);
        visit.film(true);
        visit.doors([true, false]);
        visit.wake();
        visit.run_at(PLAYS, 1.0 / rate);
        assert!(visit.last(), "at {rate}");
        visit.run_at(14.0, 1.0 / rate);
        visit.at(PIANO)
    });
    assert!(
        ends.iter().all(|end| end.distance(ends[0]) < 2e-3),
        "{ends:?}"
    );
}

#[test]
fn levers_are_rusted_fast_today() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(false);
    visit.pull(0);
    visit.run(2.0);
    // Door 1 is still shut: it is the bed that has it.
    visit.wake();
    visit.run(7.0);
    let at = visit.at(PIANO);
    assert!(at.x < -3.0 && at.y > 8.0, "it is at {at}");
}

#[test]
fn a_coconut_falls_the_same_way_and_somebody_catches_it() {
    let (_turn, zone) = hall();
    // The last way is open to small things once the piano has gone it.
    let all = UPSTAIRS | 1 << STEP_DROP | 1 << STEP_PATH | 1 << STEP_PIANO;
    for (open, done) in [
        ([true, true], UPSTAIRS),
        ([false, true], UPSTAIRS),
        ([true, false], UPSTAIRS),
        ([true, false], all),
    ] {
        let mut visit = Visit::new(&zone, done);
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
        assert_eq!(visit.is_done(STEP_PATH), done == all, "{open:?}");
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
    // And it has its own again as soon as it is home.
    visit.run(0.5);
    visit.rt.show_film(visit.gameplay, false);
    assert!(visit.hears("hotel-nut-flushes", 1.0));
}

#[test]
fn whoever_sleeps_on_the_first_door_wakes_up_and_the_conductor_stands_his_ground() {
    let (_turn, zone) = hall();
    let mut visit = Visit::new(&zone, UPSTAIRS);
    visit.film(true);
    // Whoever has an eye on the third lever is shown why not, before they have a hand on it.
    assert!(!visit.hears("hotel-conductor-stamps", 2.0));
    visit.feet = Vec3::new(LEVERS[2].x, GALLERY, EDGE + 1.3);
    visit.look = (knob(2) - visit.feet - Vec3::Y * EYE_HEIGHT).normalize();
    assert!(visit.hears("hotel-conductor-stamps", 1.0));
    visit.look = Vec3::NEG_Z;
    visit.wake();
    assert!(visit.hears("hotel-bed-lamp", 12.0));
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
        let landed = visit.at(PIANO).y < 3.5;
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
