//! What stands about in the shed and has nothing to hold it: drums, crates, two benches for those who wait, the
//! radio. When the car comes off its rails all of it does, piece by piece, and stays in the air round it.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::math::hash;
use relic::prelude::*;

use super::super::clutter::{DRUMS, Drum};
use super::Kit;
use super::sparing::board;
use super::state::ease;
use crate::interact::kit::Parts;
use crate::shared::Shared;
use crate::zone::Collider;

/// Seconds after the car let go when the first of it comes loose: from then on none of it is in the way.
pub const LOOSE: f32 = 2.6;
/// How far under the floor the benches and crates wait for 1988.
pub const BURIED: f32 = 8.0;

const RADIUS: f32 = 0.29;
const HIGH: f32 = 0.88;
/// How large a crate is.
const CRATE: Vec3 = Vec3::new(0.52, 0.40, 0.40);
/// How long, high and deep a bench is.
const BENCH: Vec3 = Vec3::new(1.55, 0.46, 0.44);

/// The benches: where, and which way whoever sits there looks.
const BENCHES: [(Vec3, f32); 2] = [
    (Vec3::new(-6.32, 0.0, 7.4), -FRAC_PI_2),
    (Vec3::new(6.32, 0.0, 2.75), FRAC_PI_2),
];
/// The crates, by the middle of their underside: a stack by the car, and one by the far end.
const CRATES: [(Vec3, f32); 8] = [
    (Vec3::new(6.25, 0.0, -10.6), 0.08),
    (Vec3::new(6.27, 0.0, -11.3), -0.10),
    (Vec3::new(6.24, 0.40, -10.9), 0.35),
    (Vec3::new(6.30, 0.0, -9.85), 0.20),
    (Vec3::new(-6.25, 0.0, 14.0), -0.06),
    (Vec3::new(-6.20, 0.0, 14.65), 0.12),
    (Vec3::new(-6.24, 0.40, 14.3), -0.30),
    (Vec3::new(-5.70, 0.0, 14.2), 0.40),
];
/// Where drum, crate, bench and radio end up: round the car, and wherever one does not walk into them.
const DRUMS_OVER: [Vec3; DRUMS.len()] = [
    Vec3::new(-5.9, 1.7, -6.2),
    Vec3::new(-5.3, 2.6, -4.3),
    Vec3::new(-4.9, 3.7, -5.6),
    Vec3::new(-5.8, 0.9, -3.2),
    Vec3::new(5.8, 1.1, 6.9),
    Vec3::new(5.4, 2.5, 8.4),
    Vec3::new(4.7, 3.5, 5.0),
    Vec3::new(-4.8, 1.6, -8.4),
    Vec3::new(5.0, 2.2, 10.2),
    Vec3::new(0.9, 3.5, 9.4),
];
const CRATES_OVER: [Vec3; 8] = [
    Vec3::new(5.35, 1.8, -8.6),
    Vec3::new(5.75, 2.9, -12.4),
    Vec3::new(5.25, 3.5, -10.1),
    Vec3::new(5.9, 0.9, -14.0),
    Vec3::new(-5.4, 2.4, 12.6),
    Vec3::new(-5.9, 1.2, 14.9),
    Vec3::new(-4.7, 3.6, 13.6),
    Vec3::new(-2.6, 3.9, 11.0),
];
const BENCHES_OVER: [Vec3; 2] = [Vec3::new(-5.5, 1.9, 7.0), Vec3::new(5.7, 1.5, 0.9)];
const RADIO_OVER: Vec3 = Vec3::new(1.75, 2.75, 1.2);

/// One of them.
#[derive(Clone, Copy, Debug)]
struct Thing {
    /// Its middle and its turn while it stands there.
    home: Vec3,
    turn: Quat,
    over: Vec3,
    own: i32,
}

impl Thing {
    /// Where its middle is `t` seconds after the car let go, and how it is turned.
    fn at(&self, t: f32) -> (Vec3, Quat) {
        let own = |salt: i32| hash(self.own + 1300, salt);
        // One after the other, from the doors down the shed.
        let from = LOOSE + 0.22 * (self.home.z + 20.0) * 0.8 + 4.0 * own(1);
        // Whatever has further to go takes longer.
        let takes = (10.0 + 5.0 * own(2)).max(3.2 * self.home.distance(self.over));
        let up = ease((t - from) / takes);
        let sways = |salt: i32, rate: f32| (t * (rate + 0.12 * own(salt)) + own(salt + 1) * TAU).sin();
        let bob = Vec3::new(0.10 * sways(3, 0.17), 0.09 * sways(5, 0.30), 0.12 * sways(7, 0.14));
        let axis = Vec3::new(own(9) - 0.5, 0.45, own(10) - 0.5).normalize_or(Vec3::Y);
        let tips = Quat::from_axis_angle(axis, up * (0.5 + 1.2 * own(11) + 0.10 * (t - from) * (own(12) - 0.35)));
        // Straight up first, and then over there.
        let mid = self.home.lerp(self.over, up * up);
        (mid.with_y(self.home.y + (self.over.y - self.home.y) * up) + bob * up, tips * self.turn)
    }
}

