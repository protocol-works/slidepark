//! The two ends of yellow tube: the one the player arrives by and the one that leaves, which is
//! dry until the pipes are made up.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, sheet, smooth};
use super::{BACK_X, FRONT_X, MOUTH, Set, TUBE, WALL_Z};
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Chute, Collider, Exit, Gate};

/// How far the tubes stand out of the wall, and how far they are modelled behind it.
pub const PROUD: f32 = 0.86;
const BEHIND: f32 = 2.5;
/// The worn yellow of every slide down here.
pub const YELLOW: u32 = 0xc9b04a;

/// Builds both and returns the way in, the way out and the exit.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<(Gate, Gate, Exit)> {
    let front = Vec3::new(FRONT_X, MOUTH, WALL_Z - PROUD);
    let back = Vec3::new(BACK_X, MOUTH, -WALL_Z + PROUD);
    for (lip, out) in [(front, Vec3::Z), (back, Vec3::NEG_Z)] {
        tube(set, lip, out);
    }
    steps(set, back);
    landing(set, front);
    film(set, back, "slide-water");
    film(set, front, "arrival-water");
    let far = |lip: Vec3, out: Vec3| lip + out * (PROUD + BEHIND);
    let way_in = Chute::new(vec![far(front, Vec3::Z), front]).with_turn(2.0);
    let way_out = Chute::new(vec![back, far(back, Vec3::NEG_Z)]).with_turn(-2.0);
    let exit = Exit::new(back + Vec3::NEG_Z * 0.1, Vec3::NEG_Z, 0.0);
    Ok((Gate::Chute(way_in), Gate::Chute(way_out), exit))
}

/// One tube from its open lip through the wall along `out`.
fn tube(set: &mut Set<'_, '_>, lip: Vec3, out: Vec3) {
    // Modelled along Y, with the room above.
    let turn = Quat::from_rotation_arc(Vec3::Y, -out);
    let long = PROUD + BEHIND;
    let (wall, flange) = (0.014, 0.085);
    let mut shell = Batch::new();
    let outside = kit::lathe(
        &[
            (TUBE + wall, -PROUD - 0.3),
            (TUBE + wall, -0.115),
            (TUBE + wall + 0.012, -0.095),
            (TUBE + wall + flange - 0.006, -0.090),
            (TUBE + wall + flange, -0.084),
            (TUBE + wall + flange, -0.072),
            (TUBE + wall + flange - 0.006, -0.066),
            (TUBE + wall + 0.010, -0.062),
            (TUBE + wall + 0.002, -0.052),
            (TUBE + wall, -0.008),
            (TUBE + wall * 0.5, 0.0),
            (TUBE, -0.008),
            (TUBE, -0.5),
        ],
        72,
    );
    shell.at(&outside, lip, turn);
    let yellow = set.mats.fibre.with_color_hex(YELLOW);
    set.detail(shell, yellow, "slide-shell");
    let mut bore = Batch::new();
    bore.at(
        &kit::lathe(&[(TUBE, -0.49), (TUBE, -long * 0.5), (TUBE, -long)], 72),
        lip,
        turn,
    );
    let bore = set.single(bore, yellow, "slide-bore", false);
    for node in bore {
        if let Some(m) = set.scene.material_mut(node) {
            *m = m.with_double_sided(true);
        }
    }

    let mut steel = Batch::new();
    let mut rubber = Batch::new();
    for k in 0..24 {
        let a = (k as f32 + 0.5) / 24.0 * TAU;
        let at = lip + turn * Vec3::new(a.cos() * (TUBE + 0.06), -0.066, a.sin() * (TUBE + 0.06));
        let up = -out;
        steel.rod(at - up * 0.045, at + up * 0.002, 0.016, 12);
        steel.rod(at, at + up * 0.012, 0.0125, 6);
        steel.rod(at + up * 0.01, at + up * 0.024, 0.007, 8);
    }
    // The joint between two lengths, inside, and the gasket in the wall.
    rubber.at(
        &kit::lathe(
            &[
                (TUBE, -PROUD - 0.315),
                (TUBE - 0.004, -PROUD - 0.308),
                (TUBE - 0.004, -PROUD - 0.292),
                (TUBE, -PROUD - 0.285),
            ],
            60,
        ),
        lip,
        turn,
    );
    rubber.at(
        &kit::lathe(
            &[
                (TUBE + 0.13, -PROUD + 0.058),
                (TUBE + 0.13, -PROUD + 0.074),
                (TUBE + 0.12, -PROUD + 0.082),
                (TUBE + 0.04, -PROUD + 0.086),
                (TUBE + wall, -PROUD + 0.10),
            ],
            60,
        ),
        lip,
        turn,
    );
    cradle(&mut steel, &mut rubber, lip - out * -0.34);
    set.trim(steel, set.mats.galv, "slide-steel");
    set.trim(rubber, set.stuff.matt(0x1c1d1e), "slide-rubber");

    // Nothing shines through from outside, and the bore ends in the dark.
    let dark = StandardMaterial::from_hex(0x050505)
        .with_roughness(1.0)
        .with_rim(0.0);
    let mut sleeve = Batch::new();
    sleeve.at(
        &kit::lathe(&[(TUBE + 0.10, -long), (TUBE + 0.10, -PROUD - 0.1)], 24),
        lip,
        turn,
    );
    set.trim(sleeve, dark, "slide-sleeve");
    let mut plug = Batch::new();
    plug.at(
        &kit::lathe(&[(TUBE + 0.1, -long), (0.0, -long)], 24),
        lip,
        turn,
    );
    // By itself, as the ride takes it away.
    set.single(plug, dark, "slide-plug", false);

    let z0 = lip.z.min(lip.z + out.z * 1.2);
    set.colliders.push(Collider::aabb(
        Vec3::new(lip.x - 0.96, 0.0, z0),
        Vec3::new(lip.x + 0.96, lip.y + 0.96, z0 + 1.2),
    ));
}

