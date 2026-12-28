//! What the first players tried who did not know how Terminus goes, and what comes of it now.

use relic::prelude::*;

use super::super::lent::{FILLS, gaps};
use super::super::state::{BALL, RING, SLABS};
use super::super::{plan, script};
use super::naive::{filled, leaves, split, takes};
use super::{DT, Night, visit};
use crate::input::Input;
use crate::script::Step;

/// The footstool or the doorstep in one's hands, before a stair that stands still.
fn before_the_stair(slab: usize) -> Night {
    let mut night = Night::new(1);
    night.walk([Step::Wait(8.0), Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6))]);
    fetches(&mut night, slab);
    night.walk(script::stops(None));
    night
}

fn fetches(night: &mut Night, slab: usize) {
    let way = if slab == SLABS[0] {
        Vec3::new(-5.0, 0.0, 4.6)
    } else {
        Vec3::new(-6.4, 0.0, 6.6)
    };
    night.walk([Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6)), Step::WalkTo(way)]);
    night.walk(takes(slab));
    night.walk([Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6))]);
}

/// From beside the stair, from below the gap and from in front of it, with either key or thrown: there is a prompt, and
/// the step goes in.
#[test]
fn a_step_goes_into_its_gap_from_anywhere_near() {
    let [low, _] = gaps();
    let ways = [
        (Vec3::new(0.3, 0.0, 2.1), Step::Interact),
        (Vec3::new(0.2, 0.0, -1.9), Step::Drop),
        (Vec3::new(0.1, 0.0, 0.3), Step::Drop),
        (Vec3::new(2.6, 0.0, 2.4), Step::Throw),
    ];
    for (off, lets_go) in ways {
        let mut night = before_the_stair(SLABS[1]);
        let from = low.with_y(0.0) + off;
        if off.z < 0.0 {
            night.walk([Step::WalkTo(Vec3::new(-17.0, 0.0, 5.6))]);
        } else {
            night.walk([Step::WalkTo(Vec3::new(-17.0, 0.0, 10.4))]);
        }
        night.walk([
            Step::WalkTo(from.with_z(from.z.signum() * from.z.abs().max(0.1))),
            Step::LookAt(low),
            Step::Wait(0.3),
        ]);
        let prompt = night.0.hud().prompt.expect("something is offered");
        assert_eq!((prompt.verb, prompt.object), (FILLS, "step"), "{off}");
        night.walk([lets_go, Step::Wait(1.2)]);
        assert!(filled(&night, SLABS[1]), "{off}: {}", night.says());
        // And nobody takes it out again.
        night.walk([Step::Interact, Step::Wait(0.3)]);
        assert!(night.0.hud().carrying.is_none(), "{off}");
        assert!(night.says().contains("one step"), "{}", night.says());
        // Nobody is stuck where it came to be.
        let was = night.feet();
        night.walk([
            Step::LookAt(low + Vec3::new(4.0, 0.0, 3.0)),
            Step::Stride(0.8),
        ]);
        assert!(night.feet().distance(was) > 0.8, "{off}: {was}");
    }
}

/// Both steps set from the setts, the objective says so, on this side of the diamond and on the other, and one walks up
/// and out.
#[test]
fn both_steps_can_be_set_from_the_setts() {
    let mut night = before_the_stair(SLABS[0]);
    let beside = gaps()[0].with_y(0.0) + Vec3::new(0.3, 0.0, 2.1);
    let sets = |n: usize| {
        [
            Step::WalkTo(Vec3::new(-17.0, 0.0, 10.4)),
            Step::WalkTo(beside),
            Step::LookAt(gaps()[n]),
            Step::Interact,
            Step::Wait(1.0),
            Step::WalkTo(Vec3::new(-17.0, 0.0, 10.4)),
        ]
    };
    night.walk(sets(1));
    assert!(filled(&night, SLABS[0]));
    night.walk([Step::Goggles, Step::Wait(1.0)]);
    assert_eq!(night.says(), "The stair is short of one step");
    fetches(&mut night, SLABS[1]);
    night.walk(script::stops(None));
    night.walk(sets(0));
    assert!(filled(&night, SLABS[1]));
    assert!(night.says().starts_with("It is a stair, for as long"));
    night.walk([Step::Goggles, Step::Wait(1.0)]);
    assert_eq!(night.says(), "The stair has all its steps");
    night.walk(script::stops(None));
    let (_, up) = split(script::again(&visit(1)), "way-out");
    let mut steps = vec![
        Step::WalkTo(Vec3::new(-16.2, 0.0, 8.0)),
        Step::WalkTo(plan::stair(3).0),
    ];
    steps.extend(up);
    assert!(night.play(steps, leaves), "{}", night.says());
}

