//! What one remembers each of the nine mouths by today: what has been mended and with what, what
//! has come off, and what somebody left there. None of it can be bumped into, none of it was
//! there in 1988, and none of it has anything to do with which slide is the right one.
//!
//! From the left: bleached by the windows, a mop in it; full of leaves; split and splinted; taped
//! off, with a chair in it head first; polished, by whoever owns the boots; half taken apart; drawn
//! on; hung with lime; roped off. See also [`histories`].

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::geo::{Cut, Point, Sheets, hash};
use super::paint::Paint;
use super::trough::{self, OPENED, STEP_FRONT, STEP_TOP};
use super::{BACK, histories, mouth};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{self, Stuff};

/// Where things stand that are modelled in the hall's own coordinates.
const STILL: Pose3 = Pose3 {
    position: Vec3::ZERO,
    rotation: Quat::IDENTITY,
};

/// A point `up` metres off the skin of trough `index`, at `z` and `s` metres from its middle.
pub(super) fn skin(index: usize, z: f32, s: f32, up: f32) -> Vec3 {
    let (at, out) = trough::skin(z, s);
    let p = at + out * up;
    Vec3::new(mouth(index).x + p.x, p.y, z)
}

/// A mop head down in the first trough, its handle over the rim.
fn mop(wood: &mut Parts, cloth: &mut Parts, steel: &mut Parts) {
    let head = skin(0, -4.9, 0.42, 0.07);
    let rim = Vec3::new(mouth(0).x + trough::section(-4.8).half + 0.035, 0.0, -4.78);
    let rim = rim.with_y(trough::section(-4.78).rim + 0.05);
    let way = (rim - head).normalize_or(Vec3::Y);
    wood.rod(head, head + way * 1.42, 0.0125, 12);
    wood.egg(Vec3::splat(0.0135), head + way * 1.42, Quat::IDENTITY);
    steel.cone(head + way * 0.015, head + way * 0.1, 0.03, 0.015, 14);
    // Cotton strands, as they dried.
    for k in 0..24 {
        let r = |salt: u32| hash(k, 3, 300 + salt);
        let a = k as f32 / 24.0 * TAU * 2.0 + r(0);
        let out = Vec3::new(a.cos(), 0.0, a.sin() * 1.3) * (0.07 + 0.13 * r(1));
        let end = Vec3::new(head.x + out.x * 0.8, 0.0, head.z + out.z);
        let s = (end.x - mouth(0).x).clamp(-0.5, 0.56);
        let end = skin(0, end.z, s, 0.008);
        let mid = head.lerp(end, 0.55) + Vec3::Y * (0.02 + 0.02 * r(2));
        cloth.bent(&[head + way * 0.02, mid, end], 0.0052, 5);
    }
}

/// A ragged patch on trough `index` about `(z, s)`: `size` is its half length and half width.
pub(super) fn blob(
    index: usize,
    (z, s): (f32, f32),
    size: Vec2,
    salt: u32,
    up: f32,
) -> Vec<Vec<Point>> {
    const ROUND: usize = 40;
    let edge = |k: usize| {
        let a = (k % ROUND) as f32 / ROUND as f32 * TAU;
        let wave = 0.13 * (a * 2.0 + salt as f32).sin() + 0.07 * (a * 5.0 + 1.7).sin();
        1.0 + wave + 0.1 * (hash((k % ROUND) as i32, 1, salt) - 0.5)
    };
    (0..=10)
        .map(|r| {
            let t = r as f32 / 10.0;
            (0..=ROUND)
                .map(|k| {
                    let a = k as f32 / ROUND as f32 * TAU;
                    let reach = edge(k) * t;
                    let z = z + a.sin() * reach * size.x;
                    let s = s + a.cos() * reach * size.y;
                    // It thins out to nothing at its edge.
                    let lump =
                        (z * 19.0 + s * 7.0 + salt as f32).sin() * (s * 23.0 - z * 6.0).sin();
                    let thick = up * (1.0 + 0.4 * lump) * (1.0 - 0.85 * t.powi(5));
                    let at = skin(index, z, s, thick);
                    (at, Vec2::new(z, s))
                })
                .collect()
        })
        .collect()
}

