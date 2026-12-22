//! Tests of what a guest does.

use super::gesture::{GRIP, TIP};
use super::*;

const DT: f32 = 1.0 / 60.0;

fn wait(guest: &mut Manner, seconds: f32) {
    for _ in 0..(seconds / DT) as u32 {
        guest.step(DT);
    }
}

#[test]
fn a_guest_looks_at_what_it_is_told_to() {
    for bearing in [Bearing::Standing, Bearing::Seated] {
        let mut guest = Manner::new(Vec3::new(1.0, 0.0, 2.0), 0.7, bearing);
        let ahead = Quat::from_rotation_y(0.7) * Vec3::NEG_Z;
        let at = guest.head() + ahead * 4.0 + Vec3::new(0.8, 0.6, 0.0);
        guest.watch(Some(at));
        wait(&mut guest, 4.0);
        let (hat, turn) = guest.posture().hat;
        let off = (turn * Vec3::NEG_Z).angle_between(at - hat);
        assert!(off < 0.12, "{bearing:?} looks {off} rad past it");
    }
}

#[test]
fn a_hat_goes_up_and_comes_back_and_the_glove_goes_with_it() {
    let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
    wait(&mut guest, 1.0);
    let on = guest.posture().hat.0.y;
    guest.tip();
    wait(&mut guest, TIP * 0.52);
    let up = guest.posture();
    assert!(up.hat.0.y > on + 0.15);
    assert!(
        up.palm.distance(up.hat.0) < 0.24,
        "the glove holds the brim"
    );
    wait(&mut guest, TIP);
    assert_eq!(guest.doing(), Act::Rest);
    assert!((guest.posture().hat.0.y - on).abs() < 0.02);
}

#[test]
fn whoever_gets_up_is_as_tall_as_anybody_and_nothing_jumps_on_the_way() {
    let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated);
    wait(&mut guest, 1.0);
    guest.rise(true);
    let mut last = guest.posture();
    for _ in 0..90 {
        guest.step(DT);
        let now = guest.posture();
        assert!(now.hat.0.distance(last.hat.0) < 0.03);
        assert!(now.palm.distance(last.palm) < 0.06);
        last = now;
    }
    assert_eq!(last.bearing, Bearing::Standing);
    assert!(last.body.0.length() < 1e-4, "their shoes are on the floor");
    assert!((guest.head().y - 1.66).abs() < 1e-4);
}

#[test]
fn a_child_is_smaller_and_sits_as_high_as_anybody() {
    let size = Style::Child.size();
    let child = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated).sized(size);
    let tall = Manner::new(Vec3::ZERO, 0.0, Bearing::Seated);
    assert!(child.head().y < tall.head().y - 0.1);
    // Its shoes hang over the floor, the seat of its trousers is on the cushion.
    let body = child.posture().body.0.y;
    assert!(body > 0.1 && (body + 0.52 * size - 0.52).abs() < 0.03);
    let up = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing).sized(size);
    assert!((up.head().y - 1.66 * size).abs() < 1e-4);
    assert!(up.posture().body.0.length() < 1e-4);
}

#[test]
fn a_guest_takes_goggles_off_that_are_not_there_and_holds_them_out() {
    let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
    guest.act(Act::Peer);
    let (mut near, mut far) = (f32::MAX, 0.0_f32);
    for _ in 0..(3.4 / DT) as u32 {
        guest.step(DT);
        let (right, left) = (guest.posture().palm, guest.left().palm);
        let middle = right.lerp(left, 0.5);
        near = near.min(middle.distance(guest.head() - Vec3::Y * 0.1));
        far = far.max(-middle.z);
        if guest.since > 1.0 {
            assert!(
                (0.18..0.32).contains(&right.distance(left)),
                "as wide as goggles"
            );
        }
    }
    assert!(near < 0.14 && far > 0.45, "{near} and {far}");
}

#[test]
fn an_arm_never_comes_apart() {
    let shoulder = Vec3::new(0.18, 1.4, 0.0);
    for k in 0..200 {
        let a = k as f32 * 0.37;
        let hand = shoulder + Vec3::new(a.cos(), (a * 1.7).sin(), a.sin()) * (k as f32 * 0.01);
        let (elbow, palm) = bend(shoulder, hand);
        assert!((elbow.distance(shoulder) - ARM.0).abs() < 1e-3);
        assert!((elbow.distance(palm) - ARM.1).abs() < 1e-3);
    }
}

#[test]
fn a_point_goes_the_right_way() {
    let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
    let at = Vec3::new(3.0, 4.0, -6.0);
    guest.watch(Some(at));
    guest.act(Act::Point(at));
    wait(&mut guest, 4.0);
    let posture = guest.posture();
    let arm = posture.palm - posture.upper.0;
    assert!(arm.angle_between(at - posture.upper.0) < 0.1);
}

#[test]
fn two_gloves_clap_where_one_can_see_it() {
    for (act, high) in [(Act::Clap, 1.2), (Act::ClapHigh, 1.8)] {
        let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
        guest.act(act);
        wait(&mut guest, 1.0);
        let apart = (0..240).map(|_| {
            guest.step(DT);
            let (right, left) = (guest.posture().palm, guest.left().palm);
            assert!(
                right.y > high && left.y > high,
                "{act:?}: {right} and {left}"
            );
            assert!(right.x > left.x, "they do not go through each other");
            right.distance(left)
        });
        let (low, far) = apart.fold((f32::MAX, 0.0_f32), |(l, h), x| (l.min(x), h.max(x)));
        assert!(low < 0.10 && far > 0.2, "{act:?}: {low}..{far}");
    }
}

#[test]
fn a_hat_that_is_thrown_comes_down_into_the_glove_and_back_on_its_place() {
    let mut guest = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing);
    wait(&mut guest, 0.5);
    let on = guest.posture().hat.0;
    guest.act(Act::Toss);
    let (mut last, mut top) = (on, 0.0_f32);
    for tick in 0..(16.0 / DT) as u32 {
        if tick == (9.3 / DT) as u32 {
            guest.act(Act::Rest);
        }
        guest.step(DT);
        let hat = guest.posture().hat.0;
        assert!(hat.distance(last) < 0.16, "{last} to {hat}");
        (last, top) = (hat, top.max(hat.y));
    }
    assert!(top > 3.2 && top < 4.6, "{top}");
    assert!(last.distance(on) < 0.03, "{last} for {on}");
}

#[test]
fn gloves_reach_what_is_passed_over_a_hat() {
    for bearing in [Bearing::Standing, Bearing::Seated] {
        let mut guest = Manner::new(Vec3::new(1.0, 0.0, 2.0), 0.0, bearing);
        let at = guest.head() + Vec3::new(0.0, 0.26, -0.1);
        guest.act(Act::Raise(at));
        wait(&mut guest, 1.0);
        for palm in [guest.posture().palm, guest.left().palm] {
            assert!((palm.distance(at) - GRIP).abs() < 0.04, "{palm} for {at}");
        }
    }
}

#[test]
fn a_child_that_jumps_leaves_the_floor_and_stays_where_it_is() {
    let mut child = Manner::new(Vec3::ZERO, 0.0, Bearing::Standing).sized(0.68);
    child.hop(true);
    wait(&mut child, 2.0);
    let ups = (0..120).map(|_| {
        child.step(DT);
        child.posture().body.0
    });
    let (low, high) = ups.fold((f32::MAX, 0.0_f32), |(l, h), at| {
        assert!(at.with_y(0.0).length() < 1e-4);
        (l.min(at.y), h.max(at.y))
    });
    assert!(low < 0.01 && high > 0.12, "{low}..{high}");
}
