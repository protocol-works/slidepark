//! The river within reach of the rider. Its waves go past there so fast that the sun in each of them would
//! flicker: a thin skin over the water shows what they mirror on average, by the same light, and less and less
//! of it further off, where the river has its own path of the sun. It is gone before the river is.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::Way;
use super::river::sections;
use super::sky::BONE;
use crate::links::meshkit::smooth;
use crate::zones::deep_sky::looks::unseen;

/// From how far before the end of the river to how far before it there is less and less of it, in metres.
const GOES: (f32, f32) = (64.0, 38.0);
/// How far over the water it lies.
const OVER: f32 = 0.015;
/// The brightest that the picture of the evening knows.
pub const BRIGHTEST: f32 = 6.0;

/// Uniforms: 0 = the colour of deep water, and how much of the light a level surface mirrors; 1 = towards the
/// sun, and how bright the mirrored sky is; 2 = the light of the sun, and how pale the evening is by now. Picture
/// 0 = the evening all round, as the root of its light.
const CALM_WGSL: &str = r#"
fn evening(dir: vec3<f32>, lod: f32) -> vec3<f32> {
    let at = vec2<f32>(atan2(dir.z, dir.x) / 6.2831853 + 0.5, acos(clamp(dir.y, -1.0, 1.0)) / 3.1415927);
    let root = textureSampleLevel(tex0, tex_sampler, at, lod).rgb;
    return root * root * BRIGHTEST;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let near = smoothstep(5.8, 2.5, far) * in.uv.y;
    if (near < 0.004) { discard; }
    let view = away / max(far, 0.01);
    let sun = model.custom[1].xyz;
    // A slow swell is left of the waves.
    let p = in.world_pos.xz;
    let t = scene.time.x;
    let swell = 0.035 * vec2<f32>(sin(dot(p, vec2<f32>(1.7, 2.3)) - t * 2.1), sin(dot(p, vec2<f32>(-2.6, 1.2)) - t * 1.7));
    let n = normalize(normalize(in.world_normal) + vec3<f32>(swell.x, 0.0, swell.y));
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let level = model.custom[0].w;
    let mirrors = level + (1.0 - level) * pow(1.0 - ndv, 5.0);
    var to = reflect(-view, n);
    to = normalize(vec3<f32>(to.x, max(to.y, 0.02), to.z));
    // It loses its colours with the sky.
    let sky = mix(evening(to, 3.0), AIR, model.custom[2].w) * model.custom[1].w;
    // The sun in all the waves together: as in something rough.
    let half_way = normalize(sun + view);
    let ndh = clamp(dot(n, half_way), 0.0, 1.0);
    let wide = 0.32;
    let d = ndh * ndh * (wide * wide - 1.0) + 1.0;
    let lobe = wide * wide / (3.1415927 * d * d);
    let shines = level + (1.0 - level) * pow(1.0 - clamp(dot(half_way, view), 0.0, 1.0), 5.0);
    let all = model.custom[2].rgb * lobe * shines * 0.25 / max(ndv, 0.1);
    // No brighter than water is that has the sun in it here and there.
    let glitter = all / (1.0 + 0.9 * max(all.r, max(all.g, all.b)));
    let body = model.custom[0].rgb * (model.custom[2].rgb * max(sun.y, 0.0) + evening(vec3<f32>(0.0, 1.0, 0.0), 5.0) * model.custom[1].w);
    return vec4<f32>(sky * mirrors + glitter + body * (1.0 - mirrors) * 0.6, 0.72 * near);
}
"#;

/// The skin.
pub struct Calm {
    skin: NodeId,
}

impl Calm {
    /// Lays it over the river. `evening` is what that mirrors.
    pub fn new(scene: &mut Scene, way: &Way, evening: TextureId) -> Self {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let all: Vec<_> = sections(way).collect();
        for (k, section) in all.iter().enumerate() {
            let (before, after) = (&all[k.saturating_sub(1)], &all[(k + 1).min(all.len() - 1)]);
            let up = section
                .right
                .cross(after.middle - before.middle)
                .normalize_or(Vec3::Y);
            let up = if up.y < 0.0 { -up } else { up };
            let sea = way.stops.sea;
            let there = 1.0 - smooth(sea - GOES.0, sea - GOES.1, section.along);
            for side in [-1.0, 1.0] {
                let at = section.middle + section.right * side + Vec3::Y * OVER;
                mesh.vertices
                    .push(Vertex::new(at.to_array(), up.to_array(), [side, there]));
            }
            if k > 0 {
                let first = (2 * k - 2) as u16;
                mesh.indices
                    .extend([0, 1, 3, 0, 3, 2].map(|n: u16| first + n));
            }
        }
        let look = ShaderMaterial::from_fragment(format!(
            "const BRIGHTEST = {BRIGHTEST:.2}; const AIR = vec3<f32>({}, {}, {});{CALM_WGSL}",
            BONE.x, BONE.y, BONE.z
        ))
        .with_uniform(0, [0.0; 4])
        .with_uniform(1, [0.0, 1.0, 0.0, 0.0])
        .with_uniform(2, [0.0; 4])
        .with_texture(0, evening)
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
        Self {
            skin: scene.add(unseen(Geometry::custom(mesh), look, "again-calm")),
        }
    }

    /// Lights it as `river` is lit now, when the evening is so `pale`.
    pub fn show(&self, scene: &mut Scene, river: NodeId, pale: f32) {
        let Some((deep, level)) =
            (scene.water_mut(river)).map(|w| (w.surface.deep_color, w.surface.reflectivity))
        else {
            return;
        };
        let sun = &scene.directional_light;
        let light = Vec3::from(sun.color) * sun.intensity;
        let towards = sun.direction.extend(scene.environment_intensity);
        if let Some(shader) = scene.shader_mut(self.skin) {
            shader.uniforms[0] = Vec3::from(deep).extend(level).to_array();
            shader.uniforms[1] = towards.to_array();
            shader.uniforms[2] = light.extend(pale).to_array();
        }
    }
}
