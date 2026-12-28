//! The grand piano: half a ton of lacquer that weighs nothing until somebody gives it colour, and
//! the rope it comes back up on.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::fall::smooth;
use super::plan::PERCH;
use super::rope::slung;
use super::slab::Slab;
use super::state::{Hotel, Piano, lone_key};
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{self, Stuff};

/// Half its size: across the keys, high, and from the keys to the tail.
pub const HALF: Vec3 = Vec3::new(0.74, 0.5, 0.76);
/// The bottom and the top of the case.
const CASE: (f32, f32) = (0.1, 0.4);
/// The key that plays by itself.
const LONE: f32 = 0.19;

/// Where the case ends over the keys, and where the lid begins behind the music.
const FRONT: f32 = 0.56;
const LID: f32 = 0.27;

/// The outline of the case from above, from the bass end round the tail to the treble end; `front`
/// is its edge towards the keys.
pub fn outline(front: f32) -> Vec<Vec2> {
    let mut points = vec![Vec2::new(-0.72, front), Vec2::new(-0.72, -0.35)];
    // Round the tail and back along the bent side.
    for k in 0..=8 {
        let a = PI + PI * 0.62 * k as f32 / 8.0;
        points.push(Vec2::new(-0.38 + 0.34 * a.cos(), -0.41 + 0.34 * a.sin()));
    }
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        let s = t * t * (3.0 - 2.0 * t);
        points.push(Vec2::new(-0.02 + 0.74 * s, -0.56 + 0.80 * t));
    }
    points.push(Vec2::new(0.72, front));
    points
}

/// A solid with `outline` for its plan, from `low` to `high`, with the edges a little rounded.
pub fn prism(outline: &[Vec2], low: f32, high: f32, grow: f32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let n = outline.len();
    let middle = Vec2::new(-0.2, 0.1);
    let at = |i: usize, shrink: f32| {
        let (a, b, c) = (
            outline[(i + n - 1) % n],
            outline[i % n],
            outline[(i + 1) % n],
        );
        let out = |p: Vec2, q: Vec2| {
            let d = (q - p).normalize_or(Vec2::X);
            Vec2::new(-d.y, d.x)
        };
        let normal = (out(a, b) + out(b, c)).normalize_or(Vec2::X);
        let normal = if normal.dot(b - middle) < 0.0 {
            -normal
        } else {
            normal
        };
        (b + normal * (grow - shrink), normal)
    };
    let mut along = 0.0;
    // Sides: a bevel, the wall, a bevel.
    let rows = [
        (low, 0.012, -0.7),
        (low + 0.012, 0.0, 0.0),
        (high - 0.012, 0.0, 0.0),
        (high, 0.012, 0.7),
    ];
    for i in 0..=n {
        if i > 0 {
            along += outline[i % n].distance(outline[i - 1]);
        }
        for (y, shrink, lean) in rows {
            let (p, out) = at(i % n, shrink);
            let normal = Vec3::new(out.x, lean, out.y).normalize();
            mesh.vertices
                .push(Vertex::new([p.x, y, p.y], normal.to_array(), [along, -y]));
        }
    }
    for i in 0..n as u16 {
        for row in 0..3 {
            let a = i * 4 + row;
            face(&mut mesh, [a, a + 1, a + 5, a + 4]);
        }
    }
    for (y, normal) in [(low, Vec3::NEG_Y), (high, Vec3::Y)] {
        let base = mesh.vertices.len() as u16;
        let mut push = |p: Vec2| {
            mesh.vertices
                .push(Vertex::new([p.x, y, p.y], normal.to_array(), [p.x, p.y]));
        };
        push(middle);
        for i in 0..n {
            push(at(i, 0.012).0);
        }
        for i in 0..n as u16 {
            let (b, c) = (base + 1 + i, base + 1 + (i + 1) % n as u16);
            face(&mut mesh, [base, b, c, base]);
        }
    }
    mesh
}

/// Adds the quad (or, with its last corner the first, the triangle) facing its normals.
fn face(mesh: &mut MeshData, corners: [u16; 4]) {
    let p = |i: u16| Vec3::from(mesh.vertices[usize::from(i)].pos);
    let normal = Vec3::from(mesh.vertices[usize::from(corners[1])].normal);
    let [a, b, c, d] = corners;
    let front = (p(b) - p(a)).cross(p(c) - p(a)).dot(normal) >= 0.0;
    let mut add = |x: u16, y: u16, z: u16| {
        let order = if front { [x, y, z] } else { [x, z, y] };
        mesh.indices.extend(order);
    };
    add(a, b, c);
    if d != a {
        add(a, c, d);
    }
}

