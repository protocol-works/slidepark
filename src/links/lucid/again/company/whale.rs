//! The whale over everybody's heads. First her shadow comes over the water, then she is there herself,
//! with the rose in the wet of her throat, and what drips from her makes rings on the river.

use relic::prelude::*;

use super::super::course::{Way, along};
use super::super::rose::HUES;
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, plain};
use crate::links::meshkit::{hash1, smooth};
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, Look, SKIN_WGSL, SPINE_WGSL, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};

/// The whale: metres ahead of the rider, over the water, and aside, by metres from the widest place.
const AHEAD: [(f32, f32); 4] = [(20.0, -150.0), (70.0, 0.0), (110.0, 95.0), (170.0, 130.0)];
const OVER: [(f32, f32); 4] = [(20.0, 40.0), (70.0, 23.0), (110.0, 30.0), (170.0, 120.0)];
const ASIDE: [(f32, f32); 3] = [(20.0, 30.0), (85.0, 5.0), (170.0, 210.0)];
/// Her shadow: metres ahead of the rider and aside, by the same. It is there before she is.
const SHADOW: [(f32, f32); 5] = [
    (-10.0, -95.0),
    (26.0, -22.0),
    (52.0, 24.0),
    (84.0, 66.0),
    (126.0, 170.0),
];
/// How many times as large as in the sea, where she is sixteen metres long.
const SIZE: f32 = 5.0;
/// How many drops there are, how long one takes from her belly to the water, and how long its ring lasts.
const DROPS: usize = 40;
const FALLS: f32 = 1.5;
const SPREADS: f32 = 2.1;

const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (84, 60),
        over: 0.36,
        fins: (40, 11),
    },
    held: [
        Held {
            up: -0.10,
            back: 0.35,
        },
        Held {
            up: -0.10,
            back: 0.35,
        },
    ],
    straps: &[],
    from_below: true,
    one_side: false,
};

const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return scene.time.x; }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(q, 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(d, 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return normalize((transpose(model.world) * vec4<f32>(d, 0.0)).xyz); }
fn looks() -> f32 { return 0.0; }
"#;

/// Her light. Uniforms: 0 = towards the rose, 1 = its light, 2 = the sky's, 3 = what comes up from the
/// river, and seconds.
const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let hide = hide_of(in, view);
    let n = hide.n;
    let sun = model.custom[0].xyz;
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0);
    let up = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    // The river throws the light of the rose up on her throat, in nets that run along her.
    let net = noise2(in.world_pos.xz * 0.35 + vec2<f32>(model.custom[3].w * 0.35, 0.0)) * noise2(in.world_pos.xz * 0.9 - vec2<f32>(0.0, model.custom[3].w * 0.5));
    let below = model.custom[3].rgb * (0.55 + 1.6 * smoothstep(0.18, 0.55, net)) * pow(1.0 - up, 1.3);
    var light = model.custom[2].rgb * up + below + model.custom[1].rgb * pow(clamp(dot(n, sun) * 0.62 + 0.38, 0.0, 1.0), 1.6);
    var color = hide.albedo * light;
    // Light comes through the thin of her fins.
    color += hide.albedo * model.custom[1].rgb * hide.thin * max(-dot(n, sun), 0.0) * 0.7;
    let glow = pow(max(dot(r, sun), 0.0), 9.0);
    color += (model.custom[1].rgb * glow * 0.55 + model.custom[2].rgb * 0.30 * (0.06 + edge)) * hide.wet;
    color += model.custom[1].rgb * edge * 0.22;
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let haze = mix(model.custom[1].rgb, model.custom[2].rgb, 0.35) * 0.55;
    return vec4<f32>(mix(color, haze, clamp((far - 60.0) / 420.0, 0.0, 0.85)), 1.0);
}
"#;

/// See the head of the file.
pub struct Whale {
    her: NodeId,
    drops: NodeId,
    rings: NodeId,
    /// Where each drop comes down, and in which round of it.
    falls: [(Vec3, i32); DROPS],
}

