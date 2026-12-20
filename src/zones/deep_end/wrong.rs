//! What is wrong with the baths: a pool that stays on a wall, and things that stand half in the
//! tiling as if it were water, with the rings they made still in it.

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet, sweep};
use super::pools::edge_section;
use super::{Baths, HALL_H, HALL_X, HALL_Z, WATER_Y};
use crate::interact::kit::{Parts, plain};
use crate::zone::Collider;

/// A pool in a wall, in the wall's own `u` and `v`.
#[derive(Clone, Copy)]
pub(super) struct Upright {
    pub(super) u: (f32, f32),
    pub(super) v: (f32, f32),
}

/// The one in the hall's left wall, and how far its floor is behind the tiles.
pub(super) const UPRIGHT: Upright = Upright {
    u: (0.9, 3.9),
    v: (0.9, 2.7),
};
pub(super) const DEEP: f32 = 1.05;
/// Where the lane crosses it.
pub(super) const LANE_U: (f32, f32) = (2.4, 2.5);

/// A patch of tiling with rings in it: its place on the wall, and what made them.
#[derive(Clone, Copy)]
pub(super) struct Rings {
    pub(super) u: (f32, f32),
    pub(super) v: (f32, f32),
    /// Centre, half extents and corner radius of what stands in it.
    pub(super) centre: (f32, f32),
    half: (f32, f32),
    round: f32,
}

/// The lounger in the hall's right wall.
pub(super) const LOUNGER: Rings = Rings {
    u: (0.15, 1.95),
    v: (0.0, 1.2),
    centre: (1.05, 0.3),
    half: (0.3, 0.05),
    round: 0.05,
};
/// The diving board in the far wall.
pub(super) const BOARD: Rings = Rings {
    u: (1.8, 3.6),
    v: (1.35, 3.15),
    centre: (2.7, 2.25),
    half: (0.25, 0.03),
    round: 0.03,
};
/// The ladder in the hall's left ceiling: `u` is `x`, `v` is `z`.
pub(super) const LADDER: Rings = Rings {
    u: (-5.9, -4.1),
    v: (-11.4, -9.6),
    centre: (-5.0, -10.5),
    half: (0.25, 0.02),
    round: 0.02,
};
/// The boat in the left wall of the plunge room.
pub(super) const BOAT: Rings = Rings {
    u: (14.85, 17.55),
    v: (0.15, 2.25),
    centre: (16.2, 1.12),
    half: (0.5, 0.28),
    round: 0.26,
};
/// The swan in the floor of the hall's left side: `u` is `x`, `v` is `-z`.
pub(super) const SWAN: Rings = Rings {
    u: (-5.97, -3.9),
    v: (5.2, 8.2),
    centre: (-4.95, 6.7),
    half: (0.54, 0.95),
    round: 0.5,
};

impl Upright {
    pub(super) fn hole(&self) -> Hole {
        Hole::rect(
            (self.u.0 - 0.3, self.u.1 + 0.3),
            (self.v.0 - 0.3, self.v.1 + 0.3),
        )
    }

    pub(super) fn frame() -> Frame {
        Frame::wall_x(-HALL_X, 1.0)
    }

    /// Middle of its surface.
    pub(super) fn middle(&self) -> Vec3 {
        Self::frame().at(
            (self.u.0 + self.u.1) * 0.5,
            (self.v.0 + self.v.1) * 0.5,
            WATER_Y,
        )
    }
}

impl Rings {
    pub(super) fn hole(&self) -> Hole {
        Hole::rect(self.u, self.v)
    }

    /// Distance from what stands in the tiles.
    fn away(&self, u: f32, v: f32) -> f32 {
        let (dx, dy) = (
            (u - self.centre.0).abs() - self.half.0 + self.round,
            (v - self.centre.1).abs() - self.half.1 + self.round,
        );
        Vec2::new(dx.max(0.0), dy.max(0.0)).length() + dx.max(dy).min(0.0) - self.round
    }

