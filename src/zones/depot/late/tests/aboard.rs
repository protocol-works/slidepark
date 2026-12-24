//! The end of the evening for somebody with feet: in the car when it rises, or in the way of what comes out of
//! the floor.

use super::super::super::TRAM_Z;
use super::super::state::on_track;
use super::*;
use crate::input::Input;
use crate::player::Player;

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

#[test]
fn whoever_walks_in_goes_up_with_the_car() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, DOOR_Z), 3.2);
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, TRAM_Z + 3.0), 1.0);
    let floor = queue::FLOOR;
    assert!((player.feet.y - floor).abs() < 0.03, "{} is not in the car", player.feet);
    let mut left = None;
    let here = player.feet;
    for tick in 0..(20.0 / room.dt) as u32 {
        room.walk(&mut player, here, room.dt * 1.5);
        let lift = room.night().lift();
        let off = player.feet.y - floor - lift;
        assert!(off.abs() < 0.03, "{off} m off the floor at {lift}");
        if room.way() == Some(true) && left.is_none() {
            left = Some(tick);
            assert!((lift - LIFT).abs() < 0.01, "the way opens at {lift}");
        }
    }
    let left = left.expect("they can leave") as f32 * room.dt;
    assert!((11.0..15.5).contains(&left), "they wait {left} s");
    // Under the car there is nothing any more.
    for z in [-17.0_f32, -14.0, -12.0, -9.0, -7.6] {
        let from = Vec3::new(TRACKS[1], 0.9, z);
        let hit = room.walkers.sweep_sphere(from, 0.1, Vec3::NEG_Y, 0.6, None);
        assert!(hit.is_none(), "something is left at {z}");
    }
    // And it comes down with whoever takes the goggles off.
    room.show(Year::Today);
    assert!((room.feet.y - floor).abs() < 0.03, "{}", room.feet);
}

#[test]
fn whoever_stays_outside_waits_for_the_step() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.2, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    room.run(12.0);
    assert!(matches!(room.night().call, Call::Rises(_)));
    assert_eq!(room.way(), Some(false), "the step is not down");
    room.run(6.0);
    assert_eq!(room.way(), Some(true));
    let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
    room.walk(&mut player, Vec3::new(TRACKS[1], 0.0, DOOR_Z), 4.0);
    let up = player.feet.y - queue::FLOOR - LIFT;
    assert!(up.abs() < 0.05, "{} is not in the car", player.feet);
}

#[test]
fn nobody_has_the_step_drawn_away_from_under_them() {
    let mut room = Room::new();
    room.feet = Vec3::new(0.3, 0.0, DOOR_Z);
    room.all_is_done();
    room.until_invited();
    room.feet = Vec3::new(1.95, 0.412, DOOR_Z);
    room.run(8.0);
    assert!(matches!(room.night().call, Call::Invites(_)));
    room.feet = Vec3::new(0.6, 0.0, DOOR_Z);
    room.run(0.1);
    assert!(matches!(room.night().call, Call::Rises(_)));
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
