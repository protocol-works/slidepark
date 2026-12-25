//! The machine: the wheels where they are, and the projector as large as a house, with its gate and its lens.

use std::f32::consts::{PI, TAU};

use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_batch, hash1, smooth, tint};
use super::super::super::rail::Rail;
use super::super::film::{Film, PLACED_WGSL};
use super::super::kit::Metals;
use super::Way;
use super::house::House;
use super::strips::{PITCH, RUNS, UNDER};
use super::wheels::{HALO_WGSL, LAMP_WGSL, RIM, TEETH, halos, reel, wheel};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// Half of the hole in the front of the projector, and how far its middle is over the way's.
pub const HOLE: Vec2 = Vec2::new(2.3, 1.72);
pub const OVER: f32 = 0.45;
/// Half of its width, and where its floor and its roof are.
pub const WIDE: f32 = 7.6;
pub const LOW: f32 = -5.2;
pub const HIGH: f32 = 6.4;
/// How deep the front of it is with the gate, and where the house of the lamp behind that ends.
pub const DEEP: f32 = 4.4;
pub const HOUSE: f32 = 19.0;
/// How wide the lens is inside, where its glasses are behind the front, and where it ends, metres.
pub const LENS: f32 = 2.45;
pub const GLASSES: [f32; 3] = [20.4, 24.2, 28.8];
const ENDS: f32 = 29.6;

/// One of the glasses: whoever looks into it from this side sees what it throws, upside down. `uv` is from
/// -1 to 1. Texture 3 is that picture. Uniform 0 = (whether it is the last, how bright, how near the
/// rider is, how much of the light of the last has gone again).
const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let r = length(in.uv);
    // Bent more and more towards the rim, and each colour a little differently.
    let bent = in.uv * (0.62 + 0.30 * r * r);
    let lod = clamp(log2(max(max(fwidth(in.uv.x), fwidth(in.uv.y)) * 960.0, 1.0)), 0.0, 9.0);
    var c = vec3<f32>(0.0);
    c.r = textureSampleLevel(tex3, tex_sampler, 0.5 + bent * vec2<f32>(0.5, 0.62) * 1.03, lod).r;
    c.g = textureSampleLevel(tex3, tex_sampler, 0.5 + bent * vec2<f32>(0.5, 0.62), lod).g;
    c.b = textureSampleLevel(tex3, tex_sampler, 0.5 + bent * vec2<f32>(0.5, 0.62) * 0.96, lod).b;
    let rim = smoothstep(0.80, 0.99, r);
    let coat = mix(vec3<f32>(0.30, 0.16, 0.42), vec3<f32>(0.10, 0.36, 0.30), 0.5 + 0.5 * sin(in.uv.x * 2.4 + in.uv.y * 1.7));
    c = c * how.y + coat * (0.06 + 0.5 * rim);
    // The last does not clear: it fills with the light of the lamp, and that goes over into the white of the screen
    // when there is nothing but glass before one.
    let light = vec3<f32>(0.93, 0.82, 0.67) * (0.55 + 0.45 * exp(-r * r * 2.5));
    c = mix(c, light, how.x * how.z);
    let alpha = clamp(mix(0.88, mix(0.10, 0.95, how.x), how.z) + 0.5 * rim, 0.0, 0.95);
    return vec4<f32>(c, alpha * smoothstep(1.0, 0.985, r) * (1.0 - how.w));
}
"#;

/// The light that comes out of the slits of the lamp house: less of it towards their ends. `uv` = (along the slit, how
/// much of it there is).
const HOT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let ends = 0.35 + 0.65 * smoothstep(0.0, 0.22, in.uv.x) * smoothstep(1.0, 0.78, in.uv.x);
    let grain = 0.82 + 0.18 * noise2(in.world_pos.xy * 3.0 + in.world_pos.z * 2.0);
    return vec4<f32>(vec3<f32>(1.0, 0.66, 0.34) * in.uv.y * ends * grain * model.custom[0].x, 1.0);
}
"#;

/// What it throws on the plates under each slit, and into the dust before it. `uv` = (along the slit, away from
/// it).
const SPILL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let much = pow(1.0 - in.uv.y, 2.6) * smoothstep(0.0, 0.10, in.uv.x) * smoothstep(1.0, 0.90, in.uv.x);
    return vec4<f32>(vec3<f32>(1.0, 0.58, 0.24) * much * 0.42 * model.custom[0].x, 1.0);
}
"#;

