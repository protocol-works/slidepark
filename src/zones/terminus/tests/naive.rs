//! Terminus played by somebody who does not know how it goes: who takes the wrong thing first, lets go too early
//! and forgets the diamond. Everybody gets on all the same.

use relic::prelude::*;

use super::super::state::{BALL, LENT, POT, RING, SLABS};
use super::super::{plan, props, script, tram};
use super::{Night, visit};
use crate::bake::BakeQuality;
use crate::game::Mode;
use crate::route::Later;
use crate::script::Step;
use crate::world::{LoadOptions, World};
use crate::zones::TERMINUS;

/// Whether the step is part of the stair: then it is no thing of its own any more.
pub(super) fn filled(night: &Night, slab: usize) -> bool {
    let zone = &night.0.world.zone(TERMINUS).expect("loaded").zone;
    let node = zone.gameplay.items[slab].parts[0];
    !zone.scene.graph().world_visible(node)
}

pub(super) fn leaves(night: &Night) -> bool {
    matches!(night.0.mode(), Mode::Enter { .. })
}

impl Night {
    pub(super) fn says(&self) -> &str {
        self.0.hud().objective
    }

    pub(super) fn at(&self, item: usize) -> Vec3 {
        self.0.item_at(item).expect("it is there")
    }
}

/// `all` up to the picture `name`, and from there on.
pub(super) fn split(all: Vec<Step>, name: &str) -> (Vec<Step>, Vec<Step>) {
    let k = (all.iter())
        .position(|step| matches!(step, Step::Shot(shot) if *shot == name))
        .expect("there is such a picture");
    (all[..k].to_vec(), all[k..].to_vec())
}

pub(super) fn takes(item: usize) -> [Step; 4] {
    [
        Step::WalkToItem(item),
        Step::LookAtItem(item),
        Step::Interact,
        Step::Wait(0.5),
    ]
}

/// The ring is taken before there is any water, and left lying about. In the water it is back on its post, and
/// from there it goes as if nobody had touched it.
#[test]
fn a_ring_that_was_put_down_dry_strains_at_its_post() {
    let mut night = Night::new(0);
    let post = props::buoy().position;
    night.walk([Step::WalkTo(Vec3::new(-10.6, 0.0, 3.4))]);
    night.walk(takes(RING));
    night.walk([
        Step::WalkTo(Vec3::new(-13.0, 0.0, 8.0)),
        Step::LookAt(Vec3::new(-15.0, 0.6, 8.0)),
        Step::Drop,
        Step::Wait(2.0),
    ]);
    assert!(night.at(RING).distance(post) > 3.0);
    let (dry, wet) = split(script::first(), "beside");
    night.walk(dry);
    let at = night.at(RING);
    assert!(at.distance(post) < 0.9, "it is at {at}");
    assert!(
        night.play(wet, leaves),
        "{}: {}",
        night.feet(),
        night.says()
    );
}

