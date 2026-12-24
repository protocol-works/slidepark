//! What the bathhouse looks like for now: grey boxes with everything that is played.
//!
//! The room stands still in three copies ([`super::plan`]), of which only the one the player is in is
//! drawn. Whatever moves is there once, in the room's own coordinates, under a node that is turned into
//! the copy the player is in.

use std::f32::consts::{PI, TAU};

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::finale::Round;
use super::plan::{
    self, BALL, BASKET, BOWL, BRIDGE, CAGE, DOOR, GUTTER, HALF, INSIDE, IRIS, ISLAND, JET, LINTEL,
    MOAT, MOUTH, PLATE, SHAFT, SILL, SURFACE, Side, Stuff, WHEEL,
};
use super::state::{LASTS, MOST, Time, Yous};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use robes::{Figure, Robes};

pub mod robes;
mod who;

/// Tiles in the ring over each cabin: a second each.
const TICKS: usize = LASTS as usize;

/// Everything that is drawn.
pub struct Looks {
    copies: [NodeId; 3],
    room: NodeId,
    robes: Robes,
    figures: Vec<Figure>,
    round: Round,
    /// Where each of the three was at the last picture, and how far they have walked.
    steps: [(Vec3, f32, f32); 3],
    shutter: NodeId,
    weight: NodeId,
    wheel: NodeId,
    bridge: NodeId,
    bowl: NodeId,
    iris: NodeId,
    lamps: [NodeId; 3],
    plates: [NodeId; 3],
    jets: [NodeId; 2],
    stream: NodeId,
    pour: NodeId,
    ring: NodeId,
    ticks: NodeId,
    told: Option<(usize, Side)>,
    lights: Vec<(usize, Vec3)>,
    /// What the player touches, to be outlined: the wheel's meshes.
    pub handles: [NodeId; 4],
}

/// Thin clear water.
fn water(hex: u32, opacity: f32) -> StandardMaterial {
    plain(hex, 0.06, 0.0)
        .with_opacity(opacity)
        .with_double_sided(true)
}

/// A light that is on or off.
fn glow(hex: u32, on: bool) -> StandardMaterial {
    plain(hex, 0.4, 0.0).with_emissive(if on { 2.4 } else { 0.05 })
}

/// Where the lamp of `side` hangs: by the iris, over the blue one's island.
fn lamp(side: Side) -> Vec3 {
    let z = (side as u8 as f32 - 1.0) * 1.5;
    Side::Blue.lies(-2.5, 0.55, z)
}

fn dynamic(scene: &mut Scene, room: NodeId, parts: Parts, material: StandardMaterial, name: &str) -> NodeId {
    scene.add_mesh_to(
        room,
        Mesh::new(Geometry::custom(parts.mesh()), material).with_name(name),
    )
}

