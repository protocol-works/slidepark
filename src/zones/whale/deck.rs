//! The sun deck on the left: a slab on round columns with stairs up the wall, a rail of
//! scaffold tube hung with orange netting, and a gap in it bridged by loose boards.

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet};
use super::{Set, WALL_X, WALL_Z};
use crate::assets::TexKind;
use crate::zone::{BuildResult, Collider};

/// Height of the deck's top, how thick it is, and its free edge.
pub const TOP: f32 = 3.1;
const THICK: f32 = 0.26;
pub const EDGE: f32 = -10.2;
/// Where it ends towards the front of the hall, at the head of the stairs.
const END: f32 = 6.0;
/// The gap the loose boards cross.
pub const GAP: (f32, f32) = (-2.0, 0.5);
/// The middle of the boards over it.
pub const BOARDS_X: f32 = -13.0;
/// The stairs: how wide, how many steps, how deep each.
const STAIR: f32 = 1.15;
const STEPS: usize = 17;
const GOING: f32 = 0.285;
/// The columns under it.
pub const COLUMNS: [f32; 4] = [-8.0, -4.0, 1.2, 4.9];
pub const COLUMN: (f32, f32) = (-10.75, 0.20);

/// Builds it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    slab(set);
    stairs(set);
    rail(set)?;
    Ok(())
}

fn slab(set: &mut Set<'_, '_>) {
    let mut cast = Batch::new();
    for (a, b) in [(-WALL_Z, GAP.0), (GAP.1, END)] {
        let size = Vec3::new(EDGE + WALL_X, THICK, b - a);
        let at = Vec3::new((EDGE - WALL_X) * 0.5, TOP - THICK * 0.5, (a + b) * 0.5);
        cast.block(size, 0.012, at, Quat::IDENTITY);
        set.colliders.push(Collider::cuboid(at, size));
        // The downstand beam over the columns.
        let beam = Vec3::new(0.32, 0.24, b - a - 0.02);
        cast.block(
            beam,
            0.012,
            Vec3::new(COLUMN.0, TOP - THICK - 0.11, (a + b) * 0.5),
            Quat::IDENTITY,
        );
    }
    set.solid(cast, set.mats.formed, "deck");

    let mut shafts = Batch::new();
    let high = TOP - THICK - 0.22;
    for z in COLUMNS {
        let foot = Vec3::new(COLUMN.0, 0.0, z);
        let r = COLUMN.1;
        shafts.at(
            &kit::lathe(
                &[
                    (r + 0.004, -0.02),
                    (r, 0.03),
                    (r, high - 0.06),
                    (r + 0.03, high - 0.01),
                    (r + 0.03, high + 0.02),
                ],
                40,
            ),
            foot,
            Quat::IDENTITY,
        );
        set.colliders.push(Collider::cylinder(foot, r, high));
    }
    set.solid(
        shafts,
        set.mats.formed.with_color_hex(0xf4f2ec),
        "deck-columns",
    );
    // The seam the cardboard shutter left, winding up each of them.
    let mut seams = Batch::new();
    for (k, z) in COLUMNS.into_iter().enumerate() {
        let point = |u: f32, v: f32| {
            let y = high * v;
            let a = y * 5.2 + k as f32 * 1.9;
            let r = COLUMN.1 + 0.0018;
            let p = Vec3::new(
                COLUMN.0 + a.cos() * r,
                y + (u - 0.5) * 0.014,
                z + a.sin() * r,
            );
            (p, [y, u * 0.02])
        };
        seams.add(&sheet(1, 90, point), Mat4::IDENTITY);
    }
    set.trim(
        seams,
        set.stuff.matt(0x6f6d68).with_double_sided(true),
        "deck-seams",
    );
    // Starter bars sticking out of both sides of the gap, and out of the end.
    let mut bars = Batch::new();
    let mut rng = Rng::new(8);
    for k in 0..15 {
        let x = -WALL_X + 0.25 + k as f32 * 0.31;
        for (z, way) in [(GAP.0, 1.0_f32), (GAP.1, -1.0)] {
            for y in [0.07_f32, 0.19] {
                let at = Vec3::new(x + rng.jitter(0.02), TOP - y, z - way * 0.02);
                let long = rng.range(0.16, 0.34);
                bars.rod(
                    at,
                    at + Vec3::new(rng.jitter(0.03), rng.jitter(0.03), way * long),
                    0.006,
                    6,
                );
            }
        }
    }
    set.trim(bars, set.mats.rust, "deck-bars");
}

