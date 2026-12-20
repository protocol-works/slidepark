//! The end of the ride from the Cistern: a hatch stands open in the crown, with light above it, a
//! ladder down to the slide, and the water that will not stay on the floor going up beside it.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::cut;
use super::super::stretch::{Finish, PLACE_WGSL, Stretch, fixture, head, put};
use super::put_down;
use super::unlit::{Light, SOURCE_WGSL, put_out};
use crate::assets::uv::rounded_box_m;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Where the middle of the hatch is, metres into the unlit length; half its side; and how high over
/// the middle of the tube its shaft goes.
const AT: f32 = 5.1;
const HALF: f32 = 0.36;
const TOP: f32 = 2.9;
/// The lamp up there: how high over the middle of the tube, its colour and how strong it is.
const LAMP: f32 = 2.55;
const DAY: [f32; 4] = [0.84, 0.98, 1.0, 2.6];
/// Where the ladder stands: its foot and its head, across and up from the middle of the tube, half
/// its width, and metres from rung to rung.
const FOOT: Vec2 = Vec2::new(0.640, -0.535);
const HEAD: Vec2 = Vec2::new(0.305, 2.30);
const LADDER: (f32, f32) = (0.165, 0.28);
/// Where the water goes up: metres on from the middle of the hatch, and across.
const ROPE: Vec2 = Vec2::new(-0.10, -0.235);

/// The light falls through the hatch, past the ladder. Uniform 6 = where the hatch is along the
/// stretch, half its side, the height of its lamp; `w` = the height of its edge.
const SOURCE: &str = r#"
const FOOT = vec2<f32>(0.640, -0.535);
const HEAD = vec2<f32>(0.305, 2.30);
// Along, across and up, from the middle of the hatch.
fn from_hatch(at: vec3<f32>) -> vec3<f32> {
    let q = at - model.custom[1].xyz;
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    return vec3<f32>(dot(q, a) - model.custom[6].x, dot(q, cross(a, u)), dot(q, u));
}
fn bar(x: f32, half: f32, soft: f32) -> f32 {
    return smoothstep(half + soft, max(half - soft, 0.0), abs(x)) * min(half / max(soft, 1e-4), 1.0);
}
fn source(at: vec3<f32>) -> Source {
    let h = model.custom[6];
    let p = from_hatch(at);
    let lamp = vec3<f32>(0.0, 0.05, h.z);
    let d = lamp - p;
    let way = model.custom[2].xyz * d.x + cross(model.custom[2].xyz, model.custom[3].xyz) * d.y + model.custom[3].xyz * d.z;
    var seen = 1.0;
    if (p.z < h.w) {
        // Where the light for this place comes through the opening.
        let k = (h.w - p.z) / max(d.z, 1e-3);
        let hole = p + d * k;
        let soft = 0.010 + 0.055 * (h.w - p.z);
        seen = smoothstep(h.y + soft, h.y - soft, abs(hole.x)) * smoothstep(h.y + soft, h.y - soft, abs(hole.y));
    }
    // The ladder stands in it.
    let lean = HEAD - FOOT;
    let wall = vec2<f32>(lean.y, -lean.x) / length(lean);
    let off = dot(p.yz - FOOT, wall);
    let gone = dot(d.yz, wall);
    let k = -off / select(gone, 1e-4, abs(gone) < 1e-4);
    if (k > 0.02 && k < 1.0) {
        let there = p + d * k;
        let up = dot(there.yz - FOOT, lean) / length(lean);
        let soft = 0.004 + 0.020 * k * length(d);
        let rung = (fract(up / 0.28) - 0.5) * 0.28;
        let dark = max(bar(abs(there.x) - 0.165, 0.016, soft), bar(rung, 0.013, soft) * step(abs(there.x), 0.165));
        seen *= 1.0 - 0.85 * dark * step(0.0, up) * step(up, length(lean));
    }
    return Source(way, seen);
}
"#;