/// All of it.
pub struct Loose {
    drums: ([NodeId; 2], Vec<Thing>),
    crates: (NodeId, Vec<Thing>),
    benches: ([NodeId; 2], Vec<Thing>),
    radio: ([NodeId; 3], Thing),
    /// When they were last drawn: while nothing moves the shadows of the shed need not be drawn anew.
    drawn: Shared<Option<f32>>,
}

/// What of it is only there in 1988, where one could walk into it.
pub fn solids() -> Vec<(Vec3, Vec3)> {
    let crates = CRATES.iter().map(|(at, _)| (*at, Vec3::new(CRATE.x, CRATE.y, CRATE.x) * 0.5));
    let benches = BENCHES.iter().map(|(at, _)| (*at, Vec3::new(BENCH.z, BENCH.y, BENCH.x) * 0.5));
    crates
        .chain(benches)
        .map(|(at, half)| (at - half.with_y(0.0), at + half.with_y(half.y * 2.0)))
        .collect()
}

/// Something solid far below everything, to be the first of a deck nobody stands on.
fn nothing() -> Collider {
    let at = Vec3::Y * -40.0;
    Collider::aabb(at - Vec3::splat(0.1), at + Vec3::splat(0.1))
}

/// The two floors that are none: the drums, which are there in every year, and what is only there in 1988 and
/// waits under the floor.
pub fn decks(drums: &[Drum]) -> [Vec<Collider>; 2] {
    let down = Vec3::Y * BURIED;
    let stand = drums.iter().map(|drum| drum.solid.clone());
    let wait = solids().into_iter().map(|(a, b)| Collider::aabb(a - down, b - down));
    [
        std::iter::once(nothing()).chain(stand).collect(),
        std::iter::once(nothing()).chain(wait).collect(),
    ]
}

/// Whether nobody at `feet` would be in the way of any of it coming back.
pub fn clear(feet: Option<Vec3>) -> bool {
    let Some(feet) = feet else { return true };
    let far = |(x, z): &(f32, f32)| Vec2::new(x - feet.x, z - feet.z).length() > 0.95;
    let out = |(a, b): &(Vec3, Vec3)| {
        let near = feet.clamp(*a, *b);
        (near - feet).with_y(0.0).length() > 0.45
    };
    DRUMS.iter().all(far) && solids().iter().all(out)
}

