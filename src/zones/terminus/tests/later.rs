//! What the first players tried on the third and on the last visit, and what comes of it now.

use relic::prelude::*;

use super::super::people::{OFFERS, PALMS};
use super::super::state::{BALL, POT};
use super::super::third::holder;
use super::super::{plan, props, script, shelter};
use super::naive::{split, takes};
use super::{DT, Night, visit};
use crate::script::Step;

/// The third visit up to the plant, on the wall.
fn up_the_wall() -> Night {
    let mut night = Night::new(2);
    let (up, _) = split(script::again(&visit(2)), "plant");
    night.walk(up);
    night
}

fn on(x: f32, y: f32) -> Vec3 {
    plan::TOWER + Vec3::new(x, y, 0.0)
}

/// The last visit once everything stands.
fn everybody_is_here() -> Night {
    let mut night = Night::new(3);
    night.walk([Step::Wait(20.0)]);
    night
}

/// With the crosshair on its leaves the plant is taken, from three metres off, and it is hung up from anywhere beside the
/// lid.
#[test]
fn the_plant_goes_by_its_leaves_and_into_the_holder_from_beside_the_lid() {
    let home = props::pot().position;
    for (x, up, leaves) in [
        (-0.5, -2.2, 0.30),
        (-0.9, 0.9, 0.26),
        (1.2, 0.2, 0.30),
        (1.2, -1.0, 0.0),
    ] {
        let mut night = up_the_wall();
        let at = on(x, plan::HATCH + up);
        night.walk([
            Step::WalkTo(at),
            Step::LookAt(home - Vec3::Z * leaves),
            Step::Interact,
            Step::Wait(0.5),
        ]);
        assert!(night.at(POT).distance(home) > 0.3, "from {x}, {up}");
        let before = night.done();
        night.walk([
            Step::WalkTo(on(1.25, plan::HATCH - 0.7)),
            Step::WalkTo(on(1.2, plan::HATCH + up.clamp(-1.0, 0.8))),
            Step::LookAt(holder(0.0)),
            Step::Interact,
            Step::Wait(3.0),
        ]);
        assert_eq!(night.done(), before + 1, "{x}, {up}: {}", night.says());
    }
}

/// Whoever has just come on to the wall stands on it upright, looks up the street, and walks on.
fn stands_on_the_wall(night: &mut Night, from: &str) {
    let (up, look) = (night.0.player().up(), night.0.player().look_dir());
    assert!(up.dot(Vec3::NEG_Z) > 0.999, "from {from}: up is {up}");
    assert!(look.y > 0.9, "from {from}: they look along {look}");
    let at = night.feet().y;
    night.walk([Step::Stride(1.0)]);
    assert!(night.feet().y > at + 1.0, "from {from}: {}", night.feet());
    assert!(night.0.player().up().dot(Vec3::NEG_Z) > 0.999, "{from}");
}

/// The wall takes whoever walks at it, the first time, from every place along its foot and at a slant, and all the way.
#[test]
fn the_wall_takes_everybody_the_first_time() {
    let mut night = Night::new(2);
    night.walk([Step::Wait(9.0)]);
    for k in -5..=5 {
        for slant in [-1.6, 0.0, 1.6] {
            let x = k as f32 * 0.46;
            night.walk([
                Step::WalkTo(plan::TOWER + Vec3::new(x, 0.0, -3.2)),
                Step::Goggles,
                Step::Wait(1.0),
            ]);
            if night.0.player().up().y > 0.5 {
                night.walk([
                    Step::LookAt(plan::TOWER + Vec3::new(x + slant, 1.5, 0.0)),
                    Step::Stride(3.4),
                ]);
            }
            stands_on_the_wall(&mut night, &format!("{x} to {slant}"));
            night.walk([Step::Goggles, Step::Wait(2.0)]);
        }
    }
}