/// A saddle of steel tube that carries the overhang.
fn cradle(steel: &mut Batch, rubber: &mut Batch, at: Vec3) {
    let arc = |r: f32, a0: f32, a1: f32| -> Vec<Vec3> {
        (0..=14)
            .map(|k| {
                let a = a0 + (a1 - a0) * k as f32 / 14.0;
                at + Vec3::new(a.cos() * r, a.sin() * r, 0.0)
            })
            .collect()
    };
    let mut pipes = Parts::new();
    let r = TUBE + 0.052;
    pipes.bent(&arc(r, -PI * 0.93, -PI * 0.07), 0.024, 10);
    for side in [-1.0_f32, 1.0] {
        let top = at + Vec3::new(side * r * 0.965, -0.2, 0.0);
        let foot = Vec3::new(at.x + side * 1.0, 0.012, at.z);
        pipes.rod(top, foot, 0.024, 10);
        steel.block(
            Vec3::new(0.16, 0.012, 0.16),
            0.003,
            foot - Vec3::Y * 0.006,
            Quat::IDENTITY,
        );
        for (dx, dz) in [
            (-0.055, -0.055),
            (0.055, 0.055),
            (0.055, -0.055),
            (-0.055, 0.055),
        ] {
            let bolt = foot + Vec3::new(dx, 0.0, dz);
            steel.rod(bolt, bolt + Vec3::Y * 0.014, 0.011, 6);
        }
    }
    pipes.rod(
        Vec3::new(at.x - 0.97, 0.16, at.z),
        Vec3::new(at.x + 0.97, 0.16, at.z),
        0.017,
        8,
    );
    steel.parts(pipes);
    let mut pad = Parts::new();
    pad.strap(
        &arc(TUBE + 0.021, -PI * 0.9, -PI * 0.1),
        Vec3::Z,
        0.07,
        0.012,
    );
    rubber.parts(pad);
}

/// The middle of the step up to the lip that leaves, on the floor.
pub fn step() -> Vec3 {
    Vec3::new(BACK_X, 0.0, -WALL_Z + PROUD + 0.36)
}

/// A step of formwork timber up to the lip that leaves.
fn steps(set: &mut Set<'_, '_>, lip: Vec3) {
    let mut wood = Batch::new();
    let (x, z) = (lip.x, lip.z + 0.36);
    for k in 0..3 {
        let at = Vec3::new(x, 0.181, z - 0.195 + 0.195 * k as f32);
        wood.block(
            Vec3::new(1.36, 0.038, 0.188),
            0.004,
            at,
            Quat::from_rotation_y(0.004 * (k as f32 - 1.0)),
        );
    }
    let mut studs = Batch::new();
    for dx in [-0.62_f32, 0.0, 0.62] {
        studs.block(
            Vec3::new(0.045, 0.162, 0.56),
            0.003,
            Vec3::new(x + dx, 0.081, z),
            Quat::IDENTITY,
        );
    }
    set.detail(wood, set.mats.sawn, "slide-step");
    set.detail(studs, set.mats.timber, "slide-step");
    set.colliders.push(Collider::cuboid(
        Vec3::new(x, 0.1, z),
        Vec3::new(1.36, 0.2, 0.6),
    ));
}

