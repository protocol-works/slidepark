//! Everything that is there to be used or that moves at the side: the pot, the coconuts, the tray,
//! the bell and its hats, the bath and its cord, the tea party, the cloud, and the lamps.

mod still;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::cast::{TEA, on_east_wall};
use super::furniture::teapot;
pub use still::{build, tea_light};

use super::kit::{Skin, Skins};
use super::plan::{BELL, CORD, CROWN, Cell, EDGE, GALLERY, HOLLOW, HOOK, PERCH, RAIL, TRAY};
use super::rooms::NUTS;
use super::scenes::{HATS, ROUND};
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3, Toy};
use crate::interact::things::{self, Stuff};

const FLAT: Quat = Quat::IDENTITY;
/// Radius of a coconut.
pub const NUT: f32 = 0.115;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A coconut that starts at `home`.
fn coconut(scene: &mut Scene, stuff: &Stuff, name: &'static str, home: Vec3, green: bool) -> Item {
    let husk = if green {
        stuff.matt(0x7c6a34)
    } else {
        stuff.matt(0x6b4a2a)
    };
    let mut nut = Parts::new();
    nut.sheet(26, 18, |u, w| {
        let (a, b) = (-u * TAU, w * PI);
        let ridge = 1.0 + 0.035 * (a * 3.0).cos() * b.sin() + 0.008 * (a * 23.0).sin() * b.sin();
        let r = NUT * ridge;
        let at = v(
            a.cos() * b.sin() * r,
            -b.cos() * r * 1.12,
            a.sin() * b.sin() * r,
        );
        (at, [a * NUT, b * NUT])
    });
    let mut eyes = Parts::new();
    for k in 0..3_u8 {
        let a = f32::from(k) / 3.0 * TAU;
        eyes.egg(
            v(0.014, 0.008, 0.014),
            v(a.cos() * 0.035, NUT * 1.075, a.sin() * 0.035),
            FLAT,
        );
    }
    let home = Pose3::new(home, Quat::from_rotation_x(0.9));
    let parts = vec![
        nut.spawn(scene, husk, "coconut", home),
        eyes.spawn(scene, stuff.matt(0x24180f), "coconut-eyes", home),
    ];
    Item {
        name,
        parts,
        half: Vec3::splat(NUT),
        home,
        mass: 1.6,
        hold: Quat::from_rotation_x(0.5),
        nature: Nature {
            ball: true,
            ..Nature::PLAIN.with_bounce(0.3).with_density(0.7).kicked()
        },
    }
}

/// Everything loose but the piano, in the order of the indices in `state.rs`.
pub fn items(scene: &mut Scene, stuff: &Stuff) -> Vec<Item> {
    let bucket = things::bucket(scene, stuff, Pose3::new(HOOK, Quat::from_rotation_y(0.4)));
    let mut items = vec![Item {
        name: "fire bucket",
        ..bucket
    }];
    for at in NUTS {
        items.push(coconut(scene, stuff, "coconut", at, false));
    }
    for k in 0..3_u8 {
        let x = (f32::from(k) - 1.0) * 0.27;
        let at = v(
            CROWN.x - 0.28 + x,
            GALLERY + 0.72 + NUT + 0.004,
            CROWN.z + 0.1,
        );
        items.push(coconut(scene, stuff, "coconut", at, true));
    }
    items
}

/// What moves at the side.
#[derive(Clone, Debug)]
pub struct Gear {
    tray: NodeId,
    bell: [NodeId; 2],
    cord: NodeId,
    hats: Vec<(NodeId, Vec3, Vec3, Quat)>,
    pot: NodeId,
    stream: NodeId,
    lamps: Vec<(NodeId, NodeId, Cell)>,
    /// Those that are there in 1936 only.
    pub film: Vec<NodeId>,
}

