//! What leads to the pot: somebody waters it who has nothing to water yet, a label says what it is
//! for, and beside the post of the bucket a sunflower shows what a little colour does.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::cast::GARDENER;
use super::kit::{Kind, Set, Skin, When, hash};
use super::plan::{FLOWER, HOLLOW};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{self, Stuff};
use crate::zone::Collider;

const FLAT: Quat = Quat::IDENTITY;

/// Where whoever waters the pot stands: behind it, for whoever comes in.
pub const STANDS: Vec3 = Vec3::new(-4.12, 0.0, 0.12);
/// Where they hold the can to.
pub const REACHES: Vec3 = Vec3::new(HOLLOW.x - 0.35, 1.32, HOLLOW.z - 0.06);
/// The label beside the pot: its middle, how large it is, and who it is for.
pub const LABEL: Vec3 = Vec3::new(-2.2, 1.02, -0.2);
const LABEL_SIZE: Vec2 = Vec2::new(0.99, 0.33);
const READER: Vec3 = Vec3::new(0.0, 1.9, 4.6);

/// The lower and the upper length of the sunflower, from where it is rooted.
const ROOT: f32 = 0.24;
const LOWER: f32 = 0.52;
const UPPER: f32 = FLOWER.y - ROOT - LOWER;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Whoever waters the pot is not to be walked through.
pub fn body() -> Collider {
    Collider::cylinder(STANDS, 0.3, 1.8)
}

/// The turn that shows the label to who it is for.
fn label() -> Quat {
    let out = (READER - LABEL).normalize();
    Quat::from_rotation_y(out.x.atan2(out.z)) * Quat::from_rotation_x(-out.y.asin())
}

/// The picture on the label.
pub fn picture(p: &mut Parts) {
    // On both sides, for whoever comes from the bar.
    for side in [1.0_f32, -1.0] {
        let turn = label();
        let out = turn * Vec3::Z * (0.012 * side);
        p.card(
            LABEL + out,
            turn * Vec3::X * (LABEL_SIZE.x * side),
            turn * Vec3::Y * LABEL_SIZE.y,
            [0.004, 0.004, 0.746, 0.246],
        );
    }
}

/// What does not move: the board and the stake of the label, and the flower pot by the post.
pub fn build(set: &mut Set) {
    let turn = label();
    let mut place = set.at(Mat4::IDENTITY, Kind::Prop, When::Both);
    place.of(Skin::Wood, |p| {
        let size = v(LABEL_SIZE.x + 0.04, LABEL_SIZE.y + 0.04, 0.02);
        p.slab(size, 0.006, LABEL, turn);
        for side in [-0.36_f32, 0.36] {
            let top = LABEL + turn * v(side, -0.14, 0.0);
            p.rod(top.with_y(0.0), top, 0.014, 8);
        }
    });
    let foot = FLOWER.with_y(0.0);
    place.of(Skin::Marble, |p| {
        p.turned(
            &[
                (0.001, 0.0),
                (0.11, 0.0),
                (0.15, 0.22),
                (0.175, 0.222),
                (0.18, 0.275),
                (0.158, 0.278),
                (0.15, 0.235),
            ],
            30,
            foot,
            FLAT,
        );
    });
    place.of(Skin::Soil, |p| {
        p.turned(
            &[(0.152, 0.24), (0.08, 0.25), (0.001, 0.253)],
            20,
            foot,
            FLAT,
        );
    });
    set.solid.push(Collider::cylinder(foot, 0.18, 0.3));
    // What is left of it today, unless somebody helps it.
    let mut dry = set.at(Mat4::from_translation(foot), Kind::Prop, When::Today);
    dry.of(Skin::Bark, |p| {
        p.bent(
            &[
                v(0.0, ROOT, 0.0),
                v(0.02, 0.5, 0.0),
                v(-0.02, 0.62, 0.05),
                v(-0.05, 0.5, 0.14),
            ],
            0.009,
            7,
        );
    });
}

/// A leaf like a heart from `at` along `way`, hanging down at its tip.
fn leaf(p: &mut Parts, at: Vec3, way: Vec3, long: f32) {
    let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
    p.sheet(5, 8, |u, w| {
        let wide =
            (w * std::f32::consts::PI).sin().max(0.0).powf(0.7) * (1.0 - 0.45 * w) * long * 0.42;
        let across = u * 2.0 - 1.0;
        let mid = at + way * (long * w) - Vec3::Y * (long * 0.55 * w * w);
        let fold = Vec3::Y * (across.abs() * wide * 0.35);
        (mid + side * (across * wide) + fold, [u, w])
    });
}