/// The room as it stands, in its own coordinates, by what it is made of.
fn still(scene: &mut Scene, copies: [NodeId; 3]) {
    let looks = [
        (Stuff::Tiles, plain(0xe4e6e2, 0.35, 0.0)),
        (Stuff::Wood, plain(0xc9a87c, 0.7, 0.0)),
        (Stuff::Bars, plain(0x8fc7ad, 0.3, 0.0).with_opacity(0.22)),
        (Stuff::Pool, plain(0x79b7c4, 0.4, 0.0)),
    ];
    let mut meshes = Vec::new();
    for (of, material) in looks {
        let mut parts = Parts::new();
        for (block, stuff) in plan::solids() {
            if stuff == of {
                parts.cuboid(block.size(), block.centre(), Quat::IDENTITY);
            }
        }
        meshes.push((Geometry::custom(parts.mesh()), material, "yous-still"));
    }
    // The bars themselves.
    let mut bars = Parts::new();
    let (a, b, high, back, front) = CAGE;
    let green = |x, y, z| Side::Green.lies(x, y, z);
    let mut x = a;
    while x <= b + 0.01 {
        if x < DOOR.0 || x > DOOR.1 {
            bars.rod(green(x, 0.0, front), green(x, high, front), 0.025, 6);
        }
        bars.rod(green(x, high, front), green(x, high, back), 0.02, 6);
        x += 0.5;
    }
    let mut z = back;
    while z <= front + 0.01 {
        for x in [a, b] {
            bars.rod(green(x, 0.0, z), green(x, high, z), 0.025, 6);
        }
        z += 0.54;
    }
    meshes.push((Geometry::custom(bars.mesh()), plain(0x2f7d5d, 0.4, 0.3), "yous-bars"));
    meshes.extend(cables());
    // What one sees of the slide one came by.
    let mut tube = Parts::new();
    let (wide, low, high) = plan::LIP;
    tube.cuboid(
        Vec3::new(wide * 2.2, high - low + 0.2, 0.04),
        Side::Pink.lies(INSIDE, (low + high) * 0.5, HALF.z + 0.96),
        Quat::IDENTITY,
    );
    meshes.push((Geometry::custom(tube.mesh()), plain(0x1d3a40, 0.4, 0.0), "yous-tube"));
    for (geometry, material, name) in meshes {
        for copy in copies {
            scene.add_mesh_to(copy, Mesh::new(geometry.clone(), material).with_name(name));
        }
    }
    // The joints of the tiles, a metre apart.
    let mut lines = Vec::new();
    let h = HALF - 0.004;
    for (u, v, n) in [
        (Vec3::X, Vec3::Z, Vec3::NEG_Y),
        (Vec3::Y, Vec3::Z, Vec3::NEG_X),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (Vec3::X, Vec3::Y, Vec3::NEG_Z),
        (Vec3::X, Vec3::Y, Vec3::Z),
    ] {
        let (at, hu, hv) = (n * h, u.dot(h), v.dot(h));
        let ruled = |half: f32| (0..=(half * 2.0) as i32).map(move |k| k as f32 - half.floor());
        lines.extend(ruled(hu).map(|k| [at + u * k - v * hv, at + u * k + v * hv]));
        lines.extend(ruled(hv).map(|k| [at + v * k - u * hu, at + v * k + u * hu]));
    }
    for copy in copies {
        scene.add_lines_to(copy, LineSegments::from_hex(&lines, 0x7f8f96, 0.4));
        let moat = Side::Blue;
        let mut top = Parts::new();
        for (x, z, w, d) in [
            (0.0, (MOAT + ISLAND) * 0.5, MOAT * 2.0, MOAT - ISLAND),
            (0.0, -(MOAT + ISLAND) * 0.5, MOAT * 2.0, MOAT - ISLAND),
            ((MOAT + ISLAND) * 0.5, 0.0, MOAT - ISLAND, ISLAND * 2.0),
            (-(MOAT + ISLAND) * 0.5, 0.0, MOAT - ISLAND, ISLAND * 2.0),
        ] {
            top.cuboid(Vec3::new(w, 0.01, d), moat.lies(x, -SURFACE, z), Quat::IDENTITY);
        }
        dynamic(scene, copy, top, water(0x3fa6bf, 0.5), "yous-moat");
        // The side without a floor is the window.
        let mut window = Parts::new();
        for z in [-7.5_f32, 0.0, 7.5] {
            window.cuboid(Vec3::new(0.04, 9.0, 5.0), Vec3::new(HALF.x - 0.02, 0.0, z), Quat::IDENTITY);
        }
        dynamic(scene, copy, window, plain(0xdff1ff, 0.9, 0.0).with_emissive(0.55), "yous-window");
    }
}

/// What leads from one thing to another, laid into the tiles in the colour of whoever works it.
fn cables() -> Vec<(Geometry, StandardMaterial, &'static str)> {
    let door = (DOOR.0 + DOOR.1) * 0.5;
    let pink = [
        Side::Pink.lies(WHEEL[0], 0.0, WHEEL[2]),
        Vec3::new(-HALF.x, -HALF.y, WHEEL[2]),
        Side::Green.lies(door, 0.0, WHEEL[2]),
        Side::Green.lies(door, 0.0, CAGE.4 + 0.1),
    ];
    let [x, _, z] = BOWL;
    let green = [
        Side::Green.lies(x, 0.0, z),
        Vec3::new(-HALF.x, HALF.y, z),
        Side::Blue.lies(HALF.x - 0.7, 0.0, z),
        Side::Blue.lies(HALF.x - 0.7, 0.0, MOAT + 0.6),
        Side::Blue.lies(BRIDGE + 0.3, 0.0, MOAT + 0.6),
    ];
    let lay = |points: &[Vec3], hex: u32| {
        let mut parts = Parts::new();
        for pair in points.windows(2) {
            let (low, high) = (pair[0].min(pair[1]) - 0.06, pair[0].max(pair[1]) + 0.06);
            parts.cuboid(high - low, (low + high) * 0.5, Quat::IDENTITY);
        }
        (Geometry::custom(parts.mesh()), plain(hex, 0.3, 0.0), "yous-cable")
    };
    vec![lay(&pink, Side::Pink.colour()), lay(&green, Side::Green.colour())]
}