/// How many keys of ivory it has, and from one to the next.
const KEYS: usize = 45;
const PITCH: f32 = 1.27 / KEYS as f32;

/// How far across key `index` is.
fn key_at(index: usize) -> f32 {
    -0.635 + (index as f32 + 0.5) * PITCH
}

/// Key `index` in the space of the piano, `down` radians down. The one that plays by itself has a
/// node of its own.
fn key(index: usize, down: f32) -> Mat4 {
    let x = key_at(index);
    let size = if (x - LONE).abs() > PITCH * 0.5 {
        1.0
    } else {
        1e-3
    };
    Mat4::from_scale_rotation_translation(
        Vec3::splat(size),
        Quat::from_rotation_x(down),
        Vec3::new(x, 0.205, 0.597),
    )
}

/// How far down the waltz has key `index` just now: a bass on one, chords on two and three, and a
/// tune over them that runs up and down.
fn played(hotel: &Hotel, index: usize) -> f32 {
    let Some((beat, life)) = hotel.beat() else {
        return 0.0;
    };
    let down = |phase: f32| smooth(phase / 0.08) * (1.0 - smooth((phase - 0.45) / 0.4));
    let bar = beat as usize / 3;
    let low = 3 + (bar * 5) % 7;
    let hand = if (beat as usize).is_multiple_of(3) {
        index.abs_diff(low) < 2
    } else {
        let chord = 13 + (bar * 3) % 5;
        [chord, chord + 1, chord + 3, chord + 4].contains(&index)
    };
    let eighth = (beat * 2.0) as usize;
    let run = [0, 2, 4, 7, 9, 7, 5, 3, 6, 4, 2, 1][eighth % 12];
    let tune = index.abs_diff(28 + run + bar % 4) < 2;
    let left = if hand { down(beat.fract()) } else { 0.0 };
    let right = if tune {
        down((beat * 2.0).fract())
    } else {
        0.0
    };
    0.15 * left.max(right) * (0.4 + 0.6 * life)
}

/// Its nodes that move by themselves.
#[derive(Clone, Copy, Debug)]
pub struct Grand {
    pub lid: NodeId,
    pub key: NodeId,
    /// All the others of ivory.
    pub white: NodeId,
    /// The sling round it.
    pub sling: NodeId,
}

