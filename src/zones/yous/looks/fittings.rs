//! What is worked in the bathhouse: the wheel with its chain and counterweight, the shutter, the bowl, the bridge on
//! its ropes, the iris, the great lamps, the plates and the taps.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::{Mats, Of};
use super::{Works, put};
use crate::interact::kit::{Parts, plain};
use crate::zones::yous::bath::WOUND;
use crate::zones::yous::plan::{
    self, BASKET, BOWL, BRIDGE, CAGE, IRIS, ISLAND, LAMP, LAMPS, MOAT, PLATE, SILL, Side, WHEEL,
};
use crate::zones::yous::state::{RINGS, Time, Yous};
use pieces::{blades, bowl, bridge, cabins, gauge, plate, shutter, winch};
use studs::Studs;

mod pieces;
mod studs;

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
    /// The weight at the cage that says how long the shutter stays up.
    sinks: NodeId,
    studs: Studs,
    /// The water from each tap, and where it hits its basin.
    pours: [[NodeId; 2]; 3],
    ring: NodeId,
    ropes: [NodeId; 2],
    /// How far each of the plates has given way, `0.0..=1.0`, and when that was.
    gives: [f32; 3],
    then: f32,
    /// What the player touches, to be outlined: the wheel and the three taps.
    pub handles: [NodeId; 4],
}

/// How brightly a lamp burns, and how brightly a plate does with somebody on it: that is right under one's eyes.
const BURNS: f32 = 3.2;
const SHINES: f32 = 1.2;

