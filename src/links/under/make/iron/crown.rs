//! On the way back from the Cistern: the water has not learnt yet that it is leaving. It lets go of
//! the floor in drops, falls to the crown and runs along that. A lamp comes on for the rider over
//! every joint and goes out behind.

use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::super::style;
use super::{Laid, Lamp, Make, Standing, lay, whereabouts};
use crate::assets::{TexKind, register};
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::links::tube::sections;
use crate::zone::{BuildCtx, BuildResult};

/// How far ahead of the rider a lamp comes on, and how far behind it goes out, in metres.
const COMES_ON: f32 = 8.4;
const GOES_OUT: f32 = 3.4;
/// Drops to the metre.
const DROPS: f32 = 5.0;
/// The maker's plate: how many sections into the iron its middle is, clear of their joints and
/// straps, how far round from the bottom, and half its length and height.
const PLATE: (f32, f32) = (1.75, 2.06);
const HALF: Vec2 = Vec2::new(0.56, 0.33);

/// The water on the crown, over the plates.
const RUNS_WGSL: &str = r#"
// How much of it there is in this pixel, its slope on and across, and metres to its edge.
var<private> wet: vec4<f32>;
fn bend(uv: vec2<f32>, high: f32, pixel: f32) -> vec2<f32> {
    let t = scene.time.x;
    let aside = high * sign(uv.y);
    let sway = 0.07 * sin(uv.x * 0.7) + 0.05 * (noise2(vec2<f32>(uv.x * 1.3, 4.0)) - 0.5);
    // Its edges wander slowly while it runs by between them.
    let half = 0.225 + 0.040 * sin(uv.x * 1.9 - t * 0.5) + 0.022 * sin(uv.x * 4.7 + 1.7 - t * 1.4)
        + 0.008 * sin(uv.x * 12.0 - t * 4.1 + 2.0 * sin(uv.x * 1.7));
    let off = abs(aside - sway) - half;
    let runs = smoothstep(pixel + 0.001, -pixel - 0.001, off);
    if (runs <= 0.0) { wet = vec4<f32>(0.0, 0.0, 0.0, off); return vec2<f32>(0.0); }
    // It hangs from the crown as deep as it can, and is round at its edges.
    let round = smoothstep(-0.060, 0.0, off);
    let slope = ripples(vec2<f32>(uv.x - t * 1.7, aside), t, pixel) * (1.0 - 0.5 * round)
        - vec2<f32>(0.0, sign(aside - sway) * (round * round * 0.95 + 0.04));
    wet = vec4<f32>(runs, slope, off);
    return vec2<f32>(slope.x, slope.y * sign(uv.y) * -1.0) * 0.060 * runs;
}
fn own(it: Plate, v: vec3<f32>, uv: vec2<f32>, pixel: f32) -> Plate {
    let damp = smoothstep(0.16, 0.0, wet.w);
    var out = it;
    out.albedo *= 1.0 - 0.45 * damp;
    out.rough = mix(out.rough, 0.22, damp);
    let runs = wet.x;
    out.slope = mix(out.slope, vec2<f32>(wet.y, -wet.z), runs);
    out.rough = mix(out.rough, 0.11, runs);
    out.metal *= 1.0 - runs;
    out.albedo = mix(out.albedo, out.albedo * vec3<f32>(0.80, 1.05, 1.0), runs);
    // It gathers what shines through it where it is steep, and is dark right at its edge.
    let steep = length(wet.yz);
    out.glow *= 1.0 + runs * clamp(steep * 1.5 - 0.35, -0.3, 0.9);
    let rim = runs * smoothstep(-0.012, 0.0, wet.w);
    out.albedo *= 1.0 - 0.7 * rim;
    out.glow *= 1.0 - 0.7 * rim;
    return out;
}
"#;

/// Where a drop is in its way, and the light on it. `pos` is where on the crown it ends, the
/// normal = its own numbers, `uv` = the corner of its square. Uniform 4 = the radius.
const FALLS_WGSL: &str = r#"
struct Drop { own: vec3<f32>, f: f32, long: f32 };
fn drop_of(n: vec3<f32>, t: f32) -> Drop {
    let own = fract(n * 17.3 + 0.5);
    let long = 1.1 + 1.5 * own.x;
    return Drop(own, fract(t / long + own.y) * long, long);
}
"#;

