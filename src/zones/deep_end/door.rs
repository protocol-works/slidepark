//! The staff door in the corner of the changing room. In 1988 it stands open. It has been walled up
//! since: blocks behind, and before them tiles of another batch that somebody else has set, on a
//! sill that leads nowhere. One joint has come open, and light moves in it.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet};
use super::plant::{FRONT, LOBBY, Masonry};
use super::skin::{self, Kind};
use super::water::CAUSTIC_WGSL;
use super::{Baths, Mats, signs};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, Gameplay, Trigger};
use crate::zone::Collider;

/// The opening along `x`, and how high it is.
pub(super) const OPENING: (f32, f32) = (3.05, 3.95);
pub(super) const TOP: f32 = 2.05;

/// How far the new tiles lie behind the old ones, and the width of the joint round them.
const SUNK: f32 = 0.007;
const JOINT: f32 = 0.020;
/// Where the plate over the door hangs in 1988: along the wall and up it.
pub(super) const PLATE: (f32, f32) = (3.5, 2.36);

/// What fills it today, as the player and the things they throw meet it.
pub(super) fn walled_up() -> Collider {
    Collider::aabb(
        Vec3::new(OPENING.0, 0.0, LOBBY.1.1),
        Vec3::new(OPENING.1, TOP, FRONT - SUNK),
    )
}

/// What is there today only, and in 1988 only.
const TODAY: [&str; 4] = [
    "plant-door-tiles",
    "plant-door-blocks",
    "plant-door-film",
    "plant-door-light",
];
const THEN: [&str; 1] = ["plant-door-frame"];

/// Adds both, and what never changes: the leaf, its frame inside and the sill.
pub(super) fn build(baths: &mut Baths<'_, '_>, masonry: &Masonry) {
    let front = Frame::wall_z(FRONT - SUNK, 1.0);
    let (u0, u1) = OPENING;
    let inner = ((u0 + JOINT, u1 - JOINT), TOP - JOINT);
    let dado = 1.2;
    // Set from the other side of the opening, and a little high: no joint meets its neighbour.
    let mut tiles = [Sheet::new(), Sheet::new()];
    for (sheet, v) in tiles.iter_mut().zip([(0.006, dado), (dado, inner.1)]) {
        let corners = [
            (inner.0.0, v.0),
            (inner.0.1, v.0),
            (inner.0.1, v.1),
            (inner.0.0, v.1),
        ]
        .map(|(u, v)| front.at(u, v, 0.0));
        let slipped = Vec2::new(0.058, 0.041);
        sheet.quad(corners, front.n, corners.map(|p| front.uv(p) + slipped));
    }
    let [low, high] = tiles;
    let (wall, green) = (
        baths.mats.wall.with_color_hex(0xcfdcd6),
        baths.mats.dado.with_color_hex(0xc4d6ff),
    );
    for (sheet, material, kind) in [(&high, wall, Kind::Wall), (&low, green, Kind::Dado)] {
        skin::lay_as(baths, "plant-door-film", sheet, material, kind);
    }
    baths.tiled("plant-door-tiles", high, wall);
    baths.tiled("plant-door-tiles", low, green);
    // The joint all round is cement, trowelled once.
    let mut cement = Sheet::new();
    Panel {
        frame: Frame::wall_z(FRONT - SUNK - 0.004, 1.0),
        u: OPENING,
        v: (0.0, TOP),
        holes: &[Hole::rect(inner.0, (0.006, inner.1))],
        vault: None,
    }
    .add_to(&mut cement);
    let grey = masonry.floor.with_color_hex(0x8d8b80);
    baths.tiled("plant-door-tiles", cement, grey);

    // The other side of it: blocks, laid dry enough and never pointed.
    let mut blocks = Sheet::new();
    Panel {
        frame: Frame::wall_z(LOBBY.1.1 + 0.004, -1.0),
        u: (-u1, -u0),
        v: (0.0, TOP),
        holes: &[],
        vault: None,
    }
    .add_to(&mut blocks);
    baths.tiled("plant-door-blocks", blocks, masonry.block);

    leaf(baths);
    glimmer(baths);
}

