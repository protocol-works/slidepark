//! The window from the plant room into the long pool: a hole through both walls, a steel ring
//! bolted round it on either side, and glass as thick as a hand. What is seen through it is the
//! pool itself; the shaders of the pool lay the water between it and the window over it.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{Hole, Sheet};
use super::plant::ROOM;
use super::skin::{self, places};
use super::water::CAUSTIC_WGSL;
use super::{Baths, POOL_X, WATER_Y, sun_dir};
use crate::interact::kit::Parts;

/// Its middle, in the plane of the pool's wall, and the radius of the glass.
pub(super) const MIDDLE: Vec3 = Vec3::new(POOL_X, -0.93, -1.4);
pub(super) const RADIUS: f32 = 0.42;
/// Where the light that comes through it seems to come from, out in the pool.
pub(super) const SOURCE: Vec3 = Vec3::new(1.75, -0.58, -1.28);

/// Where the shader of the net has the shadow of what swims by: height and `z` in the plane of the
/// glass, half its length, and how dark it is; and the level of the pool.
pub(super) const SHADOW: usize = 0;
pub(super) const STATE: usize = 1;

/// The hole in a wall across `x` whose own `u` is `side` times `z`.
pub(super) fn hole(side: f32) -> Hole {
    Hole::Round {
        centre: Vec2::new(side * MIDDLE.z, MIDDLE.y),
        radius: RADIUS,
    }
}

/// What the shaders have to know of it.
pub(super) fn facts() -> String {
    [
        places(
            "WINDOW",
            &[
                [MIDDLE.x, MIDDLE.y, MIDDLE.z, RADIUS],
                [SOURCE.x, SOURCE.y, SOURCE.z, ROOM.0.0],
            ],
        ),
        THROUGH_WGSL.to_owned(),
    ]
    .concat()
}

const THROUGH_WGSL: &str = r#"
// How much water is between an eye in the plant room and `p`, in metres; none for any other eye.
// `level` is how high the pool stands.
fn water_between(p: vec3<f32>, level: f32) -> f32 {
    let eye = scene.camera_pos.xyz;
    if (eye.x < WINDOW[0].x + 0.05 || eye.y > -0.25 || p.x > WINDOW[0].x + 0.01) { return 0.0; }
    let way = p - eye;
    let k0 = (WINDOW[0].x - eye.x) / way.x;
    var k1 = 1.0;
    // What is above the surface is seen through the water below it only.
    let at = eye.y + way.y * k0;
    if (at > level && p.y > level) { return 0.0; }
    if (p.y > level) { k1 = clamp((level - eye.y) / way.y, k0, 1.0); }
    var source_ = k0;
    if (at > level) { source_ = clamp((level - eye.y) / way.y, k0, 1.0); }
    return max(k1 - source_, 0.0) * length(way);
}
// The colour of that water at `p`, and how much of what is behind it is hidden. Red goes first, so
// what is far away is blue-green whatever its own colour was.
fn pool_haze(p: vec3<f32>, through: f32, today: f32) -> vec4<f32> {
    let high = smoothstep(-2.4, -0.3, p.y);
    let colour = mix(vec3<f32>(0.016, 0.120, 0.128), vec3<f32>(0.075, 0.375, 0.350), high) * mix(1.45, 1.0, today);
    return vec4<f32>(colour, 1.0 - exp(-through * mix(0.13, 0.27, today)));
}
"#;

