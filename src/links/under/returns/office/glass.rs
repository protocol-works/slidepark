//! The long pane in the wall of the slide, the light of the office on the rest of the tube, and
//! the glass of its door.

use relic::prelude::*;

use super::super::cut;
use super::super::door::{FOOT, bent, skin};
use super::super::stretch::{
    Finish, PLACE_WGSL, Stretch, THROUGH_THE_WALL_WGSL, clear, fixture, put, unbolt,
};
use super::{GAP, GLASS, HIGH, middle};
use crate::interact::kit::Parts;
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;

/// Panes side by side.
const PANES: u32 = 3;
/// What the tube has on its wall that would cross the glass.
const SEAMS: [&str; 6] = [
    "tube-trim",
    "tube-heads",
    "tube-ribs",
    "tube-flanges",
    "tube-lips",
    "tube-couplings",
];

/// Old glass: what lies on it and what stands in it, over whatever is behind. `uv` = metres right
/// and up. Uniform 5 = the middle and half size of the pane, 6 = `x` is 1 for wired glass.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let look = normalize(in.world_pos - scene.camera_pos.xyz);
    var n = normalize(in.world_normal);
    if (dot(n, look) > 0.0) { n = -n; }
    let q = in.uv;
    let wired = model.custom[6].x;
    let away = model.custom[5].zw - abs(q - model.custom[5].xy);
    let rim = min(away.x, away.y);
    // Dust that has gathered in the corners, run down in the wet and been wiped by a sleeve.
    let runs = noise2(vec2<f32>(q.x * 26.0, q.y * 1.7)) * noise2(vec2<f32>(q.x * 7.0 + 4.0, q.y * 0.6));
    let specks = smoothstep(0.74, 0.90, noise2(q * 150.0));
    let arc = length(q - vec2<f32>(round(q.x / 1.8) * 1.8 + 0.3, 0.2));
    let wiped = smoothstep(0.10, 0.0, abs(arc - 0.72)) * smoothstep(0.4, 0.7, noise2(vec2<f32>(arc * 90.0, 2.0)));
    var dirt = 0.015 + 0.10 * runs + 0.05 * specks + 0.05 * wiped + 0.30 * exp(-max(rim, 0.0) / 0.035) * noise2(q * 34.0);
    // Drops thrown up by the slide, along the foot.
    let cell = floor(q * 46.0);
    let drop = length(fract(q * 46.0) - 0.5 - 0.5 * (hash22(cell) - 0.5));
    let wet = step(0.965 - 0.30 * smoothstep(0.5, 0.8, noise2(q * vec2<f32>(1.3, 2.0))), hash21(cell + 9.0)) * smoothstep(0.50, 0.0, q.y) * (1.0 - wired);
    let bead = wet * smoothstep(0.26, 0.18, drop);
    dirt *= 1.0 - bead;
    let dust = vec3<f32>(0.50, 0.50, 0.36) * light_at(in.world_pos, n) * 0.30;
    let wave = (noise2(q * vec2<f32>(1.6, 4.0)) - 0.5) * 0.05 * (1.0 + 2.0 * wired);
    let facing = max(dot(n, -look), 0.0);
    let fresnel = 0.025 + 0.80 * pow(1.0 - facing, 5.0);
    let seen = light_at(in.world_pos, reflect(look, normalize(n + vec3<f32>(wave, -wave, wave)))) * 0.75;
    var cover = clamp(dirt + fresnel, 0.0, 0.96);
    var color = (dust * dirt + seen * fresnel) / max(dirt + fresnel, 0.001);
    color += vec3<f32>(0.9, 0.9, 0.7) * bead * smoothstep(0.16, 0.02, length(fract(q * 46.0) - vec2<f32>(0.42, 0.62))) * 0.35;
    cover = max(cover, bead * 0.16);
    if (wired > 0.5) {
        let grid = abs(fract(q / 0.0127) - 0.5) * 0.0127;
        let pixel = max(fwidth(q.x), fwidth(q.y));
        let wire = (1.0 - smoothstep(0.0006, 0.0006 + pixel, min(grid.x, grid.y))) * clamp(0.0024 / pixel, 0.15, 1.0);
        color = mix(color, vec3<f32>(0.03, 0.03, 0.025), wire * 0.8);
        cover = max(max(cover, 0.22), wire * 0.85);
    }
    return vec4<f32>(color, cover);
}
"#;

