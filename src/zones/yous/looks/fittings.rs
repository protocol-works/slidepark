//! What is worked in the bathhouse: the wheel with its chain and counterweight, the shutter, the bowl, the bridge on
//! its ropes, the iris, the great lamps, the plates and the taps.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::{Mats, Of};
use super::{Works, put};
use crate::interact::kit::{Parts, plain};
use crate::zones::yous::plan::{
    self, BASKET, BOWL, BRIDGE, CAGE, IRIS, ISLAND, LAMP, LAMPS, MOAT, PLATE, SILL, Side, WHEEL,
};
use crate::zones::yous::state::{RINGS, Time, Yous};

/// The way of the chain, from the counterweight over two pulleys to the shutter's upper edge; how far apart its links
/// are, and how many there are.
const LINK: f32 = 0.085;
const LINKS: usize = 190;
/// How high the posts of the bridge are.
const POST: f32 = 2.5;
/// How far the shutter rises.
const RISES: f32 = 2.42;
const BLADES: usize = 10;

pub struct Fittings {
    shutter: NodeId,
    edge: NodeId,
    weight: NodeId,
    links: NodeId,
    wheel: NodeId,
    bridge: NodeId,
    bowl: NodeId,
    blades: NodeId,
    lamps: [NodeId; 3],
    plates: [NodeId; 3],
    pour: NodeId,
    ring: NodeId,
    splash: NodeId,
    ropes: [NodeId; 2],
    /// How far each of the plates has given way, `0.0..=1.0`, and when that was.
    gives: [f32; 3],
    then: f32,
    /// What the player touches, to be outlined: the wheel and the three taps.
    pub handles: [NodeId; 4],
}

/// A light that is on or off, in the colour of `side`.
fn glow(side: Side, on: bool) -> StandardMaterial {
    plain(side.colour(), 0.18, 0.0)
        .with_clearcoat(0.8, 0.05)
        .with_rim(0.05)
        .with_emissive(if on { 3.2 } else { 0.03 })
}

/// The chain's way, for a shutter that is `up` by so much of its rise.
fn chain(up: f32) -> [Vec3; 4] {
    let [x, _, z] = WHEEL;
    let shutter = plan::shutter();
    let across = shutter.centre().y;
    let weight = Side::Pink.lies(x - 0.62, 2.72 - up * 2.1, z - 0.30);
    [
        weight,
        Side::Pink.lies(x - 0.62, 3.55, z - 0.30),
        Vec3::new(-3.55, across, CAGE.4 - 0.03),
        Vec3::new(shutter.high.x + up * RISES, across, CAGE.4 - 0.06),
    ]
}

