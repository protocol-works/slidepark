//! The first minute, for somebody who knows nothing: what one key shows them, how far they have to go, what a throw gets
//! for an answer, and that nobody walks through anybody or falls into anything.

use super::newcomer::Newcomer;
use super::*;
use crate::goggles::{View, Viewer};
use crate::script::Step;

/// How far apart two places are on the floor.
fn far(a: Vec3, b: Vec3) -> f32 {
    (a - b).with_y(0.0).length()
}

#[test]
fn whoever_presses_the_key_once_stands_before_the_queue() {
    let mut player = Newcomer::new();
    player.does(&[Step::Wait(1.0)]);
    let hud = player.game.hud();
    assert!(hud.objective.contains("waiting") && hud.objective.contains("1988"), "{}", hud.objective);
    assert_eq!((hud.viewer, hud.turns_to), (Viewer::Now, Some(View::Then)));
    player.does(&[Step::Goggles, Step::Wait(1.2)]);
    let hud = player.game.hud();
    assert_eq!((hud.viewer, hud.turns_to), (Viewer::Then, Some(View::Film)));
    assert!(hud.objective.contains("missing something"));
    // Every one of them is in the picture, without a step or a turn: it is 96 degrees wide.
    let (eye, look) = (player.game.player().feet, crate::zone::yaw_forward(player.game.player().yaw));
    for (who, guest) in player.night().queue.all.iter().enumerate() {
        let to = (guest.head() - eye).with_y(0.0);
        let off = look.angle_between(to).to_degrees();
        assert!(off < 46.0, "{who} is {off} degrees off");
        assert!(who < queue::FIRST || to.length() < 19.0);
    }
    player.does(&[Step::Goggles, Step::Wait(1.2)]);
    assert_eq!(player.game.hud().viewer, Viewer::Film);
    player.does(&[Step::Goggles, Step::Wait(1.2)]);
    assert_eq!(player.game.hud().viewer, Viewer::Now);
}

#[test]
fn what_is_lost_lies_close_to_whose_it_is() {
    let people = Queue::default();
    let feet = |who: usize| people.all[who].manner.feet();
    let shelf = lost::BEFORE;
    let cap = lost::homes()[2].position;
    assert!(far(shelf, feet(LISTENER)) < 5.5);
    assert!(far(shelf, feet(LIFEGUARD)) < 2.5, "he catches it from the shelf");
    assert!(far(shelf, cap) < 6.5);
    assert!(far(cap, feet(CONDUCTOR)) < 8.0);
    let arrival = Vec3::new(-0.3, 0.0, 10.9);
    // In, to the shelf, there and back with the first, up with the second, and across with the third.
    let all = far(arrival, shelf) + 2.0 * far(shelf, feet(LISTENER)) + far(shelf, cap) + far(cap, feet(CONDUCTOR));
    assert!(all < 32.0, "{all} m");
}

#[test]
fn a_throw_past_everybody_is_answered_at_once() {
    for (index, item) in [PHONES, SHADES, CAP].into_iter().enumerate() {
        for year in [Year::Then, Year::Today] {
            let mut room = Room::new();
            room.take(item);
            room.show(year);
            room.look = Vec3::NEG_X;
            room.run(0.1);
            room.throw(item, room.feet + Vec3::new(-0.4, 1.4, 0.0), Vec3::new(-3.0, 2.0, 0.0));
            let mut said = None;
            for _ in 0..(1.6 / room.dt) as u32 {
                room.tick();
                said = said.or(room.acts().toast);
            }
            let said = said.unwrap_or_else(|| panic!("nothing is said about {item} in {year:?}"));
            assert!(said.contains(["headphones", "sunglasses", "cap"][index]) && said.contains("floor"), "{said}");
            // And there it is, in this year, and the first hint says so.
            assert!(room.there(item) && room.now.items[item].lies());
            room.run(0.1);
            if year != Year::Then {
                continue;
            }
            let first = room.first();
            assert!(first.contains(" lie") && !first.contains("Walkman"), "{first}");
        }
    }
}

#[test]
fn the_first_hint_says_where_a_lost_thing_is_now() {
    let mut room = Room::new();
    room.take(PHONES);
    room.show(Year::Then);
    room.throw(PHONES, Vec3::new(0.6, 0.4, 1.0), Vec3::ZERO);
    room.run(0.8);
    assert_eq!(room.first(), "The headphones lie on the floor beside the queue, in August 1988.");
    room.take(PHONES);
    room.throw(PHONES, Vec3::new(2.2, 0.4, 6.6), Vec3::ZERO);
    room.run(0.8);
    assert_eq!(room.first(), "The headphones lie on the floor by the high chair, in August 1988.");
}

