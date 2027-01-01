//! The rowing boats: small clinker dinghies, built right way up round their own waterline and
//! then turned over, so that what the player sees from below is the inside of an open boat.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::geo::{self, Plain};
use super::swell::Lie;
use super::{HIGH, Set};
use crate::interact::kit::Parts;
use crate::zone::BuildResult;

/// Length over all, and the height of the bottom boards over the waterline.
const LENGTH: f32 = 3.3;
pub(super) const BOARDS: f32 = 0.07;
/// Planks to a side.
const STRAKES: u16 = 7;

/// One boat: the meshes that move as one, and where it lies.
pub(super) struct Boat {
    pub(super) parts: Vec<NodeId>,
    pub(super) at: Vec2,
    pub(super) yaw: f32,
    pub(super) phase: f32,
}

impl Boat {
    /// How far the boat reaches along the two axes of the hall.
    pub(super) fn reach(&self) -> Vec2 {
        let (sin, cos) = (self.yaw.sin().abs(), self.yaw.cos().abs());
        let (long, wide) = (LENGTH * 0.42, 0.5);
        Vec2::new(wide * cos + long * sin, long * cos + wide * sin)
    }

    /// Whether the boat is over `(x, z)`.
    pub(super) fn holds(&self, x: f32, z: f32) -> bool {
        let off = (Vec2::new(x, z) - self.at).abs();
        let reach = self.reach();
        off.x < reach.x && off.y < reach.y
    }
}

/// How a boat is turned out, today and in 1988.
pub(super) struct Livery {
    pub(super) at: Vec2,
    pub(super) yaw: f32,
    pub(super) now: u32,
    pub(super) then: u32,
    pub(super) oars: bool,
}

/// The three that are over the platform. The first carries the handwheel.
pub(super) const BOATS: [Livery; 3] = [
    Livery {
        at: Vec2::new(0.0, 0.35),
        yaw: 0.05,
        now: 0x9fb0a8,
        then: 0xb5382c,
        oars: true,
    },
    Livery {
        at: Vec2::new(-4.35, 4.5),
        yaw: 1.64,
        now: 0x8fa0a4,
        then: 0x2f6ea6,
        oars: false,
    },
    Livery {
        at: Vec2::new(4.5, -4.2),
        yaw: 3.06,
        now: 0xa49f86,
        then: 0xd9a12c,
        oars: true,
    },
];

/// Half the breadth at the sheer, the height of the keel and of the sheer, at `t` from the
/// transom (0) to the stem (1).
fn lines(t: f32) -> (f32, f32, f32) {
    let beam = if t < 0.42 {
        0.4 + 0.2 * (t / 0.42 * FRAC_PI_2).sin()
    } else {
        0.6 * (1.0 - ((t - 0.42) / 0.58).powf(2.4)).max(0.0).powf(0.85)
    };
    let keel = -0.165
        + 0.44 * ((t - 0.7).max(0.0) / 0.3).powf(2.3)
        + 0.06 * (1.0 - t / 0.25).max(0.0).powi(2);
    let sheer = 0.28
        + 0.19 * ((t - 0.4) / 0.6).max(0.0).powi(2)
        + 0.05 * ((0.4 - t) / 0.4).max(0.0).powi(2);
    (beam.max(0.012), keel, sheer)
}

/// A point on the moulded side: `t` along the boat, `v` from the keel to the sheer.
fn side(t: f32, v: f32) -> Vec3 {
    let (beam, keel, sheer) = lines(t);
    let turn = v * FRAC_PI_2;
    let rake = 0.15 * v * ((t - 0.8).max(0.0) / 0.2).powi(2);
    Vec3::new(
        beam * turn.sin().powf(0.8),
        keel + (sheer - keel) * (1.0 - turn.cos()).powf(0.92),
        (t - 0.5) * LENGTH + rake - 0.05 * v * (1.0 - t / 0.2).max(0.0),
    )
}

