//! What stands about: the boat, the boards on the path of the moon, the pot of red paint, the post of
//! the lifebuoy, the wind machine, the sheet of thunder and the crate of fish.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::{BOARD, BOAT, CRATE, FLOOR, HOOK, POT, SHEET, WIND};
use super::shell::Set;
use super::tower::plank;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{Stuff, tiny, unshadowed};
use crate::zone::Collider;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn at(position: Vec3) -> Pose3 {
    Pose3::new(position, Quat::IDENTITY)
}

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Props {
    /// The boat's hull, its planks and its lantern.
    pub boat: [NodeId; 3],
    pub boards: [NodeId; 3],
    /// The slivers of light that turn into boards, far to near.
    pub glitter: NodeId,
    pub drum: NodeId,
    pub sheet: NodeId,
    pub coin: NodeId,
    /// The rope of the boat, a metre of it along `X`, and the ring it is made fast to.
    pub rope: NodeId,
    pub ring: NodeId,
    /// The lost reel.
    pub reel: NodeId,
    /// What floats up with the tide, and where it stands.
    pub floats: Vec<(NodeId, Vec3, f32)>,
    /// The rain.
    pub rain: NodeId,
}

/// Slivers of light on the water, and where each lies.
pub const GLITTER: u8 = 46;

/// Builds them.
pub fn build(set: &mut Set<'_>, stuff: &Stuff) -> Props {
    let boat = boat(set, stuff);
    let boards = [0_u32, 1, 2].map(|index| {
        let mut parts = Parts::new();
        for k in 0..5_u8 {
            let wide = 2.0 * BOARD.x / 5.0;
            let x = (f32::from(k) - 2.0) * wide;
            let long = 2.0 * BOARD.y - 0.10 * (f32::from(k) * 2.4 + index as f32).sin().abs();
            let turn = Quat::from_rotation_y(FRAC_PI_2);
            plank(&mut parts, v(long, 0.05, wide - 0.012), v(x, -0.025, 0.0), turn, index * 5 + u32::from(k));
        }
        for z in [-0.6_f32, 0.6] {
            parts.cuboid(v(2.0 * BOARD.x - 0.06, 0.07, 0.12), v(0.0, -0.085, z), Quat::IDENTITY);
        }
        // Bleached: the moon has been on them.
        let skin = set.skins.jetty.with_color_hex(0xf2f3f4);
        let node = parts.spawn(set.scene, skin, "board", at(Vec3::NEG_Y * 60.0));
        set.loose.push(node);
        node
    });
    let glitter = {
        let mut one = Parts::new();
        one.cuboid(v(1.0, 0.012, 1.0), Vec3::ZERO, Quat::IDENTITY);
        let skin = set.skins.jetty.with_color_hex(0xe6eaec).with_emissive(0.05);
        let mut all = InstancedMesh::new(Geometry::custom(one.mesh()), skin, usize::from(GLITTER));
        all.name = "glitter".into();
        all.cast_shadow = false;
        set.scene.add_instanced_mesh(all)
    };
    pot(set, stuff);
    post(set, stuff);
    let drum = wind(set);
    let sheet = thunder(set);
    let coin = {
        let mut parts = Parts::new();
        parts.turned(&[(0.001, -0.0015), (0.019, -0.0015), (0.02, 0.0), (0.019, 0.0015), (0.001, 0.0015)], 20, Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2));
        parts.spawn(set.scene, stuff.metal(0xd9dce0, 0.25), "film-coin", at(Vec3::ZERO))
    };
    tiny(set.scene, coin);
    set.loose.push(coin);
    let far = at(Vec3::NEG_Y * 60.0);
    let rope = {
        let mut parts = Parts::new();
        parts.rod(Vec3::ZERO, Vec3::X, 0.014, 8);
        parts.spawn(set.scene, stuff.matt(0xb39a6c), "boat-rope", far)
    };
    let ring = {
        let mut parts = Parts::new();
        parts.ring(Vec3::ZERO, Vec3::Y, 0.05, 0.011).ring(v(-0.085, 0.0, 0.0), Vec3::Z, 0.04, 0.009);
        parts.spawn(set.scene, set.skins.iron, "boat-ring", far)
    };
    let reel = reel(set, stuff, far);
    for node in [rope, ring, reel] {
        unshadowed(set.scene, node);
        set.loose.push(node);
    }
    let floats = floats(set, stuff);
    let rain = {
        let mut one = Parts::new();
        one.cuboid(v(0.004, 0.34, 0.004), Vec3::ZERO, Quat::IDENTITY);
        let skin = plain(0xdfe8ee, 0.3, 0.0).with_emissive(0.5).with_opacity(0.4);
        let mut all = InstancedMesh::new(Geometry::custom(one.mesh()), skin, 260);
        all.name = "rain".into();
        all.cast_shadow = false;
        set.scene.add_instanced_mesh(all)
    };
    Props {
        boat,
        boards,
        glitter,
        drum,
        sheet,
        coin,
        rope,
        ring,
        reel,
        floats,
        rain,
    }
}