    /// How far the tiles stand out here.
    fn height(&self, u: f32, v: f32) -> f32 {
        let d = self.away(u, v).max(0.0);
        let rim = (u - self.u.0).min(self.u.1 - u);
        let sides = if self.v.0 <= 0.0 {
            self.v.1 - v
        } else {
            (v - self.v.0).min(self.v.1 - v)
        };
        let window = (rim.min(sides) / 0.3).clamp(0.0, 1.0);
        let window = window * window * (3.0 - 2.0 * window);
        let ring = 0.019 * (-d / 0.42).exp() * (d * 38.0).cos();
        // The tiles climb a little where they touch it.
        (ring + 0.016 * (-d / 0.03).exp()) * window
    }

    /// Tiles the patch on `frame`.
    pub(super) fn add_to(&self, sheet: &mut Sheet, frame: &Frame) {
        let step = 0.03;
        let (nu, nv) = (
            ((self.u.1 - self.u.0) / step).round() as u32,
            ((self.v.1 - self.v.0) / step).round() as u32,
        );
        sheet.grid(nu, nv, |i, j| {
            let u = self.u.0 + (self.u.1 - self.u.0) * i as f32 / nu as f32;
            let v = self.v.0 + (self.v.1 - self.v.0) * j as f32 / nv as f32;
            let e = 0.006;
            let du = (self.height(u + e, v) - self.height(u - e, v)) / (2.0 * e);
            let dv = (self.height(u, v + e) - self.height(u, v - e)) / (2.0 * e);
            let n = (frame.n - frame.u * du - frame.v * dv).normalize_or(frame.n);
            (
                frame.at(u, v, self.height(u, v)),
                n,
                frame.uv(frame.at(u, v, 0.0)),
            )
        });
    }
}

/// The pool in the wall: its rim, its basin and the lane across it.
pub(super) fn upright(pool: &mut Sheet, lane: &mut Sheet, trim: &mut Sheet) {
    let f = Upright::frame();
    let (u, v) = (UPRIGHT.u, UPRIGHT.v);
    let path = [(u.0, v.1), (u.1, v.1), (u.1, v.0), (u.0, v.0)].map(|(u, v)| f.at(u, v, 0.0));
    sweep(trim, &path, true, f.n, &edge_section());
    let deep = (-DEEP, -0.3);
    let mut side = |at: Vec3, n: Vec3, run: (f32, f32), holes: &[Hole]| {
        let frame = Frame {
            o: at,
            u: f.n.cross(n),
            v: f.n,
            n,
        };
        // `run` is in the wall's own terms; measure it along this side.
        let along = |t: f32| {
            let p = if n.dot(f.u).abs() > 0.5 {
                f.v * t
            } else {
                f.u * t
            };
            (p - at).dot(frame.u)
        };
        let (a, b) = (along(run.0), along(run.1));
        Panel {
            frame,
            u: (a.min(b), a.max(b)),
            v: deep,
            holes,
            vault: None,
        }
        .add_to(pool);
        for hole in holes {
            let Hole::Door { u, .. } = *hole else {
                continue;
            };
            Panel {
                frame,
                u,
                v: deep,
                holes: &[],
                vault: None,
            }
            .add_to(lane);
        }
    };
    side(f.at(u.0, 0.0, 0.0), f.u, v, &[]);
    side(f.at(u.1, 0.0, 0.0), -f.u, v, &[]);
    side(
        f.at(0.0, v.0, 0.0),
        f.v,
        u,
        &[Hole::rect((-LANE_U.1, -LANE_U.0), (-2.0, 0.0))],
    );
    side(
        f.at(0.0, v.1, 0.0),
        -f.v,
        u,
        &[Hole::rect(LANE_U, (-2.0, 0.0))],
    );
    let back = f.out(-DEEP);
    let line = [Hole::rect(LANE_U, v)];
    Panel {
        frame: back,
        u,
        v,
        holes: &line,
        vault: None,
    }
    .add_to(pool);
    Panel {
        frame: back,
        u: LANE_U,
        v,
        holes: &[],
        vault: None,
    }
    .add_to(lane);
}

/// The grout round the rim of the pool in the wall: a bead over the joint, where rim and tiles meet
/// edge to edge at an angle that shows the dark between them. Added once the light is worked out.
pub(super) fn joint(scene: &mut Scene) {
    let f = Upright::frame();
    let (u, v) = (UPRIGHT.u, UPRIGHT.v);
    let path = [(u.0, v.1), (u.1, v.1), (u.1, v.0), (u.0, v.0)].map(|(u, v)| f.at(u, v, 0.0));
    let section = [
        (0.287, 0.0030),
        (0.293, 0.0046),
        (0.302, 0.0042),
        (0.307, 0.0002),
    ];
    let mut bead = Sheet::new();
    sweep(&mut bead, &path, true, f.n, &section);
    for mesh in bead.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), plain(0x8b897a, 0.95, 0.0))
                .with_name("joint")
                .with_cast_shadow(false),
        );
    }
}

