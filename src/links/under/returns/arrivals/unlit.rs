//! A length of the yellow tube whose own lamps are out, so that it can be lit by something else.

use relic::prelude::*;

use super::super::super::style;
use super::super::stretch::{PLACE_WGSL, RIPPLES_WGSL, Stretch, clear, head, put, reline, unbolt};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::links::tube::sections;
use crate::sea::COMMON_WGSL;
use crate::zone::BuildResult;

/// What lights it has to be told by a `fn source(at: vec3<f32>) -> Source`.
///
/// Uniforms 0 to 4 are taken: 0 = the gelcoat, `w` = pictures to the metre; 1 to 3 = the place; 4 =
/// the colour of the light. 5 = how much of the light before the stretch and of that after it comes
/// in at either end, and how bright the rest of it is.
pub(super) const SOURCE_WGSL: &str = r#"
// The way to the light from a place, and how much of it is seen from there.
struct Source { way: vec3<f32>, seen: f32 };
"#;

/// How gelcoat takes one light near it, with what comes in from the lit tube at either end.
const COAT_WGSL: &str = r#"
// A soft highlight: `n` half way between the look and the light, `rough` squared.
fn spark(n: vec3<f32>, l: vec3<f32>, v: vec3<f32>, rough: f32) -> f32 {
    let h = normalize(l + v);
    let nh = max(dot(n, h), 0.0);
    let a = rough * rough;
    let d = nh * nh * (a - 1.0) + 1.0;
    let f = 0.04 + 0.96 * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    return min(a / (d * d) * 0.08, 60.0) * f * step(0.0, dot(n, l));
}
fn coat(at: vec3<f32>, n: vec3<f32>, v: vec3<f32>, albedo: vec3<f32>, rough: f32) -> vec3<f32> {
    let here = dot(at - model.custom[1].xyz, model.custom[2].xyz);
    let long = model.custom[2].w;
    let ends = model.custom[5];
    let light = source(at);
    let far = dot(light.way, light.way);
    let l = light.way / sqrt(max(far, 1e-5));
    // Straight from the lamp; what the plastic passes on from its other side; once round the bore.
    let straight = max(dot(n, l), 0.0) / (far + 0.012) * light.seen;
    let through = 0.10 / (far + 0.35);
    var lit = model.custom[4].rgb * (straight + through + 0.07 * exp(-far * 0.22)) * model.custom[4].w;
    let before = ends.x * exp(-here * 0.95);
    let after = ends.y * exp(-(long - here) * 0.95);
    lit += model.custom[0].rgb * 2.2 * (before + after) + ends.z;
    var color = albedo * lit;
    color += model.custom[4].rgb * spark(n, l, v, rough) / (far + 0.05) * light.seen * model.custom[4].w;
    // The two lit ends stand in the gloss.
    let r = reflect(-v, n);
    let on = dot(r, model.custom[2].xyz);
    let edge = 0.03 + 0.75 * pow(1.0 - max(dot(n, v), 0.0), 4.0);
    let mouth = ends.y * smoothstep(0.80, 0.995, on) * exp(-(long - here) * 0.16)
        + ends.x * smoothstep(0.80, 0.995, -on) * exp(-here * 0.16);
    return color + (model.custom[0].rgb + 0.06) * mouth * edge * 1.5 * (1.0 - rough);
}
"#;

