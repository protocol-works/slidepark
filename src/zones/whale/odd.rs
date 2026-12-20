//! A pool that somebody built into the wall, the right way up for whoever walked up there. He has
//! left his boots and his chair beside it. Nothing here needs holding up.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, smooth};
use super::shell::towards;
use super::{Set, WALL_X};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things;

/// The water: from, to up the wall and from, to along it.
const POOL: [f32; 4] = [3.86, 6.06, 4.45, 6.75];
/// How deep it goes into the wall, and how far it stands proud of it.
const DEEP: f32 = 1.15;
const PROUD: f32 = 0.012;

/// Turns what stands on a floor so that it stands on the right-hand wall: `X` runs up it.
fn upright() -> Quat {
    Quat::from_rotation_z(FRAC_PI_2)
}

/// The point `up` the wall, `out` from it and at `z`.
pub fn on(up: f32, out: f32, z: f32) -> Vec3 {
    Vec3::new(WALL_X - out, up, z)
}

/// Builds it. Returns the ring and the chair.
pub fn build(set: &mut Set<'_, '_>) -> Vec<NodeId> {
    let [y0, y1, z0, z1] = POOL;
    let up = upright();
    // Stones round the edge, with a bullnose, and the tiled lip they sit on.
    let (mut stone, mut lip) = (Batch::new(), Batch::new());
    const WIDE: f32 = 0.20;
    let mut edge = |a: Vec2, b: Vec2, out: Vec2, count: usize| {
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let p = a.lerp(b, t) + out * (WIDE * 0.5 - 0.015);
            let long = (b - a).length() / count as f32 - 0.006;
            let size = if out.x == 0.0 {
                Vec3::new(long, 0.066, WIDE)
            } else {
                Vec3::new(WIDE, 0.066, long)
            };
            stone.block(size, 0.016, on(p.x, 0.034, p.y), up);
        }
        let middle = (a + b) * 0.5 + out * 0.02;
        let long = (b - a).length() + 0.06;
        let size = if out.x == 0.0 {
            Vec3::new(long, 0.040, 0.05)
        } else {
            Vec3::new(0.05, 0.040, long)
        };
        lip.cuboid(size, on(middle.x, 0.022, middle.y), up);
    };
    edge(
        Vec2::new(y0, z0 - WIDE),
        Vec2::new(y0, z1 + WIDE),
        Vec2::NEG_X,
        6,
    );
    edge(
        Vec2::new(y1, z0 - WIDE),
        Vec2::new(y1, z1 + WIDE),
        Vec2::X,
        6,
    );
    edge(Vec2::new(y0, z0), Vec2::new(y1, z0), Vec2::NEG_Y, 5);
    edge(Vec2::new(y0, z1), Vec2::new(y1, z1), Vec2::Y, 5);
    set.trim(
        stone,
        set.mats
            .formed
            .with_color_hex(0xf6f1e4)
            .with_uv_scale(1.6, 1.6),
        "pool-stones",
    );
    set.trim(lip, set.stuff.plastic(0x2f7f96), "pool-lip");

    let face = |u: f32, v: f32| (on(y0 + (y1 - y0) * v, PROUD, z0 + (z1 - z0) * u), [u, v]);
    let look = ShaderMaterial::from_fragment(POOL_WGSL)
        .with_uniform(0, POOL)
        .with_uniform(1, [WALL_X, DEEP, 0.0, 0.0]);
    let water = Geometry::custom(towards(kit::sheet(1, 1, face), Vec3::NEG_X));
    let water = set.scene.add(
        Mesh::from_shader(water, look)
            .with_name("pool-water")
            .with_cast_shadow(false),
    );
    set.probe_lit.push(water);
    let middle = on((y0 + y1) * 0.5, 0.75, (z0 + z1) * 0.5);
    set.baked
        .points
        .push(PointLight::new(middle, 0x6fd8dc, 3.2, 7.0));

    // The steps into it.
    let mut chrome = Parts::new();
    for x in [-0.25_f32, 0.25] {
        let x = (y0 + y1) * 0.5 - 0.35 + x;
        let mut path = vec![on(x, 0.05, z1 + 0.34), on(x, 0.46, z1 + 0.35)];
        path.extend((0..=6).map(|k| {
            let a = k as f32 / 6.0 * PI;
            on(x, 0.58 + 0.16 * a.sin(), z1 + 0.12 + 0.22 * a.cos())
        }));
        path.extend([on(x, 0.40, z1 - 0.11), on(x, PROUD, z1 - 0.12)]);
        chrome.bent(&path, 0.019, 14);
        chrome.turned(
            &[
                (0.0, 0.0),
                (0.045, 0.0),
                (0.043, 0.010),
                (0.024, 0.018),
                (0.0, 0.018),
            ],
            24,
            on(x, 0.066, z1 + 0.34),
            up,
        );
    }
    let mut steel = Batch::new();
    steel.parts(chrome);
    set.trim(steel, set.stuff.metal(0xdfe4e6, 0.14), "pool-steps");

    // A ring afloat on it, which goes nowhere slowly.
    let home = Pose3::new(on(y0 + 1.1, 0.03, z0 + 0.8), up);
    let ring = things::swim_ring(&mut set.scene, &set.stuff, 0xc9402f, home).parts;
    set.probe_lit.extend(&ring);
    kit::shadowless(&mut set.scene, &ring);
    let mut own = ring.clone();
    set.animators
        .push(Box::new(move |scene: &mut Scene, time: f32| {
            let at = on(
                y0 + 1.10 + 0.42 * (time * 0.071).sin(),
                0.034 + 0.008 * (time * 1.3).sin(),
                z0 + 0.98 + 0.34 * (time * 0.053 + 1.0).sin(),
            );
            let rock = Quat::from_rotation_x(0.030 * (time * 1.1).sin())
                * Quat::from_rotation_z(0.026 * (time * 0.9).cos());
            for node in &ring {
                if let Some(t) = scene.transform_mut(*node) {
                    t.position = at;
                    t.rotation = upright() * rock * Quat::from_rotation_y(time * 0.06);
                }
            }
        }));

    // What he left beside it.
    let chair = Pose3::new(on(4.55, 0.4, 7.40), up * Quat::from_rotation_y(PI + 0.25));
    let chair = things::chair(&mut set.scene, &set.stuff, 0xc8602e, chair).parts;
    set.probe_lit.extend(&chair);
    kit::shadowless(&mut set.scene, &chair);
    boots(set, up);
    own.extend(chair);
    own
}