/// The same for what is made of something else: what falls on it, or is seen in it.
const FALLS_WGSL: &str = r#"
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let light = source(at);
    let far = dot(light.way, light.way);
    let p = from_hatch(at);
    // In the shaft it goes from wall to wall; under it the tube is nearly dark.
    let shaft = smoothstep(0.72, 1.0, p.z);
    let straight = max(dot(d, light.way / sqrt(max(far, 1e-4))), 0.0) / (far + 0.10) * light.seen;
    let round = mix(0.014 + 0.035 * exp(-dot(p.xy, p.xy) * 3.0), 0.10 + 0.13 * p.z, shaft);
    return model.custom[4].rgb * model.custom[4].w * (straight + round);
}
"#;

/// The light in the damp air under the hatch, added up along every look through it. It is drawn on a
/// square right before the eye, and only where the look meets the light at all.
const AIR_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let eye = scene.camera_pos.xyz;
    let far = dot(model.custom[1].xyz + model.custom[2].xyz * model.custom[6].x - eye, model.custom[2].xyz);
    // Not from the other end of the slide, nor once it is behind.
    let on = step(-1.6, far) * step(far, 26.0);
    let right = vec3<f32>(scene.view[0].x, scene.view[1].x, scene.view[2].x);
    let up = vec3<f32>(scene.view[0].y, scene.view[1].y, scene.view[2].y);
    let back = vec3<f32>(scene.view[0].z, scene.view[1].z, scene.view[2].z);
    return shown(eye - back * 0.25 + (right * v.pos.x + up * v.pos.y) * on, back, v.pos.xy);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let eye = scene.camera_pos.xyz;
    let look = normalize(in.world_pos - eye);
    let p = from_hatch(eye);
    let d = from_hatch(eye + look) - p;
    // Where the look is inside a box round the light, and inside the slide.
    let low = vec3<f32>(-0.80, -0.62, -0.84);
    let high = vec3<f32>(0.80, 0.62, 0.84);
    let inv = 1.0 / select(d, vec3<f32>(1e-5), abs(d) < vec3<f32>(1e-5));
    let a = min((low - p) * inv, (high - p) * inv);
    let b = max((low - p) * inv, (high - p) * inv);
    let across = dot(d.yz, d.yz);
    let half = dot(p.yz, d.yz) / max(across, 1e-5);
    let root = half * half - (dot(p.yz, p.yz) - 0.70) / max(across, 1e-5);
    let start = max(max(a.x, max(a.y, a.z)), 0.12);
    let end = min(min(b.x, min(b.y, b.z)), select(40.0, -half + sqrt(max(root, 0.0)), root > 0.0));
    if (end <= start) { discard; }
    const STEPS = 14;
    let long = (end - start) / f32(STEPS);
    let first = hash21(floor(in.clip_pos.xy) * 0.37 + 3.0);
    var sum = 0.0;
    for (var i = 0; i < STEPS; i++) {
        let on = start + (f32(i) + first) * long;
        let at = eye + look * on;
        let q = p + d * on;
        let light = source(at);
        let thick = 0.35 + 1.3 * noise2(vec2<f32>(q.y * 3.4 + q.x * 2.2 + t * 0.05, q.z * 2.1 - t * 0.17));
        sum += light.seen * thick * smoothstep(0.15, 0.7, on) / (dot(light.way, light.way) * 0.15 + 0.45);
    }
    return vec4<f32>(model.custom[4].rgb * sum * long * 0.072, 1.0);
}
"#;