/// The way out: a tiled pipe with the mouth of the slide at its end.
fn gutter(scene: &mut Scene, solids: &mut Vec<plan::Block>) {
    let at = GUTTER;
    let (wide, high, back, end) = (1.5, 2.9, 3.0, MOUTH.z);
    let mut add = |a: [f32; 3], b: [f32; 3]| {
        solids.push(plan::Block::between(at + Vec3::from_array(a), at + Vec3::from_array(b)));
    };
    add([-wide - 0.3, -0.3, end], [wide + 0.3, 0.0, back]);
    add([-wide - 0.3, high, end], [wide + 0.3, high + 0.3, back]);
    add([-wide - 0.3, 0.0, end], [-wide, high, back]);
    add([wide, 0.0, end], [wide + 0.3, high, back]);
    add([-wide - 0.3, 0.0, back], [wide + 0.3, high, back + 0.3]);
    // Round the mouth.
    let hole = 0.95;
    add([-wide, 0.0, end - 0.3], [-hole, high, end]);
    add([hole, 0.0, end - 0.3], [wide, high, end]);
    add([-hole, MOUTH.y + hole, end - 0.3], [hole, high, end]);
    let mut parts = Parts::new();
    for block in solids.iter() {
        parts.cuboid(block.size(), block.centre(), Quat::IDENTITY);
    }
    parts.spawn(scene, plain(0xe4e6e2, 0.35, 0.0), "yous-gutter", Pose3::new(Vec3::ZERO, Quat::IDENTITY));
    scene.add_point_light(PointLight::new(at + Vec3::new(0.0, 2.3, 0.6), 0xfff2dc, 9.0, 9.0));
}

