//! What decades of use and neglect left in the room: the railing round the stair well, pipes and
//! a caged lamp on the wall, the water park's paint and signs, a lifebuoy, a bucket, loose
//! sheets on the floor.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::desk::sheet;
use super::kit::{self, Batch, Rng};
use super::shell::{self, STAIR};
use super::telescope::Scope;
use super::{ROOM_RADIUS, SLIDE_ANGLE, Set, dir, wall_point};
use crate::assets::TexKind;
use crate::zone::{BuildResult, Collider};

/// Where the caged lamp hangs on the wall.
const LAMP_ANGLE: f32 = 1.9;

/// The railing on three sides of the stair well and a chain across the fourth.
fn railing(set: &mut Set<'_, '_>) {
    let shell::Rect(x0, z0, x1, z1) = STAIR;
    let off = 0.1;
    let corners = [
        Vec3::new(x1 + off, 0.0, z0 - 0.02),
        Vec3::new(x1 + off, 0.0, z1 + off),
        Vec3::new(x0 - off, 0.0, z1 + off),
        Vec3::new(x0 - off, 0.0, z0 - 0.02),
    ];
    let mut iron = Batch::new();
    let mut rng = Rng::new(5);
    let top = Vec3::Y * 1.02;
    for side in corners.windows(2) {
        let (a, b) = (side[0], side[1]);
        let length = (b - a).length();
        let bays = (length / 0.82).round().max(1.0) as u32;
        for k in 0..=bays {
            let foot = a.lerp(b, k as f32 / bays as f32);
            // Nothing is quite plumb any more.
            let lean = Vec3::new(rng.jitter(0.012), 0.0, rng.jitter(0.012));
            iron.rod(foot, foot + top + lean, 0.019, 8);
            iron.at(
                &cylinder_mesh(0.05, 0.055, 0.014, 10, false),
                foot + Vec3::Y * 0.007,
                Quat::IDENTITY,
            );
            iron.at(
                &super::desktop::ball(0.03, 6),
                foot + top + lean + Vec3::Y * 0.02,
                Quat::IDENTITY,
            );
        }
        for (height, radius) in [(0.96, 0.021), (0.52, 0.014), (0.14, 0.014)] {
            let sag = Vec3::Y * (height - rng.range(0.0, 0.012));
            iron.rod(a + sag, b + sag, radius, 8);
        }
        let mid = (a + b) * 0.5;
        let size = (b - a).abs() + Vec3::new(0.07, 1.1, 0.07);
        set.colliders
            .push(Collider::cuboid(mid + Vec3::Y * 0.55, size));
    }
    // The chain across the head of the stairs, hooked into iron collars on both end posts.
    let (a, b) = (corners[3] + Vec3::Y * 0.9, corners[0] + Vec3::Y * 0.9);
    for end in [a, b] {
        iron.at(
            &cylinder_mesh(0.032, 0.032, 0.035, 10, false),
            end,
            Quat::IDENTITY,
        );
    }
    let links: Vec<Vec3> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            a.lerp(b, t) - Vec3::Y * (0.26 * (1.0 - (2.0 * t - 1.0).powi(2)))
        })
        .collect();
    iron.at(
        &kit::pipe(&links, 0.011, 6, true),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    set.colliders.push(Collider::cuboid(
        (a + b) * 0.5 - Vec3::Y * 0.35,
        Vec3::new((b - a).length(), 1.1, 0.07),
    ));
    set.detail(iron, set.mats.iron.with_color_hex(0x8f9a94), "railing");
}