/// What the riders land on: two foam mats on a sheet of polythene.
fn landing(set: &mut Set<'_, '_>, lip: Vec3) {
    let mut mats = Batch::new();
    for (dx, dz, yaw) in [(0.0_f32, -0.62_f32, 0.02_f32), (0.08, -1.66, -0.05)] {
        let size = Vec3::new(1.5, 0.06, 1.0);
        let at = Vec3::new(lip.x + dx, 0.034, lip.z + dz);
        mats.block(size, 0.018, at, Quat::from_rotation_y(yaw));
    }
    set.trim(mats, set.stuff.matt(0x2f5f86), "landing-mats");
    let mut seams = Batch::new();
    for (dx, dz, yaw) in [(0.0_f32, -0.62_f32, 0.02_f32), (0.08, -1.66, -0.05)] {
        let turn = Quat::from_rotation_y(yaw);
        let at = Vec3::new(lip.x + dx, 0.0645, lip.z + dz);
        for side in [-0.46_f32, 0.46] {
            seams.cuboid(
                Vec3::new(1.44, 0.002, 0.018),
                at + turn * Vec3::new(0.0, 0.0, side),
                turn,
            );
        }
    }
    set.trim(seams, set.stuff.matt(0x1d3f5c), "landing-seams");
}

/// Threads of white water that run along `v` and repeat in it; clear water between them is as
/// dense as `clear`. The edges along `u` thin out. `fine` counts up the threads.
pub fn foam(fine: f32, clear: f32) -> Texture2D {
    const WIDE: u32 = 64;
    const LONG: u32 = 128;
    let pixels = (0..WIDE * LONG).flat_map(|i| {
        let (u, v) = (
            (i % WIDE) as f32 / WIDE as f32,
            (i / WIDE) as f32 / LONG as f32 * TAU,
        );
        let wave = |across: f32, sway: f32, along: f32, from: f32| {
            0.5 + 0.5 * (u * across * fine + sway * (v * along + from + u * 5.0).sin()).sin()
        };
        let threads =
            0.75 * wave(39.0, 1.1, 1.0, 0.0).powi(4) + 0.55 * wave(71.0, 1.7, 2.0, 1.3).powi(5);
        let broken = 0.35 + 0.65 * (0.5 + 0.5 * (v * 3.0 + 4.0 * (u * 17.0 * fine).sin()).sin());
        let edge = smooth(0.0, 0.16, u.min(1.0 - u));
        let alpha = (clear + threads * broken).min(1.0) * edge;
        [236, 246, 244, (alpha * 255.0) as u8]
    });
    Texture2D::from_rgba8(WIDE, LONG, pixels.collect::<Vec<u8>>())
}

/// A skin of water along the bottom of the bore.
fn film(set: &mut Set<'_, '_>, lip: Vec3, name: &str) {
    let out = (lip.z.signum()) * Vec3::Z;
    let long = PROUD + BEHIND - 0.1;
    let point = |u: f32, v: f32| {
        let a = -FRAC_PI_2 + (u - 0.5) * 0.92;
        let edge = smooth(0.0, 0.12, u.min(1.0 - u));
        let r = TUBE - 0.003 - 0.014 * edge;
        (
            lip + Vec3::new(a.cos() * r, a.sin() * r, 0.0) + out * (0.02 + long * v),
            [u, v * long],
        )
    };
    let mut water = Batch::new();
    water.add(
        &super::shell::towards(sheet(18, 24, point), Vec3::Y),
        Mat4::IDENTITY,
    );
    let wave = set
        .scene
        .add_texture(Texture2D::normal_wave(128, 3.0, 0.25));
    let foam = set.scene.add_texture(foam(1.0, 0.24));
    let look = StandardMaterial::from_hex(0xd2e8e0)
        .with_roughness(0.06)
        .with_normal_map(wave)
        .with_albedo_map(foam)
        .with_uv_scale(1.0, 0.9)
        .with_rim(0.0)
        .transparent(0.75);
    let nodes = set.single(water, look, name, false);
    // Runs away from the hall at the exit and into it at the arrival.
    let way = if lip.z > 0.0 { 0.55 } else { -0.55 };
    set.animators
        .push(Box::new(move |scene: &mut Scene, time: f32| {
            for node in &nodes {
                if let Some(m) = scene.material_mut(*node) {
                    m.uv_offset = [0.0, (time * way).rem_euclid(1.0)];
                }
            }
        }));
}