/// The light the swell sends through the window, as a film that takes away what does not come: so
/// nothing is lit that the lamps and the bake have left in the shade.
const NET_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let source_ = WINDOW[1].xyz;
    let way = p - source_;
    let t = scene.time.x;
    let state = model.custom[1];
    // Where the ray from out there comes through the glass.
    let q = way.yz / max(way.x, 0.05);
    let at = source_.yz + q * (WINDOW[1].w - source_.x);
    let off = length(at - WINDOW[0].yz);
    let inside_ = smoothstep(WINDOW[0].w + 0.14, WINDOW[0].w - 0.10, off);
    let facing = smoothstep(0.0, 0.35, -dot(n, normalize(way)));
    // Fine on what is near, broad on what is far, and slow.
    let broad = caustic(q * 11.5 + vec2<f32>(0.0, t * 0.015), t * 0.66, 1.25);
    let fine = caustic(q * 27.0 + 7.0, t * 0.9, 0.8);
    let net = broad * mix(0.72, 1.28, smoothstep(0.5, 1.6, fine));
    var lets = clamp(0.10 + 0.50 * net * sqrt(net), 0.0, 1.0);
    // Something goes by outside.
    let shade = model.custom[0];
    let s = (at - shade.xy) / vec2<f32>(shade.z * 0.42, shade.z);
    lets *= 1.0 - shade.w * smoothstep(1.35, 0.55, length(s));
    let beam = inside_ * facing;
    // Round about, where it only comes from the walls, it all breathes a little.
    let breath = 0.88 + 0.12 * sin(t * 0.41 + dot(p, vec3<f32>(0.5, 0.9, 0.7)));
    let keeps = mix(breath, lets, beam * state.y);
    return vec4<f32>(0.0, 0.0, 0.0, 1.0 - keeps);
}
"#;

/// The light itself on its way through the room, where there is dust in the air: the same net as
/// [`NET_WGSL`] throws, all the way from the glass. Drawn on the hull of the beam.
const BEAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let eye = scene.camera_pos.xyz;
    let tip = WINDOW[1].xyz;
    let state = model.custom[1];
    let axis = normalize(WINDOW[0].xyz - tip);
    let cone = cos(atan(WINDOW[0].w / (WINDOW[1].w - tip.x)));
    let inside_ = dot(normalize(eye - tip), axis) > cone && eye.x > WINDOW[1].w;
    // Once for every ray: where it goes in, or from the eye if that is in it.
    if (inside_ == front) { discard; }
    let d = normalize(p - eye);
    var near = 0.0;
    var far = length(p - eye);
    if (!inside_) {
        // On through the cone to where it comes out, or to the wall.
        near = far;
        let o = eye - tip;
        let k = cone * cone;
        let a = dot(d, axis) * dot(d, axis) - k;
        let b = dot(o, axis) * dot(d, axis) - k * dot(o, d);
        let c = dot(o, axis) * dot(o, axis) - k * dot(o, o);
        let root = sqrt(max(b * b - a * c, 0.0));
        let s0 = (-b - root) / a;
        let s1 = (-b + root) / a;
        far = max(s0, s1);
        if (far < near + 0.001) { far = near + 6.0; }
        if (abs(d.x) > 1e-3) { far = min(far, max((select(WINDOW[1].w, 7.2, d.x > 0.0) - eye.x) / d.x, near)); }
    }
    if (d.y < -1e-3) { far = min(far, max((-2.55 - eye.y) / d.y, near)); }
    let t = scene.time.x;
    let shade = model.custom[0];
    let go = (far - near) / 10.0;
    var sum = 0.0;
    for (var i = 0; i < 10; i++) {
        let q = eye + d * (near + go * (f32(i) + 0.5));
        let way = q - tip;
        let r = way.yz / max(way.x, 0.05);
        let at = tip.yz + r * (WINDOW[1].w - tip.x);
        let off = length(at - WINDOW[0].yz) / WINDOW[0].w;
        let net = caustic(r * 11.5 + vec2<f32>(0.0, t * 0.015), t * 0.66, 1.25);
        let s = (at - shade.xy) / vec2<f32>(shade.z * 0.42, shade.z);
        let by = 1.0 - shade.w * smoothstep(1.35, 0.55, length(s));
        // It spreads, and the glow of the edge is soft.
        let wide = (way.x / (WINDOW[1].w - tip.x));
        sum += max(net - 0.45, 0.06) * smoothstep(1.0, 0.80, off) * by / (wide * wide);
    }
    let dust = 0.75 + 0.5 * noise(p.zy * 2.1 + vec2<f32>(t * 0.05, -t * 0.02));
    // Along it one looks at what is bright behind it, not at the dust.
    // Who stands in it and looks at the window sees none of it, or the ring would cut it off.
    let against = -dot(d, axis);
    let into = select(0.85 * smoothstep(0.50, 0.92, against), smoothstep(0.10, 0.55, against), inside_);
    let glow = sum * go * dust * state.y * model.custom[2].x * (1.0 - into);
    return vec4<f32>(vec3<f32>(0.34, 0.86, 0.80), clamp(glow, 0.0, 0.7));
}
"#;