/// The petals of a sunflower that looks along `turn * Z` at `at`, `size` from its middle to a tip.
fn petals(p: &mut Parts, at: Vec3, turn: Quat, size: f32, salt: u32) {
    for ring in 0..2_u32 {
        let count = 17;
        for k in 0..count {
            let a = (k as f32 + 0.5 * ring as f32) / count as f32 * TAU;
            let long = size * (0.92 + 0.14 * hash(k + ring * 40, salt));
            let out = v(a.cos(), a.sin(), 0.0);
            let side = v(-a.sin(), a.cos(), 0.0);
            let back = -0.10 * ring as f32 + 0.10 * hash(k, salt + 7);
            p.sheet(2, 5, |u, w| {
                let wide =
                    size * 0.15 * (0.35 + (w * 2.7).sin().max(0.0) * 0.75) * (1.0 - w.powi(4));
                let own = out * (size * 0.34 + (long - size * 0.34) * w)
                    + side * ((u * 2.0 - 1.0) * wide)
                    + Vec3::Z * (size * (back * w - 0.18 * w * w + 0.03));
                (at + turn * own, [u, w])
            });
        }
    }
}

/// The dark middle of it.
fn face(p: &mut Parts, at: Vec3, turn: Quat, size: f32) {
    let profile = [
        (0.40, -0.05),
        (0.43, 0.0),
        (0.40, 0.07),
        (0.22, 0.10),
        (0.001, 0.08),
    ];
    let profile = profile.map(|(r, y): (f32, f32)| (r * size, y * size));
    let up = Quat::from_rotation_arc(Vec3::Y, Vec3::Z);
    p.turned(&profile, 26, at, turn * up);
}

/// What moves there.
#[derive(Clone, Debug)]
pub struct Garden {
    /// The lower stem with its leaves, the upper one, the petals and the face.
    flower: [NodeId; 4],
    can: NodeId,
    water: NodeId,
    /// What has become of the flower by today.
    pub family: Vec<NodeId>,
}

/// Builds it.
pub fn garden(scene: &mut Scene, stuff: &Stuff, leaf_of: StandardMaterial) -> Garden {
    let green = stuff.matt(0x4e7a2c).with_double_sided(true);
    let yellow = plain(0xc08410, 0.62, 0.0).with_double_sided(true);
    let brown = plain(0x2c190c, 0.95, 0.0);
    let foot = FLOWER.with_y(ROOT);
    let origin = Pose3::new(Vec3::ZERO, FLAT);

    let mut lower = Parts::new();
    lower.cone(Vec3::ZERO, Vec3::Y * LOWER, 0.013, 0.011, 8);
    leaf(
        &mut lower,
        Vec3::Y * 0.16,
        v(0.8, 0.5, 0.3).normalize(),
        0.24,
    );
    leaf(
        &mut lower,
        Vec3::Y * 0.30,
        v(-0.7, 0.55, 0.45).normalize(),
        0.21,
    );
    let mut upper = Parts::new();
    upper.cone(Vec3::ZERO, Vec3::Y * UPPER, 0.011, 0.008, 8);
    upper.bead(0.012, Vec3::ZERO, FLAT);
    leaf(
        &mut upper,
        Vec3::Y * 0.1,
        v(0.4, 0.6, -0.7).normalize(),
        0.17,
    );
    // The head looks along Z when it is up.
    let (mut crown, mut eye) = (Parts::new(), Parts::new());
    let neck = v(0.0, 0.0, 0.035);
    petals(&mut crown, neck, FLAT, 0.165, 90);
    face(&mut eye, neck, FLAT, 0.165);
    eye.bead(0.02, v(0.0, 0.0, 0.005), FLAT);
    let flower = [
        lower.spawn(scene, green, "sunflower-stem", Pose3::new(foot, FLAT)),
        upper.spawn(scene, green, "sunflower-neck", origin),
        crown.spawn(scene, yellow, "sunflower-petals", origin),
        eye.spawn(scene, brown, "sunflower-face", origin),
    ];

    let mut can = Parts::new();
    // Its handle is where the glove is, and its spout to the front, which is -Z.
    can.turned(
        &[
            (0.001, -0.30),
            (0.088, -0.30),
            (0.09, -0.29),
            (0.084, -0.13),
            (0.088, -0.12),
            (0.07, -0.115),
            (0.03, -0.10),
        ],
        26,
        Vec3::ZERO,
        FLAT,
    )
    .bent(
        &[
            v(0.0, -0.13, 0.075),
            v(0.0, -0.02, 0.10),
            v(0.0, 0.0, 0.0),
            v(0.0, -0.05, -0.07),
            v(0.0, -0.12, -0.075),
        ],
        0.008,
        8,
    )
    .cone(v(0.0, -0.25, -0.07), v(0.0, -0.08, -0.31), 0.022, 0.012, 12)
    .cone(
        v(0.0, -0.08, -0.31),
        v(0.0, -0.055, -0.345),
        0.014,
        0.038,
        16,
    );
    let can = can.spawn(scene, stuff.paint(0x3f6b52), "watering-can", origin);

    // Grey water does not know where down is either: it comes out in beads that hang about.
    let mut water = Parts::new();
    for k in 0..26_u32 {
        let h = |s: u32| hash(k, 3300 + s);
        let out = 0.36 * h(1).sqrt();
        let a = h(2) * TAU;
        let at = v(a.cos() * out, 0.10 + 0.52 * h(3), a.sin() * out);
        let size = 0.008 + 0.017 * h(4) * h(4);
        water.egg(v(size, size * 1.12, size), at, FLAT);
    }
    let water = water.spawn(scene, plain(0xc4d2d8, 0.08, 0.0), "water-beads", origin);
    things::unshadowed(scene, water);

    // Ninety years on it is a thicket behind the post, and leaves the bucket free.
    let (mut stems, mut heads, mut faces) = (Parts::new(), Parts::new(), Parts::new());
    let ground = FLOWER.with_y(0.0);
    for k in 0..11_u32 {
        let h = |s: u32| hash(k, 3400 + s);
        let root = ground + v(-0.12 + 1.25 * h(1), 0.0, -0.75 + 0.85 * h(2));
        let high = 1.05 + 1.15 * h(3);
        let lean = v(0.25 * (h(4) - 0.4), 0.0, 0.18 * h(5));
        let top = root + lean + Vec3::Y * high;
        stems.bent(
            &[
                root,
                root + lean * 0.2 + Vec3::Y * high * 0.5,
                top - Vec3::Y * 0.05,
                top + v(0.0, 0.0, 0.03),
            ],
            0.013,
            7,
        );
        for n in 0..5_u32 {
            let t = 0.2 + 0.14 * n as f32;
            let a = n as f32 * 2.4 + h(6) * TAU;
            let at = root.lerp(top, t).with_y(high * t) + lean * (0.0 - 0.3 * t);
            leaf(
                &mut stems,
                at,
                v(a.cos(), 0.55, a.sin()).normalize(),
                0.3 - 0.03 * n as f32,
            );
        }
        // They all look at who comes in.
        let turn = Quat::from_rotation_y(-0.5 + 0.5 * (h(7) - 0.5))
            * Quat::from_rotation_x(0.1 + 0.3 * h(8));
        let size = 0.15 + 0.05 * h(9);
        petals(
            &mut heads,
            top + turn * v(0.0, 0.0, 0.05),
            turn,
            size,
            100 + k,
        );
        face(&mut faces, top + turn * v(0.0, 0.0, 0.05), turn, size);
    }
    let family = vec![
        stems.spawn(scene, leaf_of, "sunflowers", origin),
        heads.spawn(scene, yellow, "sunflowers-petals", origin),
        faces.spawn(scene, brown, "sunflowers-faces", origin),
    ];
    Garden {
        flower,
        can,
        water,
        family,
    }
}