/// The drops themselves.
const DROP_WGSL: &str = r#"
struct DropOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) @interpolate(flat) to_lamp: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
@vertex
fn vs_main(v: VertIn) -> DropOut {
    let t = scene.time.x;
    let it = drop_of(unpacked(v.normal_oct), t);
    // It stands up out of the stream, lets go, and falls the height of the tube.
    let rise = 1.52;
    let fall = 0.56;
    let f = min(it.f / fall, 1.0);
    let on = step(it.f, fall);
    let at = v.pos - vec3<f32>(0.0, rise * (1.0 - f * f), 0.0);
    let see = normalize(scene.camera_pos.xyz - at);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see));
    let size = (0.0062 + 0.0050 * it.own.z) * on;
    let near = smoothstep(0.30, 0.65, distance(at, scene.camera_pos.xyz));
    var out: DropOut;
    let p = at + (x * v.uv.x + vec3<f32>(0.0, 1.0, 0.0) * v.uv.y * (1.2 + 1.5 * f)) * size * near;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    out.world_pos = at;
    out.to_lamp = see;
    out.uv = v.uv;
    return out;
}
@fragment
fn fs_main(in: DropOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r > 1.0) { discard; }
    let see = in.to_lamp;
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see));
    let y = cross(see, x);
    let n = normalize(x * in.uv.x + y * in.uv.y + see * sqrt(max(1.0 - r * r, 0.0)));
    // It gathers the lamps: one spark towards each, and their light through its far side.
    let light = iron(in.world_pos, n, see, vec3<f32>(0.10), 0.22, 0.0, 0.0);
    let through = iron(in.world_pos, -n, see, vec3<f32>(0.75), 0.9, 0.0, 0.0);
    let rim = smoothstep(0.55, 1.0, r);
    let spark = clamp(max(light.r, light.g) * 1.6, 0.0, 1.0);
    return vec4<f32>(light * 2.4 + through * (0.12 + 0.50 * rim * smoothstep(-0.6, 0.8, in.uv.y)), clamp(0.26 + 0.50 * rim + spark, 0.0, 1.0));
}
"#;

/// The ring each makes on the crown.
const RING_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let it = drop_of(unpacked(v.normal_oct), t);
    let age = it.f - 0.56;
    let size = 0.15 * step(0.0, age);
    let on = model.custom[5].xyz;
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), on));
    let z = cross(x, vec3<f32>(0.0, 1.0, 0.0));
    let p = v.pos + (x * v.uv.x + z * v.uv.y) * size - vec3<f32>(0.0, 0.004, 0.0);
    return shown(p, vec3<f32>(age, 0.0, 1.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let age = in.world_normal.x / max(in.world_normal.z, 1e-3);
    let r = length(in.uv);
    let front = clamp(age * 1.9, 0.0, 1.0);
    let wave = exp(-pow((r - front) / 0.085, 2.0)) - 0.6 * exp(-pow((r - front * 0.62) / 0.075, 2.0));
    let fade = smoothstep(0.62, 0.05, age) * smoothstep(1.0, 0.8, r);
    let on = model.custom[5].xyz;
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), on));
    let z = cross(x, vec3<f32>(0.0, 1.0, 0.0));
    let out = (x * in.uv.x + z * in.uv.y) / max(r, 0.01);
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let slope = -(r - front) * wave * 9.0;
    let n = normalize(vec3<f32>(0.0, -1.0, 0.0) + out * slope);
    let color = iron(in.world_pos, n, v, vec3<f32>(0.01), 0.16, 0.0, 0.0) * 2.0;
    let bright = clamp(max(color.r, color.g), 0.0, 1.0);
    let alpha = clamp(abs(wave) * 0.45 + bright, 0.0, 1.0) * fade;
    return vec4<f32>(color, alpha);
}
"#;

