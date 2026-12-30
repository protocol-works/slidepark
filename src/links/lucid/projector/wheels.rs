//! The sprocket wheels that the ribbon runs over, eight metres high, and the reels of the projector.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::meshkit::Batch;
use super::strips::{PITCH, WIDE};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::sparks::quads;

/// Teeth round a wheel: four to a picture; and how far its rim is from its axle for that.
pub const TEETH: usize = 38;
pub const RIM: f32 = TEETH as f32 * PITCH / 4.0 / TAU;
/// How far the flanges stand up over the film.
pub const HIGH: f32 = 1.55;

/// The lamps round the wheels.
pub const LAMP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let round = abs(dot(normalize(in.world_normal), normalize(away)));
    // Those of a wheel that one rides through go by one after the other, and must not flicker.
    let calm = mix(0.18, 1.0, smoothstep(3.0, 8.0, length(away)));
    return vec4<f32>(mix(vec3<f32>(1.2, 0.50, 0.14), vec3<f32>(3.4, 2.4, 1.3), round * round) * calm, 1.0);
}
"#;

/// The light round each of them. A vertex is where a lamp is, and which corner of it.
pub const HALO_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let at = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    let away = at - scene.camera_pos.xyz;
    let right = normalize(cross(away, vec3<f32>(0.0, 1.0, 0.0)));
    let over = normalize(cross(right, away));
    return shown(at + (right * v.uv.x + over * v.uv.y) * 0.30 - normalize(away) * 0.09, over, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let calm = mix(0.25, 1.0, smoothstep(3.0, 8.0, distance(in.world_pos, scene.camera_pos.xyz)));
    return vec4<f32>(vec3<f32>(1.0, 0.56, 0.24) * exp(-r * r * 6.0) * smoothstep(1.0, 0.6, r) * 0.50 * calm, 1.0);
}
"#;

/// Where the lamps of a wheel are.
fn lamps() -> impl Iterator<Item = Vec3> {
    [-1.0_f32, 1.0].into_iter().flat_map(|side| {
        (0..TEETH).map(move |k| {
            let a = TAU * (k as f32 + 0.5) / TEETH as f32;
            Vec3::new(a.cos(), a.sin(), 0.0) * (RIM + HIGH + 0.05)
                + Vec3::Z * side * (WIDE * 0.5 + 0.34)
        })
    })
}

/// What [`HALO_WGSL`] draws.
pub fn halos() -> MeshData {
    let all: Vec<Vec3> = lamps().collect();
    quads(all.len(), |k, corner| {
        Vertex::new(all[k].to_array(), [0.0, 1.0, 0.0], corner)
    })
}