/// The foot of the stairs, and their slope.
fn flight() -> (Vec3, f32) {
    let long = GOING * (STEPS - 1) as f32;
    (
        Vec3::new(-WALL_X + 0.03 + STAIR * 0.5, 0.0, END + long),
        TOP / STEPS as f32,
    )
}

fn stairs(set: &mut Set<'_, '_>) {
    let (foot, rise) = flight();
    let mut cast = Batch::new();
    for k in 0..STEPS - 1 {
        let top = rise * (k + 1) as f32;
        let z = foot.z - GOING * (k as f32 + 0.5);
        let size = Vec3::new(STAIR, rise + 0.06, GOING + 0.02);
        let at = Vec3::new(foot.x, top - size.y * 0.5, z);
        cast.block(size, 0.008, at, Quat::IDENTITY);
        set.colliders.push(Collider::aabb(
            Vec3::new(foot.x - STAIR * 0.5, (top - 0.5).max(-0.1), z - GOING * 0.5),
            Vec3::new(foot.x + STAIR * 0.5, top, z + GOING * 0.5),
        ));
    }
    let long = GOING * (STEPS - 1) as f32;
    let slope = (TOP / (long + GOING)).atan();
    let soffit = Vec3::new(foot.x, TOP * 0.5 - 0.22, foot.z - long * 0.5 - 0.06);
    cast.block(
        Vec3::new(STAIR - 0.02, 0.17, (long * long + TOP * TOP).sqrt() - 0.16),
        0.01,
        soffit,
        Quat::from_rotation_x(slope),
    );
    set.solid(cast, set.mats.formed, "stairs");
    // Below the flight nobody can stand up: closed with a sheet of ply and a brace.
    let mut ply = Batch::new();
    ply.cuboid(
        Vec3::new(0.018, 1.22, 1.35),
        Vec3::new(foot.x + STAIR * 0.5 - 0.05, 0.61, foot.z - 2.0),
        Quat::IDENTITY,
    );
    set.detail(ply, set.mats.ply, "stairs-ply");
    set.colliders.push(Collider::aabb(
        Vec3::new(foot.x - STAIR * 0.5, 0.0, END + 1.2),
        Vec3::new(foot.x + STAIR * 0.5 - 0.02, 1.0, foot.z - 1.2),
    ));

    // The handrail: scaffold tube on three standards.
    let mut tube = Batch::new();
    let x = foot.x + STAIR * 0.5 - 0.06;
    let on = |k: f32| Vec3::new(x, rise * (k + 1.0), foot.z - GOING * (k + 0.5));
    for k in [0.0_f32, 5.0, 10.0, 15.0] {
        let p = on(k);
        tube.rod(p, p + Vec3::Y * 1.02, 0.024, 12);
        coupler(&mut tube, p + Vec3::Y * 0.94);
        coupler(&mut tube, p + Vec3::Y * 0.48);
        tube.block(
            Vec3::new(0.14, 0.006, 0.14),
            0.002,
            p + Vec3::Y * 0.003,
            Quat::IDENTITY,
        );
    }
    let along = (on(15.0) - on(0.0)).normalize();
    for y in [0.48_f32, 0.94] {
        let side = Vec3::X * 0.048;
        tube.rod(
            on(0.0) + Vec3::Y * y + side - along * 0.25,
            on(15.0) + Vec3::Y * y + side + along * 0.2,
            0.024,
            12,
        );
    }
    set.detail(tube, set.mats.galv, "stairs-rail");
    for k in 0..STEPS - 1 {
        let p = on(k as f32);
        set.colliders.push(Collider::cuboid(
            p + Vec3::Y * 0.5,
            Vec3::new(0.05, 1.0, GOING),
        ));
    }
}

/// A scaffold coupler: two bolted halves round a tube.
fn coupler(out: &mut Batch, at: Vec3) {
    out.block(
        Vec3::new(0.068, 0.052, 0.075),
        0.008,
        at + Vec3::X * 0.018,
        Quat::IDENTITY,
    );
    out.rod(
        at + Vec3::new(0.02, 0.0, 0.036),
        at + Vec3::new(0.02, 0.0, 0.062),
        0.008,
        6,
    );
    out.rod(
        at + Vec3::new(-0.034, 0.016, -0.02),
        at + Vec3::new(-0.034, 0.016, 0.02),
        0.009,
        8,
    );
}