/// Builds it; `signs` has the maker's name and the music. Returns the item and what moves on it.
pub fn build(scene: &mut Scene, stuff: &Stuff, signs: StandardMaterial) -> (Item, Grand) {
    // The red of old lacquer: next to black, until a lamp finds it.
    let lacquer = plain(0x420605, 0.14, 0.0).with_clearcoat(1.0, 0.03);
    let brass = stuff.metal(0xd2a550, 0.2);
    let ivory = plain(0xb5afa0, 0.22, 0.0);
    let home = Pose3::new(PERCH, Quat::IDENTITY);
    let flat = Quat::IDENTITY;

    let case = case().spawn(scene, lacquer, "piano", home);
    let metal = brasses().spawn(scene, brass, "piano-brass", home);

    let mut black = Parts::new();
    let pitch = PITCH;
    for k in 0..KEYS {
        let x = key_at(k);
        if !matches!(k % 7, 2 | 6) {
            black.slab(
                Vec3::new(pitch * 0.5, 0.026, 0.092),
                0.004,
                Vec3::new(x + pitch * 0.5, 0.224, 0.64),
                flat,
            );
        }
    }
    // Felt under the fallboard, and black between the keys.
    black.cuboid(
        Vec3::new(1.29, 0.02, 0.17),
        Vec3::new(0.0, 0.183, 0.665),
        flat,
    );
    // Every key of ivory for itself: they play without anybody.
    let mut one = Parts::new();
    one.block(
        Vec3::new(pitch - 0.0022, 0.022, 0.15),
        0.002,
        Vec3::Z * 0.075,
        flat,
    );
    let there = Mat4::from_rotation_translation(home.rotation, home.position);
    let white: Vec<Mat4> = (0..KEYS).map(|k| there * key(k, 0.0)).collect();
    let white = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(one.mesh()), ivory, white)
            .with_name("piano-keys")
            .with_cast_shadow(false)
            .with_frustum_culled(false),
    );
    let black = black.spawn(scene, plain(0x121112, 0.3, 0.0), "piano-sharps", home);
    things::unshadowed(scene, black);

    let mut prints = Parts::new();
    let lean = Quat::from_rotation_x(-0.2);
    prints
        .card(
            Vec3::new(0.0, 0.305, 0.5835),
            Vec3::X * 0.4,
            Vec3::Y * 0.09,
            [0.75, 0.5, 1.0, 0.5625],
        )
        .card(
            Vec3::new(-0.02, 0.555, 0.424),
            Vec3::X * 0.36,
            lean * Vec3::Y * 0.25,
            [0.75, 0.5625, 1.0, 0.75],
        );
    // Paper under a follow spot would be a hole in the picture.
    let prints = prints.spawn(scene, signs.with_color_hex(0x9c988f), "piano-prints", home);
    things::unshadowed(scene, prints);

    let x = -0.635 + ((LONE + 0.635) / pitch).floor() * pitch + pitch * 0.5;
    let mut lone = Parts::new();
    lone.block(
        Vec3::new(pitch - 0.0022, 0.022, 0.15),
        0.002,
        Vec3::new(x, 0.0, 0.075),
        flat,
    );
    let key = lone.spawn(scene, plain(0xc22a1e, 0.25, 0.0), "piano-lone-key", home);
    let mut lid = Parts::new();
    lid.add(
        &prism(&outline(LID), 0.0, 0.026, 0.02),
        Mat4::from_translation(Vec3::X * 0.72),
    );
    let lid = lid.spawn(scene, lacquer, "piano-lid", home);

    let hemp = stuff.matt(0x8f7444);
    let mut sling = Parts::new();
    let ring = Vec3::Y * 1.05;
    for (x, z) in [
        (-0.5_f32, 0.42_f32),
        (0.5, 0.42),
        (-0.5, -0.42),
        (0.16, -0.42),
    ] {
        let foot = Vec3::new(x, 0.1, z);
        sling.rod(foot, ring, 0.013, 6);
    }
    sling
        .rod(
            Vec3::new(-0.74, 0.09, 0.42),
            Vec3::new(0.74, 0.09, 0.42),
            0.016,
            6,
        )
        .rod(
            Vec3::new(-0.74, 0.09, -0.42),
            Vec3::new(0.3, 0.09, -0.42),
            0.016,
            6,
        )
        .egg(Vec3::new(0.035, 0.07, 0.035), ring, flat);
    let sling = sling.spawn(scene, hemp, "piano-sling", home);

    let item = Item {
        name: "grand piano",
        parts: vec![case, metal, black, prints],
        half: HALF,
        home,
        mass: 480.0,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    };
    let grand = Grand {
        lid,
        key,
        white,
        sling,
    };
    (item, grand)
}