/// A wheel about `Z`: two rims with teeth, a drum between them, spokes with holes, and lamps round its flanges.
pub fn wheel() -> (Batch, Batch, Batch) {
    let (mut steel, mut brass, mut lamps) = (Batch::new(), Batch::new(), Batch::new());
    let ball: Vec<(f32, f32)> = (0..=6)
        .map(|k| (PI * k as f32 / 6.0).sin_cos())
        .map(|(r, y)| (0.072 * r, -0.072 * y))
        .collect();
    let mut lamp = Parts::new();
    lamp.turned(&ball, 10, Vec3::ZERO, Quat::IDENTITY);
    let lamp = lamp.mesh();
    let half = WIDE * 0.5 + 0.12;
    for side in [-1.0_f32, 1.0] {
        let mut rim = Parts::new();
        let z = side * WIDE * 0.452;
        rim.turned(
            &[
                (RIM - 0.42, -0.24),
                (RIM - 0.05, -0.24),
                (RIM - 0.015, -0.20),
                (RIM - 0.015, 0.20),
                (RIM - 0.05, 0.24),
                (RIM - 0.42, 0.24),
                (RIM - 0.42, -0.24),
            ],
            96,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        // Its own axis is Y.
        let turned = Mat4::from_rotation_translation(Quat::from_rotation_x(0.5 * PI), Vec3::Z * z);
        brass.append(&rim.mesh(), turned);
        for k in 0..TEETH {
            let a = TAU * k as f32 / TEETH as f32;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let turn = Quat::from_rotation_z(a);
            steel.cuboid(
                out * (RIM + 0.05) + Vec3::Z * z,
                Vec3::new(0.10, 0.075, 0.060),
                turn,
            );
            steel.cone(
                out * (RIM + 0.14) + Vec3::Z * z,
                out * (RIM + 0.34) + Vec3::Z * z,
                0.075,
                0.026,
                8,
            );
        }
        for k in 0..7 {
            let a = TAU * (k as f32 + 0.5) / 7.0;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            steel.cone(
                out * 0.55 + Vec3::Z * z,
                out * (RIM - 0.30) + Vec3::Z * z,
                0.26,
                0.14,
                14,
            );
        }
    }
    steel.rod(Vec3::Z * -(half + 0.5), Vec3::Z * (half + 0.5), 0.30, 28);
    for side in [-1.0_f32, 1.0] {
        let z = side * (half + 0.1);
        brass.cone(Vec3::Z * z, Vec3::Z * (z + side * 0.5), 0.72, 0.46, 36);
        brass.rod(Vec3::Z * (z - side * 0.5), Vec3::Z * z, 0.72, 36);
    }
    // The flanges that keep the film on it stand up at both sides of it: one rides between them.
    for side in [-1.0_f32, 1.0] {
        let z = side * (half + 0.22);
        let mut disc = Parts::new();
        for (a, b, thick) in [
            (RIM - 0.5, RIM + 0.12, 0.05),
            (RIM + HIGH - 0.26, RIM + HIGH, 0.08),
        ] {
            disc.turned(
                &[
                    (a, -thick),
                    (b, -thick),
                    (b, thick),
                    (a, thick),
                    (a, -thick),
                ],
                96,
                Vec3::ZERO,
                Quat::IDENTITY,
            );
        }
        let turned = Mat4::from_rotation_translation(Quat::from_rotation_x(0.5 * PI), Vec3::Z * z);
        brass.append(&disc.mesh(), turned);
        for k in 0..TEETH {
            let a = TAU * (k as f32 + 0.5) / TEETH as f32;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            steel.cone(
                out * (RIM + 0.10) + Vec3::Z * z,
                out * (RIM + HIGH - 0.24) + Vec3::Z * z,
                0.085,
                0.050,
                10,
            );
        }
    }
    for at in self::lamps() {
        lamps.append(&lamp, Mat4::from_translation(at));
    }
    // Rods from rim to rim.
    for k in 0..19 {
        let a = TAU * k as f32 / 19.0;
        let out = Vec3::new(a.cos(), a.sin(), 0.0) * (RIM - 0.22);
        steel.rod(
            out - Vec3::Z * WIDE * 0.45,
            out + Vec3::Z * WIDE * 0.45,
            0.045,
            8,
        );
    }
    (steel, brass, lamps)
}

/// A reel with film on it, about `Z`.
pub fn reel(radius: f32) -> (Batch, Batch) {
    let (mut steel, mut film) = (Batch::new(), Batch::new());
    let turned =
        |z: f32| Mat4::from_rotation_translation(Quat::from_rotation_x(0.5 * PI), Vec3::Z * z);
    // As thick as a hand is wide, with its edge rolled over a rod.
    let mut edge = vec![(radius - 0.42, -0.10)];
    edge.extend((0..=12).map(|k| {
        let (sin, cos) = (PI * (k as f32 / 12.0 * 1.5 - 0.75)).sin_cos();
        (radius + 0.14 * cos, 0.14 * sin)
    }));
    edge.extend([(radius - 0.42, 0.10), (radius - 0.42, -0.10)]);
    for z in [-0.64_f32, 0.64] {
        let mut rim = Parts::new();
        rim.turned(&edge, 72, Vec3::ZERO, Quat::IDENTITY);
        steel.append(&rim.mesh(), turned(z));
        for k in 0..5 {
            let a = TAU * k as f32 / 5.0;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            let turn = Quat::from_rotation_z(a);
            steel.cuboid(
                out * (radius * 0.52) + Vec3::Z * z,
                Vec3::new(radius * 0.46, radius * 0.11, 0.035),
                turn,
            );
        }
        steel.rod(
            Vec3::Z * (z - 0.10),
            Vec3::Z * (z + 0.10),
            radius * 0.24,
            36,
        );
    }
    let mut wound = Parts::new();
    wound.turned(
        &[
            (radius * 0.2, -0.52),
            (radius * 0.80, -0.52),
            (radius * 0.80, 0.52),
            (radius * 0.2, 0.52),
        ],
        72,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    film.append(&wound.mesh(), turned(0.0));
    (steel, film)
}