/// The rail along the free edge and across the end, with its netting.
fn rail(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut tube = Batch::new();
    let mut boards = Batch::new();
    let mut net = Batch::new();
    let x = EDGE - 0.09;
    let stairs_x = -WALL_X + STAIR + 0.1;
    // Runs of rail: `(from, to)`, both on the deck's top.
    let runs = [
        (
            Vec3::new(x, TOP, -WALL_Z + 0.12),
            Vec3::new(x, TOP, GAP.0 - 0.08),
        ),
        (
            Vec3::new(x, TOP, GAP.1 + 0.08),
            Vec3::new(x, TOP, END - 0.08),
        ),
        (
            Vec3::new(x, TOP, END - 0.08),
            Vec3::new(stairs_x, TOP, END - 0.08),
        ),
    ];
    let mut rng = Rng::new(21);
    for (a, b) in runs {
        let long = (b - a).length();
        let way = (b - a) / long;
        let out = Vec3::new(-way.z, 0.0, way.x);
        let posts = (long / 1.9).ceil() as usize;
        for k in 0..=posts {
            let p = a + way * (long * k as f32 / posts as f32);
            tube.rod(p, p + Vec3::Y * 1.16, 0.024, 12);
            tube.block(
                Vec3::new(0.15, 0.007, 0.15),
                0.002,
                p + Vec3::Y * 0.0035,
                Quat::IDENTITY,
            );
            for y in [0.56_f32, 1.06] {
                coupler(&mut tube, p + Vec3::Y * y);
            }
        }
        for y in [0.56_f32, 1.06] {
            let side = out * 0.046;
            tube.rod(
                a + side + Vec3::Y * y - way * 0.12,
                b + side + Vec3::Y * y + way * 0.12,
                0.024,
                12,
            );
        }
        let turn = Quat::from_rotation_arc(Vec3::X, way);
        boards.block(
            Vec3::new(long, 0.2, 0.036),
            0.004,
            (a + b) * 0.5 + out * 0.045 + Vec3::Y * 0.11,
            turn,
        );
        // The netting, tied at the posts, sagging and bellied between them.
        let seed = rng.range(0.0, 9.0);
        let point = |u: f32, v: f32| {
            let s = u * long;
            let bay = (u * posts as f32).fract();
            let sag = (bay * (1.0 - bay) * 4.0).sqrt();
            let fold = (s * 5.1 + seed).sin() * 0.011 + (s * 13.0 + v * 4.0 + seed).sin() * 0.006;
            let y = 0.10 + (1.03 - 0.065 * sag - 0.10) * v + (1.0 - v) * 0.02 * (s * 3.0).sin();
            let belly = 0.05 * sag * (v * (1.0 - v) * 4.0) + fold;
            (
                a + way * s + out * (0.082 + belly) + Vec3::Y * y,
                [s * 1.3, -y * 1.3],
            )
        };
        net.add(
            &sheet(((long * 9.0) as u32).max(8), 8, point),
            Mat4::IDENTITY,
        );
        let size = (way.abs() * long).with_y(1.2) + out.abs() * 0.12;
        set.colliders
            .push(Collider::cuboid((a + b) * 0.5 + Vec3::Y * 0.6, size));
    }
    set.detail(tube, set.mats.galv, "deck-rail");
    set.detail(boards, set.mats.sawn, "deck-toeboards");
    let net_look = netting(set)?;
    set.detail(net, net_look, "deck-netting");
    Ok(())
}

/// Orange debris netting, with real holes.
pub fn netting(set: &mut Set<'_, '_>) -> BuildResult<StandardMaterial> {
    let map = set
        .ctx
        .texture(&mut set.scene, "netting.webp", TexKind::Color)?;
    Ok(StandardMaterial::from_hex(0xe6cdbd)
        .with_roughness(0.75)
        .with_rim(0.0)
        .with_albedo_map(map)
        // Blended, not cut out: from across the hall its holes thin it instead of closing.
        .transparent(0.94)
        .with_double_sided(true))
}
