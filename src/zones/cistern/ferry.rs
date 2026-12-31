//! A boat that still makes its round: out of the dark with a lantern in it, through the bays
//! beyond the railings, and off into the dark again, with nobody at the oars.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::boat::{self, Boat};
use super::swell::Lie;
use super::{HIGH, PITCH, lantern};
use crate::interact::kit;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

/// Its way over the ceiling, by the middles of the bays: from where the fog hides it to where the
/// fog hides it again.
const WAY: [Vec2; 4] = [
    Vec2::new(0.0, -44.0),
    Vec2::new(0.0, -3.0 * PITCH),
    Vec2::new(2.0 * PITCH, -3.0 * PITCH),
    Vec2::new(2.0 * PITCH, 0.0),
];
/// The last leg's end.
const OFF: Vec2 = Vec2::new(40.5, 0.0);
/// Metres a second, and how far along it is when the player comes.
const PACE: f32 = 0.66;
const FOUND: f32 = 27.0;
/// How wide it takes its turns.
const ROUND: f32 = 0.8;
/// How far its middle is ahead of what keeps to the way: so it turns clear of the brick.
const AHEAD: f32 = 0.2;

/// The boat, its lantern and the light of it.
pub(super) struct Ferry {
    boat: Boat,
    lantern: Vec<NodeId>,
    light: usize,
}

/// Adds it: another of the boats in the hall. It is no part of the baked hall.
pub(super) fn build(scene: &mut Scene, stuff: &Stuff, parts: &[NodeId]) -> Ferry {
    let mut own = Vec::new();
    for node in parts {
        // Nobody can see its rowlocks from the platform.
        let seen = (scene.graph().node(*node))
            .filter(|n| n.name != "rowlocks")
            .map(|n| n.transform.visible);
        let material = (scene.meshes().iter())
            .find(|m| m.node == *node)
            .map(|m| m.material);
        if let (Some(seen), Some(material)) = (seen, material)
            && let Some(twin) = kit::twin(scene, *node, material)
        {
            scene.set_visible(twin, seen);
            own.push(twin);
        }
    }
    let lantern = lantern::lantern(scene, stuff, Pose3::new(Vec3::ZERO, Quat::IDENTITY)).0;
    let light = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffa54f, 3.4, 7.5));
    let mut ferry = Ferry {
        boat: Boat {
            parts: own,
            at: WAY[0],
            yaw: 0.0,
            phase: 5.3,
        },
        lantern: lantern.parts,
        light,
    };
    ferry.row(scene, HIGH, 0.0, false);
    ferry
}

/// Where it is after `along` metres of its way, and the way it is going.
fn on_the_way(along: f32) -> (Vec2, Vec2) {
    let stops = || WAY.into_iter().chain([OFF]);
    let mut left = along;
    let legs = || stops().zip(stops().skip(1));
    let count = WAY.len();
    for (n, (a, b)) in legs().enumerate() {
        let long = a.distance(b);
        if left > long && n + 1 < count {
            left -= long;
            continue;
        }
        let way = (b - a) / long;
        let at = a + way * left.min(long);
        // Into the next leg, or out of the last one, by a quarter circle's worth of turning.
        let turned = |other: Vec2, off: f32| {
            let k = (0.5 - off / (2.0 * ROUND)).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            (way * (1.0 - k) + other * k).normalize_or(way)
        };
        let next = legs().nth(n + 1).map(|(c, d)| (d - c).normalize_or(way));
        let last = n
            .checked_sub(1)
            .and_then(|n| legs().nth(n))
            .map(|(c, d)| (d - c).normalize_or(way));
        let heading = match (next, last) {
            (Some(next), _) if long - left < ROUND => turned(next, long - left),
            (_, Some(last)) if left < ROUND => turned(last, left),
            _ => way,
        };
        return (at, heading);
    }
    (OFF, Vec2::X)
}

impl Ferry {
    /// Where it is at `time`, with the water at `level`. `gone` is far below the hall: in 1988
    /// there was no such boat.
    pub(super) fn row(&mut self, scene: &mut Scene, level: f32, time: f32, gone: bool) {
        let level = if gone { -300.0 } else { level };
        let stops = WAY.into_iter().chain([OFF]);
        let long: f32 = stops
            .clone()
            .zip(stops.skip(1))
            .map(|(a, b)| a.distance(b))
            .sum();
        let (at, way) = on_the_way((FOUND + PACE * time).rem_euclid(long));
        let at = at + way * AHEAD;
        self.boat.at = at;
        // Turned over, its bow is still at `+Z`.
        self.boat.yaw = way.x.atan2(way.y);
        boat::place(scene, &self.boat, level, time, 0.0, Lie::default());
        // The lantern stands in the bow, on what is the floor to it.
        let stand = Vec3::new(
            at.x + way.x * 0.55,
            level - boat::BOARDS - 0.155,
            at.y + way.y * 0.55,
        );
        let turn = Quat::from_rotation_y(self.boat.yaw + FRAC_PI_2)
            * Quat::from_rotation_x(PI + 0.03 * (time * 0.9).sin());
        for node in &self.lantern {
            if let Some(t) = scene.transform_mut(*node) {
                t.position = stand;
                t.rotation = turn;
            }
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.light) {
            light.position = stand - Vec3::Y * 0.3;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It keeps to the open water: between the ribs there is less of it than in the bays.
    #[test]
    fn it_never_runs_into_the_brick() {
        for k in 0..2000 {
            let (at, way) = on_the_way(k as f32 * 0.05);
            assert!((way.length() - 1.0).abs() < 1e-3);
            let at = at + way * AHEAD;
            let side = way.perp();
            // Its waterline: shorter than the boat, whose stem stands clear of the water.
            for (long, wide) in [(1.3, 0.1), (0.7, 0.5), (-0.7, 0.55), (-1.6, 0.3)] {
                for s in [-1.0, 1.0] {
                    let p = at + way * long + side * (wide * s);
                    let off = |v: f32| ((v / PITCH + 0.5).rem_euclid(1.0) - 0.5).abs() * PITCH;
                    assert!(
                        off(p.x) < 1.09 || off(p.y) < 1.09,
                        "in the brick at {p} on the way {way} from {at}"
                    );
                }
            }
        }
    }
}