/// The lining of the opening, the leaf that has stood open all the while, the sill, and the moulding
/// round the opening in 1988.
fn leaf(baths: &mut Baths<'_, '_>) {
    let (u0, u1) = OPENING;
    let (z0, z1) = (LOBBY.1.1, FRONT);
    let mid = (z0 + z1) * 0.5;
    let deep = z1 - z0 - 0.004;
    let mut lining = Parts::new();
    for x in [u0 + 0.009, u1 - 0.009] {
        lining.block(
            Vec3::new(0.018, TOP, deep),
            0.003,
            Vec3::new(x, TOP * 0.5, mid),
            Quat::IDENTITY,
        );
    }
    lining.block(
        Vec3::new(u1 - u0, 0.018, deep),
        0.003,
        Vec3::new((u0 + u1) * 0.5, TOP - 0.009, mid),
        Quat::IDENTITY,
    );
    // Round it on the inside.
    let face = z0 - 0.008;
    for x in [u0 - 0.032, u1 + 0.032] {
        lining.block(
            Vec3::new(0.064, TOP + 0.064, 0.018),
            0.005,
            Vec3::new(x, (TOP + 0.064) * 0.5, face),
            Quat::IDENTITY,
        );
    }
    lining.block(
        Vec3::new(u1 - u0, 0.064, 0.018),
        0.005,
        Vec3::new((u0 + u1) * 0.5, TOP + 0.032, face),
        Quat::IDENTITY,
    );
    // The leaf lies back against the end of the lobby.
    let x = LOBBY.0.0 + 0.085;
    let long = u1 - u0 - 0.05;
    let z = z0 - 0.02 - long * 0.5;
    let mut leaf = Parts::new();
    leaf.block(
        Vec3::new(0.040, TOP - 0.03, long),
        0.004,
        Vec3::new(x, TOP * 0.5 + 0.004, z),
        Quat::IDENTITY,
    );
    for (low, high) in [(0.22, 0.88), (1.06, 1.86)] {
        // Two sunk panels: what stands proud is the frame round them.
        for (size, at) in [
            (
                Vec3::new(0.010, 0.035, long - 0.2),
                Vec3::new(x + 0.022, low, z),
            ),
            (
                Vec3::new(0.010, 0.035, long - 0.2),
                Vec3::new(x + 0.022, high, z),
            ),
            (
                Vec3::new(0.010, high - low, 0.035),
                Vec3::new(x + 0.022, (low + high) * 0.5, z - long * 0.5 + 0.1),
            ),
            (
                Vec3::new(0.010, high - low, 0.035),
                Vec3::new(x + 0.022, (low + high) * 0.5, z + long * 0.5 - 0.1),
            ),
        ] {
            leaf.block(size, 0.004, at, Quat::IDENTITY);
        }
    }
    let mut metal = Parts::new();
    let grip = Vec3::new(x + 0.022, 0.98, z - long * 0.5 + 0.06);
    let out = Quat::from_rotation_z(-FRAC_PI_2);
    metal
        .block(
            Vec3::new(0.005, 0.19, 0.045),
            0.002,
            grip + Vec3::Y * 0.02,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.013, 0.0),
                (0.009, 0.012),
                (0.009, 0.034),
                (0.021, 0.042),
                (0.025, 0.054),
                (0.019, 0.066),
                (0.0, 0.070),
            ],
            22,
            grip,
            out,
        )
        .block(
            Vec3::new(0.004, 0.17, long - 0.14),
            0.0015,
            Vec3::new(x + 0.023, 0.115, z),
            Quat::IDENTITY,
        );
    let mut sill = Parts::new();
    sill.block(
        Vec3::new(u1 - u0 - 0.002, 0.016, z1 - z0 + 0.13),
        0.006,
        Vec3::new((u0 + u1) * 0.5, 0.004, mid + 0.06),
        Quat::IDENTITY,
    );
    // On the changing room's side, gone with the door.
    let mut round = Parts::new();
    let face = z1 + 0.008;
    for x in [u0 - 0.032, u1 + 0.032] {
        round.block(
            Vec3::new(0.064, TOP + 0.064, 0.018),
            0.005,
            Vec3::new(x, (TOP + 0.064) * 0.5, face),
            Quat::IDENTITY,
        );
    }
    round.block(
        Vec3::new(u1 - u0, 0.064, 0.018),
        0.005,
        Vec3::new((u0 + u1) * 0.5, TOP + 0.032, face),
        Quat::IDENTITY,
    );
    let Mats { brass, steel, .. } = baths.mats;
    let stuff = baths.stuff;
    baths.works("plant-lining", lining.mesh(), stuff.paint(0x55705f));
    baths.works("plant-leaf", leaf.mesh(), stuff.paint(0x6c8a77));
    baths.works("plant-leaf-metal", metal.mesh(), brass);
    baths.works("plant-door-sill", sill.mesh(), steel);
    baths.fitting("plant-door-frame", round.mesh(), stuff.paint(0x55705f));
}