/// The maker's plate, cast and painted. Texture 0: how high it stands, and nothing where it is
/// not.
const CAST_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let seen = textureSample(tex0, tex_sampler, in.uv).rgb;
    if (seen.r < 0.06) { discard; }
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let n0 = normalize(in.world_normal);
    let dpx = dpdx(in.world_pos);
    let dpy = dpdy(in.world_pos);
    let lean = cross(dpy, n0) * dpdx(seen.r) + cross(n0, dpx) * dpdy(seen.r);
    let area = dot(dpx, cross(dpy, n0));
    let close = smoothstep(0.008, 0.002, fwidth(in.uv.x));
    let n = normalize(n0 * abs(area) - lean * sign(area) * 0.011 * close);
    let blot = noise2(in.uv * vec2<f32>(90.0, 50.0)) * 0.6 + noise2(in.uv * 260.0) * 0.4;
    // Black paint in the ground, bright brass on whatever stands up.
    let raised = smoothstep(0.45, 0.70, seen.r) * smoothstep(0.95, 0.55, blot * 1.15);
    let albedo = mix(vec3<f32>(0.016, 0.018, 0.016) + 0.012 * blot, vec3<f32>(0.62, 0.43, 0.16) * (0.65 + 0.5 * blot), raised);
    return vec4<f32>(iron(in.world_pos, n, v, albedo, mix(0.5, 0.36, raised), 0.30 * raised, 0.0), 1.0);
}
"#;

/// The length, for what changes in it.
pub(in crate::links::under) struct Crown {
    laid: Laid,
    rail: Rail,
}

/// How bright the lamp is that is `ahead` metres in front of the rider: it catches at the second
/// try.
fn catches(ahead: f32) -> f32 {
    let on = ((COMES_ON - ahead) / 0.25).clamp(0.0, 1.0);
    let blink = if (COMES_ON - 1.1..COMES_ON - 0.65).contains(&ahead) {
        0.12
    } else {
        1.0
    };
    let warm = if ahead > COMES_ON - 0.65 { 0.45 } else { 1.0 };
    let out = ((ahead + GOES_OUT + 1.2) / 1.2).clamp(0.0, 1.0);
    on * blink * warm * out
}

impl Crown {
    /// Goes on for a rider who is at `at`.
    pub(in crate::links::under) fn run(&self, scene: &mut Scene, at: Vec3) {
        let on = whereabouts(&self.rail, at).0;
        (self.laid).tell(scene, on, |_, lamp| {
            (lamp.at, lamp.bright * catches(lamp.s - on))
        });
    }
}