/// A pair of rubber boots, neatly side by side.
fn boots(set: &mut Set<'_, '_>, up: Quat) {
    let (mut rubber, mut soles, mut inside) = (Batch::new(), Batch::new(), Batch::new());
    for (side, at, yaw) in [
        (-1.0_f32, on(5.36, 0.0, 7.40), FRAC_PI_2 + 0.05),
        (1.0, on(5.54, 0.0, 7.43), FRAC_PI_2 - 0.10),
    ] {
        let turn = up * Quat::from_rotation_y(yaw);
        // Rings along a path from the toe, round the ankle and up the leg.
        let skin = |grow: f32| {
            move |u: f32, v: f32| {
                let (sin, cos) = (u * TAU).sin_cos();
                let bend = smooth(0.28, 0.60, v);
                let angle = bend * FRAC_PI_2;
                let foot = Vec3::new(
                    0.0,
                    0.052 + 0.012 * smooth(0.0, 0.3, v),
                    0.185 - 0.60 * v.min(0.36),
                );
                let leg = Vec3::new(
                    0.0,
                    0.10 + (v - 0.5).max(0.0) * 0.52,
                    -0.035 - 0.012 * smooth(0.5, 0.8, v),
                );
                let middle = foot.lerp(leg, bend);
                let toe = smooth(-0.02, 0.16, v).powf(0.55);
                let wide = (0.049 + 0.006 * smooth(0.0, 0.2, v) - 0.004 * smooth(0.3, 0.5, v)
                    + 0.014 * smooth(0.55, 1.0, v))
                    * toe
                    - grow;
                let high = (0.046 + 0.012 * smooth(0.1, 0.35, v) + 0.012 * smooth(0.45, 1.0, v))
                    * toe
                    - grow;
                let across = Vec3::new(0.0, angle.cos(), angle.sin());
                let fold =
                    1.0 + 0.030 * ((v * 62.0).sin() * smooth(0.42, 0.5, v) * smooth(0.66, 0.56, v));
                (
                    at + turn
                        * (middle
                            + Vec3::X * (cos * wide * fold + side * 0.004)
                            + across * (sin * high * fold)),
                    [u * 0.3, v * 0.5],
                )
            }
        };
        rubber.add(&kit::sheet(26, 34, skin(0.0)), Mat4::IDENTITY);
        inside.add(&kit::sheet(20, 10, skin(0.004)), Mat4::IDENTITY);
        let sole: Vec<(f32, f32)> = (0..28)
            .map(|k| {
                let a = k as f32 / 28.0 * TAU;
                let z = a.sin() * 0.148;
                let wide = 0.041 + 0.010 * smooth(-0.02, 0.10, z)
                    - 0.006 * (-(z + 0.02).powi(2) * 400.0).exp();
                (a.cos().signum() * a.cos().abs().powf(0.6) * wide, z)
            })
            .collect();
        let flat = turn * Quat::from_rotation_x(FRAC_PI_2);
        soles.at(
            &kit::extrude(&sole, 0.026, false),
            at + turn * Vec3::new(0.0, 0.013, 0.040),
            flat,
        );
    }
    set.trim(
        rubber,
        set.stuff.plastic(0x3d4a27).with_double_sided(true),
        "boots",
    );
    set.trim(
        inside,
        set.stuff.matt(0x8f8a78).with_double_sided(true),
        "boots-inside",
    );
    set.trim(soles, set.stuff.matt(0x211f1b), "boots-soles");
}