/// The outward normal there.
fn out(t: f32, v: f32) -> Vec3 {
    let e = 0.012;
    let along = side((t + e).min(1.0), v) - side((t - e).max(0.0), v);
    let up = side(t, (v + e).min(1.0)) - side(t, (v - e).max(0.0));
    let n = up.cross(along);
    let n = if n.x < 0.0 { -n } else { n };
    n.normalize_or(Vec3::X)
}

/// How wide the boat is inside, `y` over the waterline.
fn breadth(t: f32, y: f32) -> f32 {
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..18 {
        let mid = (low + high) * 0.5;
        if side(t, mid).y < y {
            low = mid;
        } else {
            high = mid;
        }
    }
    (side(t, high).x - 0.014).max(0.0)
}

fn mirror(p: Vec3, s: f32) -> Vec3 {
    Vec3::new(p.x * s, p.y, p.z)
}

/// The planking, outside (`0`) and inside (`1`). Each strake laps over the one below it.
fn planking() -> [MeshData; 2] {
    let (mut outer, mut inner) = (geo::empty(), geo::empty());
    let lap = 0.011;
    for s in [1.0, -1.0] {
        for j in 0..STRAKES {
            let (v0, v1) = (
                f32::from(j) / f32::from(STRAKES),
                f32::from(j + 1) / f32::from(STRAKES),
            );
            let shade = geo::between(u32::from(j) * 3 + u32::from(s > 0.0), 0.0, 3.0);
            geo::patch(&mut outer, (40, 2), |t, b| {
                let v = v0 + (v1 - v0) * b;
                let n = out(t, v);
                let p = side(t, v) + n * (lap * (1.0 - b) + 0.004);
                (mirror(p, s), mirror(n, s), [t * LENGTH, b * 0.13 + shade])
            });
            // The lower edge of the lap.
            if j > 0 {
                geo::patch(&mut outer, (40, 1), |t, b| {
                    let n = out(t, v0);
                    let p = side(t, v0) + n * (0.004 + lap * b);
                    (mirror(p, s), Vec3::NEG_Y, [t * LENGTH, b * 0.01])
                });
                geo::patch(&mut inner, (40, 1), |t, b| {
                    let n = out(t, v0);
                    let p = side(t, v0) - n * (0.006 + lap * (1.0 - b));
                    (mirror(p, s), Vec3::Y, [t * LENGTH, b * 0.01])
                });
            }
            geo::patch(&mut inner, (40, 2), |t, b| {
                let v = v0 + (v1 - v0) * b;
                let n = out(t, v);
                let p = side(t, v) - n * (0.006 + lap * b);
                (
                    mirror(p, s),
                    mirror(-n, s),
                    [t * LENGTH + 0.7, b * 0.13 + shade + 1.1],
                )
            });
        }
    }
    // The transom.
    for (mesh, z, n) in [
        (&mut outer, -0.004, Vec3::NEG_Z),
        (&mut inner, 0.018, Vec3::Z),
    ] {
        geo::patch(mesh, (10, 8), |a, b| {
            let p = side(0.0, b);
            let x = p.x * (a * 2.0 - 1.0);
            (Vec3::new(x, p.y, p.z + z), n, [x, p.y])
        });
    }
    [outer, inner]
}