/// Somebody hangs up everything there is, dry and in the wrong place, tries to get into every other slide, and still
/// swims out by the right one.
#[test]
fn whoever_tries_everything_on_the_first_night_gets_out() {
    let mut night = Night::new(0);
    let hook = plan::hook();
    let under = hook.with_y(0.0) - plan::THROUGH[0] * 1.1;
    let middle = plan::exits()[1].mouth;
    night.walk([Step::Wait(1.0)]);
    night.walk(takes(BALL));
    night.walk([
        Step::WalkTo(under),
        Step::LookAt(hook),
        Step::Interact,
        Step::Wait(0.3),
        Step::Drop,
        Step::Wait(0.5),
        Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6)),
    ]);
    night.walk(takes(SLABS[0]));
    night.walk([
        Step::WalkTo(Vec3::new(-16.5, 0.0, 8.0)),
        Step::LookAt(middle),
        Step::Interact,
        Step::Drop,
        Step::Wait(0.5),
        // Up the slide everybody comes out of, whose lid is shut.
        Step::WalkTo(plan::arrival().position),
        Step::LookAt(plan::arrival().position + Vec3::new(-2.0, 1.2, -4.0)),
        Step::Stride(1.5),
    ]);
    assert!(night.feet().distance(plan::arrival().position) < 1.6);
    let (dry, wet) = split(script::first(), "beside");
    night.walk(dry);
    assert_eq!(night.says(), "That is rather high up for a slide");
    // The middle one is shut, however one swims at it.
    let out = -plan::THROUGH[1];
    night.walk([
        Step::SwimTo(middle + out * 3.0),
        Step::LookAt(middle),
        Step::Stride(4.0),
    ]);
    let eye = night.0.player().eye();
    assert!((eye - middle).dot(out) > 0.35, "the eye is at {eye}");
    assert!(matches!(night.0.mode(), Mode::Walk { .. }));
    // Close to the basket one sees what that is.
    let mouth = plan::exits()[0].mouth;
    night.walk([
        Step::SwimTo(mouth - plan::THROUGH[0] * 2.8),
        Step::LookAt(mouth),
        Step::Wait(0.2),
    ]);
    assert!(night.says().starts_with("A basket"), "{}", night.says());
    // Off with the diamond in the middle of the sea, and on again.
    night.walk([Step::Goggles, Step::Wait(2.0)]);
    assert!(night.says().starts_with("A basket"), "{}", night.says());
    night.walk([Step::Goggles, Step::Wait(1.0)]);
    assert!(
        night.play(wet, leaves),
        "{}: {}",
        night.feet(),
        night.says()
    );
}

/// A wet ring that is let go of near the hook is caught by it on its way up.
#[test]
fn the_hook_catches_a_ring_that_is_let_go_of_below_it() {
    let mut night = Night::new(0);
    let (dry, _) = split(script::first(), "beside");
    night.walk(dry);
    let before = night.done();
    night.walk([Step::SwimTo(Vec3::new(-10.6, 1.8, 3.4))]);
    night.walk(takes(RING));
    let hook = plan::hook();
    let below = hook - Vec3::Y * 0.7;
    night.walk([
        Step::SwimTo(below - plan::THROUGH[0] * 1.4),
        Step::LookAt(below),
        Step::Drop,
        Step::Wait(6.0),
    ]);
    assert_eq!(night.done(), before + 1, "{}", night.says());
    assert_eq!(night.says(), "The whale's slide is open");
}

/// Whatever was done with the stone steps on the first night, on the second they are where they belong.
#[test]
fn a_step_that_was_carried_off_the_night_before_mends_the_stair() {
    let mut night = Night::new(0);
    night.walk([Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6))]);
    night.walk(takes(SLABS[0]));
    night.walk([
        Step::WalkTo(Vec3::new(-13.0, 0.0, 14.0)),
        Step::LookAt(Vec3::new(-13.0, 0.4, 17.0)),
        Step::Drop,
        Step::Wait(1.0),
    ]);
    let home = props::lent()[0].position;
    assert!(night.at(SLABS[0]).distance(home) > 5.0);
    let mut night = Night(night.0.at_later(Later::Late(1)));
    night.walk([Step::Wait(1.0)]);
    let at = night.at(SLABS[0]);
    assert!(at.distance(home) < 0.05, "it is at {at}");
    assert!(
        night.play(script::again(&visit(1)), leaves),
        "{}",
        night.says()
    );
}

