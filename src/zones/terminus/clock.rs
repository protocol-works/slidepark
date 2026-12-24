//! The great clock, there on the last visit: an enamelled face under glass in a bezel with bolts, two
//! hands that ride on a ring round the hole in its middle, and in the hole an iris of brass. Its lowest
//! hours do not stop at the floor before it: they go on over it, let into the stone.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::plan::{CLOCK, CLOCK_RADIUS, DAIS, DAIS_DEEP, DAIS_HALF};
use super::rig::place;
use super::set::{Set, Stick, hewn};
use super::shelter::column;
use super::state::Terminus;
use super::thirds::SOUNDS;
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// Radius of the hole the iris leaves.
pub const HOLE: f32 = 1.04;
/// How high the middle of the clock is.
pub const HEART: f32 = DAIS + 1.12;
/// Leaves of the iris, a third of them for each sound, and how thick one is.
const LEAVES: usize = 12;
const THICK: f32 = 0.015;
/// How far out the middle of a numeral is, and how high one is.
const HOURS: f32 = 1.86;
const TALL: f32 = 0.40;
/// The ring the hands ride on.
const HUB: f32 = HOLE + 0.13;
/// How far the face is before the plane of the way out.
const FACE: f32 = 0.05;

/// What of it moves.
pub struct Clock {
    /// The hour hand and the minute hand.
    hands: [NodeId; 2],
    iris: NodeId,
    lamps: [NodeId; SOUNDS],
}

/// Where a point of the face is that is `out` from its middle at `turn`, clockwise from twelve, and
/// `lift` over the enamel. What would be under the floor lies on it instead.
fn on(out: f32, turn: f32, lift: f32) -> Vec3 {
    let (x, y) = (out * turn.sin(), out * turn.cos());
    folded(x, y, lift)
}

fn folded(x: f32, y: f32, lift: f32) -> Vec3 {
    let floor = DAIS - HEART;
    if y >= floor {
        CLOCK + Vec3::new(x, HEART + y, FACE + lift)
    } else {
        CLOCK + Vec3::new(x, DAIS + 0.006 + lift, FACE + floor - y)
    }
}

/// The strokes of the numeral of `hour`, from their foot to their head, each `x` aside and `y` up, in
/// heights of the numeral, and whether it is a broad one.
fn strokes(hour: usize) -> Vec<(Vec2, Vec2, bool)> {
    let text = [
        "XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI",
    ][hour % 12];
    let wide = |c: char| match c {
        'I' => 0.22,
        _ => 0.52,
    };
    let all: f32 = text.chars().map(wide).sum();
    let mut x = -all * 0.5;
    let mut lines = Vec::new();
    for c in text.chars() {
        let (w, v) = (wide(c), Vec2::new);
        let mid = x + w * 0.5;
        match c {
            'I' => lines.push((v(mid, -0.5), v(mid, 0.5), true)),
            'V' => {
                lines.push((v(mid, -0.5), v(mid - 0.19, 0.5), true));
                lines.push((v(mid, -0.5), v(mid + 0.19, 0.5), false));
            }
            _ => {
                lines.push((v(mid + 0.19, -0.5), v(mid - 0.19, 0.5), true));
                lines.push((v(mid - 0.19, -0.5), v(mid + 0.19, 0.5), false));
            }
        }
        x += w;
    }
    // Serifs along the head and the foot of them all.
    for y in [-0.5, 0.5] {
        lines.push((
            Vec2::new(-all * 0.5 + 0.01, y),
            Vec2::new(all * 0.5 - 0.01, y),
            false,
        ));
    }
    lines
}

