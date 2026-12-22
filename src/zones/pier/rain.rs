//! The rain of the thunder sheet: threads of water, no two alike, and what they do where they hit
//! boards and plywood.

use relic::prelude::*;

use super::plan::{EDGE, FLOOR, HALL, JETTY, PIECE, ROWS};
use super::state::{Pier, Sea};
use crate::interact::kit::{Parts, plain};

/// Drops in the air at once, and places where some hit.
const DROPS: u16 = 1200;
const BURSTS: u16 = 220;
/// Where they fall from, and how far.
const HEIGHT: (f32, f32) = (8.4, 9.7);
/// How fast, in metres a second: slower than out of doors, for they do not come from far.
const SPEED: f32 = 10.5;
/// Seconds from one burst at a place to the next, and how long each is to be seen.
const AGAIN: (f32, f32) = (0.42, 0.24);

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn chance(n: f32, k: f32) -> f32 {
    ((n * k + 1.7).sin() * 4_375.5).rem_euclid(1.0)
}

/// Makes the drops and the bursts.
pub fn build(scene: &mut Scene) -> [NodeId; 2] {
    let mut one = Parts::new();
    one.cuboid(v(0.007, 0.5, 0.007), Vec3::ZERO, Quat::IDENTITY);
    let mut burst = Parts::new();
    // A crown: a ring that opens, and five drops that fly out of it.
    burst.ring(Vec3::Y * 0.004, Vec3::Y, 0.030, 0.0022);
    for k in 0..5_u8 {
        let turn = Quat::from_rotation_y(f32::from(k) * 1.257 + 0.2);
        burst.rod(
            turn * v(0.022, 0.01, 0.0),
            turn * v(0.040, 0.052, 0.0),
            0.0022,
            4,
        );
    }
    let mut add = |mesh: MeshData, opacity: f32, count: u16, name: &str| {
        let skin = plain(0xdfe8ee, 0.3, 0.0)
            .with_emissive(0.55)
            .with_opacity(opacity);
        let mut all = InstancedMesh::new(Geometry::custom(mesh), skin, usize::from(count));
        all.name = name.into();
        all.cast_shadow = false;
        scene.add_instanced_mesh(all)
    };
    [
        add(one.mesh(), 0.40, DROPS, "rain"),
        add(burst.mesh(), 0.38, BURSTS, "flat-rain-bursts"),
    ]
}

/// Drop `index` of the storm.
pub fn drop(index: usize, pier: &Pier) -> Mat4 {
    let n = index as f32;
    let (a, b) = ((n * 0.618_034).fract(), (n * 0.754_878).fract());
    let (c, d) = (chance(n, 12.99), chance(n, 78.23));
    if (n * 0.137).fract() >= pier.thunder.rain() {
        return Mat4::from_scale(Vec3::ZERO);
    }
    let speed = SPEED * (0.85 + 0.3 * c);
    let fall = (n * 0.37 + pier.time * speed / HEIGHT.1).fract();
    // It comes in at a slant, more of one in the wind of the drum, and never quite the same for two.
    let lean = 0.13 + 0.55 * pier.wind.blows + 0.05 * (d - 0.5);
    let down = HEIGHT.1 * fall;
    let at = v(
        (a - 0.5) * 2.0 * (HALL - 0.8) + lean * (down - 5.0),
        HEIGHT.0 - down,
        -12.5 + 25.6 * b,
    );
    // What falls right before one's eyes is only a bar across the picture.
    let near = (Vec2::new(at.x, at.z) - pier.led.0).length();
    let size =
        v(0.6 + 0.9 * d, 0.35 + 1.25 * c * c, 0.6 + 0.9 * d) * ((near - 0.7) / 1.4).clamp(0.0, 1.0);
    let size = if at.x.abs() > HALL - 0.6 {
        Vec3::ZERO
    } else {
        size
    };
    Mat4::from_scale_rotation_translation(size, Quat::from_rotation_z(lean.atan()), at)
}

/// The burst at place `index`: on the jetty, on the floor in front of the tank, on the plywood.
pub fn bursts(index: usize, pier: &Pier) -> Mat4 {
    let n = index as f32;
    let clock = pier.time / AGAIN.0 + chance(n, 3.77);
    let (turn, age) = (clock.floor(), clock.fract() * AGAIN.0 / AGAIN.1);
    if age >= 1.0 || chance(n, 9.31) >= pier.thunder.rain() {
        return Mat4::from_scale(Vec3::ZERO);
    }
    let seed = (n + 251.0 * (turn % 97.0)).rem_euclid(9_973.0);
    let (a, b) = (chance(seed, 12.99), chance(seed, 37.72));
    let at = match index % 4 {
        0 | 1 => v(
            JETTY.0 + (JETTY.1 - JETTY.0) * a,
            0.0,
            JETTY.2 + (EDGE - JETTY.2) * b,
        ),
        2 => v((a - 0.5) * 2.0 * (HALL - 1.0), 0.0, EDGE + 0.05 + 1.3 * b),
        _ if pier.sea == Sea::Painted => {
            // The lip of a breaker.
            let (z, from, to) = ROWS[(seed as usize) % ROWS.len()];
            let piece =
                ((to - from) / PIECE * a).floor() + 0.38 + 0.5 * f32::from(u8::from(b > 0.5));
            v(from + piece * PIECE, FLOOR + 1.46, z + 0.04)
        }
        _ => return Mat4::from_scale(Vec3::ZERO),
    };
    let wide = 0.35 + 0.65 * age;
    let high = 0.9 * (age * std::f32::consts::PI).sin();
    Mat4::from_scale_rotation_translation(
        v(wide, high.max(0.02), wide),
        Quat::from_rotation_y(a * std::f32::consts::TAU),
        at + Vec3::Y * 0.004,
    )
}