/// A step that was fetched while time ran hangs in its gap all the same, and one can stand on it.
#[test]
fn a_step_hangs_in_its_gap_however_it_was_fetched() {
    let mut night = Night::new(1);
    night.walk([
        Step::Wait(8.0),
        Step::WalkTo(Vec3::new(-9.0, 0.0, 6.8)),
        Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6)),
    ]);
    night.walk(takes(SLABS[0]));
    night.walk([Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6))]);
    night.walk(script::stops(None));
    assert_eq!(night.says(), "It is a stair now, but for two steps");
    night.walk(script::hangs(0));
    let (top, _) = plan::stair(LENT[0]);
    assert!(filled(&night, SLABS[0]));
    assert_eq!(night.says(), "It is a stair now, but for one step");
    night.walk([Step::WalkTo(top), Step::Wait(0.5)]);
    assert!((night.feet().y - top.y).abs() < 0.05, "{}", night.feet());
    // With one gap left it is no way yet, and nobody jumps over that.
    night.walk([
        Step::LookAt(plan::exits()[1].mouth),
        Step::Jump,
        Step::Stride(1.5),
    ]);
    assert!(!leaves(&night) && night.feet().y < top.y + 0.1);
}

/// Whoever puts the diamond on at any moment hears and reads by how much it was missed, and has more time for it
/// after the second time.
#[test]
fn a_stair_that_was_missed_twice_waits_a_little() {
    let mut night = Night::new(1);
    night.walk([Step::Wait(8.0)]);
    let mut lines = Vec::new();
    // Every other second, and a little more.
    for _ in 0..8 {
        night.walk([Step::Goggles, Step::Wait(1.7)]);
        lines.push(night.says().to_owned());
        night.walk([Step::Goggles, Step::Wait(2.3)]);
    }
    let missed = |line: &String| line.starts_with("It was ") || line.starts_with("Time stands");
    assert!(lines.iter().any(missed), "{lines:?}");
    assert!(
        lines.iter().any(|line| line.starts_with("It is a stair")),
        "{lines:?}"
    );
    assert!(
        night.play(script::again(&visit(1)), leaves),
        "{}",
        night.says()
    );
}

/// Nobody is carried up to the second mouth by standing on a step when it leaps.
#[test]
fn the_stair_takes_nobody_up() {
    for k in [0, 2, 5, 6, 7] {
        let mut night = Night::new(1);
        let foot = plan::stair(k).0.with_y(0.0);
        night.walk([
            Step::Wait(8.0),
            Step::WalkTo(Vec3::new(-15.0, 0.0, 11.2)),
            Step::WalkTo(foot + Vec3::Z * 1.6),
        ]);
        for _ in 0..4 {
            night.walk([Step::WalkTo(foot), Step::Wait(2.6), Step::Jump]);
            night.walk([Step::LookAt(plan::exits()[1].mouth), Step::Stride(0.8)]);
            assert!(!leaves(&night), "step {k}");
            assert!(night.feet().y < 2.6, "step {k}: {}", night.feet());
        }
    }
}

/// Whoever has climbed the stair gets into the second mouth: there is no place to stand before it that is not in it
/// already, so whether the diamond is on by then makes no difference.
#[test]
fn whoever_stands_before_the_second_mouth_gets_in() {
    let (landing, size) = plan::stair(8);
    let mouth = plan::exits()[1];
    for x in [-0.5, 0.0, 0.5] {
        for z in [-0.4, 0.0, 0.4] {
            let feet = landing + Vec3::new(size.x * x, 0.01, size.z * z);
            assert!(mouth.triggered_by(feet), "{feet}");
        }
    }
    let mut night = Night::new(1);
    let (climbs, _) = split(script::again(&visit(1)), "way-out");
    night.walk(climbs);
    night.walk([5, 6, 7].map(|k| Step::WalkTo(plan::stair(k).0)));
    assert!(!leaves(&night));
    let goes = vec![Step::WalkTo(landing + Vec3::X * 0.4)];
    assert!(night.play(goes, leaves), "{}", night.feet());
}