/// A flat-bottomed red punt with a lantern at its bow. Its origin is the middle of its deck.
fn hull(parts: &mut Parts) {
    let (hx, hz) = (BOAT.x, BOAT.y);
    // The bow and the stern rise and draw in.
    let shape = |k: f32, u: f32, out: f32| {
        let z = (k - 0.5) * 2.0;
        let end = z.abs().powi(4);
        let half = (hx + out) * (1.0 - 0.20 * end);
        // Round the hull from gunwale to gunwale.
        let a = u * std::f32::consts::PI;
        let x = -a.cos();
        let x = x.signum() * x.abs().powf(0.55) * half;
        let deep = a.sin().powf(0.6);
        let y = 0.10 + 0.17 * end - deep * (0.42 - 0.28 * end);
        v(x, y, z * (hz + out))
    };
    parts.sheet(22, 28, |u, k| (shape(k, u, 0.0), [u * 1.6, k * 2.6]));
    parts.sheet(22, 28, |u, k| (shape(k, 1.0 - u, -0.035) + Vec3::Y * 0.012, [u * 1.6, k * 2.6]));
    for side in [0.0_f32, 1.0] {
        let rail: Vec<Vec3> = (0..=14).map(|k| shape(k as f32 / 14.0, side, -0.015) + Vec3::Y * 0.01).collect();
        parts.bent(&rail, 0.026, 8);
    }
    for end in [0.0_f32, 1.0] {
        let rail: Vec<Vec3> = (0..=8).map(|k| shape(end, k as f32 / 8.0, -0.01).with_y(0.28)).collect();
        parts.bent(&rail, 0.026, 8);
        let z = (end - 0.5) * 2.0 * (hz - 0.03);
        parts.cuboid(v(1.15, 0.2, 0.03), v(0.0, 0.17, z), Quat::IDENTITY);
    }
}