/// Keel, stem, gunwales and rubbing strakes: the painted timber round the edge.
fn rails() -> Parts {
    let mut wood = Parts::new();
    let steps = 26;
    for s in [1.0, -1.0] {
        for (off, down, size) in [
            (0.022, 0.014, Vec2::new(0.034, 0.03)),
            (-0.026, 0.01, Vec2::new(0.028, 0.026)),
        ] {
            let line: Vec<Vec3> = (0..=steps)
                .map(|k| {
                    let t = k as f32 / steps as f32 * 0.992;
                    mirror(side(t, 1.0) + out(t, 1.0) * off - Vec3::Y * down, s)
                })
                .collect();
            wood.strap(&line, Vec3::Y, size.y, size.x);
        }
        // The capping, worn round where hands and oars have been.
        let cap: Vec<Vec3> = (0..=steps)
            .map(|k| {
                let t = k as f32 / steps as f32 * 0.99;
                mirror(side(t, 1.0) + Vec3::Y * 0.006, s)
            })
            .collect();
        wood.bent(&cap, 0.017, 8);
    }
    let stem: Vec<Vec3> = (0..=10)
        .map(|k| side(1.0, k as f32 / 10.0) + Vec3::Z * 0.02)
        .collect();
    wood.strap(&stem, Vec3::X, 0.04, 0.05);
    let keel: Vec<Vec3> = (0..=20)
        .map(|k| side(k as f32 / 20.0, 0.0) * Vec3::new(0.0, 1.0, 1.0) - Vec3::Y * 0.02)
        .collect();
    wood.strap(&keel, Vec3::X, 0.035, 0.045);
    let top = side(0.0, 1.0);
    wood.plain(
        Vec3::new(top.x * 2.0 + 0.05, 0.03, 0.045),
        0.01,
        Vec3::new(0.0, top.y + 0.004, top.z + 0.008),
        Quat::IDENTITY,
    );
    // The breasthook in the bow.
    wood.plain(
        Vec3::new(0.18, 0.022, 0.16),
        0.008,
        side(0.95, 1.0) * Vec3::new(0.0, 1.0, 1.0) - Vec3::Y * 0.012,
        Quat::IDENTITY,
    );
    wood
}

/// Bent ribs, thwarts and their knees, the stern seat and the bottom boards.
fn fit_out() -> Parts {
    let mut wood = Parts::new();
    for k in 0..12 {
        let t = 0.06 + k as f32 * 0.077;
        for s in [1.0, -1.0] {
            let line: Vec<Vec3> = (0..=9)
                .map(|i| {
                    let v = 0.06 + i as f32 / 9.0 * 0.93;
                    mirror(side(t, v) - out(t, v) * 0.026, s)
                })
                .collect();
            wood.strap(&line, Vec3::Z, 0.026, 0.013);
        }
    }
    let board = |wood: &mut Parts, t: f32, y: f32, deep: f32, thick: f32| {
        let z = side(t, 0.5).z;
        let half = breadth(t, y) - 0.012;
        wood.plain(
            Vec3::new(half * 2.0, thick, deep),
            0.007,
            Vec3::new(0.0, y, z),
            Quat::IDENTITY,
        );
        // Risers it sits on, and a hanging knee at each end.
        for s in [1.0, -1.0] {
            wood.plain(
                Vec3::new(0.024, 0.1, deep * 0.32),
                0.006,
                Vec3::new(s * (half - 0.02), y + 0.055, z),
                Quat::from_rotation_z(s * 0.42),
            );
        }
    };
    for t in [0.27, 0.5, 0.735] {
        board(&mut wood, t, 0.178, 0.185, 0.022);
    }
    board(&mut wood, 0.07, 0.17, 0.3, 0.02);
    for s in [1.0, -1.0] {
        let riser: Vec<Vec3> = (0..=14)
            .map(|k| {
                let t = 0.04 + k as f32 / 14.0 * 0.76;
                Vec3::new(s * (breadth(t, 0.15) - 0.004), 0.15, side(t, 0.5).z)
            })
            .collect();
        wood.strap(&riser, Vec3::Y, 0.05, 0.012);
    }
    // Bottom boards with a finger's gap, over transverse battens.
    for k in -3_i32..=3 {
        let x = k as f32 * 0.105;
        let end = (0..60)
            .map(|i| 0.94 - i as f32 * 0.008)
            .find(|t| breadth(*t, BOARDS - 0.01) > x.abs() + 0.055)
            .unwrap_or(0.5);
        let (z0, z1) = (side(0.035, 0.5).z, side(end, 0.5).z);
        wood.plain(
            Vec3::new(z1 - z0, 0.012, 0.097),
            0.003,
            Vec3::new(x, BOARDS - 0.006, (z0 + z1) * 0.5),
            Quat::from_rotation_y(PI * 0.5),
        );
    }
    for t in [0.16, 0.38, 0.62, 0.80] {
        let z = side(t, 0.5).z;
        let half = (breadth(t, BOARDS - 0.012) - 0.02).max(0.08);
        wood.plain(
            Vec3::new(half * 2.0, 0.014, 0.042),
            0.003,
            Vec3::new(0.0, BOARDS - 0.015, z),
            Quat::IDENTITY,
        );
    }
    wood
}

