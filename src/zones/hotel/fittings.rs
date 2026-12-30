//! Everything that is there to be used or that moves at the side: the pot, the coconuts, the bell and
//! its hats, the bath and its cord, the tea party, the cloud, and the lamps.

mod still;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::cast::{PAGE, POURER, TEA, on_east_wall};
use super::fall::smooth;
use super::furniture::{POT, teapot};
use still::CUP;
pub use still::{bath_light, build, tea_light, tub};

use super::kit::{Skin, Skins, hash};
pub use super::nut::NUT;
use super::nut::coconut;
use super::plan::{BATH, BELL, CORD, CROWN, Cell, GALLERY, HOLLOW, HOOK};
use super::rooms::NUTS;
use super::scenes::{HATS, ROUND};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Pose3, Toy};
use crate::interact::things::{self, Stuff};

const FLAT: Quat = Quat::IDENTITY;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Everything loose but the piano, in the order of the indices in `state.rs`; `coats` are the coir of
/// a coconut and what its eyes are made of.
pub fn items(scene: &mut Scene, stuff: &Stuff, coats: [StandardMaterial; 2]) -> Vec<Item> {
    let bucket = things::bucket(scene, stuff, Pose3::new(HOOK, Quat::from_rotation_y(0.4)));
    let mut items = vec![Item {
        name: "fire bucket",
        ..bucket
    }];
    for (k, at) in NUTS.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(0.4 - 1.3 * k as f32) * Quat::from_rotation_x(0.8);
        items.push(coconut(scene, coats, at, turn));
    }
    for k in 0..WINDFALLS.len() {
        let turn = Quat::from_rotation_y(0.9 * k as f32 - 1.9) * Quat::from_rotation_x(0.75);
        items.push(coconut(scene, coats, windfall(k), turn));
    }
    items
}

/// The coconuts under the bunch they fell from, from the crown of the palm.
const WINDFALLS: [(f32, f32); 3] = [(-0.60, 0.06), (-0.42, 0.13), (-0.235, 0.10)];

/// Where the one with the number `index` lies.
pub fn windfall(index: usize) -> Vec3 {
    let (x, z) = WINDFALLS[index.min(WINDFALLS.len() - 1)];
    v(CROWN.x + x, GALLERY + 0.72 + NUT + 0.004, CROWN.z + z)
}

/// What moves at the side.
#[derive(Clone, Debug)]
pub struct Gear {
    bell: [NodeId; 2],
    cord: NodeId,
    hats: Vec<(NodeId, Vec3, Vec3, Quat)>,
    pot: NodeId,
    stream: NodeId,
    /// Tea that does not know where down is, one lump of sugar, and what jumps out of a bath.
    drops: NodeId,
    pub lump: NodeId,
    splash: NodeId,
    lamps: Vec<(NodeId, NodeId, Cell)>,
    /// Those that are there in 1936 only.
    pub film: Vec<NodeId>,
}

/// The mouth of the pot's spout from the middle of its foot, to the left.
const SPOUT: Vec2 = Vec2::new(0.15 * POT, 0.125 * POT);
/// How far the middle of a lump of sugar is over the palm it lies on.
const ON_GLOVE: f32 = 0.055;
/// Seconds a splash lasts.
const SPLASH: f32 = 1.15;