/// Glass in the colour of `side`, lit so much from behind if it is `on`.
fn glow(side: Side, on: bool, bright: f32) -> StandardMaterial {
    plain(side.colour(), 0.18, 0.0)
        .with_clearcoat(0.8, 0.05)
        .with_rim(0.05)
        .with_emissive(if on { bright } else { 0.03 })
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
        let sinks = gauge(works, m);
        let studs = Studs::new(works);
        let blades = blades(works, m);

        // The three great lamps: glass on a brass foot against the wall, with a hoop round it.
        let mut bulb = Parts::new();
        bulb.egg(
            Vec3::new(LAMP, LAMP, LAMP * 0.62),
            Vec3::Z * 0.30,
            Quat::IDENTITY,
        );
        let bulb = bulb.mesh();
        let mut foot = Parts::new();
        foot.cone(Vec3::ZERO, Vec3::Z * 0.10, LAMP + 0.15, LAMP + 0.06, 40);
        foot.ring(Vec3::Z * 0.30, Vec3::Z, LAMP + 0.02, 0.045);
        for k in 0..2 {
            let way =
                Quat::from_rotation_z(k as f32 * PI * 0.5 + PI * 0.25) * Vec3::X * (LAMP + 0.03);
            for end in [-1.0, 1.0] {
                foot.rod(
                    way * end + Vec3::Z * 0.08,
                    way * end + Vec3::Z * 0.32,
                    0.03,
                    10,
                );
            }
        }
        let foot = foot.mesh();
        let lamps = Side::ALL.map(|side| {
            let node = works.mover(bulb.clone(), glow(side, false, BURNS), "yous-lamp");
            put(works.scene, node, LAMPS[side as usize], Quat::IDENTITY);
            let foot = works.mover(foot.clone(), m.brass, "yous-lamp-foot");
            put(works.scene, foot, LAMPS[side as usize], Quat::IDENTITY);
            node
        });
        let plates = Side::ALL.map(|side| plate(works, m, side));
        let handles = cabins(works, m, wheel);

        let mut basket = Parts::new();
        basket.turned(
            &[
                (0.40, 0.0),
                (0.42, 0.03),
                (0.47, 0.20),
                (0.54, 0.42),
                (0.55, 0.45),
                (0.53, 0.45),
                (0.46, 0.20),
                (0.40, 0.05),
                (0.0, 0.05),
            ],
            32,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        for y in [0.09, 0.17, 0.25, 0.33, 0.41] {
            basket.ring(Vec3::Y * y, Vec3::Y, 0.425 + 0.27 * y, 0.022);
        }
        for k in 0..18 {
            let out = Quat::from_rotation_y(k as f32 * TAU / 18.0);
            basket.rod(
                out * Vec3::X * 0.425,
                out * Vec3::new(0.555, 0.45, 0.0),
                0.016,
                6,
            );
        }
        let basket = works.mover(
            basket.mesh(),
            m.wood.with_color_hex(0xf0_c8_90),
            "yous-basket",
        );
        let [x, y, z] = BASKET;
        put(
            works.scene,
            basket,
            Side::Pink.lies(x, y, z),
            Quat::IDENTITY,
        );

        let mut pour = Parts::new();
        pour.sheet(8, 6, |u, v| {
            let a = -u * TAU;
            let r = 0.036 - 0.009 * v + 0.004 * (a * 2.0 + v * 14.0).sin();
            (Vec3::new(r * a.cos(), -0.40 * v, r * a.sin()), [u, v])
        });
        let falls = StandardMaterial::new([1.0; 3], 0.0, 0.04)
            .with_transmission(1.0, 1.33)
            .with_thickness(0.03)
            .with_rim(0.1);
        let pour = pour.mesh();
        // Where it hits the basin: a crown of drops that never comes to rest.
        let mut splash = Parts::new();
        for k in 0..14 {
            let turn = Quat::from_rotation_y(k as f32 * 2.4);
            let (out, high) = (
                0.05 + 0.011 * (k % 7) as f32,
                0.02 + 0.017 * (k * 5 % 9) as f32,
            );
            splash.bead(
                0.007 + 0.0014 * (k % 4) as f32,
                turn * Vec3::new(out, high, 0.0),
                Quat::IDENTITY,
            );
        }
        let splash = splash.mesh();
        let drops = plain(0xf2_fb_ff, 0.1, 0.0).with_clearcoat(1.0, 0.05);
        let pours = Side::ALL.map(|_| {
            [
                works.mover(pour.clone(), falls, "yous-pour"),
                works.mover(splash.clone(), drops, "yous-splash"),
            ]
        });
        let mut ring = Parts::new();
        // It grows right before one's eyes: rounder than what is only to be looked at from across the room.
        ring.add(&torus_mesh(1.0, 0.02, 8, 112), Mat4::IDENTITY);
        let ring = works.mover(
            ring.mesh(),
            plain(0xff_f3_d0, 0.3, 0.0).with_emissive(4.0),
            "yous-ring",
        );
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
            sinks,
            studs,
            pours,
            ring,
            ropes,
            gives: [0.0; 3],
            then: 0.0,
            handles,
        }
    }

    /// Brings everything to where `yous` has it.
    pub fn show(&mut self, scene: &mut Scene, time: f32, yous: &Yous) {
        let bath = &yous.bath;
        let rises = Vec3::X * (bath.up * RISES);
        put(scene, self.shutter, rises, Quat::IDENTITY);
        put(scene, self.edge, rises, Quat::IDENTITY);
        self.chain(scene, bath.up);
        let [x, y, z] = WHEEL;
        put(
            scene,
            self.wheel,
            Side::Pink.lies(x, y, z),
            Quat::from_rotation_z(bath.round * TAU),
        );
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
        put(
            scene,
            self.sinks,
            plan::gauge(bath.wound / WOUND),
            Side::Green.turn().inverse(),
        );
        let come = self.studs.show(scene, dt, yous.lamps());
        for ((k, side), on) in Side::ALL.into_iter().enumerate().zip(yous.lamps()) {
            for (node, on, bright) in [
                (self.lamps[k], come[k], BURNS),
                (self.plates[k], on, SHINES),
            ] {
                if let Some(mut node) = scene.node_mut_by_id(node) {
                    node.set_material(glow(side, on, bright));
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
        // Whichever tap it is, it runs from all of them: time is the same for everybody.
        let shakes = Quat::from_rotation_y(time * 23.0);
        for (side, nodes) in Side::ALL.into_iter().zip(self.pours) {
            let [x, y, z] = plan::tap(side);
            let turn = side.turn().inverse() * shakes;
            for (node, below) in nodes.into_iter().zip([0.13, 0.52]) {
                scene.set_visible(node, yous.pours());
                put(scene, node, side.lies(x, y - below, z - 0.24), turn);
            }
        }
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
                *m = Mat4::from_scale_rotation_translation(
                    Vec3::splat(1e-4),
                    Quat::IDENTITY,
                    way[3],
                );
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
        let blue = Mat4::from_rotation_translation(
            Side::Blue.turn().inverse(),
            Side::Blue.lies(0.0, -0.03, 0.0),
        );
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
