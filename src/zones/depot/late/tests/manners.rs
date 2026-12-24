//! How everybody there treats whoever plays with them.

use super::*;
use crate::zones::guests::Act;

impl Room {
    pub(super) fn doing(&self, who: usize) -> Act {
        self.night().queue.all[who].manner.doing()
    }

    /// How far item `item` is from where it starts.
    fn off(&self, item: usize) -> f32 {
        self.now.items[item].pose.position.distance(home(item))
    }
}

#[test]
fn the_conductor_greets_the_board_at_once() {
    let mut room = Room::new();
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.bring(CAP, CONDUCTOR);
    room.run(8.0);
    room.show(Year::Film);
    room.take(SKY);
    room.show(Year::Then);
    assert!(room.now.cradle(&room.game, BRACKET, SKY));
    room.run(0.4);
    assert!(matches!(room.doing(CONDUCTOR), Act::Tip(_)), "{:?}", room.doing(CONDUCTOR));
    let shut = room.now.film.as_ref().and_then(|film| film.acts.shut);
    assert!(matches!(room.night().call, Call::Boards(_)));
    assert_eq!(shut, Some("Not everybody is in yet"));
}

#[test]
fn they_get_in_while_somebody_fetches_the_board() {
    let mut room = Room::new();
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.bring(CAP, CONDUCTOR);
    room.run(1.0);
    room.show(Year::Film);
    room.run(25.0);
    assert!(room.night().queue.aboard());
    assert!(matches!(room.night().call, Call::Boards(_)), "it waits for the board");
}

#[test]
fn nothing_goes_home_while_somebody_looks_or_holds_it_out() {
    let mut room = Room::new();
    // Somebody it does not belong to holds it out for as long as it takes.
    room.take(PHONES);
    room.show(Year::Then);
    assert!(room.hand(PHONES, queue::FIRST));
    room.feet = Vec3::new(-4.5, 0.0, 9.0);
    room.run(70.0);
    assert!(matches!(room.night().heads[0], Head::Offered { .. }));
    assert!(room.off(PHONES) > 3.0);
    // A thing laid down on the far side of the shed stays there as long as it is seen, and not much longer.
    room.show(Year::Today);
    room.take(CAP);
    room.show(Year::Then);
    room.throw(CAP, Vec3::new(-4.8, 0.3, -14.0), Vec3::ZERO);
    room.run(70.0);
    assert!(room.off(CAP) > 3.0, "it went before their eyes");
    room.feet = Vec3::new(-0.3, 0.0, -18.5);
    room.run(1.0);
    assert!(room.off(CAP) < 0.3, "it is still {} m off", room.off(CAP));
}

#[test]
fn what_lies_by_the_queue_is_in_good_hands() {
    let mut room = Room::new();
    room.take(CAP);
    room.show(Year::Then);
    room.throw(CAP, Vec3::new(0.3, 0.2, -5.0), Vec3::ZERO);
    room.show(Year::Today);
    room.run(30.0);
    room.show(Year::Then);
    assert!(room.there(CAP) && room.off(CAP) > 3.0);
}

#[test]
fn the_lifeguard_waves_and_bats_back_whatever_is_not_his() {
    let mut room = Room::new();
    room.show(Year::Then);
    room.feet = Vec3::new(0.4, 0.0, 6.6);
    let seat = room.night().queue.all[LIFEGUARD].head();
    room.take(BALL);
    let from = seat + Vec3::new(-2.6, -1.2, 0.0);
    let t = 0.6;
    room.throw(BALL, from, (seat - from) / t + Vec3::Y * (0.5 * 9.81 * t));
    let mut batted = false;
    for _ in 0..180 {
        room.tick();
        batted |= matches!(room.doing(LIFEGUARD), Act::Raise(_));
    }
    assert!(batted, "it lies at {}", room.now.items[BALL].pose.position);
    let at = room.now.items[BALL].pose.position;
    assert!((at - room.feet).with_y(0.0).length() < 3.0, "{at} is nowhere near");
    room.throw_up();
    assert!(matches!(room.night().heads[1], Head::Worn(_)));
    assert_eq!(room.doing(LIFEGUARD), Act::Wave);
    room.run(3.0);
    assert_eq!(room.doing(LIFEGUARD), Act::Hang);
}

#[test]
fn nobody_walks_through_the_player_and_nobody_is_left_behind() {
    // By the queue, on the way to the door, before the step, and on the platform for a while.
    for feet in [
        Vec3::new(1.5, 0.0, DOOR_Z + 2.5),
        Vec3::new(1.5, 0.0, DOOR_Z + 0.9),
        Vec3::new(1.55, 0.0, DOOR_Z),
        Vec3::new(2.9, queue::FLOOR, DOOR_Z),
    ] {
        let mut queue = Queue::default();
        queue.board();
        let dt = 1.0 / 60.0;
        for tick in 0..(75.0 / dt) as u32 {
            queue.walk_to_the_nose();
            // After half a minute they go out of the way.
            let there = (tick as f32 * dt < 30.0).then_some(feet);
            queue.step(dt, 0.0, there, 0.0, 0.0);
            let Some(feet) = there.filter(|_| tick > 90) else { continue };
            for who in 0..CAST {
                let off = queue.all[who].manner.feet() - feet;
                assert!(
                    off.y.abs() > 0.5 || off.with_y(0.0).length() > 0.28,
                    "{who} walks through {feet} at {tick}"
                );
            }
        }
        assert!(queue.aboard(), "somebody is left over with {feet}");
    }
}

#[test]
fn father_and_child_go_to_the_step_hand_in_hand() {
    let mut queue = Queue::default();
    queue.board();
    let dt = 1.0 / 60.0;
    let (mut held, mut walked) = (0.0_f32, 0.0_f32);
    for _ in 0..(12.0 / dt) as u32 {
        queue.step(dt, 0.0, None, 0.0, 0.0);
        let child = queue.all[queue::CHILD];
        let goes = !queue.waits(queue::CHILD) && child.manner.feet().z > DOOR_Z + 0.6;
        if goes {
            walked += dt;
            held += dt * f32::from(matches!(child.manner.doing(), Act::Take { .. }));
        }
    }
    assert!(walked > 2.0 && held > walked * 0.85, "{held} s of {walked}");
}

/// The narrator counts what is put right here.
#[test]
fn the_room_tells_how_far_it_has_come() {
    let mut room = Room::new();
    let told = |room: &Room| room.now.film.as_ref().and_then(|film| film.acts.told);
    assert_eq!(told(&room), Some(0));
    room.bring(PHONES, LISTENER);
    assert_eq!(told(&room), Some(1));
    room.throw_up();
    room.bring(CAP, CONDUCTOR);
    assert_eq!(told(&room), Some(3));
    room.name_it();
    assert_eq!(told(&room), Some(4));
}

#[test]
fn nobody_ends_up_inside_what_stands_there_in_another_year() {
    let refuses = |room: &Room| (room.now.film.as_ref()).is_some_and(|film| film.acts.refuses.is_some());
    let mut room = Room::new();
    room.show(Year::Today);
    assert!(!refuses(&room), "the aisle is free in every year");
    for (from, to) in booth::solids() {
        room.feet = ((from + to) * 0.5).with_y(0.0);
        room.tick();
        assert!(refuses(&room), "{} is inside something of 1988", room.feet);
    }
    room.show(Year::Then);
    for (from, to) in stage::solids() {
        room.feet = ((from + to) * 0.5).with_y(0.0);
        room.tick();
        assert!(refuses(&room), "{} is inside something of 1936", room.feet);
    }
}
