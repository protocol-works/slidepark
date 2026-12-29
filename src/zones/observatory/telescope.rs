//! The refractor: a long brass tube on a German equatorial mount (polar axis, declination axis
//! with counterweights, setting circles, hand wheels) on a cast-iron pier, with a finder scope,
//! a rack focuser, a star diagonal and an eyepiece.
//!
//! The mount is laid out the way a real one works: the declination axis is square to the polar
//! axis and the tube square to the declination axis, so the telescope could really swing to
//! where it points, which is up through the slit.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{self, Batch};
use super::{SLIT_ANGLE, Set, dir};
use crate::zone::Collider;

/// What the rest of the zone needs to know about the telescope.
pub struct Scope {
    /// Where the tube sits in its cradle: the natural thing to look at.
    pub pivot: Vec3,
    /// The eyepiece.
    pub eyepiece: Vec3,
    /// Where the drive's cable leaves the mount.
    pub cable_from: Vec3,
}

/// A line parts are turned around: lathe profiles run along it from `origin`.
struct Axis {
    origin: Vec3,
    along: Vec3,
    rotation: Quat,
}

impl Axis {
    fn new(origin: Vec3, along: Vec3) -> Self {
        let along = along.normalize_or(Vec3::Y);
        Self {
            origin,
            along,
            rotation: Quat::from_rotation_arc(Vec3::Y, along),
        }
    }

    fn point(&self, distance: f32) -> Vec3 {
        self.origin + self.along * distance
    }

    /// Adds a lathe-turned part whose profile heights are distances along the axis.
    fn turn(&self, batch: &mut Batch, profile: &[(f32, f32)], segments: u32) {
        batch.at(&kit::lathe(profile, segments), self.origin, self.rotation);
    }

    /// Adds a raised band `width` long between radii `inner` and `outer`, centred at `distance`.
    fn band(&self, batch: &mut Batch, distance: f32, inner: f32, outer: f32, width: f32) {
        let (a, b) = (distance - width * 0.5, distance + width * 0.5);
        let bevel = ((outer - inner) * 0.3).min(width * 0.2);
        self.turn(
            batch,
            &[
                (inner, a),
                (outer - bevel, a),
                (outer, a + bevel),
                (outer, b - bevel),
                (outer - bevel, b),
                (inner, b),
            ],
            28,
        );
    }
}

/// A spoked hand wheel centred on `centre`, turning about `axis`.
fn hand_wheel(rim: &mut Batch, centre: Vec3, axis: Vec3, radius: f32) {
    let rotation = Quat::from_rotation_arc(Vec3::Z, axis.normalize_or(Vec3::Z));
    rim.at(&torus_mesh(radius, radius * 0.11, 8, 28), centre, rotation);
    let (u, v) = axis.normalize_or(Vec3::Z).any_orthonormal_pair();
    for k in 0..4 {
        let angle = k as f32 / 4.0 * TAU + 0.4;
        let out = u * angle.cos() + v * angle.sin();
        rim.rod(centre, centre + out * radius, radius * 0.07, 6);
    }
    rim.rod(
        centre - axis * (radius * 0.25),
        centre + axis * (radius * 0.35),
        radius * 0.2,
        10,
    );
}