/// Pipes and conduit round the wall, the caged lamp they feed and the telescope's drive cable.
fn services(set: &mut Set<'_, '_>, scope: &Scope) {
    let mut pipes = Batch::new();
    let mut clips = Batch::new();
    let run = |from: f32, to: f32, radius: f32, y: f32| -> Vec<Vec3> {
        let steps = ((to - from).abs() / 0.08).ceil() as u32;
        (0..=steps)
            .map(|k| wall_point(from + (to - from) * k as f32 / steps as f32, radius, y))
            .collect()
    };
    let (from, to) = (1.22, 2.98);
    for (y, bore) in [(2.52, 0.036), (2.66, 0.021)] {
        let r = ROOM_RADIUS - bore - 0.045;
        let mut line = Vec::new();
        // Turn cleanly into the stone wall at the left end with a cast-iron escutcheon flange.
        line.push(wall_point(from, ROOM_RADIUS + 0.05, y));
        line.push(wall_point(from, r, y));
        clips.at(
            &cylinder_mesh(bore + 0.032, bore + 0.036, 0.02, 12, false),
            wall_point(from, ROOM_RADIUS - 0.01, y),
            Quat::from_rotation_arc(Vec3::Y, -dir(from)),
        );
        line.extend(run(from, to, r, y));
        if bore > 0.03 {
            // The big pipe turns down at the end and goes into the floor past a stop valve.
            let end = to + 0.03;
            line.extend([
                wall_point(end, r, y - 0.06),
                wall_point(end, r, y - 0.4),
                wall_point(end, r, 1.0),
                wall_point(end, r, 0.0),
            ]);
            // Floor base flange and wall clips along the vertical riser.
            clips.at(
                &cylinder_mesh(bore + 0.04, bore + 0.045, 0.022, 12, false),
                wall_point(end, r, 0.011),
                Quat::IDENTITY,
            );
            for clip_y in [0.55, 1.65, 2.15] {
                clips.cuboid(
                    Vec3::new(0.05 + bore, 0.018, bore * 2.0 + 0.03),
                    wall_point(end, r, clip_y) + dir(end) * 0.03,
                    Quat::from_rotation_y(-end),
                );
            }
            let valve = wall_point(end, r, 1.18);
            pipes.at(
                &kit::lathe(
                    &[(0.04, -0.07), (0.055, -0.05), (0.055, 0.05), (0.04, 0.07)],
                    12,
                ),
                valve,
                Quat::IDENTITY,
            );
            let stem = -dir(end);
            pipes.rod(valve, valve + stem * 0.14, 0.012, 6);
            clips.at(
                &torus_mesh(0.075, 0.009, 6, 20),
                valve + stem * 0.14,
                Quat::from_rotation_arc(Vec3::Z, stem),
            );
            for k in 0..3 {
                let spoke = Quat::from_axis_angle(stem, k as f32 * TAU / 3.0) * Vec3::Y * 0.075;
                clips.rod(
                    valve + stem * 0.14 - spoke,
                    valve + stem * 0.14 + spoke,
                    0.006,
                    5,
                );
            }
        } else {
            // The upper conduit turns cleanly into the wall at its right end too.
            line.push(wall_point(to, ROOM_RADIUS + 0.05, y));
            clips.at(
                &cylinder_mesh(bore + 0.028, bore + 0.032, 0.02, 12, false),
                wall_point(to, ROOM_RADIUS - 0.01, y),
                Quat::from_rotation_arc(Vec3::Y, -dir(to)),
            );
        }
        pipes.at(
            &kit::pipe(&line, bore, 10, true),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        // Couplings and wall clips.
        let mut a = from + 0.1;
        while a < to {
            let at = wall_point(a, r, y);
            clips.cuboid(
                Vec3::new(0.05 + bore, 0.012, bore * 2.0 + 0.03),
                at + dir(a) * 0.03,
                Quat::from_rotation_y(-a) * Quat::from_rotation_z(FRAC_PI_2),
            );
            pipes.at(
                &kit::lathe(&[(bore + 0.007, -0.03), (bore + 0.007, 0.03)], 10),
                wall_point(a + 0.07, r, y),
                Quat::from_rotation_arc(Vec3::Y, dir(a + 0.07 + FRAC_PI_2)),
            );
            a += 0.31;
        }
    }
    // Conduit down to the lamp.
    let lamp = wall_point(LAMP_ANGLE, ROOM_RADIUS - 0.03, 2.08);
    pipes.rod(lamp.with_y(2.66), lamp + Vec3::Y * 0.05, 0.011, 6);
    set.detail(pipes, set.mats.rust.with_color_hex(0xb9b2a6), "wall-pipes");

    // The lamp: a cast back box, a glass jar and a wire cage.
    let face = -dir(LAMP_ANGLE);
    let out = Quat::from_rotation_arc(Vec3::Y, face);
    clips.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.085, 0.0),
                (0.085, 0.03),
                (0.06, 0.05),
                (0.052, 0.07),
            ],
            14,
        ),
        lamp,
        out,
    );
    for k in 0..8 {
        let around = Quat::from_axis_angle(face, k as f32 * TAU / 8.0);
        let rib = [
            lamp + face * 0.05 + around * (Vec3::Y * 0.075),
            lamp + face * 0.16 + around * (Vec3::Y * 0.078),
            lamp + face * 0.235 + around * (Vec3::Y * 0.05),
            lamp + face * 0.255,
        ];
        clips.at(
            &kit::pipe(&rib, 0.0035, 5, false),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
    for along in [0.1, 0.18] {
        clips.at(
            &torus_mesh(0.078, 0.0035, 5, 20),
            lamp + face * along,
            Quat::from_rotation_arc(Vec3::Z, face),
        );
    }
    let mut jar = Batch::new();
    jar.at(
        &kit::lathe(
            &[
                (0.05, 0.06),
                (0.058, 0.1),
                (0.058, 0.17),
                (0.04, 0.215),
                (0.0, 0.23),
            ],
            14,
        ),
        lamp,
        out,
    );
    set.overlay(
        jar,
        StandardMaterial::from_hex(0xffb86e).with_emissive(4.5),
        "wall-lamp-glass",
    );
    set.baked.points.push(PointLight::new(
        lamp + face * 0.34 - Vec3::Y * 0.05,
        0xffa24e,
        1.5,
        7.0,
    ));

    // The drive cable: off the mount, across the floor and up to a switch box on the wall.
    let socket = 4.25;
    let foot = scope.cable_from.with_y(0.0) + dir(socket) * 0.55;
    let cable = [
        scope.cable_from,
        scope.cable_from.lerp(foot, 0.5) + Vec3::Y * 0.3,
        foot + Vec3::Y * 0.012,
        wall_point(socket - 0.2, 2.2, 0.012),
        wall_point(socket + 0.12, 3.4, 0.012),
        wall_point(socket - 0.04, 4.6, 0.012),
        wall_point(socket, ROOM_RADIUS - 0.04, 0.02),
        wall_point(socket, ROOM_RADIUS - 0.03, 0.5),
        wall_point(socket, ROOM_RADIUS - 0.03, 1.2),
    ];
    let mut rubber = Batch::new();
    rubber.at(
        &kit::pipe(&cable, 0.008, 6, true),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    set.detail(
        rubber,
        StandardMaterial::from_hex(0x121110).with_roughness(0.6),
        "drive-cable",
    );
    clips.cuboid(
        Vec3::new(0.09, 0.26, 0.18),
        wall_point(socket, ROOM_RADIUS - 0.05, 1.32),
        Quat::from_rotation_y(-socket),
    );
    clips.rod(
        wall_point(socket, ROOM_RADIUS - 0.1, 1.36),
        wall_point(socket, ROOM_RADIUS - 0.16, 1.43),
        0.008,
        6,
    );
    set.detail(
        clips,
        set.mats.iron.with_color_hex(0x7c8884),
        "wall-fittings",
    );
}

/// The water park's paint and signs on the stone around the slide.
fn wayfinding(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let paint = set
        .ctx
        .texture(&mut set.scene, "paint.png", TexKind::Color)?;
    let material = StandardMaterial::from_hex(0xa89e90)
        .with_roughness(0.85)
        .with_albedo_map(paint)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true);
    let r = ROOM_RADIUS - 0.008;
    let mut painted = Batch::new();
    let mut add = |mesh: MeshData| {
        painted.at(&mesh, Vec3::ZERO, Quat::IDENTITY);
    };
    // The legend, right of the mouth, its arrow pointing at it.
    let start = SLIDE_ANGLE + 0.33;
    add(kit::wall_card(
        r,
        (start, start + 2.4 / r),
        (1.5, 2.1),
        [0.0, 0.0, 1.0, 0.5],
    ));
    // The dado stripe, both ways from the portal.
    for (a0, a1) in [
        (SLIDE_ANGLE + 0.3, SLIDE_ANGLE + 2.35),
        (2.3, SLIDE_ANGLE - 0.3),
    ] {
        let length = (a1 - a0) * r;
        add(kit::wall_card(
            r,
            (a0, a1),
            (0.98, 1.168),
            [0.0, 0.5, length / 3.0, 0.625],
        ));
    }
    // The roundel over the keystone and the rule sign left of the mouth.
    let half = 0.2 / r;
    add(kit::wall_card(
        r - 0.004,
        (SLIDE_ANGLE - half, SLIDE_ANGLE + half),
        (2.57, 2.97),
        [0.39, 0.656, 0.547, 0.969],
    ));
    let sign = SLIDE_ANGLE - 0.42;
    let face = -dir(sign);
    add({
        let mut card = kit::card_uv(0.56, 0.265, [0.0, 0.641, 0.371, 0.996]);
        let turn = Quat::from_axis_angle(face, -0.035) * kit::upright(face);
        for v in &mut card.vertices {
            let p = wall_point(sign, ROOM_RADIUS - 0.022, 1.66) + turn * Vec3::from(v.pos);
            v.pos = p.to_array();
            v.normal = face.to_array();
        }
        kit::fix_winding(&mut card);
        card
    });
    // Lightmapped like the wall it is on, but it must not shade that wall.
    painted.spawn(&mut set.scene, material, "wayfinding", false);
    Ok(())
}

/// Loose things on the floor: a lifebuoy, a bucket, a crate, sheets of paper.
fn clutter(set: &mut Set<'_, '_>) -> BuildResult<()> {
    // The lifebuoy leans on the wall right of the slide.
    let at = SLIDE_ANGLE + 0.72;
    let centre = wall_point(at, ROOM_RADIUS - 0.2, 0.36);
    let normal = (-dir(at) * 0.9 + Vec3::Y * 0.42).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Z, normal);
    let mut ring = Batch::new();
    ring.at(&torus_mesh(0.3, 0.062, 16, 56), centre, turn);
    let skin = set
        .ctx
        .texture(&mut set.scene, "lifebuoy.jpg", TexKind::Color)?;
    set.detail(
        ring,
        StandardMaterial::from_hex(0x7c746a)
            .with_roughness(0.9)
            .with_albedo_map(skin),
        "lifebuoy",
    );
    set.colliders.push(Collider::cuboid_yaw(
        centre,
        Vec3::new(0.4, 0.72, 0.74),
        -at,
    ));

    // A galvanised bucket where the dome used to drip, and a crate of rolled charts.
    let mut zinc = Batch::new();
    let bucket = Vec3::new(1.55, 0.0, -1.05);
    zinc.at(
        &kit::lathe(
            &[
                (0.0, 0.012),
                (0.105, 0.012),
                (0.11, 0.0),
                (0.145, 0.27),
                (0.15, 0.275),
                (0.14, 0.27),
                (0.107, 0.02),
                (0.0, 0.02),
            ],
            20,
        ),
        bucket,
        Quat::IDENTITY,
    );
    let handle: Vec<Vec3> = (0..=8)
        .map(|k| {
            let a = k as f32 / 8.0 * std::f32::consts::PI;
            bucket + Vec3::new(a.cos() * 0.147, 0.25 - a.sin() * 0.12, a.sin() * 0.11)
        })
        .collect();
    zinc.at(
        &kit::pipe(&handle, 0.004, 5, false),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    set.detail(
        zinc,
        set.mats
            .steel
            .with_color_hex(0x9aa3a6)
            .with_roughness(0.5)
            .with_double_sided(true),
        "bucket",
    );
    set.colliders.push(Collider::cylinder(bucket, 0.15, 0.28));

    let mut crate_ = Batch::new();
    let crate_at = wall_point(1.2, 4.45, 0.0);
    let yaw = Quat::from_rotation_y(-1.2 + 0.2);
    for (size, offset) in [
        (Vec3::new(0.5, 0.02, 0.36), Vec3::new(0.0, 0.03, 0.0)),
        (Vec3::new(0.5, 0.34, 0.02), Vec3::new(0.0, 0.2, 0.17)),
        (Vec3::new(0.5, 0.34, 0.02), Vec3::new(0.0, 0.2, -0.17)),
        (Vec3::new(0.02, 0.34, 0.36), Vec3::new(0.24, 0.2, 0.0)),
        (Vec3::new(0.02, 0.34, 0.36), Vec3::new(-0.24, 0.2, 0.0)),
        (Vec3::new(0.54, 0.05, 0.025), Vec3::new(0.0, 0.33, 0.185)),
        (Vec3::new(0.54, 0.05, 0.025), Vec3::new(0.0, 0.33, -0.185)),
    ] {
        crate_.cuboid(size, crate_at + yaw * offset, yaw);
    }
    set.solid(crate_, set.mats.wood.with_color_hex(0x9c8f7c), "crate");
    set.colliders.push(Collider::cuboid_yaw(
        crate_at + Vec3::Y * 0.2,
        Vec3::new(0.54, 0.4, 0.4),
        -1.2 + 0.2,
    ));
    let mut rolls = Batch::new();
    for (k, (dx, dz, lean)) in [(-0.12, 0.05, 0.2), (0.02, -0.06, -0.14), (0.14, 0.04, 0.1)]
        .into_iter()
        .enumerate()
    {
        let length = 0.7 + k as f32 * 0.08;
        let mut roll = cylinder_mesh(0.03, 0.03, length, 10, true);
        for v in &mut roll.vertices {
            v.uv = [0.73 + v.uv[1] * 0.19, 0.44 + v.uv[0] * 0.28];
        }
        let tilt = Quat::from_rotation_z(lean) * Quat::from_rotation_x(lean * 0.6);
        rolls.at(
            &roll,
            crate_at + yaw * Vec3::new(dx, 0.04, dz) + tilt * (Vec3::Y * length * 0.5),
            tilt,
        );
    }
    set.solid(rolls, set.mats.paper.with_double_sided(true), "crate-rolls");

    // Sheets the draught took off the desk.
    let mut sheets = Batch::new();
    let mut rng = Rng::new(404);
    let kinds = [sheet::LOG, sheet::LETTER, sheet::PLOT, sheet::BLANK];
    for (k, (x, z, scale)) in [
        (2.75, 2.05, 1.0),
        (2.6, 2.25, 1.0),
        (2.05, 2.9, 0.7),
        (3.2, 1.05, 1.0),
        (1.25, 2.3, 1.0),
        (0.35, 1.2, 0.85),
        (1.9, 3.6, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        sheets.at(
            &kit::curled(
                0.21 * scale,
                0.297,
                kinds[k % kinds.len()],
                rng.range(0.012, 0.05),
                rng.range(0.0, TAU),
            ),
            Vec3::new(x, 0.005 + k as f32 * 0.0004, z),
            Quat::from_rotation_y(rng.range(0.0, TAU)),
        );
    }
    sheets.at(
        &kit::curled(0.5, 0.33, sheet::DRAWING, 0.045, 2.4),
        Vec3::new(2.25, 0.0045, 1.5),
        Quat::from_rotation_y(0.7),
    );
    // Trodden and damp: darker than the ones on the desk.
    set.solid(
        sheets,
        set.mats
            .paper
            .with_color_hex(0xcfc7b6)
            .with_double_sided(true),
        "floor-papers",
    );
    Ok(())
}

/// Builds the props.
pub fn build(set: &mut Set<'_, '_>, scope: &Scope) -> BuildResult<()> {
    railing(set);
    services(set, scope);
    wayfinding(set)?;
    clutter(set)
}