/// Whoever swims in under the lifted basket is in the slide, high or low, from ahead or from beside, and after the
/// diamond has been off for a while as well. While the basket is shut nobody gets in from anywhere.
#[test]
fn whoever_swims_in_under_the_basket_gets_in() {
    let mouth = plan::exits()[0].mouth;
    let ahead = plan::THROUGH[0];
    let across = ahead.cross(Vec3::Y);
    let ways = [
        (0.0, 0.0),
        (0.0, 0.7),
        (0.0, -0.7),
        (0.6, 0.0),
        (-0.6, 0.0),
        (2.0, -1.5),
    ];
    let goes = |(aside, up): (f32, f32)| {
        let from = across * aside + Vec3::Y * up;
        vec![
            Step::SwimTo(mouth - ahead * 3.0 + from),
            Step::LookAt(mouth + from.clamp_length_max(0.7)),
            Step::Stride(5.0),
        ]
    };
    let eye = |night: &Night| night.0.player().eye();
    let mut shut = Night::new(0);
    shut.walk(split(script::first(), "water").0);
    for way in ways {
        let through = shut.play(goes(way), leaves);
        assert!(!through, "{way:?} through the basket: {}", eye(&shut));
    }
    for (n, way) in ways.into_iter().enumerate() {
        let mut night = Night::new(0);
        night.walk(split(script::first(), "way-out").0);
        if n == 0 {
            night.walk([
                Step::Goggles,
                Step::Wait(3.0),
                Step::Goggles,
                Step::Wait(1.0),
            ]);
        }
        assert!(night.play(goes(way), leaves), "{way:?}: {}", eye(&night));
    }
}

/// The diamond comes off half way up the tower, with the plant in one's hands, and one lets go of it: the plant is
/// back on its lid, and it can be hung up after all.
#[test]
fn a_plant_that_is_dropped_goes_back_to_its_lid() {
    let mut night = Night::new(2);
    let home = props::pot().position;
    let (up, _) = split(script::again(&visit(2)), "holder");
    night.walk(up);
    assert!(night.at(POT).distance(home) > 0.3, "it is in the hand");
    night.walk([Step::Goggles, Step::Wait(0.2), Step::Drop, Step::Wait(3.0)]);
    assert!(night.feet().y < 0.2);
    assert!(night.at(POT).distance(home) < 0.05, "{}", night.at(POT));
    let (_, again) = split(script::again(&visit(2)), "foot-of-the-tower");
    let mut steps = vec![Step::WalkTo(plan::TOWER - Vec3::Z * 3.0)];
    steps.extend(again);
    assert!(night.play(steps, leaves), "{}", night.says());
}

/// Nobody gets into the clock before it is open. It hears an empty hand at the flap board, too, and any order will do.
#[test]
fn the_clock_lets_nobody_through_before_it_has_heard_enough() {
    let mut night = Night::new(3);
    let trigger = plan::exits()[3].trigger_center;
    let dais = plan::CLOCK + Vec3::Z * 1.6;
    // Straight at it as soon as it is there.
    night.walk([
        Step::Wait(20.0),
        Step::WalkTo(dais + Vec3::Z * 2.0),
        Step::WalkTo(dais),
        Step::LookAt(trigger + Vec3::Y),
        Step::Stride(2.0),
    ]);
    assert!(matches!(night.0.mode(), Mode::Walk { .. }));
    assert!(night.says().contains("shut"), "{}", night.says());
    let board = super::super::shelter::BOARD;
    night.walk([
        Step::WalkTo(Vec3::new(-7.4, 0.0, 3.8)),
        Step::WalkTo(board.with_y(0.0) - Vec3::Z * 2.0),
        Step::LookAt(board),
        Step::Interact,
        Step::Wait(1.0),
    ]);
    assert_eq!(
        night.says(),
        "One third is open. It still listens for a bell and a hand to clap"
    );
    let palm = super::super::people::PALMS[1];
    night.walk([
        Step::WalkTo(palm.with_y(0.0) + Vec3::new(0.5, 0.0, -1.3)),
        Step::LookAt(palm),
        Step::Wait(0.6),
        Step::Interact,
        Step::Wait(2.0),
    ]);
    assert_eq!(
        night.says(),
        "It is nearly open. It still listens for a bell"
    );
    let goes = vec![
        Step::WalkTo(Vec3::new(-3.2, 0.0, 3.4)),
        Step::WalkTo(Vec3::new(-2.0, 0.0, 4.6)),
        Step::LookAt(plan::CORD),
        Step::Interact,
        Step::Wait(4.0),
        Step::WalkTo(dais + Vec3::Z * 2.0),
        Step::WalkTo(dais),
        Step::WalkTo(trigger),
    ];
    assert!(night.play(goes, leaves), "{}", night.says());
}