/// Everything black on the face: numerals, minutes and two rings.
fn marks() -> Parts {
    let mut marks = Parts::new();
    // A flat bar on the face, in pieces, so that it can go over the edge of the floor.
    let mut bar = |a: Vec2, b: Vec2, wide: f32| {
        let side = (b - a).normalize_or(Vec2::Y).perp() * wide * 0.5;
        let count = (a.distance(b) / 0.09).ceil().max(1.0) as u32;
        for k in 0..count {
            let at = |t: f32| a.lerp(b, (k as f32 + t) / count as f32);
            let ring = [
                at(0.0) - side,
                at(1.0) - side,
                at(1.0) + side,
                at(0.0) + side,
            ];
            hewn(
                &mut marks,
                ring.map(|p| folded(p.x, p.y, 0.006)),
                ring.map(|p| folded(p.x, p.y, 0.001)),
            );
        }
    };
    for hour in 0..12 {
        let turn = hour as f32 / 12.0 * TAU;
        let up = Vec2::new(turn.sin(), turn.cos());
        let right = Vec2::new(up.y, -up.x);
        let put = |p: Vec2| up * (HOURS + p.y * TALL) + right * p.x * TALL;
        for (a, b, broad) in strokes(hour) {
            bar(put(a), put(b), if broad { 0.052 } else { 0.022 });
        }
    }
    for k in 0..60 {
        let turn = k as f32 / 60.0 * TAU;
        let up = Vec2::new(turn.sin(), turn.cos());
        let (long, wide) = if k % 5 == 0 {
            (0.07, 0.030)
        } else {
            (0.045, 0.012)
        };
        bar(up * 2.13, up * (2.13 + long), wide);
    }
    for r in [2.115, 2.215] {
        for k in 0..120 {
            let at = |k: f32| {
                let a = k / 120.0 * TAU;
                Vec2::new(a.sin(), a.cos()) * r
            };
            bar(at(k as f32), at(k as f32 + 1.02), 0.010);
        }
    }
    marks
}

/// How brightly the enamel of a dial is lit from behind: by lamps round its rim, unevenly, and less towards
/// the middle. Dust lies in the foot of the case, the rim is in the shadow of the bezel, and damp has run
/// down from it here and there.
pub fn glow() -> Texture2D {
    use super::clouds::noise;
    let smooth = |a: f32, b: f32, x: f32| super::state::ease((x - a) / (b - a));
    const WIDE: u32 = 512;
    let mut texels = Vec::with_capacity((WIDE * WIDE * 4) as usize);
    for y in 0..WIDE {
        for x in 0..WIDE {
            let at = Vec2::new(x as f32, y as f32) / WIDE as f32 * 2.0 - 1.0;
            let (r, a) = (at.length(), at.y.atan2(at.x));
            let lamps = 0.90 + 0.10 * (a * 12.0).cos() * r;
            let blots = 0.5 * noise(at.x * 2.3, at.y * 2.3)
                + 0.3 * noise(at.x * 5.3 + 7.0, at.y * 5.3)
                + 0.2 * noise(at.x * 12.7, at.y * 12.7 + 3.0);
            // Thin runs that wander a little.
            let w = at.x + 0.03 * noise(at.y * 3.0, at.x * 2.0);
            let runs = 0.6 * noise(w * 13.0, at.y * 0.8) + 0.4 * noise(w * 31.0 + 5.0, at.y * 1.1);
            let runs = smooth(0.52, 0.86, runs) * smooth(-0.15, 0.85, -at.y);
            let rim = 1.0 - 0.55 * smooth(0.90, 1.0, r);
            let dust = 1.0 - 0.40 * smooth(0.35, 1.0, at.y + 0.16 * noise(at.x * 4.0, 2.0));
            let grime = smooth(0.62, 1.0, r + 0.25 * (blots - 0.5));
            let light = (0.62 + 0.34 * r.powi(3)) * lamps * (0.64 + 0.52 * blots) * rim * dust;
            let brown = Vec3::ONE.lerp(Vec3::new(0.70, 0.52, 0.36), 0.42 * runs + 0.30 * grime);
            let c = Vec3::new(1.0, 0.86, 0.66) * brown * light;
            let byte = |c: f32| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([byte(c.x), byte(c.y), byte(c.z), 255]);
        }
    }
    Texture2D::from_rgba8(WIDE, WIDE, texels)
}