/// Where she is `on` metres after the widest place.
fn place(way: &Way, on: f32) -> Vec3 {
    // She keeps to a line of her own, not to every bend of the river.
    let (_, goes, right) = way.water(way.stops.wide + 60.0);
    let (at, ..) = way.water(way.stops.wide + on.max(0.0));
    at + goes * (along(&AHEAD, on) + on.min(0.0))
        + right * along(&ASIDE, on)
        + Vec3::Y * along(&OVER, on)
}

/// Her own space from that of the world.
fn swims(way: &Way, on: f32, time: f32) -> (Vec3, Quat) {
    let goes = (place(way, on + 2.0) - place(way, on - 2.0)).normalize_or(Vec3::Z);
    let flat = goes.with_y(0.0).normalize_or(Vec3::Z);
    let turn = Quat::from_rotation_y((-flat.x).atan2(-flat.z))
        * Quat::from_rotation_x(goes.y.asin() * 0.7 + 0.04 * (time * 0.5).sin())
        * Quat::from_rotation_z(0.10 * (time * 0.21).sin());
    (place(way, on), turn)
}

/// How far along the river her shadow is for a rider at `s`, while it falls on that.
pub fn shadow(way: &Way, s: f32) -> Option<f32> {
    let on = s - way.stops.wide;
    ((SHADOW[0].0..SHADOW[4].0).contains(&on)).then(|| s + along(&SHADOW, on))
}

