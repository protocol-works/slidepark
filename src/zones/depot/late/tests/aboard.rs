//! The end of the evening for somebody with feet: in the car when it rises, or in the way of what comes out of
//! the floor.

use super::super::super::{HALF_L, TRAM_Z, WALL_T, tram};
use super::super::state::on_track;
use super::*;
use crate::input::Input;
use crate::player::Player;
use crate::zones::guests::Act;

impl Room {
    /// Everybody has what they need, and the board hangs.
    fn all_is_done(&mut self) {
        self.bring(PHONES, LISTENER);
        self.throw_up();
        self.bring(CAP, CONDUCTOR);
        self.run(2.0);
        self.name_it();
        // The gate of the first lap has long been folded away.
        self.now.unlock(&self.game);
    }

    /// Until the conductor shows the player in.
    fn until_invited(&mut self) {
        for _ in 0..(45.0 / self.dt) as u32 {
            if matches!(self.night().call, Call::Invites(_)) {
                return;
            }
            self.tick();
        }
        panic!("it never comes to that: {:?}", self.night().call);
    }

    /// Walks towards `to` for at most `seconds`, as the game would.
    fn walk(&mut self, player: &mut Player, to: Vec3, seconds: f32) {
        for _ in 0..(seconds / self.dt) as u32 {
            let way = (to - player.feet).with_y(0.0);
            let input = Input {
                forward: if way.length() > 0.12 { 1.0 } else { 0.0 },
                ..Input::default()
            };
            player.yaw = (-way.x).atan2(-way.z);
            player.step(self.dt, &input, &self.walkers);
            self.feet = player.feet;
            self.tick();
            player.feet = self.feet;
        }
    }
}

/// The two ways through the whole evening, as the game plays them: somebody who sees it from the floor and gets in at the
/// end, and somebody who gets in when they are asked to.
#[test]
fn both_ways_through_the_evening_end_on_the_ride() {
    use crate::app::playthrough::{Playthrough, Route};
    use crate::route::Later;
    use crate::world::{LoadOptions, World};
    for lit in 0..2 {
        let depot = crate::world::zone_index("depot").expect("there is a depot");
        let options = LoadOptions {
            quality: crate::bake::BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(depot),
            only_link: None,
            ..LoadOptions::default()
        };
        let world = World::load(&options).expect("the depot builds");
        let run = Playthrough::new(world, Route::Zone(depot)).expect("starts");
        let mut run = run.at_later(Some(Later::Late(lit)));
        let mut aboard = 0;
        while !run.advance().expect("it does not get stuck").done {
            let late = LATEST.with(|latest| latest.borrow().clone()).expect("joined");
            let late = late.borrow();
            let Some((night, _)) = late.night() else { continue };
            let within = night.risen() > 1.0 && night.aboard(Some(night.eye - Vec3::Y * 1.62));
            aboard += u32::from(within);
        }
        assert!(run.warnings().is_empty(), "{lit}: {:?}", run.warnings());
        // Both are driven off, but one has seen all of the rest from the floor.
        let seconds = aboard as f32 / 60.0;
        assert!(if lit == 0 { (13.0..22.0).contains(&seconds) } else { seconds > 32.0 }, "{lit}: {seconds} s in the car");
    }
}

/// Whoever is in is driven off: they stand where they stood on its floor all the way, and the ride takes over while the
/// car is well out of the shed.
#[test]
fn whoever_walks_in_is_driven_off() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, DOOR_Z), 3.2);
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, TRAM_Z + 3.0), 1.0);
    let floor = queue::FLOOR;
    assert!((player.feet.y - floor).abs() < 0.03, "{} is not in the car", player.feet);
    let stops = player.feet;
    room.walk(&mut player, stops, 0.5);
    let (mut waits, mut gone) = (0.0, false);
    let (place, mut far) = (player.feet, 0.0_f32);
    for _ in 0..(60.0 / room.dt) as u32 {
        // They stand still, but nobody holds them.
        let here = player.feet;
        room.walk(&mut player, here, room.dt * 1.5);
        let moved = room.night().moved();
        let off = player.feet - place - moved;
        assert!(off.abs().max_element() < 0.05, "{off} off their place in the car, which has gone {moved}");
        far = far.max(off.length());
        assert_eq!(room.way(), Some(false), "there is no door to go through");
        if !matches!(room.night().call, Call::Goes { .. }) {
            waits += room.dt;
        }
        gone = room.now.film.as_ref().and_then(|film| film.acts.departs).is_some_and(|departs| departs.gone);
        if gone {
            break;
        }
    }
    assert!(gone, "it never leaves: {:?}", room.night().call);
    assert!(far < 0.02, "{far} m off their place");
    assert!((20.0..32.0).contains(&waits), "they wait {waits} s");
    // Under the car there is nothing any more.
    for z in [-17.0_f32, -14.0, -12.0, -9.0, -7.6] {
        // The torn ground is shut off a little below where its floor was.
        let from = Vec3::new(TRACKS[1], 0.95, z);
        let hit = room.walkers.sweep_sphere(from, 0.1, Vec3::NEG_Y, 0.2, None);
        assert!(hit.is_none(), "something is left at {z}");
    }
}

/// In any other year there is nothing up there: the goggles stay as they are.
#[test]
fn nobody_takes_the_goggles_off_in_the_air() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    let refuses = |room: &Room| (room.now.film.as_ref()).is_some_and(|film| film.acts.refuses.is_some());
    assert!(!refuses(&room));
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, DOOR_Z), 3.2);
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, TRAM_Z + 2.4), 9.0);
    assert!(room.night().lift() > 0.3 && refuses(&room), "{}", player.feet);
}