/// A pair of rubber boots side by side on the step of the middle slide, toes to the water.
fn boots(yellow: &mut Parts, dark: &mut Parts) {
    for (k, (dx, yaw)) in [(-0.53_f32, 0.06_f32), (-0.405, -0.09)]
        .into_iter()
        .enumerate()
    {
        let at = Vec3::new(mouth(4).x + dx, STEP_TOP, -2.93);
        let turn = Quat::from_rotation_y(yaw);
        let put = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
        // One of them leans a little, as they do.
        let lean = turn * Quat::from_rotation_x(0.03 + 0.05 * k as f32);
        yellow.turned(
            &[
                (0.041, 0.05),
                (0.044, 0.11),
                (0.0485, 0.17),
                (0.054, 0.25),
                (0.057, 0.3),
                (0.0605, 0.303),
                (0.0605, 0.319),
                (0.0575, 0.322),
                (0.053, 0.317),
                (0.047, 0.2),
                (0.04, 0.1),
            ],
            26,
            put(0.0, 0.0, 0.045),
            lean,
        );
        yellow
            .egg(Vec3::new(0.045, 0.055, 0.062), put(0.0, 0.066, 0.042), turn)
            .egg(
                Vec3::new(0.047, 0.045, 0.088),
                put(0.0, 0.054, -0.045),
                turn,
            )
            .egg(
                Vec3::new(0.041, 0.048, 0.085),
                put(0.0, 0.074, -0.005),
                turn,
            );
        dark.block(
            Vec3::new(0.097, 0.026, 0.13),
            0.012,
            put(0.0, 0.013, -0.06),
            turn,
        )
        .egg(Vec3::new(0.049, 0.013, 0.05), put(0.0, 0.013, -0.12), turn)
        .block(
            Vec3::new(0.088, 0.03, 0.085),
            0.013,
            put(0.0, 0.015, 0.06),
            turn,
        );
        dark.turned(&[(0.046, 0.0), (0.0, 0.0)], 20, put(0.0, 0.2, 0.045), lean);
    }
}

/// The board of the ninth slide where it fell.
fn fallen_board() -> Sheets {
    const FACE: Cut = Cut::new(904.0, 1104.0, 560.0, 300.0);
    let turn = Quat::from_rotation_y(0.42);
    let size = Vec2::new(0.62, 0.332);
    let lie = Vec3::new(mouth(8).x + 0.3, 0.013, STEP_FRONT + 0.62);
    let mut plate = Parts::new();
    plate.block(
        Vec3::new(size.x + 0.014, 0.012, size.y + 0.014),
        0.005,
        lie,
        turn,
    );
    let mut plate = plate.mesh();
    for v in &mut plate.vertices {
        v.uv = FACE.uv(0.5, 0.012).to_array();
    }
    let mut board = Sheets::new();
    board.mesh(&plate, Mat4::IDENTITY).picture_up(
        FACE,
        lie + Vec3::Y * 0.0072,
        (Vec3::Y, turn * Vec3::NEG_Z),
        size,
    );
    board
}

/// The panel that has come off, on the floor beside its slide.
fn lost_panel() -> Sheets {
    let mut own = Sheets::new();
    for mesh in trough::panel().finish() {
        let count = mesh.vertices.len().max(1) as f32;
        let middle = mesh
            .vertices
            .iter()
            .map(|v| Vec3::from(v.pos))
            .sum::<Vec3>()
            / count;
        let lie = Quat::from_rotation_y(0.38) * Quat::from_rotation_z(-FRAC_PI_2 - 0.12);
        let at = Vec3::new(mouth(OPENED).x - 1.42, 0.05, -4.35);
        own.mesh(
            &mesh,
            Mat4::from_rotation_translation(lie, at) * Mat4::from_translation(-middle),
        );
    }
    own
}

