//! What has to hold for the frames however far one goes.

use super::super::frames::{DEEP, HOLE, OUTER, PANES, RIBBONS, Ribbon};
use super::super::{FAR, OPENING};
use super::order::LEANS;
use super::*;

/// Whatever the player walks, there is a frame wherever there was one, and none is missing.
#[test]
fn the_nest_looks_the_same_however_far_one_goes() {
    let spots = |passed: f32| {
        let mut all: Vec<f32> = (0..FRAMES)
            .map(|slot| stands(frame_in(slot, passed), passed))
            .collect();
        all.sort_by(f32::total_cmp);
        all
    };
    let first = spots(0.0);
    for pair in first.windows(2) {
        assert!((pair[1] / pair[0] - GROWS).abs() < 1e-3);
    }
    for passed in [-17.0, 1.0, 64.0, 500.0] {
        for (a, b) in first.iter().zip(spots(passed)) {
            assert!((a / b - 1.0).abs() < 1e-3, "{passed}: {a} and {b}");
        }
    }
    // The smallest is born behind the door, where nobody sees it, and the largest goes well behind the player.
    let hides = OPENING.x * 0.5 * (FAR + BEHIND) / FAR;
    assert!(first[0] * OUTER < hides, "{}", first[0]);
    assert!(first[FRAMES - 1] > 2.0 * (FAR + BEHIND));
}

/// The door is always to be seen through every frame between it and the player, however wild it is.
#[test]
fn no_frame_hides_the_door() {
    for turn in 0..90 {
        for id in 0..10 {
            // What leans has a narrower hole, by what its depth takes from it.
            let (turns, lean) = (turn as f32, LEANS);
            let hole = HOLE * lean.cos() - DEEP * lean.sin();
            assert!(winds(id, turns, 1.0).length() < hole - 0.21);
        }
    }
}

/// The ribbons of a frame go on where those of the next one end, and leave the way to the door free.
#[test]
fn the_ribbons_have_no_gaps() {
    for ribbons in RIBBONS {
        let winds = (ribbons.twist, ribbons.round);
        let pieces: Vec<Mat4> = ribbons.places().collect();
        let mesh = ribbons.mesh(Ribbon::Glass, 2);
        let corner = |id: i64, piece: usize, vertex: usize| {
            let large = stands(id, 0.0);
            let whole = Mat4::from_translation(Vec3::Z * large)
                * Mat4::from_scale(Vec3::splat(large))
                * Mat4::from_rotation_z(wound(id, winds, 7.0));
            (whole * pieces[piece]).transform_point3(mesh.vertices[vertex].pos.into())
        };
        let last = mesh.vertices.len() - 5;
        for id in [-10, 9, 10, 13, 20] {
            for i in 0..5 {
                let gap = corner(id, PANES - 1, last + i).distance(corner(id - 1, 0, i));
                assert!(gap < 1e-3 * stands(id, 0.0), "{id}: {gap}");
            }
        }
        for at in &mesh.vertices {
            assert!(Vec3::from(at.pos).truncate().length() > HOLE);
        }
    }
}

/// It begins with bare hoops, then comes everything, and in the end no gold is left, whichever way one goes.
#[test]
fn it_grows_and_falls_away() {
    assert!((-2..=2).all(|id| has(id) == has::HOOPS | has::WEB));
    assert_eq!((-60..60).fold(0, |all, id| all | has(id)), 0x3ff);
    assert!((3..9).all(|id| has(id) & has::GOLD != 0));
    let of = |id: i64| has(id) & (has::GOLD | has::RIBBONS | has::FINE | has::LIGHT);
    assert!((9..14).all(|id| of(id) == has::RIBBONS));
    assert!((14..DAWNS).all(|id| has(id) == has::LIGHT));
    // Round the door they are back, or nothing of them would be left to fade.
    assert!((DAWNS..40).all(|id| of(id) == has::RIBBONS | has::FINE));
    assert!((0..40).all(|id| has(id) == has(-id)));
}

#[test]
fn no_frame_jumps_while_one_walks() {
    let mut was: Vec<(i64, f32)> = Vec::new();
    for step in 0..400 {
        let passed = step as f32 * 0.02;
        let now: Vec<(i64, f32)> = (0..FRAMES)
            .map(|slot| frame_in(slot, passed))
            .map(|id| (id, stands(id, passed)))
            .collect();
        for (a, b) in was.iter().zip(&now).filter(|(a, b)| a.0 == b.0) {
            assert!((b.1 / a.1 - 1.0).abs() < 0.01);
        }
        was = now;
    }
}

/// Two things that lie side by side on the wheel do so in the morning too.
#[test]
fn no_colour_jumps_in_the_morning() {
    for k in -300..300 {
        let (a, b) = (k as f32 * 0.01, (k + 1) as f32 * 0.01);
        for id in [DAWNS, DAWNS + 2, -30] {
            let [one, other] = [a, b].map(|around| Vec3::from(colour(id, around, None)));
            assert!(one.distance(other) < 0.07, "{id}: {one} and {other}");
            assert!(one.x > 0.5 && one.y > 0.09, "{one}");
        }
    }
    // It gets lighter towards the door.
    assert!((DAWNS..DAWNS + 4).all(|id| bright(id + 1) > bright(id)));
    let light = |id: i64| -> f32 { (0..50).map(|k| colour(id, k as f32 * 0.02, None)[1]).sum() };
    assert!(light(DAWNS + 6) > light(DAWNS) * 1.1);
}