/// The way through the gate. `uv` = (across, pictures along). Uniform 0 = (how bright, seconds).
const CHANNEL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    // The pictures go through it one after the other, and what one sees on its walls is their light.
    let y = in.uv.y - how.y;
    let cell = any_cell(hash21(vec2<f32>(floor(y), 17.0)));
    // Nothing in it may flicker: what is between two pictures is only a little darker, and the ribs run along
    // the way.
    let gap = 0.6 + 0.4 * smoothstep(0.0, 0.3, fract(y)) * smoothstep(1.0, 0.7, fract(y));
    let seen = picture(cell, vec2<f32>(in.uv.x, fract(y)), 5.0);
    let rib = 0.5 + 0.5 * cos(in.uv.x * 6.2831853 * 14.0);
    let brushed = 0.72 + 0.28 * noise2(vec2<f32>(in.uv.x * 160.0, in.uv.y * 3.0));
    let brass = vec3<f32>(0.95, 0.60, 0.27);
    let edge = smoothstep(0.5, 0.36, abs(in.uv.x - 0.5));
    let c = (seen * 1.35 * gap + brass * 0.16) * mix(vec3<f32>(1.0), brass, 0.72) * (0.30 + 0.75 * smoothstep(0.1, 1.0, rib)) * brushed * mix(0.45, 1.0, edge);
    return vec4<f32>(c * how.x, 1.0);
}
"#;

/// What of it moves.
pub struct Machine {
    /// Each wheel with where it touches the ribbon, in metres along the ride.
    wheels: Vec<(NodeId, f32, Quat)>,
    reels: Vec<(NodeId, Quat)>,
    glasses: Vec<(NodeId, f32)>,
    hot: Vec<NodeId>,
    house: House,
}

/// A turn that takes `Z` along `axle`, `Y` up and `X` ahead of whoever has the axle at their right.
fn facing(axle: Vec3, up: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(up.cross(axle), up, axle))
}

/// A slab from corner to corner in the coordinates of the projector, `X` to the right, `Y` up and `Z` on.
fn slab(batch: &mut Batch, from: Vec3, to: Vec3) {
    batch.cuboid((from + to) * 0.5, (to - from).abs() * 0.5, Quat::IDENTITY);
}

/// Clads what lies at `from`, as far as `long` and `wide` go from there, with plates of rolled steel: each is cut from
/// another part of it, so that nothing on them comes twice. They face the way that `long` cross `wide` does.
pub(super) fn plated(batch: &mut Batch, from: Vec3, long: Vec3, wide: Vec3, seed: u32) {
    const PLATE: f32 = 1.6;
    const GAP: f32 = 0.012;
    let many = |side: Vec3| (side.length() / PLATE).ceil().max(1.0) as u32;
    let (rows, columns) = (many(long), many(wide));
    let (row, column) = (long / rows as f32, wide / columns as f32);
    let size = Vec2::new(row.length(), column.length());
    for k in 0..rows * columns {
        let corner = from + row * (k / columns) as f32 + column * (k % columns) as f32;
        let cut = Vec2::new(hash1(k, seed), hash1(k, seed + 1));
        let turned = Vec2::from_angle(0.5 * PI * (hash1(k, seed + 2) * 4.0).floor());
        let mut plate = Parts::new();
        plate.sheet(1, 1, |u, v| {
            let at = Vec2::new(u, v) * (size - 2.0 * GAP) + GAP;
            let on = corner + row * (at.x / size.x) + column * (at.y / size.y);
            (on, (turned.rotate(at) + cut).to_array())
        });
        batch.append(&plate.mesh(), Mat4::IDENTITY);
    }
}