/// Lays it in the closed sections of `rail` within `part` of its length.
pub(in crate::links::under) fn wet(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    part: (f32, f32),
) -> BuildResult<Crown> {
    let length = super::Stretch::of(rail, part);
    let (_, step) = sections(rail, &style());
    let radius = style().radius;
    let count = (length.length / step).round() as u32;
    let lamps: Vec<Lamp> = (0..count)
        .map(|k| {
            let s = length.from + step * (k as f32 + 0.5);
            let at = rail.position(s) + rail.frame(s).2 * (radius - 0.05);
            Lamp { s, at, bright: 1.0 }
        })
        .collect();
    let light = [1.62, 1.08, 0.60, 0.0035];
    let none = |_: &mut Standing<'_>| {};
    let mut laid = lay(
        scene,
        ctx,
        rail,
        part,
        Make {
            paint: [0.070, 0.098, 0.084],
            rust: 0.65,
            light,
            ends: [super::YELLOW, [0.055, 0.026, 0.014]],
            lamps,
            let_in: true,
            own: RUNS_WGSL,
            told: [0.0; 4],
            fittings: &none,
        },
    )?;
    let common = super::common([[0.0; 3]; 2]);
    let mut lit = |scene: &mut Scene, mesh: MeshData, material: ShaderMaterial, s: f32, name| {
        let (slots, many) = super::within_reach(&laid.lamps, s, s);
        let mut material = material
            .with_uniform(1, light)
            .with_uniform(2, [many as f32, 0.0, 0.0, 0.0])
            .with_uniform(3, [-1e3, 1e3, 0.0, 0.0])
            .with_double_sided(true);
        for (slot, k) in slots[..many].iter().enumerate() {
            let lamp = laid.lamps[usize::from(*k)];
            material.uniforms[8 + slot] = [lamp.at.x, lamp.at.y, lamp.at.z, lamp.bright];
        }
        let node = super::put(scene, mesh, material, name);
        laid.add(node, s);
    };

    // Drops, and the rings they make, a section at a time.
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]];
    for k in 0..count {
        let from = length.from + step * k as f32;
        let middle = from + step * 0.5;
        let (mut drops, mut rings) = (Batch::new(), Batch::new());
        for d in 0..(step * DROPS) as u32 {
            let own = |n: u32| hash1(k * 64 + d, n);
            let s = from + step * (d as f32 + own(61)) / (step * DROPS).floor();
            let (_, right, up) = rail.frame(s);
            let phi = (own(62) - 0.5) * 0.46;
            let at = rail.position(s) + (up * phi.cos() + right * phi.sin()) * (radius - 0.004);
            let numbers = Vec3::new(own(63) - 0.5, own(64) - 0.5, own(65) - 0.5);
            let numbers = numbers.normalize_or(Vec3::X);
            drops.quad_n([at; 4], corners, [numbers; 4], numbers);
            rings.quad_n([at; 4], corners, [numbers; 4], numbers);
        }
        let a = rail.tangent(middle);
        for (batch, text, name) in [
            (rings, RING_WGSL, "iron-rings"),
            (drops, DROP_WGSL, "iron-drops"),
        ] {
            let text = format!("{BINDINGS_WGSL}{common}{FALLS_WGSL}{text}");
            let material = ShaderMaterial::new(text)
                .with_uniform(5, [a.x, a.y, a.z, step])
                .with_depth_write(false)
                .transparent();
            for mesh in batch.finish() {
                lit(scene, mesh, material.clone(), middle, name);
            }
        }
    }

    // The plate, on the outside of the bend.
    let sheet = ctx.assets.texture("links/ride_maker.webp", TexKind::Data)?;
    let sheet = register(scene, &sheet);
    let s = length.from + step * PLATE.0;
    let side = if rail.turn(s) > 0.0 { -1.0 } else { 1.0 };
    let cast = ShaderMaterial::from_fragment(format!("{common}{CAST_WGSL}"))
        .with_uniform(0, [0.0; 4])
        .with_texture(0, sheet);
    lit(scene, plate(rail, s, side), cast, s, "maker-plate");
    Ok(Crown {
        laid,
        rail: rail.clone(),
    })
}

/// The plate's face, bent with the wall and a finger off it, and its edge.
fn plate(rail: &Rail, middle: f32, side: f32) -> MeshData {
    const CUTS: (u32, u32) = (12, 8);
    let radius = style().radius;
    let mut batch = Batch::new();
    let on = |u: f32, v: f32, off: f32| {
        // It is read from the left to the right, whichever wall it is on.
        let s = middle - side * (2.0 * u - 1.0) * HALF.x;
        let phi = side * (PLATE.1 + (1.0 - 2.0 * v) * HALF.y / radius);
        let (_, right, up) = rail.frame(s);
        let out = right * phi.sin() - up * phi.cos();
        (rail.position(s) + out * (radius - off), -out)
    };
    for j in 0..CUTS.1 {
        for i in 0..CUTS.0 {
            let c = [(i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j)].map(|(i, j)| {
                let (u, v) = (i as f32 / CUTS.0 as f32, j as f32 / CUTS.1 as f32);
                let (p, n) = on(u, v, 0.016);
                (p, [u, v], n)
            });
            batch.quad_n(c.map(|c| c.0), c.map(|c| c.1), c.map(|c| c.2), c[0].2);
        }
    }
    batch.finish().pop().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lamp_is_on_while_the_rider_is_under_it_and_out_when_he_is_gone() {
        assert_eq!(catches(COMES_ON + 0.1), 0.0);
        assert!((catches(3.0) - 1.0).abs() < 1e-6);
        assert!((catches(0.0) - 1.0).abs() < 1e-6);
        assert_eq!(catches(-GOES_OUT - 1.3), 0.0);
    }
}