/// From straight below, from the shelf, from either side and from nine metres away.
#[test]
fn whoever_throws_something_at_whose_it_is_hits_them() {
    let people = Queue::default();
    for (index, (item, owner)) in state::HEADS.into_iter().enumerate() {
        let head = people.all[owner].head();
        let all = [Vec3::new(-0.8, 0.0, 0.3), Vec3::new(-2.0, 0.0, 1.0), Vec3::new(-1.5, 0.0, 5.0), Vec3::new(-5.0, 0.0, -4.0), Vec3::new(-8.0, 0.0, 3.0)];
        for from in all {
            let mut room = Room::new();
            room.take(item);
            room.show(Year::Then);
            room.feet = head.with_y(0.0) + from;
            let eye = room.feet + Vec3::Y * 1.62;
            // Not quite straight at them either.
            room.look = Quat::from_rotation_y(0.2) * (head - eye).normalize();
            room.run(0.1);
            let speed = room.look * 5.0 + Vec3::Y;
            room.throw(item, eye + room.look * 0.4, speed);
            room.run(1.3);
            assert!(matches!(room.night().heads[index], Head::Worn(_)), "{item} from {from}: {:?}", room.night().heads);
        }
    }
}

#[test]
fn a_throw_at_somebody_else_is_tried_on() {
    let mut room = Room::new();
    room.take(PHONES);
    room.show(Year::Then);
    let head = room.night().queue.all[queue::FIRST + 2].head();
    room.feet = head.with_y(0.0) - Vec3::X * 3.0;
    let eye = room.feet + Vec3::Y * 1.62;
    room.look = (head - eye).normalize();
    room.run(0.1);
    room.throw(PHONES, eye + room.look * 0.4, room.look * 5.0);
    room.run(1.0);
    assert!(matches!(room.night().heads[0], Head::Tried { who, .. } if who == queue::FIRST + 2), "{:?}", room.night().heads);
}

#[test]
fn a_throw_is_offered_only_from_where_it_lands() {
    let mut room = Room::new();
    room.take(SHADES);
    room.show(Year::Then);
    let offered = |room: &mut Room, feet: Vec3| {
        room.feet = feet;
        room.run(0.1);
        room.acts().early & (1 << HIGH_CHAIR) == 0
    };
    assert!(offered(&mut room, lost::BEFORE) && offered(&mut room, Vec3::new(-0.3, 0.0, 10.9)));
    assert!(room.remark("lifeguard").is_none());
    assert!(!offered(&mut room, Vec3::new(-0.8, 0.0, -4.0)));
    assert_eq!(room.remark("lifeguard"), Some("Too far to throw. A few steps closer"));
}

/// With the real hands and the real reticle: wherever the throw is offered, right under him, beside his chair, behind
/// it, and with the reticle barely on him, it lands.
#[test]
fn a_throw_that_is_offered_lands() {
    let head = Queue::default().all[LIFEGUARD].head();
    let under = |x: f32, z: f32| queue::CHAIR + Vec3::new(x, 0.0, z);
    let mut offered = 0;
    for (from, aside) in [
        (under(0.0, -1.15), Vec3::ZERO),
        (under(-1.15, 0.0), Vec3::new(0.0, 0.45, 0.0)),
        (under(-1.15, 0.0), Vec3::new(0.0, 0.0, 0.5)),
        (under(-1.10, 1.10), Vec3::new(0.0, -0.5, 0.0)),
        (under(-0.9, -1.15), Vec3::new(-0.4, 0.2, 0.0)),
        (under(-2.6, -1.0), Vec3::new(0.0, 0.0, -0.55)),
        (Vec3::new(-0.8, 0.0, 0.4), Vec3::new(0.5, 0.0, 0.0)),
    ] {
        let mut player = Newcomer::new();
        player.turns_to(Year::Today);
        player.does(&[
            Step::WalkTo(Vec3::new(0.6, 0.0, 5.6)),
            Step::WalkTo(lost::BEFORE),
            Step::LookAtItem(SHADES),
            Step::Interact,
            Step::Wait(0.2),
        ]);
        player.turns_to(Year::Then);
        if from.z > queue::CHAIR.z || from.x < 3.0 {
            player.does(&[Step::WalkTo(Vec3::new(1.2, 0.0, 5.5))]);
        }
        player.does(&[Step::WalkTo(from), Step::LookAt(head + aside), Step::Wait(0.1)]);
        if player.could().1 != "lifeguard" {
            continue;
        }
        offered += 1;
        player.does(&[Step::Interact, Step::Wait(1.8)]);
        assert!(matches!(player.night().heads[1], Head::Worn(_)), "from {from}, {aside} beside him: {:?}", player.night().heads);
    }
    assert!(offered >= 6, "{offered} times");
}