/// A hand, straight up from the middle of the clock, `long` metres to its tip: a ring that rides round
/// the hole, a shaft with a lozenge in it and a tail.
fn hand(long: f32, wide: f32) -> Parts {
    let mut parts = Parts::new();
    parts.add(
        &relic::core::torus_mesh(HUB, 0.022, 8, 72),
        Mat4::from_scale(Vec3::new(1.0, 1.0, 0.6)),
    );
    let mut plate = |points: [(f32, f32); 4]| {
        let ring = points.map(|(x, y)| Vec3::new(x, y, 0.0));
        hewn(
            &mut parts,
            ring.map(|p| p + Vec3::Z * 0.011),
            ring.map(|p| p - Vec3::Z * 0.011),
        );
    };
    let (foot, belly) = (HUB, HUB + (long - HUB) * 0.55);
    plate([
        (-wide * 0.4, foot),
        (wide * 0.4, foot),
        (wide * 0.3, belly),
        (-wide * 0.3, belly),
    ]);
    let heart = belly + wide * 1.1;
    plate([
        (0.0, belly - 0.02),
        (wide, heart),
        (0.0, long),
        (-wide, heart),
    ]);
    plate([
        (-wide * 0.5, -HUB),
        (-wide * 0.3, -HUB - 0.24),
        (wide * 0.3, -HUB - 0.24),
        (wide * 0.5, -HUB),
    ]);
    parts
}

/// One leaf of the iris: from the middle of the clock out along `+X`, over the next, with a rib along it
/// and the bolt it turns on.
fn leaf() -> Parts {
    let mut parts = Parts::new();
    let wide = TAU / LEAVES as f32 * 1.42;
    let on = |r: f32, a: f32, z: f32| Vec3::new(r * a.cos(), r * a.sin(), z);
    const PIECES: u32 = 8;
    let edge = |k: u32| (k as f32 / PIECES as f32) * (HOLE + 0.10);
    // Swept like the blade of a fan.
    let bend = |r: f32| -0.24 * (r / HOLE);
    for k in 0..PIECES {
        let (a, b) = (edge(k).max(0.004), edge(k + 1));
        for (low, high, from, to) in [
            (-0.02, wide, 0.0, THICK * 0.66),
            (0.05, wide - 0.07, THICK * 0.66, THICK),
        ] {
            let ring = |z: f32| {
                [
                    on(a, low + bend(a), z),
                    on(b, low + bend(b), z),
                    on(b, high + bend(b), z),
                    on(a, high + bend(a), z),
                ]
            };
            hewn(&mut parts, ring(from), ring(to));
        }
    }
    let rib: Vec<Vec3> = (1..=7)
        .map(|k| {
            let r = 0.16 + 0.115 * k as f32;
            on(r, wide * 0.5 + bend(r), THICK)
        })
        .collect();
    super::set::bar(&mut parts, &rib, 0.007, 6);
    for (r, size) in [(HOLE - 0.09, 0.028), (HOLE - 0.30, 0.012)] {
        parts.bead(size, on(r, wide * 0.5 + bend(r), THICK), Quat::IDENTITY);
    }
    parts
}