/// Lime as water leaves it: dull, the colour of old teeth, and smooth where it is thick.
/// Adds all of it; returns its nodes.
pub(super) fn build(scene: &mut Scene, paint: &Paint, stuff: &Stuff) -> Vec<NodeId> {
    let (mut wood, mut cloth, mut steel) = (Parts::new(), Parts::new(), Parts::new());
    mop(&mut wood, &mut cloth, &mut steel);
    let (mut yellow, mut dark) = (Parts::new(), Parts::new());
    boots(&mut yellow, &mut dark);
    let mut mends = Sheets::new();
    histories::splint(&mut mends, &mut wood, &mut steel, &mut dark);
    let (mut litter, mut under) = ([Sheets::new(), Sheets::new(), Sheets::new()], Sheets::new());
    histories::leaves(&mut litter, &mut under);
    let mut tape = Parts::new();
    histories::barrier(&mut tape);
    let (mut curtain, mut icicles, mut hemp) = (Sheets::new(), Parts::new(), Parts::new());
    histories::lime(&mut curtain, &mut icicles);
    histories::rope(&mut hemp, &mut steel);
    let (mut duster, mut tins, mut loose) = (Sheets::new(), Parts::new(), Parts::new());
    histories::bolts(&mut tins, &mut loose);
    histories::polish(&mut duster, &mut tins);
    let stripes = scene.add_texture(histories::stripes());
    let tape_look = plain(0xffffff, 0.42, 0.0)
        .with_albedo_map(stripes)
        .with_uv_scale(5.0, 13.0)
        .with_double_sided(true);

    let mut nodes = vec![
        wood.spawn(scene, stuff.timber(0xb99a6b), "keep-wood", STILL),
        cloth.spawn(scene, stuff.matt(0xa9a391), "keep-mop", STILL),
        steel.spawn(scene, paint.steel, "keep-steel", STILL),
        yellow.spawn(scene, stuff.plastic(0xd9a21f), "keep-boots", STILL),
        dark.spawn(scene, paint.rubber, "keep-soles", STILL),
        tape.spawn(scene, tape_look, "keep-tape", STILL),
        icicles.spawn(scene, paint.lime, "keep-lime", STILL),
        hemp.spawn(scene, stuff.matt(0xb59f76), "keep-rope", STILL),
        tins.spawn(scene, plain(0xa7a69c, 0.34, 0.6), "keep-tins", STILL),
        loose.spawn(
            scene,
            paint.rust.with_color_hex(0xc4b8a6),
            "keep-bolts",
            STILL,
        ),
    ];
    for (pile, colour) in litter.into_iter().zip([0x8a5a2c, 0xb5842f, 0x64391f]) {
        let dry = plain(colour, 0.8, 0.0).with_double_sided(true);
        nodes.extend(pile.lay(scene, dry, "keep-leaves"));
    }
    nodes.extend(under.lay(scene, paint.litter, "keep-mould"));
    nodes.extend(curtain.lay(scene, paint.lime, "keep-lime"));
    let cotton = stuff.matt(0xd8a838).with_double_sided(true);
    nodes.extend(duster.lay(scene, cotton, "keep-duster"));
    nodes.extend(fallen_board().lay(scene, paint.signs, "keep-board"));
    nodes.extend(mends.lay(scene, paint.fibre.with_clearcoat(0.5, 0.3), "keep-mend"));
    nodes.extend(histories::drawing().lay(scene, paint.drawing, "keep-drawing"));
    let panel = paint.gel(OPENED).with_double_sided(true);
    nodes.extend(lost_panel().lay(scene, panel, "keep-panel"));

    let pose = |at: Vec3, turn: Quat| Pose3::new(at, turn);
    let bucket = Vec3::new(mouth(0).x + 0.47, STEP_TOP + 0.131, -2.94);
    // On its back against the side of the bore, its legs in the air, resting on the trough wall.
    let chair = Vec3::new(mouth(3).x - 0.38, 0.74, BACK + 0.96);
    let head_first =
        Quat::from_rotation_y(0.22) * Quat::from_rotation_z(-0.6) * Quat::from_rotation_x(-1.36);
    let duck = Vec3::new(mouth(OPENED).x - 0.36, 0.068, -5.42);
    for item in [
        things::bucket(scene, stuff, pose(bucket, Quat::from_rotation_y(0.8))),
        things::chair(scene, stuff, 0xd9772e, pose(chair, head_first)),
        things::duck(scene, stuff, 1.5, pose(duck, Quat::from_rotation_y(-1.2))),
    ] {
        nodes.extend(item.parts);
    }
    for node in &nodes {
        if let Some(mesh) = scene.mesh_mut(*node) {
            mesh.cast_shadow = false;
        }
    }
    nodes
}
