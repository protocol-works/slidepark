//! What is said to those who come here for the first time, where they look, and what is not said any more once it is
//! not so.

use relic::prelude::*;

use super::super::lent::gaps;
use super::super::props;
use super::super::stair::STILL;
use super::super::state::{POT, RING, SLABS};
use super::super::third::holder;
use super::super::{plan, script, shut};
use super::naive::{split, takes};
use super::{Night, visit};
use crate::script::Step;

impl Night {
    /// What is read of `at` by whoever looks there: whose words they are, and the words.
    fn reads(&mut self, at: Vec3) -> (&'static str, &'static str) {
        self.walk([Step::LookAt(at), Step::Wait(0.2)]);
        let prompt = self.0.hud().prompt;
        prompt.map_or(("", ""), |prompt| (prompt.object, prompt.reason))
    }

    fn pill(&self, text: &str) -> bool {
        self.0.hud().toasts.iter().any(|toast| toast.text == text)
    }
}

/// The ring pulls at the hook before the eyes of whoever has hung it there, and only then goes up.
#[test]
fn whoever_hangs_the_ring_sees_it_go_up() {
    let hook = plan::hook();
    let mut night = Night::new(0);
    let (dry, _) = split(script::first(), "water");
    night.walk(dry);
    night.walk([Step::SwimTo(
        props::buoy().position + Vec3::new(-0.9, 0.0, 0.9),
    )]);
    night.walk(takes(RING));
    night.walk([
        Step::SwimTo(hook - plan::THROUGH[0] * 2.2),
        Step::LookAt(hook),
        Step::Interact,
        Step::Wait(0.9),
    ]);
    let (eye, looks) = (night.0.player().eye(), night.0.player().look_dir());
    let ring = night.at(RING);
    let beside = (ring - eye).normalize().dot(looks).acos().to_degrees();
    assert!(beside < 30.0, "the ring is {beside} degrees off, at {ring}");
    assert!(night.says().starts_with("Up it goes"), "{}", night.says());
    night.walk([Step::Wait(6.0)]);
    assert!(night.says().contains("open"), "{}", night.says());
}

/// That time stands still is said for as long as it does.
#[test]
fn the_pill_goes_as_soon_as_time_runs_again() {
    let mut night = Night::new(1);
    night.walk([Step::Wait(8.0), Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6))]);
    night.walk(script::stops(None));
    if !night.pill(STILL) {
        night.walk([Step::Goggles, Step::Wait(1.0)]);
        night.walk(script::stops(None));
    }
    assert!(night.pill(STILL));
    night.walk([Step::Goggles, Step::Wait(0.8)]);
    assert!(!night.pill(STILL));
}

/// An empty gap says what is missing, until one has the step in one's hands.
#[test]
fn a_gap_says_that_a_step_is_missing() {
    let mut night = Night::new(1);
    night.walk([Step::Wait(8.0), Step::WalkTo(Vec3::new(-9.0, 0.0, 6.6))]);
    night.walk(script::stops(None));
    night.walk([Step::WalkTo(Vec3::new(-17.0, 0.0, 10.4))]);
    for gap in gaps() {
        let (of, says) = night.reads(gap);
        assert_eq!(of, "gap", "{gap}");
        assert!(says.starts_with("A step is missing here"), "{says}");
    }
    assert!(
        !SLABS
            .iter()
            .any(|slab| night.at(*slab).distance(gaps()[0]) < 1.0)
    );
}

/// The gardener's words are read off the gardener and off nothing beside them, and nobody is told that the holder is
/// empty once the pot hangs in it.
#[test]
fn the_gardener_speaks_for_nobody_else() {
    let mut night = Night::new(2);
    let (up, _) = split(script::again(&visit(2)), "plant");
    night.walk(up);
    let on = |x: f32, y: f32| plan::TOWER + Vec3::new(x, plan::HATCH + y, 0.0);
    let lid = on(0.0, 0.0);
    for at in [holder(0.0), lid] {
        assert_ne!(night.reads(at).0, "gardener", "{at}");
    }
    night.walk(takes(POT));
    for at in [holder(0.0), lid] {
        assert_ne!(night.reads(at).0, "gardener", "{at}");
    }
    night.walk([
        Step::WalkTo(on(1.25, -0.7)),
        Step::WalkTo(on(1.2, 0.2)),
        Step::LookAt(holder(0.0)),
        Step::Interact,
        Step::Wait(4.0),
    ]);
    for k in 0..12 {
        let turn = k as f32 / 12.0 * std::f32::consts::TAU;
        let (_, says) = night.reads(on(2.0 * turn.cos(), 2.0 * turn.sin()) - Vec3::Z * 0.8);
        assert!(!says.contains("empty"), "{turn}: {says}");
    }
    night.walk([Step::WalkTo(on(1.6, -2.0)), Step::Wait(6.0)]);
    assert_eq!(night.says(), "The lid is open");
}