impl Whale {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let mut map = |file: &str, kind| -> BuildResult<TextureId> {
            Ok(register(scene, &ctx.assets.texture(file, kind)?))
        };
        let hide = (
            map("links/first_whale_albedo.jpg", TexKind::Color)?,
            map("links/first_skin_height.jpg", TexKind::Data)?,
        );
        let stroke = skin::stroke();
        let module = [
            MODULE_WGSL,
            COMMON_WGSL,
            &stroke,
            PLACE_WGSL,
            SPINE_WGSL,
            SWIM_WGSL,
            SKIN_WGSL,
            LIT_WGSL,
        ];
        let look = Look {
            stroke: (0.62, 0.9),
            bend: 0.004,
            relief: 1.0,
            wet: 0.8,
            straps: &[],
        };
        let shader = dressed(ShaderMaterial::new(module.concat()), hide, look)
            .with_uniform_color_hex(1, HUES[2], 2.1)
            .with_uniform_color_hex(2, 0xb7a8c8, 0.75)
            .with_uniform_color_hex(3, HUES[1], 0.85);
        let still = |mesh: Mesh| {
            mesh.with_pickable(false)
                .with_frustum_culled(false)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
        };
        let her = scene.add(still(
            Mesh::from_shader(Geometry::custom(whale::eyeless(&MAKE).mesh()), shader)
                .with_name("again-whale")
                .with_scale(Vec3::splat(SIZE)),
        ));
        let water = plain(0xffd9b0, 0.06, 0.0).with_emissive(0.25);
        let mut drop = Parts::new();
        drop.egg(Vec3::new(0.030, 0.085, 0.030), Vec3::ZERO, Quat::IDENTITY);
        let mut ring = Parts::new();
        ring.ring(Vec3::ZERO, Vec3::Y, 1.0, 0.035);
        let mut many = |parts: Parts, name: &str| {
            scene.add_instanced_mesh(
                InstancedMesh::new(Geometry::custom(parts.mesh()), water, DROPS)
                    .with_name(name)
                    .with_pickable(false)
                    .with_cast_shadow(false)
                    .with_frustum_culled(false),
            )
        };
        let (drops, rings) = (many(drop, "again-drops"), many(ring, "again-rings"));
        Ok(Self {
            her,
            drops,
            rings,
            falls: [(Vec3::ZERO, i32::MIN); DROPS],
        })
    }

    /// Moves her on for a rider at `s`. `rose` is where the light comes from.
    pub fn show(&mut self, scene: &mut Scene, way: &Way, (s, time): (f32, f32), rose: Vec3) {
        let on = s - way.stops.wide;
        let there = (AHEAD[0].0..AHEAD[3].0).contains(&on);
        let (at, turn) = swims(way, on, time);
        if let Some(transform) = scene.transform_mut(self.her) {
            transform.visible = there;
            transform.position = at;
            transform.rotation = turn;
        }
        if let Some(shader) = scene.shader_mut(self.her) {
            let sun = (rose - at).normalize_or(Vec3::Z);
            shader.uniforms[0] = sun.extend(0.0).to_array();
            shader.uniforms[3][3] = time;
        }
        self.drip(scene, way, on, time);
    }

    /// What falls from her while she is overhead.
    fn drip(&mut self, scene: &mut Scene, way: &Way, on: f32, time: f32) {
        let round = FALLS + SPREADS;
        let drips = (48.0..100.0).contains(&on);
        for (k, (at, turn)) in self.falls.iter_mut().enumerate() {
            let since = time / round + hash1(k as u32, 91);
            let now = since.floor() as i32;
            if now != *turn {
                *turn = now;
                // On the water under her, wherever she is just now, but not on the rider.
                let n = (k as u32).wrapping_mul(7919) ^ now as u32;
                let ahead = 3.0 + 30.0 * hash1(n, 92);
                let s = way.stops.wide + on + ahead;
                let aside = (hash1(n, 93) * 2.0 - 1.0) * (way.half(s) - 0.4);
                *at = if drips {
                    way.afloat(s, 0.0, aside).0
                } else {
                    Vec3::NEG_Y * 500.0
                };
            }
        }
        let (falls, high) = (&self.falls, along(&OVER, on) - 5.0);
        let phase = |k: usize| (time / round + hash1(k as u32, 91)).fract() * round;
        if let Some(mesh) = scene.instanced_mesh_mut(self.drops) {
            mesh.refit_matrices(|k, matrix| {
                let t = phase(k) / FALLS;
                let at = falls[k].0 + Vec3::Y * (high * (1.0 - t * t));
                let size = if t < 1.0 { 1.0 } else { 1e-4 };
                *matrix =
                    Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, at);
            });
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.rings) {
            mesh.refit_matrices(|k, matrix| {
                // Each gets wider and flatter, until it is gone into the water.
                let t = ((phase(k) - FALLS) / SPREADS).clamp(0.0, 1.0);
                let wide = if t > 0.0 {
                    0.08 + 0.95 * t.sqrt()
                } else {
                    1e-4
                };
                let flat = (1.0 - smooth(0.2, 1.0, t)) * 0.7;
                let at = falls[k].0 + Vec3::Y * (0.012 - 0.05 * smooth(0.55, 1.0, t));
                let size = Vec3::new(wide, flat.max(1e-3), wide);
                *matrix = Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::course::way;
    use super::*;

    /// The whale is over the river and never in it, nor in the way of anybody.
    #[test]
    fn she_swims_over_them() {
        let way = way();
        let hull = crate::links::whale::shape::hull(&MAKE.weave, &[]);
        let low = (hull.vertices.iter()).fold(0.0_f32, |m, v| m.min(v.pos[1])) * SIZE;
        for (_, over) in OVER {
            assert!(over + low > 5.0, "{over} {low}");
        }
        assert!(way.when(way.stops.wide + 110.0) > way.when(way.stops.wide + 70.0) + 3.0);
    }

    /// One sees her shadow go by before one sees her.
    #[test]
    fn her_shadow_comes_first() {
        let by = |keys: &[(f32, f32)]| {
            (0..200)
                .find(|k| along(keys, *k as f32) > 0.0)
                .unwrap_or(200)
        };
        assert!(
            by(&SHADOW) + 25 < by(&AHEAD),
            "{} {}",
            by(&SHADOW),
            by(&AHEAD)
        );
    }
}