/// Everything of it that is lacquered and does not move.
fn case() -> Parts {
    let flat = Quat::IDENTITY;
    let shape = outline(FRONT);
    let mut case = Parts::new();
    case.add(&prism(&shape, CASE.0, CASE.1, 0.0), Mat4::IDENTITY);
    case.add(
        &prism(&shape, CASE.0 - 0.03, CASE.0 + 0.02, 0.012),
        Mat4::IDENTITY,
    );
    // The rim stands over the frame, and catches the light all the way round.
    let mut rim: Vec<Vec3> = (outline(LID).iter())
        .map(|p| Vec3::new(p.x * 0.988, CASE.1 + 0.002, p.y * 0.988))
        .collect();
    rim.push(rim[0]);
    case.bent(&rim, 0.014, 6);
    // The key bed, the slip in front of the keys, and the arms at both ends of them.
    case.block(
        Vec3::new(1.44, 0.075, 0.24),
        0.014,
        Vec3::new(0.0, 0.135, 0.655),
        flat,
    );
    case.block(
        Vec3::new(1.31, 0.04, 0.02),
        0.007,
        Vec3::new(0.0, 0.19, 0.757),
        flat,
    );
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.684;
        case.sheet(12, 8, |u, v| {
            // An arm from the side: it comes down from the rim in one long curve and rolls up.
            let z = 0.545 + 0.225 * v;
            let top = 0.40 - 0.155 * super::fall::smooth((v - 0.05) / 0.75);
            let round = (1.0 - ((v - 0.9).max(0.0) / 0.1).powi(2)).max(0.0).sqrt();
            let (low, high) = (0.12, 0.12 + (top - 0.12) * round);
            let a = -u * std::f32::consts::TAU;
            let across = (a.cos() * 1.5).clamp(-1.0, 1.0) * 0.038;
            let up = (a.sin() * 1.5).clamp(-1.0, 1.0) * 0.5 + 0.5;
            (Vec3::new(x + across, low + (high - low) * up, z), [z, up])
        });
        case.rod(
            Vec3::new(x - 0.041, 0.222, 0.742),
            Vec3::new(x + 0.041, 0.222, 0.742),
            0.034,
            16,
        );
    }
    // The fallboard, up, and the front board it leans on.
    case.block(
        Vec3::new(1.3, 0.17, 0.02),
        0.008,
        Vec3::new(0.0, 0.31, 0.571),
        flat,
    );
    // The desk for the music, with a scroll at either end and a lip for the sheets.
    let lean = Quat::from_rotation_x(-0.2);
    let desk = Vec3::new(0.0, 0.53, 0.405);
    case.block(Vec3::new(0.62, 0.25, 0.016), 0.006, desk, lean)
        .block(
            Vec3::new(0.84, 0.022, 0.05),
            0.008,
            Vec3::new(0.0, 0.413, 0.445),
            flat,
        );
    for side in [-1.0_f32, 1.0] {
        case.block(
            Vec3::new(0.12, 0.16, 0.015),
            0.006,
            desk + Vec3::new(side * 0.355, -0.045, 0.009),
            lean,
        );
        let at = desk + Vec3::new(side * 0.36, 0.045, -0.009);
        case.rod(at - Vec3::Z * 0.012, at + Vec3::Z * 0.012, 0.05, 18);
    }
    for at in LEGS {
        case.block(Vec3::new(0.16, 0.12, 0.16), 0.02, at + Vec3::Y * 0.04, flat)
            .turned(
                &[
                    (0.028, -0.44),
                    (0.04, -0.42),
                    (0.032, -0.38),
                    (0.05, -0.32),
                    (0.036, -0.24),
                    (0.062, -0.12),
                    (0.075, -0.03),
                    (0.06, 0.0),
                ],
                20,
                at,
                flat,
            );
    }
    // The lyre with the pedals.
    for side in [-1.0_f32, 1.0] {
        case.bent(
            &[
                Vec3::new(side * 0.05, 0.06, 0.42),
                Vec3::new(side * 0.12, -0.08, 0.43),
                Vec3::new(side * 0.06, -0.26, 0.44),
                Vec3::new(side * 0.09, -0.37, 0.44),
            ],
            0.014,
            10,
        );
    }
    case.block(
        Vec3::new(0.3, 0.05, 0.14),
        0.016,
        Vec3::new(0.0, -0.39, 0.44),
        flat,
    );
    case
}

/// Where its legs are.
const LEGS: [Vec3; 3] = [
    Vec3::new(-0.58, 0.0, 0.5),
    Vec3::new(0.58, 0.0, 0.5),
    Vec3::new(-0.38, 0.0, -0.5),
];

/// Its castors, pedals, hinges, and the frame with the strings under the lid.
fn brasses() -> Parts {
    let flat = Quat::IDENTITY;
    let mut metal = Parts::new();
    for leg in LEGS {
        let at = leg - Vec3::Y * 0.462;
        metal
            .rod(at - Vec3::X * 0.016, at + Vec3::X * 0.016, 0.036, 18)
            .turned(
                &[(0.018, 0.02), (0.036, 0.03), (0.034, 0.075), (0.04, 0.085)],
                16,
                at,
                flat,
            );
        for side in [-0.022_f32, 0.022] {
            metal.block(
                Vec3::new(0.007, 0.055, 0.03),
                0.002,
                at + Vec3::new(side, 0.012, 0.0),
                flat,
            );
        }
    }
    for x in [-0.07_f32, 0.0, 0.07] {
        metal.block(
            Vec3::new(0.03, 0.012, 0.15),
            0.005,
            Vec3::new(x, -0.40, 0.56),
            Quat::from_rotation_x(0.1),
        );
    }
    metal.block(
        Vec3::new(1.28, 0.007, 0.012),
        0.002,
        Vec3::new(0.0, 0.398, 0.578),
        flat,
    );
    for k in 0..3 {
        // The hinges of the lid.
        let z = -0.28 + 0.24 * k as f32;
        metal.block(
            Vec3::new(0.02, 0.016, 0.09),
            0.004,
            Vec3::new(-0.722, 0.41, z),
            flat,
        );
    }
    frame(&mut metal, 6);
    metal
}

