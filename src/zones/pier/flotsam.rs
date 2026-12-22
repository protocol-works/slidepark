//! What shows that the sea comes and goes: the wet it leaves on whatever stands in it, the lips of
//! plywood waves that broke off and ride on it, and two gulls that sit on it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{EDGE, FLOOR, JETTY, LANDINGS, STAIR, TOWER, ease};
use super::shell::Skins;
use super::state::{Pier, from_tower};
use super::tower::{STEPS, girth, tread};
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::sea::COMMON_WGSL;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The nodes.
#[derive(Clone, Debug)]
pub struct Flotsam {
    wet: NodeId,
    lips: [NodeId; 2],
    gulls: NodeId,
}

/// Where the broken lips float, how they are turned and how they lean: out of the way of the boat and
/// of the boards, and a few of them where one looks down from every landing.
const LIPS: [(f32, f32, f32, f32); 8] = [
    (3.2, 0.5, 0.35, -0.95),
    (6.6, 0.9, -0.5, -0.28),
    (2.9, -8.7, 2.75, -0.90),
    (5.9, -9.1, -2.3, -0.30),
    (-4.1, -1.2, 0.8, -0.50),
    (-4.7, -7.2, -0.7, -0.22),
    (-3.9, 4.0, 0.3, -0.35),
    (4.9, 3.1, -1.1, -1.05),
];
/// Where the gulls sit, and which way they look.
const GULLS: [(f32, f32, f32); 3] = [(2.5, -0.55, 0.9), (4.4, -7.7, -0.8), (-3.1, -4.9, -1.2)];

/// The wet and the line of foam on what stands in the water. Their skin lies a finger over it.
const WET_WGSL: &str = r#"
// custom: 0 level, how high it has been, time, how fast it rises; 1 moon and its light; 2 lamp and
// its light.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let level = model.custom[0].x;
    let t = model.custom[0].z;
    let n = normalize(in.world_normal);
    let look = normalize(p - scene.camera_pos.xyz);
    // Round whatever it is on.
    let round = p.x * 1.3 + p.z * 0.9 + n.x * 0.8 - n.z * 0.7;
    let up = p.y - level;

    // It dries from the top, in tongues, and runs down in threads.
    let tongue = noise2(vec2<f32>(round * 2.3, 1.0)) * 0.16 + noise2(vec2<f32>(round * 8.0, 4.0)) * 0.08;
    let thread = smoothstep(0.55, 0.8, noise2(vec2<f32>(round * 26.0, p.y * 0.7)));
    let left = model.custom[0].y - p.y - tongue - thread * 0.05;
    let wet = smoothstep(0.0, 0.05, left + 0.12 * smoothstep(0.12, 0.0, up));
    let r = reflect(look, n);
    let runs = 0.45 + 0.55 * noise2(vec2<f32>(round * 34.0, p.y * 1.6 + t * 0.25));
    let moon = normalize(model.custom[1].xyz - p);
    let lamp = normalize(model.custom[2].xyz - p);
    var shine = vec3<f32>(0.62, 0.70, 0.76) * pow(max(dot(r, moon), 0.0), 22.0) * min(model.custom[1].w * 0.6, 0.5);
    shine += vec3<f32>(0.80, 0.66, 0.44) * pow(max(dot(r, lamp), 0.0), 26.0) * model.custom[2].w * 0.20;
    let grazing = pow(1.0 - clamp(-dot(look, n), 0.0, 1.0), 4.0);
    shine = (shine + vec3<f32>(0.020, 0.024, 0.026) * (1.0 + 4.0 * grazing)) * runs;

    // Foam: a line that laps, broader while the sea is on its way.
    let stir = min(abs(model.custom[0].w) * 1.6, 1.0);
    let bits = noise2(vec2<f32>(round * 9.0 + t * 0.2, p.y * 16.0 - t * 0.5)) * 0.6 + noise2(vec2<f32>(round * 27.0, p.y * 38.0 + t * 0.3)) * 0.4;
    let laps = 0.020 + 0.030 * stir + 0.045 * noise2(vec2<f32>(round * 5.0, t * 0.5));
    let line = smoothstep(laps + 0.02, laps - 0.02, up) * smoothstep(-0.05, -0.02, up);
    let foam = line * smoothstep(0.34, 0.60, bits + 0.22 * smoothstep(laps, 0.0, up)) * 0.85;
    // What it left where it stood: a thread of dried foam along the top of the wet.
    let rim = smoothstep(0.035, 0.0, abs(left - 0.02)) * smoothstep(0.45, 0.7, bits) * 0.35;
    let lit = 0.16 + 0.44 * exp(-distance(p, model.custom[1].xyz) * 0.28) * min(model.custom[1].w * 1.8, 1.0) + 0.10 * model.custom[2].w;

    let dark = 0.58 * wet;
    let white = max(foam, rim * wet);
    // Under the water there is only the water to see.
    let alpha = max(dark, white) * smoothstep(-0.10, -0.01, up);
    let color = mix(vec3<f32>(0.004, 0.007, 0.008) + shine * wet, vec3<f32>(0.86, 0.92, 0.94) * lit, white);
    return vec4<f32>(color, alpha);
}
"#;

