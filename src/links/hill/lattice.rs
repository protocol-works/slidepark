//! The rusted lattice towers that carry the slides: four splayed legs, ring beams and cross
//! bracing on concrete footings, with a cradle and a strap around the tube on top.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hoop};
use super::terrain::ground;
use crate::zone::{BuildCtx, BuildResult};

/// One tower from the ground up to the tube whose axis passes through `center` along
/// `tangent`. Steel goes to `steel`, the footings to `concrete`.
fn tower(steel: &mut Batch, concrete: &mut Batch, center: Vec3, tangent: Vec3, tube_radius: f32) {
    let tangent = tangent.normalize_or(Vec3::Z);
    let along = Vec3::new(tangent.x, 0.0, tangent.z).normalize_or(Vec3::Z);
    let across = along.cross(Vec3::Y);
    // The tube climbs through the cradle, so everything that holds it is set square to the
    // tube, and the cross beams sit low enough to clear its underside at both ends.
    let lift = across.cross(tangent).normalize_or(Vec3::Y);
    let lift = if lift.y < 0.0 { -lift } else { lift };
    let slope = (tangent.y / tangent.dot(along).abs().max(0.2)).abs();
    let half_top = 0.62;
    let top = center
        - Vec3::Y * ((tube_radius + 0.1) * (1.0 + slope * slope).sqrt() + slope * half_top + 0.06);
    let base_y = ground(top.x, top.z);
    let height = top.y - base_y;
    let half_base = half_top + 0.055 * height;
    let corner = |sx: f32, sz: f32, t: f32| {
        // `t` runs from the footing (0) to the cradle (1).
        let half = half_base + (half_top - half_base) * t;
        let p = top + across * (sx * half) + along * (sz * half);
        let y = if t <= 0.0 {
            ground(p.x, p.z) - 0.1
        } else {
            base_y + height * t
        };
        Vec3::new(p.x, y, p.z)
    };
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    // The cradle: two cross beams, saddle struts and a strap over the tube.
    for sz in [-1.0_f32, 1.0] {
        let (a, b) = (corner(-1.0, sz, 1.0), corner(1.0, sz, 1.0));
        steel.beam(a - across * 0.25, b + across * 0.25, 0.14, 0.12);
        let axis = center + tangent * (sz * half_top / tangent.dot(along).abs().max(0.2));
        for sx in [-1.0_f32, 1.0] {
            let foot = top + along * (sz * half_top) + across * (sx * 0.5);
            let seat = axis + (across * sx * 0.72 - lift * 0.7) * (tube_radius + 0.07);
            steel.beam(foot, seat, 0.09, 0.09);
        }
    }
    // The strap over the tube: one hoop of flat bar.
    hoop(
        steel,
        center,
        across.cross(lift),
        across,
        lift,
        (tube_radius + 0.06, tube_radius + 0.11),
        0.08,
        std::f32::consts::PI,
        48,
    );
    if height < 0.9 {
        // Barely off the ground: a concrete saddle is enough.
        concrete.cuboid(
            Vec3::new(top.x, base_y + height * 0.5 - 0.2, top.z),
            Vec3::new(0.85, height * 0.5 + 0.25, 0.45),
            Quat::from_rotation_arc(Vec3::X, across),
        );
        return;
    }
    let tiers = (height / 2.3).ceil().max(1.0) as u32;
    for (i, (sx, sz)) in corners.into_iter().enumerate() {
        steel.beam(corner(sx, sz, 0.0), corner(sx, sz, 1.0), 0.11, 0.11);
        let foot = corner(sx, sz, 0.0);
        concrete.cuboid(
            foot + Vec3::Y * 0.12,
            Vec3::new(0.3, 0.32, 0.3),
            Quat::from_rotation_arc(Vec3::X, across),
        );
        let (nx, nz) = corners[(i + 1) % 4];
        for tier in 0..tiers {
            let (t0, t1) = (tier as f32 / tiers as f32, (tier + 1) as f32 / tiers as f32);
            steel.beam(corner(sx, sz, t1), corner(nx, nz, t1), 0.07, 0.07);
            // Bracing zig-zags up each face.
            if tier % 2 == 0 {
                steel.beam(corner(sx, sz, t0), corner(nx, nz, t1), 0.055, 0.055);
            } else {
                steel.beam(corner(nx, nz, t0), corner(sx, sz, t1), 0.055, 0.055);
            }
        }
    }
}

