//! The roof: glued-laminated beams under purlins and a boarded lining, with skylights that look
//! up into the sea.

use relic::prelude::*;

use super::kit::{Batch, Rng};
use super::{SEA, Set, WALL_X, WALL_Z};
use crate::assets::uv;
use crate::interact::kit::Parts;
use crate::sea;

/// Where the beams cross the hall.
pub const BEAMS: [f32; 5] = [-8.0, -4.0, 0.0, 4.0, 8.0];
/// The slope: metres up for each metre towards `+X`.
const SLOPE: f32 = 0.055;
/// Width and depth of a beam.
pub const BEAM: (f32, f32) = (0.26, 1.18);
/// Depth of a purlin.
const PURLIN: f32 = 0.20;
/// Metres between purlins.
const BAY: f32 = 1.875;
/// The skylights: from which purlin bay on, two bays wide, and between which beams. One big field
/// over the river, and a short strip that lights the loose boards on the deck.
const LIGHTS: [(usize, &[usize]); 3] = [(7, &[0, 1, 2, 3]), (9, &[0, 1, 2, 3]), (1, &[0, 1])];

/// Height of the underside of the beams at `x`.
pub fn soffit(x: f32) -> f32 {
    7.75 + SLOPE * (x + WALL_X)
}

/// Height of the underside of the boards at `x`.
pub fn lining(x: f32) -> f32 {
    soffit(x) + BEAM.1 + PURLIN
}

/// The middles of the skylights, on the lining, and their size along X and Z.
pub fn skylights() -> impl Iterator<Item = (Vec3, Vec2)> {
    LIGHTS.into_iter().flat_map(|(bay, rows)| {
        let x = -WALL_X + BAY * (bay as f32 + 1.0);
        rows.iter().map(move |row| {
            let z = between(*row);
            (Vec3::new(x, lining(x), z), Vec2::new(2.0 * BAY - 0.12, 3.1))
        })
    })
}

/// How far from the middle of a skylight the boards and purlins end: half way through its linings,
/// so that no end lies in the face of one.
const CUT: f32 = 1.575;

/// Half way between two beams.
fn between(row: usize) -> f32 {
    BEAMS[0] + 4.0 * row as f32 + 2.0
}

/// Builds it.
pub fn build(set: &mut Set<'_, '_>) {
    let turn = Quat::from_rotation_z(SLOPE.atan());
    let long = 2.0 * WALL_X / SLOPE.atan().cos();
    let mut beams = Batch::new();
    for z in BEAMS {
        // Their texture is one lamella in fifteen of a 0.68 m tile, running along them.
        beams.block(
            Vec3::new(long - 0.35, BEAM.1, BEAM.0),
            0.008,
            Vec3::new(0.0, soffit(0.0) + BEAM.1 * 0.5, z),
            turn,
        );
    }
    set.solid(beams, set.mats.glulam, "roof-beams");
    shoes(set, turn);

    let mut purlins = Batch::new();
    let bays = (2.0 * WALL_X / BAY).round() as usize;
    let y = |x: f32| soffit(x) + BEAM.1 + PURLIN * 0.5;
    for k in 0..=bays {
        let x = (-WALL_X + k as f32 * BAY).clamp(-WALL_X + 0.06, WALL_X - 0.06);
        // Where a skylight is in the way they stop at its trimmers.
        for (from, to) in spans(|bay| bay + 1 == k, WALL_Z) {
            purlins.at(
                &turned_box(Vec3::new(0.10, PURLIN, to - from)),
                Vec3::new(x, y(x), (from + to) * 0.5),
                turn,
            );
        }
    }
    // Trimmers at the ends of the skylights.
    for (at, size) in skylights() {
        for side in [-1.0, 1.0] {
            let z = at.z + side * (size.y * 0.5 + 0.04);
            purlins.cuboid(
                Vec3::new(2.0 * BAY - 0.10, PURLIN, 0.08),
                Vec3::new(at.x, y(at.x), z),
                turn,
            );
        }
    }
    set.solid(
        purlins,
        set.mats.glulam.with_uv_scale(1.0 / 0.9, 1.0 / 0.9),
        "roof-purlins",
    );
    boards(set, turn);
    skylight(set, turn);
}

/// The stretches along Z, out to `end` on both sides, that are not skylight where the skylights
/// that `cross` have their say; all of it in one where there is none.
fn spans(cross: impl Fn(usize) -> bool, end: f32) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let mut from = -end;
    for row in LIGHTS
        .iter()
        .filter(|(bay, _)| cross(*bay))
        .flat_map(|(_, rows)| rows.iter())
    {
        let z = between(*row);
        out.push((from, z - CUT));
        from = z + CUT;
    }
    out.push((from, end));
    out
}