/// So does the key, wherever along the foot somebody stands and whatever they look at, with the ball beside them, too.
#[test]
fn the_key_puts_everybody_on_the_wall_all_the_way() {
    let mut night = Night::new(2);
    night.walk([Step::Wait(9.0)]);
    for x in [-2.4, -1.2, 0.0, 1.2, 2.4] {
        for z in [0.4, 1.2, 2.4, 3.8] {
            for look in [
                Vec3::Z,
                Vec3::new(1.0, 0.0, 1.0),
                Vec3::new(-1.0, 0.4, 0.2),
                Vec3::new(0.7, -0.9, 0.4),
                Vec3::NEG_Z,
            ] {
                let foot = plan::TOWER + Vec3::new(x, 0.0, -z);
                night.walk([Step::WalkTo(foot)]);
                let eye = night.0.player().eye();
                night.walk([Step::LookAt(eye + look), Step::Goggles, Step::Wait(1.2)]);
                stands_on_the_wall(&mut night, &format!("{x}, {z} with {look}"));
                night.walk([Step::Goggles, Step::Wait(2.0)]);
            }
        }
    }
}

/// Down is elsewhere, and one sees it at once: the ball at one's feet rolls to the tower and lies on it.
#[test]
fn a_ball_rolls_to_the_tower_as_soon_as_that_is_down() {
    let mut night = Night::new(2);
    night.walk([Step::Wait(1.5)]);
    let lay = night.at(BALL);
    assert!(lay.distance(plan::arrival().position) < 6.0, "{lay}");
    night.walk([Step::Goggles, Step::Wait(1.0)]);
    let goes = night.at(BALL);
    assert!(goes.z > lay.z + 0.8, "{goes}");
    // It bounces there a few times.
    night.walk([Step::Wait(8.0)]);
    let there = night.at(BALL);
    assert!((there.z - plan::TOWER.z).abs() < 0.6, "{there}");
    assert!((there.x - plan::TOWER.x).abs() < plan::TOWER_HALF);
    // It can be taken from there, and it lies on the setts again when down is down.
    night.walk([Step::Goggles, Step::Wait(2.0)]);
    assert!(night.at(BALL).y < 0.3, "{}", night.at(BALL));
    night.walk(takes(BALL));
    let eye = night.0.player().eye();
    assert!(night.at(BALL).distance(eye) < 1.7, "{}", night.at(BALL));
}

/// The rope of the pole rings the bell from the setts, at its knot and where it hangs lowest, and so does the cord.
#[test]
fn the_thick_rope_rings_the_bell() {
    for (from, at) in [
        (Vec3::new(-3.4, 0.0, 6.4), plan::KNOT),
        (Vec3::new(-3.9, 0.0, 5.2), plan::SLACK),
        (Vec3::new(-2.0, 0.0, 4.6), plan::CORD),
    ] {
        let mut night = everybody_is_here();
        night.walk([
            Step::WalkTo(Vec3::new(-5.4, 0.0, 4.6)),
            Step::WalkTo(from),
            Step::LookAt(at),
            Step::Interact,
            Step::Wait(1.5),
        ]);
        assert_eq!(
            night.says(),
            "One third is open. It still listens for a board and a hand to clap",
            "from {from}"
        );
    }
}

/// The board has a prompt and an outline like everything else, and one hears of the rope only near the rope.
#[test]
fn the_board_is_offered_and_the_rope_only_where_it_is() {
    let mut night = everybody_is_here();
    let offered = |night: &Night| night.0.hud().prompt.map(|p| (p.verb, p.object));
    let board = shelter::BOARD;
    for x in [-0.7, 0.0, 0.7] {
        night.walk([
            Step::WalkTo(Vec3::new(-7.4, 0.0, 3.8)),
            Step::WalkTo(board.with_y(0.0) + Vec3::new(x, 0.0, -1.1)),
            Step::LookAt(board + Vec3::new(x, 0.0, 0.0)),
            Step::Wait(0.3),
        ]);
        assert_eq!(offered(&night), Some(("Turn", "flap board")), "{x}");
    }
    night.walk([Step::Interact, Step::Wait(1.5)]);
    assert!(
        night.says().ends_with("a bell and a hand to clap"),
        "{}",
        night.says()
    );
    // At the middle of the tram from the platform, and into it.
    for (from, at) in [
        (Vec3::new(-3.0, 0.0, 4.2), Vec3::new(0.0, 1.5, 3.0)),
        (Vec3::new(-2.4, 0.0, 3.0), Vec3::new(0.0, 1.5, 3.0)),
        (Vec3::new(-3.4, 0.0, 5.4), Vec3::new(0.0, 1.3, 4.2)),
    ] {
        night.walk([Step::WalkTo(from), Step::LookAt(at), Step::Wait(0.3)]);
        assert_eq!(offered(&night), None, "from {from}");
    }
}