/// Adds towers under the tube whose axis runs through `points` (one every `spacing` metres),
/// roughly every `every` metres between `from` and `to` metres along it, leaving out the
/// ranges in `skip` and any spot where a tower would stand in the way of a tube in `avoid`.
#[allow(
    clippy::too_many_arguments,
    reason = "one call per slide, all of it needed"
)]
pub(in super::super) fn add_towers(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    points: &[Vec3],
    spacing: f32,
    every: f32,
    tube_radius: f32,
    range: (f32, f32),
    skip: &[(f32, f32)],
    avoid: &[&[Vec3]],
) -> BuildResult<()> {
    let mut steel = Batch::new();
    let mut concrete = Batch::new();
    let index = |s: f32| ((s / spacing.max(0.01)) as usize).min(points.len().saturating_sub(2));
    let mut s = range.0;
    while s < range.1 {
        let at = s;
        s += every;
        if skip.iter().any(|(a, b)| at > *a && at < *b) {
            continue;
        }
        let i = index(at);
        let (p, along) = (points[i], points[i + 1] - points[i]);
        // A tower may not stand where another length of tube passes underneath.
        let blocked = avoid.iter().any(|rail| {
            rail.iter().step_by(3).any(|q| {
                let d = Vec2::new(q.x - p.x, q.z - p.z).length();
                d < 2.4 && q.y < p.y - 1.8
            })
        });
        if !blocked {
            tower(&mut steel, &mut concrete, p, along, tube_radius);
        }
    }
    if steel.is_empty() {
        return Ok(());
    }
    let rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.55);
    let footing = ctx.material(scene, "concrete", 2.0)?;
    add_batch(scene, steel, rust, "towers", true);
    add_batch(scene, concrete, footing, "footings", true);
    Ok(())
}

/// Adds the mast a helix hangs from: a lattice column at the centre of the stretch of `rail`
/// between `range.0` and `range.1` metres, with an arm and a strap out to the tube every few
/// metres.
pub(in super::super) fn add_mast(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &super::super::rail::Rail,
    range: (f32, f32),
    tube_radius: f32,
) -> BuildResult<()> {
    let mut steel = Batch::new();
    let mut concrete = Batch::new();
    let samples: Vec<Vec3> = (0..=40)
        .map(|i| rail.position(range.0 + (range.1 - range.0) * i as f32 / 40.0))
        .collect();
    let mean = samples.iter().copied().sum::<Vec3>() / samples.len() as f32;
    let top_y = samples.iter().map(|p| p.y).fold(f32::MIN, f32::max) + 1.6;
    let base_y = ground(mean.x, mean.z);
    let half = 0.8;
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let corner =
        |(sx, sz): (f32, f32), y: f32| Vec3::new(mean.x + sx * half, y, mean.z + sz * half);
    let tiers = ((top_y - base_y) / 2.4).ceil().max(1.0) as u32;
    for (i, c) in corners.into_iter().enumerate() {
        let foot_y = ground(mean.x + c.0 * half, mean.z + c.1 * half) - 0.1;
        steel.beam(corner(c, foot_y), corner(c, top_y), 0.14, 0.14);
        concrete.cuboid(
            corner(c, foot_y + 0.15),
            Vec3::new(0.36, 0.35, 0.36),
            Quat::IDENTITY,
        );
        let next = corners[(i + 1) % 4];
        for tier in 0..tiers {
            let y = |t: u32| base_y + (top_y - base_y) * t as f32 / tiers as f32;
            steel.beam(
                corner(c, y(tier + 1)),
                corner(next, y(tier + 1)),
                0.08,
                0.08,
            );
            let (a, b) = if tier % 2 == 0 { (c, next) } else { (next, c) };
            steel.beam(corner(a, y(tier)), corner(b, y(tier + 1)), 0.06, 0.06);
        }
    }
    // Arms out to the tube.
    let mut s = range.0 + 1.5;
    while s < range.1 {
        let (p, (tangent, _, _)) = (rail.position(s), rail.frame(s));
        let out = Vec3::new(p.x - mean.x, 0.0, p.z - mean.z);
        let reach = out.length();
        if reach > 2.0 {
            let dir = out / reach;
            let under = p - Vec3::Y * (tube_radius + 0.3);
            let root = Vec3::new(mean.x, under.y, mean.z) + dir * half;
            steel.beam(root, under + dir * (tube_radius + 0.3), 0.12, 0.16);
            steel.beam(root - Vec3::Y * 1.7, under - dir * 0.4, 0.07, 0.07);
            let across = tangent.cross(Vec3::Y).normalize_or(dir);
            let lift = across.cross(tangent).normalize_or(Vec3::Y);
            hoop(
                &mut steel,
                p,
                across.cross(lift),
                across,
                lift,
                (tube_radius + 0.06, tube_radius + 0.11),
                0.08,
                std::f32::consts::PI,
                48,
            );
        }
        s += 4.4;
    }
    let rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.55);
    let footing = ctx.material(scene, "concrete", 2.0)?;
    add_batch(scene, steel, rust, "mast", true);
    add_batch(scene, concrete, footing, "mast-footings", true);
    Ok(())
}