/// The light out of it on the rest of the tube: from three places on the glass, uniforms 5 to 7.
/// Uniform 0 = its colour and how much.
const GLOW_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    var sum = 0.0;
    for (var i = 5; i < 8; i++) {
        let way = model.custom[i].xyz - in.world_pos;
        let far = dot(way, way);
        sum += max(dot(n, way / sqrt(far)), 0.0) / (far + 0.35);
    }
    let stain = 0.75 + 0.35 * noise2(in.uv * vec2<f32>(9.0, 31.4) + 40.0);
    let edge = smoothstep(0.0, 1.2, model.custom[7].w - abs(in.uv.x - model.custom[6].w));
    return vec4<f32>(model.custom[0].rgb * sum * model.custom[0].w * stain * edge, 1.0);
}
"#;

/// The glass of a pane in the wall `stretch`, with its middle and half size in metres on the wall.
pub(in super::super) fn pane(
    stretch: &Stretch,
    lamps: [f32; 4],
    (middle, half): (Vec2, Vec2),
    wired: bool,
) -> ShaderMaterial {
    let text = format!("{COMMON_WGSL}{PLACE_WGSL}{THROUGH_THE_WALL_WGSL}{PANE_WGSL}");
    stretch
        .tell(ShaderMaterial::from_fragment(text))
        .with_uniform(4, lamps)
        .with_uniform(5, [middle.x, middle.y, half.x, half.y])
        .with_uniform(6, [f32::from(wired), 0.0, 0.0, 0.0])
        .transparent()
        .with_double_sided(true)
}

/// Opens the wall before the door at `s` on `side` and puts glass in it, for the `k`th time.
pub(in super::super) fn glaze(
    scene: &mut Scene,
    rail: &Rail,
    s: f32,
    side: f32,
    lamps: [f32; 4],
    k: usize,
) {
    let at = middle(s);
    let stretch = Stretch::about(rail, at);
    let (low, high) = HIGH;
    let half = GLASS * 0.5;
    // The seams of the tube stop at the frame.
    let gap = Stretch {
        from: at - half,
        length: GLASS + GAP + 0.48,
        ..stretch
    };
    let glazed = |phi: f32| {
        let y = (side * phi - FOOT) * stretch.radius;
        (low - 0.22..high + 0.03).contains(&y)
    };
    clear(scene, rail, &gap, &SEAMS, |phi| !glazed(phi));
    unbolt(scene, rail, &gap, |phi| !glazed(phi));

    let paint = fixture(
        &stretch,
        (THROUGH_THE_WALL_WGSL, lamps),
        0x66746a,
        Finish::Paint(0.35),
    );
    let mut add = |parts: Parts, material: ShaderMaterial, name: &str| {
        put(scene, bent(&parts.mesh(), rail, at, side), material, name);
    };
    let mut bars = Parts::new();
    for i in 0..=PANES {
        let x = -half + GLASS * i as f32 / PANES as f32;
        let wide = if i == 0 || i == PANES { 0.055 } else { 0.034 };
        bars.block(
            Vec3::new(wide, high - low, 0.062),
            0.004,
            Vec3::new(x, (low + high) * 0.5, 0.017),
            Quat::IDENTITY,
        );
    }
    add(bars, paint.clone(), "office-frame");
    for (y, tall) in [(low, 0.075), (high, 0.055)] {
        let mut bar = Parts::new();
        bar.block(
            Vec3::new(GLASS + 0.055, tall, 0.070),
            0.005,
            Vec3::new(0.0, y, 0.019),
            Quat::IDENTITY,
        );
        add(bar, paint.clone(), "office-frame");
    }
    let mut glass = Parts::new();
    glass.sheet(1, 1, |u, v| {
        let p = Vec2::new(GLASS * (u - 0.5), low + (high - low) * v);
        (p.extend(0.020), p.to_array())
    });
    let size = (
        Vec2::new(0.0, (low + high) * 0.5),
        Vec2::new(half, (high - low) * 0.5),
    );
    add(glass, pane(&stretch, lamps, size, false), "office-glass");

    // Nearer, the lamp throws more of its light out here.
    let much = [0.10, 0.18, 0.34][k.min(2)];
    let mut glow = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{GLOW_WGSL}"))
        .with_uniform(0, [0.80, 0.80, 0.40, much])
        .additive()
        .with_double_sided(true);
    let reach = half + 2.2;
    for (i, off) in [-0.34_f32, 0.0, 0.34].into_iter().enumerate() {
        let here = Stretch::about(rail, at + off * GLASS);
        let p = here.spot(0.0, side * 1.85, here.radius + 0.05);
        let told = [0.0, at, reach][i];
        glow = glow.with_uniform(5 + i, [p.x, p.y, p.z, told]);
    }
    put(scene, skin(rail, at, reach), glow, "office-glow");
    let hole = (Vec2::new(-half, low), Vec2::new(half, high));
    cut::open(scene, rail, at, side, hole);
}