/// Whoever stays outside keeps the floor they stand on for as long as they like, and the car waits for them.
#[test]
fn whoever_stays_outside_is_waited_for() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.2, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    room.feet.x = -0.4;
    room.run(19.0);
    assert!(matches!(room.night().call, Call::Rises(_)));
    assert!(room.night().ready(), "the step is down");
    room.run(80.0);
    assert!(matches!(room.night().call, Call::Rises(_)), "it leaves without them");
    let under = room.walkers.sweep_sphere(room.feet + Vec3::Y * 0.9, 0.2, Vec3::NEG_Y, 1.0, None);
    assert!(under.is_some(), "there is no floor under {}", room.feet);
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, DOOR_Z), 4.0);
    let up = player.feet.y - queue::FLOOR - LIFT;
    assert!(up.abs() < 0.05, "{} is not in the car", player.feet);
    // In the door it does not shut on them; a step further in it goes.
    room.walk(&mut player, Vec3::new(TRACKS[1] - 0.95, 0.0, DOOR_Z), 9.0);
    assert!(matches!(room.night().call, Call::Rises(_)), "{}", player.feet);
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, TRAM_Z + 2.4), 6.0);
    assert!(matches!(room.night().call, Call::Goes { .. }), "{}: {:?}", player.feet, room.night().call);
}

/// Whoever stands on the step holds nobody up for ever, and does not fall between the car and the floor.
#[test]
fn the_step_holds_nobody_up_for_ever() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    let step = Vec3::new(TRACKS[1] - tram::HALF_WID - 0.28, 0.0, DOOR_Z);
    room.walk(&mut player, step, 6.0);
    assert!(matches!(room.night().call, Call::Invites(_)), "{}: {:?}", player.feet, room.night().call);
    room.walk(&mut player, step, 4.0);
    assert!(matches!(room.night().call, Call::Rises(_)), "{}: {:?}", player.feet, room.night().call);
    room.walk(&mut player, step, 12.0);
    assert!(player.feet.y > -0.05, "{} is under the floor", player.feet);
}

/// The step does not come down round anybody's legs.
#[test]
fn the_step_waits_for_whoever_stands_under_it() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    room.feet = Vec3::new(1.2, 0.0, DOOR_Z);
    room.run(24.0);
    let steps = room.night().steps;
    assert!(steps > 0.0 && steps < 0.5 && !room.night().ready(), "{steps}");
    // And it does not do so without a word.
    let says = room.now.film.as_ref().and_then(|film| film.acts.objective);
    assert_eq!(says, Some("It is letting its step down. Stand back a little."));
    let act = room.night().queue.all[CONDUCTOR].manner.doing();
    assert!(matches!(act, Act::Point(_) | Act::Offer(_)), "he waves them back: {act:?}");
    room.feet = Vec3::new(-0.4, 0.0, DOOR_Z);
    room.run(4.0);
    assert!(room.night().ready());
}

#[test]
fn the_rails_wait_for_whoever_stands_on_them() {
    let mut room = Room::new();
    room.feet = Vec3::new(3.2, 0.0, -5.8);
    room.all_is_done();
    room.until_invited();
    room.run(10.0);
    let night = room.night();
    assert!(night.tears[0] > 5.0 && night.tears[1] == 0.0, "{:?}", night.tears);
    let under = |room: &Room| {
        let from = room.feet + Vec3::Y * 0.9;
        room.walkers.sweep_sphere(from, 0.2, Vec3::NEG_Y, 0.6, None).is_none()
    };
    assert!(under(&room), "a wall has closed round them");
    room.feet = Vec3::new(0.6, 0.0, -4.0);
    room.run(1.0);
    assert!(room.night().tears[1] > 0.5);
    // In another year one can stand there, and then the goggles stay as they are.
    let refuses = |room: &Room| (room.now.film.as_ref()).is_some_and(|film| film.acts.refuses.is_some());
    assert!(!refuses(&room));
    room.show(Year::Today);
    for feet in [Vec3::new(3.2, 0.0, -5.8), Vec3::new(-3.2, 0.0, -12.0)] {
        assert!(on_track(0, feet, 0.0) || on_track(1, feet, 0.0));
        room.feet = feet;
        room.run(0.1);
        assert!(refuses(&room), "{feet}");
    }
    room.feet = Vec3::new(0.0, 0.0, -4.0);
    room.run(0.1);
    assert!(!refuses(&room));
}

/// Nobody walks out by either doorway, on any lap and in any year: the second one only opens for the late tram.
#[test]
fn the_doorways_are_shut_to_whoever_is_on_foot() {
    let mut room = Room::new();
    for chapter in [Chapter::Park, Chapter::Astray, Chapter::Home, Chapter::Summer, Chapter::Late] {
        room.chapter = chapter;
        for year in [Year::Today, Year::Film, Year::Then] {
            room.show(year);
            for (track, aside) in TRACKS.into_iter().flat_map(|track| [-1.2, 0.0, 1.2].map(|aside| (track, aside))) {
                let from = Vec3::new(track + aside, 1.0, -HALF_L - WALL_T + 0.6);
                let hit = room.walkers.sweep_sphere(from, 0.1, Vec3::NEG_Z, 1.2, None);
                assert!(hit.is_some(), "one gets out at {from} in {chapter:?}, {year:?}");
            }
        }
    }
}
