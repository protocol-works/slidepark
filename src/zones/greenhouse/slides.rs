//! The two waterslides inside the greenhouse: the coral tube that comes in through the broken
//! roof, winds down its rusted lattice tower and ends over the splash pool, and the mouth of
//! the teal tube that leaves through the far gable.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::zone::BuildResult;

use super::frame::SILL_Y;
use super::geo::{Builder, arc};
use super::shell::PLATFORM_Y;
use super::{Gh, HALF_L, SPRING_Y, VAULT_R};

/// Half the width of the steel portal the teal tube leaves through.
pub(super) const EXIT_PORTAL_HALF: f32 = 1.12;
/// Top of that portal.
pub(super) const EXIT_PORTAL_TOP: f32 = 2.96;
/// Outer radius of both tubes.
const TUBE_R: f32 = 0.72;
/// Centre of the lattice tower on the floor.
const TOWER: Vec2 = Vec2::new(-1.9, 5.7);
/// Radius of the helix around the tower.
const HELIX_R: f32 = 1.9;

/// Where the coral tube breaks through the vault, and the radius of the hole it left.
pub(super) fn roof_hole() -> (Vec3, f32) {
    let theta = 2.74_f32;
    (
        Vec3::new(
            theta.cos() * VAULT_R,
            SPRING_Y + theta.sin() * VAULT_R,
            TOWER.y + HELIX_R,
        ),
        1.5,
    )
}

/// What the rest of the zone needs to know about the slides.
pub(super) struct Slides {
    /// Centre of the teal tube's mouth.
    pub(super) exit_mouth: Vec3,
    /// Where the player stands after the ride in: in the pool, below the coral mouth.
    pub(super) arrival: Vec3,
}

/// A smooth curve through `points` (Catmull-Rom), `per` samples per span.
fn smooth(points: &[Vec3], per: u32) -> Vec<Vec3> {
    let n = points.len();
    let at = |i: isize| points[i.clamp(0, n as isize - 1) as usize];
    let mut out = Vec::new();
    for i in 0..n as isize - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                0.5 * ((2.0 * p1)
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(points[n - 1]);
    out
}

/// Points every `spacing` metres along a polyline, with the tangent at each.
fn stations(path: &[Vec3], spacing: f32, from: f32) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    let mut next = from;
    let mut walked = 0.0;
    for pair in path.windows(2) {
        let length = (pair[1] - pair[0]).length();
        while next <= walked + length {
            let t = (next - walked) / length.max(1e-5);
            out.push((pair[0].lerp(pair[1], t), (pair[1] - pair[0]).normalize()));
            next += spacing;
        }
        walked += length;
    }
    out
}

/// The centre line of the coral tube, from far outside to its mouth over the pool.
fn coral_path() -> Vec<Vec3> {
    let z = TOWER.y + HELIX_R;
    let mut points = vec![
        Vec3::new(-30.0, 22.5, z - 3.5),
        Vec3::new(-21.0, 16.6, z - 1.6),
        Vec3::new(-14.0, 12.6, z - 0.5),
        Vec3::new(-9.4, 9.9, z),
        Vec3::new(-6.6, 8.25, z),
        Vec3::new(-4.5, 6.95, z),
        Vec3::new(-3.05, 5.85, z),
    ];
    let (top, pitch) = (5.35, 2.5);
    let turns = 1.25;
    let steps = 20;
    for i in 0..=steps {
        let theta = turns * TAU * (1.0 - i as f32 / steps as f32);
        points.push(Vec3::new(
            TOWER.x + HELIX_R * theta.cos(),
            top - pitch * (turns - theta / TAU),
            TOWER.y + HELIX_R * theta.sin(),
        ));
    }
    points.extend([
        Vec3::new(0.0, 1.78, 4.5),
        Vec3::new(0.0, 1.32, 3.3),
        Vec3::new(0.0, 1.06, 2.3),
    ]);
    smooth(&points, 5)
}

/// The centre line of the teal tube, from its mouth on the platform out and down the hill.
fn teal_path(mouth: Vec3) -> Vec<Vec3> {
    smooth(
        &[
            mouth,
            Vec3::new(0.0, mouth.y, -HALF_L - 1.5),
            Vec3::new(0.3, mouth.y - 0.35, -HALF_L - 5.0),
            Vec3::new(1.6, mouth.y - 1.3, -HALF_L - 10.0),
            Vec3::new(4.5, mouth.y - 3.2, -HALF_L - 18.0),
            Vec3::new(9.0, mouth.y - 6.5, -HALF_L - 30.0),
        ],
        6,
    )
}