/// A post from `foot` up, with its skin a finger over it.
fn skin(parts: &mut Parts, foot: Vec3, high: f32, wide: (f32, f32)) {
    parts.turned(&[wide, (wide.1, high)], 10, foot, Quat::IDENTITY);
}

/// Builds all of it.
pub fn build(scene: &mut Scene, skins: &Skins) -> Flotsam {
    let mut wet = Parts::new();
    let high = LANDINGS[3] + 0.6;
    wet.sheet(48, 12, |u, k| {
        let y = 0.01 + high * k;
        let r = girth(y) + 0.010;
        let turn = u * TAU;
        (TOWER + v(turn.cos() * r, y, -turn.sin() * r), [u * 9.0, -y])
    });
    // The posts of the stairs.
    for flight in 0..3_usize {
        for step in 0..STEPS - 1 {
            let (at, way) = tread(flight, step);
            let out = Vec3::Y.cross(way) * -((STAIR.1 - STAIR.0) * 0.5 - 0.05);
            let climb = (flight as f32 * 7.0 + f32::from(step)) / 21.0;
            let r = 0.055 * (1.0 - climb) + 0.02 * climb + 0.006;
            skin(&mut wet, at + out - Vec3::Y * 0.12, 1.05, (r, r * 0.93));
        }
    }
    // The posts of the jetty.
    for side in [JETTY.0 + 0.02, JETTY.1 - 0.02] {
        let mut z = EDGE - 0.6;
        while z > JETTY.2 {
            skin(&mut wet, v(side, FLOOR, z), -FLOOR + 0.8, (0.093, 0.086));
            z -= 1.55;
        }
    }
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WET_WGSL}")).transparent();
    let wet = scene.add(
        Mesh::new(Geometry::custom(wet.mesh()), plain(0x0a0c0d, 0.2, 0.0))
            .with_shader(shader)
            .with_name("film-wet")
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );
    let mut float = |mesh: MeshData, skin: StandardMaterial, name: &str, count: usize| {
        let mut all = InstancedMesh::new(Geometry::custom(mesh), skin, count);
        all.name = name.into();
        all.cast_shadow = false;
        scene.add_instanced_mesh(all)
    };
    let (front, bones) = broken();
    let lips = [
        float(front, skins.waves, "film-lips", LIPS.len()),
        float(bones, skins.ply, "film-lips", LIPS.len()),
    ];
    let white = skins.ply.with_color_hex(0xf1efe8);
    let gulls = float(sitting(), white, "film-sitting", GULLS.len());
    Flotsam { wet, lips, gulls }
}

/// A length of a breaker that broke off: the panel with its sawn crest, painted on one side, and what
/// is bare of it. Upright it floats up to its origin, a hand under its middle.
fn broken() -> (MeshData, MeshData) {
    let thick = 0.012;
    // Two crests that lean the same way, and a foot that broke crookedly.
    let top = |u: f32| {
        let w = (u * 2.0 + 0.12).fract();
        0.20 + 0.30 * ease(0.0, 0.76, w).powf(1.4) * (1.0 - ease(0.84, 1.0, w))
    };
    let foot = |u: f32| -0.22 + 0.035 * (u * 15.0).sin() - 0.10 * u + 0.05 * (u * 3.1).fract();
    let at = |u: f32, k: f32| {
        let y = foot(u) + (top(u) - foot(u)) * k;
        // It was nailed to ribs, and is still a little bent.
        v((u - 0.5) * 1.5, y, 0.16 * (y + 0.2) * (y + 0.2))
    };
    let mut front = Parts::new();
    front.sheet(40, 6, |u, k| {
        let p = at(u, k);
        (p + Vec3::Z * thick, [u * 1.9, -p.y * 1.5 - 1.0])
    });
    let mut bones = Parts::new();
    bones.sheet(40, 6, |u, k| {
        let p = at(1.0 - u, k);
        (p - Vec3::Z * thick, [p.x, p.y])
    });
    // The sawn edge all round, which one sees white from far off.
    let rim = |parts: &mut Parts, line: &dyn Fn(f32) -> Vec3| {
        parts.sheet(40, 1, |a, b| {
            let p = line(a);
            (
                p + Vec3::Z * (thick * (1.0 - 2.0 * b)),
                [p.x + p.y, b * 0.03],
            )
        });
    };
    rim(&mut bones, &|a| at(a, 1.0));
    rim(&mut bones, &|a| at(1.0 - a, 0.0));
    rim(&mut bones, &|a| at(1.0, 1.0 - a));
    rim(&mut bones, &|a| at(0.0, a));
    for x in [-0.45_f32, 0.38] {
        bones.cuboid(
            v(0.045, 0.46, 0.035),
            v(x, -0.04, -0.03),
            Quat::from_rotation_x(0.12),
        );
    }
    bones.cuboid(v(1.2, 0.04, 0.03), v(0.05, -0.10, -0.05), Quat::IDENTITY);
    (front.mesh(), bones.mesh())
}