impl Clock {
    pub fn new(set: &mut Set<'_>) -> Self {
        let at = CLOCK + Vec3::Y * HEART;
        let turned = |parts: &mut Parts, profile: &[(f32, f32)], sides: u32| {
            parts.turned(profile, sides, at, Quat::from_rotation_x(FRAC_PI_2));
        };
        let mut face = Parts::new();
        // The enamel, a little hollow, as far down as the floor.
        let floor = DAIS - HEART;
        let reach = |turn: f32, whole: f32| {
            let down = -turn.cos();
            if down * whole > -floor {
                -floor / down
            } else {
                whole
            }
        };
        let picture = |p: Vec2| {
            let p = p / CLOCK_RADIUS;
            [0.5 + 0.5 * p.x, 0.5 - 0.5 * p.y]
        };
        face.sheet(144, 8, |u, v| {
            let turn = u * TAU;
            let r = HOLE + 0.05 + (reach(turn, CLOCK_RADIUS) - HOLE - 0.05) * v;
            let hollow = 0.009 * (1.0 - v) * v * 4.0;
            let p = Vec2::new(turn.sin(), turn.cos()) * r;
            (at + Vec3::new(p.x, p.y, FACE - hollow), picture(p))
        });
        // And what of it lies on that.
        face.sheet(48, 8, |u, v| {
            let half = (CLOCK_RADIUS * CLOCK_RADIUS - floor * floor).sqrt();
            let x = half * (u * 2.0 - 1.0);
            let far = -(CLOCK_RADIUS * CLOCK_RADIUS - x * x).max(0.0).sqrt();
            let p = Vec2::new(x, far + (floor - far) * v);
            (folded(p.x, p.y.min(floor - 1e-4), 0.002), picture(p))
        });
        let enamel = (set.skins.dial)
            .with_roughness(0.28)
            .with_clearcoat(0.6, 0.12)
            .with_emissive(0.50)
            .with_rim(0.0);
        set.lit(face, enamel, "terminus-great-dial", 3);
        let black = StandardMaterial::from_hex(0x14100c)
            .with_roughness(0.35)
            .with_rim(0.0);
        set.lit(marks(), black, "terminus-great-strokes", 3);

        let (mut brass, mut iron) = (Parts::new(), Parts::new());
        // The bezel, with a bolt at every other minute.
        turned(
            &mut brass,
            &[
                (CLOCK_RADIUS + 0.21, -0.10),
                (CLOCK_RADIUS + 0.19, 0.09),
                (CLOCK_RADIUS + 0.15, 0.15),
                (CLOCK_RADIUS + 0.03, 0.16),
                (CLOCK_RADIUS - 0.01, 0.13),
                (CLOCK_RADIUS - 0.03, 0.05),
            ],
            96,
        );
        for k in 0..30 {
            let a = (k as f32 + 0.5) / 30.0 * TAU;
            let out = Vec3::new(a.sin(), a.cos(), 0.0);
            let foot = at + out * (CLOCK_RADIUS + 0.09) + Vec3::Z * 0.15;
            if foot.y > DAIS + 0.05 {
                brass.cone(foot, foot + Vec3::Z * 0.022, 0.026, 0.022, 6);
            }
        }
        // The rim of the hole, flared to the tube behind it, and what closes the case.
        turned(
            &mut brass,
            &[
                (HOLE + 0.07, 0.045),
                (HOLE + 0.05, 0.085),
                (HOLE + 0.01, 0.085),
                (HOLE - 0.005, 0.05),
                (HOLE - 0.005, 0.012),
            ],
            72,
        );
        // Its back, seen from in front through the open hole.
        turned(
            &mut iron,
            &[
                (HOLE + 0.16, -0.10),
                (HOLE + 0.02, -0.12),
                (0.93, -0.28),
                (0.885, -0.42),
            ],
            72,
        );
        turned(
            &mut iron,
            &[
                (0.88, -0.40),
                (CLOCK_RADIUS + 0.12, -0.34),
                (CLOCK_RADIUS + 0.21, -0.10),
            ],
            72,
        );
        stand(&mut iron);
        let (gilt, green) = (set.skins.brass.with_roughness(0.38), set.skins.iron);
        set.put(brass, gilt, "terminus-great-bezel", 3);
        set.put(iron, green, "terminus-great-clock", 3);
        let mut glass = Parts::new();
        glass.sheet(72, 6, |u, v| {
            let turn = u * TAU;
            // It stops where the floor begins.
            let r = HOLE + 0.06 + (reach(turn, CLOCK_RADIUS - 0.01) - HOLE - 0.06) * v;
            let dome = 0.10 + 0.045 * (v * PI).sin();
            let p = Vec2::new(turn.sin(), turn.cos()) * r;
            (at + Vec3::new(p.x, p.y, dome), [u, v])
        });
        let clear = StandardMaterial::from_hex(0xdfeeee)
            .with_roughness(0.04)
            .with_clearcoat(1.0, 0.02)
            .with_rim(0.0)
            .transparent(0.055);
        set.lit(glass, clear, "terminus-great-glass", 3);

        // The way out behind it begins where its case ends.
        let way = super::arches::course(at - Vec3::Z * 0.36, Vec3::NEG_Z, 1.0);
        super::arches::lining(set, &way, 3);
        dais(set);

        let blue = StandardMaterial::from_hex(0x1c2440)
            .with_metallic(0.8)
            .with_roughness(0.3)
            .with_rim(0.0);
        let hands = [(1.72, 0.085), (2.10, 0.055)]
            .map(|(long, wide)| set.put(hand(long, wide), blue, "terminus-great-hand", 3));
        let blade = set
            .skins
            .brass
            .with_color_hex(0xd8b070)
            .with_roughness(0.42);
        let iris = set.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(leaf().mesh()), blade, LEAVES)
                .with_name("terminus-great-iris")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        set.join(iris, 3);
        let lamps = std::array::from_fn(|k| {
            // At four, at eight and at twelve, on the bezel.
            let turn = (k + 1) as f32 / 3.0 * TAU;
            let out = Vec3::new(turn.sin(), turn.cos(), 0.0);
            let mut bead = Parts::new();
            bead.egg(
                Vec3::new(0.075, 0.075, 0.05),
                at + out * (CLOCK_RADIUS + 0.09) + Vec3::Z * 0.165,
                Quat::IDENTITY,
            );
            let burns = StandardMaterial::from_hex(0xffb45c)
                .with_roughness(0.2)
                .with_emissive(0.02)
                .with_rim(0.0);
            set.lit(bead, burns, "terminus-great-lamp", 3)
        });
        Self { hands, iris, lamps }
    }

    /// Lets it show what it has heard.
    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let at = CLOCK + Vec3::Y * HEART;
        let hour = now.clock.hour();
        // Four hours are four times round for the other; that would be a whirl. It only nods.
        let nods = 0.5 * (hour * FRAC_PI_2).sin() * 0.35;
        for (node, turn, lift) in [
            (self.hands[0], hour / 12.0 * TAU, 0.085),
            (self.hands[1], nods, 0.110),
        ] {
            place(
                scene,
                node,
                at + Vec3::Z * lift,
                Quat::from_rotation_z(-turn),
                Vec3::ONE,
            );
        }
        for (node, burns) in self.lamps.into_iter().zip(now.clock.lamps()) {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.material.emissive = 0.02 + 2.6 * burns;
            }
        }
        let open = now.clock.open();
        if let Some(leaves) = scene.instanced_mesh_mut(self.iris) {
            leaves.refit_matrices(|k, matrix| {
                let open = open[(k * SOUNDS / LEAVES).min(SOUNDS - 1)];
                // The first third is the one from twelve to four.
                let turn = FRAC_PI_2 - (k as f32 + 1.0) / LEAVES as f32 * TAU;
                let out = Quat::from_rotation_z(turn);
                // Each lies on its neighbours, and draws back behind the face.
                let deep = -0.012 - (THICK + 0.002) * (k % 3 + 1) as f32;
                let back = out * Vec3::X * (open * (HOLE + 0.05)) + Vec3::Z * deep;
                *matrix = Mat4::from_rotation_translation(
                    out * Quat::from_rotation_z(-0.35 * open),
                    at + back,
                );
            });
        }
    }
}