impl Fittings {
    pub fn new(works: &mut Works<'_>, m: &Mats) -> Self {
        let shutter = shutter(works, m);
        let mut edge = Parts::new();
        let door = plan::shutter();
        edge.cuboid(
            Vec3::new(0.018, door.size().y - 0.05, 0.03),
            Vec3::new(door.low.x + 0.012, door.centre().y, door.centre().z + 0.055),
            Quat::IDENTITY,
        );
        let edge = works.mover(
            edge.mesh(),
            plain(0xff_f0_cc, 0.4, 0.0).with_emissive(5.0),
            "yous-edge",
        );
        let (wheel, weight, links) = winch(works, m);
        let bridge = bridge(works, m);
        let bowl = bowl(works, m);
        let blades = blades(works, m);

        // The three great lamps: glass on a brass foot against the wall, with a hoop round it.
        let mut bulb = Parts::new();
        bulb.egg(Vec3::new(LAMP, LAMP, LAMP * 0.62), Vec3::Z * 0.30, Quat::IDENTITY);
        let bulb = bulb.mesh();
        let mut foot = Parts::new();
        foot.cone(Vec3::ZERO, Vec3::Z * 0.10, LAMP + 0.15, LAMP + 0.06, 40);
        foot.ring(Vec3::Z * 0.30, Vec3::Z, LAMP + 0.02, 0.045);
        for k in 0..2 {
            let way = Quat::from_rotation_z(k as f32 * PI * 0.5 + PI * 0.25) * Vec3::X * (LAMP + 0.03);
            for end in [-1.0, 1.0] {
                foot.rod(way * end + Vec3::Z * 0.08, way * end + Vec3::Z * 0.32, 0.03, 10);
            }
        }
        let foot = foot.mesh();
        let lamps = Side::ALL.map(|side| {
            let node = works.mover(bulb.clone(), glow(side, false), "yous-lamp");
            put(works.scene, node, LAMPS[side as usize], Quat::IDENTITY);
            let foot = works.mover(foot.clone(), m.brass, "yous-lamp-foot");
            put(works.scene, foot, LAMPS[side as usize], Quat::IDENTITY);
            node
        });
        let plates = Side::ALL.map(|side| plate(works, m, side));
        let handles = cabins(works, m, wheel);

        let mut basket = Parts::new();
        basket.turned(
            &[(0.40, 0.0), (0.42, 0.03), (0.47, 0.20), (0.54, 0.42), (0.55, 0.45), (0.53, 0.45), (0.46, 0.20), (0.40, 0.05), (0.0, 0.05)],
            32,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        for y in [0.09, 0.17, 0.25, 0.33, 0.41] {
            basket.ring(Vec3::Y * y, Vec3::Y, 0.425 + 0.27 * y, 0.022);
        }
        for k in 0..18 {
            let out = Quat::from_rotation_y(k as f32 * TAU / 18.0);
            basket.rod(out * Vec3::X * 0.425, out * Vec3::new(0.555, 0.45, 0.0), 0.016, 6);
        }
        let basket = works.mover(basket.mesh(), m.wood.with_color_hex(0xf0_c8_90), "yous-basket");
        let [x, y, z] = BASKET;
        put(works.scene, basket, Side::Pink.lies(x, y, z), Quat::IDENTITY);

        let mut pour = Parts::new();
        pour.sheet(8, 6, |u, v| {
            let a = -u * TAU;
            let r = 0.030 - 0.009 * v + 0.004 * (a * 2.0 + v * 14.0).sin();
            (Vec3::new(r * a.cos(), -0.40 * v, r * a.sin()), [u, v])
        });
        let falls = StandardMaterial::new([1.0; 3], 0.0, 0.04)
            .with_transmission(1.0, 1.33)
            .with_thickness(0.03)
            .with_rim(0.1);
        let pour = works.mover(pour.mesh(), falls, "yous-pour");
        // Where it hits the basin: a crown of drops that never comes to rest.
        let mut splash = Parts::new();
        for k in 0..14 {
            let turn = Quat::from_rotation_y(k as f32 * 2.4);
            let (out, high) = (0.05 + 0.011 * (k % 7) as f32, 0.02 + 0.017 * (k * 5 % 9) as f32);
            splash.bead(0.007 + 0.0014 * (k % 4) as f32, turn * Vec3::new(out, high, 0.0), Quat::IDENTITY);
        }
        let splash = works.mover(splash.mesh(), plain(0xf2_fb_ff, 0.1, 0.0).with_clearcoat(1.0, 0.05), "yous-splash");
        let mut ring = Parts::new();
        ring.ring(Vec3::ZERO, Vec3::Z, 1.0, 0.02);
        let ring = works.mover(ring.mesh(), plain(0xff_f3_d0, 0.3, 0.0).with_emissive(4.0), "yous-ring");
        let mut rope = Parts::new();
        rope.rod(Vec3::ZERO, Vec3::Y, 0.022, 8);
        let rope = rope.mesh();
        let hemp = m.wood.with_color_hex(0xff_f0_d0);
        let ropes = [0, 1].map(|_| works.mover(rope.clone(), hemp, "yous-rope"));
        Self {
            shutter,
            edge,
            weight,
            links,
            wheel,
            bridge,
            bowl,
            blades,
            lamps,
            plates,
            pour,
            ring,
            splash,
            ropes,
            gives: [0.0; 3],
            then: 0.0,
            handles,
        }
    }

    /// Brings everything to where `yous` has it.
    pub fn show(&mut self, scene: &mut Scene, time: f32, yous: &Yous) {
        let bath = yous.shown();
        let rises = Vec3::X * (bath.up * RISES);
        put(scene, self.shutter, rises, Quat::IDENTITY);
        put(scene, self.edge, rises, Quat::IDENTITY);
        self.chain(scene, bath.up);
        let [x, y, z] = WHEEL;
        put(scene, self.wheel, Side::Pink.lies(x, y, z), Quat::from_rotation_z(bath.round * TAU));
        let blue = Side::Blue.turn().inverse();
        // It falls as a flap does: slowly at first.
        let lies = bath.down * bath.down;
        put(
            scene,
            self.bridge,
            Side::Blue.lies(0.0, -0.12, ISLAND),
            blue * Quat::from_rotation_x(-(1.0 - lies) * PI * 0.5),
        );
        let [x, y, z] = BOWL;
        put(
            scene,
            self.bowl,
            Side::Green.lies(x, y - 0.42 - 0.45 * bath.sunk, z),
            Side::Green.turn().inverse(),
        );
        self.iris(scene, yous);
        self.ropes(scene, lies);
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        for ((k, side), on) in Side::ALL.into_iter().enumerate().zip(yous.lamps()) {
            for node in [self.lamps[k], self.plates[k]] {
                if let Some(mut node) = scene.node_mut_by_id(node) {
                    node.set_material(glow(side, on));
                }
            }
            // It gives way at once under whoever steps on it, and comes back slowly.
            let to = if on { 1.0 } else { 0.0 };
            let by = dt * if on { 11.0 } else { 4.0 };
            self.gives[k] += (to - self.gives[k]).clamp(-by, by);
            put(
                scene,
                self.plates[k],
                plan::plate(side) + side.down() * (0.035 * self.gives[k] - 0.02),
                side.turn().inverse(),
            );
        }
        let [x, y, z] = plan::tap(yous.side);
        let turn = yous.side.turn().inverse();
        for node in [self.pour, self.splash] {
            scene.set_visible(node, yous.pours());
        }
        let shakes = Quat::from_rotation_y(time * 23.0);
        put(scene, self.pour, yous.side.lies(x, y - 0.13, z - 0.24), turn * shakes);
        put(scene, self.splash, yous.side.lies(x, y - 0.52, z - 0.24), turn * shakes);
        scene.set_visible(self.ring, yous.clap.is_some());
        if let Some(clap) = yous.clap {
            let k = clap.t / RINGS;
            let face = Quat::from_rotation_arc(Vec3::Z, yous.look);
            let wide = 0.1 + 0.8 * (1.0 - (1.0 - k) * (1.0 - k));
            if let Some(node) = scene.graph_mut().transform_mut(self.ring) {
                *node = Transform::from_translation(clap.at)
                    .with_rotation(face)
                    .with_scale(Vec3::splat(wide * (1.0 - k * k)).max(Vec3::splat(1e-3)));
            }
        }
    }

    /// The two ropes from the posts on the island to the far end of the bridge.
    fn ropes(&self, scene: &mut Scene, lies: f32) {
        let turn = (1.0 - lies) * PI * 0.5;
        let long = MOAT - ISLAND - 0.25;
        for (node, x) in self.ropes.iter().zip([-BRIDGE + 0.04, BRIDGE - 0.04]) {
            let from = Side::Blue.lies(x.signum() * (BRIDGE + 0.10), POST, ISLAND - 0.04);
            let to = Side::Blue.lies(x, long * turn.sin() - 0.02, ISLAND + long * turn.cos());
            let way = to - from;
            if let Some(node) = scene.graph_mut().transform_mut(*node) {
                *node = Transform::from_translation(from)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y)))
                    .with_scale(Vec3::new(1.0, way.length().max(0.01), 1.0));
            }
        }
    }

    fn chain(&self, scene: &mut Scene, up: f32) {
        let way = chain(up);
        put(scene, self.weight, way[0], Quat::IDENTITY);
        if let Some(mesh) = scene.instanced_mesh_mut(self.links) {
            // Links go along with the chain: the first of them sits as far from the weight as ever.
            mesh.refit_matrices(|i, m| {
                let mut left = i as f32 * LINK;
                for pair in way.windows(2) {
                    let long = pair[0].distance(pair[1]);
                    if left <= long {
                        let along = (pair[1] - pair[0]) / long.max(1e-3);
                        let turn = Quat::from_rotation_arc(Vec3::Y, along)
                            * Quat::from_rotation_y((i % 2) as f32 * PI * 0.5);
                        *m = Mat4::from_rotation_translation(turn, pair[0] + along * left);
                        return;
                    }
                    left -= long;
                }
                *m = Mat4::from_scale_rotation_translation(Vec3::splat(1e-4), Quat::IDENTITY, way[3]);
            });
        }
    }

    /// Ten blades that turn outwards.
    fn iris(&self, scene: &mut Scene, yous: &Yous) {
        let gone = match yous.time {
            Time::Open { t } => (t / 1.8).clamp(0.0, 1.0),
            Time::Out => 1.0,
            _ => 0.0,
        };
        let gone = gone * gone * (3.0 - 2.0 * gone);
        let blue = Mat4::from_rotation_translation(Side::Blue.turn().inverse(), Side::Blue.lies(0.0, -0.03, 0.0));
        if let Some(mesh) = scene.instanced_mesh_mut(self.blades) {
            mesh.refit_matrices(|i, m| {
                let round = i as f32 * TAU / BLADES as f32;
                *m = blue
                    * Mat4::from_rotation_y(round)
                    * Mat4::from_translation(Vec3::new(IRIS, -0.004 * i as f32, 0.0))
                    * Mat4::from_rotation_y(-gone * 1.25);
            });
        }
        scene.set_visible(self.blades, gone < 0.999);
    }
}

