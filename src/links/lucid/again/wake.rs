//! What the water does about whoever it carries over the open sea: soft ripples that spread from them, ahead and to both
//! sides, and calm behind them. There is nothing else to tell that one is carried. The slower one goes, the further they
//! run ahead, and when one comes to rest they are gone.

use relic::prelude::*;

use super::course::Way;
use super::sea::level;
use super::sky::Sky;
use crate::zones::deep_sky::looks::unseen;

/// How wide the sheet is on which they are drawn, and from how far behind to how far ahead it reaches, in metres. It is
/// empty from [22 metres behind](WAKE_WGSL) on, but what lets something through is drawn in the order in which the middles
/// of it lie, the furthest first: with its middle so far behind it is always the last of all that lies on the water.
const WIDE: f32 = 18.0;
const LONG: (f32, f32) = (170.0, 12.0);
/// How far over the water it lies: over the skin that takes the river over into the sea.
const OVER: f32 = 0.04;

/// Uniforms: those of the sky; 5 = where one is, and which way one goes, both on the water; 6 = how fast, and how much of
/// it all there is.
///
/// It does not cover the water but makes that darker or lighter, by as much as water is that leans so.
///
/// How much that is, the plain light of the morning tells: whether there is a cloud in it or not makes no difference.
const WAKE_WGSL: &str = r"
fn plain(way: vec3<f32>, slope: vec2<f32>) -> vec3<f32> {
    let n = normalize(vec3<f32>(slope.x, 1.0, slope.y));
    let to = reflect(way, n);
    let up = max(to.y, 0.0);
    let to_sun = max(dot(to, model.custom[0].xyz), 0.0);
    var sky = mix(vec3<f32>(0.66, 0.55, 0.47), vec3<f32>(0.30, 0.40, 0.50), smoothstep(0.0, 0.5, up));
    sky = mix(sky, vec3<f32>(0.17, 0.26, 0.38), smoothstep(0.4, 1.0, up));
    sky += vec3<f32>(0.75, 0.38, 0.17) * pow(to_sun, 18.0) * 0.5 + vec3<f32>(1.0, 0.62, 0.34) * pow(to_sun, 260.0) * 1.1;
    return mix(vec3<f32>(0.19, 0.19, 0.225), sky, 0.2 + 0.8 * pow(1.0 - clamp(-dot(way, n), 0.0, 1.0), 5.0));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let time = model.custom[3].w;
    let on = in.world_pos.xz;
    let along = model.custom[5].zw;
    let right = vec2<f32>(-along.y, along.x);
    let off = on - model.custom[5].xy;
    let x = dot(off, right);
    let z = dot(off, along);
    let speed = model.custom[6].x;
    // Fast, they are drawn out to both sides like an arrow; slowly, they are rings that run ahead.
    let drawn = 0.45 + 0.24 * speed;
    let front = 4.0 + 0.75 * max(6.0 - speed, 0.0);
    let round = sqrt(x * x + 1.4);
    // The water they go through is not the same everywhere.
    let astray = 0.55 * (noise(on * 0.55) - 0.5) + 0.16 * (noise(on * 1.7 + 5.0) - 0.5);
    let after = front - z - drawn * (round - 1.18) + astray;
    let long = 0.52 + 0.04 * speed;
    let sheet = smoothstep(9.0, 6.0, abs(x)) * smoothstep(-22.0, -13.0, z);
    // They come from where one is, and go on before one.
    let bow = smoothstep(-0.2, 0.9, after) * exp(-max(after, 0.0) / 3.0) * exp(-abs(x) / 5.5);
    let crest = (0.064 + 0.0036 * speed) * (1.0 + 0.8 * smoothstep(5.0, 1.5, length(off))) * bow * (0.45 + 1.0 * noise(on * 0.42 + 3.0)) * cos((after / long + 0.4 * time) * 6.2831853);
    let leans = normalize(vec2<f32>(drawn * x / round, 1.0));
    // Behind one it is a while until it is still again.
    let behind = smoothstep(0.5, -1.5, z) * exp(z / 7.0) * (1.0 - smoothstep(0.5, 1.6 - 0.10 * z, abs(x)));
    let stirred = vec2<f32>(noise(on * vec2<f32>(2.3, 2.3)) - 0.5, noise(on * 2.3 + 11.0) - 0.5) * 0.20 * behind;
    let turned = leans * crest + stirred;
    let slope = (right * turned.x + along * turned.y) * sheet * model.custom[6].y;
    if (dot(slope, slope) < 4e-7) { discard; }
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let light = vec3<f32>(0.3, 0.5, 0.2);
    let level = plain(way, vec2<f32>(0.0));
    let more = clamp(dot(plain(way, slope), light) / dot(level, light), 0.4, 2.0);
    if (more < 1.0) { return vec4<f32>(0.0, 0.0, 0.0, 1.0 - more); }
    return vec4<f32>(level * 3.0, (more - 1.0) / 2.0);
}
";

/// See the head of the file.
pub struct Wake(NodeId);

impl Wake {
    pub fn new(scene: &mut Scene, sky: &Sky) -> Self {
        let look = (sky.stuff(WAKE_WGSL)).transparent().with_depth_write(false);
        let sheet = PlaneGeometry::new(WIDE, LONG.0 + LONG.1);
        Self(scene.add(unseen(sheet, look, "again-wake")))
    }

    /// For a rider at `s`, under this `sky`.
    pub fn show(&self, scene: &mut Scene, sky: &Sky, way: &Way, s: f32) {
        let there = way.ripples(s);
        scene.set_visible(self.0, there > 0.0);
        if there <= 0.0 {
            return;
        }
        let (at, on, _) = way.water(s);
        if let Some(sheet) = scene.transform_mut(self.0) {
            let middle = at + on * (0.5 * (LONG.1 - LONG.0));
            sheet.position = middle.with_y(level(way, s) + OVER);
            sheet.rotation = Quat::from_rotation_y(on.x.atan2(on.z));
        }
        if let Some(shader) = scene.shader_mut(self.0) {
            shader.uniforms[5] = [at.x, at.z, on.x, on.z];
            shader.uniforms[6] = [way.speed(s), there, 0.0, 0.0];
        }
        sky.tell(scene, self.0);
    }
}