/// A gull of plywood that sits on the water: low and long, its wing tips crossed over its tail.
fn sitting() -> MeshData {
    let mut parts = Parts::new();
    parts
        .egg(
            v(0.066, 0.056, 0.185),
            v(0.0, 0.035, 0.0),
            Quat::from_rotation_x(0.10),
        )
        .cone(
            v(0.0, 0.055, -0.115),
            v(0.0, 0.135, -0.165),
            0.042,
            0.027,
            10,
        )
        .egg(
            v(0.031, 0.030, 0.046),
            v(0.0, 0.147, -0.178),
            Quat::from_rotation_x(-0.12),
        )
        .cone(
            v(0.0, 0.145, -0.215),
            v(0.0, 0.134, -0.283),
            0.0115,
            0.006,
            8,
        )
        .cone(
            v(0.0, 0.136, -0.278),
            v(0.0, 0.122, -0.292),
            0.0065,
            0.002,
            6,
        );
    for side in [-1.0_f32, 1.0] {
        // A folded wing: a long flat drop against the body, which ends over the tail.
        let lies = Quat::from_rotation_y(side * 0.13) * Quat::from_rotation_x(-0.05);
        parts.egg(v(0.024, 0.040, 0.20), v(side * 0.050, 0.058, 0.075), lies);
        parts.cone(
            v(side * 0.030, 0.066, 0.20),
            v(side * -0.012, 0.078, 0.335),
            0.022,
            0.003,
            8,
        );
    }
    parts.mesh()
}

impl Flotsam {
    /// Puts it where the sea has it. `moon` is where the moon shines and how much.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier, moon: (Vec3, f32), lamp: Vec3) {
        let film = pier.year == Year::Film;
        let real = film && pier.front() > 0.0;
        for node in [self.wet, self.lips[0], self.lips[1], self.gulls] {
            scene.set_visible(node, real);
        }
        if !real {
            return;
        }
        if let Some(shader) = scene.shader_mut(self.wet) {
            shader.uniforms[0] = [pier.tide.level, pier.wet, pier.time, pier.tide.speed];
            shader.uniforms[1] = [moon.0.x, moon.0.y, moon.0.z, moon.1];
            shader.uniforms[2] = [lamp.x, lamp.y, lamp.z, pier.light()];
        }
        let t = pier.time;
        // Each comes up behind the first wave and drifts about where it is.
        let afloat = |x: f32, z: f32, n: f32| {
            let far = from_tower(x, z);
            let up = ease(far + 0.6, far + 3.4, pier.front());
            let at = v(
                x + 0.22 * (t * 0.13 + n * 2.0).sin(),
                0.0,
                z + 0.26 * (t * 0.11 + n * 1.3).cos(),
            );
            at + Vec3::Y * (pier.tide.level + pier.heave(at.x, at.z) - 1.5 * (1.0 - up))
        };
        // They pitch with the slope of the swell under them.
        let slope = |at: Vec3| {
            let along = pier.heave(at.x, at.z - 0.35) - pier.heave(at.x, at.z + 0.35);
            let across = pier.heave(at.x + 0.35, at.z) - pier.heave(at.x - 0.35, at.z);
            Quat::from_rotation_x(along * 1.8) * Quat::from_rotation_z(across * 1.8)
        };
        let lip = |index: usize| {
            let (x, z, yaw, lean) = LIPS[index % LIPS.len()];
            let n = index as f32;
            let at = afloat(x, z, n);
            let yaw = yaw + 0.16 * (t * 0.17 + n).sin();
            let turn = slope(at)
                * Quat::from_rotation_y(yaw)
                * Quat::from_rotation_x(lean + 0.06 * (t * 0.9 + n * 1.7).sin());
            Mat4::from_rotation_translation(turn, at + Vec3::Y * 0.02)
        };
        for node in self.lips {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.update_matrices(|index, matrix| *matrix = lip(index));
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.gulls) {
            mesh.update_matrices(|index, matrix| {
                let (x, z, yaw) = GULLS[index % GULLS.len()];
                let n = index as f32 + 9.0;
                let at = afloat(x, z, n) - Vec3::Y * 0.01;
                let turn = slope(at) * Quat::from_rotation_y(yaw + 0.5 * (t * 0.19 + n).sin());
                *matrix = Mat4::from_scale_rotation_translation(Vec3::splat(1.5), turn, at);
            });
        }
    }
}