/// Slats of green enamel, with two brass handles nobody can lift.
fn shutter(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let door = plan::shutter();
    let (size, at) = (door.size(), door.centre());
    let mut slats = Parts::new();
    let count = 14;
    let high = size.x / count as f32;
    for k in 0..count {
        let x = door.low.x + (k as f32 + 0.5) * high;
        slats.block(
            Vec3::new(high - 0.006, size.y - 0.03, 0.045),
            0.018,
            Vec3::new(x, at.y, at.z),
            Quat::IDENTITY,
        );
    }
    let green = m.white.with_color_hex(Side::Green.colour()).with_roughness(0.4).with_clearcoat(0.7, 0.12);
    works.mover(slats.mesh(), green, "yous-shutter")
}

/// The wheel on its post, and the counterweight on its chain, which goes past the eyes of whoever winds to the shutter
/// on the wall.
fn winch(works: &mut Works<'_>, m: &Mats) -> (NodeId, NodeId, NodeId) {
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, 0.42, 0.028);
    wheel.ring(Vec3::ZERO, Vec3::Z, 0.17, 0.016);
    for k in 0..3 {
        let way = Quat::from_rotation_z(k as f32 * PI / 3.0) * Vec3::X * 0.42;
        wheel.rod(-way, way, 0.017, 10);
        for end in [-1.0, 1.0] {
            wheel.egg(Vec3::splat(0.036), way * end, Quat::IDENTITY);
        }
    }
    wheel.cone(Vec3::Z * -0.10, Vec3::Z * 0.05, 0.07, 0.05, 24);
    let grip = Vec3::new(0.297, 0.297, 0.0);
    wheel.rod(grip, grip + Vec3::Z * 0.15, 0.024, 12);
    wheel.bead(0.034, grip + Vec3::Z * 0.15, Quat::IDENTITY);
    let wheel = works.mover(wheel.mesh(), m.brass, "yous-wheel");
    let mut weight = Parts::new();
    weight.turned(
        &[(0.0, -0.42), (0.10, -0.40), (0.15, -0.34), (0.15, -0.06), (0.10, 0.0), (0.03, 0.03), (0.0, 0.03)],
        28,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    weight.ring(Vec3::Y * -0.20, Vec3::Y, 0.152, 0.012);
    let weight = works.mover(
        weight.mesh(),
        m.of(Of::Painted(Side::Pink)).with_roughness(0.45).with_clearcoat(0.5, 0.15),
        "yous-weight",
    );
    let mut link = Parts::new();
    let l = LINK * 0.72;
    link.bent(
        &[
            Vec3::new(0.0, -l, 0.0),
            Vec3::new(0.017, -l * 0.6, 0.0),
            Vec3::new(0.017, l * 0.6, 0.0),
            Vec3::new(0.0, l, 0.0),
            Vec3::new(-0.017, l * 0.6, 0.0),
            Vec3::new(-0.017, -l * 0.6, 0.0),
            Vec3::new(0.0, -l, 0.0),
        ],
        0.0065,
        6,
    );
    let links = InstancedMesh::new(Geometry::custom(link.mesh()), m.brass, LINKS)
        .with_name("yous-chain")
        .with_pickable(false);
    let links = works.crowd(links);
    (wheel, weight, links)
}