/// Far from the gaps one reads that this is none, once. Over the edge or on its edge against a pier the step does not
/// stay.
#[test]
fn a_step_that_is_let_go_of_elsewhere_can_be_taken_again() {
    let mut night = before_the_stair(SLABS[1]);
    let toasts = |night: &Night| {
        let hud = night.0.hud();
        hud.toasts.iter().any(|toast| toast.text == "Not a gap")
    };
    night.walk([Step::Drop, Step::Wait(0.4)]);
    assert!(toasts(&night));
    night.walk([Step::Wait(3.0), Step::LookAtItem(SLABS[1]), Step::Interact]);
    night.walk([Step::Wait(6.0), Step::Drop, Step::Wait(0.4)]);
    assert!(!toasts(&night), "once is enough");
    // While time goes on, at the foot of a pier and over the brink.
    for (stands, looks) in [
        (Vec3::new(-23.0, 0.0, 4.6), Vec3::new(-24.6, 0.5, 4.6)),
        (Vec3::new(-20.4, 0.0, 16.6), Vec3::new(-25.0, 3.0, 22.0)),
    ] {
        let mut night = Night::new(1);
        night.walk([Step::Wait(8.0), Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6))]);
        fetches(&mut night, SLABS[1]);
        night.walk([
            Step::WalkTo(Vec3::new(-13.0, 0.0, 11.0)),
            Step::WalkTo(stands),
            Step::LookAt(looks),
            Step::Throw,
            Step::Wait(6.0),
        ]);
        let at = night.at(SLABS[1]);
        assert!(at.y < 0.2, "it lies flat: {at}");
        assert!((at - plan::MIDDLE).with_y(0.0).length() < 13.0, "{at}");
        night.walk(takes(SLABS[1]));
        assert!(night.0.hud().carrying.is_some(), "it is at {at}");
    }
}

/// Dropped among the stones the steps come to lie before the stair, one beside the other, and the line knows of it.
#[test]
fn no_step_stays_under_the_stair() {
    let mut night = Night::new(1);
    night.walk([Step::Wait(8.0)]);
    for (slab, x) in [(SLABS[1], -19.6), (SLABS[0], -21.0)] {
        fetches(&mut night, slab);
        night.walk([
            Step::WalkTo(Vec3::new(-16.0, 0.0, 12.0)),
            Step::WalkTo(Vec3::new(x, 0.0, 12.0)),
            Step::WalkTo(Vec3::new(x, 0.0, 10.6)),
            Step::LookAt(Vec3::new(x, 0.3, 8.6)),
            Step::Drop,
            Step::Wait(4.0),
        ]);
        let at = night.at(slab);
        assert!(
            at.x > plan::stair(0).0.x + 1.0 && at.y < 0.1,
            "it is at {at}"
        );
        assert!(night.says().starts_with("A step lies ready"));
    }
    let [one, other] = SLABS.map(|slab| night.at(slab));
    assert!(one.distance(other) > 1.4, "{one} and {other}");
    night.walk(takes(SLABS[0]));
    assert!(night.0.hud().carrying.is_some());
}