impl Loose {
    /// Builds what stands in for today's `drums` then, and the rest; `radio` is the boombox, its face and its lights.
    pub fn new(scene: &mut Scene, kit: &Kit, drums: &[Drum], radio: [NodeId; 3]) -> Self {
        let mut many = |part: Parts, look, things: &[Thing], name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, things.len())
                .with_name(name)
                .with_cast_shadow(true)
                .with_pickable(false)
                .with_reflect_in_mirrors(false);
            scene.add_instanced_mesh(mesh)
        };
        let up = Vec3::Y * (HIGH * 0.5);
        let mut side = Parts::new();
        side.cone(-up, up, RADIUS, RADIUS, 28);
        let mut ends = Parts::new();
        for end in [-1.0_f32, 1.0] {
            // A lid, sunk a little in its rim.
            let at = up * end * 0.96;
            ends.sheet(28, 1, |u, v| {
                let turn = u * TAU * end;
                let r = (RADIUS - 0.006) * (0.004 + 0.996 * v);
                let p = at + Vec3::new(turn.sin() * r, 0.0, turn.cos() * r);
                (p, [p.x, p.z])
            });
        }
        for k in [-1.0_f32, -0.34, 0.34, 1.0] {
            ends.ring(up * k, Vec3::Y, RADIUS, 0.012);
        }
        ends.rod(up * 0.955 + Vec3::X * 0.17, up + Vec3::X * 0.17 + Vec3::Y * 0.004, 0.034, 12);
        let mut own = 0;
        let mut next = || {
            own += 1;
            own
        };
        let stand: Vec<Thing> = (drums.iter().zip(DRUMS_OVER))
            .map(|(drum, over)| Thing {
                home: drum.middle,
                turn: drum.turn,
                over,
                own: next(),
            })
            .collect();
        // Here the lettering stands on its feet the other way up than on a tube of the shed.
        let [across, up] = kit.drum.uv_scale;
        let bodies = many(side, kit.drum.with_uv_scale(across, -up), &stand, "late-drums");
        let lids = many(ends, kit.coats.lids, &stand, "late-drum-lids");
        if let Some(mesh) = scene.instanced_mesh_mut(bodies) {
            // Freshly painted, and not all of them in the same year.
            let coats = [[0.75, 0.95, 1.25], [1.25, 0.72, 0.55], [0.80, 1.10, 0.80], [1.30, 1.05, 0.50]];
            for i in 0..stand.len() {
                mesh.set_color_at(i, coats[i % coats.len()]);
            }
        }
        let mut many = |part: Parts, look, things: &[Thing], name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, things.len())
                .with_name(name)
                .with_cast_shadow(true)
                .with_pickable(false)
                .with_reflect_in_mirrors(false);
            scene.add_instanced_mesh(mesh)
        };
        let stacked: Vec<Thing> = (CRATES.into_iter().zip(CRATES_OVER))
            .map(|((at, yaw), over)| Thing {
                home: at + Vec3::Y * CRATE.y * 0.5,
                turn: Quat::from_rotation_y(yaw),
                over,
                own: next(),
            })
            .collect();
        let crates = many(crate_(), kit.wood, &stacked, "late-crates");
        let seats: Vec<Thing> = (BENCHES.into_iter().zip(BENCHES_OVER))
            .map(|((at, yaw), over)| Thing {
                home: at + Vec3::Y * BENCH.y * 0.5,
                turn: Quat::from_rotation_y(yaw),
                over,
                own: next(),
            })
            .collect();
        let [slats, legs] = bench();
        let benches = [
            many(slats, kit.wood, &seats, "late-benches"),
            many(legs, kit.stuff.paint(0x2f3b38), &seats, "late-bench-legs"),
        ];
        // What lies on a drum is in the shadow of that already, and the benches stand in the shade of the wall.
        for node in [lids, benches[0], benches[1]] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.cast_shadow = false;
            }
        }
        let radio_ = Thing {
            home: super::booth::BOX,
            turn: Quat::from_rotation_y(super::booth::BOX_YAW),
            over: RADIO_OVER,
            own: next(),
        };
        Self {
            drums: ([bodies, lids], stand),
            crates: (crates, stacked),
            benches: (benches, seats),
            radio: (radio, radio_),
            drawn: Shared::new(None),
        }
    }

    /// Its meshes, which are there in 1988.
    pub fn nodes(&self) -> Vec<NodeId> {
        let mut all = self.drums.0.to_vec();
        all.push(self.crates.0);
        all.extend(self.benches.0);
        all
    }

    /// Draws it `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        if self.drawn.replace(Some(t)) == Some(t) {
            return;
        }
        let mut set = |node: NodeId, things: &[Thing]| {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|i, matrix| {
                    if let Some(thing) = things.get(i) {
                        let (at, turn) = thing.at(t);
                        *matrix = Mat4::from_rotation_translation(turn, at);
                    }
                });
            }
        };
        for node in self.drums.0 {
            set(node, &self.drums.1);
        }
        set(self.crates.0, &self.crates.1);
        for node in self.benches.0 {
            set(node, &self.benches.1);
        }
        let (at, turn) = self.radio.1.at(t);
        for node in self.radio.0 {
            super::scene::put(scene, node, at, turn);
        }
    }
}

/// A crate of slats, its middle in the middle.
fn crate_() -> Parts {
    let mut parts = Parts::new();
    let half = CRATE * 0.5;
    let mut slat = |size: Vec3, at: Vec3| {
        board(&mut parts, size, 0.004, at, Quat::IDENTITY);
    };
    for k in 0..4 {
        let y = -half.y + 0.05 + k as f32 * (CRATE.y - 0.10) / 3.0;
        for end in [-1.0_f32, 1.0] {
            slat(Vec3::new(CRATE.x, 0.084, 0.014), Vec3::new(0.0, y, end * (half.z - 0.007)));
            slat(Vec3::new(0.014, 0.084, CRATE.z - 0.03), Vec3::new(end * (half.x - 0.007), y, 0.0));
        }
    }
    for k in 0..4 {
        let z = -half.z + 0.065 + k as f32 * (CRATE.z - 0.13) / 3.0;
        for end in [-1.0_f32, 1.0] {
            slat(Vec3::new(CRATE.x - 0.02, 0.014, 0.088), Vec3::new(0.0, end * (half.y - 0.008), z));
        }
    }
    for (x, z) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = Vec3::new(x * (half.x - 0.032), 0.0, z * (half.z - 0.032));
        slat(Vec3::new(0.034, CRATE.y - 0.02, 0.034), at);
    }
    parts
}

