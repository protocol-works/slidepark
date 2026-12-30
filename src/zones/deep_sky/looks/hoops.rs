//! Hoops to leap through from cloud to cloud, as at a circus: iron, with bulbs all the way round, each
//! on a pole that goes down through the great cloud to the bed of the sea. The bulbs swell with light
//! for whoever comes through.

use std::f32::consts::{PI, TAU};

use relic::core::sphere_mesh;
use relic::prelude::*;

use super::super::plan::{self, BED, HOOP as WIDE};
use super::super::state::Sky;
use super::bed::sand;
use super::sparks::{self, Spark};
use super::unseen;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// How many bulbs a hoop has.
const BULBS: u32 = 26;
/// How thick the poles are.
pub const POLE: f32 = 0.062;
/// Seconds in which the bulbs swell and calm down.
const SWELLS: f32 = 0.7;

/// Milk glass with a filament behind it. Uniform 0 = (how bright, nothing, how far
/// round a swell of light has come, how much it lights).
const BULB_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let round = abs(dot(normalize(in.world_normal), away / max(far, 0.01)));
    let how = model.custom[0];
    // Two swells run up either side of it, no faster than somebody walks.
    let runs = 0.5 + 0.5 * cos((in.uv.x * 2.0 - how.z) * 6.2831853);
    // The glass glows amber, and what burns in it is far brighter than its edge.
    let c = vec3<f32>(1.0, 0.56, 0.20) * (0.45 + 0.95 * round) + vec3<f32>(1.0, 0.86, 0.62) * pow(round, 7.0) * 5.4;
    return vec4<f32>(c * (how.x + how.w * runs) * exp(-far * 0.010), 1.0);
}
"#;

/// Where the poles stand.
pub fn feet() -> [Vec3; 5] {
    plan::hoops().map(|(at, _)| at)
}

struct Hoop {
    at: Vec3,
    bulbs: NodeId,
    halo: NodeId,
    swell: f32,
}

pub struct Hoops {
    all: Vec<Hoop>,
    then: f32,
}

