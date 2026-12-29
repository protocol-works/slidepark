//! The two waterslides inside the greenhouse: the coral tube that comes in through the broken
//! roof, winds down its rusted lattice tower and ends over the splash pool, and the mouth of
//! the teal tube that leaves through the far gable.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use crate::assets::register;
use crate::zone::BuildResult;

use super::frame::{SILL_Y, vault_point};
use super::geo::{Builder, Rng, arc};
use super::outside::ground;
use super::shell::PLATFORM_Y;
use super::{Gh, HALF_L, SPRING_Y, VAULT_R};

/// Half the width of the steel portal the teal tube leaves through.
pub(super) const EXIT_PORTAL_HALF: f32 = 1.12;
/// Top of that portal.
pub(super) const EXIT_PORTAL_TOP: f32 = 2.96;
/// Outer radius of both tubes.
const TUBE_R: f32 = 0.72;
/// Length of one moulded section of tube, in metres.
const SECTION: f32 = 1.5;
/// Facets around a tube.
const SIDES: u32 = 32;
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
        Vec3::new(0.0, 1.74, 4.5),
        Vec3::new(0.0, 1.24, 3.3),
        Vec3::new(0.0, 1.02, 2.4),
        Vec3::new(0.0, 0.98, 1.75),
    ]);
    smooth(&points, 5)
}

/// The centre line of the teal tube, from its mouth on the platform out through the gable,
/// level on its trestles for a few metres, then round towards the evening sun and down.
fn teal_path(mouth: Vec3) -> Vec<Vec3> {
    let far = -HALF_L;
    smooth(
        &[
            mouth,
            Vec3::new(0.0, mouth.y, far - 1.5),
            Vec3::new(0.2, mouth.y - 0.05, far - 5.0),
            Vec3::new(2.0, mouth.y - 0.15, far - 8.5),
            Vec3::new(6.0, mouth.y - 0.4, far - 10.6),
            Vec3::new(12.0, mouth.y - 1.0, far - 11.6),
            Vec3::new(20.0, mouth.y - 3.5, far - 13.0),
            Vec3::new(30.0, mouth.y - 8.0, far - 16.0),
        ],
        6,
    )
}

/// A tube wall along `path`, with a flange and hoop every `section` metres.
fn tube(
    plastic: &mut Builder,
    steel: &mut Builder,
    bolts: &mut Builder,
    path: &[Vec3],
    section: f32,
) {
    plastic.pipe(path, TUBE_R, SIDES, false);
    for (at, tangent) in stations(path, section, section * 0.5) {
        // A pair of moulded flanges bolted face to face, with a steel band round the joint.
        let flange = [
            at - tangent * 0.07,
            at - tangent * 0.05,
            at + tangent * 0.05,
            at + tangent * 0.07,
        ];
        let lip = TUBE_R + 0.075;
        plastic.pipe_varying(&flange, &[TUBE_R, lip, lip, TUBE_R], SIDES, false, false);
        steel.pipe(
            &[at - tangent * 0.022, at + tangent * 0.022],
            lip + 0.008,
            SIDES,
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
                bolts.cube(
                    at + out * (TUBE_R + 0.04) + tangent * (side * 0.085),
                    Vec3::splat(0.032),
                );
            }
        }
    }
}

