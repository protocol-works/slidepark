//! What the rides of the last lap are built of outside their tubes: iron hoops, lit glass and gilt.

use relic::prelude::*;

use super::super::meshkit::{Batch, tint};
use super::super::rail::Rail;
use super::ENDS;
use super::strike::STRUCK_WGSL;
use crate::interact::kit::{Parts, find_all};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::unseen;
use crate::zones::deep_sky::looks::water::sunken;

/// A node that goes with the rider, by which what is round a ride knows where that is.
pub const RIDER: &str = "rider";

/// Where the shader of a tube's fittings has their colour, and lights it.
const LIT: &str = "    let color = albedo * lit * (1.0 - metal)";

/// Has a trough go past more quietly between `from` and `to` metres along the ride: close by its rings are nearly as
/// pale as its walls, and these lose most of their stains. Dark, each of them would be a blink. Before `bright` it is
/// dark all round, and rings as pale as further on would shine.
pub fn quiet_rings(scene: &mut Scene, (from, to): (f32, f32), bright: f32) {
    const STAINED: &str = "    // Underground the wall keeps the texture's stains";
    let beside = format!(
        "    let beside = smoothstep(3.4, 1.5, distance(scene.camera_pos.xyz, in.world_pos))
        * smoothstep({from:.2}, {:.2}, in.uv.x) * smoothstep({to:.2}, {:.2}, in.uv.x);\n",
        from + 3.0,
        to - 3.0
    );
    let paler = format!(
        "    let pale = smoothstep({:.2}, {bright:.2}, in.uv.x);
    albedo = mix(albedo, albedo * mix(2.4, 3.0, pale) + mix(0.05, 0.07, pale), beside * (1.0 - metal));\n",
        bright - 2.0
    );
    let plain = "    let plain = textureSampleLevel(tex0, tex_sampler, vec2<f32>(in.uv.x * lay.x + lay.z, in.uv.y * lay.y + lay.w), 7.0).rgb;
    albedo = mix(albedo, plain * model.custom[3].w, 0.7 * beside);\n";
    for node in find_all(scene, |name| name.starts_with("tube-")) {
        if let Some(shader) = scene.shader_mut(node) {
            for (at, calmer) in [(LIT, paler.as_str()), (STAINED, plain)] {
                if shader.wgsl.contains(at) {
                    let calmer = format!("{beside}{calmer}{at}");
                    shader.wgsl = shader.wgsl.replacen(at, &calmer, 1).into();
                }
            }
        }
    }
}

/// Glass with light in it: brightest where one looks into the middle of it, its colour at the rim.
/// Uniform 0 = its colour and how bright it is, 1 = (how much brighter now, whether it is in the sea).
/// `uv` is not used: glass has no grain. What was struck glows ([`STRUCK_WGSL`]).
const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    let round = abs(dot(normalize(in.world_normal), view));
    let tint = model.custom[0].rgb;
    let rung = struck(in.world_pos);
    let core = pow(round, 5.0);
    let rim = pow(1.0 - round, 3.0);
    var c = tint * (0.22 + 0.80 * round) + mix(tint, vec3<f32>(1.0), 0.62) * core * 0.75 + tint * rim * 0.30;
    c *= model.custom[0].w * (1.0 + model.custom[1].x);
    c += mix(tint, vec3<f32>(1.0, 0.92, 0.80), 0.35) * rung * (0.6 + 1.6 * core);
    if (model.custom[1].y > 0.5) { return vec4<f32>(veiled(drowned(c, in.world_pos), far), 1.0); }
    return vec4<f32>(veiled(c * exp(-far * 0.012), far), 1.0);
}
"#;

/// Lit glass of `colour`, `bright` times as bright as a tube of neon.
pub fn glass(colour: [f32; 3], bright: f32) -> ShaderMaterial {
    let [r, g, b] = colour;
    sunken(false, &[STRUCK_WGSL, GLASS_WGSL]).with_uniform(0, [r, g, b, bright])
}

/// Adds `parts` as lit glass.
pub fn add_glass(scene: &mut Scene, parts: Parts, look: ShaderMaterial, name: &str) -> NodeId {
    scene.add(unseen(Geometry::custom(parts.mesh()), look, name).with_frustum_culled(true))
}