/// Builds the telescope on its pier at the middle of the room.
pub fn build(set: &mut Set<'_, '_>) -> Scope {
    let mut iron = Batch::new();
    let mut brass = Batch::new();
    let mut fittings = Batch::new();
    let mut steel = Batch::new();
    let mut dark = Batch::new();

    // The pier: a cast column on a moulded foot, bolted to the floor.
    let pier = Axis::new(Vec3::ZERO, Vec3::Y);
    pier.turn(
        &mut iron,
        &[
            (0.64, 0.0),
            (0.64, 0.045),
            (0.58, 0.06),
            (0.5, 0.075),
            (0.47, 0.11),
            (0.45, 0.2),
            (0.4, 0.27),
            (0.33, 0.31),
            (0.31, 0.36),
            (0.33, 0.39),
            (0.3, 0.43),
            (0.27, 0.48),
            (0.2, 1.46),
            (0.225, 1.49),
            (0.225, 1.54),
            (0.2, 1.56),
            (0.2, 1.6),
            (0.25, 1.63),
            (0.25, 1.68),
            (0.0, 1.7),
        ],
        40,
    );
    for k in 0..8 {
        let angle = (k as f32 + 0.5) / 8.0 * TAU;
        let at = dir(angle) * 0.59;
        // Flat washer seated on the base flange, hex nut, and threaded anchor stud.
        steel.at(
            &cylinder_mesh(0.036, 0.036, 0.008, 12, false),
            at + Vec3::Y * 0.048,
            Quat::IDENTITY,
        );
        steel.at(
            &cylinder_mesh(0.024, 0.024, 0.026, 6, false),
            at + Vec3::Y * 0.064,
            Quat::from_rotation_y(angle * 1.7),
        );
        steel.rod(at + Vec3::Y * 0.048, at + Vec3::Y * 0.095, 0.011, 6);
    }
    // Four cast webs between foot and column.
    for k in 0..4 {
        let angle = k as f32 / 4.0 * TAU + 0.6;
        let out = dir(angle);
        iron.bar(
            out * 0.4 + Vec3::Y * 0.09,
            out * 0.27 + Vec3::Y * 0.62,
            0.045,
            0.22,
            out,
        );
    }
    // The maker's plate and cast-iron access door with brass turn-latch on the pier shaft.
    fittings.cuboid(
        Vec3::new(0.12, 0.05, 0.006),
        Vec3::new(0.05, 1.12, 0.236),
        Quat::from_rotation_y(0.2) * Quat::from_rotation_x(-0.07),
    );
    let door_a = -0.75_f32;
    let door_out = dir(door_a);
    let door_rot = Quat::from_rotation_y(-door_a) * Quat::from_rotation_z(0.07);
    let door_at = door_out * 0.245 + Vec3::Y * 0.72;
    iron.cuboid(Vec3::new(0.018, 0.34, 0.19), door_at, door_rot);
    iron.cuboid(Vec3::new(0.026, 0.38, 0.022), door_at + dir(door_a + FRAC_PI_2) * 0.095, door_rot);
    iron.cuboid(Vec3::new(0.026, 0.38, 0.022), door_at - dir(door_a + FRAC_PI_2) * 0.095, door_rot);
    fittings.at(
        &cylinder_mesh(0.014, 0.014, 0.024, 10, false),
        door_at + door_out * 0.014 + dir(door_a + FRAC_PI_2) * 0.06,
        Quat::from_rotation_arc(Vec3::Y, door_out),
    );
    set.colliders
        .push(Collider::cylinder(Vec3::ZERO, 0.47, 1.9));

    // The equatorial head on top of the pier.
    let head = Vec3::new(0.0, 1.86, 0.0);
    pier.turn(
        &mut iron,
        &[
            (0.17, 1.69),
            (0.23, 1.76),
            (0.25, 1.86),
            (0.22, 1.96),
            (0.13, 2.03),
            (0.0, 2.05),
        ],
        28,
    );
    let latitude = 0.82_f32;
    let north = dir(-FRAC_PI_2 - 0.3);
    let polar_dir = (north * latitude.cos() + Vec3::Y * latitude.sin()).normalize();
    let tube_dir = (dir(SLIT_ANGLE) * 0.84_f32.cos() + Vec3::Y * 0.84_f32.sin()).normalize();
    let dec_dir = polar_dir.cross(tube_dir).normalize();

    let polar = Axis::new(head, polar_dir);
    polar.turn(
        &mut iron,
        &[
            (0.0, -0.44),
            (0.1, -0.44),
            (0.1, -0.3),
            (0.125, -0.28),
            (0.125, 0.3),
            (0.15, 0.33),
            (0.15, 0.47),
            (0.0, 0.49),
        ],
        28,
    );
    // Hour circle with stepped brass vernier bezel, index pointer, worm wheel and hand wheel.
    polar.band(&mut fittings, -0.33, 0.09, 0.235, 0.018);
    polar.band(&mut fittings, -0.315, 0.16, 0.215, 0.008);
    polar.band(&mut iron, -0.39, 0.09, 0.19, 0.035);
    let (side, _) = polar_dir.any_orthonormal_pair();
    let side = (side - Vec3::Y * side.y).normalize_or(Vec3::X);
    fittings.cuboid(
        Vec3::new(0.016, 0.035, 0.055),
        polar.point(-0.312) + side * 0.22,
        Quat::from_rotation_arc(Vec3::Y, polar_dir),
    );
    let worm = polar.point(-0.39) + side * 0.2;
    let worm_axis = polar_dir.cross(side).normalize();
    steel.rod(worm - worm_axis * 0.16, worm + worm_axis * 0.3, 0.014, 8);
    iron.cuboid(
        Vec3::new(0.07, 0.07, 0.16),
        worm,
        Quat::from_rotation_arc(Vec3::Z, worm_axis),
    );
    hand_wheel(&mut iron, worm + worm_axis * 0.3, worm_axis, 0.1);
    // The clockwork drive: a box on the side of the head.
    let drive = head - side * 0.24 - Vec3::Y * 0.02;
    iron.cuboid(
        Vec3::new(0.2, 0.26, 0.16),
        drive,
        Quat::from_rotation_arc(Vec3::Y, polar_dir),
    );
    fittings.cuboid(
        Vec3::new(0.012, 0.12, 0.09),
        drive - side * 0.1,
        Quat::from_rotation_arc(Vec3::Y, polar_dir),
    );

    // The declination axis across the top of the polar axis.
    let cross = polar.point(0.42);
    let dec = Axis::new(cross, dec_dir);
    dec.turn(
        &mut iron,
        &[
            (0.0, -0.34),
            (0.085, -0.34),
            (0.1, -0.3),
            (0.12, -0.16),
            (0.16, -0.14),
            (0.16, 0.14),
            (0.12, 0.16),
            (0.11, 0.3),
            (0.15, 0.32),
            (0.15, 0.36),
            (0.0, 0.36),
        ],
        28,
    );
    // Declination setting circle: recessed brass rim, cast-iron inner dish, central brass hub,
    // six spokes, and vernier index pointer so it reads as a precision graduated instrument.
    dec.band(&mut fittings, -0.375, 0.145, 0.21, 0.02);
    dec.band(&mut fittings, -0.362, 0.16, 0.195, 0.01);
    dec.band(&mut iron, -0.378, 0.03, 0.155, 0.012);
    dec.band(&mut fittings, -0.368, 0.026, 0.068, 0.026);
    let (dec_u, dec_v) = dec_dir.any_orthonormal_pair();
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let radial = dec_u * a.cos() + dec_v * a.sin();
        fittings.rod(
            dec.point(-0.37) + radial * 0.055,
            dec.point(-0.37) + radial * 0.165,
            0.007,
            6,
        );
    }
    fittings.cuboid(
        Vec3::new(0.018, 0.05, 0.022),
        dec.point(-0.358) + dec_u * 0.198,
        dec.rotation,
    );
    steel.rod(dec.point(-0.3), dec.point(-1.2), 0.026, 12);
    for (at, radius) in [(-0.74, 0.155), (-0.93, 0.14)] {
        dec.turn(
            &mut iron,
            &[
                (0.03, at - 0.07),
                (radius - 0.02, at - 0.07),
                (radius, at - 0.05),
                (radius, at + 0.05),
                (radius - 0.02, at + 0.07),
                (0.03, at + 0.07),
            ],
            28,
        );
        // The clamp screw of each weight.
        let (u, _) = dec_dir.any_orthonormal_pair();
        steel.rod(
            dec.point(at) + u * radius,
            dec.point(at) + u * (radius + 0.05),
            0.012,
            6,
        );
    }
    dec.band(&mut steel, -1.19, 0.0, 0.05, 0.035);

    // The tube lies in a cradle on the other end of the declination axis.
    const TUBE: f32 = 0.16;
    let pivot = dec.point(0.36 + 0.05 + TUBE + 0.02);
    let tube = Axis::new(pivot, tube_dir);
    iron.bar(
        tube.point(-0.36) - dec_dir * (TUBE + 0.045),
        tube.point(0.36) - dec_dir * (TUBE + 0.045),
        0.24,
        0.05,
        dec_dir,
    );
    for at in [-0.27, 0.27] {
        tube.band(&mut iron, at, TUBE - 0.004, TUBE + 0.024, 0.06);
        let hinge = tube.point(at) + dec_dir * (TUBE + 0.03);
        steel.rod(hinge - tube_dir * 0.04, hinge + tube_dir * 0.04, 0.014, 8);
    }
    tube.turn(
        &mut brass,
        &[
            (0.092, -1.5),
            (0.1, -1.47),
            (0.1, -1.44),
            (0.15, -1.33),
            (TUBE, -1.3),
            (TUBE, 1.74),
            (TUBE + 0.012, 1.75),
            (TUBE + 0.012, 1.8),
            (TUBE + 0.03, 1.81),
            (TUBE + 0.03, 2.08),
            (TUBE + 0.022, 2.09),
            (TUBE + 0.016, 2.085),
            (TUBE + 0.016, 1.93),
        ],
        48,
    );
    // Stepped brass optical tube reinforcement rings + objective cell collar + dew-shield lip.
    for at in [-1.27, -0.72, 0.74, 1.4, 1.70] {
        tube.band(&mut fittings, at, TUBE - 0.002, TUBE + 0.011, 0.036);
        tube.band(&mut fittings, at, TUBE + 0.004, TUBE + 0.016, 0.014);
    }
    tube.band(&mut fittings, 2.075, TUBE + 0.02, TUBE + 0.038, 0.022);
    // The objective: dark glass a little way down the dew shield.
    dark.at(
        &cylinder_mesh(TUBE + 0.016, TUBE + 0.016, 0.01, 32, false),
        tube.point(1.93),
        tube.rotation,
    );

    // Focuser, star diagonal and eyepiece.
    tube.turn(
        &mut fittings,
        &[
            (0.0, -1.5),
            (0.066, -1.5),
            (0.066, -1.62),
            (0.058, -1.63),
            (0.046, -1.63),
            (0.046, -1.79),
            (0.052, -1.79),
            (0.052, -1.82),
            (0.0, -1.82),
        ],
        24,
    );
    // Rack-and-pinion brass focuser shaft, knurled brass knobs, locking collar, and pinion housing.
    let up = (Vec3::Y - tube_dir * tube_dir.y).normalize();
    let across = tube_dir.cross(up).normalize();
    let knob_at = tube.point(-1.56) - up * 0.072;
    steel.rod(knob_at - across * 0.145, knob_at + across * 0.145, 0.008, 8);
    for side in [-1.0, 1.0] {
        let knob = Axis::new(knob_at + across * (side * 0.105), across * side);
        knob.band(&mut fittings, 0.012, 0.008, 0.022, 0.018);
        knob.band(&mut fittings, 0.028, 0.0, 0.038, 0.024);
        knob.band(&mut fittings, 0.042, 0.0, 0.018, 0.008);
        // Fine knurled grip ribs around each brass focus wheel.
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let rim = (tube_dir * a.cos() + up * a.sin()) * 0.0385;
            fittings.rod(
                knob.point(0.017) + rim,
                knob.point(0.039) + rim,
                0.0022,
                4,
            );
        }
    }
    fittings.cuboid(
        Vec3::new(0.056, 0.15, 0.054),
        tube.point(-1.56) - up * 0.064,
        tube.rotation,
    );
    // Brass drawtube tension clamp collar & thumbscrew on top of the focuser barrel.
    tube.band(&mut fittings, -1.78, 0.045, 0.057, 0.018);
    fittings.rod(
        tube.point(-1.78) + up * 0.054,
        tube.point(-1.78) + up * 0.082,
        0.0045,
        6,
    );
    Axis::new(tube.point(-1.78) + up * 0.082, up).band(&mut fittings, 0.004, 0.0, 0.011, 0.008);
    let diagonal = tube.point(-1.87);
    dark.cuboid(Vec3::new(0.085, 0.1, 0.085), diagonal, tube.rotation);
    let ocular = Axis::new(diagonal, up);
    ocular.turn(
        &mut fittings,
        &[
            (0.0, 0.03),
            (0.03, 0.03),
            (0.03, 0.1),
            (0.038, 0.105),
            (0.038, 0.15),
            (0.03, 0.17),
            (0.024, 0.172),
            (0.017, 0.162),
            (0.0, 0.16),
        ],
        20,
    );
    // Brass eyepiece clamping ring, side set-screw, and dark ebonite eyecup rim.
    ocular.band(&mut fittings, 0.062, 0.029, 0.039, 0.018);
    fittings.rod(
        ocular.point(0.062) + across * 0.036,
        ocular.point(0.062) + across * 0.06,
        0.0038,
        6,
    );
    ocular.band(&mut dark, 0.166, 0.017, 0.031, 0.014);
    let eyepiece = ocular.point(0.17);

    // The finder: a small telescope riding on two ring brackets beside the eyepiece end.
    let finder_off = up * (TUBE + 0.11) + across * 0.1;
    let finder = Axis::new(pivot + finder_off, tube_dir);
    finder.turn(
        &mut fittings,
        &[
            (0.0, -1.46),
            (0.015, -1.46),
            (0.021, -1.44),
            (0.021, -1.39),
            (0.025, -1.38),
            (0.025, -1.33),
            (0.03, -1.32),
            (0.03, -0.66),
            (0.04, -0.65),
            (0.04, -0.54),
            (0.034, -0.535),
            (0.034, -0.6),
        ],
        20,
    );
    // Finder dew-shield lip and rear crosshair-focus ring.
    finder.band(&mut fittings, -0.545, 0.038, 0.044, 0.014);
    finder.band(&mut fittings, -1.36, 0.024, 0.032, 0.012);
    let finder_radial = finder_off.normalize();
    let finder_side = tube_dir.cross(finder_radial).normalize();
    for at in [-1.2, -0.78] {
        finder.band(&mut fittings, at, 0.03, 0.048, 0.024);
        let foot = tube.point(at) + finder_radial * (TUBE - 0.005);
        // Sculpted bracket foot + pillar connecting the finder ring to the optical tube.
        iron.cuboid(
            Vec3::new(0.052, 0.014, 0.044),
            foot + finder_radial * 0.008,
            Quat::from_rotation_arc(Vec3::Y, finder_radial),
        );
        iron.bar(
            foot,
            finder.point(at) - finder_radial * 0.042,
            0.028,
            0.02,
            tube_dir,
        );
        // Three brass collimation thumbscrews around each finder ring.
        for k in 0..3 {
            let a = k as f32 * TAU / 3.0 + 0.5;
            let screw_dir = finder_radial * a.cos() + finder_side * a.sin();
            let p0 = finder.point(at) + screw_dir * 0.044;
            let p1 = finder.point(at) + screw_dir * 0.068;
            fittings.rod(p0, p1, 0.004, 6);
            let head_axis = Axis::new(p1, screw_dir);
            head_axis.band(&mut fittings, 0.004, 0.0, 0.009, 0.008);
        }
    }

    // Slow-motion rods run from the mount back to wooden handles by the eyepiece.
    let mut wood = Batch::new();
    for (from, offset) in [
        (cross + dec_dir * 0.1 - up * 0.02, across * 0.26 - up * 0.1),
        (polar.point(0.2) + side * 0.1, -across * 0.27 - up * 0.16),
    ] {
        let to = tube.point(-1.34) + offset;
        steel.rod(from, to, 0.007, 6);
        let grip = Axis::new(to, to - from);
        // Brass ferrule collar joining the steel rod to the turned oak handle.
        grip.band(&mut fittings, -0.012, 0.006, 0.015, 0.022);
        grip.turn(
            &mut wood,
            &[
                (0.0, -0.01),
                (0.012, -0.01),
                (0.017, 0.02),
                (0.019, 0.07),
                (0.014, 0.11),
                (0.0, 0.115),
            ],
            10,
        );
    }
    // The declination clamp's hand wheel on the cradle side.
    hand_wheel(&mut iron, cross + up * 0.17 + dec_dir * 0.02, up, 0.075);

    set.solid(iron, set.mats.iron, "scope-iron");
    set.solid(
        brass,
        set.mats
            .brass
            .with_color_hex(0xffe09c)
            .with_clearcoat(0.55, 0.16),
        "scope-tube",
    );
    set.detail(
        fittings,
        set.mats
            .brass
            .with_color_hex(0xffd98a)
            .with_clearcoat(0.45, 0.2),
        "scope-fittings",
    );
    set.detail(steel, set.mats.steel, "scope-steel");
    set.detail(wood, set.mats.wood.with_color_hex(0x9a7050), "scope-wood");
    set.detail(
        dark,
        StandardMaterial::from_hex(0x06080b)
            .with_roughness(0.12)
            .with_clearcoat(1.0, 0.05),
        "scope-glass",
    );

    // What the player can bump into: the low end of the tube and the counterweights.
    let low = tube.point(-1.25);
    set.colliders.push(Collider::Box {
        center: low,
        half_extents: Vec3::new(0.2, 0.68, 0.2),
        rotation: tube.rotation,
    });
    set.colliders.push(Collider::Box {
        center: dec.point(-0.8),
        half_extents: Vec3::new(0.17, 0.42, 0.17),
        rotation: dec.rotation,
    });

    Scope {
        pivot,
        eyepiece,
        cable_from: drive - Vec3::Y * 0.13,
    }
}