/// The water: clear, so what it shows is what is behind it, upside down and crowded to its edges.
///
/// `pos` = round it and up it, from 0 to 1.
const ROPE_WGSL: &str = r#"
struct RopeOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) high: f32,
};
const BOTTOM = -0.815;
const LONG = 3.3;
// How thick it is `y` metres up. It gathers out of the stream, goes faster and so gets thinner, and
// its ripples grow until it hangs together by threads, and not even by those.
fn thick(y: f32, t: f32) -> f32 {
    let speed = sqrt(0.7 + 3.2 * y);
    let on = speed * 5.6 - t * 8.5;
    let calm = 0.0205 / sqrt(speed);
    let wave = sin(on * 1.6 + 2.4 * noise2(vec2<f32>(on * 0.31, 1.0))) * 0.45 + (noise2(vec2<f32>(on * 0.9, 7.0)) - 0.5) * 1.3;
    let grown = smoothstep(0.10, 1.9, y);
    let flare = 0.060 * exp(-y * 26.0) + 0.026 * exp(-y * 6.0);
    return max(calm * (1.0 + wave * mix(0.32, 1.15, grown)), 0.0012) + flare;
}
fn middle(y: f32, t: f32) -> vec2<f32> {
    let k = y - t * 2.6;
    return (vec2<f32>(noise2(vec2<f32>(k * 1.7, 3.0)), noise2(vec2<f32>(k * 1.7, 11.0))) - 0.5) * 0.05 * smoothstep(0.0, 0.8, y);
}
@vertex
fn vs_main(v: VertIn) -> RopeOut {
    let t = scene.time.x;
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    let side = cross(a, u);
    let y = v.pos.y * v.pos.y * 0.35 * LONG + v.pos.y * 0.65 * LONG;
    let turn = v.pos.x * 6.2831853;
    let out = a * cos(turn) + side * sin(turn);
    let r = thick(y, t);
    let slope = (thick(y + 0.006, t) - r) / 0.006;
    let c = middle(y, t);
    let base = model.custom[1].xyz + a * (model.custom[6].x + model.custom[7].x + c.x) + side * (model.custom[7].y + c.y);
    let at = base + u * (BOTTOM + y) + out * r;
    let flat = shown(at, out - u * slope, vec2<f32>(0.0));
    return RopeOut(flat.clip_pos, at, flat.world_normal, y);
}
// The light along `d`: the lit slide ahead, the hatch overhead, and between them not much.
fn around(d: vec3<f32>) -> vec3<f32> {
    let coat = model.custom[0].rgb;
    let lamp = model.custom[4].rgb;
    let on = dot(d, model.custom[2].xyz);
    let up = dot(d, model.custom[3].xyz);
    return coat * lamp * (0.10 + 0.16 * smoothstep(-0.9, 0.2, -up))
        + coat * 1.5 * pow(smoothstep(0.60, 1.0, on), 1.6)
        + lamp * (0.10 * smoothstep(0.0, 0.8, up) + 1.9 * smoothstep(0.90, 0.985, up));
}
@fragment
fn fs_main(in: RopeOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    if (dot(in.world_normal, v) <= 0.0) { discard; }
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    // It twists as it goes up, in strands, and small ripples run up those.
    let turn = atan2(dot(in.world_normal, a), dot(in.world_normal, cross(a, u)));
    let on = in.high - t * 2.4;
    let strand = cos(turn * 2.0 + on * 8.0 + 1.5 * sin(on * 3.7));
    let fine = cos(turn * 3.0 - on * 29.0 + 2.2 * sin(on * 10.3)) * 0.6 + cos(turn + on * 61.0 + 1.9 * sin(on * 17.0)) * 0.4;
    let side = normalize(cross(u, in.world_normal));
    let n = normalize(in.world_normal + side * (strand * 0.38 + fine * 0.22) + u * (fine * 0.42 + strand * 0.12));
    let facing = clamp(dot(n, v), 0.0, 1.0);
    // Through a rod of water the look is bent twice, towards the other side, and near its edges it
    // gets to nothing but the dark wall beside it.
    let bent = normalize(refract(-v, n, 0.752) - n * 0.55 * (1.0 - facing));
    let clear = smoothstep(0.32, 0.93, facing);
    let seen = around(bent) * vec3<f32>(0.80, 0.97, 1.0) * clear;
    let back = reflect(-v, n);
    let shine = around(back) * (0.02 + 0.98 * pow(1.0 - facing, 5.0));
    // The bright hatch over it stands in every ripple that leans back far enough: small and hard.
    // Not in its foot, which leans back all round.
    let glint = model.custom[4].rgb * smoothstep(0.62, 0.90, dot(back, u)) * (0.45 + 1.6 * source(in.world_pos).seen) * smoothstep(0.05, 0.22, in.high);
    let bright = clamp(max(glint.r + shine.r, glint.g + shine.g), 0.0, 1.0);
    let cover = mix(0.80, 0.20, clear);
    // Its foot is in the stream.
    let foot = smoothstep(0.004, 0.075, in.high);
    let alpha = clamp(cover + bright, 0.0, 1.0);
    return vec4<f32>((seen * cover + shine + glint) / alpha, alpha * foot);
}
"#;