impl Machine {
    pub fn new(
        scene: &mut Scene,
        rail: &Rail,
        way: &Way,
        film: &Film,
        throws: TextureId,
        metals: &Metals,
    ) -> Self {
        let black = metals.iron.with_color_hex(0x39424a).with_metallic(0.35);
        // Its pictures are those of a handle, worn bright in the middle: on something as large as this
        // they are only stripes.
        let mut brass = metals.gilt.with_roughness(0.34);
        brass.albedo_map = None;
        brass.roughness_map = None;
        brass.color = tint(0xb98a48, 1.0);
        let mut wheels = Vec::new();
        let (steel, gilt, lamps) = wheel();
        let halo = Geometry::custom(halos());
        let glow = film.look(&[HALO_WGSL]).additive().with_depth_write(false);
        // Gold paint, which has the light of the film on it from every side.
        let gold = (metals.gilt.with_color_hex(0xffd48c))
            .with_metallic(0.55)
            .with_roughness(0.30);
        let lamps: Vec<Geometry> = (lamps.finish().into_iter()).map(Geometry::custom).collect();
        let burning = film.look(&[PLACED_WGSL, LAMP_WGSL]);
        let shapes = [(steel, metals.iron), (gilt, gold)].map(|(batch, look)| {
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
            let mesh = unseen(halo.clone(), glow.clone(), "film-lamp-halos")
                .with_position(at)
                .with_rotation(turn);
            wheels.push((scene.add(mesh), s, turn));
            for shape in &lamps {
                let mesh = unseen(shape.clone(), burning.clone(), "film-lamps")
                    .with_position(at)
                    .with_rotation(turn);
                wheels.push((scene.add(mesh), s, turn));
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
        let (mut body, mut gilt) = (Batch::new(), Batch::new());
        let (mut hot, mut spill) = (Parts::new(), Parts::new());
        let (wide, low, high, deep) = (WIDE, LOW, HIGH, DEEP);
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
        let over = Vec3::new(-HOLE.x - 1.13, HOLE.y + 0.68, -0.012);
        let (up_to, across) = (Vec3::Y * (high - over.y), Vec3::X * (-2.0 * over.x));
        plated(&mut body, over, up_to, across, 51);
        for side in [-1.0_f32, 1.0] {
            for (y0, y1) in [(-4.8, -2.5), (-2.2, 2.4), (2.7, 6.0)] {
                let (a, b) = (side * (HOLE.x + 1.15), side * (wide - 0.35));
                slab(&mut body, Vec3::new(a, y0, -0.09), Vec3::new(b, y1, 0.02));
                let corner = Vec3::new(a.min(b), y0, -0.10);
                let (long, wide) = (Vec3::Y * (y1 - y0), Vec3::X * (b - a).abs());
                plated(&mut body, corner, long, wide, 60 + (y1 * 9.0) as u32 % 7);
                // Small ones down its edges and along every seam between two plates.
                let rows = ((y1 - y0) / 1.6).ceil().max(1.0);
                let columns = ((b - a).abs() / 1.6).ceil().max(1.0);
                let mut small = |at: Vec2| {
                    let at = at.extend(-0.10);
                    gilt.rod(at, at - Vec3::Z * 0.03, 0.03, 8);
                };
                let high = ((y1 - y0 - 0.5) / 0.4).floor();
                for column in 0..=columns as u32 {
                    let x = a + (b - a) * column as f32 / columns;
                    let beside = 0.07 * (b - a).signum();
                    for off in [-beside, beside] {
                        let within = (x + off - a) * (x + off - b) < 0.0;
                        for k in (0..=high as u32).filter(|_| within) {
                            small(Vec2::new(x + off, y0 + 0.3 + 0.4 * k as f32));
                        }
                    }
                }
                let along = ((b - a).abs() / 0.4).floor();
                for row in 1..rows as u32 {
                    let y = y0 + (y1 - y0) * row as f32 / rows;
                    for k in 1..along as u32 {
                        let x = a + (b - a) * k as f32 / along;
                        small(Vec2::new(x, y - 0.07));
                        small(Vec2::new(x, y + 0.07));
                    }
                }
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
                    (place.transform_point3(at), [u, 0.85])
                });
                spill.sheet(1, 6, |u, v| {
                    let at = Vec3::new(a + (b - a) * u, y - 0.09 - 0.36 * v, -0.108);
                    (place.transform_point3(at), [u, v])
                });
                spill.sheet(1, 8, |u, v| {
                    let at = Vec3::new(a + (b - a) * u, y - 0.03 - 0.9 * v, -0.12 - 2.8 * v);
                    (place.transform_point3(at), [u, v])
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
            Vec3::new(wide + 0.35, high + 0.34, HOUSE + 0.3),
        );
        body.cone(
            Vec3::new(0.0, high, 9.0),
            Vec3::new(0.0, high + 3.6, 9.0),
            1.9,
            1.3,
            40,
        );
        gilt.rod(
            Vec3::new(0.0, high + 3.6, 9.0),
            Vec3::new(0.0, high + 4.0, 9.0),
            1.75,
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
        let ridges: Vec<(f32, f32)> = (0..=((ENDS - HOUSE) / 0.22) as u32)
            .flat_map(|k| {
                let z = HOUSE + 0.22 * k as f32;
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
        // Outside it is brass, in three lengths that slide into one another, with a milled ring round each.
        let mut outside = Parts::new();
        let shell: Vec<(f32, f32)> = [(2.95, 0.0), (2.82, 3.4), (2.70, 6.8)]
            .into_iter()
            .flat_map(|(r, z)| {
                let z = HOUSE + z;
                let end = (z + 3.4).min(ENDS + 0.2);
                [
                    (r, z),
                    (r, end - 0.9),
                    (r + 0.16, end - 0.85),
                    (r + 0.16, end - 0.15),
                    (r, end - 0.1),
                    (r, end),
                ]
            })
            .collect();
        outside.turned(&shell, 72, Vec3::ZERO, Quat::IDENTITY);
        gilt.append(&outside.mesh(), round);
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
                look.with_uv_scale(1.0, 1.0).with_double_sided(true),
                "projector",
                false,
            ) {
                if let Some(transform) = scene.transform_mut(node) {
                    transform.position = origin;
                    transform.rotation = turn;
                }
            }
        }
        let shine = film
            .look(&[PLACED_WGSL, HOT_WGSL])
            .with_double_sided(true)
            .with_uniform(0, [1.0, 0.0, 0.0, 0.0]);
        let run = film
            .look(&[PLACED_WGSL, CHANNEL_WGSL])
            .with_double_sided(true);
        let cast = film
            .look(&[PLACED_WGSL, SPILL_WGSL])
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let hot = vec![
            scene.add(unseen(
                Geometry::custom(spill.mesh()),
                cast,
                "projector-spill",
            )),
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
        let house = House::new(scene, film, metals, (origin, turn));

        // Two reels over it.
        let mut reels = Vec::new();
        let (steel, on_it) = reel(4.3);
        let wound = metals.iron.with_color_hex(0x1d1613).with_roughness(0.3);
        let shapes = [(steel, brass), (on_it, wound)].map(|(batch, look)| {
            let shapes: Vec<Geometry> =
                (batch.finish().into_iter()).map(Geometry::custom).collect();
            (shapes, look)
        });
        for side in [-1.0_f32, 1.0] {
            let at = place.transform_point3(Vec3::new(side * 5.0, high + 4.9, 2.6));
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
                let look = film
                    .look(&[PLACED_WGSL, GLASS_WGSL])
                    .transparent()
                    .with_depth_write(false)
                    .with_double_sided(true)
                    .with_texture(3, throws)
                    .with_uniform(0, [0.0, 0.75, 0.0, 0.0]);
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
            house,
        }
    }

    /// The rider is `s` metres along the ride, and `wound` metres of film have run; `lit` is how much brighter the
    /// lamp burns now.
    pub fn show(&self, scene: &mut Scene, (s, time, wound): (f32, f32, f32), lit: f32) {
        self.house.show(scene, time, wound, lit);
        for (node, touches, turn) in &self.wheels {
            // A tooth is in every hole where it touches, and goes with it.
            let along = (wound - touches).rem_euclid(PITCH * 0.25 * TEETH as f32);
            if let Some(transform) = scene.transform_mut(*node) {
                transform.rotation = *turn * Quat::from_rotation_z(0.5 * PI - along / RIM);
            }
        }
        for (k, (node, turn)) in self.reels.iter().enumerate() {
            if let Some(transform) = scene.transform_mut(*node) {
                let way = if k * 2 < self.reels.len() { 0.16 } else { 0.21 };
                transform.rotation = *turn * Quat::from_rotation_z(way * wound / RUNS);
            }
        }
        for (k, (node, at)) in self.glasses.iter().enumerate() {
            if let Some(shader) = scene.shader_mut(*node) {
                let last = f32::from(u8::from(k + 1 == self.glasses.len()));
                let near = smooth(4.5, 0.9 + 1.2 * last, at - s);
                // It bulges towards whoever comes.
                let gone = smooth(2.1, 0.6, at - s);
                shader.uniforms[0] = [last, 0.75 + 0.25 * lit, near, last * gone];
            }
        }
        for node in &self.hot {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [0.95 + 0.6 * lit, wound / PITCH, 0.0, 0.0];
            }
        }
    }
}