/// Two columns beside it and a bow over it.
fn stand(iron: &mut Parts) {
    let at = CLOCK + Vec3::Y * HEART;
    for side in [-1.0_f32, 1.0] {
        let foot = CLOCK + Vec3::new(side * 2.95, 0.0, 0.1);
        column(iron, foot, 4.9);
        let curl: Vec<Vec3> = (0..=10)
            .map(|k| {
                let t = k as f32 / 10.0 * FRAC_PI_2;
                CLOCK + Vec3::new(side * 2.95 * t.cos(), 4.9 + 1.0 * t.sin(), 0.1)
            })
            .collect();
        iron.bent(&curl, 0.07, 8);
    }
    for k in 1..10 {
        let t = k as f32 / 10.0 * PI;
        let outer = CLOCK + Vec3::new(2.95 * t.cos(), 4.9 + t.sin(), 0.1);
        let r = CLOCK_RADIUS + 0.18;
        let a = PI * 0.18 + t * 0.64;
        iron.stick(
            outer,
            at + Vec3::new(a.cos() * r, a.sin() * r, 0.05),
            0.022,
            6,
        );
    }
}

/// The floor before it and the steps up to that.
fn dais(set: &mut Set<'_>) {
    let mut stone = Parts::new();
    for k in 0..4 {
        let (y, reach) = (DAIS - 0.3 * k as f32, 0.38 * k as f32);
        let size = Vec3::new(DAIS_HALF * 2.0 + reach * 0.9, 0.3, DAIS_DEEP + reach + 0.6);
        super::set::block(
            &mut stone,
            size,
            0.02,
            CLOCK + Vec3::new(0.0, y - 0.15, size.z * 0.5 - 0.6),
            Quat::IDENTITY,
        );
    }
    let dressed = set.skins.stone;
    set.lit(stone, dressed, "terminus-dais", 3);
    // The rest of the bezel, let into it.
    let mut brass = Parts::new();
    let low = ((HEART - DAIS) / (CLOCK_RADIUS + 0.09)).acos();
    const PIECES: u32 = 28;
    for k in 0..PIECES {
        let turn = |k: f32| PI - low + 2.0 * low * k / PIECES as f32;
        let (a, b) = (turn(k as f32), turn(k as f32 + 1.0));
        let (r0, r1) = (CLOCK_RADIUS - 0.02, CLOCK_RADIUS + 0.17);
        let ring = [
            on(r0, a, 0.0),
            on(r1, a, 0.0),
            on(r1, b, 0.0),
            on(r0, b, 0.0),
        ];
        hewn(
            &mut brass,
            ring.map(|p| p + Vec3::Y * 0.003),
            ring.map(|p| p - Vec3::Y * 0.03),
        );
    }
    let worn = set.skins.brass.with_roughness(0.5);
    set.lit(brass, worn, "terminus-dais-brass", 3);
}

/// What of it is in the way, once it is there: four steps, and the wall round its iris.
pub fn solids() -> [Collider; super::state::DAIS_PARTS as usize] {
    let step = |k: f32| {
        let reach = 0.38 * k;
        let size = Vec3::new(
            DAIS_HALF * 2.0 + reach * 0.9,
            DAIS - 0.3 * k,
            DAIS_DEEP + reach + 0.6,
        );
        Collider::cuboid(
            CLOCK + Vec3::new(0.0, size.y * 0.5, size.z * 0.5 - 0.6),
            size,
        )
    };
    let wall = |x: (f32, f32), y: (f32, f32)| {
        Collider::cuboid(
            CLOCK + Vec3::new((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, -0.1),
            Vec3::new(x.1 - x.0, y.1 - y.0, 0.3),
        )
    };
    let (low, high) = (0.0, HEART + CLOCK_RADIUS);
    [
        step(0.0),
        step(1.0),
        step(2.0),
        step(3.0),
        wall((-3.1, -HOLE + 0.1), (low, high)),
        wall((HOLE - 0.1, 3.1), (low, high)),
        wall((-3.1, 3.1), (HEART + HOLE, high)),
    ]
}