impl Looks {
    /// Everything, and what of the way out is solid.
    pub fn new(scene: &mut Scene) -> (Self, Vec<plan::Block>) {
        let place = |side: Side| {
            Transform::from_translation(side.middle()).with_rotation(side.turn())
        };
        let copies = Side::ALL.map(|side| scene.add_group("yous-copy", place(side)));
        still(scene, copies);
        let mut solids = Vec::new();
        gutter(scene, &mut solids);
        let room = scene.add_group("yous-room", place(Side::Pink));

        let mut shutter = Parts::new();
        let door = plan::shutter();
        shutter.cuboid(door.size(), door.centre(), Quat::IDENTITY);
        let shutter = dynamic(scene, room, shutter, plain(Side::Green.colour(), 0.5, 0.2), "yous-shutter");
        let mut weight = Parts::new();
        weight.cuboid(Vec3::new(0.7, 0.35, 0.35), Vec3::ZERO, Quat::IDENTITY);
        let weight = dynamic(scene, room, weight, plain(Side::Pink.colour(), 0.5, 0.2), "yous-weight");
        let mut wheel = Parts::new();
        wheel.ring(Vec3::ZERO, Vec3::Z, 0.42, 0.035);
        for k in 0..3 {
            let way = Quat::from_rotation_z(k as f32 * PI / 3.0) * Vec3::X * 0.42;
            wheel.rod(-way, way, 0.022, 8);
        }
        wheel.rod(Vec3::new(0.3, 0.3, 0.0), Vec3::new(0.3, 0.3, 0.16), 0.03, 8);
        let wheel = dynamic(scene, room, wheel, plain(Side::Pink.colour(), 0.35, 0.3), "yous-wheel");
        let mut bridge = Parts::new();
        bridge.cuboid(
            Vec3::new(BRIDGE * 2.0, 0.12, MOAT - ISLAND),
            Vec3::new(0.0, 0.06, (MOAT - ISLAND) * 0.5),
            Quat::IDENTITY,
        );
        let bridge = dynamic(scene, room, bridge, plain(Side::Blue.colour(), 0.5, 0.1), "yous-bridge");
        let mut bowl = Parts::new();
        bowl.turned(
            &[(0.0, 0.0), (0.28, 0.05), (0.45, 0.22), (0.47, 0.26), (0.42, 0.24), (0.26, 0.09), (0.0, 0.05)],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        for k in 0..3 {
            let turn = Quat::from_rotation_y(k as f32 * TAU / 3.0);
            bowl.rod(turn * Vec3::new(0.45, 0.25, 0.0), Vec3::Y * 1.0, 0.012, 6);
        }
        bowl.rod(Vec3::Y, Vec3::Y * 2.4, 0.015, 6);
        let bowl = dynamic(scene, room, bowl, plain(Side::Green.colour(), 0.4, 0.4), "yous-bowl");
        let mut iris = Parts::new();
        iris.turned(&[(0.0, -0.08), (IRIS, -0.08), (IRIS, 0.0), (0.0, 0.0)], 40, Vec3::ZERO, Quat::IDENTITY);
        for k in 0..8 {
            let turn = Quat::from_rotation_y(k as f32 * TAU / 8.0);
            iris.cuboid(Vec3::new(IRIS * 0.94, 0.02, 0.05), turn * Vec3::new(IRIS * 0.5, 0.01, 0.0), turn);
        }
        let iris = dynamic(scene, room, iris, plain(0xb99b5e, 0.35, 0.6), "yous-iris");

        let ball = |scene: &mut Scene, at: Vec3, r: f32, material, name: &str| {
            let mut parts = Parts::new();
            parts.egg(Vec3::splat(r), Vec3::ZERO, Quat::IDENTITY);
            let node = dynamic(scene, room, parts, material, name);
            put(scene, node, at, Quat::IDENTITY);
            node
        };
        let lamps = Side::ALL.map(|side| ball(scene, lamp(side), 0.27, glow(side.colour(), false), "yous-lamp"));
        ball(scene, Vec3::ZERO, BALL, water(0x58c4dc, 0.42), "yous-ball");
        let plates = Side::ALL.map(|side| {
            let mut parts = Parts::new();
            parts.turned(&[(PLATE, 0.0), (PLATE, 0.035), (PLATE * 0.9, 0.05), (0.0, 0.05)], 36, Vec3::ZERO, Quat::IDENTITY);
            let node = dynamic(scene, room, parts, glow(side.colour(), false), "yous-plate");
            put(scene, node, plan::plate(side), side.turn().inverse());
            node
        });
        let column = |scene: &mut Scene, long: f32, wide: f32, name: &str| {
            let mut parts = Parts::new();
            parts.cone(Vec3::ZERO, Vec3::Y * long, wide * 0.55, wide, 24);
            dynamic(scene, room, parts, water(0x8fe0ee, 0.36), name)
        };
        let jets = [Side::Pink, Side::Green].map(|side| {
            let node = column(scene, HALF.y - BALL + 0.3, JET, "yous-jet");
            put(scene, node, side.lies(0.0, 0.0, 0.0), side.turn().inverse());
            node
        });
        let stream = column(scene, HALF.y + SHAFT - BALL + 0.3, IRIS * 0.9, "yous-stream");
        put(scene, stream, Vec3::Y * (BALL - 0.3), Quat::IDENTITY);

        // By every cabin: a tap, a hook, a mirror, and the ring of three quarters of a minute.
        let mut handles = [wheel; 4];
        for side in Side::ALL {
            let turn = side.turn().inverse();
            let mut tap = Parts::new();
            tap.rod(Vec3::ZERO, Vec3::new(0.0, 0.0, -0.16), 0.03, 10);
            tap.rod(Vec3::new(0.0, 0.0, -0.13), Vec3::new(0.0, -0.13, -0.17), 0.022, 10);
            tap.ring(Vec3::new(0.0, 0.07, -0.08), Vec3::Y, 0.075, 0.014);
            let node = dynamic(scene, room, tap, plain(0xd9b45a, 0.25, 0.8), "yous-tap");
            let [x, y, z] = plan::TAP;
            put(scene, node, side.lies(x, y, z), turn);
            handles[1 + side as usize] = node;
            let mut frame = Parts::new();
            let (a, b, front) = plan::mirror(side);
            for (from, to) in [
                (Vec3::new(a, 0.02, front), Vec3::new(a, 2.2, front)),
                (Vec3::new(b, 0.02, front), Vec3::new(b, 2.2, front)),
                (Vec3::new(a, 2.2, front), Vec3::new(b, 2.2, front)),
            ] {
                frame.rod(from, to, 0.05, 10);
            }
            // A strip of their colour along the floor of the cabin, and the board the ring is on.
            frame.cuboid(Vec3::new(3.0, 0.02, 0.12), Vec3::new(INSIDE, 0.01, SILL + 0.06), Quat::IDENTITY);
            frame.turned(
                &[(0.0, 0.0), (0.95, 0.0), (0.95, 0.06), (0.0, 0.06)],
                40,
                Vec3::new(INSIDE, LINTEL + 1.05, SILL + 0.14),
                Quat::from_rotation_x(-PI * 0.5),
            );
            let node = dynamic(scene, room, frame, plain(side.colour(), 0.5, 0.0), "yous-frame");
            put(scene, node, side.lies(0.0, 0.0, 0.0), turn);
        }
        let mut basket = Parts::new();
        basket.turned(&[(0.42, 0.0), (0.54, 0.42), (0.52, 0.42), (0.40, 0.06), (0.0, 0.06)], 28, Vec3::ZERO, Quat::IDENTITY);
        let basket = dynamic(scene, room, basket, plain(0xb98a4e, 0.9, 0.0), "yous-basket");
        let [x, y, z] = BASKET;
        put(scene, basket, Side::Pink.lies(x, y, z), Quat::IDENTITY);

        let mut pour = Parts::new();
        pour.rod(Vec3::ZERO, Vec3::new(0.0, -1.0, 0.0), 0.016, 8);
        let pour = dynamic(scene, room, pour, water(0xbff0fa, 0.7), "yous-pour");
        let mut ring = Parts::new();
        ring.ring(Vec3::ZERO, Vec3::Z, 1.0, 0.02);
        let ring = dynamic(scene, room, ring, plain(0xfff3d0, 0.3, 0.0).with_emissive(4.0), "yous-ring");
        let ticks = clocks(scene, room);

        let lights = [
            (Vec3::new(5.0, 0.0, 6.0), 0xf2f8ff, 34.0),
            (Vec3::new(5.0, 0.0, -6.0), 0xf2f8ff, 34.0),
            (Vec3::new(-3.0, 0.0, 9.0), 0xfff0dc, 14.0),
        ];
        let lights = lights
            .into_iter()
            .map(|(at, hex, strong)| {
                (scene.add_point_light(PointLight::new(at, hex, strong, 26.0)), at)
            })
            .collect();
        let looks = Self {
            copies,
            robes: Robes::new(scene, room),
            room,
            figures: Vec::with_capacity(MOST + 8),
            round: Round::new(),
            steps: [(Vec3::ZERO, 0.0, 0.0); 3],
            shutter,
            weight,
            wheel,
            bridge,
            bowl,
            iris,
            lamps,
            plates,
            jets,
            stream,
            pour,
            ring,
            ticks,
            told: None,
            lights,
            handles,
        };
        (looks, solids)
    }

    /// Brings everything to where `yous` has it.
    pub fn show(&mut self, scene: &mut Scene, time: f32, yous: &Yous) {
        let side = yous.side;
        for (copy, of) in self.copies.iter().zip(Side::ALL) {
            scene.set_visible(*copy, of == side);
        }
        put(scene, self.room, side.middle(), side.turn());
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.up = side.way(Vec3::X);
        }
        for (light, at) in &self.lights {
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.position = side.own(*at);
            }
        }
        self.works(scene, time, yous);
        self.ticks(scene, yous);
        self.everybody(yous, time);
        let up = -side.down();
        let right = yous.look.cross(up).normalize_or(Vec3::Z);
        let hand = yous.hand_at();
        let elbow = yous.eye + right * 0.42 - up * 0.74 + yous.look * 0.05;
        self.robes.show(scene, &self.figures, ([elbow, hand], side.colour()));
    }

    /// What is worked in the room.
    fn works(&self, scene: &mut Scene, time: f32, yous: &Yous) {
        let bath = yous.shown();
        let green = -Side::Green.down();
        put(scene, self.shutter, green * (bath.up * 2.42), Quat::IDENTITY);
        let [x, _, z] = WHEEL;
        let side_of = Side::Pink.lies(x - 0.6, 2.6 - bath.wound * 0.95, z - 0.35);
        put(scene, self.weight, side_of, Quat::IDENTITY);
        put(
            scene,
            self.wheel,
            Side::Pink.lies(x, WHEEL[1], z),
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
        let gone = match yous.time {
            Time::Open { t } => (t / 1.4).clamp(0.0, 1.0),
            Time::Out => 1.0,
            _ => 0.0,
        };
        let shrinks = Transform::from_translation(Side::Blue.lies(0.0, 0.0, 0.0))
            .with_rotation(blue * Quat::from_rotation_y(gone * 1.6))
            .with_scale(Vec3::new(1.0 - gone, 1.0, 1.0 - gone).max(Vec3::splat(1e-3)));
        if let Some(node) = scene.graph_mut().transform_mut(self.iris) {
            *node = shrinks;
        }
        for (k, side) in Side::ALL.into_iter().enumerate() {
            let on = bath.lamps[k] || yous.open();
            for node in [self.lamps[k], self.plates[k]] {
                if let Some(mut node) = scene.node_mut_by_id(node) {
                    node.set_material(glow(side.colour(), on));
                }
            }
        }
        scene.set_visible(self.stream, yous.open());
        for (k, jet) in self.jets.iter().enumerate() {
            let swells = 1.0 + 0.05 * (time * 5.0 + k as f32).sin();
            if let Some(node) = scene.graph_mut().transform_mut(*jet) {
                node.scale = Vec3::new(swells, 1.0, swells);
            }
        }
        let [x, y, z] = plan::TAP;
        scene.set_visible(self.pour, yous.pours());
        put(
            scene,
            self.pour,
            yous.side.lies(x, y - 0.14, z - 0.17),
            yous.side.turn().inverse(),
        );
        scene.set_visible(self.ring, yous.clap.is_some());
        if let Some(clap) = yous.clap {
            let k = clap.t / super::state::RINGS;
            let face = Quat::from_rotation_arc(Vec3::Z, yous.look);
            let wide = 0.1 + 0.8 * (1.0 - (1.0 - k) * (1.0 - k));
            if let Some(node) = scene.graph_mut().transform_mut(self.ring) {
                *node = Transform::from_translation(clap.at)
                    .with_rotation(face)
                    .with_scale(Vec3::splat(wide * (1.0 - k * k)).max(Vec3::splat(1e-3)));
            }
        }
    }

    /// The ring over every cabin: a tile a second.
    fn ticks(&mut self, scene: &mut Scene, yous: &Yous) {
        let gone = (yous.seconds() as usize).min(TICKS);
        if self.told == Some((gone, yous.side)) {
            return;
        }
        self.told = Some((gone, yous.side));
        if let Some(mesh) = scene.instanced_mesh_mut(self.ticks) {
            // On the large one the first tile is at the top for whoever looks at it.
            let top = [0, TICKS / 4, TICKS / 2][yous.side as usize];
            for i in 0..TICKS * 4 {
                let (tile, side) = match Side::ALL.get(i / TICKS) {
                    Some(side) => (i % TICKS, *side),
                    None => ((i % TICKS + TICKS - top) % TICKS, yous.side),
                };
                let hex = if tile < gone { side.colour() } else { 0xf4f2ea };
                mesh.set_color_at(i, srgb_to_linear(hex_rgb(hex)));
            }
        }
    }
}