fn boat(set: &mut Set<'_>, stuff: &Stuff) -> [NodeId; 3] {
    let red = set.skins.tower.with_color_hex(0xc23b28);
    let mut shell = Parts::new();
    hull(&mut shell);
    let mut deck = Parts::new();
    for k in 0..6_u8 {
        let wide = 1.34 / 6.0;
        let x = (f32::from(k) - 2.5) * wide;
        plank(&mut deck, v(2.36, 0.03, wide - 0.012), v(x, -0.015, 0.0), Quat::from_rotation_y(FRAC_PI_2), 60 + u32::from(k));
    }
    let mut lamp = Parts::new();
    let foot = v(0.52, 0.05, -1.12);
    lamp.rod(foot, foot + Vec3::Y * 1.5, 0.018, 8)
        .bent(&[foot + Vec3::Y * 1.5, foot + v(-0.05, 1.62, 0.0), foot + v(-0.16, 1.6, 0.0)], 0.013, 8)
        .ring(foot + v(-0.17, 1.56, 0.0), Vec3::Z, 0.022, 0.005)
        .turned(&[(0.001, 0.0), (0.06, 0.0), (0.06, 0.02), (0.045, 0.03), (0.045, 0.17), (0.065, 0.18), (0.03, 0.23), (0.001, 0.24)], 12, foot + v(-0.17, 1.3, 0.0), Quat::IDENTITY);
    let mut wreck = Parts::new();
    hull(&mut wreck);
    let below = at(Vec3::NEG_Y * 60.0);
    let nodes = [
        shell.spawn(set.scene, red.with_double_sided(false), "boat", below),
        deck.spawn(set.scene, set.skins.jetty, "boat-deck", below),
        lamp.spawn(set.scene, stuff.metal(0x9a7a3c, 0.35).with_emissive(0.25), "boat-lamp", below),
    ];
    set.loose.extend(nodes);
    // Today it lies in a corner of the tank with its paint gone.
    let lies = Pose3::new(WRECKED, Quat::from_rotation_y(0.9) * Quat::from_rotation_z(0.34));
    let faded = set.skins.tower.with_color_hex(0x9a7268);
    let node = wreck.spawn(set.scene, faded, "today-boat", lies);
    set.loose.push(node);
    nodes
}

/// Where the wreck of the boat lies.
const WRECKED: Vec3 = Vec3::new(5.7, FLOOR + 0.42, 6.2);

/// What is solid about it.
pub fn wreck() -> Collider {
    Collider::cuboid_yaw(WRECKED - Vec3::Y * 0.1, v(1.5, 0.6, 2.5), 0.9)
}

/// Red paint, left between two waves, still dripping.
fn pot(set: &mut Set<'_>, stuff: &Stuff) {
    let base = POT.with_y(FLOOR);
    let mut tin = Parts::new();
    // It stands on a box, so that it shows over the crests.
    tin.turned(
        &[(0.001, 0.0), (0.105, 0.0), (0.11, 0.01), (0.11, 0.2), (0.116, 0.205), (0.11, 0.21), (0.1, 0.2), (0.1, 0.17), (0.001, 0.17)],
        28,
        base,
        Quat::IDENTITY,
    )
    .bent(&[base + v(-0.11, 0.18, 0.0), base + v(-0.1, 0.3, 0.05), base + v(0.0, 0.35, 0.08), base + v(0.1, 0.3, 0.05), base + v(0.11, 0.18, 0.0)], 0.004, 6);
    set.trim(tin, stuff.metal(0xa9a59b, 0.45), "pot");
    let mut paint = Parts::new();
    paint.turned(&[(0.001, 0.178), (0.1, 0.178), (0.1, 0.17)], 28, base, Quat::IDENTITY);
    for k in 0..7_u8 {
        let a = f32::from(k) * 0.52 + 0.4;
        let long = 0.06 + 0.12 * (f32::from(k) * 2.7).sin().abs();
        let (s, c) = a.sin_cos();
        let top = base + v(c * 0.112, 0.207, s * 0.112);
        paint.rod(top, top - Vec3::Y * long, 0.009, 6).egg(v(0.012, 0.017, 0.012), top - Vec3::Y * long, Quat::IDENTITY);
    }
    let brush = base + v(0.05, 0.2, 0.02);
    paint.cuboid(v(0.05, 0.05, 0.015), brush + v(0.08, 0.07, 0.0), Quat::from_rotation_z(-0.7));
    let red = plain(0xc01f16, 0.22, 0.0).with_clearcoat(0.7, 0.15);
    let node = set.trim(paint, red, "pot-paint");
    unshadowed(set.scene, node);
    let mut handle = Parts::new();
    handle.cuboid(v(0.18, 0.025, 0.012), brush + v(0.17, 0.145, 0.0), Quat::from_rotation_z(0.68));
    set.trim(handle, stuff.timber(0xb08a55), "pot");
    set.colliders.push(Collider::cylinder(base, 0.12, 0.2));
}