/// Whoever plays all four visits in one go finds the hand held up on the third and on the last, and the clock has not
/// heard it before it is clapped.
#[test]
fn a_hand_is_not_clapped_before_its_night() {
    let claps = |night: &mut Night, n: usize, off: Vec3| {
        let palm = super::super::people::PALMS[n];
        let before = night.done();
        night.walk([
            Step::WalkTo(palm.with_y(0.0) + off),
            Step::LookAt(palm),
            Step::Wait(1.0),
            Step::Interact,
            Step::Wait(2.0),
        ]);
        assert_eq!(night.done(), before + 1, "hand {n}: {}", night.says());
    };
    let mut night = Night::new(0);
    night.walk([Step::Wait(1.0)]);
    let mut night = Night(night.0.at_later(Later::Late(1)));
    night.walk([Step::Wait(1.0)]);
    let mut night = Night(night.0.at_later(Later::Late(2)));
    night.walk([Step::Wait(12.0)]);
    claps(&mut night, 0, Vec3::new(0.0, 0.0, -1.3));
    let mut night = Night(night.0.at_later(Later::Late(3)));
    night.walk([Step::Wait(20.0)]);
    assert!(night.says().ends_with("a bell, a board and a hand to clap"));
    claps(&mut night, 1, Vec3::new(0.5, 0.0, -1.3));
    assert_eq!(
        night.says(),
        "One third is open. It still listens for a bell and a board"
    );
}

/// Nothing stays on a roof, where nobody gets to. The ball rolls off by itself, and the ring does not.
#[test]
fn what_lands_on_the_roof_of_the_tram_comes_back() {
    let mut night = Night::new(0);
    let (low, high) = tram::roof();
    let on = |at: Vec3| at.cmpgt(low).all() && at.cmplt(high).all();
    let post = props::buoy().position;
    let mut lay = 0;
    for (z, up) in [(1.0, 5.9), (0.6, 6.6), (-1.6, 5.6)] {
        night.walk([Step::WalkTo(Vec3::new(-10.6, 0.0, 3.4))]);
        night.walk(takes(RING));
        night.walk([
            // From close by, and steeply: nobody throws any further.
            Step::WalkTo(Vec3::new(-3.0, 0.0, z)),
            Step::LookAt(Vec3::new(0.0, up, z)),
            Step::Throw,
        ]);
        let mut still = 0;
        for _ in 0..60 * 14 {
            let was = night.at(RING);
            night.walk([Step::Wait(1.0 / 60.0)]);
            still += usize::from(on(night.at(RING)) && night.at(RING).distance(was) < 1e-3);
        }
        if still > 0 {
            lay += 1;
            let at = night.at(RING);
            assert!(at.distance(post) < 0.9, "it is at {at}");
        }
    }
    assert!(lay > 0, "none of them ever lay up there");
}

/// What shuts the second mouth, and the basket over the first, are still there once the rides are joined to them.
#[test]
fn the_rides_leave_what_shuts_the_mouths() {
    let park = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    })
    .expect("the park builds");
    let scene = &park.zone(TERMINUS).expect("loaded").zone.scene;
    for name in [
        "terminus-cap-tin",
        "terminus-cap-film",
        "terminus-cap-strip",
        "terminus-cap-nails",
        "terminus-basket",
        "terminus-chain",
        "terminus-cap",
    ] {
        let there = (scene.meshes().iter())
            .filter_map(|mesh| scene.graph().node(mesh.node))
            .any(|node| node.name == name);
        assert!(there, "{name} is gone");
    }
}