/// The glass from the room's side: what the sun does in the water behind it, the reflex of the room,
/// and thirty years of breath and lime round its edge.
const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let eye = scene.camera_pos.xyz;
    let d = normalize(p - eye);
    let t = scene.time.x;
    let state = model.custom[1];
    let off = length(p.yz - WINDOW[0].yz) / WINDOW[0].w;
    let turn = atan2(p.y - WINDOW[0].y, p.z - WINDOW[0].z);
    let facing = abs(d.x);
    let fresnel = 0.03 + 0.6 * pow(1.0 - facing, 4.0);
    var add = vec3<f32>(0.0);
    var a = 0.0;
    var coat_ = vec3<f32>(0.0);
    if (d.x < 0.0) {
        // Shafts: the sun comes through the waves in sheets that lean with it and drift.
        let sun = normalize(model.custom[2].xyz);
        let level = state.x;
        var far = min((p.x + 3.0) / max(-d.x, 0.05), 7.0);
        if (d.z > 0.0) { far = min(far, (2.4 - p.z) / d.z); } else { far = min(far, (-9.6 - p.z) / min(d.z, -1e-3)); }
        var sum = 0.0;
        for (var i = 0; i < 9; i++) {
            let s = far * (f32(i) + 0.5) / 9.0;
            let q = p + d * s;
            let depth = level - q.y;
            if (depth < 0.0) { continue; }
            let top = q.xz + sun.xz * (depth / sun.y);
            let net = max(caustic(top * 1.25, t * 0.7, 1.0) - 0.95, 0.0);
            sum += net * exp(-s * 0.36 - depth * 0.55);
        }
        add += vec3<f32>(0.42, 0.92, 0.84) * sum * far / 9.0 * 0.27 * step(-1.6, level);
        // Glass this thick is green.
        coat_ = vec3<f32>(0.02, 0.10, 0.08);
        a = 0.10 + 0.22 * smoothstep(0.5, 1.0, 1.0 - facing);
    } else {
        // From the pool it is a dark eye in the wall; in 1988 somebody has the light on behind it.
        let lamp = exp(-dot(p.yz - WINDOW[0].yz - vec2<f32>(0.16, 0.10), p.yz - WINDOW[0].yz - vec2<f32>(0.16, 0.10)) / 0.06);
        coat_ = mix(vec3<f32>(0.008, 0.022, 0.021), vec3<f32>(0.62, 0.50, 0.27) * (0.45 + 1.2 * lamp), model.custom[2].w);
        a = 0.97;
        add += vec3<f32>(0.10, 0.22, 0.20) * fresnel;
    }
    let ragged = 0.07 * (noise(vec2<f32>(turn * 4.0, 1.0)) - 0.5) + 0.04 * (noise(vec2<f32>(turn * 17.0, 4.0)) - 0.5);
    let rim = smoothstep(0.86, 1.0, off + ragged);
    // Lime has run down it from above, dust lies at its foot.
    let drip = smoothstep(0.62, 0.86, noise(vec2<f32>(p.z * 38.0, p.y * 1.2))) * smoothstep(-0.9, 0.9, (p.y - WINDOW[0].y) / WINDOW[0].w);
    let soil = clamp(rim * 0.82 + 0.10 * drip * (0.4 + off), 0.0, 0.92);
    let lime = vec3<f32>(0.055, 0.10, 0.085) * (0.6 + 0.8 * noise(p.yz * 90.0));
    coat_ = mix(coat_, lime, soil / max(soil + a, 1e-3));
    a = a + (1.0 - a) * soil;
    // The room mirrored in it, hardly there.
    add += vec3<f32>(0.020, 0.028, 0.026) * fresnel * (0.5 + model.custom[2].w * 12.0);
    a = max(a, 0.004);
    return vec4<f32>((coat_ * a + add) / a, a);
}
"#;