/// The lost reel, on its edge: two flanges with holes to look through, and the film between them.
fn reel(set: &mut Set<'_>, stuff: &Stuff, home: Pose3) -> NodeId {
    let mut parts = Parts::new();
    for x in [-0.024_f32, 0.024] {
        parts.ring(Vec3::X * x, Vec3::X, 0.19, 0.009).ring(Vec3::X * x, Vec3::X, 0.055, 0.007);
        for k in 0..5_u8 {
            let turn = Quat::from_rotation_x(f32::from(k) * TAU / 5.0);
            parts.cuboid(v(0.004, 0.14, 0.036), Vec3::X * x + turn * v(0.0, 0.12, 0.0), turn);
        }
    }
    let film = [(0.03, -0.019), (0.15, -0.019), (0.15, 0.019), (0.03, 0.019)];
    parts.turned(&film, 32, Vec3::ZERO, Quat::from_rotation_z(FRAC_PI_2));
    parts.spawn(set.scene, stuff.metal(0xb9bdc0, 0.3), "reel", home)
}

/// The post with the hook of the lifebuoy, and the outline it left on the board behind it.
fn post(set: &mut Set<'_>, stuff: &Stuff) {
    let foot = v(HOOK.x, 0.0, HOOK.z - 0.142);
    let mut post = Parts::new();
    post.block(v(0.13, 2.0, 0.11), 0.012, foot + v(0.0, 1.0 - 0.3, 0.0), Quat::IDENTITY);
    set.trim(post, set.skins.timber, "buoy-post");
    let mut board = Parts::new();
    board.block(v(0.84, 0.84, 0.03), 0.01, foot + v(0.0, HOOK.y, 0.06), Quat::IDENTITY);
    set.trim(board, set.skins.tower, "buoy-board");
    let mut ghost = Parts::new();
    ghost.sheet(48, 1, |a, b| {
        let turn = a * TAU;
        let r = 0.35 - 0.14 * b;
        (foot + v(turn.cos() * r, HOOK.y + turn.sin() * r, 0.0765), [a, b])
    });
    set.trim(ghost, stuff.matt(0x8f877a), "buoy-ghost");
    let mut iron = Parts::new();
    let top = foot + v(0.0, HOOK.y + 0.235, 0.075);
    iron.bent(&[top, top + v(0.0, -0.015, 0.07), top + v(0.0, 0.01, 0.12), top + v(0.0, 0.05, 0.125)], 0.011, 8);
    // The ring stands on two brackets with their ends turned up; the hook only keeps it upright.
    let ledge = foot + v(0.0, HOOK.y - 0.35, 0.075);
    for x in [-0.13_f32, 0.13] {
        let a = ledge + v(x, 0.0, 0.0);
        iron.cuboid(v(0.035, 0.012, 0.17), a + v(0.0, 0.0, 0.085), Quat::IDENTITY)
            .cuboid(v(0.035, 0.05, 0.012), a + v(0.0, 0.025, 0.165), Quat::IDENTITY)
            .cuboid(v(0.035, 0.09, 0.012), a + v(0.0, -0.045, 0.003), Quat::IDENTITY);
    }
    set.trim(iron, set.skins.iron, "buoy-hook");
    set.colliders.push(Collider::cuboid(ledge + v(0.0, -0.022, 0.085), v(0.5, 0.05, 0.17)));
    set.colliders.push(Collider::cuboid(ledge + v(0.0, 0.02, 0.17), v(0.5, 0.06, 0.02)));
    set.colliders.push(Collider::cuboid(foot + v(0.0, HOOK.y, 0.058), v(0.84, 0.84, 0.032)));
    set.colliders.push(Collider::cuboid(foot + v(0.0, 0.85, 0.0), v(0.14, 1.7, 0.12)));
}