/// The open joint: along the foot of the new tiles and a hand or two up one side. What light there
/// is behind them comes from the pool, and never keeps still.
const LIGHT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let colour = vec3<f32>(0.34, 0.86, 0.80);
    // `uv.x` runs along the joint, `uv.y` is how far out on the floor it is; on the wall, less than 0.
    let along = in.uv.x;
    if (in.uv.y < 0.0) {
        let crumbs = 0.35 + 0.65 * smoothstep(0.25, 0.55, noise(vec2<f32>(along * 47.0, 3.0)));
        let net = caustic(vec2<f32>(along * 1.9, 0.0), t * 0.9, 1.0);
        return vec4<f32>(colour * (0.25 + 1.5 * net) * crumbs, 1.0);
    }
    // It fans out of the gap, softer the further it gets, and the tiles' joints break it.
    let out_ = in.uv.y;
    let wide = 0.45;
    let edge = smoothstep(0.0, 0.10 + 0.5 * out_, wide - abs(along - 0.45));
    let net = caustic(vec2<f32>(along / (1.0 + out_) * 1.9, out_ * 0.8), t * 0.9, 1.0);
    let near = exp(-out_ / 0.17) * (1.0 - smoothstep(0.55, 0.74, out_));
    let grain = 0.75 + 0.5 * noise(p.xz * 60.0);
    return vec4<f32>(colour * (0.18 + 0.95 * net) * near * edge * grain * 0.30, 1.0);
}
"#;

fn glimmer(baths: &mut Baths<'_, '_>) {
    let (u0, u1) = OPENING;
    let mut gap = Sheet::new();
    let z = FRONT - SUNK + 0.0015;
    let p = [
        (u0 + 0.004, 0.0125),
        (u1 - 0.004, 0.0125),
        (u1 - 0.004, 0.0175),
        (u0 + 0.004, 0.0175),
    ]
    .map(|(x, y)| Vec3::new(x, y, z));
    gap.quad(p, Vec3::Z, p.map(|q| Vec2::new(q.x - u0, -1.0)));
    // Up the side: a hand's breadth at a time, wider and narrower.
    let mut low = 0.0175;
    for (k, wide) in [0.005, 0.007, 0.004, 0.006, 0.003, 0.0015]
        .into_iter()
        .enumerate()
    {
        let high = low + 0.075 + 0.02 * (k % 3) as f32;
        let x = u1 - 0.006;
        let p = [(x - wide, low), (x, low), (x, high), (x - wide, high)]
            .map(|(x, y)| Vec3::new(x, y, z));
        gap.quad(p, Vec3::Z, p.map(|q| Vec2::new(0.9 + q.y, -1.0)));
        low = high;
    }
    let reach = 0.75;
    let out = [
        (u0 - 0.2, FRONT + 0.004),
        (u0 - 0.2, FRONT + reach),
        (u1 + 0.2, FRONT + reach),
        (u1 + 0.2, FRONT + 0.004),
    ]
    .map(|(x, z)| Vec3::new(x, 0.0135, z));
    gap.quad(
        out,
        Vec3::Y,
        out.map(|q| Vec2::new(q.x - u0, q.z - FRONT - 0.004)),
    );
    let source = [skin::NOISE_WGSL, CAUSTIC_WGSL, LIGHT_WGSL].concat();
    baths.skin(
        "plant-door-light",
        gap,
        &ShaderMaterial::from_fragment(source).additive(),
    );
}

/// What the goggles change: the wall goes, and the plate over the door is back.
pub(super) fn years(scene: &mut Scene, mats: &Mats, game: &mut Gameplay) {
    let mut plate = Parts::new();
    plate.add(
        &signs::plate(signs::DEPTH, signs::STAFF, false),
        signs::on(&Frame::wall_z(FRONT, 1.0), PLATE.0, PLATE.1, 0.001),
    );
    let still = crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let enamel = signs::glowing(mats.boards, 0.16);
    let plate = plate.spawn(scene, enamel, "plant-plate", still);
    game.effects.push(Effect::new(
        Trigger::Then,
        0.0,
        crate::interact::spec::EffectKind::Show(plate),
    ));
    for (names, when) in [(&TODAY[..], Trigger::Now), (&THEN, Trigger::Then)] {
        for name in names {
            game.effects.extend(kit::only(scene, name, when));
        }
    }
    game.passages.push(walled_up());
}