/// On the last night a wrong guess is answered, and points somewhere else.
#[test]
fn what_is_taken_for_a_way_on_answers() {
    let mut night = Night::new(3);
    night.walk([Step::Wait(20.0), Step::WalkTo(Vec3::new(-16.1, 0.0, 7.2))]);
    let [_, _, bowl, iris] = plan::exits().map(|exit| exit.mouth);
    let (of, says) = night.reads(bowl);
    assert!(
        of == "tower" && says.contains("The tram has the bell"),
        "{of}: {says}"
    );
    night.walk([Step::WalkTo(Vec3::new(-14.0, 0.0, 1.4))]);
    let (of, says) = night.reads(iris);
    assert!(of == "clock" && says.contains("behind you"), "{of}: {says}");
    let (lip, ahead) = shut::hinge();
    let lid = lip - Vec3::Y + ahead * 0.1;
    night.walk([Step::WalkTo((lid + ahead * 3.0).with_y(0.0))]);
    let (of, says) = night.reads(lid);
    assert!(of == "lid" && says.contains("the clock"), "{of}: {says}");
}

/// Nobody gets their eyes into the dial, and the hole in it is as wide as it was.
#[test]
fn the_clock_keeps_everybody_off_its_dial() {
    for x in [-1.9, 1.9] {
        let mut night = Night::new(3);
        night.walk([
            Step::Wait(20.0),
            Step::WalkTo(Vec3::new(-14.0, 0.0, 1.4)),
            Step::WalkTo(plan::CLOCK + Vec3::new(0.0, plan::DAIS, 1.5)),
            Step::WalkTo(plan::CLOCK + Vec3::new(x, plan::DAIS, 1.3)),
            Step::LookAt(plan::CLOCK + Vec3::new(x, plan::DAIS + 1.6, -3.0)),
            Step::Stride(1.0),
        ]);
        let off = night.feet().z - plan::CLOCK.z;
        assert!(off > 0.8, "{x}: {off}");
    }
}

/// Whoever walks through the clock on the first night, where it is not, and comes back stands on its steps, looks where
/// they looked, and can walk off.
#[test]
fn nobody_comes_back_into_the_stone_of_the_clock() {
    for off in [
        Vec3::new(-1.6, 0.0, 0.3),
        Vec3::new(0.0, 0.0, 2.6),
        Vec3::new(2.9, 0.0, 1.0),
    ] {
        let mut night = Night::new(3);
        night.walk([
            Step::Wait(20.0),
            Step::Goggles,
            Step::Wait(1.0),
            Step::WalkTo(plan::CLOCK + Vec3::new(0.0, 0.0, 4.6)),
            Step::WalkTo(plan::CLOCK + off),
            Step::LookAt(Vec3::new(-6.0, 1.5, 6.0)),
        ]);
        assert!(night.feet().y < 0.1, "{off}: there is nothing yet");
        let looked = night.0.player().look_dir();
        night.walk([Step::Goggles, Step::Wait(1.0)]);
        let on = night.feet() - plan::CLOCK;
        assert!(
            (on.y - plan::DAIS).abs() < 0.05 && on.z > 0.8,
            "{off}: {on}"
        );
        assert!(night.0.player().look_dir().dot(looked) > 0.999, "{off}");
        night.walk([Step::WalkTo(Vec3::new(-14.0, 0.0, 2.0))]);
        assert!(night.feet().y < 0.1, "{off}: {}", night.feet());
    }
}