/// A tube wall along `path`, with a flange and hoop every `section` metres.
fn tube(plastic: &mut Builder, steel: &mut Builder, path: &[Vec3], section: f32) {
    plastic.pipe(path, TUBE_R, 24, false);
    for (at, tangent) in stations(path, section, section * 0.5) {
        // A pair of moulded flanges bolted face to face, with a steel band round the joint.
        let flange = [
            at - tangent * 0.07,
            at - tangent * 0.05,
            at + tangent * 0.05,
            at + tangent * 0.07,
        ];
        let lip = TUBE_R + 0.075;
        plastic.pipe_varying(&flange, &[TUBE_R, lip, lip, TUBE_R], 24, false, false);
        steel.pipe(
            &[at - tangent * 0.022, at + tangent * 0.022],
            lip + 0.008,
            24,
            false,
        );
        // Bolts around the flange.
        let pick = if tangent.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let u = tangent.cross(pick).normalize();
        let v = tangent.cross(u);
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU;
            let out = u * a.cos() + v * a.sin();
            for side in [-1.0, 1.0] {
                steel.cube(
                    at + out * (TUBE_R + 0.04) + tangent * (side * 0.085),
                    Vec3::splat(0.032),
                );
            }
        }
    }
}

/// The rusted lattice tower the helix hangs from, with an arm and saddle under each station.
fn tower(b: &mut Builder, path: &[Vec3]) {
    let (half, height) = (0.55, 6.6);
    let base = Vec3::new(TOWER.x, 0.0, TOWER.y);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for (sx, sz) in corners {
        let foot = base + Vec3::new(sx * half, 0.0, sz * half);
        // Angle-iron legs, slightly out of plumb.
        b.beam(
            foot,
            foot + Vec3::new(sx * -0.02, height, sz * 0.01),
            0.1,
            0.1,
            Vec3::X,
        );
        b.cube(foot + Vec3::Y * 0.58, Vec3::new(0.3, 0.03, 0.3));
    }
    let levels = 5;
    for level in 0..=levels {
        let y = 0.7 + level as f32 * (height - 0.9) / levels as f32;
        for i in 0..4 {
            let (a, c) = (corners[i], corners[(i + 1) % 4]);
            let p = |c: (f32, f32), y: f32| base + Vec3::new(c.0 * half, y, c.1 * half);
            b.beam(p(a, y), p(c, y), 0.06, 0.06, Vec3::Y);
            if level < levels {
                let y1 = y + (height - 0.9) / levels as f32;
                // One diagonal per face, alternating direction up the tower.
                let (lo, hi) = if (level + i as i32) % 2 == 0 {
                    (a, c)
                } else {
                    (c, a)
                };
                b.beam(p(lo, y + 0.03), p(hi, y1 - 0.03), 0.045, 0.045, Vec3::Y);
            }
        }
    }
    // Arms out to the helix: each station of the tube that is near the tower gets one.
    for (at, tangent) in stations(path, 1.45, 0.4) {
        let flat = Vec2::new(at.x - TOWER.x, at.z - TOWER.y);
        if (flat.length() - HELIX_R).abs() > 0.25 || at.y > height + 0.4 {
            continue;
        }
        let out = Vec3::new(flat.x, 0.0, flat.y).normalize();
        let saddle = at - Vec3::Y * (TUBE_R + 0.09);
        let root = base + out * (half * 1.2) + Vec3::Y * saddle.y;
        b.beam(root, saddle + out * 0.5, 0.07, 0.09, Vec3::Y);
        b.beam(
            root - Vec3::Y * 0.95,
            saddle + out * 0.15 - Vec3::Y * 0.05,
            0.045,
            0.045,
            Vec3::Y,
        );
        // The saddle: a strap under the tube.
        let side = tangent.cross(Vec3::Y).normalize_or(out);
        let strap = arc(at, side, -Vec3::Y, TUBE_R + 0.05, 0.25, PI - 0.25, 10);
        for pair in strap.windows(2) {
            let radial = ((pair[0] + pair[1]) * 0.5 - at).normalize();
            b.beam(pair[0], pair[1], 0.09, 0.02, radial);
        }
    }
}

/// An A-frame trestle under the tube at `at`.
fn trestle(b: &mut Builder, at: Vec3, tangent: Vec3, ground: f32) {
    let side = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
    let top = at - Vec3::Y * (TUBE_R + 0.08);
    let spread = 0.35 + (top.y - ground) * 0.16;
    for s in [-1.0, 1.0] {
        let foot = Vec3::new(top.x, ground, top.z) + side * (s * (0.5 + spread));
        b.beam(foot, top + side * (s * 0.5), 0.08, 0.08, tangent);
        b.cube(foot + Vec3::Y * 0.02, Vec3::new(0.28, 0.04, 0.28));
    }
    b.beam(top - side * 0.62, top + side * 0.62, 0.1, 0.08, Vec3::Y);
    if top.y - ground > 1.6 {
        let mid = ground + (top.y - ground) * 0.5;
        let half = 0.5 + spread * 0.5;
        b.beam(
            Vec3::new(top.x, mid, top.z) - side * half,
            Vec3::new(top.x, mid, top.z) + side * half,
            0.05,
            0.05,
            Vec3::Y,
        );
    }
    let strap = arc(at, side, -Vec3::Y, TUBE_R + 0.05, 0.3, PI - 0.3, 8);
    for pair in strap.windows(2) {
        let radial = ((pair[0] + pair[1]) * 0.5 - at).normalize();
        b.beam(pair[0], pair[1], 0.09, 0.02, radial);
    }
}