/// The tiles of the clocks: one ring over each cabin, and a large one on the wall everybody looks at as they
/// come out, which are in that order.
fn clocks(scene: &mut Scene, room: NodeId) -> NodeId {
    let mut tile = Parts::new();
    tile.cuboid(Vec3::new(0.085, 0.13, 0.03), Vec3::ZERO, Quat::IDENTITY);
    let ticks = InstancedMesh::new(
        Geometry::custom(tile.mesh()),
        plain(0xffffff, 0.3, 0.0),
        TICKS * 4,
    )
    .with_name("yous-ticks")
    .with_pickable(false);
    let ticks = scene.add_instanced_mesh_to(room, ticks);
    if let Some(mesh) = scene.instanced_mesh_mut(ticks) {
        for i in 0..TICKS * 4 {
            let turn = (i % TICKS) as f32 / TICKS as f32 * TAU;
            let off = Vec3::new(turn.sin(), turn.cos(), 0.0);
            let spin = Quat::from_rotation_z(-turn);
            let place = if let Some(side) = Side::ALL.get(i / TICKS) {
                let off = off * 0.8;
                let at = side.lies(INSIDE + off.x, LINTEL + 1.05 + off.y, SILL + 0.06);
                Mat4::from_rotation_translation(side.turn().inverse() * spin, at)
            } else {
                let at = (off * 5.6).with_z(-HALF.z + 0.03);
                Mat4::from_scale_rotation_translation(Vec3::new(6.2, 6.2, 1.0), spin, at)
            };
            mesh.set_matrix_at(i, place);
        }
    }
    ticks
}

/// Places a node.
fn put(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat) {
    if let Some(place) = scene.graph_mut().transform_mut(node) {
        place.position = at;
        place.rotation = turn;
    }
}
