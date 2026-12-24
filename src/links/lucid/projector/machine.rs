//! The machine: the sprocket wheels that the ribbon runs over, and the projector as large as a house, with
//! its gate and its lens.

use std::f32::consts::{PI, TAU};

use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_batch};
use super::super::super::rail::Rail;
use super::super::film::{PLACED_WGSL, module};
use super::super::kit::Metals;
use super::Way;
use super::strips::{PITCH, RUNS, UNDER, WIDE};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// Teeth round a wheel: four to a picture; and how far its rim is from its axle for that.
const TEETH: usize = 38;
pub const RIM: f32 = TEETH as f32 * PITCH / 4.0 / TAU;
/// How far the flanges stand up over the film.
pub const HIGH: f32 = 1.55;
/// Half of the hole in the front of the projector, and how far its middle is over the way's.
pub const HOLE: Vec2 = Vec2::new(2.3, 1.72);
pub const OVER: f32 = 0.45;
/// How wide the lens is inside, and where its glasses are behind the front, metres.
pub const LENS: f32 = 2.45;
pub const GLASSES: [f32; 3] = [5.6, 8.6, 12.4];

/// One of the glasses: whoever looks into it from this side sees what it throws, upside down. `uv` is from
/// -1 to 1. Uniform 0 = (which picture, how bright, how near the rider is, seconds).
const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let r = length(in.uv);
    // Bent more and more towards the rim, and each colour a little differently.
    let bent = in.uv * (0.62 + 0.30 * r * r);
    var c = vec3<f32>(0.0);
    c.r = picture(how.x, 0.5 + bent * vec2<f32>(0.5, 0.62) * 1.03, 1.0).r;
    c.g = picture(how.x, 0.5 + bent * vec2<f32>(0.5, 0.62), 1.0).g;
    c.b = picture(how.x, 0.5 + bent * vec2<f32>(0.5, 0.62) * 0.96, 1.0).b;
    let rim = smoothstep(0.80, 0.99, r);
    let coat = mix(vec3<f32>(0.30, 0.16, 0.42), vec3<f32>(0.10, 0.36, 0.30), 0.5 + 0.5 * sin(in.uv.x * 2.4 + in.uv.y * 1.7));
    c = c * how.y + coat * (0.06 + 0.5 * rim);
    let alpha = clamp(mix(0.88, 0.10, how.z) + 0.5 * rim, 0.0, 0.95);
    return vec4<f32>(c, alpha * smoothstep(1.0, 0.985, r));
}
"#;

/// The light that comes round the edges of the gate, and out of the slits of the lamp house. `uv.y` = how
/// much of it there is.
const HOT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let grain = 0.82 + 0.18 * noise2(in.world_pos.xy * 3.0 + in.world_pos.z * 2.0);
    return vec4<f32>(vec3<f32>(1.0, 0.66, 0.34) * in.uv.y * grain * model.custom[0].x, 1.0);
}
"#;

/// The way through the gate. `uv` = (across, pictures along). Uniform 0 = (how bright, seconds).
const CHANNEL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    // The pictures go through it one after the other, and what one sees on its walls is their light.
    let y = in.uv.y - how.y * 0.55;
    let cell = floor(hash21(vec2<f32>(floor(y), 17.0)) * 25.99);
    let gap = smoothstep(0.0, 0.14, fract(y)) * smoothstep(1.0, 0.86, fract(y));
    let seen = picture(cell, vec2<f32>(in.uv.x, fract(y)), 4.0);
    let rib = 0.5 + 0.5 * cos(in.uv.y * 6.2831853 * 14.0);
    let brushed = 0.72 + 0.28 * noise2(vec2<f32>(in.uv.x * 160.0, in.uv.y * 3.0));
    let brass = vec3<f32>(0.95, 0.60, 0.27);
    let edge = smoothstep(0.5, 0.36, abs(in.uv.x - 0.5));
    let c = (seen * 1.35 * gap + brass * 0.16) * mix(vec3<f32>(1.0), brass, 0.45) * mix(0.22, 1.0, pow(rib, 1.6)) * brushed * mix(0.45, 1.0, edge);
    return vec4<f32>(c * how.x, 1.0);
}
"#;

/// What of it moves.
pub struct Machine {
    /// Each wheel with where it touches the ribbon, in metres along the ride.
    wheels: Vec<(NodeId, f32, Quat)>,
    reels: Vec<(NodeId, Quat)>,
    glasses: Vec<(NodeId, f32)>,
    hot: [NodeId; 2],
}