/// The rusted lattice tower the helix hangs from: four angle-iron legs, a ring of rails every
/// metre and a bit with cross bracing between, and a bracketed arm out to a saddle under the
/// tube at every quarter turn.
fn tower(b: &mut Builder, path: &[Vec3]) {
    let (half, height) = (0.6, 6.9);
    let base = Vec3::new(TOWER.x, 0.0, TOWER.y);
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let p = |c: (f32, f32), y: f32| base + Vec3::new(c.0 * half, y, c.1 * half);
    for c in corners {
        b.beam(p(c, 0.0), p(c, height), 0.11, 0.11, Vec3::X);
        b.cube(p(c, 0.6), Vec3::new(0.32, 0.04, 0.32));
        b.cube(p(c, height + 0.02), Vec3::new(0.18, 0.04, 0.18));
    }
    let levels = 6;
    let rise = (height - 0.8) / levels as f32;
    for level in 0..=levels {
        let y = 0.7 + level as f32 * rise;
        for i in 0..4 {
            let (a, c) = (corners[i], corners[(i + 1) % 4]);
            b.beam(p(a, y), p(c, y), 0.07, 0.07, Vec3::Y);
            if level < levels {
                // Flat-bar cross bracing, with a gusset where the bars cross.
                let face = (p(a, 0.0) + p(c, 0.0)) * 0.5 - base;
                let out = face.normalize() * 0.02;
                b.beam(
                    p(a, y + 0.04) + out,
                    p(c, y + rise - 0.04) + out,
                    0.05,
                    0.012,
                    face,
                );
                b.beam(
                    p(c, y + 0.04) - out,
                    p(a, y + rise - 0.04) - out,
                    0.05,
                    0.012,
                    face,
                );
                let middle = (p(a, y) + p(c, y + rise)) * 0.5;
                b.obox(
                    middle + out * 2.0,
                    Vec3::new(0.07, 0.07, 0.008),
                    Quat::from_rotation_arc(Vec3::Z, face.normalize()),
                    Vec2::ZERO,
                );
            }
        }
    }
    // An arm wherever the helix crosses one of the tower's four faces.
    let mut last_quadrant = None;
    for pair in path.windows(2) {
        let at = pair[0];
        let flat = Vec2::new(at.x - TOWER.x, at.z - TOWER.y);
        if (flat.length() - HELIX_R).abs() > 0.2 || at.y > height - 0.2 {
            continue;
        }
        let quadrant = (flat.y.atan2(flat.x) / FRAC_PI_2 + 0.5).floor() as i32;
        if last_quadrant == Some(quadrant) {
            continue;
        }
        let first = last_quadrant.is_none();
        last_quadrant = Some(quadrant);
        if first {
            continue;
        }
        let tangent = (pair[1] - pair[0]).normalize();
        let out = Vec3::new(flat.x, 0.0, flat.y).normalize();
        let side = out.cross(Vec3::Y);
        let saddle = at - Vec3::Y * (TUBE_R + 0.1);
        let root = base + out * half + Vec3::Y * saddle.y;
        let tip = Vec3::new(at.x, saddle.y, at.z) + out * (TUBE_R * 0.7);
        // Two channels side by side, a knee brace under them, and a ring rail to carry them.
        for k in [-0.16, 0.16] {
            b.beam(root + side * k, tip + side * k, 0.05, 0.1, Vec3::Y);
        }
        b.beam(tip - side * 0.24, tip + side * 0.24, 0.05, 0.1, Vec3::Y);
        b.beam(root - side * 0.5, root + side * 0.5, 0.07, 0.07, Vec3::Y);
        let knee = root - Vec3::Y * 1.05;
        b.beam(
            knee,
            root.lerp(tip, 0.72) - Vec3::Y * 0.05,
            0.06,
            0.06,
            side,
        );
        b.beam(knee - side * 0.5, knee + side * 0.5, 0.07, 0.07, Vec3::Y);
        // The saddle: a strap under the tube, bolted to the arm.
        let across = tangent.cross(Vec3::Y).normalize_or(out);
        let strap = arc(at, across, -Vec3::Y, TUBE_R + 0.05, 0.2, PI - 0.2, 12);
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

/// The slides' fibreglass, from the ride's own wall textures: chalky where the sun bleached
/// it, gel-coat crazed and patched, rust weeping below every joint and algae along the belly
/// where the water ran. The texture spans two sections along the tube and wraps once round
/// it, with its green band underneath. Opaque, so the bore lies in the tube's own shade.
fn wall(gh: &mut Gh<'_, '_>, name: &str, tint: u32) -> BuildResult<StandardMaterial> {
    let bump = gh
        .ctx
        .assets
        .normal_from_height("greenhouse/tube_height.jpg", 1.2)?;
    let bump = register(&mut gh.scene, &bump);
    Ok(gh
        .material(name, 1.0)?
        .with_color_hex(tint)
        .with_normal_map(bump)
        .with_normal_scale(0.5)
        .with_uv_scale(1.0 / (TAU * TUBE_R), 1.0 / (2.0 * SECTION))
        .with_uv_offset(-0.25, -0.25))
}

/// Builds both slides.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<Slides> {
    let coral = wall(gh, "tube_coral", 0xf09274)?
        .with_roughness(0.48)
        .with_clearcoat(0.55, 0.22)
        .with_translucency_amount(0.18);
    let teal = wall(gh, "tube_teal", 0xc8eee2)?
        .with_roughness(0.48)
        .with_clearcoat(0.50, 0.24);
    let rust = gh.material("rust", 1.0)?.with_metallic(0.35);
    let steel = gh
        .material("rust", 0.8)?
        .with_color_hex(0xb9b2a8)
        .with_metallic(0.5);

    let mut coral_wall = Builder::new();
    let mut teal_wall = Builder::new();
    let (mut hoops, mut bolts) = (Builder::new(), Builder::new());
    let (mut coral_bore, mut deep) = (Builder::new(), Builder::new());
    let mut teal_bore = [Builder::new(), Builder::new(), Builder::new()];
    let mut lattice = Builder::new();

    // The coral tube.
    let path = coral_path();
    tube(&mut coral_wall, &mut hoops, &mut bolts, &path, SECTION);
    let end = path[path.len() - 1];
    let end_dir = (end - path[path.len() - 2]).normalize();
    // The cut end, rolled over, and the bore behind it: in its own shade, darker with depth.
    coral_wall.ring(end, end_dir, TUBE_R - 0.012, 0.028, 48);
    let inside: Vec<Vec3> = path[path.len() - 16..].to_vec();
    let radii = vec![TUBE_R - 0.02; inside.len()];
    coral_bore.pipe_varying(&inside, &radii, SIDES, false, true);
    deep.disc(
        inside[2],
        (inside[3] - inside[2]).normalize(),
        TUBE_R - 0.02,
        24,
    );
    for (at, tangent) in stations(&inside, 1.5, 0.75) {
        hoops.ring(at, tangent, TUBE_R - 0.03, 0.012, 32);
    }
    tower(&mut lattice, &path);
    // Trestles: two under the run-out inside, three under the approach outside.
    for (at, tangent) in stations(&path[path.len() - 11..], 1.5, 0.6) {
        trestle(&mut lattice, at, tangent, 0.0);
    }
    for (at, tangent) in stations(&path, 5.2, 3.0) {
        if at.x < -8.8 {
            trestle(&mut lattice, at, tangent, ground(at.x, at.z) - 0.2);
        }
    }

    // The teal mouth on the platform.
    let mouth = Vec3::new(0.0, PLATFORM_Y + 0.14 + TUBE_R, -HALF_L + 1.1);
    let teal_line = teal_path(mouth);
    tube(&mut teal_wall, &mut hoops, &mut bolts, &teal_line, SECTION);
    // The bore: the tube runs out into the evening sun a metre past the wall, so its inside
    // glows with the light soaking through, joint after joint, until the bend hides it.
    let reach = 34.min(teal_line.len() - 1);
    for (bore, from, to) in [(0, 0, 7), (1, 7, 16), (2, 16, reach)] {
        let inside: Vec<Vec3> = teal_line[from..=to].to_vec();
        let radii = vec![TUBE_R - 0.02; inside.len()];
        teal_bore[bore].pipe_varying(&inside, &radii, SIDES, false, true);
    }
    let end = teal_line[reach];
    deep.disc(
        end,
        (teal_line[reach - 1] - end).normalize(),
        TUBE_R - 0.02,
        24,
    );
    for (at, tangent) in stations(&teal_line[..=reach], 1.5, 1.1) {
        hoops.ring(at, tangent, TUBE_R - 0.028, 0.009, 32);
    }
    // The entry bell: the mouth widens to a rolled rim riders sit down on.
    let bell: Vec<Vec3> = (0..=6)
        .map(|i| mouth + Vec3::Z * (0.5 - i as f32 * 0.5 / 6.0))
        .collect();
    let flare: Vec<f32> = (0..=6)
        .map(|i| {
            let t = 1.0 - i as f32 / 6.0;
            TUBE_R + 0.2 * t * t
        })
        .collect();
    teal_wall.pipe_varying(&bell, &flare, 48, false, false);
    let lining: Vec<f32> = flare.iter().map(|r| r - 0.012).collect();
    teal_wall.pipe_varying(&bell, &lining, 48, false, true);
    teal_wall.ring(bell[0], Vec3::Z, flare[0], 0.035, 48);
    for (at, tangent) in stations(&teal_line, 5.5, 5.0) {
        if at.z < -HALF_L - 2.0 {
            trestle(&mut lattice, at, tangent, ground(at.x, at.z) - 0.2);
        }
    }
    // A cradle under the mouth (saddled cleanly up to the tube belly) and the grab bar riders
    // swing in on, bolted to the platform with base plates.
    for z in [mouth.z + 0.1, mouth.z - 0.75] {
        lattice.beam(
            Vec3::new(-1.0, PLATFORM_Y + 0.05, z),
            Vec3::new(1.0, PLATFORM_Y + 0.05, z),
            0.1,
            0.1,
            Vec3::Y,
        );
        // Saddle chocks bridging the gap from the beam up to the outer skin of the tube
        // (stopping flush outside the inner bore so nothing pokes through the fiberglass).
        for s in [-1.0_f32, 1.0] {
            let side_x = s * 0.48;
            let tube_y = mouth.y - (TUBE_R * TUBE_R - side_x * side_x).max(0.0).sqrt();
            lattice.beam(
                Vec3::new(side_x, PLATFORM_Y + 0.08, z),
                Vec3::new(side_x, tube_y - 0.025, z),
                0.08,
                0.09,
                Vec3::Z,
            );
        }
        let strap = arc(
            Vec3::new(0.0, mouth.y, z),
            Vec3::X,
            -Vec3::Y,
            TUBE_R + 0.04,
            0.75,
            PI - 0.75,
            8,
        );
        for pair in strap.windows(2) {
            let radial = ((pair[0] + pair[1]) * 0.5 - Vec3::new(0.0, mouth.y, z)).normalize();
            lattice.beam(pair[0], pair[1], 0.08, 0.025, radial);
        }
    }
    for s in [-1.0, 1.0] {
        lattice.rod(
            Vec3::new(s * 0.88, PLATFORM_Y, mouth.z + 0.36),
            Vec3::new(s * 0.88, mouth.y + 1.02, mouth.z + 0.36),
            0.028,
            8,
        );
        lattice.cube(
            Vec3::new(s * 0.88, PLATFORM_Y + 0.014, mouth.z + 0.36),
            Vec3::new(0.14, 0.028, 0.14),
        );
    }
    lattice.rod(
        Vec3::new(-0.92, mouth.y + 1.0, mouth.z + 0.36),
        Vec3::new(0.92, mouth.y + 1.0, mouth.z + 0.36),
        0.024,
        8,
    );

    // The portal in the gable: an unglazed opening framed in the same cast iron as the rest,
    // with a bolted collar on stays where the tube passes through it.
    let mut portal = Builder::new();
    let z = -HALF_L - 0.04;
    let center = Vec3::new(0.0, mouth.y, z);
    let (bottom, top) = (SILL_Y, EXIT_PORTAL_TOP);
    for s in [-1.0, 1.0] {
        portal.beam(
            Vec3::new(s * EXIT_PORTAL_HALF, bottom, z),
            Vec3::new(s * EXIT_PORTAL_HALF, top, z),
            0.12,
            0.12,
            Vec3::Z,
        );
    }
    portal.beam(
        Vec3::new(-EXIT_PORTAL_HALF - 0.06, top, z),
        Vec3::new(EXIT_PORTAL_HALF + 0.06, top, z),
        0.12,
        0.12,
        Vec3::Z,
    );
    portal.ring(center + Vec3::Z * 0.05, Vec3::Z, TUBE_R + 0.09, 0.05, 48);
    for k in 0..4 {
        let a = FRAC_PI_2 * 0.5 + k as f32 * FRAC_PI_2;
        let dir = Vec3::new(a.cos(), a.sin(), 0.0);
        let reach = (EXIT_PORTAL_HALF / dir.x.abs()).min(if dir.y > 0.0 {
            (top - center.y) / dir.y
        } else {
            (center.y - bottom) / -dir.y
        });
        portal.beam(
            center + dir * (TUBE_R + 0.12),
            center + dir * reach,
            0.04,
            0.04,
            Vec3::Z,
        );
    }

    // The hole the coral tube came through: glazing bars torn loose and bent down round it,
    // a few still carrying a corner of glass.
    let (hole, hole_r) = roof_hole();
    let mut bent = Rng::new(77);
    for k in -2..=2 {
        let dz = k as f32 * 0.6 + 0.3;
        if dz.abs() >= hole_r {
            continue;
        }
        let reach = (hole_r * hole_r - dz * dz).sqrt() / VAULT_R;
        for side in [-1.0_f32, 1.0] {
            let theta = 2.74 + side * (reach + 0.05);
            let rim = vault_point(theta, VAULT_R - 0.02, hole.z + dz);
            let toward = (hole - rim).normalize();
            let inward = (Vec3::new(0.0, SPRING_Y, rim.z) - rim).normalize();
            let length = bent.range(0.35, 1.0);
            let droop = bent.range(0.3, 0.9);
            let knee = rim + toward * (length * 0.5) + inward * (length * droop * 0.3);
            let tip = knee
                + toward * (length * 0.4)
                + inward * (length * droop)
                + Vec3::Z * bent.jitter(0.25);
            portal.beam(rim - toward * 0.3, rim, 0.03, 0.045, inward);
            portal.beam(rim, knee, 0.03, 0.045, inward);
            portal.beam(knee, tip, 0.03, 0.045, inward);
        }
    }
    // The purlin the tube snapped, hanging by one end.
    let snapped = vault_point(2.74 - 0.2, VAULT_R - 0.05, hole.z + hole_r + 0.2);
    portal.beam(
        snapped,
        snapped + Vec3::new(0.5, -1.3, -1.6),
        0.06,
        0.08,
        Vec3::Y,
    );

    for k in 0..20 {
        let a = k as f32 / 20.0 * TAU;
        let at = center + Vec3::new(a.cos(), a.sin(), 0.0) * (TUBE_R + 0.2) + Vec3::Z * 0.045;
        portal.cube(at, Vec3::splat(0.035));
    }
    // An arched head over the panel with the frame's ring ornament in each corner.
    let head = arc(
        Vec3::new(0.0, top, z + 0.02),
        Vec3::X,
        Vec3::Y,
        EXIT_PORTAL_HALF,
        0.0,
        PI,
        24,
    );
    for pair in head.windows(2) {
        portal.beam(pair[0], pair[1], 0.07, 0.09, Vec3::Z);
    }
    for i in 1..8 {
        let a = i as f32 / 8.0 * PI;
        let spoke = Vec3::new(a.cos(), a.sin(), 0.0);
        portal.beam(
            Vec3::new(0.0, top, z + 0.02) + spoke * 0.3,
            Vec3::new(0.0, top, z + 0.02) + spoke * EXIT_PORTAL_HALF,
            0.03,
            0.04,
            Vec3::Z,
        );
    }
    portal.ring(Vec3::new(0.0, top, z + 0.02), Vec3::Z, 0.3, 0.025, 24);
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

    let paint = gh
        .material("iron", 0.68)?
        .with_color_hex(0xb2baa8)
        .with_metallic(0.26)
        .with_normal_scale(1.0);
    gh.add_probe_lit("exit-portal", portal.finish(), paint, true);
    let coral_inside = wall(gh, "tube_coral", 0xc87860)?;
    let dark = StandardMaterial::from_hex(0x0d1110).with_roughness(1.0);
    gh.add_probe_lit("coral-bore", coral_bore.finish(), coral_inside, false);
    // The teal bore dims with depth: three lengths, each darker, lit only by the room.
    for (bore, tint) in teal_bore.into_iter().zip([0xb4d6cc, 0x6c9088, 0x2c403a]) {
        let inside = wall(gh, "tube_teal", tint)?;
        gh.add_probe_lit_unreflected("teal-bore", bore.finish(), inside, false);
    }
    gh.add_probe_lit_unreflected("tube-deep", deep.finish(), dark, false);
    gh.add_probe_lit("coral-tube", coral_wall.finish(), coral, true);
    gh.add_probe_lit("teal-tube", teal_wall.finish(), teal, true);
    gh.add_probe_lit("tube-hoops", hoops.finish(), steel, true);
    gh.add_probe_lit_unreflected("tube-bolts", bolts.finish(), steel, false);
    gh.add_probe_lit("lattice", lattice.finish(), rust, true);

    // Colliders: the tower's island bed blocks the helix; the run-out and mouth need their own.
    gh.block(
        Vec3::new(-TUBE_R - 0.08, 0.0, 1.7),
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