/// Down is down on every visit but the third, with the diamond and without it, wherever one walks at the clock.
#[test]
fn no_floor_is_turned_on_the_other_visits() {
    for lit in [0, 1, 3] {
        let mut night = Night::new(lit);
        night.walk([Step::Wait(20.0)]);
        for beside in [false, true] {
            for x in [-1.6, 0.0, 1.6] {
                night.walk([
                    Step::WalkTo(Vec3::new(-9.8, 0.0, 6.0)),
                    Step::WalkTo(plan::CLOCK + Vec3::new(x, 0.0, 4.2)),
                    Step::LookAt(plan::CLOCK + Vec3::new(x, 2.0, 0.0)),
                    Step::Stride(1.4),
                ]);
                let up = night.0.player().up();
                assert!(up.y > 0.999, "visit {lit}, {beside}, {x}: {up}");
            }
            if lit > 0 {
                night.walk([Step::Goggles, Step::Wait(1.0)]);
            }
        }
    }
}

/// Nobody knocks the ball out of the child's hands. It goes straight into one's own, and back to the child when it is
/// lost.
#[test]
fn the_child_gives_the_ball_and_gets_it_back() {
    let mut night = everybody_is_here();
    let has = night.at(BALL);
    assert!(has.distance(OFFERS + Vec3::Y * 1.05) < 0.45, "{has}");
    // Right through where they stand, and back.
    night.walk([
        Step::WalkTo(OFFERS + Vec3::new(1.6, 0.0, -0.2)),
        Step::LookAt(OFFERS + Vec3::Y * 1.0),
        Step::Stride(2.6),
        Step::WalkTo(OFFERS + Vec3::new(1.6, 0.0, -1.6)),
    ]);
    assert!(night.at(BALL).distance(has) < 0.05, "{}", night.at(BALL));
    night.walk(takes(BALL));
    let eye = night.0.player().eye();
    assert!(night.at(BALL).distance(eye) < 1.7, "{}", night.at(BALL));
    // It falls and rolls.
    night.walk([Step::Drop, Step::Wait(4.0)]);
    assert!(night.at(BALL).y < 0.3, "{}", night.at(BALL));
    night.walk(takes(BALL));
    night.walk([
        Step::WalkTo(Vec3::new(-19.6, 0.0, 9.4)),
        Step::LookAt(Vec3::new(-40.0, 14.0, 7.0)),
        Step::Throw,
    ]);
    for _ in 0..60 * 28 {
        night.walk([Step::Wait(DT)]);
        if night.at(BALL).distance(has) < 0.05 {
            return;
        }
    }
    panic!("it is at {}", night.at(BALL));
}

/// One claps a hand with the other full, too.
#[test]
fn a_hand_is_clapped_with_the_ball_under_one_arm() {
    let mut night = everybody_is_here();
    let before = night.done();
    let palm = PALMS[1];
    night.walk([Step::WalkTo(OFFERS + Vec3::new(1.4, 0.0, -1.2))]);
    night.walk(takes(BALL));
    night.walk([
        Step::WalkTo(palm.with_y(0.0) + Vec3::new(0.5, 0.0, -1.5)),
        Step::LookAt(palm),
        Step::Wait(0.6),
        Step::Interact,
        Step::Wait(1.5),
    ]);
    assert_eq!(night.done(), before + 1, "{}", night.says());
    let eye = night.0.player().eye();
    assert!(
        night.at(BALL).distance(eye) < 1.6,
        "it is still in the hand"
    );
    // And the ball does for the board.
    let board = shelter::BOARD;
    night.walk([
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.4)),
        Step::WalkTo(Vec3::new(-7.4, 0.0, 3.8)),
        Step::LookAt(board + Vec3::Y * 0.3),
        Step::Throw,
        Step::Wait(3.0),
    ]);
    assert_eq!(
        night.says(),
        "It is nearly open. It still listens for a bell"
    );
}