/// A box whose texture runs along Z on every long face.
fn turned_box(size: Vec3) -> MeshData {
    let mut mesh = uv::box_m(Vec3::new(size.z, size.y, size.x));
    let quarter = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    for v in &mut mesh.vertices {
        v.pos = (quarter * Vec3::from(v.pos)).to_array();
        v.normal = (quarter * Vec3::from(v.normal)).to_array();
    }
    mesh
}

/// The lining, in panels from purlin to purlin, left out where the skylights are.
fn boards(set: &mut Set<'_, '_>, turn: Quat) {
    let mut lined = Batch::new();
    // The insulation on top, never seen: the boards alone are too thin to keep the sun out.
    let mut thick = Batch::new();
    let bays = (2.0 * WALL_X / BAY).round() as usize;
    let mut panel = |x0: f32, x1: f32, z0: f32, z1: f32| {
        let (x, z) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let size = Vec3::new((x1 - x0) * 1.002, 0.045, z1 - z0);
        let mut mesh = uv::box_m(size);
        for v in &mut mesh.vertices {
            // One run of boards from wall to wall.
            v.uv = [v.pos[2] + z, v.pos[0] + x];
            v.uv.swap(0, 1);
        }
        lined.at(&mesh, Vec3::new(x, lining(x) + 0.0225, z), turn);
        thick.cuboid(size.with_y(0.24), Vec3::new(x, lining(x) + 0.17, z), turn);
    };
    for k in 0..bays {
        let (x0, x1) = (-WALL_X + k as f32 * BAY, -WALL_X + (k + 1) as f32 * BAY);
        let (x0, x1) = (
            if k == 0 { x0 - 0.4 } else { x0 },
            if k + 1 == bays { x1 + 0.4 } else { x1 },
        );
        for (z0, z1) in spans(|bay| k == bay || k == bay + 1, WALL_Z + 0.4) {
            panel(x0, x1, z0, z1);
        }
    }
    let dark = StandardMaterial::from_hex(0x0c0d0e)
        .with_roughness(1.0)
        .with_rim(0.0);
    set.detail(thick, dark, "roof-outer");
    set.solid(lined, set.mats.boards, "roof-boards");
}

/// Steel shoes where the beams sit on the piers, with their bolts.
fn shoes(set: &mut Set<'_, '_>, turn: Quat) {
    let mut steel = Batch::new();
    for z in BEAMS {
        for side in [-1.0_f32, 1.0] {
            let x = side * (WALL_X - 0.42);
            let base = Vec3::new(x, soffit(x), z);
            steel.cuboid(
                Vec3::new(0.62, 0.014, BEAM.0 + 0.06),
                base - Vec3::Y * 0.007,
                turn,
            );
            for face in [-1.0_f32, 1.0] {
                let at = base + Vec3::new(0.0, 0.19, face * (BEAM.0 * 0.5 + 0.005));
                steel.cuboid(Vec3::new(0.55, 0.38, 0.010), at, turn);
                for (bx, by) in [
                    (-0.18, 0.09),
                    (0.0, 0.09),
                    (0.18, 0.09),
                    (-0.18, -0.09),
                    (0.0, -0.09),
                    (0.18, -0.09),
                ] {
                    let bolt = at + Vec3::new(bx, by + bx * SLOPE, face * 0.004);
                    steel.rod(bolt, bolt + Vec3::Z * (face * 0.018), 0.017, 6);
                }
            }
        }
    }
    // Galvanized steel purlin cleat brackets where purlins seat onto the central glulam beams.
    let bays = (2.0 * WALL_X / BAY).round() as usize;
    for k in 1..bays {
        let x = -WALL_X + k as f32 * BAY;
        let top = soffit(x) + BEAM.1;
        for &z in &BEAMS[1..4] {
            for face in [-1.0_f32, 1.0] {
                let plate = Vec3::new(x, top - 0.03, z + face * (BEAM.0 * 0.5 + 0.005));
                steel.cuboid(Vec3::new(0.14, 0.16, 0.010), plate, turn);
            }
        }
    }
    set.trim(steel, set.mats.galv, "roof-shoes");
}

