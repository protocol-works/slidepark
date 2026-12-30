//! Grounded Victorian conservatory storytelling props: weathered copper watering cans,
//! nested & cracked terracotta pot stacks, and coiled garden hoses with brass nozzles next to
//! the column watering spigots. All placements sit squarely on masonry copings well clear of
//! every player walk path.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::zone::BuildResult;

use super::Gh;
use super::fittings::pot;
use super::geo::Builder;

/// A Victorian long-spout copper watering can resting at `base`, spout pointing along `yaw`.
fn watering_can(b: &mut Builder, base: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    let xform = |p: Vec3| base + q * p;

    // Cylindrical slightly-tapered body with rolled base bead & top splash-shield dome.
    b.lathe(
        base,
        &[
            (0.118, 0.0),
            (0.122, 0.012),
            (0.116, 0.02),
            (0.106, 0.25),
            (0.112, 0.262),
            (0.104, 0.27),
            (0.068, 0.285),
            (0.064, 0.275),
        ],
        14,
    );
    b.disc(base + Vec3::Y * 0.002, Vec3::NEG_Y, 0.116, 12);

    // Long angled pouring spout from lower front wall up to the flared rose head.
    let spout_pts = [
        xform(Vec3::new(0.0, 0.055, 0.105)),
        xform(Vec3::new(0.0, 0.115, 0.205)),
        xform(Vec3::new(0.0, 0.205, 0.305)),
        xform(Vec3::new(0.0, 0.278, 0.372)),
    ];
    b.pipe_varying(&spout_pts, &[0.022, 0.018, 0.014, 0.011], 8, false, false);

    // Flared watering rose head at the spout tip.
    let tip = spout_pts[3];
    let dir = (spout_pts[3] - spout_pts[2]).normalize();
    b.lathe_along(
        tip - dir * 0.005,
        dir,
        &[
            (0.012, 0.0),
            (0.036, 0.042),
            (0.042, 0.052),
            (0.039, 0.058),
        ],
        12,
    );
    b.disc(tip + dir * 0.053, dir, 0.039, 12);

    // Diagonal spout brace strut back to the upper rim.
    b.rod(
        xform(Vec3::new(0.0, 0.225, 0.102)),
        xform(Vec3::new(0.0, 0.195, 0.275)),
        0.006,
        6,
    );

    // Curved rear handle & top carry bow.
    let rear_handle = [
        xform(Vec3::new(0.0, 0.245, -0.104)),
        xform(Vec3::new(0.0, 0.235, -0.168)),
        xform(Vec3::new(0.0, 0.145, -0.192)),
        xform(Vec3::new(0.0, 0.052, -0.162)),
        xform(Vec3::new(0.0, 0.045, -0.112)),
    ];
    b.pipe(&rear_handle, 0.009, 6, true);

    let top_bow = [
        xform(Vec3::new(0.0, 0.262, -0.104)),
        xform(Vec3::new(0.0, 0.345, -0.055)),
        xform(Vec3::new(0.0, 0.365, 0.018)),
        xform(Vec3::new(0.0, 0.328, 0.088)),
        xform(Vec3::new(0.0, 0.262, 0.104)),
    ];
    b.pipe(&top_bow, 0.009, 6, true);
}

/// Where the stacks of pots stand on the copings, and how they are turned.
const STACKS: [(Vec3, f32); 3] = [
    (Vec3::new(-1.14, 0.56, 5.55), 0.4),
    (Vec3::new(2.48, 0.60, -7.25), -0.8),
    (Vec3::new(5.72, 0.70, 6.25), PI * 0.6),
];
/// The shards beside a stack: where they lie, how they are turned, how long and how wide they are.
const SHARDS: [(Vec3, f32, f32, f32); 2] = [
    (Vec3::new(0.18, 0.009, 0.06), 0.35, 0.11, 0.075),
    (Vec3::new(0.22, 0.008, -0.07), -0.55, 0.085, 0.06),
];

/// Whether `at` is on one of the shards, which nobody had left there while the house was looked after.
pub(super) fn on_a_shard(at: Vec3) -> bool {
    STACKS.iter().any(|(base, yaw)| {
        let own = Quat::from_rotation_y(-yaw) * (at - *base);
        SHARDS.iter().any(|(off, ..)| own.distance(*off) < 0.07)
    })
}