/// Where the lump of sugar is: on the glove of whoever holds it out.
pub fn sugar() -> Vec3 {
    super::cast::glove() + on_east_wall() * Vec3::Y * ON_GLOVE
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
    cord.rod(Vec3::ZERO, Vec3::Y * 3.12, 0.007, 6);
    cord.turned(
        &[(0.001, 3.07), (0.036, 3.09), (0.038, 3.11), (0.001, 3.11)],
        16,
        Vec3::ZERO,
        FLAT,
    );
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
            // A pillbox with a band and a strap, as porters wear.
            hat.turned(
                &[
                    (0.088, 0.0),
                    (0.094, 0.0),
                    (0.099, 0.004),
                    (0.099, 0.026),
                    (0.094, 0.03),
                    (0.1, 0.082),
                    (0.094, 0.09),
                    (0.05, 0.094),
                    (0.001, 0.095),
                ],
                30,
                Vec3::ZERO,
                FLAT,
            )
            .bent(
                &[
                    v(-0.093, 0.012, 0.0),
                    v(-0.08, -0.06, 0.03),
                    v(0.0, -0.1, 0.05),
                    v(0.08, -0.06, 0.03),
                    v(0.093, 0.012, 0.0),
                ],
                0.0045,
                6,
            )
            .knob(v(0.011, 0.007, 0.011), v(0.0, 0.098, 0.0), FLAT);
            let node = hat.spawn(scene, felt, "porter-hat", Pose3::new(from, turn));
            things::unshadowed(scene, node);
            (node, from, to, turn)
        })
        .collect();

    let mut pot = Parts::new();
    teapot(&mut pot, Vec3::ZERO);
    let pot = pot.spawn(scene, skins.of(Skin::Enamel).1, "tea-pot", origin);
    let mut stream = Parts::new();
    let run = [0.0135_f32, 0.0115, 0.0125, 0.010, 0.0115, 0.0095];
    for (k, pair) in run.windows(2).enumerate() {
        let y = k as f32 / 5.0;
        stream.cone(
            Vec3::NEG_Y * y,
            Vec3::NEG_Y * (y + 0.2),
            pair[0],
            pair[1],
            10,
        );
    }
    let wet = stuff.plastic(0x8a4a1c);
    let stream = stream.spawn(scene, wet, "tea-stream", origin);
    let mut drops = Parts::new();
    // One large blob on a neck, and three that have come off it.
    let blob = |a: f32, b: f32| 1.0 + 0.10 * (3.0 * a).sin() * b.sin() + 0.07 * (2.0 * b).cos();
    drops.sheet(30, 18, |u, w| {
        let (a, b) = (-u * TAU, w * PI);
        let way = v(a.cos() * b.sin(), -b.cos(), a.sin() * b.sin());
        let neck = 0.75 * (((-way.y - 0.55) / 0.45).max(0.0)).powi(2);
        let at = way * (0.088 * (blob(a, b) + neck)) + Vec3::Y * 0.14;
        (at, [a, b])
    });
    for (at, size) in [
        (v(0.115, 0.27, 0.02), 0.028),
        (v(-0.065, 0.32, -0.03), 0.019),
        (v(0.03, 0.36, 0.05), 0.012),
    ] {
        drops.egg(
            v(size, size * 1.25, size),
            at,
            Quat::from_rotation_z(at.x * 9.0),
        );
    }
    // Without a colour, and too thin a tea for one.
    let pale = plain(0x7d7770, 0.08, 0.0);
    let drops = drops.spawn(scene, pale, "tea-drops", origin);
    let mut lump = Parts::new();
    lump.block(Vec3::splat(0.044), 0.005, Vec3::ZERO, FLAT);
    let white = plain(0xf2ede0, 0.7, 0.0);
    let lump = lump.spawn(
        scene,
        white,
        "sugar-lump",
        Pose3::new(sugar(), on_east_wall()),
    );
    let mut splash = Parts::new();
    // A crown of water with drops at its points, and a column in the middle.
    let rim = |a: f32| 0.22 + 0.10 * (a * 5.5).sin().abs() + 0.05 * (a * 3.0 + 1.0).sin();
    let crown = |u: f32, w: f32, inside: f32| {
        let a = u * TAU;
        let out = 0.15 + 0.20 * w * w - inside;
        (v(a.cos() * out, rim(a) * w, a.sin() * out * 0.75), [a, w])
    };
    splash
        .sheet(66, 7, |u, w| crown(1.0 - u, w, 0.0))
        .sheet(66, 7, |u, w| crown(u, w, 0.007));
    for k in 0..11_u8 {
        let a = (f32::from(k) + 0.5) / 11.0 * TAU;
        let at = v(a.cos() * 0.37, rim(a) + 0.03, a.sin() * 0.28);
        splash.egg(
            Vec3::splat(0.012 + 0.008 * (f32::from(k) * 0.618).fract()),
            at,
            FLAT,
        );
    }
    splash
        .cone(Vec3::ZERO, Vec3::Y * 0.42, 0.07, 0.022, 12)
        .egg(v(0.034, 0.05, 0.034), Vec3::Y * 0.47, FLAT)
        .egg(Vec3::splat(0.022), v(0.01, 0.6, 0.0), FLAT);
    for k in 0..34_u32 {
        let h = |s: u32| hash(k, 2700 + s);
        let a = h(1) * TAU;
        let out = 0.25 + 0.85 * h(2);
        let high = (1.0 - 0.75 * out * out).max(0.0) + 0.35 * h(4);
        let at = v(a.cos() * out * 0.42, high * 0.62, a.sin() * out * 0.34);
        let size = 0.008 + 0.014 * h(3);
        splash.egg(v(size, size * 1.5, size), at, FLAT);
    }
    let clear = plain(0xd3dee1, 0.08, 0.0);
    let splash = splash.spawn(scene, clear, "bath-splash", Pose3::new(BATH, FLAT));
    film.extend([stream, drops, lump, splash]);
    for node in [stream, drops, lump, splash] {
        things::unshadowed(scene, node);
    }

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
    Gear {
        bell: [foot, dome],
        cord,
        hats,
        pot,
        stream,
        drops,
        lump,
        splash,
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
        let scenes = &hotel.scenes;
        let ring = (scenes.since * 60.0).sin() * (-scenes.since * 9.0).exp();
        let rung = if scenes.rings > 0 { ring * 0.05 } else { 0.0 };
        put(self.bell[1], BELL, Quat::from_rotation_z(rung), Vec3::ONE);
        let pulled = scenes.plug.map_or(0.0, |t| (t * 2.4).min(PI).sin() * 0.14);
        put(self.cord, CORD - Vec3::Y * pulled, FLAT, Vec3::ONE);
        // The first of the hats is on his head when he comes himself.
        let (page, worn) = hotel.guests[PAGE].posture().hat;
        for (n, ((node, from, to, turn), up)) in self.hats.iter().zip(scenes.hats).enumerate() {
            if n == 0 && scenes.porter() {
                put(*node, page + worn * v(0.0, 0.07, 0.0), worn, Vec3::ONE);
                continue;
            }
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
        let lift = smooth(k / 0.18) * (1.0 - smooth((k - 0.72) / 0.2));
        let tilt = smooth((k - 0.22) / 0.12) * (1.0 - smooth((k - 0.58) / 0.1));
        let rest = v(0.0, 0.725, 0.29);
        // The mouth of the spout comes over the middle of the cup.
        let over = v(
            side * (CUP.x + SPOUT.x * 0.73 + SPOUT.y * 0.68),
            0.93,
            CUP.z,
        );
        let own = rest.lerp(over, lift);
        // Its spout is to its left.
        let turn = Quat::from_rotation_y(if side < 0.0 { PI } else { 0.0 } * lift)
            * Quat::from_rotation_z(0.75 * tilt);
        put(self.pot, TEA + wall * own, wall * turn, Vec3::ONE);
        let spout = own + turn * v(-SPOUT.x, SPOUT.y, 0.0);
        let fall = (spout.y - CUP.y - 0.074).max(0.0);
        let pours = tilt > 0.85;
        let flows = if pours && scenes.sweet.is_some() {
            fall
        } else {
            0.0
        };
        put(
            self.stream,
            TEA + wall * spout,
            wall,
            Vec3::new(1.0, flows.max(0.0005), 1.0),
        );
        // What it pours instead hangs about over the table until it is gone.
        let since = ((k - 0.27) / 0.6).clamp(0.0, 1.0);
        let there = scenes.sweet.is_none() && since > 0.0 && since < 1.0;
        let size = if there {
            (since * 9.0).min(1.0) * (1.0 - smooth((since - 0.86) / 0.14))
        } else {
            0.001
        };
        // It grows out of the spout, hangs there on its neck, and in the end lets go of it.
        let off = smooth((since - 0.62) / 0.38);
        let away = spout + v(side * 0.10, 0.34, 0.12) * off;
        let beat = scenes.tea * 5.0;
        let wobble = v(
            1.0 + 0.13 * beat.sin(),
            1.0 - 0.13 * beat.sin(),
            1.0 + 0.10 * (beat * 0.8 + 1.0).sin(),
        );
        put(
            self.drops,
            TEA + wall * away,
            wall * Quat::from_rotation_y(since * 2.0)
                * Quat::from_rotation_z(0.25 * (beat * 0.5).sin()),
            (wobble * size).max(Vec3::splat(0.001)),
        );
        // The lump hops into the cup on the left.
        let hop = scenes.sweet.map_or(0.0, |t| (t / 0.55).min(1.0));
        let cup = TEA + wall * (CUP * v(-1.0, 1.0, 1.0) + Vec3::Y * 0.06);
        // On a palm that is as steady as a palm can be.
        let lies = hotel.guests[POURER].posture().palm + wall * Vec3::Y * ON_GLOVE;
        let arc = wall * Vec3::Y * (0.6 * hop * (1.0 - hop));
        let whole = if hop < 1.0 { 1.0 } else { 0.001 };
        put(
            self.lump,
            lies.lerp(cup, hop) + arc,
            wall * Quat::from_rotation_x(hop * 9.0),
            Vec3::splat(whole),
        );
        // A splash falls the way the bath does: up.
        let (at, t) = hotel.splash;
        let wide = (t / SPLASH).min(1.0);
        // Up at once, and slowly back.
        let high = (wide.powf(0.6) * PI).sin();
        put(
            self.splash,
            at,
            Quat::from_rotation_x(PI),
            Vec3::new(0.55 + 0.85 * wide, 1.35 * high, 0.55 + 0.85 * wide).max(Vec3::splat(0.001)),
        );
        let film = hotel.year == Year::Film;
        scene.set_visible(self.splash, film && wide < 1.0);
        scene.set_visible(self.drops, film && there);
        let mut put = |node: NodeId, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        for (frame, shade, cell) in &self.lamps {
            let swing = hotel.swings[*cell as usize].angle;
            let turn =
                cell.turn() * Quat::from_rotation_z(swing.x) * Quat::from_rotation_x(swing.y);
            let at = cell.foot() + cell.turn() * hook(*cell);
            // A ballroom has the biggest, and it stands up in the middle of the picture.
            let size = Vec3::splat(if *cell == Cell::Ball { 1.6 } else { 1.0 });
            put(*frame, at, turn, size);
            put(*shade, at, turn, size);
        }
    }
}
