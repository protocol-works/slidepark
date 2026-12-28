//! The last evening off the script: the flowers in every pair of hands, and the end of the picture.

use super::super::state::FLOWER;
use super::super::{lights, premiere};
use super::*;

/// The last evening with the last reel in the booth, and the player in the aisle.
fn applause() -> Evening {
    let mut evening = Evening::new(3);
    evening.play([Step::Wait(7.0)]);
    evening.take(REEL);
    evening.down();
    evening.play([
        Step::Goggles,
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(1.2, 1.5, 9.3)),
        Step::LookAt(TRAY),
        Step::Wait(0.3),
        Step::Interact,
    ]);
    evening.wait(60.0, "they clap", |e| {
        e.says().contains("The stage is yours")
    });
    evening.play([Step::WalkTo(Vec3::new(0.0, 0.0, -4.4))]);
    evening
}

/// The picture waits with its end until the player looks at it.
#[test]
fn the_end_is_not_played_behind_anybody() {
    let mut evening = applause();
    evening.up();
    assert!(!evening.says().contains("bow"), "{}", evening.says());
    evening.play([
        Step::LookAt(Vec3::new(-0.3, 1.1, -5.9)),
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(0.0, 1.5, 0.0)),
        Step::Wait(10.0),
    ]);
    // First the flowers: whatever one looks at, the picture waits.
    assert!(
        evening.says().contains("White flowers"),
        "{}",
        evening.says()
    );
    evening.play([
        Step::LookAt(Vec3::new(0.0, 3.6, -10.2)),
        Step::Wait(30.0),
        Step::LookAt(Vec3::new(0.0, 1.5, 0.0)),
    ]);
    assert!(
        evening.says().contains("White flowers"),
        "{}",
        evening.says()
    );
    evening.wait(70.0, "she gives up", |e| e.says().contains("keep them"));
    evening.play([Step::Wait(9.0)]);
    assert!(evening.says().contains("behind you"), "{}", evening.says());
    evening.play([Step::LookAt(Vec3::new(0.0, 3.6, -10.2))]);
    evening.wait(8.0, "it ends", |e| e.says().contains("The end"));
}

/// The last evening with a bow taken, and the flowers in the hand.
fn flowers() -> Evening {
    let mut evening = applause();
    evening.up();
    evening.play([
        Step::LookAt(Vec3::new(-0.3, 1.1, -5.9)),
        Step::Wait(0.6),
        Step::LookAt(premiere::gloves()),
    ]);
    evening.wait(14.0, "they lie there", |e| {
        e.says().contains("White flowers")
    });
    evening.take(FLOWER);
    assert!(evening.says().contains("front row"), "{}", evening.says());
    evening
}

/// Nobody but the lady they belong to takes the flowers, all the others say so, and the picture waits
/// for as long as the player has them.
#[test]
fn the_flowers_go_back_to_the_lady_in_yellow() {
    let mut evening = flowers();
    evening.play([Step::LookAt(Vec3::new(0.0, 3.6, -10.2)), Step::Wait(20.0)]);
    assert!(
        evening.says().contains("lady in yellow"),
        "{}",
        evening.says()
    );
    evening.down();
    // Looked at in the face that is not there, in the waistcoat, and at the knees.
    for (x, y) in [(-3.5, 1.3), (-2.45, 0.95), (-1.35, 0.65)] {
        evening.play([
            Step::WalkTo(Vec3::new(x, 0.0, -5.0)),
            Step::LookAt(Vec3::new(x, y, -3.4)),
            Step::Wait(0.6),
        ]);
        assert!(evening.reason().contains("Not "), "{}", evening.reason());
        evening.play([Step::Interact, Step::Wait(0.3)]);
        assert!(evening.holds(FLOWER));
    }
    assert!(evening.says().contains("empty seat"), "{}", evening.says());
    evening.play([
        Step::WalkTo(Vec3::new(0.9, 0.0, -5.3)),
        Step::LookAt(premiere::gloves()),
        Step::Interact,
        Step::Wait(1.0),
    ]);
    assert!(!evening.holds(FLOWER));
    assert!(evening.says().contains("has them"), "{}", evening.says());
    assert!(evening.reason().contains("a heart"), "{}", evening.reason());
    evening.wait(6.0, "the picture goes on", |e| {
        e.says().contains("behind you")
    });
    evening.play([Step::LookAt(Vec3::new(0.0, 3.6, -10.2))]);
    evening.wait(8.0, "it ends", |e| e.says().contains("The end"));
}

/// Whoever else gets them passes them on: thrown at them, or put down at their feet.
#[test]
fn whoever_else_gets_the_flowers_passes_them_on() {
    for at in [Vec3::new(-3.0, 1.5, -3.2), Vec3::new(-2.0, 0.1, -4.6)] {
        let mut evening = flowers();
        evening.down();
        evening.play([
            Step::WalkTo(Vec3::new(-2.2, 0.0, -5.2)),
            Step::LookAt(at),
            Step::Wait(0.2),
            Step::Throw,
        ]);
        evening.wait(12.0, "she has them", |e| e.says().contains("has them"));
    }
}

/// On a headset the light of the screen reaches the last row without a lamp, at both heights at which those
/// of the house stay.
#[test]
fn the_light_over_the_applause_is_baked() {
    fn is_baked(evening: &Evening, look: usize) {
        let view = evening.0.view(1.0).expect("a view");
        let mut baked = view.scene.clone();
        let _ = lights::BAKED[look](&mut baked);
        // All but the projector and the lamp that follows somebody.
        let spots = view.scene.spot_lights().iter().zip(baked.spot_lights());
        let spots = spots.map(|(now, then)| (now.position, now.intensity, then.intensity));
        let points = view.scene.point_lights().iter().zip(baked.point_lights());
        let points = points.map(|(now, then)| (now.position, now.intensity, then.intensity));
        let mut burn = 0;
        for (at, now, then) in spots.chain(points).filter(|(.., then)| *then > 0.0) {
            assert!(
                (0.8..1.06).contains(&(now / then)),
                "{look}, {at}: {now}, {then}"
            );
            burn += 1;
        }
        assert_eq!(burn, 10);
    }
    let mut evening = applause();
    evening.play([Step::Wait(5.0)]);
    is_baked(&evening, 4);
    evening.up();
    evening.play([Step::LookAt(Vec3::new(-0.3, 1.1, -5.9)), Step::Wait(0.6)]);
    evening.wait(110.0, "she gives up", |e| e.says().contains("behind you"));
    evening.play([Step::Wait(4.0)]);
    is_baked(&evening, 5);
}