/// The wall. Textures 0, 2 and 3 are the gelcoat's own: its stains, its wear and its relief.
const WALL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let here = place(in.world_pos);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let grey = dot(textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * model.custom[0].w + 0.5, in.uv.y)).rgb, vec3<f32>(0.3, 0.5, 0.2));
    let wear = textureSample(tex2, tex_sampler, vec2<f32>(in.uv.x / 1.2, in.uv.y * 4.0));
    let relief = textureSample(tex3, tex_sampler, vec2<f32>(in.uv.x / 2.1, in.uv.y * 2.0)).xy * 2.0 - 1.0;
    var albedo = model.custom[0].rgb * (0.15 + 2.0 * grey);
    albedo = mix(albedo, albedo * (0.25 + 1.1 * wear.rgb), wear.a * 0.62);
    let a = model.custom[2].xyz;
    let low = smoothstep(1.5, 0.5, abs(here.phi) + (noise2(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.4);
    var n = normalize(here.inward + (a * relief.x + cross(here.inward, a) * relief.y) * (0.14 + 0.08 * low));
    var rough = mix(0.34 + 0.25 * wear.a, 0.13, low);
    var color = coat(in.world_pos, n, v, albedo, rough);
    // Dirt and shade at the joint.
    let joint = min(here.s, model.custom[2].w - here.s);
    color *= 1.0 - 0.4 * exp(-joint / 0.05);
    return vec4<f32>(color, 1.0);
}
"#;

/// The rings at its joints, the seams along its sides and their screws. `uv` is metres over them.
const FITTING_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, v) < 0.0) { n = -n; }
    let blot = noise2(in.uv * vec2<f32>(9.0, 7.0)) * 0.6 + noise2(in.uv * 53.0) * 0.4;
    let albedo = model.custom[0].rgb * 0.8 * mix(1.0, 0.55, smoothstep(0.5, 0.8, blot));
    return vec4<f32>(coat(in.world_pos, n, v, albedo, 0.35 + 0.3 * blot), 1.0);
}
"#;

/// The stream in there, which is clear: what one sees of it is what shines in it. `uv` is metres
/// across and along.
const STREAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let s = in.uv.y;
    let bank = 0.325 + 0.05 * (noise2(vec2<f32>(s * 1.9, 5.1)) - 0.5) + 0.02 * (noise2(vec2<f32>(s * 9.0, 2.3)) - 0.5);
    let stream = smoothstep(bank, bank - 0.010, abs(in.uv.x));
    let film = smoothstep(0.70, 0.36, abs(in.uv.x) + 0.16 * noise2(vec2<f32>(s * 3.0, in.uv.x * 4.0)));
    let pixel = max(fwidth(in.uv.x), fwidth(s) * 0.5);
    let tilt = ripples(vec2<f32>(s - t * 2.1, in.uv.x), t, pixel).yx * stream;
    let lip = smoothstep(0.035, 0.0, bank - abs(in.uv.x)) * sign(in.uv.x) * 0.45 * stream * smoothstep(0.020, 0.004, pixel);
    let up = normalize(in.world_normal);
    let on = model.custom[2].xyz;
    let n = normalize(up - cross(on, up) * (tilt.x + lip) - on * tilt.y);
    let color = coat(in.world_pos, n, v, model.custom[0].rgb * 0.05, 0.16);
    let edge = pow(1.0 - max(dot(n, v), 0.0), 5.0);
    let bright = clamp(max(color.r, color.g) * 1.3, 0.0, 0.9);
    let there = max(stream, film * 0.45);
    let alpha = clamp(0.26 + 0.5 * edge + bright, 0.0, 1.0) * there;
    return vec4<f32>(color / max(max(0.26 + 0.5 * edge, bright), 0.05) * 0.8, alpha);
}
"#;

/// What lights an unlit length: its colour and strength; how much comes in at the two ends and how
/// bright the rest of it is; and the text of its `source`, which starts from [`SOURCE_WGSL`].
pub(super) struct Light<'a> {
    pub(super) colour: [f32; 4],
    pub(super) ends: [f32; 4],
    pub(super) source: &'a str,
}

impl Light<'_> {
    /// `fragment` as a material in that light, told where `stretch` is. The light's own uniforms
    /// come after the fifth.
    pub(super) fn on(&self, stretch: &Stretch, coat: [f32; 4], fragment: &str) -> ShaderMaterial {
        self.told(
            stretch,
            coat,
            ShaderMaterial::from_fragment(self.text(fragment)),
        )
    }

    /// The whole text of a shader that ends in `fragment`.
    pub(super) fn text(&self, fragment: &str) -> String {
        format!(
            "{COMMON_WGSL}{PLACE_WGSL}{SOURCE_WGSL}{}{COAT_WGSL}{fragment}",
            self.source
        )
    }

    /// `material` told where it is and what lights it.
    pub(super) fn told(
        &self,
        stretch: &Stretch,
        coat: [f32; 4],
        material: ShaderMaterial,
    ) -> ShaderMaterial {
        (stretch.tell(material))
            .with_uniform(0, coat)
            .with_uniform(4, self.colour)
            .with_uniform(5, self.ends)
            .with_double_sided(true)
    }
}