/// Two beams with boards across, that a chain at either side lets down.
fn bridge(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let long = MOAT - ISLAND;
    let mut boards = Parts::new();
    let count = 24;
    for k in 0..count {
        let z = (k as f32 + 0.5) * long / count as f32;
        boards.block(
            Vec3::new(BRIDGE * 2.0, 0.045, long / count as f32 - 0.012),
            0.008,
            Vec3::new(0.0, 0.097, z),
            Quat::IDENTITY,
        );
    }
    for x in [-0.62, 0.62] {
        boards.cuboid(Vec3::new(0.10, 0.075, long), Vec3::new(x, 0.037, long * 0.5), Quat::IDENTITY);
    }
    let bridge = works.mover(boards.mesh(), m.of(Of::Painted(Side::Blue)), "yous-bridge");
    let mut edge = Parts::new();
    for x in [-BRIDGE, BRIDGE] {
        edge.rod(Vec3::new(x, 0.09, 0.0), Vec3::new(x, 0.09, long), 0.022, 10);
    }
    works.mover_on(bridge, edge.mesh(), m.brass, "yous-bridge-edge");
    // The two posts it hangs from, and before it, where the pipe ends, the sign of the bowl.
    let mut posts = Parts::new();
    let at = |x: f32, y: f32, z: f32| Side::Blue.lies(x, y, z);
    for x in [-BRIDGE - 0.10, BRIDGE + 0.10] {
        posts.rod(at(x, 0.0, ISLAND - 0.04), at(x, POST, ISLAND - 0.04), 0.045, 12);
        posts.bead(0.085, at(x, POST + 0.04, ISLAND - 0.04), Quat::IDENTITY);
    }
    let foot = Vec3::new(BRIDGE + 0.55, 0.0, MOAT + 0.6);
    posts.rod(at(foot.x, 0.0, foot.z), at(foot.x, 0.95, foot.z), 0.035, 10);
    works.mover(posts.mesh(), m.brass, "yous-bridge-posts");
    let turn = Side::Blue.turn().inverse() * Quat::from_rotation_x(-0.35);
    let middle = at(foot.x, 1.22, foot.z);
    let mut board = Parts::new();
    board.card(Vec3::Z * 0.014, Vec3::X * 0.62, Vec3::Y * 0.62, [0.0, 0.0, 1.0, 1.0]);
    let board = works.mover(board.mesh(), m.sign, "yous-bridge-sign");
    put(works.scene, board, middle, turn);
    let mut back = Parts::new();
    back.cuboid(Vec3::new(0.64, 0.64, 0.02), Vec3::ZERO, Quat::IDENTITY);
    let back = works.mover(back.mesh(), m.of(Of::Iron), "yous-sign-back");
    put(works.scene, back, middle, turn);
    bridge
}