/// Drops that did not stay with it. `pos` = the corner of its square; the normal = its own numbers.
const DROPS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let own = v.uv;
    let a = model.custom[2].xyz;
    let u = model.custom[3].xyz;
    let side = cross(a, u);
    let f = fract(t * (0.85 + 0.3 * own.y) + own.x * 17.0);
    let y = -0.78 + 3.1 * f * (0.35 + 0.65 * f);
    let turn = own.y * 91.0;
    let off = 0.030 + 0.085 * own.x * smoothstep(0.0, 0.6, f);
    let at = model.custom[1].xyz + a * (model.custom[6].x + model.custom[7].x + cos(turn) * off) + side * (model.custom[7].y + sin(turn) * off) + u * y;
    let see = normalize(scene.camera_pos.xyz - at);
    let x = normalize(cross(u, see));
    let size = 0.0035 + 0.0045 * fract(own.x * 7.7);
    return shown(at + x * v.pos.x * size + u * v.pos.y * size * (1.5 + 2.0 * f), see, v.pos.xy);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r > 1.0) { discard; }
    let lit = model.custom[4].rgb * (0.25 + 0.75 * source(in.world_pos).seen);
    let glint = smoothstep(0.40, 0.0, length(in.uv - vec2<f32>(0.25, 0.45)));
    let rim = smoothstep(0.5, 1.0, r);
    return vec4<f32>(lit * (0.12 + 0.35 * max(in.uv.y, 0.0) + 2.2 * glint), clamp(0.30 + 0.30 * rim + glint, 0.0, 1.0));
}
"#;

/// The wall of the tube there, from the middle to its inside, `x` across.
fn rise(radius: f32, x: f32) -> f32 {
    (radius * radius - x * x).max(0.0).sqrt()
}