/// Adds everything in `batch` as lit glass, in as many meshes as that takes.
pub fn add_glasses(
    scene: &mut Scene,
    batch: Batch,
    look: &ShaderMaterial,
    name: &str,
) -> Vec<NodeId> {
    (batch.finish().into_iter())
        .map(|mesh| {
            let mesh = unseen(Geometry::custom(mesh), look.clone(), name);
            scene.add(mesh.with_frustum_culled(true))
        })
        .collect()
}

/// The metals: black iron and old gilt.
pub struct Metals {
    pub iron: StandardMaterial,
    pub gilt: StandardMaterial,
}

impl Metals {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let iron = (ctx.assets.material(scene, "links", "rust_steel", 1.0)?)
            .with_color_hex(0x59606e)
            .with_metallic(0.55)
            .with_rim(0.0);
        let gilt = (ctx.assets.material(scene, "links", "tram_brass", 1.0)?)
            .with_metallic(0.92)
            .with_roughness(0.42)
            .with_rim(0.0);
        Ok(Self { iron, gilt })
    }
}

/// The last steel of a tube is that of a pipe in a wall, and nearly black. Where it ends in the light, at one
/// of `mouths`, it is painted like the rest.
pub fn light_mouths(scene: &mut Scene, mouths: [Vec3; 2]) {
    for node in find_all(scene, |name| name == "tube-sleeve") {
        let near = scene.node_world_aabb(node).is_some_and(|b| {
            let middle = (b.min + b.max) * 0.5;
            mouths.iter().any(|at| at.distance(middle) < 8.0)
        });
        if let Some(material) = scene.material_mut(node).filter(|_| near) {
            // The grain of the steel under the paint, without its rust.
            material.albedo_map = None;
            material.color = tint(ENDS, 0.85);
            material.metallic = 0.0;
            // Dull, and hardly any grain: close by each grain would glint in the sun as it goes past.
            material.roughness_map = None;
            material.roughness = 0.80;
            material.normal_scale = 0.25;
            // Its grain runs round it, and is not drawn out along it.
            material.uv_scale = [1.0, 6.0];
        }
    }
}

/// The frame of a hoop round the trough at `s` metres: its middle, `lift` over the ride, and the two
/// ways across it.
pub fn round(rail: &Rail, s: f32, lift: f32) -> (Vec3, Vec3, Vec3) {
    let (_, right, up) = rail.level_frame(s);
    (rail.position(s) + up * lift, right, up)
}

/// How far along `rail` the rider at `at` is, who was at `last` a moment ago.
pub fn along(rail: &Rail, last: f32, at: Vec3) -> f32 {
    // A ride that begins in the open has some metres of its rail in the room, straight before this one.
    let before = at - rail.position(0.0);
    let ahead = before.dot(rail.tangent(0.0));
    if (-10.0..0.0).contains(&ahead) && (before - rail.tangent(0.0) * ahead).length() < 0.5 {
        return 0.0;
    }
    let far = |s: f32| rail.position(s).distance_squared(at);
    let last = if far(last) > 25.0 {
        // Somewhere else altogether: look everywhere.
        (0..=(rail.length() / 0.5) as u32)
            .map(|k| k as f32 * 0.5)
            .min_by(|a, b| far(*a).total_cmp(&far(*b)))
            .unwrap_or(0.0)
    } else {
        last
    };
    let near = (-5..=24)
        .map(|k| (last + k as f32 * 0.05).clamp(0.0, rail.length()))
        .min_by(|a, b| far(*a).total_cmp(&far(*b)))
        .unwrap_or(last);
    // And from there to the very place, or what goes with the rider would go in steps, and tremble before them.
    let off = (at - rail.position(near)).dot(rail.tangent(near));
    (near + off.clamp(-0.05, 0.05)).clamp(0.0, rail.length())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever rides evenly is found to: a step of a few centimetres is seen in all that goes with them.
    #[test]
    fn a_rider_is_found_where_they_are() {
        let rail = &super::super::again::course::way().rail;
        let mut found = 0.0;
        let mut s = 0.0;
        while s < rail.length() - 1.0 {
            found = along(rail, found, rail.position(s));
            assert!((found - s).abs() < 0.004, "{found} for {s}");
            s += 0.137;
        }
        let found = along(rail, found, rail.position(100.26));
        assert!((found - 100.26).abs() < 0.004, "{found} after a jump");
    }
}