/// The ball lies where nobody walks into it, and stays there; and whoever is offered it has an answer.
#[test]
fn the_ball_is_out_of_the_way_and_everybody_has_a_word_for_it() {
    let mut room = Room::new();
    for year in [Year::Then, Year::Film, Year::Then] {
        room.show(year);
        room.run(3.0);
        assert!(room.now.items[BALL].pose.position.distance(home(BALL)) < 0.06, "{}", room.now.items[BALL].pose.position);
    }
    room.take(BALL);
    for who in 0..CAST {
        room.feet = room.night().queue.all[who].manner.feet().with_y(0.0) + Vec3::new(-1.7, 0.0, 0.0);
        room.run(0.1);
        let near = |remark: &crate::interact::film::Remark| remark.at.distance(room.night().queue.all[who].head()) < 0.4;
        assert!(room.acts().remarks.iter().any(near), "{who} says nothing");
    }
}

/// Down both tracks from end to end, in every year: over the boards, and never below the floor.
#[test]
fn nobody_falls_into_a_pit() {
    let mut player = Newcomer::new();
    for year in [Year::Today, Year::Then, Year::Film] {
        player.turns_to(year);
        for way in [
            [Vec3::new(TRACKS[0], 0.0, 15.2), Vec3::new(TRACKS[0], 0.0, 5.6)],
            [Vec3::new(0.6, 0.0, 5.6), Vec3::new(-0.8, 0.0, -0.4)],
        ] {
            for to in way {
                player.does(&[Step::WalkTo(to)]);
                assert!(player.game.player().feet.y > -0.05, "{} in {year:?}", player.game.player().feet);
            }
        }
    }
    // Nor is there a hole anywhere else over the two of them.
    let mut room = Room::new();
    for (from, to) in planks::solids() {
        for year in [Year::Today, Year::Then, Year::Film] {
            room.show(year);
            room.feet = (from + to) * 0.5;
            assert!(!(0..2).any(|k| room.acts().open & (1 << state::PLANKS[k]) != 0), "{year:?}");
        }
        assert!(to.y < 0.05, "one does not trip over them");
    }
}

/// Whoever walks into the queue is given room, and never has anybody in them.
#[test]
fn whoever_walks_into_the_queue_is_let_through() {
    let mut queue = Queue::default();
    let dt = 1.0 / 60.0;
    for (from, to) in [
        (Vec3::new(-0.8, 0.0, -2.0), Vec3::new(1.75, 0.0, -2.0)),
        (Vec3::new(1.5, 0.0, 3.0), Vec3::new(1.5, 0.0, -5.0)),
        (Vec3::new(0.3, 0.0, 1.0), Vec3::new(0.3, 0.0, -5.0)),
    ] {
        let seconds = from.distance(to) / 1.6;
        let mut last = queue;
        for tick in 0..(seconds / dt) as u32 {
            let feet = from.lerp(to, tick as f32 * dt / seconds);
            queue.step(dt, 0.0, Some(feet), 0.0, 0.0);
            for who in (0..CAST).filter(|who| *who != LIFEGUARD) {
                let at = queue.all[who].manner.feet();
                assert!(tick < 5 || far(at, feet) > 0.55, "{who} is in the player at {feet}");
                assert!(far(at, last.all[who].manner.feet()) < 6.0 * dt || tick < 5, "{who} jumps at {feet}");
            }
            last = queue;
        }
        for _ in 0..240 {
            queue.step(dt, 0.0, None, 0.0, 0.0);
        }
        for who in queue::FIRST..CAST {
            assert!(far(queue.all[who].manner.feet(), queue::place(who).0) < 0.05, "{who} is not back");
        }
    }
}