/// The four walls of the shaft from the cut edge up, texture coordinates in metres; what its lid
/// would close on; and the lamp at the top.
fn shaft(stretch: &Stretch) -> (MeshData, Parts, Parts) {
    let (mut walls, mut steel, mut glass) = (Batch::new(), Parts::new(), Parts::new());
    let radius = stretch.radius;
    let at = |s: f32, x: f32, y: f32| stretch.at(AT + s, x, y);
    const CUTS: u32 = 12;
    let outer = HALF + 0.004;
    for k in 0..CUTS {
        let x = |k: u32| -outer + 2.0 * outer * k as f32 / CUTS as f32;
        let (a, b) = (x(k), x(k + 1));
        for end in [-1.0_f32, 1.0] {
            let s = outer * end;
            let low = [rise(radius, a) - 0.01, rise(radius, b) - 0.01];
            walls.quad(
                [
                    at(s, a, low[0]),
                    at(s, b, low[1]),
                    at(s, b, TOP),
                    at(s, a, TOP),
                ],
                [[a, -low[0]], [b, -low[1]], [b, -TOP], [a, -TOP]],
                stretch.along * -end,
            );
            // Its other two walls come down to one height.
            let low = rise(radius, outer) - 0.01;
            walls.quad(
                [at(a, s, low), at(b, s, low), at(b, s, TOP), at(a, s, TOP)],
                [
                    [a + 1.0, -low],
                    [b + 1.0, -low],
                    [b + 1.0, -TOP],
                    [a + 1.0, -TOP],
                ],
                stretch.right() * -end,
            );
        }
    }
    // An angle iron round the edge, bolted through the gelcoat.
    let turn = stretch.turn();
    for end in [-1.0_f32, 1.0] {
        let line: Vec<Vec3> = (0..=14)
            .map(|k| -HALF - 0.03 + (2.0 * HALF + 0.06) * k as f32 / 14.0)
            .map(|x| at(end * (HALF + 0.012), x, rise(radius, x) - 0.006))
            .collect();
        steel.strap(&line, stretch.along, 0.062, 0.010);
        let line: Vec<Vec3> = (0..=14)
            .map(|k| -HALF - 0.03 + (2.0 * HALF + 0.06) * k as f32 / 14.0)
            .map(|x| at(end * (HALF - 0.004), x, rise(radius, x) + 0.018))
            .collect();
        steel.strap(&line, stretch.up, 0.055, 0.008);
        let x = end * (HALF + 0.012);
        let y = rise(radius, x);
        let lean = turn * Quat::from_rotation_z(-end * (HALF / radius).asin());
        steel.cuboid(
            Vec3::new(0.062, 0.010, 2.0 * HALF + 0.06),
            at(0.0, x, y - 0.006),
            lean,
        );
        steel.cuboid(
            Vec3::new(0.008, 0.055, 2.0 * HALF),
            at(0.0, end * (HALF - 0.004), y + 0.018),
            turn,
        );
        for k in 0..6 {
            let s = (k as f32 + 0.5) / 6.0 * 2.0 * HALF - HALF;
            let on = x + end * 0.012;
            let bolt = at(s, on, rise(radius, on) - 0.010);
            head(&mut steel, 0.010, bolt, -stretch.up);
            let s_out = end * (HALF + 0.026);
            let bolt = at(s_out, s, rise(radius, s) - 0.010);
            head(&mut steel, 0.010, bolt, -stretch.up);
        }
    }
    // The lamp: a round glass in a rim, on the lid of the shaft.
    let down = Quat::from_rotation_arc(Vec3::Y, -stretch.up);
    let top = at(0.0, 0.05, TOP - 0.30);
    glass.turned(
        &[(0.135, 0.0), (0.130, 0.03), (0.09, 0.055), (0.0, 0.066)],
        28,
        top,
        down,
    );
    steel.turned(
        &[
            (0.0, -0.05),
            (0.16, -0.05),
            (0.165, 0.0),
            (0.150, 0.012),
            (0.135, 0.004),
        ],
        28,
        top,
        down,
    );
    walls.quad(
        [
            at(-outer, -outer, TOP - 0.2),
            at(outer, -outer, TOP - 0.2),
            at(outer, outer, TOP - 0.2),
            at(-outer, outer, TOP - 0.2),
        ],
        [[0.0, 0.0], [0.7, 0.0], [0.7, 0.7], [0.0, 0.7]],
        -stretch.up,
    );
    (walls.finish().pop().unwrap_or_default(), steel, glass)
}

/// Two rails and their rungs, and the cleats it is hooked to the edge by.
fn ladder(stretch: &Stretch) -> Parts {
    let mut parts = Parts::new();
    let (half, pitch) = LADDER;
    let long = (HEAD - FOOT).length();
    let way = (HEAD - FOOT) / long;
    let at = |s: f32, up: f32| {
        let p = FOOT + way * up;
        stretch.at(AT + s, p.x, p.y)
    };
    let lean =
        stretch.turn() * Quat::from_rotation_z(way.y.atan2(way.x) - std::f32::consts::FRAC_PI_2);
    for side in [-1.0_f32, 1.0] {
        let mesh = rounded_box_m(Vec3::new(0.052, long, 0.022), 0.005, 2);
        parts.add(
            &mesh,
            Mat4::from_rotation_translation(lean, at(side * half, long * 0.5)),
        );
        // A rubber foot on the wall.
        parts.block(
            Vec3::new(0.065, 0.045, 0.034),
            0.008,
            at(side * half, 0.0),
            lean,
        );
    }
    let mut up = pitch * 0.5;
    while up < long - 0.05 {
        parts.rod(at(-half, up), at(half, up), 0.0125, 12);
        up += pitch;
    }
    parts
}