impl Garden {
    /// What there is only in 1936.
    pub fn film(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.flower.iter().copied()).chain([self.can, self.water])
    }

    /// The sunflower.
    pub fn flower(&self) -> Vec<NodeId> {
        self.flower.to_vec()
    }

    /// Puts everything where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        if hotel.year != Year::Film {
            return;
        }
        let mut put = |node: NodeId, at: Vec3, turn: Quat| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(at);
                node.set_rotation(turn);
            }
        };
        // It hangs over to the front, where whoever has the bucket sees the top of its head.
        let down = 1.0 - hotel.stem.x.clamp(-0.1, 1.15);
        let sway = 0.03 * (hotel.time * 0.9).sin();
        let foot = FLOWER.with_y(ROOT);
        let one =
            Quat::from_rotation_z(-0.16 * down + sway * 0.5) * Quat::from_rotation_x(0.22 * down);
        let two = one * Quat::from_rotation_x(1.45 * down) * Quat::from_rotation_z(sway);
        let head = two * Quat::from_rotation_x(-0.18 + 1.25 * down);
        let knee = foot + one * Vec3::Y * LOWER;
        let neck = knee + two * Vec3::Y * UPPER;
        put(self.flower[0], foot, one);
        put(self.flower[1], knee, two);
        put(self.flower[2], neck, head);
        put(self.flower[3], neck, head);
        // The can hangs from the glove and is tipped over and over again.
        let palm = hotel.guests[GARDENER].posture().palm;
        let way = (HOLLOW - palm).with_y(0.0).normalize_or(Vec3::X);
        let tip = 0.42 + 0.12 * (hotel.time * 1.1).sin();
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way) * Quat::from_rotation_x(-tip);
        put(self.can, palm, turn);
        let bob = Vec3::Y * (0.03 * (hotel.time * 0.8).sin() + 0.06);
        put(
            self.water,
            HOLLOW + bob,
            Quat::from_rotation_y(hotel.time * 0.11),
        );
    }
}