/// The wind machine: a drum of slats on a trestle, with a cloth over it that howls.
fn wind(set: &mut Set<'_>) -> NodeId {
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = WIND.x + side * 0.62;
        for z in [-0.42_f32, 0.42] {
            let (a, b) = (v(x, 0.0, WIND.z + z), v(x, WIND.y, WIND.z + z * 0.12));
            frame.cuboid(
                v(0.07, (b - a).length(), 0.07),
                (a + b) * 0.5,
                Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)),
            );
        }
        frame.cuboid(v(0.06, 0.07, 0.78), v(x, 0.28, WIND.z), Quat::IDENTITY);
    }
    frame.cuboid(v(1.24, 0.06, 0.06), v(WIND.x, 0.28, WIND.z), Quat::IDENTITY);
    set.trim(frame, set.skins.timber, "wind-frame");
    let mut drum = Parts::new();
    for k in 0..14_u8 {
        let a = f32::from(k) / 14.0 * TAU;
        let turn = Quat::from_rotation_x(-a);
        drum.cuboid(v(1.05, 0.035, 0.05), turn * v(0.0, 0.0, 0.38), turn);
    }
    for x in [-0.5_f32, 0.0, 0.5] {
        drum.ring(Vec3::X * x, Vec3::X, 0.35, 0.02);
        for k in 0..3_u8 {
            let turn = Quat::from_rotation_x(f32::from(k) * TAU / 6.0);
            drum.cuboid(v(0.03, 0.05, 0.7), Vec3::X * x, turn);
        }
    }
    // The crank, on the side of the room.
    drum.rod(v(-0.7, 0.0, 0.0), v(0.74, 0.0, 0.0), 0.022, 10)
        .cuboid(v(0.03, 0.05, 0.3), v(0.73, 0.0, 0.13), Quat::IDENTITY)
        .rod(v(0.73, 0.0, 0.26), v(0.9, 0.0, 0.26), 0.022, 10);
    let drum = drum.spawn(set.scene, set.skins.ply, "wind-drum", at(WIND));
    set.loose.push(drum);
    let mut cloth = Parts::new();
    cloth.sheet(6, 26, |a, b| {
        let turn = -1.35 + b * 3.9;
        let r = 0.415 + 0.012 * (a * 9.0 + b * 5.0).sin();
        let hang = (b - 0.82).max(0.0) * 1.6;
        let x = (a - 0.5) * 0.92;
        let turn = turn.min(1.85);
        (WIND + v(x, turn.cos() * r - hang, turn.sin() * r), [x, b * 1.7])
    });
    set.trim(cloth, set.skins.canvas.with_double_sided(true), "wind-cloth");
    set.colliders.push(Collider::cuboid(WIND.with_y(0.7), v(1.3, 1.4, 0.8)));
    drum
}