/// A gardener's stack of 3 nested terracotta pots with broken rim shards beside it.
fn pot_stack(pots: &mut Builder, base: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    pot(pots, base, Vec3::Y, 0.135);
    pot(
        pots,
        base + Vec3::Y * 0.165,
        Vec3::new(0.06, 1.0, -0.04),
        0.132,
    );
    pot(
        pots,
        base + Vec3::Y * 0.325,
        Vec3::new(-0.07, 1.0, 0.08),
        0.128,
    );
    // Two fallen cracked clay shards resting flat on the coping next to the stack.
    for (off, angle, sx, sz) in SHARDS {
        pots.obox(
            base + q * off,
            Vec3::new(sx * 0.5, 0.009, sz * 0.5),
            q * Quat::from_rotation_y(angle),
            Vec2::new(off.x * 3.0, off.z * 3.0),
        );
    }
}

/// A coiled weathered rubber garden hose resting flat on a coping at `base`, with its brass
/// nozzle added to `brass`.
fn hose_coil(hose: &mut Builder, brass: &mut Builder, base: Vec3, yaw: f32) {
    let q = Quat::from_rotation_y(yaw);
    let r_tube = 0.014;
    let turns = 3.25_f32;
    let steps = 48;
    let mut path = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = t * turns * TAU;
        // Spiral inward slightly while stacking a second layer on the inner turns.
        let r = 0.24 - t * 0.085;
        let y = r_tube + if t > 0.55 { (t - 0.55) * 0.052 } else { 0.0 };
        let local = Vec3::new(a.cos() * r, y, a.sin() * r);
        path.push(base + q * local);
    }
    hose.pipe(&path, r_tube, 7, true);

    // Brass twist nozzle fitted to the outer tail of the coil.
    let end = path[steps];
    let prev = path[steps - 1];
    let dir = (end - prev).normalize_or(Vec3::X);
    brass.lathe_along(
        end,
        dir,
        &[
            (0.016, 0.0),
            (0.019, 0.018),
            (0.014, 0.024),
            (0.012, 0.075),
            (0.008, 0.095),
        ],
        10,
    );
}

/// Builds the storytelling props, merging clay pot stacks into `pots`.
pub(super) fn build(gh: &mut Gh<'_, '_>, pots: &mut Builder) -> BuildResult<()> {
    let mut copper = Builder::new();
    let mut hoses = Builder::new();

    // Weathered copper watering cans sitting squarely on raised-bed copings:
    // 1. Island bed coping next to the slide tower (visible in nave, arrival-pool, back).
    watering_can(&mut copper, Vec3::new(-1.14, 0.56, 4.15), 0.72);
    // 2. Exit-side raised bed coping (visible in exit, back, sunside).
    watering_can(&mut copper, Vec3::new(2.48, 0.60, -8.35), -2.15);

    // Gardener's nested & cracked terracotta pot stacks on bed copings (0 extra draw calls).
    for (base, yaw) in STACKS {
        pot_stack(pots, base, yaw);
    }

    // Coiled weathered garden hoses resting on aisle bed copings near column watering drops:
    // 1. Left-aisle bed near column (-5.0, 0, -6.0) (visible in ironwork & back).
    hose_coil(&mut hoses, &mut copper, Vec3::new(-5.82, 0.70, -5.85), 0.5);
    // 2. Right-aisle bed near column (5.0, 0, 3.0) (visible in sunside & nave).
    hose_coil(&mut hoses, &mut copper, Vec3::new(5.82, 0.62, 1.95), -1.1);

    let copper_mat = gh
        .material("rust", 0.45)?
        .with_color_hex(0xb8744c)
        .with_metallic(0.76)
        .with_roughness(0.38);
    let hose_mat = gh
        .material("iron", 0.4)?
        .with_color_hex(0x3a4834)
        .with_metallic(0.05)
        .with_roughness(0.72);

    gh.add_probe_lit_unreflected("copper-props", copper.finish(), copper_mat, true);
    gh.add_probe_lit_unreflected("garden-hoses", hoses.finish(), hose_mat, true);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_shards_go_in_the_tidy_years() {
        let mut pots = Builder::new();
        for (base, yaw) in STACKS {
            pot_stack(&mut pots, base, yaw);
        }
        let meshes = pots.finish();
        let gone: usize = (meshes.iter())
            .map(|mesh| {
                let on = |i: &u16| on_a_shard(Vec3::from(mesh.vertices[usize::from(*i)].pos));
                (mesh.indices.as_chunks::<3>().0.iter())
                    .filter(|tri| tri.iter().any(on))
                    .count()
            })
            .sum();
        // Boxes, twelve triangles each.
        assert_eq!(gone, STACKS.len() * SHARDS.len() * 12);
    }
}
