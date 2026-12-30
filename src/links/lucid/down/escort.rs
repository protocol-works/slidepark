//! The shoal that goes with the rider. In the sea it winds round the trough as fish; where the trough
//! comes up over the cloud it leaps out beside it, takes light in the air and flies on as shooting
//! stars, and falls back in as fish; and at the end it pours into the mouth of the tube ahead.

use relic::prelude::*;

use super::super::super::meshkit::smooth;
use super::super::super::rail::Rail;
use super::Dives;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zones::deep_sky::looks::life::shoals::{BLUE, GOLD, SCALES_WGSL, SILVER, School};
use crate::zones::deep_sky::looks::sky::VEIL_WGSL;
use crate::zones::deep_sky::looks::unseen;
use crate::zones::deep_sky::looks::water::SEA_WGSL;

/// Metres from one point of the way in the shader to the next.
const STEP: f32 = 2.0;
/// How far into the closed tube they swim.
const INSIDE: f32 = 13.0;

/// Where fish number `id` is. Uniform 0 = (how far along the way the middle of the shoal is, how far it
/// reaches ahead and behind, a number of its own, how often it winds round in a metre), 1 = (how far
/// from the way, how thick it is there, how large a fish is, how long a streak is), 2 = (how high the
/// cloud is, where the way comes up through it and goes down again, where the tube begins), 3 = (who
/// they give way to; whether the eye is in the sea), 7.x = how bright.
const ALONG_WGSL: &str = r#"
struct Way { at: vec3<f32>, on: vec3<f32>, own: f32 };
fn rail(s: f32) -> mat2x3<f32> {
    let k = clamp((s - FIRST) / STEP, 1.0, f32(MANY) - 2.001);
    let i = i32(floor(k));
    let f = k - floor(k);
    let a = WAY[i - 1].xyz;
    let b = WAY[i].xyz;
    let c = WAY[i + 1].xyz;
    let d = WAY[min(i + 2, MANY - 1)].xyz;
    let at = 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
    let on = mix(c - a, d - b, f);
    return mat2x3<f32>(at, normalize(on));
}
fn along_at(id: f32, more: f32) -> vec4<f32> {
    let head = model.custom[0];
    let look = model.custom[1];
    let gates = model.custom[2];
    let t = scene.time.x + more * 0.35;
    let h = hash22(vec2<f32>(id, 3.0 + head.z));
    let g = hash22(vec2<f32>(id, 9.0 + head.z));
    let s = head.x + (g.x + g.y - 1.0) * head.y + 0.9 * sin(t * (0.25 + 0.35 * h.y) + h.x * 6.28) + more;
    let way = rail(s);
    let on = way[1];
    let right = normalize(cross(on, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, on);
    // Into the mouth of the tube they all have to go close together.
    let mouth = smoothstep(gates.w - 9.0, gates.w - 0.6, s);
    let out = mix(look.x + (h.x + g.x - 1.0) * look.y, 0.16 + 0.40 * h.x, mouth);
    // Before they leap, and before they go in at the mouth, those under the trough come up round it to either
    // side: straight up they would go through its floor. Meanwhile they do not wind, or they would jump from one
    // side to the other.
    let leap = vec2<f32>(gates.y - 8.0, gates.z + 8.0);
    let last = gates.w - 17.0;
    let wound = s - clamp(s - leap.x, 0.0, leap.y - leap.x) - max(s - last, 0.0);
    let calm = max(smoothstep(leap.x - 4.0, leap.x, s) * smoothstep(leap.y + 4.0, leap.y, s), smoothstep(last - 4.0, last, s));
    let part = max(smoothstep(leap.x, leap.x + 6.5, s) * smoothstep(leap.y, leap.y - 6.5, s), smoothstep(last, last + 7.0, s));
    let turn = h.y * 6.28 + head.w * wound + 0.22 * sin(t * 0.5 + id) * (1.0 - calm);
    let from_up = atan2(cos(turn), sin(turn)) * (1.0 - 0.5 * part);
    var over = cos(from_up) * out + 0.75 * (1.0 - mouth);
    // Over the cloud each flies its own bow, and none of them through it.
    let u = clamp((s - gates.y + 1.5) / (gates.z - gates.y + 3.0), 0.0, 1.0);
    let bow = 4.0 * u * (1.0 - u);
    over = mix(over, 0.5 + 0.55 * over, smoothstep(0.0, 0.6, bow)) + bow * (0.4 + 3.4 * g.y * g.y);
    let at = way[0] + right * sin(from_up) * out * (1.0 + 0.5 * bow * h.x) + up * over;
    return vec4<f32>(at, s);
}
fn way_of(id: f32) -> Way {
    let a = along_at(id, 0.0);
    let b = along_at(id, 0.4);
    let off = a.xyz - model.custom[3].xyz;
    let give = normalize(off + vec3<f32>(0.01, 0.02, 0.0)) * exp(-dot(off, off) / 2.2) * 1.1;
    return Way(a.xyz + give, normalize(b.xyz - a.xyz), a.w);
}
// How far one that is this high has turned from a fish into a star.
fn alight(high: f32) -> f32 { return smoothstep(0.1, 1.5, high); }
"#;

/// The fish. Uniforms 4 to 6 are its colours.
const FISH_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let id = floor(v.pos.x + 0.5);
    let h = hash22(vec2<f32>(id, 5.0));
    let way = way_of(id);
    let high = way.at.y - model.custom[2].x;
    let wet = model.custom[3].w;
    var size = model.custom[1].z * (0.7 + 0.6 * h.x);
    // From either world one sees those that are in it, and in the air they burn away.
    size *= mix(smoothstep(-0.8, -0.2, high) * (1.0 - alight(high)), smoothstep(0.5, -0.1, high), wet);
    size *= smoothstep(model.custom[2].w + 11.0, model.custom[2].w + 8.0, way.own);
    var p = (v.pos - vec3<f32>(id, 0.0, 0.0)) * size;
    var n = unpacked(v.normal_oct);
    let wag = v.uv.x * v.uv.x * 0.13 * size * sin(t * (8.0 + 3.0 * h.x) + h.y * 6.28 - v.uv.x * 3.6);
    p.x += wag;
    let back = -way.on;
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), back));
    let up = cross(back, right);
    return shown(way.at + right * p.x + up * p.y + back * p.z, right * n.x + up * n.y + back * n.z, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = length(in.world_pos - scene.camera_pos.xyz);
    if (model.custom[3].w > 0.5) { return vec4<f32>(veiled(drowned(scaly(in), in.world_pos) * model.custom[7].x, far), 1.0); }
    // In the air it is dark against the night, and takes light from the head on.
    let hot = alight(in.world_pos.y - model.custom[2].x);
    let c = scaly(in) * vec3<f32>(0.20, 0.22, 0.32) + vec3<f32>(1.0, 0.56, 0.20) * (0.03 + 2.4 * hot) * (1.2 - in.uv.x);
    return vec4<f32>(veiled(c, far), 1.0);
}
"#;