/// A sheet of steel on two chains in a frame.
fn thunder(set: &mut Set<'_>) -> NodeId {
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = SHEET.x + side * 0.68;
        frame.cuboid(v(0.09, 2.5, 0.09), v(x, 1.25, SHEET.z), Quat::IDENTITY);
        frame.cuboid(v(0.08, 0.08, 0.9), v(x, 0.04, SHEET.z), Quat::IDENTITY);
        for z in [-1.0_f32, 1.0] {
            let (a, b) = (v(x, 0.08, SHEET.z + z * 0.4), v(x, 0.62, SHEET.z));
            frame.rod(a, b, 0.025, 6);
        }
    }
    frame.cuboid(v(1.5, 0.1, 0.09), v(SHEET.x, 2.45, SHEET.z), Quat::IDENTITY);
    set.trim(frame, set.skins.timber, "thunder-frame");
    let mut sheet = Parts::new();
    for side in [-1.0_f32, 1.0] {
        sheet.sheet(10, 18, |a, b| {
            let x = (a - 0.5) * 1.0 * side;
            let y = -0.22 - 1.72 * b;
            let bend = 0.03 * (y * 3.1 + 0.6).sin() + 0.012 * (x * 7.0 + y * 2.0).sin();
            (v(x, y, bend + side * -0.001), [x, y])
        });
        sheet.rod(v(side * 0.4, 0.0, 0.0), v(side * 0.4, -0.25, 0.0), 0.008, 6);
    }
    sheet.rod(v(-0.5, -1.94, 0.0), v(0.5, -1.94, 0.0), 0.014, 6);
    let hangs = v(SHEET.x, 2.4, SHEET.z);
    let node = sheet.spawn(set.scene, plain(0xa4a8ab, 0.42, 0.35).with_double_sided(true), "thunder-sheet", at(hangs));
    set.loose.push(node);
    set.colliders.push(Collider::cuboid(SHEET.with_y(1.2), v(1.5, 2.4, 0.25)));
    node
}

/// Beach things that stand about on the floor and float when the sea comes up to them.
fn floats(set: &mut Set<'_>, stuff: &Stuff) -> Vec<(NodeId, Vec3, f32)> {
    let mut all = Vec::new();
    // The crate of fish: low, open and full of straw.
    let mut crate_ = Parts::new();
    let (w, d, h) = (0.78, 0.5, 0.34);
    for y in [0.06_f32, 0.17, 0.28] {
        for side in [-1.0_f32, 1.0] {
            crate_.cuboid(v(w, 0.085, 0.018), v(0.0, y, side * d * 0.5), Quat::IDENTITY);
            crate_.cuboid(v(0.018, 0.085, d), v(side * w * 0.5, y, 0.0), Quat::IDENTITY);
        }
    }
    for (x, z) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        crate_.cuboid(v(0.04, h, 0.04), v(x * (w * 0.5 - 0.03), h * 0.5, z * (d * 0.5 - 0.03)), Quat::IDENTITY);
    }
    crate_.cuboid(v(w, 0.02, d), v(0.0, 0.012, 0.0), Quat::IDENTITY);
    let node = crate_.spawn(set.scene, set.skins.ply, "film-crate", at(CRATE));
    all.push((node, CRATE, 0.2));
    set.colliders.push(Collider::cuboid(CRATE + Vec3::Y * 0.1, v(w, 0.2, d)));
    // Two deck chairs and a parasol, folded.
    for (x, z, yaw, stripe) in [(-7.6_f32, 17.2_f32, 0.5_f32, 0x8fa9b5_u32), (7.6, 17.0, -0.6, 0xc08a5e)] {
        let mut chair = Parts::new();
        let turn = Quat::from_rotation_y(yaw);
        let mut bar = |a: Vec3, b: Vec3| {
            chair.rod(turn * a, turn * b, 0.02, 6);
        };
        for side in [-0.27_f32, 0.27] {
            bar(v(side, 0.02, 0.5), v(side, 1.0, -0.42));
            bar(v(side, 0.02, -0.45), v(side, 0.52, 0.42));
        }
        for (y, z) in [(1.0, -0.42), (0.5, 0.4), (0.02, 0.5), (0.02, -0.45)] {
            bar(v(-0.29, y, z), v(0.29, y, z));
        }
        chair.sheet(6, 18, |a, b| {
            let (p, q) = (v(0.0, 0.52, 0.4), v(0.0, 1.0, -0.42));
            let sag = 0.24 * (b * std::f32::consts::PI).sin();
            let at = p.lerp(q, b) - Vec3::Y * sag + Vec3::X * ((a - 0.5) * 0.5);
            (turn * at, [a, b * 2.0])
        });
        let home = v(x, 0.0, z);
        let node = chair.spawn(set.scene, stuff.matt(stripe).with_double_sided(true), "deck-chair", at(home));
        all.push((node, home, 0.12));
        set.colliders.push(Collider::cuboid(home + Vec3::Y * 0.3, v(0.7, 0.6, 0.9)));
    }
    // A barrel, for the rope of the boat.
    let mut barrel = Parts::new();
    barrel.turned(
        &[(0.001, 0.0), (0.22, 0.0), (0.27, 0.2), (0.29, 0.4), (0.27, 0.6), (0.22, 0.8), (0.2, 0.8), (0.2, 0.77), (0.001, 0.77)],
        24,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let home = v(8.7, 0.0, 12.9);
    let node = barrel.spawn(set.scene, set.skins.timber, "barrel", at(home));
    all.push((node, home, 0.5));
    set.colliders.push(Collider::cylinder(home, 0.29, 0.8));
    set.loose.extend(all.iter().map(|(node, ..)| *node));
    all
}