/// One tap at the rope brings the pole down, and so does one long pull.
#[test]
fn one_tap_at_the_rope_is_enough() {
    let goes = || {
        let mut night = Night::new(0);
        night.walk([
            Step::WalkTo(Vec3::new(-4.4, 0.0, 5.0)),
            Step::WalkTo(Vec3::new(-3.4, 0.0, 6.1)),
            Step::LookAt(plan::KNOT),
        ]);
        night
    };
    let mut night = goes();
    let before = night.done();
    night.walk([Step::Interact, Step::Wait(0.3)]);
    assert_eq!(night.done(), before + 1);
    assert!(night.says().starts_with("It has come down"));
    let mut night = goes();
    night.walk([Step::Hold(1.1), Step::Wait(0.2)]);
    assert_eq!(night.done(), before + 1);
}

/// In the sea the ball comes back from wherever it is thrown, and she gives it back.
#[test]
fn a_ball_that_is_thrown_at_the_whale_comes_back() {
    let whale = plan::arch(0) + Vec3::Y * 3.3;
    for at in [
        whale,
        plan::arch(2) + Vec3::Y * 5.0,
        Vec3::new(-14.0, 20.0, 9.0),
    ] {
        let mut night = Night::new(0);
        let (dry, _) = split(script::first(), "water");
        night.walk(dry);
        night.walk([Step::SwimTo(night.at(BALL) + Vec3::new(1.0, 0.0, -1.0))]);
        night.walk(takes(BALL));
        night.walk([
            Step::SwimTo(plan::MIDDLE + Vec3::new(-6.4, 2.6, -2.4)),
            Step::LookAt(at),
            Step::Throw,
        ]);
        let mut far = 0.0_f32;
        for _ in 0..60 * 14 {
            night.walk([Step::Wait(DT)]);
            let ball = night.at(BALL);
            far = far.max(ball.y);
            assert!(ball.is_finite() && ball.y > 0.1, "{ball}");
        }
        let ball = night.at(BALL);
        assert!((1.2..3.6).contains(&ball.y), "to {at}: it is at {ball}");
        assert!((ball - plan::MIDDLE).with_y(0.0).length() < 9.5, "{ball}");
        assert!(far < 15.0, "it went up to {far}");
    }
}

/// The ball does for the hook what the ring does.
#[test]
fn a_ball_lifts_the_basket_as_well() {
    let hook = plan::hook();
    let mut night = Night::new(0);
    let (dry, _) = split(script::first(), "water");
    night.walk(dry);
    night.walk([Step::SwimTo(night.at(BALL) + Vec3::new(1.0, 0.0, -1.0))]);
    night.walk(takes(BALL));
    let before = night.done();
    night.walk([
        Step::SwimTo(hook - plan::THROUGH[0] * 1.5),
        Step::LookAt(hook),
        Step::Interact,
        Step::Wait(6.5),
    ]);
    assert_eq!(night.done(), before + 1, "{}", night.says());
    assert!(night.0.item_at(RING).is_some(), "the ring is at its post");
    let (_, out) = split(script::first(), "way-out");
    assert!(night.play(out, leaves), "{}", night.says());
}

/// Whoever has floated up and does nothing comes down again, and nobody goes up by stepping back.
#[test]
fn a_swimmer_who_does_nothing_sinks_to_the_setts() {
    let mut night = Night::new(0);
    let (dry, _) = split(script::first(), "water");
    night.walk(dry);
    night.walk([
        Step::Jump,
        Step::Wait(0.3),
        Step::Jump,
        Step::Wait(0.3),
        Step::Jump,
        Step::Wait(0.6),
    ]);
    let up = night.feet().y;
    assert!(up > 0.6, "{up}");
    night.walk([Step::LookAt(night.feet() + Vec3::new(-1.0, 0.0, 0.2))]);
    let high = night.feet().y;
    for _ in 0..90 {
        let back = Input {
            forward: -1.0,
            ..Input::default()
        };
        night.0.step(DT, &back);
    }
    assert!(night.feet().y <= high + 0.01, "{}", night.feet());
    night.walk([Step::Wait(12.0)]);
    assert!(night.feet().y < 0.05, "{}", night.feet());
}