/// Where the lamp of a room hangs from, in the room's own space.
fn hook(cell: Cell) -> Vec3 {
    let right = match cell {
        Cell::Study | Cell::Loft => 0.0,
        Cell::Bed => 0.95,
        Cell::Parlour => -0.9,
        _ => 0.0,
    };
    let deep = if matches!(cell, Cell::Bar | Cell::Safe | Cell::Desk) {
        1.2
    } else {
        1.75
    };
    v(right, cell.size().y, -deep)
}

/// Where the light of the lamp in `cell` comes from.
pub fn light(cell: Cell) -> Vec3 {
    let hang = length(cell);
    let at = hook(cell) - Vec3::Y * (hang + 0.1);
    cell.foot() + cell.turn() * at
}

fn length(cell: Cell) -> f32 {
    match cell {
        Cell::Bed | Cell::Parlour => 1.3,
        Cell::Safe => 0.5,
        _ => 0.75,
    }
}

/// Builds what moves.
pub fn gear(scene: &mut Scene, stuff: &Stuff, skins: &Skins) -> Gear {
    let brass = stuff.metal(0xcda24e, 0.22);
    let origin = Pose3::new(Vec3::ZERO, FLAT);
    let mut film = Vec::new();
    let mut tray = Parts::new();
    tray.turned(
        &[
            (0.001, -0.02),
            (0.1, -0.016),
            (0.17, 0.0),
            (0.185, 0.03),
            (0.192, 0.034),
            (0.178, 0.004),
            (0.1, -0.008),
            (0.001, -0.012),
        ],
        36,
        Vec3::ZERO,
        FLAT,
    );
    let tray = tray.spawn(scene, brass, "tray", Pose3::new(TRAY, FLAT));

    let at = Pose3::new(BELL, FLAT);
    let mut foot = Parts::new();
    foot.turned(
        &[
            (0.07, -0.038),
            (0.07, -0.028),
            (0.06, -0.02),
            (0.02, -0.018),
            (0.012, 0.0),
        ],
        28,
        Vec3::ZERO,
        FLAT,
    );
    let foot = foot.spawn(scene, stuff.metal(0x35363a, 0.4), "desk-bell-foot", at);
    let mut dome = Parts::new();
    dome.turned(
        &[
            (0.062, -0.018),
            (0.064, -0.014),
            (0.058, 0.012),
            (0.038, 0.034),
            (0.012, 0.042),
            (0.008, 0.044),
            (0.008, 0.055),
            (0.015, 0.058),
            (0.014, 0.066),
            (0.001, 0.068),
        ],
        34,
        Vec3::ZERO,
        FLAT,
    );
    let dome = dome.spawn(scene, brass, "desk-bell", at);

    let mut cord = Parts::new();
    cord.rod(Vec3::ZERO, Vec3::Y * 2.9, 0.007, 6);
    cord.turned(
        &[
            (0.001, -0.07),
            (0.028, -0.06),
            (0.03, -0.02),
            (0.014, 0.0),
            (0.02, 0.012),
            (0.001, 0.02),
        ],
        18,
        Vec3::ZERO,
        FLAT,
    );
    let cord = cord.spawn(
        scene,
        skins.of(Skin::Velvet).1,
        "bath-cord",
        Pose3::new(CORD, FLAT),
    );

    // The hats of the porter who is always somewhere else: where each starts and comes up to.
    let felt = stuff.matt(0x7a2028).with_double_sided(true);
    let desk = Cell::Desk.foot();
    let places: [(Vec3, Vec3, Quat); HATS] = [
        (
            desk + v(-0.75, 0.85, -0.95),
            desk + v(-0.75, 1.42, -0.95),
            FLAT,
        ),
        (
            desk + v(0.62, 0.6, -0.95),
            desk + v(0.5, 1.5, -0.95),
            Quat::from_rotation_z(-0.12),
        ),
        (
            desk + v(1.65, 0.25, -0.75),
            desk + v(1.65, 0.93, -0.7),
            Quat::from_rotation_z(0.1),
        ),
        (
            desk + v(1.32, 0.9, -0.62),
            desk + v(1.25, 1.75, -0.6),
            Quat::from_rotation_z(-0.3),
        ),
        (
            desk + v(-1.1, 4.5, 0.05),
            desk + v(-1.1, 3.72, 0.08),
            Quat::from_rotation_z(PI),
        ),
        (
            HOLLOW + v(0.0, -0.5, 0.0),
            HOLLOW + v(0.3, 0.32, 0.2),
            Quat::from_rotation_z(-0.25),
        ),
    ];
    let hats = places
        .into_iter()
        .map(|(from, to, turn)| {
            let mut hat = Parts::new();
            // A pillbox with a strap, as porters wear.
            hat.turned(
                &[
                    (0.094, 0.0),
                    (0.1, 0.0),
                    (0.1, 0.075),
                    (0.092, 0.084),
                    (0.001, 0.086),
                ],
                30,
                Vec3::ZERO,
                FLAT,
            )
            .bent(
                &[
                    v(-0.098, 0.01, 0.0),
                    v(-0.07, -0.13, 0.02),
                    v(0.0, -0.18, 0.03),
                    v(0.07, -0.13, 0.02),
                    v(0.098, 0.01, 0.0),
                ],
                0.005,
                6,
            );
            for k in 0..9_u8 {
                let a = f32::from(k) / 9.0 * TAU;
                hat.egg(
                    Vec3::splat(0.009),
                    v(a.cos() * 0.1, 0.04, a.sin() * 0.1),
                    FLAT,
                );
            }
            let node = hat.spawn(scene, felt, "porter-hat", Pose3::new(from, turn));
            things::unshadowed(scene, node);
            (node, from, to, turn)
        })
        .collect();

    let mut pot = Parts::new();
    teapot(&mut pot, Vec3::ZERO);
    let pot = pot.spawn(scene, skins.of(Skin::Enamel).1, "tea-pot", origin);
    let mut stream = Parts::new();
    stream.cone(Vec3::ZERO, Vec3::NEG_Y, 0.006, 0.0035, 8);
    let stream = stream.spawn(scene, stuff.plastic(0x8a4a1c), "tea-stream", origin);
    film.push(stream);

    let (dead, lit) = skins.of(Skin::Lamp);
    let _ = dead;
    let lamps = Cell::ALL
        .into_iter()
        .map(|cell| {
            let hang = length(cell);
            let at = Pose3::new(cell.foot() + cell.turn() * hook(cell), cell.turn());
            let mut frame = Parts::new();
            frame
                .turned(
                    &[(0.001, 0.0), (0.09, -0.004), (0.08, -0.03), (0.015, -0.05)],
                    20,
                    Vec3::ZERO,
                    FLAT,
                )
                .rod(Vec3::ZERO, Vec3::NEG_Y * hang, 0.008, 8)
                .egg(v(0.045, 0.06, 0.045), Vec3::NEG_Y * hang, FLAT);
            let mut shade = Parts::new();
            for k in 0..5_u8 {
                let a = f32::from(k) / 5.0 * TAU;
                let way = v(a.cos(), 0.0, a.sin());
                let root = Vec3::NEG_Y * hang;
                let end = root + way * 0.27 + Vec3::Y * 0.05;
                frame.bent(
                    &[
                        root,
                        root + way * 0.12 - Vec3::Y * 0.07,
                        root + way * 0.25 - Vec3::Y * 0.02,
                        end,
                    ],
                    0.009,
                    8,
                );
                shade.turned(
                    &[(0.03, 0.0), (0.066, 0.055), (0.075, 0.12), (0.07, 0.125)],
                    16,
                    end,
                    FLAT,
                );
            }
            let frame = frame.spawn(scene, brass, "chandelier", at);
            let shade = shade.spawn(scene, lit, "chandelier-shade", at);
            things::unshadowed(scene, shade);
            things::unshadowed(scene, frame);
            (frame, shade, cell)
        })
        .collect();
    let _ = (EDGE, RAIL, PERCH);
    Gear {
        tray,
        bell: [foot, dome],
        cord,
        hats,
        pot,
        stream,
        lamps,
        film,
    }
}

