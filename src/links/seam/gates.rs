//! Where the tube or the door of each building begins and ends, for the rides to be laid to.

use relic::prelude::*;

use crate::zone::{Chute, Door, Gate, Zone};

/// A smooth curve through `points`, `per` points to a span: the curve the zones lay their
/// own tubes along.
fn smooth(points: &[Vec3], per: u32) -> Vec<Vec3> {
    let n = points.len() as isize;
    let at = |i: isize| points[i.clamp(0, n - 1) as usize];
    let mut out = Vec::new();
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                0.5 * ((2.0 * p1)
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(at(n - 1));
    out
}

/// How the ride that leaves `zone` by its way out `exit` joins it, if there is such a way out.
/// A zone says so itself with [`Zone::ways_out`]; until it does, the tube or door it models is
/// described here.
pub(super) fn way_out(name: &str, zone: &Zone, exit: usize) -> Option<Gate> {
    if let Some(gate) = zone.ways_out.get(exit) {
        return Some(gate.clone());
    }
    let exit = zone.exits.get(exit)?;
    let (mouth, ahead) = (exit.mouth, exit.direction);
    let right = ahead.cross(Vec3::Y);
    Some(match name {
        "observatory" => {
            // The stub runs straight out through the wall, then falls away to the right.
            let at = |s: f32, down: f32, across: f32| {
                mouth + ahead * (s - 4.52) - Vec3::Y * down + right * across
            };
            Gate::Chute(Chute::new(vec![
                mouth,
                at(5.4, 0.0, 0.0),
                at(6.5, 0.12, 0.0),
                at(7.7, 0.55, 0.3),
                at(8.8, 1.3, 1.0),
                at(9.6, 2.3, 2.0),
            ]))
        }
        "greenhouse" => Gate::Chute(
            Chute::new(vec![mouth, Vec3::new(mouth.x, mouth.y, -16.5)]).with_radius(0.72),
        ),
        "cinema" | "house" => {
            let run = |s: f32| {
                let d = (s - 2.3_f32).max(0.0);
                mouth + Vec3::new(-s, -0.09 * d * d, -0.07 * d * d)
            };
            Gate::Chute(Chute::new((0..=23).map(|i| run(i as f32 * 0.2)).collect()))
        }
        // The tram: the door in the rear bulkhead of the car, half a metre behind the place
        // the zone gives as the start of the ride.
        "depot" => Gate::Door(Door::new(
            Vec3::new(mouth.x, mouth.y - 1.56, mouth.z + 0.5 + 0.075),
            ahead,
        )),
        _ => Gate::Chute(Chute::new(vec![mouth, mouth + ahead * 1.5])),
    })
}

/// The door by which the tram arrives in `zone`, if it does.
pub(super) fn door_in(name: &str, zone: &Zone) -> Option<Door> {
    zone.door_in.or_else(|| match way_in(name, zone) {
        Gate::Door(door) => Some(door),
        Gate::Chute(_) | Gate::Open(_) => None,
    })
}

/// How the ride that arrives in `zone` joins it; see [`way_out`].
pub(super) fn way_in(name: &str, zone: &Zone) -> Gate {
    if let Some(gate) = &zone.way_in {
        return gate.clone();
    }
    let v = Vec3::new;
    match name {
        "observatory" => {
            // No door is modelled: one is hung on the wall behind the place of arrival.
            let feet = zone.arrival.position;
            let out = Vec3::new(feet.x, 0.0, feet.z).normalize_or(Vec3::X);
            Gate::Door(Door::new(out * 4.9 + Vec3::Y * feet.y, -out))
        }
        "greenhouse" => {
            // Down through the roof and once and a quarter round the tower.
            let (tower, helix, top, pitch, turns) = (Vec2::new(-1.9, 5.7), 1.9, 5.35, 2.5, 1.25);
            let z = tower.y + helix;
            let mut points = vec![v(-9.4, 9.9, z), v(-6.6, 8.25, z), v(-4.5, 6.95, z)];
            points.push(v(-3.05, 5.85, z));
            for i in 0..=20 {
                let theta = turns * std::f32::consts::TAU * (1.0 - i as f32 / 20.0);
                points.push(v(
                    tower.x + helix * theta.cos(),
                    top - pitch * (turns - theta / std::f32::consts::TAU),
                    tower.y + helix * theta.sin(),
                ));
            }
            points.extend([v(0.0, 1.78, 4.5), v(0.0, 1.32, 3.3), v(0.0, 1.06, 2.3)]);
            Gate::Chute(Chute::new(smooth(&points, 4)).with_radius(0.72))
        }
        "cinema" | "house" => {
            let (a, b, c) = (v(8.4, 5.55, -3.7), v(5.3, 4.5, -5.5), v(3.15, 2.1, -7.75));
            let path = (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    a.lerp(b, t).lerp(b.lerp(c, t), t)
                })
                .collect();
            Gate::Chute(Chute::new(path).with_turn(-2.0))
        }
        "depot" => {
            let p = [
                v(-0.6, 6.5, 21.2),
                v(-0.6, 6.4, 17.8),
                v(-0.6, 2.9, 17.6),
                v(-0.6, 1.72, 15.4),
            ];
            let path = (0..=30)
                .map(|i| {
                    let t = i as f32 / 30.0;
                    let s = 1.0 - t;
                    p[0] * s * s * s
                        + p[1] * 3.0 * s * s * t
                        + p[2] * 3.0 * s * t * t
                        + p[3] * t * t * t
                })
                .collect();
            Gate::Chute(Chute::new(path).with_radius(0.74))
        }
        _ => {
            let pose = zone.arrival;
            let ahead = crate::zone::yaw_forward(pose.yaw);
            let lip = pose.position + Vec3::Y * 1.0 - ahead * 1.2;
            Gate::Chute(Chute::new(vec![lip - ahead * 1.5, lip]))
        }
    }
}