/// Adds what stands in the tiles.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    ladder(baths);
    lounger(baths);
    let f = Upright::frame();
    let (u, v) = (UPRIGHT.u, UPRIGHT.v);
    let size = (u.1 - u.0, v.1 - v.0);
    // The water lies against the wall with its surface to the room.
    let turn = Quat::from_mat4(&Mat4::from_cols(
        f.u.extend(0.0),
        f.n.extend(0.0),
        (-f.v).extend(0.0),
        Vec3::ZERO.extend(1.0),
    ));
    baths.scene.add_water(
        Water::new(size.0, size.1)
            .with_name("upright-water")
            .with_transform(Transform {
                position: UPRIGHT.middle(),
                rotation: turn,
                ..Transform::IDENTITY
            })
            .with_surface(super::water::still().with_caustics(0.0)),
    );
    // What is thrown at it dips into the water and is thrown back.
    let (a, b) = (
        f.at(u.0, v.0, WATER_Y - 0.3),
        f.at(u.1, v.1, WATER_Y - 0.12),
    );
    baths.solid(a.min(b), a.max(b));
}

fn ladder(baths: &mut Baths<'_, '_>) {
    let (x, z) = LADDER.centre;
    let mut steel = Parts::new();
    for s in [-1.0_f32, 1.0] {
        let x = x + s * LADDER.half.0;
        steel.bent(
            &[
                Vec3::new(x, 0.0, z + 0.2),
                Vec3::new(x, 0.14, z + 0.19),
                Vec3::new(x, 0.32, z + 0.07),
                Vec3::new(x, 0.5, z),
                Vec3::new(x, 1.5, z),
                Vec3::new(x, 2.9, z),
                Vec3::new(x, HALL_H + 0.06, z),
            ],
            0.0215,
            14,
        );
        let foot = [
            (0.05, 0.0),
            (0.05, 0.006),
            (0.028, 0.012),
            (0.024, 0.03),
            (0.0, 0.03),
        ];
        steel.turned(&foot, 24, Vec3::new(x, 0.0, z + 0.2), Quat::IDENTITY);
    }
    let mut y = 0.62;
    while y < HALL_H + 0.1 {
        steel.block(
            Vec3::new(0.49, 0.028, 0.075),
            0.009,
            Vec3::new(x, y, z),
            Quat::IDENTITY,
        );
        for k in 0..3 {
            let at = Vec3::new(x, y + 0.0145, z - 0.02 + 0.02 * k as f32);
            steel.cuboid(Vec3::new(0.42, 0.003, 0.007), at, Quat::IDENTITY);
        }
        y += 0.27;
    }
    let chrome = baths.mats.chrome;
    baths.fitting("ladder", steel.mesh(), chrome);
    baths.solid(
        Vec3::new(x - 0.28, 0.0, z - 0.06),
        Vec3::new(x + 0.28, HALL_H, z + 0.1),
    );
}

