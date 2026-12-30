//! That floors take along who stands on them, and come back without taking anybody into them.

use super::*;

#[test]
fn a_floor_that_moves_takes_along_who_stands_on_it() {
    let (gameplay, mut walkers, told) = stage();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let mut acts = Acts::default();
    acts.decks[0] = Vec3::new(0.0, 0.3, 0.1);
    told.borrow_mut().acts = Some(acts);
    rt.roll(DT, &gameplay, None, 0, Story::default());
    let on = Vec3::new(10.0, 0.5, 0.0);
    assert_eq!(
        rt.carry_walker(&gameplay, &mut walkers, on),
        Vec3::new(0.0, 0.3, 0.1)
    );
    let beside = rt.carry_walker(&gameplay, &mut walkers, Vec3::new(3.0, 0.0, 0.0));
    assert_eq!(beside, Vec3::ZERO);
}

#[test]
fn a_floor_that_comes_back_waits_only_for_whoever_is_in_it() {
    // One that hangs askew, a round one, and somebody at each corner of the upright box round them, which is not in it.
    let askew = Collider::cuboid_yaw(Vec3::Y * 0.3, Vec3::new(2.0, 0.1, 0.6), 0.8);
    let round = Collider::cylinder(Vec3::Y * 0.25, 1.0, 0.1);
    for (solid, corner) in [
        (askew, Vec3::new(0.8, 0.0, 0.8)),
        (round, Vec3::new(0.98, 0.0, 0.98)),
    ] {
        let (mut gameplay, mut walkers, told) = stage();
        if let Some(set) = &mut gameplay.film {
            set.decks = vec![Deck {
                solids: vec![solid],
            }];
        }
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        let mut bears = |gone: bool, feet: Vec3| {
            let mut acts = Acts::default();
            acts.deck(0, gone);
            told.borrow_mut().acts = Some(acts);
            rt.roll(DT, &gameplay, None, 0, Story::default());
            rt.carry_walker(&gameplay, &mut walkers, feet);
            let hit = walkers.sweep_sphere(Vec3::Y * 2.0, 0.1, Vec3::NEG_Y, 3.0, None);
            hit.is_some_and(|hit| hit.point.y > 0.2)
        };
        assert!(bears(false, Vec3::ZERO));
        // Nobody is taken into it.
        assert!(!bears(true, Vec3::ZERO) && !bears(false, Vec3::ZERO));
        assert!(bears(false, corner), "{corner}");
        assert!(!bears(true, corner) && bears(false, corner), "{corner}");
    }
}
