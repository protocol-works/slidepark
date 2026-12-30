//! The then-and-now goggles as an object: a coin-operated seaside viewer from the park's last
//! good summer, cut off its chain. Cream plastic, a little television tube where the view should
//! be, two rubber eyecups, rabbit ears and a leather strap.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{Parts, plain};
use super::spec::{Found, Pose3};

/// Half the height of the housing: how far its middle is above what it stands on.
pub const REST: f32 = 0.056;

/// What a set shows that has lost its station: snow, a bar rolling up through it, and the glass
/// it is behind. `custom[0].x` switches it off, from `0.0` to `1.0`: the picture falls together to a line, and
/// the line to a point.
const SNOW_WGSL: &str = r#"
fn speck(p: vec2<f32>, t: f32) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, t) * vec3<f32>(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let frame = floor(t * 24.0);
    let line = floor(in.uv.y * 60.0);
    let tear = (speck(vec2<f32>(line, 3.0), frame) - 0.5) * 0.05;
    let cell = floor(vec2<f32>((in.uv.x + tear) * 150.0, in.uv.y * 60.0));
    let snow = speck(cell, frame);
    let bar = smoothstep(0.16, 0.0, abs(fract(in.uv.y + t * 0.23) - 0.5));
    let scan = 0.72 + 0.28 * sin(in.uv.y * 60.0 * 6.2831853);
    let edge = in.uv * (1.0 - in.uv);
    let round = smoothstep(0.0, 0.07, edge.x) * smoothstep(0.0, 0.09, edge.y);
    let off = model.custom[0].x;
    let high = mix(0.6, 0.006, smoothstep(0.0, 0.45, off));
    let wide = mix(0.6, 0.004, smoothstep(0.4, 0.9, off));
    let left = smoothstep(high * 1.25, high, abs(in.uv.y - 0.5)) * smoothstep(wide * 1.25, wide, abs(in.uv.x - 0.5));
    let on = left * (1.0 + 2.0 * smoothstep(0.1, 0.45, off)) * (1.0 - smoothstep(0.85, 1.0, off));
    let glow = (0.16 + 0.85 * snow * snow + 0.3 * bar) * scan * round * on;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let shine = pow(max(dot(reflect(-view, n), normalize(vec3<f32>(0.3, 0.9, 0.2))), 0.0), 40.0);
    let rim = 0.04 + 0.5 * pow(1.0 - max(dot(view, n), 0.0), 4.0);
    let color = vec3<f32>(0.55, 0.95, 0.78) * glow * 0.9 + vec3<f32>(1.0, 0.82, 0.55) * (shine * 0.6 + rim * 0.12);
    return vec4<f32>(color, 1.0);
}
"#;

/// The glass of a small tube: `size` across, bulging `bulge` towards `+Z`.
fn glass(size: Vec2, bulge: f32) -> MeshData {
    const N: u16 = 18;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (f32::from(i) / f32::from(N), f32::from(j) / f32::from(N));
            let (x, y) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            // A square drawn in towards a circle at its corners, as picture tubes were.
            let pull = |a: f32, b: f32| a * (1.0 - 0.14 * b * b);
            let (px, py) = (pull(x, y), pull(y, x));
            let z = bulge * (1.0 - x * x) * (1.0 - y * y);
            let slope = Vec3::new(
                2.0 * bulge * x * (1.0 - y * y) / (size.x * 0.5),
                2.0 * bulge * y * (1.0 - x * x) / (size.y * 0.5),
                1.0,
            );
            mesh.vertices.push(relic::core::Vertex::new(
                [px * size.x * 0.5, py * size.y * 0.5, z],
                slope.normalize().to_array(),
                [u, 1.0 - v],
            ));
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = j * (N + 1) + i;
            let (b, c, d) = (a + 1, a + N + 1, a + N + 2);
            mesh.indices.extend([a, b, c, c, b, d]);
        }
    }
    mesh
}