/// The stars they are in the air: a bright head and what trails behind it along the way it has come.
const STAR_WGSL: &str = r#"
struct Streak {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) much: f32,
};
@vertex
fn vs_main(v: VertIn) -> Streak {
    let id = v.pos.x;
    let h = hash22(vec2<f32>(id, 5.0));
    let way = way_of(id);
    let high = way.at.y - model.custom[2].x;
    let back = 0.5 + 0.5 * v.uv.y;
    let long = model.custom[1].w * (0.5 + h.x) * smoothstep(0.3, 2.5, high);
    let p = way.at - way.on * (long * back * 1.08 - 0.10);
    let look = p - scene.camera_pos.xyz;
    let far = length(look);
    let side = normalize(cross(way.on, look));
    let wide = max(0.040 * (0.7 + 0.6 * h.y), far * 0.0022);
    var out: Streak;
    out.clip_pos = scene.view_proj * vec4<f32>(p + side * v.uv.x * wide, 1.0);
    out.at = vec2<f32>(v.uv.x, back);
    out.much = (0.5 + 0.7 * h.y) * alight(high) * smoothstep(1.4, 5.0, far) * (1.0 - model.custom[3].w) * model.custom[7].x * (1.0 - veil(far));
    return out;
}
@fragment
fn fs_main(in: Streak) -> @location(0) vec4<f32> {
    let across = exp(-in.at.x * in.at.x * 9.0);
    let along = in.at.y;
    let tail = pow(clamp(1.0 - along, 0.0, 1.0), 2.8) * smoothstep(0.02, 0.09, along);
    let head = exp(-pow((along - 0.09) * 28.0, 2.0)) * exp(-in.at.x * in.at.x * 7.0) * 1.8;
    let c = mix(vec3<f32>(1.0, 0.46, 0.14), vec3<f32>(1.0, 0.86, 0.60), tail);
    return vec4<f32>((c * across * tail * 0.75 + vec3<f32>(1.0, 0.90, 0.72) * head) * in.much, 1.0);
}
"#;

/// The way as the shaders know it.
fn way_wgsl(rail: &Rail, dives: &Dives) -> String {
    let first = dives.under - 24.0;
    let last = (dives.mouth + INSIDE + 4.0).min(rail.length());
    let many = ((last - first) / STEP) as usize + 1;
    let points: String = (0..many)
        .map(|k| {
            let at = rail.position(first + k as f32 * STEP);
            format!("vec4<f32>({:.3}, {:.3}, {:.3}, 0.0), ", at.x, at.y, at.z)
        })
        .collect();
    format!(
        "const FIRST = {first:.3};
const STEP = {STEP:.3};
const MANY = {many};
var<private> WAY: array<vec4<f32>, {many}> = array<vec4<f32>, {many}>({points});
"
    )
}

