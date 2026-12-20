//! What belongs to this hall and no other: the bucket, the mats and the whistle.

use super::*;
use crate::interact::runtime::Walker;
use crate::interact::spec::Pose3;

const DT: f32 = 1.0 / 60.0;

#[test]
fn the_bucket_stands_on_its_castors_and_runs_off_when_it_is_pushed() {
    let stage = Stage::new();
    let play = &stage.zone.gameplay;
    let index = (play.items.iter())
        .position(|item| item.name == "mop bucket")
        .expect("there is one");
    let Pose3 { position: home, .. } = play.items[index].home;
    let mut walkers = collision_world(&stage.zone.colliders);
    let mut runtime = ZoneRuntime::new(play, &mut walkers);
    let run = |runtime: &mut ZoneRuntime, seconds: f32, walker: Option<Walker>| {
        for tick in 0..(seconds / DT) as i32 {
            let walker = walker.map(|w| Walker {
                feet: w.feet + w.velocity * (tick as f32 * DT),
                ..w
            });
            runtime.step(DT, play, walker);
        }
        // To look at it, it has to be lifted, and is put back as it was.
        let pose = runtime.pick_up(index).expect("it is still there");
        runtime.release(play, index, pose, Vec3::ZERO, Vec3::ZERO);
        pose.position
    };
    let stood = run(&mut runtime, 1.5, None);
    assert!(stood.distance(home) < 0.03, "left alone it goes to {stood}");
    let pusher = Walker {
        feet: home.with_y(0.0) - Vec3::X * 0.8,
        velocity: Vec3::X * 1.6,
    };
    let pushed = run(&mut runtime, 1.0, Some(pusher));
    assert!(pushed.x > home.x + 0.5, "pushed, it gets to {pushed}");
    let still = run(&mut runtime, 2.0, None);
    assert!((still.y - home.y).abs() < 0.05, "and it stands at {still}");
}

#[test]
fn the_whistle_wakes_the_lamps_over_all_nine_and_lets_them_go() {
    let mut stage = Stage::new();
    let cue = (stage.zone.gameplay.effects.iter())
        .find_map(|effect| match effect.kind {
            EffectKind::Move { node, .. } if effect.trigger == Trigger::Used(3) => Some(node),
            _ => None,
        })
        .expect("the whistle tells the lamps");
    let lamps = |stage: &mut Stage, k: f32, time: f32| -> Vec<f32> {
        if let Some(t) = stage.zone.scene.transform_mut(cue) {
            t.position.x = k;
        }
        if let Some(animate) = &mut stage.zone.animate {
            animate(&mut stage.zone.scene, time);
        }
        let lights = stage.zone.scene.point_lights();
        lights.iter().take(MOUTHS).map(|l| l.intensity).collect()
    };
    let before = lamps(&mut stage, 0.0, 1.0);
    assert!(before.iter().filter(|l| **l < 0.01).count() >= 6);
    let awake = lamps(&mut stage, 0.42, 1.1);
    assert!(awake.iter().all(|l| *l > 1.0), "{awake:?}");
    let after = lamps(&mut stage, 1.0, 1.2);
    assert!(after.iter().filter(|l| **l < 0.01).count() >= 6);
}

/// What is thrown away cannot be what one needs: none of it stands in a way to a mouth.
#[test]
fn nothing_of_it_stands_before_a_mouth() {
    let stage = Stage::new();
    for item in &stage.zone.gameplay.items {
        if matches!(item.name, "mop bucket" | "foam mat") {
            assert!(item.home.position.z > -1.0, "a {} does", item.name);
        }
    }
}