/// Puts the lamps of `stretch` out and lights it by `light`, whose own uniforms `tell` sets.
/// Returns the gelcoat's colour as the materials in there are told it.
pub(super) fn put_out(
    scene: &mut Scene,
    rail: &Rail,
    stretch: &Stretch,
    light: &Light<'_>,
    tell: impl Fn(ShaderMaterial) -> ShaderMaterial,
) -> BuildResult<[f32; 4]> {
    // The gelcoat as it is at the start of the ride, where it is nothing else.
    let own = (scene.meshes().iter())
        .filter(|mesh| {
            let node = scene.graph().node(mesh.node);
            node.is_some_and(|n| n.name == "tube-lining")
        })
        .find_map(|mesh| mesh.shader.clone())
        .ok_or("a ride under the hill has no wall")?;
    let [r, g, b, _] = own.uniforms[9];
    let coat = [r, g, b, own.uniforms[2][0]];

    let names = ["tube-ribs", "tube-trim", "tube-heads", "tube-couplings"];
    clear(scene, rail, stretch, &names, |_| false);
    unbolt(scene, rail, stretch, |_| false);
    let mut wall = tell(light.on(stretch, coat, WALL_WGSL));
    wall.textures = own.textures;
    reline(scene, rail, stretch, &wall);

    let mut fittings = Parts::new();
    let (count, step) = sections(rail, &style());
    for s in (1..count).map(|i| i as f32 * step - stretch.from) {
        if s > 0.5 && s < stretch.length - 0.5 {
            let middle = stretch.spot(s, 0.0, 0.0);
            fittings.ring(middle, stretch.along, stretch.radius + 0.012, 0.030);
        }
    }
    for side in [-1.0_f32, 1.0] {
        let phi = side * std::f32::consts::FRAC_PI_2;
        let line = [0.05, stretch.length * 0.5, stretch.length - 0.05]
            .map(|s| stretch.spot(s, phi, stretch.radius - 0.015));
        fittings.strap(&line, stretch.up, 0.080, 0.014);
        let mut s = 0.25;
        while s < stretch.length - 0.15 {
            let at = stretch.spot(s, phi, stretch.radius - 0.022);
            head(&mut fittings, 0.011, at, -stretch.right() * side);
            s += 0.4;
        }
    }
    let fitting = tell(light.on(stretch, coat, FITTING_WGSL));
    put(scene, fittings.mesh(), fitting, "unlit-fittings");

    let stream = format!("{RIPPLES_WGSL}{STREAM_WGSL}");
    let stream = tell(light.on(stretch, coat, &stream))
        .with_depth_write(false)
        .transparent();
    for node in streams(scene, stretch) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(stream.clone());
        }
    }
    Ok(coat)
}

/// The pieces of the stream that are in `stretch`: their texture coordinates are metres across and
/// along the ride.
fn streams(scene: &Scene, stretch: &Stretch) -> Vec<NodeId> {
    let (from, to) = (stretch.from, stretch.from + stretch.length);
    (scene.meshes().iter())
        .filter(|mesh| {
            let node = scene.graph().node(mesh.node);
            let data = mesh.geometry.to_mesh_data();
            let n = data.vertices.len().max(1) as f32;
            let middle = data.vertices.iter().map(|v| v.uv[1]).sum::<f32>() / n;
            node.is_some_and(|n| n.name == "tube-water") && (from..to).contains(&middle)
        })
        .map(|mesh| mesh.node)
        .collect()
}