/// The tube through the walls: iron under thirty years of slime, with the swell's light at its wet
/// end. No lamp reaches it, for the one that stands for the window passes within a hand of it.
const TUBE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let t = scene.time.x;
    let state = model.custom[1];
    // From the pool to the glass.
    let k = clamp((p.x - WINDOW[0].x) / (WINDOW[1].w - WINDOW[0].x), 0.0, 1.0);
    let round_ = (p.yz - WINDOW[0].yz) / WINDOW[0].w;
    let turn = atan2(round_.x, round_.y);
    let along = vec2<f32>(turn * 2.6, k * 2.0);
    // Cast iron: scale, and slime where the light comes to.
    let rough_ = 0.6 * noise(along * 5.0) + 0.4 * noise(along * 17.0 + 3.0);
    var base = mix(vec3<f32>(0.040, 0.060, 0.052), vec3<f32>(0.075, 0.066, 0.046), smoothstep(0.45, 0.80, rough_));
    base = mix(base, vec3<f32>(0.026, 0.085, 0.050), (1.0 - k) * smoothstep(0.30, 0.65, noise(along * 3.0 + 9.0)));
    base *= 0.75 + 0.5 * rough_;
    // The light comes down: most of it lies on the foot of the tube, and little gets to the glass.
    let foot = 0.35 + 0.65 * smoothstep(0.5, -0.9, round_.x);
    let deep = mix(1.0, 0.22, smoothstep(0.0, 0.9, k));
    var net = 1.0;
    if (scene.camera_pos.x > WINDOW[0].x) {
        net = mix(1.0, 0.35 + 0.9 * caustic(vec2<f32>(turn * 0.55, k * 0.5), t * 0.7, 1.1), state.y);
    }
    let light = vec3<f32>(0.62, 1.55, 1.42) * foot * deep * net * mix(1.0, 1.5, model.custom[2].w);
    // A bead of cement against the glass.
    let bead = smoothstep(0.955, 0.985, k) * 0.5;
    return vec4<f32>(mix(base, vec3<f32>(0.10, 0.12, 0.11), bead) * (light + 0.06), 1.0);
}
"#;

/// Adds the rings, the glass and the light that the bake has from it.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    let inner = ROOM.0.0;
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let mut steel = Parts::new();
    let mut bolts = Parts::new();
    let at = |x: f32| MIDDLE.with_x(x);
    let r = RADIUS;
    // The tube through the walls, seen from inside it.
    let mut bore = Sheet::new();
    const ROUND: u32 = 56;
    bore.grid(ROUND, 2, |i, j| {
        let a = i as f32 / ROUND as f32 * TAU;
        let x = POOL_X + (inner - POOL_X) * j as f32 * 0.5;
        let out = Vec3::new(0.0, a.sin(), a.cos());
        (at(x) + out * r, -out, Vec2::new(a * r, x))
    });
    // A heavy ring on the room's side, with the one that holds the glass on it.
    steel.turned(
        &[
            (r, 0.0),
            (r + 0.145, 0.0),
            (r + 0.145, 0.016),
            (r + 0.139, 0.022),
            (r + 0.078, 0.022),
            (r + 0.074, 0.026),
            (r + 0.074, 0.040),
            (r + 0.066, 0.048),
            (r + 0.014, 0.048),
            (r + 0.003, 0.040),
            (r, 0.028),
            (r, 0.0),
        ],
        64,
        at(inner),
        along,
    );
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16.0 * TAU;
        let out = Vec3::new(0.0, a.sin(), a.cos());
        bolts.turned(
            &[(0.0155, 0.0), (0.0155, 0.010), (0.012, 0.014), (0.0, 0.015)],
            6,
            at(inner + 0.022) + out * (r + 0.110),
            along * Quat::from_rotation_y(a * 3.0),
        );
        if k % 2 == 0 {
            bolts.egg(
                Vec3::new(0.006, 0.009, 0.009),
                at(inner + 0.047) + out * (r + 0.040),
                Quat::IDENTITY,
            );
        }
    }
    // Inner brass clamping bezel ring framing the thick porthole glass.
    bolts.turned(
        &[
            (r + 0.002, 0.042),
            (r + 0.026, 0.042),
            (r + 0.026, 0.051),
            (r + 0.018, 0.055),
            (r + 0.004, 0.055),
            (r + 0.002, 0.048),
        ],
        64,
        at(inner),
        along,
    );
    // And a flat one in the tiles of the pool.
    let back = Quat::from_rotation_z(FRAC_PI_2);
    steel.turned(
        &[
            (r - 0.002, -0.004),
            (r + 0.070, -0.004),
            (r + 0.070, 0.005),
            (r + 0.066, 0.009),
            (r + 0.004, 0.009),
            (r - 0.002, 0.003),
        ],
        64,
        at(POOL_X),
        back,
    );
    let brass = baths.mats.brass;
    // Smooth: the light that comes through glances off the edge of the ring.
    let paint = baths.stuff.paint(0x7f8f86).with_normal_scale(0.12);
    baths.works("plant-bore", steel.mesh(), paint);
    baths.works("plant-bolts", bolts.mesh(), brass);
    let lining = ShaderMaterial::from_fragment(source(TUBE_WGSL))
        .with_uniform(STATE, [WATER_Y, 1.0, 0.0, 0.0]);
    baths.skin("plant-tube", bore, &lining);

    let mut glass = Sheet::new();
    glass.grid(40, 4, |i, j| {
        let a = i as f32 / 40.0 * TAU;
        let d = r * (j as f32 / 4.0).max(0.001);
        let p = at(inner - 0.035) + Vec3::new(0.0, a.sin(), a.cos()) * d;
        (p, Vec3::X, Vec2::new(p.z, p.y))
    });
    let sun = sun_dir();
    let shader = ShaderMaterial::from_fragment(source(GLASS_WGSL))
        .with_uniform(STATE, [WATER_Y, 1.0, 0.0, 0.0])
        .with_uniform(2, [sun.x, sun.y, sun.z, 0.0])
        .with_double_sided(true)
        .transparent();
    baths.skin("plant-glass", glass, &shader);
    beam(baths);

    // What the bake has from it: a round window's worth of daylight that has come through water.
    let from = at(inner + 0.02);
    baths.baked.rects.push(RectAreaLight::look_at(
        from,
        from + Vec3::new(1.0, -0.16, 0.0),
        0x7fe0d6,
        13.0,
        RADIUS * 1.75,
        RADIUS * 1.75,
    ));
}