/// The shoals, each as fish and as stars.
pub struct Escort {
    fish: Vec<NodeId>,
    stars: Vec<NodeId>,
    dives: Dives,
}

/// The ribbons they swim in, which wind round the way and round each other: their colours, how far out,
/// how thick, how large one is, how they wind, how far they reach.
type Ribbon = ([[f32; 4]; 3], f32, f32, f32, f32, f32);
const RIBBONS: [Ribbon; 4] = [
    (SILVER, 2.75, 0.9, 0.44, 0.16, 9.0),
    (GOLD, 3.1, 1.2, 0.34, -0.13, 7.0),
    (BLUE, 3.6, 1.6, 0.50, 0.12, 11.0),
    (SILVER, 2.5, 0.8, 0.27, 0.16, 8.0),
];

impl Escort {
    pub fn new(scene: &mut Scene, rail: &Rail, school: &School, dives: Dives) -> Self {
        let way = way_wgsl(rail, &dives);
        let (body, light) = school.shapes();
        let text = |last: &[&str]| {
            [
                MODULE_WGSL,
                COMMON_WGSL,
                VEIL_WGSL,
                SEA_WGSL,
                &way,
                ALONG_WGSL,
            ]
            .into_iter()
            .chain(last.iter().copied())
            .collect::<String>()
        };
        let scales = ShaderMaterial::new(text(&[SCALES_WGSL, FISH_WGSL])).with_double_sided(true);
        let streak = ShaderMaterial::new(text(&[STAR_WGSL]))
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let (mut fish, mut stars) = (Vec::new(), Vec::new());
        for (k, (colours, out, thick, size, winds, reach)) in RIBBONS.into_iter().enumerate() {
            let own = |mut look: ShaderMaterial| {
                look.uniforms[0] = [0.0, reach, 1.0 + 2.0 * k as f32, winds];
                look.uniforms[1] = [out, thick, size, 2.6];
                look.uniforms[2] = [dives.surface, dives.up, dives.down, dives.mouth];
                look.uniforms[4..7].copy_from_slice(&colours);
                look.uniforms[7] = [1.0, 0.0, 0.0, 0.0];
                look
            };
            fish.push(scene.add(unseen(body.clone(), own(scales.clone()), "escort")));
            stars.push(scene.add(unseen(light.clone(), own(streak.clone()), "escort-stars")));
        }
        Self { fish, stars, dives }
    }

    /// How far ahead of a rider who is at `s` the middle of the shoal is.
    fn lead(&self, s: f32) -> f32 {
        let Dives {
            under,
            up,
            down,
            mouth,
            ..
        } = self.dives;
        // They come from behind when one is under, are ahead over the cloud, let themselves be
        // caught up in the deep, and are first at the mouth.
        let keys = [
            (under - 2.0, -13.0),
            (under + 9.0, 3.0),
            (up, 5.0),
            (0.5 * (up + down), 6.5),
            (down, 8.0),
            (down + 14.0, 4.0),
            (mouth - 22.0, 4.0),
            (mouth - 5.0, 9.0),
        ];
        let mut lead = keys[0].1;
        for pair in keys.windows(2) {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            if s > a {
                let k = ((s - a) / (b - a)).clamp(0.0, 1.0);
                lead = from + (to - from) * k * k * (3.0 - 2.0 * k);
            }
        }
        lead
    }

    /// The rider is `s` metres along the way, at `at`, in the sea or not; `bright` is for the fish.
    pub fn show(&self, scene: &mut Scene, s: f32, at: Vec3, wet: bool, bright: f32) {
        let sea = f32::from(u8::from(wet));
        let middle = s + self.lead(s);
        let there = s > self.dives.under - 8.0;
        // In the deep they draw together to bands that lie round the trough.
        let close = smooth(self.dives.down + 4.0, self.dives.down + 16.0, s);
        let fish = self.fish.iter().map(|node| (node, there));
        let stars = self.stars.iter().map(|node| (node, there && !wet));
        for ((node, shown), ribbon) in fish.zip(RIBBONS).chain(stars.zip(RIBBONS)) {
            let (_, out, thick, .., reach) = ribbon;
            scene.set_visible(*node, shown);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = middle;
                shader.uniforms[0][1] = reach * (1.0 - 0.15 * close);
                shader.uniforms[1][0] = out * (1.0 - 0.12 * close);
                shader.uniforms[1][1] = thick * (1.0 - 0.62 * close);
                shader.uniforms[3] = (at + Vec3::Y * 0.3).extend(sea).to_array();
                shader.uniforms[7][0] = bright;
            }
        }
    }
}