/// Adds the goggles standing at `pose`: their middle, with the tube looking along local `+Z`.
pub fn spawn(scene: &mut Scene, pose: Pose3) -> Found {
    let upright = Quat::IDENTITY;
    let to_back = Quat::from_rotation_x(-FRAC_PI_2);

    let mut shell = Parts::new();
    shell
        .block(Vec3::new(0.206, 0.108, 0.082), 0.02, Vec3::ZERO, upright)
        // A brow over the tube and a foot to stand on.
        .block(
            Vec3::new(0.212, 0.014, 0.05),
            0.0065,
            Vec3::new(0.0, 0.05, 0.026),
            upright,
        )
        .block(
            Vec3::new(0.17, 0.008, 0.07),
            0.0038,
            Vec3::new(0.0, -0.053, 0.0),
            upright,
        );

    let mut steel = Parts::new();
    // The surround of the tube: four bars with rounded edges, mitred by overlapping.
    for (size, at) in [
        (
            Vec3::new(0.168, 0.007, 0.012),
            Vec3::new(-0.008, 0.038, 0.042),
        ),
        (
            Vec3::new(0.168, 0.007, 0.012),
            Vec3::new(-0.008, -0.038, 0.042),
        ),
        (
            Vec3::new(0.007, 0.08, 0.012),
            Vec3::new(-0.0885, 0.0, 0.042),
        ),
        (Vec3::new(0.007, 0.08, 0.012), Vec3::new(0.0725, 0.0, 0.042)),
    ] {
        steel.block(size, 0.003, at, upright);
    }
    // Rabbit ears: a swivel, then three drawn lengths each, one of them knocked askew.
    for (lean, sweep) in [(0.52_f32, -0.1_f32), (-0.86, 0.22)] {
        let foot = Vec3::new(0.018 * lean.signum(), 0.057, -0.022);
        let along = Vec3::new(lean.sin(), lean.cos(), sweep).normalize();
        let mut from = foot;
        for (length, radius) in [(0.07, 0.0026), (0.06, 0.0019), (0.055, 0.0013)] {
            let to = from + along * length;
            steel.rod(from, to, radius, 10);
            from = to;
        }
        steel.egg(Vec3::splat(0.0032), from, upright);
        steel.egg(Vec3::new(0.0055, 0.0045, 0.0055), foot, upright);
    }
    // The coin slot on top, screws in the corners and what is left of the chain.
    steel.block(
        Vec3::new(0.034, 0.003, 0.016),
        0.0014,
        Vec3::new(-0.06, 0.0575, 0.024),
        upright,
    );
    for (x, y) in [
        (-0.094, 0.044),
        (0.094, 0.044),
        (-0.094, -0.044),
        (0.094, -0.044),
    ] {
        steel.turned(
            &[(0.0, 0.0), (0.0036, 0.0), (0.0032, 0.0012), (0.0, 0.0018)],
            12,
            Vec3::new(x, y, 0.0405),
            Quat::from_rotation_x(FRAC_PI_2),
        );
    }
    let mut link = Vec3::new(-0.108, -0.03, 0.0);
    for k in 0..7 {
        let drop = (link.y - 0.008).max(-REST + 0.004);
        let next = Vec3::new(
            link.x - 0.0105,
            drop,
            link.z + 0.004 * (k as f32 * 1.7).sin(),
        );
        let turn = if k % 2 == 0 { Vec3::Z } else { Vec3::Y };
        steel.ring((link + next) * 0.5, turn, 0.0062, 0.0014);
        link = next;
    }

    let mut dark = Parts::new();
    for side in [-1.0, 1.0] {
        dark.turned(
            &[
                (0.021, 0.0),
                (0.0235, 0.008),
                (0.0235, 0.014),
                (0.031, 0.034),
                (0.0325, 0.038),
                (0.0300, 0.038),
                (0.0215, 0.014),
                (0.0185, 0.004),
                (0.0, 0.004),
            ],
            28,
            Vec3::new(side * 0.034, 0.004, -0.039),
            to_back,
        );
    }
    // Louvres over the set, the slot itself, and two knobs beside the tube.
    for k in 0..5 {
        let x = 0.022 + k as f32 * 0.013;
        dark.block(
            Vec3::new(0.007, 0.002, 0.03),
            0.0009,
            Vec3::new(x, 0.0572, 0.012),
            upright,
        );
    }
    dark.block(
        Vec3::new(0.02, 0.002, 0.0028),
        0.0009,
        Vec3::new(-0.06, 0.0588, 0.024),
        upright,
    );
    for (y, r) in [(0.02, 0.0095), (-0.012, 0.0072)] {
        let at = Vec3::new(0.0875, y, 0.04);
        dark.turned(
            &[
                (0.0, 0.0),
                (r, 0.0),
                (r * 0.94, 0.009),
                (r * 0.8, 0.0105),
                (0.0, 0.0105),
            ],
            20,
            at,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        for k in 0..14 {
            let a = k as f32 / 14.0 * TAU;
            let out = Vec3::new(a.cos(), a.sin(), 0.0) * r;
            dark.rod(at + out, at + out * 0.95 + Vec3::Z * 0.009, 0.0011, 5);
        }
        steel.block(
            Vec3::new(0.0013, r * 0.9, 0.0008),
            0.0003,
            at + Vec3::new(0.0, r * 0.42, 0.0107),
            upright,
        );
    }

    let mut strap = Parts::new();
    // From ear to ear, fallen open on the desk behind the set.
    let loop_of = |k: f32| {
        let a = k * std::f32::consts::PI;
        let (x, z) = (
            0.104 * a.cos() * (1.0 + 0.25 * a.sin()),
            -0.004 - 0.15 * a.sin(),
        );
        let y = -0.008 - 0.036 * (a.sin() * 1.5).min(1.0);
        Vec3::new(x + 0.014 * (a * 2.0).sin(), y, z)
    };
    let band: Vec<Vec3> = (0..=44).map(|i| loop_of(i as f32 / 44.0)).collect();
    strap.strap(&band, Vec3::Y, 0.02, 0.0026);
    let buckle = loop_of(0.36);
    let way = (loop_of(0.38) - loop_of(0.34)).normalize();
    for s in [-1.0, 1.0] {
        steel.rod(
            buckle + way * (0.013 * s) - Vec3::Y * 0.014,
            buckle + way * (0.013 * s) + Vec3::Y * 0.014,
            0.0015,
            8,
        );
        steel.rod(
            buckle - way * 0.013 + Vec3::Y * (0.014 * s),
            buckle + way * 0.013 + Vec3::Y * (0.014 * s),
            0.0015,
            8,
        );
    }

    let mut badge = Parts::new();
    badge.block(
        Vec3::new(0.026, 0.007, 0.003),
        0.0013,
        Vec3::new(-0.074, -0.0465, 0.0415),
        upright,
    );

    let mut tube = Parts::new();
    tube.add(
        &glass(Vec2::new(0.156, 0.071), 0.011),
        Mat4::from_translation(Vec3::new(-0.008, 0.0, 0.0425)),
    );

    let parts = vec![
        shell.spawn(
            scene,
            plain(0xd8c9a2, 0.36, 0.0).with_clearcoat(0.35, 0.3),
            "goggles-shell",
            pose,
        ),
        steel.spawn(scene, plain(0xb9bab4, 0.32, 0.9), "goggles-steel", pose),
        dark.spawn(scene, plain(0x1c1a18, 0.62, 0.0), "goggles-rubber", pose),
        strap.spawn(scene, plain(0x5b3820, 0.7, 0.0), "goggles-strap", pose),
        badge.spawn(
            scene,
            plain(0xb3261e, 0.25, 0.0).with_clearcoat(0.8, 0.1),
            "goggles-badge",
            pose,
        ),
        scene.add(
            Mesh::from_shader(
                Geometry::custom(tube.mesh()),
                ShaderMaterial::from_fragment(SNOW_WGSL),
            )
            .with_name("goggles-tube")
            .with_position(pose.position)
            .with_rotation(pose.rotation),
        ),
    ];
    Found {
        parts,
        focus: pose.position + Vec3::Y * 0.02,
        radius: 0.2,
        objective: "",
        locked: "",
    }
}