/// Fish `index` of plywood: flat, sawn out and painted on both sides.
pub fn fish(scene: &mut Scene, stuff: &Stuff, index: usize) -> Item {
    let hue = [0xe07a2c_u32, 0x3f86b5, 0xd8b23a][index % 3];
    let mut body = Parts::new();
    let outline = |a: f32| {
        // Along the back or the belly from nose to tail, and the fork.
        let k = a;
        let girth = 0.085 * (k * 3.6).min(1.0).sqrt() * (1.0 - ease_to(k, 0.62)) + 0.012;
        let tail = if k > 0.74 { (k - 0.74) * 0.36 } else { 0.0 };
        girth + tail
    };
    for side in [-1.0_f32, 1.0] {
        body.sheet(26, 4, |a, b| {
            let a = if side > 0.0 { a } else { 1.0 - a };
            let y = (b - 0.5) * 2.0 * outline(a);
            let notch = if a > 0.92 { (1.0 - (b - 0.5).abs() * 2.0) * (a - 0.92) * 0.9 } else { 0.0 };
            (v(side * 0.007, y, (a - 0.42) * 0.42 - notch), [a * 0.4, b * 0.2])
        });
    }
    let fin = Quat::from_rotation_x(0.5);
    body.cuboid(v(0.013, 0.07, 0.09), v(0.0, 0.085, -0.02), fin);
    let mut marks = Parts::new();
    for side in [-1.0_f32, 1.0] {
        marks.egg(v(0.003, 0.016, 0.016), v(side * 0.0085, 0.018, -0.12), Quat::IDENTITY);
        for k in 0..3_u8 {
            let z = -0.055 + 0.05 * f32::from(k);
            marks.cuboid(v(0.002, 0.11 - 0.024 * f32::from(k), 0.012), v(side * 0.0085, 0.0, z), Quat::from_rotation_x(0.12));
        }
    }
    let home = Pose3::new(CRATE + v(-0.34 + 0.34 * index as f32, 1.02 + 0.13 * (index % 2) as f32, 0.1 - 0.1 * index as f32), Quat::from_rotation_y(1.3 + 0.25 * index as f32));
    let body = body.spawn(scene, stuff.paint(hue).with_double_sided(false), "fish", home);
    let marks = marks.spawn(scene, stuff.matt(0xf3efe2), "fish-marks", home);
    let marks = unshadowed(scene, marks);
    Item {
        name: "plywood fish",
        parts: vec![body, marks],
        half: v(0.03, 0.09, 0.2),
        home,
        mass: 0.4,
        hold: Quat::from_rotation_y(FRAC_PI_2),
        nature: Nature::PLAIN.with_density(0.5),
    }
}

/// From nothing at `from` to one at the end.
fn ease_to(k: f32, from: f32) -> f32 {
    let k = ((k - from) / (1.0 - from)).clamp(0.0, 1.0);
    k * (2.0 - k) * 0.92 + 0.35 * ((k * 5.0).min(1.0)) * (1.0 - k)
}