impl Hoops {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let iron = (ctx.assets.material(scene, "links", "tram_paint", 0.8)?)
            .with_color_hex(0x181e26)
            .with_normal_scale(0.14)
            .with_rim(0.0);
        // The poles have stood in the sea, or will.
        let grey = (ctx.assets.material(scene, "links", "rust_steel", 1.3)?)
            .with_color_hex(0xb4c0c2)
            .with_metallic(0.0)
            .with_rim(0.0);
        let mut frames = Parts::new();
        // What is too thin for a shadow that anybody would see.
        let mut thin = Parts::new();
        let mut poles = Parts::new();
        let mut all = Vec::new();
        for (at, way) in plan::hoops() {
            let side = way.cross(Vec3::Y);
            let on = |a: f32, r: f32| at + (side * a.sin() + Vec3::Y * a.cos()) * r;
            // Two rings with struts between them, a channel for the bulbs.
            for (r, tube) in [(WIDE, 0.026), (WIDE + 0.17, 0.034)] {
                let round: Vec<Vec3> = (0..=64).map(|k| on(k as f32 / 64.0 * TAU, r)).collect();
                frames.bent(&round, tube, 6);
            }
            for k in 0..BULBS * 2 {
                let a = k as f32 / (BULBS * 2) as f32 * TAU;
                let back = way * if k % 2 == 0 { 0.05 } else { -0.05 };
                // Every other one stops short of a pair of bulbs, and holds it.
                if k % 2 == 0 {
                    thin.rod(on(a, WIDE) + back, on(a, WIDE + 0.17) - back, 0.010, 4);
                } else {
                    thin.rod(on(a, WIDE + 0.135), on(a, WIDE + 0.17), 0.024, 6);
                }
            }
            // The pole, with a collar and two scrolls that hold the hoop.
            let foot = on(PI, WIDE + 0.17);
            poles.rod(foot.with_y(BED - 1.5), foot, POLE, 14);
            // It stands in a block of concrete, half in the sand.
            poles.turned(
                &[
                    (0.0, -0.9),
                    (0.44, -0.9),
                    (0.42, 0.16),
                    (0.36, 0.24),
                    (0.10, 0.30),
                    (0.0, 0.30),
                ],
                18,
                foot.with_y(sand(foot.x, foot.z)),
                Quat::IDENTITY,
            );
            frames.turned(
                &[
                    (0.0, -0.42),
                    (0.085, -0.42),
                    (0.105, -0.36),
                    (0.075, -0.28),
                    (0.075, -0.06),
                    (0.12, 0.0),
                    (0.0, 0.03),
                ],
                16,
                foot,
                Quat::IDENTITY,
            );
            for turn in [-1.0_f32, 1.0] {
                let scroll: Vec<Vec3> = (0..=11)
                    .map(|i| {
                        let k = i as f32 / 11.0;
                        let a = -0.4 + k * k * 7.2;
                        let r = 0.36 * (1.0 - 0.78 * k);
                        let middle = foot + side * (turn * 0.40) - Vec3::Y * 0.30;
                        middle + side * (-turn * a.cos() * r) + Vec3::Y * (a.sin() * r)
                    })
                    .collect();
                frames.bent(&scroll, 0.017, 5);
            }
            let mut glass = Parts::new();
            let mut bulb = sphere_mesh(1.0, 5, 10);
            let mut halos = Vec::new();
            for k in 0..BULBS {
                let turn = (k as f32 + 0.5) / BULBS as f32;
                let a = turn * TAU;
                // One on either side of the channel.
                for face in [-1.0, 1.0] {
                    let foot = on(a, WIDE + 0.085);
                    thin.rod(foot, foot + way * (face * 0.034), 0.022, 5);
                    for v in &mut bulb.vertices {
                        v.uv[0] = turn;
                    }
                    let place = Mat4::from_scale_rotation_translation(
                        Vec3::new(0.040, 0.050, 0.040),
                        Quat::from_rotation_arc(Vec3::Y, way * face),
                        foot + way * (face * 0.078),
                    );
                    glass.add(&bulb, place);
                }
                halos.push(Spark {
                    at: on(a, WIDE + 0.085),
                    size: 0.42,
                    warm: 1.0,
                });
            }
            let halo = unseen(
                Geometry::custom(sparks::mesh(&halos)),
                sparks::lit(0.25, 0.0, 0.0),
                "hoop-halos",
            );
            let look = ShaderMaterial::from_fragment(BULB_WGSL).with_double_sided(true);
            let bulbs = unseen(Geometry::custom(glass.mesh()), look, "hoop-bulbs");
            all.push(Hoop {
                at,
                bulbs: scene.add(bulbs.with_frustum_culled(true)),
                halo: scene.add(halo),
                swell: 0.0,
            });
        }
        let thin = Mesh::new(Geometry::custom(thin.mesh()), iron).with_name("hoop-struts");
        scene.add(thin.with_cast_shadow(false));
        let frames = Mesh::new(Geometry::custom(frames.mesh()), iron).with_name("hoops");
        scene.add(frames);
        scene.add(Mesh::new(Geometry::custom(poles.mesh()), grey).with_name("hoop-poles"));
        Ok(Self { all, then: 0.0 })
    }

    /// `woken` is how far the night has woken with the whale.
    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky, woken: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        for hoop in &mut self.all {
            let near = sky.eye.distance(hoop.at) < WIDE + 0.6;
            let to = f32::from(u8::from(near));
            hoop.swell += (to - hoop.swell) * (1.0 - (-dt / SWELLS).exp());
            if let Some(shader) = scene.shader_mut(hoop.bulbs) {
                let turn = time / 5.0 % 1.0;
                let own = 0.42 + 0.60 * woken;
                shader.uniforms[0] = [own + 0.8 * hoop.swell, 0.0, turn, own + 0.7 * hoop.swell];
            }
            if let Some(shader) = scene.shader_mut(hoop.halo) {
                shader.uniforms[0][0] = 0.17 + 0.32 * woken + 0.45 * hoop.swell;
            }
        }
    }
}