/// The planking under the bottom boards: it keeps the water out of the boat.
fn bilge() -> MeshData {
    let mut mesh = geo::empty();
    geo::patch(&mut mesh, (6, 40), |a, b| {
        let t = 0.005 + b * 0.94;
        let half = breadth(t, BOARDS - 0.016) + 0.012;
        let p = Vec3::new(half * (a * 2.0 - 1.0), BOARDS - 0.016, side(t, 0.35).z);
        (p, Vec3::Y, [p.z, p.x])
    });
    mesh
}

/// Brass rowlocks, the ring bolt in the bow and the rope made fast to it.
fn brass() -> Parts {
    let mut metal = Parts::new();
    for s in [1.0, -1.0] {
        let at = mirror(side(0.4, 1.0), s) + Vec3::Y * 0.015;
        // Oval brass socket plate screwed into the gunwale capping.
        metal.plain(
            Vec3::new(0.036, 0.007, 0.092),
            0.003,
            at - Vec3::Y * 0.002,
            Quat::IDENTITY,
        );
        metal.turned(
            &[
                (0.0, 0.0),
                (0.026, 0.0),
                (0.026, 0.006),
                (0.012, 0.012),
                (0.009, 0.04),
                (0.0, 0.04),
            ],
            12,
            at,
            Quat::IDENTITY,
        );
        let horn: Vec<Vec3> = (0..=12)
            .map(|k| {
                let a = PI * (1.12 * k as f32 / 12.0 - 0.06);
                at + Vec3::new(0.0, 0.082 - a.sin() * 0.042, -a.cos() * 0.036)
            })
            .collect();
        metal.bent(&horn, 0.0065, 8);
    }
    let ring = side(0.965, 0.8) * Vec3::new(0.0, 1.0, 1.0) + Vec3::Z * 0.09;
    metal.ring(ring, Vec3::X, 0.028, 0.005);
    metal
}

fn oar(wood: &mut Parts, at: Vec3, yaw: f32, roll: f32) {
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll);
    let place = |p: Vec3| at + turn * p;
    let mut loom = Parts::new();
    loom.cone(
        place(Vec3::Z * -1.05),
        place(Vec3::Z * -0.93),
        0.015,
        0.016,
        12,
    )
    .cone(
        place(Vec3::Z * -0.93),
        place(Vec3::Z * 0.55),
        0.023,
        0.019,
        12,
    );
    // The grain runs along it.
    let mut loom = loom.mesh();
    for v in &mut loom.vertices {
        v.uv.swap(0, 1);
    }
    wood.add(&loom, Mat4::IDENTITY);
    let mut blade = geo::empty();
    for (face, n) in [(1.0, Vec3::Y), (-1.0, Vec3::NEG_Y)] {
        geo::patch(&mut blade, (8, 12), |a, b| {
            let x = a * 2.0 - 1.0;
            let wide = 0.02 + 0.052 * (b * 1.7).min(1.0).powf(0.7);
            let thick = (0.018 - 0.012 * b) * (1.0 - x * x * 0.85);
            let cup = 0.012 * b * b - 0.006 * x * x * b;
            (
                Vec3::new(x * wide, face * thick + cup, 0.5 + b * 0.56),
                (n + Vec3::X * (x * 0.5)).normalize(),
                [0.5 + b * 0.56, 0.1 + x * wide],
            )
        });
    }
    wood.add(&blade, Mat4::from_rotation_translation(turn, at));
}