/// Sun soaking through thin plastic: the wall glows faintly in its own colour, so its shaded
/// side never goes as dead as an opaque pipe's would.
fn glow(material: StandardMaterial) -> StandardMaterial {
    let map = material.albedo_map;
    let material = material.with_emissive(0.16);
    match map {
        Some(map) => material.with_emissive_map(map),
        None => material,
    }
}

/// Builds both slides.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<Slides> {
    let coral = gh
        .material("coral", 2.6)?
        .with_normal_scale(0.3)
        .with_roughness(0.55)
        .with_clearcoat(0.3, 0.35);
    let coral = glow(coral);
    let teal = gh
        .material("teal", 2.6)?
        .with_normal_scale(0.3)
        .with_roughness(0.55)
        .with_clearcoat(0.3, 0.35);
    let teal = glow(teal);
    let rust = gh.material("rust", 1.0)?.with_metallic(0.35);
    let steel = gh
        .material("rust", 0.8)?
        .with_color_hex(0xb9b2a8)
        .with_metallic(0.5);
    let dark = StandardMaterial::from_hex(0x020202).with_roughness(1.0);

    let mut coral_wall = Builder::new();
    let mut teal_wall = Builder::new();
    let (mut coral_bore, mut teal_bore) = (Builder::new(), Builder::new());
    let mut hoops = Builder::new();
    let mut lattice = Builder::new();
    let mut black = Builder::new();

    // The coral tube.
    let path = coral_path();
    tube(&mut coral_wall, &mut hoops, &path, 1.5);
    let end = path[path.len() - 1];
    let end_dir = (end - path[path.len() - 2]).normalize();
    // Inside of the last few metres, a lip, and darkness further up.
    let inside: Vec<Vec3> = path[path.len() - 14..].to_vec();
    let radii = vec![TUBE_R - 0.035; inside.len()];
    coral_bore.pipe_varying(&inside, &radii, 24, false, true);
    coral_wall.ring(end, end_dir, TUBE_R - 0.018, 0.03, 28);
    let deep = inside[5];
    black.disc(deep, (inside[6] - deep).normalize(), TUBE_R - 0.03, 20);
    tower(&mut lattice, &path);
    // Trestles: two under the run-out inside, three under the approach outside.
    for (at, tangent) in stations(&path[path.len() - 11..], 1.5, 0.6) {
        trestle(&mut lattice, at, tangent, 0.0);
    }
    for (at, tangent) in stations(&path, 5.2, 3.0) {
        if at.x < -8.8 {
            trestle(&mut lattice, at, tangent, -0.4);
        }
    }

    // The teal mouth on the platform.
    let mouth = Vec3::new(0.0, PLATFORM_Y + 0.14 + TUBE_R, -HALF_L + 1.1);
    let teal_line = teal_path(mouth);
    tube(&mut teal_wall, &mut hoops, &teal_line, 2.1);
    let inside: Vec<Vec3> = teal_line[..12].to_vec();
    let radii = vec![TUBE_R - 0.035; inside.len()];
    teal_bore.pipe_varying(&inside, &radii, 24, false, true);
    // A flared lip.
    let lip = [mouth + Vec3::Z * 0.34, mouth + Vec3::Z * 0.16, mouth];
    teal_wall.pipe_varying(
        &lip,
        &[TUBE_R + 0.1, TUBE_R + 0.035, TUBE_R],
        24,
        false,
        false,
    );
    teal_wall.pipe_varying(
        &lip,
        &[TUBE_R + 0.07, TUBE_R, TUBE_R - 0.035],
        24,
        false,
        true,
    );
    teal_wall.ring(lip[0], Vec3::Z, TUBE_R + 0.085, 0.028, 28);
    black.disc(inside[10], Vec3::Z, TUBE_R - 0.03, 20);
    for (at, tangent) in stations(&teal_line, 5.5, 5.0) {
        if at.z < -HALF_L - 2.0 {
            trestle(&mut lattice, at, tangent, -0.4);
        }
    }
    // A cradle under the mouth and the grab bar riders swing in on.
    for z in [mouth.z + 0.1, mouth.z - 0.75] {
        lattice.beam(
            Vec3::new(-1.0, PLATFORM_Y + 0.05, z),
            Vec3::new(1.0, PLATFORM_Y + 0.05, z),
            0.1,
            0.1,
            Vec3::Y,
        );
    }
    for s in [-1.0, 1.0] {
        lattice.rod(
            Vec3::new(s * 0.95, PLATFORM_Y, mouth.z + 0.5),
            Vec3::new(s * 0.95, mouth.y + 1.02, mouth.z + 0.5),
            0.028,
            8,
        );
    }
    lattice.rod(
        Vec3::new(-0.99, mouth.y + 1.0, mouth.z + 0.5),
        Vec3::new(0.99, mouth.y + 1.0, mouth.z + 0.5),
        0.024,
        8,
    );

    // The steel portal in the gable: a plate with a round hole, framed in angle iron.
    let z = -HALF_L - 0.04;
    let center = Vec3::new(0.0, mouth.y, z);
    let (bottom, top) = (SILL_Y, EXIT_PORTAL_TOP);
    let edge = |a: f32| -> Vec3 {
        // Where the ray at angle `a` from the centre leaves the portal's rectangle.
        let (c, s) = (a.cos(), a.sin());
        let tx = if c.abs() > 1e-4 {
            EXIT_PORTAL_HALF / c.abs()
        } else {
            f32::MAX
        };
        let ty = if s > 1e-4 {
            (top - center.y) / s
        } else if s < -1e-4 {
            (center.y - bottom) / -s
        } else {
            f32::MAX
        };
        center + Vec3::new(c, s, 0.0) * tx.min(ty)
    };
    let segments = 48;
    for i in 0..segments {
        let (a0, a1) = (
            i as f32 / segments as f32 * TAU,
            (i + 1) as f32 / segments as f32 * TAU,
        );
        let inner = |a: f32| center + Vec3::new(a.cos(), a.sin(), 0.0) * (TUBE_R + 0.03);
        for (offset, normal) in [(0.035, Vec3::Z), (-0.035, Vec3::NEG_Z)] {
            let o = Vec3::Z * offset;
            let corners = [inner(a0) + o, inner(a1) + o, edge(a1) + o, edge(a0) + o];
            lattice.quad(corners, corners.map(|p| Vec2::new(p.x, -p.y)), normal);
        }
    }
    for s in [-1.0, 1.0] {
        lattice.beam(
            Vec3::new(s * EXIT_PORTAL_HALF, bottom, z),
            Vec3::new(s * EXIT_PORTAL_HALF, top, z),
            0.12,
            0.12,
            Vec3::Z,
        );
    }
    lattice.beam(
        Vec3::new(-EXIT_PORTAL_HALF - 0.06, top, z),
        Vec3::new(EXIT_PORTAL_HALF + 0.06, top, z),
        0.12,
        0.12,
        Vec3::Z,
    );
    // Rivets along the plate's edges.
    for i in 0..9 {
        let y = bottom + 0.15 + i as f32 * (top - bottom - 0.3) / 8.0;
        for s in [-1.0, 1.0] {
            hoops.cube(
                Vec3::new(s * (EXIT_PORTAL_HALF - 0.14), y, z + 0.04),
                Vec3::splat(0.03),
            );
        }
    }

    // The bores sit in their own shade: the same plastic, without the glow, much darker.
    let coral_inside = gh.material("coral", 2.6)?.with_color_hex(0x5e5450);
    let teal_inside = gh.material("teal", 2.6)?.with_color_hex(0x50585a);
    gh.add_probe_lit("coral-bore", coral_bore.finish(), coral_inside, false);
    gh.add_probe_lit("teal-bore", teal_bore.finish(), teal_inside, false);
    gh.add_probe_lit("coral-tube", coral_wall.finish(), coral, true);
    gh.add_probe_lit("teal-tube", teal_wall.finish(), teal, true);
    gh.add_probe_lit("tube-hoops", hoops.finish(), steel, true);
    gh.add_probe_lit("lattice", lattice.finish(), rust, true);
    gh.add_probe_lit("tube-dark", black.finish(), dark, false);

    // Colliders: the tower's island bed blocks the helix; the run-out and mouth need their own.
    gh.block(
        Vec3::new(-TUBE_R - 0.08, 0.0, 2.25),
        Vec3::new(TUBE_R + 0.08, 3.2, 7.7),
    );
    gh.block(
        Vec3::new(-EXIT_PORTAL_HALF, PLATFORM_Y, mouth.z - 0.05),
        Vec3::new(-TUBE_R + 0.06, 3.0, -HALF_L),
    );
    gh.block(
        Vec3::new(TUBE_R - 0.06, PLATFORM_Y, mouth.z - 0.05),
        Vec3::new(EXIT_PORTAL_HALF, 3.0, -HALF_L),
    );

    Ok(Slides {
        exit_mouth: mouth,
        arrival: Vec3::new(0.0, 0.0, 1.25),
    })
}