/// The iron frame, gilded, with its struts and strings that have `sides` sides; the case is under it.
pub fn frame(metal: &mut Parts, sides: u32) {
    metal.add(
        &prism(&outline(LID - 0.02), CASE.1 - 0.01, CASE.1 + 0.003, -0.04),
        Mat4::IDENTITY,
    );
    let y = CASE.1 + 0.012;
    // How far back the frame reaches at `x`.
    let tail = |x: f32| -0.66 + 0.80 * super::fall::smooth((x + 0.1) / 0.8);
    for k in 0..5_u8 {
        let x = -0.56 + 0.25 * f32::from(k);
        metal.rod(
            Vec3::new(x, y, LID - 0.04),
            Vec3::new(x - 0.06, y, tail(x - 0.06) + 0.04),
            0.011,
            sides,
        );
    }
    for k in 0..26_u8 {
        let x = -0.62 + 0.048 * f32::from(k);
        metal.rod(
            Vec3::new(x, y - 0.002, LID - 0.05),
            Vec3::new(x - 0.03, y - 0.002, tail(x - 0.03) + 0.08),
            0.0022,
            3,
        );
    }
    metal.bent(
        &[
            Vec3::new(-0.62, y + 0.006, 0.02),
            Vec3::new(-0.3, y + 0.006, -0.02),
            Vec3::new(0.1, y + 0.006, 0.08),
            Vec3::new(0.6, y + 0.006, 0.19),
        ],
        0.012,
        sides,
    );
}

impl Grand {
    /// Moves the lid and the key by what the piano is about. Everything else of it is an item's.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let pose = hotel.piano_at;
        // What weighs nothing does not stay shut.
        let floats = 0.62 + 0.05 * (hotel.time * 0.9).sin();
        let open = match hotel.piano {
            // Any weight at all, and it starts to close.
            Piano::Hangs => floats * (1.0 - 0.6 * hotel.sinks),
            Piano::Falls { t, .. } if slung(hotel) => 0.1 + 0.05 * (t * 5.0).sin(),
            Piano::Falls { t, .. } => {
                // It flaps.
                let k = (t / 0.8).min(1.0);
                k * (0.42 + 0.34 * (t * 7.0).sin())
            }
            Piano::Landed => 0.62,
            // In time, and wide on every first.
            _ => hotel.beat().map_or(0.04, |(beat, life)| {
                let first = if (beat as u32).is_multiple_of(3) {
                    0.5
                } else {
                    0.24
                };
                0.04 + first * life * (beat.fract() * PI).sin()
            }),
        };
        let mut put = |node: NodeId, at: Vec3, turn: Quat| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(pose.position + pose.rotation * at);
                node.set_rotation(pose.rotation * turn);
            }
        };
        put(
            self.lid,
            Vec3::new(-0.72, CASE.1 + 0.004, 0.0),
            Quat::from_rotation_z(open.max(0.0)),
        );
        let down = match hotel.piano {
            Piano::Hangs => lone_key(hotel.time),
            _ => 0.0,
        };
        put(
            self.key,
            Vec3::new(0.0, 0.205, 0.597),
            Quat::from_rotation_x(0.085 * down),
        );
        if let Some(mesh) = scene.instanced_mesh_mut(self.white) {
            let there = Mat4::from_rotation_translation(pose.rotation, pose.position);
            mesh.refit_matrices(|index, matrix| {
                *matrix = there * key(index, played(hotel, index));
            });
        }
        scene.set_visible(self.sling, hotel.year == Year::Film && slung(hotel));
        if let Some(mut node) = scene.node_mut_by_id(self.sling) {
            node.set_position(pose.position);
            node.set_rotation(pose.rotation);
        }
    }
}