/// A bench as platforms have them: slats on two iron frames. Whoever sits on it looks along `-Z`.
fn bench() -> [Parts; 2] {
    let (mut wood, mut iron) = (Parts::new(), Parts::new());
    let half = BENCH * 0.5;
    for k in 0..5 {
        let z = -half.z + 0.045 + k as f32 * 0.0875;
        board(&mut wood, Vec3::new(BENCH.x, 0.030, 0.070), 0.006, Vec3::new(0.0, half.y - 0.015, z), Quat::IDENTITY);
    }
    // Its back, which leans on nothing.
    for k in 0..3 {
        let at = Vec3::new(0.0, half.y + 0.17 + 0.11 * k as f32, half.z + 0.02 + 0.025 * k as f32);
        board(&mut wood, Vec3::new(BENCH.x, 0.082, 0.022), 0.006, at, Quat::from_rotation_x(0.22));
    }
    for x in [-half.x + 0.16, half.x - 0.16] {
        let on = |y: f32, z: f32| Vec3::new(x, y, z);
        iron.bent(
            &[
                on(-half.y, -half.z + 0.03),
                on(half.y - 0.10, -half.z + 0.07),
                on(half.y - 0.036, -half.z + 0.10),
                on(half.y - 0.036, half.z - 0.08),
                on(half.y + 0.05, half.z + 0.012),
                on(half.y + 0.45, half.z + 0.10),
            ],
            0.014,
            8,
        );
        iron.bent(
            &[
                on(-half.y, half.z + 0.05),
                on(-half.y + 0.16, half.z - 0.03),
                on(half.y - 0.036, half.z - 0.12),
            ],
            0.014,
            8,
        );
        iron.rod(on(-half.y + 0.12, -half.z + 0.04), on(-half.y + 0.12, half.z), 0.009, 8);
    }
    [wood, iron]
}

#[cfg(test)]
mod tests {
    use super::super::super::{HALF_L, HALF_W, TRACKS, TRAM_Z, tram};
    use super::super::state::LIFT;
    use super::*;

    fn things() -> Vec<Thing> {
        let thing = |own: usize, home: Vec3, over: Vec3| Thing {
            home,
            turn: Quat::IDENTITY,
            over,
            own: own as i32,
        };
        (CRATES.iter().zip(CRATES_OVER).map(|((at, _), over)| (*at, over)))
            .chain(BENCHES.iter().zip(BENCHES_OVER).map(|((at, _), over)| (*at, over)))
            .chain(DRUMS_OVER.map(|over| (over.with_y(0.44), over)))
            .chain([(super::super::booth::BOX, RADIO_OVER)])
            .enumerate()
            .map(|(own, (home, over))| thing(own, home, over))
            .collect()
    }

    #[test]
    fn nothing_hangs_where_one_walks_or_in_the_car_or_in_a_wall() {
        for thing in things() {
            for t in [40.0, 90.0, 300.0] {
                let (at, _) = thing.at(t);
                assert!(at.y > 0.5, "{at}");
                assert!(at.x.abs() < HALF_W - 0.5 && at.z.abs() < HALF_L - 1.0, "{at}");
                let aisle = at.x.abs() < 1.6 && at.y < 2.6;
                assert!(!aisle, "{at} is in the way");
                let near = (at - Vec3::new(TRACKS[1], LIFT + 1.6, TRAM_Z)).abs();
                let car = near.x < tram::HALF_WID + 0.55 && near.z < tram::HALF_LEN + 0.4 && near.y < 2.2;
                assert!(!car, "{at} is in the car");
            }
        }
    }

    #[test]
    fn nothing_of_it_is_quick() {
        for thing in things() {
            for tick in 0..2400 {
                let t = tick as f32 / 60.0;
                let moved = thing.at(t).0.distance(thing.at(t + 1.0 / 60.0).0) * 60.0;
                assert!(moved < 0.9, "{moved} m/s at {t}");
            }
        }
    }
}