/// A turn that takes `Z` along `axle`, `Y` up and `X` ahead of whoever has the axle at their right.
fn facing(axle: Vec3, up: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(up.cross(axle), up, axle))
}

/// A wheel about `Z`: two rims with teeth, a drum between them, spokes with holes.
fn wheel() -> (Batch, Batch) {
    let (mut steel, mut brass) = (Batch::new(), Batch::new());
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
    (steel, brass)
}

/// A reel with film on it, about `Z`.
fn reel(radius: f32) -> (Batch, Batch) {
    let (mut steel, mut film) = (Batch::new(), Batch::new());
    let turned =
        |z: f32| Mat4::from_rotation_translation(Quat::from_rotation_x(0.5 * PI), Vec3::Z * z);
    for z in [-0.62_f32, 0.62] {
        let mut rim = Parts::new();
        rim.turned(
            &[
                (radius - 0.42, -0.04),
                (radius, -0.04),
                (radius + 0.03, 0.0),
                (radius, 0.04),
                (radius - 0.42, 0.04),
                (radius - 0.42, -0.04),
            ],
            72,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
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

/// A slab from corner to corner in the coordinates of the projector, `X` to the right, `Y` up and `Z` on.
fn slab(batch: &mut Batch, from: Vec3, to: Vec3) {
    batch.cuboid((from + to) * 0.5, (to - from).abs() * 0.5, Quat::IDENTITY);
}

impl Machine {
    pub fn new(
        scene: &mut Scene,
        rail: &Rail,
        way: &Way,
        sheet: TextureId,
        metals: &Metals,
    ) -> Self {
        let black = metals.iron.with_color_hex(0x39424a).with_metallic(0.35);
        let brass = metals.gilt.with_roughness(0.34);
        let mut wheels = Vec::new();
        let (steel, gilt) = wheel();
        let shapes = [(steel, metals.iron), (gilt, brass)].map(|(batch, look)| {
            let shapes: Vec<Geometry> =
                (batch.finish().into_iter()).map(Geometry::custom).collect();
            (shapes, look)
        });
        // Under the ribbon where it goes over a crest, and some that only turn.
        let on_the_way = way.crests.map(|s| {
            let (_, right, _) = rail.level_frame(s);
            let at = rail.position(s) - Vec3::Y * (UNDER + RIM + 0.01);
            (at, facing(right, Vec3::Y), s)
        });
        for (at, turn, s) in on_the_way.into_iter().chain(way.idle.iter().copied()) {
            for (shapes, look) in &shapes {
                for shape in shapes {
                    let mesh = Mesh::new(shape.clone(), *look)
                        .with_name("film-wheel")
                        .with_position(at)
                        .with_rotation(turn)
                        .with_cast_shadow(false);
                    wheels.push((scene.add(mesh), s, turn));
                }
            }
        }

        // The projector, with its front where the gate is.
        let on = rail.tangent(way.gate + 6.0);
        let right = on.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = right.cross(on);
        // A right-handed turn has the other side for its X: what is built below is the same on both.
        let turn = Quat::from_mat3(&Mat3::from_cols(-right, up, on));
        let origin = rail.position(way.gate) + up * OVER;
        let place = Mat4::from_rotation_translation(turn, origin);
        let (mut body, mut gilt, mut hot) = (Batch::new(), Batch::new(), Parts::new());
        let (wide, low, high) = (7.6, -5.2, 6.4);
        let deep = 4.4;
        for side in [-1.0_f32, 1.0] {
            slab(
                &mut body,
                Vec3::new(side * HOLE.x, low, 0.0),
                Vec3::new(side * wide, high, deep),
            );
        }
        slab(
            &mut body,
            Vec3::new(-HOLE.x, HOLE.y, 0.0),
            Vec3::new(HOLE.x, high, deep),
        );
        slab(
            &mut body,
            Vec3::new(-HOLE.x, low, 0.0),
            Vec3::new(HOLE.x, -HOLE.y, deep),
        );
        // Plates on it, and rivets round them.
        for side in [-1.0_f32, 1.0] {
            for (y0, y1) in [(-4.8, -2.5), (-2.2, 2.4), (2.7, 6.0)] {
                let (a, b) = (side * (HOLE.x + 1.15), side * (wide - 0.35));
                slab(&mut body, Vec3::new(a, y0, -0.10), Vec3::new(b, y1, 0.02));
                let many = 9;
                for k in 0..=many {
                    let x = a + (b - a) * k as f32 / many as f32;
                    for y in [y0 + 0.14, y1 - 0.14] {
                        gilt.rod(Vec3::new(x, y, -0.10), Vec3::new(x, y, -0.15), 0.05, 10);
                    }
                }
            }
            // Slits of the lamp house, with the light behind them.
            for k in 0..7 {
                let y = -1.5 + 0.55 * k as f32;
                let (a, b) = (side * (HOLE.x + 1.65), side * (wide - 0.95));
                body.cuboid(
                    Vec3::new(0.5 * (a + b), y + 0.13, -0.22),
                    Vec3::new(0.5 * (b - a).abs() + 0.08, 0.02, 0.15),
                    Quat::from_rotation_x(0.55),
                );
                hot.sheet(1, 1, |u, v| {
                    let at = Vec3::new(a + (b - a) * u, y - 0.09 + 0.13 * v, -0.115);
                    (place.transform_point3(at), [u, 0.55])
                });
            }
            // Pillars at its corners.
            let x = side * (wide + 0.05);
            gilt.rod(
                Vec3::new(x, low, 0.1),
                Vec3::new(x, high + 0.4, 0.1),
                0.24,
                24,
            );
        }
        // The gate: three steps of brass round the hole, and the light on the innermost.
        for (step, reach) in [(0.0, 0.0), (0.16, 0.20), (0.32, 0.42)] {
            let (x, y) = (HOLE.x + reach, HOLE.y + reach);
            let (z0, z1) = (-0.46 + step, 0.1);
            let t = 0.24;
            for side in [-1.0_f32, 1.0] {
                slab(
                    &mut gilt,
                    Vec3::new(side * x, -y - t, z0),
                    Vec3::new(side * (x + t), y + t, z1),
                );
                slab(
                    &mut gilt,
                    Vec3::new(-x, side * y, z0),
                    Vec3::new(x, side * (y + t), z1),
                );
            }
        }
        // The way through it: ribbed brass, over which the light of the film runs.
        let mut channel = Parts::new();
        for side in [-1.0_f32, 1.0] {
            for flat in [false, true] {
                channel.sheet(4, 12, |u, v| {
                    let (a, z) = (2.0 * u - 1.0, -0.4 + (deep + 0.4) * v);
                    let at = if flat {
                        Vec3::new(HOLE.x * a, side * (HOLE.y - 0.012), z)
                    } else {
                        Vec3::new(side * (HOLE.x - 0.012), HOLE.y * a, z)
                    };
                    (place.transform_point3(at), [u, z / PITCH])
                });
            }
        }
        // Its roof, the chimney of the lamp, and a sill to stand on.
        slab(
            &mut gilt,
            Vec3::new(-wide - 0.35, high, -0.3),
            Vec3::new(wide + 0.35, high + 0.34, deep),
        );
        body.cone(
            Vec3::new(0.0, high, 2.2),
            Vec3::new(0.0, high + 2.6, 2.2),
            1.5,
            1.1,
            40,
        );
        gilt.rod(
            Vec3::new(0.0, high + 2.6, 2.2),
            Vec3::new(0.0, high + 2.9, 2.2),
            1.45,
            40,
        );
        for side in [-1.0_f32, 1.0] {
            slab(
                &mut gilt,
                Vec3::new(side * (HOLE.x + 0.75), -HOLE.y - 0.16, -1.25),
                Vec3::new(side * (HOLE.x + 2.6), -HOLE.y - 0.08, -0.1),
            );
        }
        // The barrel of the lens, ridged inside so that nothing is thrown back.
        let ridges: Vec<(f32, f32)> = (0..=44)
            .flat_map(|k| {
                let z = deep + 0.22 * k as f32;
                [
                    (LENS, z),
                    (LENS + 0.11, z + 0.05),
                    (LENS + 0.11, z + 0.17),
                    (LENS, z + 0.22),
                ]
            })
            .collect();
        let mut barrel = Parts::new();
        barrel.turned(&ridges, 72, Vec3::ZERO, Quat::IDENTITY);
        let round = Mat4::from_quat(Quat::from_rotation_x(0.5 * PI));
        body.append(&barrel.mesh(), round);
        for z in GLASSES {
            let mut ring = Parts::new();
            ring.turned(
                &[
                    (LENS + 0.05, z - 0.16),
                    (LENS - 0.13, z - 0.10),
                    (LENS - 0.13, z + 0.10),
                    (LENS + 0.05, z + 0.16),
                ],
                72,
                Vec3::ZERO,
                Quat::IDENTITY,
            );
            gilt.append(&ring.mesh(), round);
        }
        for (batch, look) in [(body, black), (gilt, brass)] {
            for node in add_batch(
                scene,
                batch,
                look.with_uv_scale(0.4, 0.4).with_double_sided(true),
                "projector",
                false,
            ) {
                if let Some(transform) = scene.transform_mut(node) {
                    transform.position = origin;
                    transform.rotation = turn;
                }
            }
        }
        let shine = ShaderMaterial::new(module(&[PLACED_WGSL, HOT_WGSL]))
            .with_double_sided(true)
            .with_uniform(0, [1.0, 0.0, 0.0, 0.0]);
        let run = ShaderMaterial::new(module(&[PLACED_WGSL, CHANNEL_WGSL]))
            .with_double_sided(true)
            .with_texture(0, sheet);
        let hot = [
            scene.add(unseen(
                Geometry::custom(hot.mesh()),
                shine,
                "projector-light",
            )),
            scene.add(unseen(
                Geometry::custom(channel.mesh()),
                run,
                "projector-channel",
            )),
        ];

        // Two reels over it.
        let mut reels = Vec::new();
        let (steel, film) = reel(4.3);
        let wound = metals.iron.with_color_hex(0x1d1613).with_roughness(0.3);
        let shapes = [(steel, brass), (film, wound)].map(|(batch, look)| {
            let shapes: Vec<Geometry> =
                (batch.finish().into_iter()).map(Geometry::custom).collect();
            (shapes, look)
        });
        for side in [-1.0_f32, 1.0] {
            let at = place.transform_point3(Vec3::new(side * 5.0, high + 4.9, 0.6));
            for (shapes, look) in &shapes {
                for shape in shapes {
                    let mesh = Mesh::new(shape.clone(), look.with_double_sided(true))
                        .with_name("projector-reel")
                        .with_position(at)
                        .with_rotation(turn)
                        .with_cast_shadow(false);
                    reels.push((scene.add(mesh), turn));
                }
            }
        }

        let glasses = GLASSES
            .into_iter()
            .map(|z| {
                let mut disc = Parts::new();
                disc.sheet(48, 6, |u, v| {
                    let (s, c) = (u * TAU).sin_cos();
                    let r = LENS * (1.0 - v);
                    let bulge = -0.45 * (1.0 - (1.0 - v).powi(2));
                    // Seen from the front the right is at the other side.
                    (
                        Vec3::new(c * r, s * r, bulge),
                        [-c * (1.0 - v), s * (1.0 - v)],
                    )
                });
                let look = ShaderMaterial::new(module(&[PLACED_WGSL, GLASS_WGSL]))
                    .transparent()
                    .with_depth_write(false)
                    .with_double_sided(true)
                    .with_texture(0, sheet)
                    .with_uniform(0, [super::SCREEN, 0.75, 0.0, 0.0]);
                let mesh = unseen(Geometry::custom(disc.mesh()), look, "lens")
                    .with_position(origin + on * z)
                    .with_rotation(turn);
                (scene.add(mesh), way.gate + z)
            })
            .collect();
        Self {
            wheels,
            reels,
            glasses,
            hot,
        }
    }

    /// The rider is `s` metres along the ride; `lit` is how much brighter the lamp burns now.
    pub fn show(&self, scene: &mut Scene, (s, time): (f32, f32), lit: f32) {
        for (node, touches, turn) in &self.wheels {
            // A tooth is in every hole where it touches, and goes with it.
            let along = (time * RUNS - touches).rem_euclid(PITCH * 0.25 * TEETH as f32);
            if let Some(transform) = scene.transform_mut(*node) {
                transform.rotation = *turn * Quat::from_rotation_z(0.5 * PI - along / RIM);
            }
        }
        for (k, (node, turn)) in self.reels.iter().enumerate() {
            if let Some(transform) = scene.transform_mut(*node) {
                let way = if k * 2 < self.reels.len() { 0.16 } else { 0.21 };
                transform.rotation = *turn * Quat::from_rotation_z(way * time);
            }
        }
        for (node, at) in &self.glasses {
            if let Some(shader) = scene.shader_mut(*node) {
                let near = super::super::super::meshkit::smooth(4.5, 0.9, at - s);
                shader.uniforms[0] = [super::SCREEN, 0.75 + 0.25 * lit, near, time];
            }
        }
        for node in self.hot {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [0.95 + 0.6 * lit, time, 0.0, 0.0];
            }
        }
    }
}