/// Opens the hatch in `stretch`, whose own lamps are out.
pub(in crate::links::under::returns) fn open(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    stretch: &Stretch,
) -> BuildResult<()> {
    let light = Light {
        colour: DAY,
        ends: [0.05, 0.22, 0.012, 0.0],
        source: SOURCE,
    };
    let edge = rise(stretch.radius, HALF);
    let tell = |m: ShaderMaterial| {
        m.with_uniform(6, [AT, HALF, LAMP, edge])
            .with_uniform(7, [ROPE.x, ROPE.y, 0.0, 0.0])
    };
    let coat = put_out(scene, rail, stretch, &light, tell)?;
    cut::crown(scene, rail, stretch.from + AT, Vec2::splat(HALF));

    let mut picture = |name: &str| -> BuildResult<(TextureId, TextureId)> {
        let albedo = (ctx.assets).texture(&format!("{name}_albedo.jpg"), TexKind::Color)?;
        let height = (ctx.assets).texture(&format!("{name}_height.jpg"), TexKind::Data)?;
        Ok((register(scene, &albedo), register(scene, &height)))
    };
    let brick = picture("cistern/brick")?;
    let falls = format!("{SOURCE_WGSL}{SOURCE}{FALLS_WGSL}");
    let made = |hex, finish| tell(fixture(stretch, (&falls, DAY), hex, finish));
    let (walls, steel, glass) = shaft(stretch);
    put(
        scene,
        walls,
        made(0xffffff, Finish::Picture(brick, 2.67, 0.006)),
        "hatch-shaft",
    );
    put(
        scene,
        steel.mesh(),
        made(0x6a7068, Finish::Steel(0.7)),
        "hatch-edge",
    );
    put(
        scene,
        glass.mesh(),
        made(0xe8f6ff, Finish::Glowing(5.0)),
        "hatch-lamp",
    );
    put(
        scene,
        ladder(stretch).mesh(),
        made(0x8d918b, Finish::Steel(0.45)),
        "hatch-ladder",
    );

    let own = |text: &str| {
        let text = format!("{BINDINGS_WGSL}{COMMON_WGSL}{PLACE_WGSL}{SOURCE_WGSL}{SOURCE}{text}");
        tell(light.told(stretch, coat, ShaderMaterial::new(text)))
    };
    let water = own(ROPE_WGSL).transparent().with_depth_write(false);
    put_down(scene, rope(), water, "hatch-water");
    let mut square = Parts::new();
    square.card(
        Vec3::ZERO,
        Vec3::X * 1.2,
        Vec3::Y * 0.7,
        [0.0, 0.0, 1.0, 1.0],
    );
    let air = own(AIR_WGSL).additive().with_depth_write(false);
    put_down(scene, square.mesh(), air, "hatch-air");
    let mut drops = Batch::new();
    for k in 0..46 {
        let own = [hash1(k, 81), hash1(k, 82)];
        let p = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]]
            .map(|[x, y]| Vec3::new(x, y, 0.0));
        drops.quad(p, [own; 4], Vec3::Z);
    }
    let drop = own(DROPS_WGSL).transparent().with_depth_write(false);
    for mesh in drops.finish() {
        put_down(scene, mesh, drop.clone(), "hatch-drops");
    }
    Ok(())
}

/// The surface the water is drawn on: round it and up it.
fn rope() -> MeshData {
    const SIDES: u16 = 14;
    const RINGS: u16 = 220;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=RINGS {
        for i in 0..=SIDES {
            let p = [
                f32::from(i) / f32::from(SIDES),
                f32::from(j) / f32::from(RINGS),
                0.0,
            ];
            mesh.vertices
                .push(Vertex::new(p, [0.0, 0.0, 1.0], [0.0, 0.0]));
        }
    }
    for j in 0..RINGS {
        for i in 0..SIDES {
            let a = j * (SIDES + 1) + i;
            let c = a + SIDES + 1;
            mesh.indices.extend([a, c, a + 1, a + 1, c, c + 1]);
        }
    }
    mesh
}
