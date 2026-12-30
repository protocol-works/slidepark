//! The scale over the rim of a wheel: a thin bow with a bar at its end, and an amber bead that goes along it with the
//! take. Whoever turns a wheel looks over it at the picture and sees no more of it than its top, and there it says how
//! much there is to come.

use relic::prelude::*;

use super::super::mats::Works;
use super::super::plan::RIM;
use super::super::take::LONG;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;

/// How far round the hub it is, and how far it goes to either side of the top, in radians.
const ROUND: f32 = RIM + 0.075;
const WIDE: f32 = 0.62;
/// How far behind the rim, clear of its handle.
const BACK: f32 = -0.02;
/// How much of what the hand on the dial springs the bead does.
pub const SPRINGS: f32 = 0.25;

/// Where on it `t` is, clockwise from the top.
pub fn angle(t: f32) -> f32 {
    (t / LONG * 2.0 - 1.0) * WIDE
}

/// Builds the one of the wheel round `hub`. Returns its bead.
pub fn build(works: &mut Works<'_>, hub: Vec3) -> NodeId {
    let m = works.m;
    let at = |t: f32, r: f32| Quat::from_rotation_z(-angle(t)) * Vec3::new(0.0, r, BACK);
    let mut bow = Parts::new();
    let line: Vec<Vec3> = (0..=24)
        .map(|k| hub + at(LONG * k as f32 / 24.0, ROUND))
        .collect();
    bow.bent(&line, 0.0055, 8);
    // Where it starts it is held, and where it ends there is a bar across.
    for (t, half) in [(0.0, 0.012), (LONG, 0.040)] {
        bow.rod(
            hub + at(t, ROUND - half),
            hub + at(t, ROUND + half),
            0.009,
            10,
        );
    }
    // Two arms behind the wheel, from the column.
    for t in [0.0, LONG] {
        let foot = hub + Vec3::new(0.0, 0.06, -0.09);
        bow.rod(foot, hub + at(t, ROUND), 0.006, 8);
    }
    works.trinket(bow, m.brass, "cutting-scale");
    let mut bead = Parts::new();
    bead.egg(
        Vec3::new(0.021, 0.021, 0.014),
        Vec3::new(0.0, ROUND, BACK),
        Quat::IDENTITY,
    );
    let amber = plain(0xff8a1e, 0.2, 0.0).with_emissive(1.6);
    let node = bead.spawn(
        works.scene,
        amber,
        "cutting-bead",
        Pose3::new(hub, Quat::IDENTITY),
    );
    works.loose.push(node);
    node
}

#[cfg(test)]
mod tests {
    use super::super::super::plan::{Bay, HUBS, stand};
    use super::super::super::tower;
    use super::*;
    use crate::player::FOV_Y;

    #[test]
    fn who_turns_a_wheel_sees_the_bead_without_looking_down_and_that_it_is_not_at_its_end() {
        for bay in Bay::ALL {
            let eye = stand(bay) + Vec3::Y * 1.62;
            for t in [0.0, 8.0, LONG] {
                let turn = Quat::from_rotation_z(-angle(t));
                let at = HUBS[bay as usize] + turn * Vec3::new(0.0, ROUND, BACK);
                let low = ((eye.y - at.y) / (eye.z - at.z)).atan();
                assert!(low < FOV_Y * 0.5 - 0.05, "{t}: {low}");
            }
        }
        // Two turns of the right one are far from the bar at the end.
        let two = tower::MOMENTS[0] + 8.0;
        assert!(angle(LONG) - angle(two) > 0.2);
    }
}
