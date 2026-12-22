//! The grand piano: half a ton of black lacquer that weighs nothing until somebody gives it colour.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::PERCH;
use super::slab::Slab;
use super::state::{Hotel, Piano, lone_key};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{self, Stuff};

/// Half its size: across the keys, high, and from the keys to the tail.
pub const HALF: Vec3 = Vec3::new(0.74, 0.5, 0.76);
/// The bottom and the top of the case.
const CASE: (f32, f32) = (0.1, 0.4);
/// The key that plays by itself.
const LONE: f32 = 0.19;

/// The outline of the case from above, from the bass end of the keys round the tail.
fn outline() -> Vec<Vec2> {
    let mut points = vec![Vec2::new(-0.72, 0.75), Vec2::new(-0.72, -0.35)];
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
    points.push(Vec2::new(0.72, 0.75));
    points
}

/// A solid with `outline` for its plan, from `low` to `high`, with the edges a little rounded.
fn prism(outline: &[Vec2], low: f32, high: f32, grow: f32) -> MeshData {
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

/// Its nodes that move by themselves.
#[derive(Clone, Copy, Debug)]
pub struct Grand {
    pub lid: NodeId,
    pub key: NodeId,
}

/// Builds it. Returns the item and what moves on it.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> (Item, Grand) {
    // Red as a fire engine, which nobody would know who only saw the film.
    let lacquer = plain(0x6e0f0a, 0.2, 0.0).with_clearcoat(1.0, 0.05);
    let brass = stuff.metal(0xd2a550, 0.22);
    let ivory = plain(0xeee9dc, 0.25, 0.0);
    let home = Pose3::new(PERCH, Quat::IDENTITY);
    let shape = outline();
    let flat = Quat::IDENTITY;

    let mut case = Parts::new();
    case.add(&prism(&shape, CASE.0, CASE.1, 0.0), Mat4::IDENTITY);
    case.add(
        &prism(&shape, CASE.0 - 0.03, CASE.0 + 0.02, 0.012),
        Mat4::IDENTITY,
    );
    // The key bed with its cheeks, in front of the case.
    case.block(
        Vec3::new(1.44, 0.09, 0.2),
        0.012,
        Vec3::new(0.0, 0.145, 0.68),
        flat,
    );
    for side in [-1.0_f32, 1.0] {
        case.block(
            Vec3::new(0.075, 0.17, 0.24),
            0.03,
            Vec3::new(side * 0.69, 0.22, 0.68),
            flat,
        );
    }
    case.block(
        Vec3::new(1.3, 0.13, 0.018),
        0.008,
        Vec3::new(0.0, 0.31, 0.585),
        flat,
    );
    // The desk for the music, up.
    case.block(
        Vec3::new(0.72, 0.24, 0.016),
        0.006,
        Vec3::new(0.0, 0.53, 0.33),
        Quat::from_rotation_x(-0.28),
    );
    for at in [
        Vec3::new(-0.58, 0.0, 0.52),
        Vec3::new(0.58, 0.0, 0.52),
        Vec3::new(-0.38, 0.0, -0.5),
    ] {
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
    let case = case.spawn(scene, lacquer, "piano", home);

    let mut metal = Parts::new();
    for at in [
        Vec3::new(-0.58, -0.47, 0.52),
        Vec3::new(0.58, -0.47, 0.52),
        Vec3::new(-0.38, -0.47, -0.5),
    ] {
        metal.rod(at - Vec3::X * 0.014, at + Vec3::X * 0.014, 0.03, 18);
        metal.rod(at, at + Vec3::Y * 0.04, 0.012, 8);
    }
    for x in [-0.07_f32, 0.0, 0.07] {
        metal.block(
            Vec3::new(0.026, 0.01, 0.13),
            0.004,
            Vec3::new(x, -0.40, 0.55),
            Quat::from_rotation_x(0.1),
        );
    }
    metal.block(
        Vec3::new(1.28, 0.006, 0.012),
        0.002,
        Vec3::new(0.0, 0.378, 0.592),
        flat,
    );
    for k in 0..3 {
        // The hinges of the lid.
        let z = -0.2 + 0.32 * k as f32;
        metal.block(
            Vec3::new(0.02, 0.016, 0.09),
            0.004,
            Vec3::new(-0.722, 0.41, z),
            flat,
        );
    }
    // The frame and its struts, for when the lid is up.
    metal.add(
        &prism(&shape, CASE.1 - 0.01, CASE.1 + 0.003, -0.07),
        Mat4::IDENTITY,
    );
    for k in 0..5_u8 {
        let x = -0.5 + 0.22 * f32::from(k);
        let tail = -0.62 + 0.13 * f32::from(k);
        metal.rod(
            Vec3::new(x, CASE.1 + 0.004, 0.34),
            Vec3::new(x - 0.05, CASE.1 + 0.004, tail),
            0.009,
            6,
        );
    }
    let metal = metal.spawn(scene, brass, "piano-brass", home);

    let (mut white, mut black) = (Parts::new(), Parts::new());
    let keys = 45;
    let pitch = 1.27 / keys as f32;
    for k in 0..keys {
        let x = -0.635 + (k as f32 + 0.5) * pitch;
        if (x - LONE).abs() > pitch * 0.5 {
            white.slab(
                Vec3::new(pitch - 0.0016, 0.022, 0.135),
                0.002,
                Vec3::new(x, 0.205, 0.665),
                flat,
            );
        }
        if !matches!(k % 7, 2 | 6) {
            black.slab(
                Vec3::new(pitch * 0.5, 0.022, 0.085),
                0.004,
                Vec3::new(x + pitch * 0.5, 0.222, 0.64),
                flat,
            );
        }
    }
    let white = white.spawn(scene, ivory, "piano-keys", home);
    things::unshadowed(scene, white);
    let black = black.spawn(scene, plain(0x121112, 0.3, 0.0), "piano-sharps", home);
    things::unshadowed(scene, black);

    let x = -0.635 + ((LONE + 0.635) / pitch).floor() * pitch + pitch * 0.5;
    let mut lone = Parts::new();
    lone.block(
        Vec3::new(pitch - 0.0016, 0.022, 0.135),
        0.002,
        Vec3::new(x, 0.0, 0.0675),
        flat,
    );
    let key = lone.spawn(scene, plain(0xc22a1e, 0.25, 0.0), "piano-lone-key", home);
    let mut lid = Parts::new();
    lid.add(
        &prism(&shape, 0.0, 0.026, 0.02),
        Mat4::from_translation(Vec3::X * 0.72),
    );
    let lid = lid.spawn(scene, lacquer, "piano-lid", home);
    let item = Item {
        name: "grand piano",
        parts: vec![case, metal, white, black],
        half: HALF,
        home,
        mass: 480.0,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    };
    (item, Grand { lid, key })
}

impl Grand {
    /// Moves the lid and the key by what the piano is about. Everything else of it is an item's.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let pose = hotel.piano_at;
        let open = match hotel.piano {
            Piano::Falls { t, .. } => {
                // It flaps.
                let k = (t / 0.8).min(1.0);
                k * (0.42 + 0.34 * (t * 7.0).sin())
            }
            Piano::Landed => 0.62,
            Piano::Rests { .. } => 0.04,
            _ => 0.0,
        };
        let mut put = |node: NodeId, at: Vec3, turn: Quat| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(pose.position + pose.rotation * at);
                node.set_rotation(pose.rotation * turn);
            }
        };
        put(
            self.lid,
            Vec3::new(-0.72, CASE.1 + 0.002, 0.0),
            Quat::from_rotation_z(open.max(0.0)),
        );
        let down = match hotel.piano {
            Piano::Hangs => lone_key(hotel.time),
            _ => 0.0,
        };
        put(
            self.key,
            Vec3::new(0.0, 0.205, 0.5975),
            Quat::from_rotation_x(0.085 * down),
        );
    }
}