/// The bowl on three chains. It has a dent as large as a ball in the middle, with the ball's stripes painted in it.
fn bowl(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let mut bowl = Parts::new();
    bowl.turned(
        &[(0.0, -0.035), (0.20, -0.02), (0.36, 0.06), (0.46, 0.20), (0.485, 0.27), (0.50, 0.28), (0.485, 0.295), (0.455, 0.27), (0.40, 0.17), (0.30, 0.115), (0.205, 0.095)],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..3 {
        let turn = Quat::from_rotation_y((k as f32 + 0.5) * TAU / 3.0);
        bowl.rod(turn * Vec3::new(0.49, 0.28, 0.0), Vec3::Y * 1.05, 0.009, 8);
        bowl.bead(0.022, turn * Vec3::new(0.49, 0.285, 0.0), Quat::IDENTITY);
    }
    bowl.ring(Vec3::Y * 1.08, Vec3::X, 0.04, 0.010);
    bowl.rod(Vec3::Y * 1.1, Vec3::Y * 2.6, 0.012, 8);
    let node = works.mover(bowl.mesh(), m.brass, "yous-bowl");
    for k in 0..6 {
        let hex = [0xd8_45_2c_u32, 0xf0_b2_3c, 0xf4_f0_e6][k % 3];
        let mut stripe = Parts::new();
        stripe.sheet(6, 6, |u, v| {
            let a = -(k as f32 + u) * TAU / 6.0;
            let out = 0.205 * v;
            let y = 0.095 - 0.080 * (1.0 - v * v).max(0.0).sqrt() * 0.9;
            (Vec3::new(out * a.cos(), y, out * a.sin()), [u, v])
        });
        // And up the inside to the rim, to be seen from the doorway.
        stripe.sheet(6, 6, |u, v| {
            let a = -(k as f32 + u) * TAU / 6.0;
            let inside = [(0.205, 0.095), (0.30, 0.115), (0.40, 0.17), (0.455, 0.27)];
            let far = v * 3.0;
            let at = (far as usize).min(2);
            let ((r, y), (to_r, to_y)) = (inside[at], inside[at + 1]);
            let part = far - at as f32;
            let (out, y) = (r + (to_r - r) * part - 0.003, y + (to_y - y) * part + 0.005);
            (Vec3::new(out * a.cos(), y, out * a.sin()), [u, v])
        });
        let enamel = plain(hex, 0.25, 0.0).with_clearcoat(0.7, 0.08).with_double_sided(true);
        works.mover_on(node, stripe.mesh(), enamel, "yous-dent");
    }
    // What it wants, on enamel, for whoever looks up from the pink floor and whoever stands before the cage.
    let mut board = Parts::new();
    let at = Side::Green.lies(4.25, 1.55, CAGE.4 + 0.05);
    let (right, up) = (Vec3::NEG_Y, Vec3::X);
    board.card(at, right * 1.15, up * 1.15, [0.0, 0.0, 1.0, 1.0]);
    works.mover(board.mesh(), m.sign, "yous-sign");
    let mut back = Parts::new();
    back.cuboid(Vec3::new(1.17, 1.17, 0.02), at - Vec3::Z * 0.014, Quat::IDENTITY);
    works.mover(back.mesh(), m.of(Of::Iron), "yous-sign-back");
    node
}

/// The iris of brass blades in the blue one's island.
fn blades(works: &mut Works<'_>, m: &Mats) -> NodeId {
    // From its hinge on the rim over the middle and a little beyond, curved along one side.
    let mut blade = Parts::new();
    for under in [false, true] {
        blade.sheet(8, 10, |u, v| {
            let u = if under { 1.0 - u } else { u };
            let along = v * IRIS * 1.02;
            let half = 0.60 * (1.0 - v).powf(0.55) + 0.02;
            let bend = 0.30 * (v * PI).sin();
            let y = if under { -0.012 } else { 0.0 };
            (Vec3::new(-along, y + 0.02 * (1.0 - v), -half + 2.0 * half * u + bend), [along, u * half])
        });
    }
    blade.rod(Vec3::NEG_Y * 0.02, Vec3::Y * 0.05, 0.05, 12);
    let mesh = InstancedMesh::new(Geometry::custom(blade.mesh()), m.brass.with_double_sided(true), BLADES)
        .with_name("yous-iris")
        .with_pickable(false);
    works.crowd(mesh)
}

/// What one of them has to stand on: a brass rim with a disc of thick glass in their colour, and two feet on it.
fn plate(works: &mut Works<'_>, m: &Mats, side: Side) -> NodeId {
    let mut glass = Parts::new();
    glass.turned(&[(PLATE * 0.86, 0.018), (PLATE * 0.80, 0.034), (0.0, 0.036)], 48, Vec3::ZERO, Quat::IDENTITY);
    let node = works.mover(glass.mesh(), glow(side, false), "yous-plate");
    put(works.scene, node, plan::plate(side), side.turn().inverse());
    let mut rim = Parts::new();
    rim.turned(
        &[(PLATE, 0.0), (PLATE, 0.03), (PLATE * 0.94, 0.045), (PLATE * 0.86, 0.030), (PLATE * 0.86, 0.0)],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..12 {
        let out = Quat::from_rotation_y(k as f32 * TAU / 12.0) * Vec3::X * PLATE * 0.94;
        rim.bead(0.016, out + Vec3::Y * 0.04, Quat::IDENTITY);
    }
    works.mover_on(node, rim.mesh(), m.brass, "yous-plate-rim");
    // Where one's feet go.
    let mut feet = Parts::new();
    for x in [-0.12_f32, 0.12] {
        feet.egg(Vec3::new(0.052, 0.006, 0.085), Vec3::new(x, 0.037, -0.05), Quat::IDENTITY);
        feet.egg(Vec3::new(0.040, 0.006, 0.050), Vec3::new(x * 0.95, 0.037, 0.075), Quat::IDENTITY);
        for toe in 0..5_i32 {
            let out = x.signum();
            let at = Vec3::new(x + out * (toe as f32 - 1.6) * 0.022, 0.037, -0.155 + 0.012 * (toe as f32 - 1.0).powi(2) * 0.6);
            feet.egg(Vec3::new(0.012 - toe as f32 * 0.0012, 0.006, 0.014), at, Quat::IDENTITY);
        }
    }
    works.mover_on(node, feet.mesh(), plain(0xf6_f2_e8, 0.5, 0.0), "yous-plate-feet");
    node
}

/// By every cabin: a tap that says what it is good for, and a strip of their colour on the threshold. Returns what the
/// hand finds.
fn cabins(works: &mut Works<'_>, m: &Mats, wheel: NodeId) -> [NodeId; 4] {
    let mut handles = [wheel; 4];
    // A pipe out of the wall of its post, a spout that bends down over the basin, and a cross to turn.
    let mut tap = Parts::new();
    tap.cone(Vec3::Z * -0.04, Vec3::Z * -0.08, 0.075, 0.055, 24);
    tap.bent(
        &[Vec3::new(0.0, 0.0, -0.05), Vec3::new(0.0, 0.01, -0.20), Vec3::new(0.0, -0.03, -0.245), Vec3::new(0.0, -0.12, -0.24)],
        0.030,
        14,
    );
    tap.rod(Vec3::new(0.0, 0.0, -0.13), Vec3::new(0.0, 0.10, -0.13), 0.018, 12);
    let middle = Vec3::new(0.0, 0.115, -0.13);
    for k in 0..2 {
        let way = Quat::from_rotation_y((k as f32 + 0.5) * PI * 0.5) * Vec3::X * 0.115;
        tap.rod(middle - way, middle + way, 0.015, 12);
        for end in [-1.0, 1.0] {
            tap.bead(0.026, middle + way * end, Quat::IDENTITY);
        }
    }
    let tap = tap.mesh();
    let mut tag = Parts::new();
    tag.card(Vec3::ZERO, Vec3::NEG_X * 0.36, Vec3::Y * 0.12, [0.0, 0.0, 1.0, 1.0]);
    let tag = tag.mesh();
    let mut board = Parts::new();
    board.cuboid(Vec3::new(0.375, 0.135, 0.02), Vec3::Z * 0.012, Quat::IDENTITY);
    let board = board.mesh();
    for side in Side::ALL {
        let turn = side.turn().inverse();
        let node = works.mover(tap.clone(), m.brass, "yous-tap");
        let [x, y, z] = plan::tap(side);
        put(works.scene, node, side.lies(x, y, z), turn);
        handles[1 + side as usize] = node;
        for (mesh, material) in [(&tag, m.later), (&board, m.of(Of::Painted(side)))] {
            let node = works.mover(mesh.clone(), material, "yous-tag");
            put(works.scene, node, side.lies(x, y + 0.30, z - 0.02), turn);
        }
        let (from, to) = plan::cabin(side);
        let mut strip = Parts::new();
        strip.cuboid(
            Vec3::new(to - from, 0.012, 0.10),
            Vec3::new(plan::inside(side), 0.006, SILL + 0.06),
            Quat::IDENTITY,
        );
        let node = works.mover(strip.mesh(), m.of(Of::Painted(side)), "yous-strip");
        put(works.scene, node, side.lies(0.0, 0.0, 0.0), turn);
        // The bulb under the roof.
        let mut bulb = Parts::new();
        bulb.bead(0.075, Vec3::ZERO, Quat::IDENTITY);
        let lit = plain(0xff_e2_b4, 0.4, 0.0).with_emissive(2.2).with_rim(0.0);
        let node = works.mover(bulb.mesh(), lit, "yous-bulb");
        put(works.scene, node, side.lies(plan::inside(side), plan::LINTEL - 0.12, SILL + 0.9), turn);
    }
    handles
}