impl Gear {
    /// The bell and the cord as things to use.
    pub fn toys(&self) -> Vec<Toy> {
        vec![
            Toy {
                name: "bell",
                verb: "Ring",
                focus: BELL,
                radius: 0.16,
                parts: self.bell.to_vec(),
                states: 1,
                start: 0,
                wheel: None,
            },
            Toy {
                name: "cord",
                verb: "Pull",
                focus: CORD,
                radius: 0.18,
                parts: vec![self.cord],
                states: 1,
                start: 0,
                wheel: None,
            },
        ]
    }

    /// The shades of the lamps, which burn in 1936.
    pub fn shades(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.lamps.iter().map(|(_, shade, _)| *shade)
    }

    /// The porter's hats.
    pub fn hats(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.hats.iter().map(|(hat, ..)| *hat)
    }

    /// Puts everything where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let mut put = |node: NodeId, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        put(
            self.tray,
            TRAY,
            Quat::from_rotation_x(-1.05 * hotel.tipped),
            Vec3::ONE,
        );
        let scenes = &hotel.scenes;
        let ring = (scenes.since * 60.0).sin() * (-scenes.since * 9.0).exp();
        let rung = if scenes.rings > 0 { ring * 0.05 } else { 0.0 };
        put(self.bell[1], BELL, Quat::from_rotation_z(rung), Vec3::ONE);
        let pulled = scenes.bath.map_or(0.0, |t| (t * 2.4).min(PI).sin() * 0.14);
        put(self.cord, CORD - Vec3::Y * pulled, FLAT, Vec3::ONE);
        for ((node, from, to, turn), up) in self.hats.iter().zip(scenes.hats) {
            let spin = Quat::from_rotation_y((1.0 - up) * 2.5);
            let small = Vec3::splat(if up > 0.02 { 1.0 } else { 0.001 });
            put(*node, from.lerp(*to, up), *turn * spin, small);
        }
        // The pot goes round by itself: up, over a cup, tilts, and back; then the other cup.
        let wall = on_east_wall();
        let t = scenes.tea;
        let half = ROUND * 0.5;
        let side = if t < half { -1.0 } else { 1.0 };
        let k = t.rem_euclid(half) / half;
        let lift = super::fall::smooth(k / 0.18) * (1.0 - super::fall::smooth((k - 0.72) / 0.2));
        let tilt =
            super::fall::smooth((k - 0.22) / 0.12) * (1.0 - super::fall::smooth((k - 0.58) / 0.1));
        let rest = v(0.02, 0.725, 0.02);
        let over = v(side * 0.36, 1.02, 0.13);
        let own = rest.lerp(over, lift);
        // Its spout is to its left.
        let turn = Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 } * lift)
            * Quat::from_rotation_z(0.75 * tilt);
        put(self.pot, TEA + wall * own, wall * turn, Vec3::ONE);
        let spout = own + turn * v(-0.15, 0.125, 0.0);
        let fall = (spout.y - 0.76).max(0.0);
        let flows = if tilt > 0.85 { fall } else { 0.0 };
        put(
            self.stream,
            TEA + wall * spout,
            wall,
            Vec3::new(1.0, flows.max(0.0005), 1.0),
        );
        for (frame, shade, cell) in &self.lamps {
            let swing = hotel.swings[*cell as usize].angle;
            let turn =
                cell.turn() * Quat::from_rotation_z(swing.x) * Quat::from_rotation_x(swing.y);
            let at = cell.foot() + cell.turn() * hook(*cell);
            put(*frame, at, turn, Vec3::ONE);
            put(*shade, at, turn, Vec3::ONE);
        }
    }
}