/// The glazing: an upstand, two bars and the panes with the sea behind them.
fn skylight(set: &mut Set<'_, '_>, turn: Quat) {
    let mut curb = Batch::new();
    let mut bars = Batch::new();
    let mut gussets = Batch::new();
    let mut panes = Batch::new();
    let mut rng = Rng::new(77);
    let high = 0.34;
    for (at, size) in skylights() {
        let place = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
        for side in [-1.0, 1.0] {
            curb.cuboid(
                Vec3::new(size.x + 0.10, high, 0.05),
                place(0.0, high * 0.5, side * (size.y * 0.5 + 0.025)),
                turn,
            );
            curb.cuboid(
                Vec3::new(0.05, high, size.y),
                place(side * (size.x * 0.5 + 0.02), high * 0.5, 0.0),
                turn,
            );
        }
        for k in 0..4 {
            let z = (k as f32 / 3.0 - 0.5) * (size.y - 0.05);
            bars.block(
                Vec3::new(size.x, 0.055, 0.045),
                0.005,
                place(0.0, high - 0.03, z),
                turn,
            );
        }
        bars.block(
            Vec3::new(0.045, 0.045, size.y),
            0.005,
            place(rng.jitter(0.02), high - 0.035, 0.0),
            turn,
        );
        // Galvanized corner gusset angles inside each skylight upstand.
        for sx in [-1.0_f32, 1.0] {
            for sz in [-1.0_f32, 1.0] {
                gussets.cuboid(
                    Vec3::new(0.14, 0.018, 0.14),
                    place(
                        sx * (size.x * 0.5 - 0.07),
                        high - 0.055,
                        sz * (size.y * 0.5 - 0.07),
                    ),
                    turn,
                );
            }
        }
        panes.at(
            &uv::plane_m(size.x + 0.06, size.y + 0.06),
            place(0.0, high, 0.0),
            turn,
        );
        // The cold day through the water, spread by the glass.
        set.baked.rects.push(RectAreaLight::look_at(
            place(0.0, high - 0.07, 0.0),
            at - Vec3::Y * 5.0 - Vec3::new(0.0, 0.0, 0.01),
            0xa9d4d8,
            SKYLIGHT,
            size.x - 0.3,
            size.y - 0.3,
        ));
    }
    for mesh in panes.finish() {
        let sky = Mesh::from_shader(Geometry::custom(mesh), sea::overhead(&SEA))
            .with_name("skylight")
            .with_cast_shadow(false);
        let sky = set.scene.add(sky);
        set.probe_lit.push(sky);
    }
    set.solid(curb, set.mats.timber, "skylight-curbs");
    set.detail(bars, set.mats.galv, "skylight-bars");
    set.trim(gussets, set.mats.galv, "roof-shoes");
}

/// How bright each skylight is in the bake.
const SKYLIGHT: f32 = 0.9;

/// The cables the whale hung from, cut off short under the beams.
pub fn stubs(set: &mut Set<'_, '_>) {
    let mut rope = Parts::new();
    let mut steel = Batch::new();
    let mut rng = Rng::new(19);
    for (x, z, long) in [
        (-0.4_f32, -4.0_f32, 0.75_f32),
        (2.0, -4.0, 0.42),
        (0.4, 4.0, 0.60),
        (2.8, 4.0, 0.55),
    ] {
        let top = Vec3::new(x, soffit(x), z);
        steel.block(
            Vec3::new(0.12, 0.012, BEAM.0 + 0.04),
            0.003,
            top - Vec3::Y * 0.008,
            Quat::IDENTITY,
        );
        for side in [-1.0_f32, 1.0] {
            steel.rod(
                top + Vec3::new(0.0, -0.01, side * 0.145),
                top + Vec3::new(0.0, 0.45, side * 0.145),
                0.008,
                8,
            );
        }
        let mut eye = Parts::new();
        eye.ring(top - Vec3::Y * 0.05, Vec3::X, 0.034, 0.009);
        steel.parts(eye);
        let sway = Vec3::new(rng.jitter(0.05), 0.0, rng.jitter(0.05));
        let end = top + sway - Vec3::Y * long;
        rope.bent(
            &[
                top - Vec3::Y * 0.07,
                top - Vec3::Y * (long * 0.5) + sway * 0.3,
                end,
            ],
            0.0085,
            8,
        );
        for _ in 0..10 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let spread = rng.range(0.008, 0.035);
            let tip = end + Vec3::new(a.cos() * spread, -rng.range(0.03, 0.08), a.sin() * spread);
            rope.rod(end + Vec3::Y * 0.02, tip, 0.0016, 4);
        }
    }
    let mut batch = Batch::new();
    batch.parts(rope);
    set.trim(batch, set.mats.galv, "cut-cables");
    set.trim(steel, set.mats.galv, "cable-eyes");
}