/// The hull of the light's way through the room: a cone from the glass to the wall across.
fn beam(baths: &mut Baths<'_, '_>) {
    let axis = (MIDDLE - SOURCE).normalize_or(Vec3::X);
    let (side, up) = axis.any_orthonormal_pair();
    let spread = RADIUS / (ROOM.0.0 - SOURCE.x);
    let mut hull = Sheet::new();
    hull.grid(40, 12, |i, j| {
        let a = i as f32 / 40.0 * TAU;
        let out = side * a.cos() + up * a.sin();
        let way = axis + out * spread;
        let (x0, x1) = (ROOM.0.0 + 0.004, ROOM.0.1 - 0.02);
        let far = (x0 + (x1 - x0) * j as f32 / 12.0 - SOURCE.x) / way.x;
        let p = SOURCE + way * far;
        (
            p,
            (out - axis * spread).normalize_or(out),
            Vec2::new(a, far),
        )
    });
    let shader = ShaderMaterial::from_fragment(source(BEAM_WGSL))
        .with_uniform(SHADOW, [0.0, 0.0, 0.5, 0.0])
        .with_uniform(STATE, [WATER_Y, 1.0, 0.0, 0.0])
        .with_uniform(2, [0.30, 0.0, 0.0, 0.0])
        .with_double_sided(true)
        .transparent();
    baths.skin("plant-beam", hull, &shader);
}

fn source(own: &str) -> String {
    [skin::NOISE_WGSL, CAUSTIC_WGSL, &facts(), own].concat()
}

/// The film of the moving light over `sheet`.
pub(super) fn net(baths: &mut Baths<'_, '_>, sheet: &Sheet) {
    let shader = ShaderMaterial::from_fragment(source(NET_WGSL))
        .with_uniform(SHADOW, [0.0, 0.0, 0.5, 0.0])
        .with_uniform(STATE, [WATER_Y, 1.0, 0.0, 0.0])
        .transparent();
    baths.skin("plant-net", sheet.lifted(0.003), &shader);
}