const POOL_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
// The height of the water: a few slow trains of small waves.
fn swell(p: vec2<f32>, t: f32) -> f32 {
    return 0.5 * sin(p.x * 5.1 + p.y * 2.3 + t * 1.3) + 0.35 * sin(p.y * 7.3 - p.x * 3.1 - t * 1.7)
        + 0.22 * sin(p.x * 11.0 + p.y * 9.0 + t * 2.3) + 0.12 * sin(p.y * 19.0 - p.x * 14.0 + t * 3.1);
}
// The bright net the waves throw on the bottom.
fn net(p: vec2<f32>, t: f32) -> f32 {
    var q = p * 4.2;
    var sum = 0.0;
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        q += 0.55 * sin(q.yx * 1.35 + vec2<f32>(t * 0.63 + k * 2.1, -t * 0.51 + k));
        let w = abs(sin(q.x + k) * cos(q.y * 0.9 - k));
        sum += pow(1.0 - w, 7.0);
        q = vec2<f32>(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) * 1.28;
    }
    return sum * 0.5;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let box = model.custom[0];
    let wall = model.custom[1].x;
    let deep = model.custom[1].y;
    let e = 0.01;
    let h = swell(p.yz, t);
    let slope = vec2<f32>(swell(p.yz + vec2<f32>(e, 0.0), t) - h, swell(p.yz + vec2<f32>(0.0, e), t) - h) / e * 0.0075;
    let n = normalize(vec3<f32>(-1.0, -slope.x, -slope.y));
    let v = normalize(p - scene.camera_pos.xyz);
    let r = refract(v, n, 0.752);
    // The first side of the basin that the bent ray meets.
    let far = (wall + deep - p.x) / max(r.x, 0.01);
    let ty = select((box.x - p.y) / min(r.y, -1e-4), (box.y - p.y) / max(r.y, 1e-4), r.y > 0.0);
    let tz = select((box.z - p.z) / min(r.z, -1e-4), (box.w - p.z) / max(r.z, 1e-4), r.z > 0.0);
    let way = min(far, min(ty, tz));
    let q = p + r * way;
    var uv = q.yz;
    var normal = vec3<f32>(-1.0, 0.0, 0.0);
    if (ty < far && ty <= tz) {
        uv = vec2<f32>(q.x - wall, q.z);
        normal = vec3<f32>(0.0, -sign(r.y), 0.0);
    } else if (tz < far) {
        uv = vec2<f32>(q.x - wall, q.y);
        normal = vec3<f32>(0.0, 0.0, -sign(r.z));
    }
    // Tiles, ten to the metre, with their joints.
    let cell = uv * 10.0;
    let id = floor(cell);
    let f = abs(fract(cell) - 0.5);
    let soft = 0.02 + way * 0.006;
    let joint = smoothstep(0.455 - soft, 0.475 + soft, max(f.x, f.y));
    let shade = hash21(id + 3.0);
    var tile = mix(vec3<f32>(0.46, 0.66, 0.66), vec3<f32>(0.60, 0.76, 0.74), shade);
    if (shade > 0.965) { tile *= 0.72; }
    let floor_line = normal.x < -0.5 && abs(q.z - (box.z + box.w) * 0.5) < 0.15;
    let rim = normal.x > -0.5 && q.x < wall + 0.20;
    if (floor_line || rim) { tile = vec3<f32>(0.035, 0.13, 0.24) * (0.8 + 0.4 * shade); }
    tile = mix(tile, vec3<f32>(0.30, 0.33, 0.31), joint * 0.8);
    // A lamp under the water, at its lower end.
    let lamp = vec3<f32>(wall + 0.46, box.x, (box.z + box.w) * 0.5);
    let to = lamp - q;
    let gap = max(length(to), 0.1);
    let lit = max(dot(to / gap, normal), 0.0) / (0.35 + gap * gap);
    let sway = net(uv + normal.yz * 2.0, t);
    var light = vec3<f32>(0.95, 1.0, 0.86) * (lit * 1.05 + 0.16) + vec3<f32>(0.75, 1.0, 0.95) * sway * (0.10 + 0.30 * lit);
    var seen = tile * light;
    // Its glass.
    if (normal.y > 0.5) {
        let d = length(vec2<f32>(q.x - lamp.x, q.z - lamp.z));
        seen = mix(seen, vec3<f32>(3.0, 3.1, 2.6), smoothstep(0.115, 0.10, d));
        seen = mix(seen, vec3<f32>(0.30, 0.32, 0.32), smoothstep(0.145, 0.14, d) * smoothstep(0.10, 0.115, d));
    }
    seen *= exp(-way * vec3<f32>(0.62, 0.11, 0.09));
    seen += vec3<f32>(0.010, 0.075, 0.085) * (1.0 - exp(-way * 0.5));
    // What the surface mirrors: the dim hall, the cold panes overhead, the warm lamps below.
    let m = reflect(v, n);
    let sky = smoothstep(0.35, 0.75, m.y) * smoothstep(0.0, 0.3, -m.x);
    let warm = smoothstep(0.05, -0.25, m.y) * 0.10;
    let room = vec3<f32>(0.055, 0.045, 0.036) + sky * vec3<f32>(0.75, 1.0, 1.0) * 0.8 + warm * vec3<f32>(1.0, 0.6, 0.3);
    let mirror = 0.02 + 0.98 * pow(1.0 - clamp(-dot(v, n), 0.0, 1.0), 5.0);
    return vec4<f32>(mix(seen, room, mirror), 1.0);
}
"#;
