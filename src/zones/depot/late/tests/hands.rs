//! Whom one hands something to: the one the reticle is on, wherever they have stepped, and nobody stands before them.

use super::super::super::TRAM_Z;
use super::super::lost;
use super::newcomer::Newcomer;
use super::*;
use crate::player::Player;
use crate::script::Step;

/// How far `at` is from the way somebody at `eye` looks who sees `to`, if it is nearer than that.
fn before(eye: Vec3, to: Vec3, at: Vec3) -> Option<f32> {
    let way = (to - eye).with_y(0.0);
    let off = (at - eye).with_y(0.0);
    let along = off.dot(way.normalize_or_zero());
    (along > 0.0 && along < way.length()).then(|| (off - way.normalize_or_zero() * along).length())
}

#[test]
fn the_prompt_names_whoever_the_reticle_is_on() {
    let mut player = Newcomer::new();
    player.turns_to(Year::Today);
    player.does(&[
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(0.6, 0.0, 5.6)),
        Step::WalkTo(lost::BEFORE),
        Step::LookAtItem(PHONES),
        Step::Interact,
        Step::Wait(0.2),
        Step::WalkTo(Vec3::new(0.6, 0.0, 5.6)),
    ]);
    player.turns_to(Year::Then);
    for z in [2.4, 0.6, -1.2, -2.6, -4.2] {
        // Close by, where the conductor would be in the way, and from across the shed.
        for x in [-0.2, -0.9] {
            player.does(&[Step::WalkTo(Vec3::new(x, 0.0, z)), Step::Wait(1.0)]);
            for who in (queue::FIRST..CAST).filter(|who| ![queue::CHILD, queue::FATHER].contains(who)) {
                let people = player.night().queue;
                let eye = player.game.player().view().eye;
                let chest = people.all[who].head() - Vec3::Y * 0.35;
                if chest.distance(eye) > 2.6 {
                    continue;
                }
                player.does(&[Step::LookAt(chest), Step::Wait(2.6)]);
                let people = player.night().queue;
                // Close behind each other two of the queue are one for the reticle.
                let hidden = (0..CAST).filter(|other| ![who, LIFEGUARD].contains(other)).find(|other| {
                    before(eye, chest, people.all[*other].manner.feet()).is_some_and(|off| off < 0.45)
                });
                assert!(hidden != Some(CONDUCTOR), "he stands before {who} for somebody at {eye}");
                if hidden.is_some() {
                    continue;
                }
                assert_eq!(player.could(), ("Hand to", state::called(who)), "{who} from {eye}");
                let says = player.game.hud().prompt.map_or("", |prompt| prompt.reason);
                assert!(!says.is_empty(), "nothing is said about {who}");
                assert_eq!(who == LISTENER, says.contains("Walkman"), "{who}: {says}");
            }
        }
    }
    // He is there for whoever wants him.
    player.does(&[Step::WalkTo(Vec3::new(-0.9, 0.0, -1.4)), Step::Wait(1.5)]);
    let him = player.night().queue.all[CONDUCTOR];
    player.does(&[Step::LookAt(him.head() - Vec3::Y * 0.3), Step::Wait(0.6)]);
    assert_eq!(player.could(), ("Hand to", "conductor"));
}

/// With the cap in hand he stays where he is, and further from everybody's toes than the others.
#[test]
fn the_conductor_keeps_his_distance_but_not_from_his_cap() {
    let mut room = Room::new();
    room.take(CAP);
    room.show(Year::Then);
    let him = |room: &Room| room.night().queue.all[CONDUCTOR].manner.feet();
    room.feet = Vec3::new(-0.9, 0.0, -2.6);
    room.look = Vec3::X;
    room.run(2.0);
    assert!(him(&room).distance(Vec3::new(0.3, 0.0, -2.6)) < 0.05, "{}", him(&room));
    for feet in [Vec3::new(0.3, 0.0, -2.0), Vec3::new(0.0, 0.0, -2.8), Vec3::new(0.3, 0.0, -3.4)] {
        room.feet = feet;
        room.run(2.5);
        let off = (him(&room) - feet).with_y(0.0).length();
        assert!(off > 0.95 && him(&room).x < 0.75, "{} is {off} m from {feet}", him(&room));
    }
}

/// Nor does he stand before those whom somebody only looks at past him, but whoever looks at him finds him where he is.
#[test]
fn the_conductor_gets_out_of_sight() {
    let mut room = Room::new();
    room.show(Year::Then);
    let him = |room: &Room| room.night().queue.all[CONDUCTOR].manner.feet();
    room.feet = Vec3::new(-0.9, 0.0, -2.9);
    let eye = room.feet + Vec3::Y * 1.62;
    room.look = (him(&room) + Vec3::Y * 1.3 - eye).normalize();
    let was = him(&room);
    room.run(6.0);
    assert!(him(&room).distance(was) < 0.05, "{}", him(&room));
    // Past him, on either side, close enough for his sleeve to be in the way.
    for (who, beside) in [(7, 0.3), (7, -0.3), (queue::DANCER, 0.3), (queue::DANCER, -0.3)] {
        room.look = Vec3::NEG_X;
        room.run(3.0);
        assert!(him(&room).distance(was) < 0.05, "he does not come back: {}", him(&room));
        let chest = room.night().queue.all[who].head() - Vec3::Y * 0.3;
        let past = was + Vec3::Z * beside;
        let on = (chest - past).with_y(0.0).normalize();
        room.feet = past - on * 1.2;
        let eye = room.feet + Vec3::Y * 1.62;
        room.look = (chest - eye).normalize();
        room.run(3.0);
        let off = before(eye, chest, him(&room)).unwrap_or(9.0);
        assert!(off > 0.45, "{who}, {beside}: he is {off} m beside the look, at {}", him(&room));
    }
}

/// While the car hangs there nobody gets under it, from either side or from its ends.
#[test]
fn nobody_gets_under_the_car() {
    let mut room = Room::new();
    room.feet = Vec3::new(-0.6, 0.0, TRAM_Z);
    room.all_is_done();
    room.until_invited();
    room.run(19.0);
    assert!(room.night().ready());
    for (from, to) in [
        (Vec3::new(0.9, 0.0, -11.0), Vec3::new(TRACKS[1], 0.0, -11.0)),
        (Vec3::new(0.9, 0.0, -13.6), Vec3::new(TRACKS[1], 0.0, -13.6)),
        (Vec3::new(5.6, 0.0, -11.0), Vec3::new(TRACKS[1], 0.0, -11.0)),
        (Vec3::new(1.4, 0.0, -6.0), Vec3::new(TRACKS[1], 0.0, -9.0)),
        (Vec3::new(1.4, 0.0, -19.0), Vec3::new(TRACKS[1], 0.0, -15.5)),
    ] {
        room.feet = from;
        room.run(0.2);
        let mut player = Player::at(crate::zone::Pose::new(room.feet, 0.0));
        room.walk(&mut player, to, 3.0);
        let (x, z) = (player.feet.x - TRACKS[1], player.feet.z - TRAM_Z);
        let below = x.abs() < tram::HALF_WID && z.abs() < tram::HALF_LEN;
        assert!(!below || player.feet.y > 1.0, "{} is under it, from {from}", player.feet);
    }
}