/// Builds the boats, floating at the water's rest level.
pub(super) fn build(set: &mut Set<'_, '_>) -> BuildResult<Vec<Boat>> {
    let timber = set
        .ctx
        .material(&mut set.scene, "timber", 0.55)?
        .with_color_hex(0x97978f)
        .with_normal_scale(0.45)
        .with_wetness(0.1);
    let varnish = set
        .ctx
        .material(&mut set.scene, "timber", 0.55)?
        .with_color_hex(0xe0a868)
        .with_normal_scale(0.4)
        .with_clearcoat(0.7, 0.2);
    let paint = set
        .ctx
        .material(&mut set.scene, "paint", 1.5)?
        .with_normal_scale(0.35);
    let gloss = set
        .ctx
        .material(&mut set.scene, "hull", 0.8)?
        .with_normal_scale(0.4);
    // The planking under the boards, black with bilge water but still planking.
    let dark = timber.with_color_hex(0x746d62).with_wetness(0.3);
    let brass_now = set
        .mats
        .brass
        .with_color_hex(0xc4a45e)
        .with_metallic(0.72)
        .with_roughness(0.42);
    let mut boats = Vec::new();
    for (n, livery) in BOATS.iter().enumerate() {
        let mut parts = Vec::new();
        let mut put =
            |set: &mut Set<'_, '_>, mesh: MeshData, material: StandardMaterial, name: &str| {
                let node = set.scene.add(
                    Mesh::new(Geometry::custom(mesh), material)
                        .with_name(name)
                        .with_cast_shadow(false),
                );
                set.probe_lit.push(node);
                set.scene.set_visible(node, !name.starts_with("then"));
                parts.push(node);
            };
        let [outer, inner] = planking();
        let faded = paint.with_color_hex(livery.now);
        put(set, outer.clone(), faded, "now-hull");
        put(set, outer, fresh(gloss, livery.then), "then-hull");
        let wood = {
            let mut wood = fit_out();
            wood.add(&inner, Mat4::IDENTITY);
            if livery.oars {
                oar(&mut wood, Vec3::new(0.2, 0.212, 0.1), 0.035, 0.1);
                oar(&mut wood, Vec3::new(-0.25, 0.212, -0.06), PI - 0.05, -0.2);
            }
            wood.mesh()
        };
        put(set, wood.clone(), timber, "now-inside");
        put(set, wood, varnish, "then-inside");
        let edge = rails().mesh();
        put(
            set,
            edge.clone(),
            faded.with_color_hex(0x8a8f86),
            "now-hull",
        );
        put(set, edge, fresh(gloss, 0xe9e4d4), "then-hull");
        put(set, bilge(), dark, "bilge");
        put(set, brass().mesh(), brass_now, "rowlocks");
        let boat = Boat {
            parts,
            at: livery.at,
            yaw: livery.yaw,
            phase: n as f32 * 2.1,
        };
        place(&mut set.scene, &boat, HIGH, 0.0, 0.0, Lie::default());
        boats.push(boat);
    }
    Ok(boats)
}

/// The same paint when it was new: the colour as it left the tin.
fn fresh(gloss: StandardMaterial, hex: u32) -> StandardMaterial {
    let mut paint = gloss.with_color_hex(hex).with_clearcoat(0.8, 0.12);
    paint.albedo_map = None;
    paint
}

/// Puts a boat on the water at `level`, rocking a little, and more while the water is `stir`red;
/// `lie` is what the waves do to it besides.
pub(super) fn place(
    scene: &mut Scene,
    boat: &Boat,
    level: f32,
    time: f32,
    stir: f32,
    lie: Lie,
) {
    let w = time + boat.phase * 3.0;
    let more = 1.0 + 0.8 * stir;
    let heave = 0.006 * more * (w * 0.7).sin();
    let roll = 0.017 * more * (w * 0.83 + 0.5).sin();
    let pitch = 0.006 * more * (w * 0.57).sin();
    let yaw = boat.yaw + 0.02 * (w * 0.11).sin() + lie.yaw;
    let turn = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_z(PI + roll + lie.roll)
        * Quat::from_rotation_x(pitch + lie.pitch);
    for node in &boat.parts {
        if let Some(transform) = scene.transform_mut(*node) {
            transform.position = Vec3::new(boat.at.x, level + heave, boat.at.y) + lie.off;
            transform.rotation = turn;
        }
    }
}