/// A tubular sun lounger, its head end in the wall.
fn lounger(baths: &mut Baths<'_, '_>) {
    let frame = Frame::wall_x(HALL_X, -1.0);
    let (u, y) = LOUNGER.centre;
    let at = |across: f32, out: f32, y: f32| frame.at(u + across, y, out);
    let mut tube = Parts::new();
    let (w, long) = (0.3, 1.16);
    tube.bent(
        &[
            at(-w, -0.1, y),
            at(-w, 0.5, y),
            at(-w, long - 0.12, y),
            at(-w + 0.03, long - 0.03, y),
            at(-w + 0.12, long, y),
            at(0.0, long, y),
            at(w - 0.12, long, y),
            at(w - 0.03, long - 0.03, y),
            at(w, long - 0.12, y),
            at(w, 0.5, y),
            at(w, -0.1, y),
        ],
        0.0125,
        12,
    );
    for out in [0.22, 0.9] {
        tube.bent(
            &[
                at(-w, out, y - 0.005),
                at(-w - 0.005, out, 0.12),
                at(-w + 0.02, out, 0.035),
                at(-w + 0.09, out, 0.0125),
                at(0.0, out, 0.0125),
                at(w - 0.09, out, 0.0125),
                at(w - 0.02, out, 0.035),
                at(w + 0.005, out, 0.12),
                at(w, out, y - 0.005),
            ],
            0.0105,
            10,
        );
    }
    let (mut white, mut blue) = (Parts::new(), Parts::new());
    let mut out = -0.03;
    let mut k = 0;
    while out < long - 0.06 {
        let sag = 0.018;
        let points: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 4.0 - 1.0;
                at(t * (w + 0.013), out, y + 0.014 - sag * (1.0 - t * t))
            })
            .collect();
        let band = if k % 4 == 1 { &mut blue } else { &mut white };
        band.strap(&points, frame.n, 0.052, 0.003);
        out += 0.064;
        k += 1;
    }
    let (chrome, stuff) = (baths.mats.chrome, baths.stuff);
    baths.fitting("lounger", tube.mesh(), chrome);
    baths.fitting(
        "lounger-webbing",
        white.mesh(),
        stuff.plastic(0xe6e2d4).with_double_sided(true),
    );
    baths.fitting(
        "lounger-webbing",
        blue.mesh(),
        stuff.plastic(0x2f6d8f).with_double_sided(true),
    );
    let (a, b) = (at(-w - 0.02, 0.0, 0.0), at(w + 0.02, long, y));
    baths.solid(a.min(b), a.max(b));
}

/// The diving board, built round the point where it comes out of the wall so that it can spring.
pub(super) fn board(
    scene: &mut Scene,
    stuff: &crate::interact::things::Stuff,
    steel: StandardMaterial,
) -> Vec<NodeId> {
    use crate::interact::spec::Pose3;
    const LONG: f32 = 3.2;
    let at = Pose3::new(
        Vec3::new(BOARD.centre.0, BOARD.centre.1, HALL_Z.0),
        Quat::from_rotation_x(0.018),
    );
    let mut plank = Parts::new();
    plank.block(
        Vec3::new(0.5, 0.042, LONG + 0.1),
        0.012,
        Vec3::new(0.0, 0.0, LONG * 0.5 - 0.05),
        Quat::IDENTITY,
    );
    let mut grip = Parts::new();
    grip.block(
        Vec3::new(0.43, 0.006, LONG - 0.1),
        0.002,
        Vec3::new(0.0, 0.0225, LONG * 0.5),
        Quat::IDENTITY,
    );
    let mut trim = Parts::new();
    for s in [-1.0_f32, 1.0] {
        trim.block(
            Vec3::new(0.016, 0.056, LONG),
            0.005,
            Vec3::new(s * 0.256, 0.0, LONG * 0.5),
            Quat::IDENTITY,
        );
        for k in 0..9 {
            let z = 0.2 + 0.35 * k as f32;
            let turn = Quat::from_rotation_z(-s * std::f32::consts::FRAC_PI_2);
            trim.turned(
                &[(0.011, 0.0), (0.009, 0.004), (0.0, 0.005)],
                12,
                Vec3::new(s * 0.264, 0.0, z),
                turn,
            );
        }
    }
    trim.block(
        Vec3::new(0.528, 0.056, 0.016),
        0.005,
        Vec3::new(0.0, 0.0, LONG + 0.006),
        Quat::IDENTITY,
    );
    vec![
        plank.spawn(scene, stuff.paint(0xa9c7bd), "diving-board", at),
        grip.spawn(scene, stuff.matt(0x35565c), "diving-board", at),
        trim.spawn(scene, steel, "diving-board", at),
    ]
}

/// The diving board is as solid as any.
pub(super) fn board_collider() -> Collider {
    let (x, y) = BOARD.centre;
    Collider::aabb(
        Vec3::new(x - 0.26, y - 0.03, HALL_Z.0),
        Vec3::new(x + 0.26, y + 0.03, HALL_Z.0 + 3.2),
    )
}

/// Its free end.
pub(super) fn board_tip() -> Vec3 {
    Vec3::new(BOARD.centre.0, BOARD.centre.1, HALL_Z.0 + 2.9)
}
