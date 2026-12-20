//! What something throws up when it falls into the ceiling: a crown of clear water that tears into
//! jets and drops, the rings that run out from under it, the column that shoots up after it, and
//! the foam that is left. All of it hangs down and falls back up.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::foam::{CELL_WGSL, FOAM_WGSL, WHITE_WGSL};
use super::fx::{self, quad, reach};
use super::geo::{self, hash};
use super::liquid::{self, Clear, Film};
use super::{HIGH, SPRAY, Set, wet};

/// How long the rings and the foam are seen.
pub(super) const RINGS: f32 = 4.2;
/// How many splashes there can be at once.
pub(super) const MOST: u32 = 4;
/// How many more there are for what comes up after something heavy.
const AFTER: u32 = 2;
/// How far out the rings are followed.
const WIDE: f32 = 1.9;

/// Uniforms: 0 = (age in seconds, how hard it hit, seed, 0). The node lies in the water over the
/// spot; `-Y` is out of it.
const RINGS_WGSL: &str = r#"
struct RingOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    // Metres from the middle.
    @location(1) at: vec2<f32>,
};
// A packet of waves `wave` long that has run out to `front`.
fn train(r: f32, front: f32, wave: f32, wide: f32) -> f32 {
    let x = r - front;
    return sin(x * 6.2831853 / wave) * exp(-x * x / (wide * wide));
}
// How far the water hangs down at `q`.
fn swell(q: vec2<f32>) -> f32 {
    let t = model.custom[0].x;
    let hard = model.custom[0].y;
    let seed = model.custom[0].z;
    let a = atan2(q.y, q.x);
    let r = length(q) * (1.0 + 0.03 * sin(a * 3.0 + seed * 40.0) + 0.018 * sin(a * 5.0 - seed * 23.0));
    let thin = 1.0 / (0.6 + 1.8 * r);
    var h = 0.0135 * exp(-0.6 * t) * train(r, 0.1 + 0.56 * t, 0.21, 0.1 + 0.13 * t) * thin;
    h += 0.0055 * exp(-0.8 * t) * train(r, 0.05 + 0.34 * t, 0.115, 0.07 + 0.07 * t) * thin;
    // The hollow it goes in by, and the heap that fills it.
    h += exp(-r * r / (0.03 * (0.5 + hard))) * (0.05 * smoothstep(0.22, 0.4, t) * exp(-3.2 * max(t - 0.4, 0.0)) - 0.09 * smoothstep(0.0, 0.05, t) * smoothstep(0.34, 0.16, t));
    h *= hard;
    // Where the drops come home.
    for (var k = 0; k < 6; k++) {
        let s = f32(k) * 3.7 + seed * 19.0;
        let late = t - 0.32 - 0.5 * hash11(s) * hard;
        if (late > 0.0) {
            let b = 6.2831853 * hash11(s + 1.0);
            let spot = vec2<f32>(cos(b), sin(b)) * (0.2 + 0.62 * hash11(s + 2.0)) * hard;
            h += 0.0021 * exp(-1.9 * late) * train(length(q - spot), 0.3 * late, 0.075, 0.03 + 0.05 * late);
        }
    }
    return h;
}
// Where the foam was before it drifted apart, and how much of it there is: a torn wreath where the
// crown stood, then what the column churns up in the middle; threads of it are left.
fn much(d: vec2<f32>) -> f32 {
    let t = model.custom[0].x;
    let hard = model.custom[0].y;
    let seed = model.custom[0].z;
    let q = d * (0.8 + 0.3 * t);
    let torn = cell(d * 7.0 + seed * 30.0) * 0.6 + cell(d * 17.0 - seed * 12.0) * 0.4;
    let r = length(q) + 0.16 * (torn - 0.5);
    let foot = (0.06 + 0.25 * sqrt(clamp(t / 0.6, 0.0, 1.0)) + 0.05 * t) * (0.45 + 0.55 * hard);
    let off = (r - foot) / (0.05 + 0.045 * t);
    let wreath = 1.1 * exp(-off * off) * exp(-0.55 * t);
    let heart = 1.15 * smoothstep(0.5, 0.8, t) * exp(-0.55 * max(t - 0.8, 0.0)) * smoothstep(1.15 * foot, 0.2 * foot, r);
    let lace = smoothstep(0.30, 0.62, torn + 0.25 * exp(-0.9 * t));
    return max(wreath, heart) * min(hard * 1.4, 1.0) * smoothstep(0.02, 0.10, t) * lace * smoothstep(4.2, 2.6, t);
}
@vertex
fn vs_main(v: VertIn) -> RingOut {
    let centre = model.world[3].xyz;
    let q = vec2<f32>(v.pos.x, v.pos.z);
    var out: RingOut;
    out.world_pos = centre + vec3<f32>(q.x, -0.012 - max(swell(q), -0.01), q.y);
    out.at = q;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: RingOut) -> @location(0) vec4<f32> {
    let see = normalize(scene.camera_pos.xyz - in.world_pos);
    let p = in.world_pos;
    let t = model.custom[0].x;
    let hard = model.custom[0].y;
    let seed = model.custom[0].z;
    let q = in.at;
    let r = length(q);
    // The water no ring has come to yet.
    if (r > min(0.32 + 0.85 * t, 1.85)) { discard; }
    let e = 0.008;
    let slope = vec2<f32>(
        swell(q + vec2<f32>(e, 0.0)) - swell(q - vec2<f32>(e, 0.0)),
        swell(q + vec2<f32>(0.0, e)) - swell(q - vec2<f32>(0.0, e))) / (2.0 * e);
    let fade = smoothstep(1.85, 1.4, r) * smoothstep(0.0, 0.06, t);
    let n = normalize(vec3<f32>(-slope.x, -1.0, -slope.y));
    let tilt = length(slope);
    let bent = around(p, reflect(-see, n));
    let level = around(p, reflect(-see, vec3<f32>(0.0, -1.0, 0.0)));
    // A ring shows by what it mirrors against what the still water does: bright on one side,
    // dark on the other.
    let much_tilt = smoothstep(0.0, 0.35, tilt) * fade;
    let more = max(bent - level * 0.9, vec3<f32>(0.0)) * (0.5 + mirrored(n, see)) + lit(p, n) * 0.035;
    let foot = (0.06 + 0.25 * sqrt(clamp(t / 0.6, 0.0, 1.0))) * (0.45 + 0.55 * hard);
    let hollow = 0.45 * exp(-r * r / (foot * foot * 0.6)) * smoothstep(0.02, 0.08, t) * smoothstep(0.5, 0.25, t);
    let wet = clear(more * much_tilt, 0.26 * much_tilt + hollow);
    let drift = q / (0.8 + 0.3 * t) + 0.012 * sin(q.yx * 19.0 + vec2<f32>(t * 0.7 + seed * 9.0, -t * 0.6));
    let raft = foam(drift, seed, p, see);
    let body = mix(wet.a, 1.0, raft.a);
    return vec4<f32>(mix(wet.rgb * wet.a, raft.rgb, raft.a) / max(body, 1e-3), body);
}
"#;

fn shader(body: &str) -> ShaderMaterial {
    let [r, g, b] = SPRAY;
    ShaderMaterial::new(wet::head() + CELL_WGSL + WHITE_WGSL + FOAM_WGSL + body)
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, [r, g, b, 1.0])
}

/// What stood for the crown of one splash when the hall was baked. It is never seen.
pub(super) fn crown(set: &mut Set<'_, '_>, index: u32) -> NodeId {
    let mut mesh = geo::empty();
    for k in 0..64 {
        let a = hash(k * 3 + index * 211) * TAU;
        let out = 0.15 + 0.85 * hash(k * 3 + 1 + index * 211);
        let down = -(0.25 + 0.75 * hash(k * 3 + 2 + index * 211)) * (1.15 - 0.4 * out);
        let way = Vec3::new(a.cos() * out, down, a.sin() * out);
        quad(&mut mesh, [way, way], k as f32 * 0.37);
    }
    let base = mesh.vertices.len() as u16;
    const ROUND: u16 = 56;
    const TALL: u16 = 5;
    for j in 0..=TALL {
        for i in 0..=ROUND {
            let a = f32::from(i) / f32::from(ROUND);
            let (sin, cos) = (a * TAU).sin_cos();
            mesh.vertices.push(Vertex::new(
                [cos * 0.4, -0.4, sin * 0.4],
                [0.0, 1.0, 0.0],
                [3.0 + a, f32::from(j) / f32::from(TALL)],
            ));
        }
    }
    for j in 0..TALL {
        for i in 0..ROUND {
            let a = base + j * (ROUND + 1) + i;
            let (b, c, d) = (a + 1, a + ROUND + 1, a + ROUND + 2);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    let node = fx::add(set, mesh, fx::stand_in(), SPRAY, "splash-stood");
    set.scene.set_visible(node, false);
    node
}

/// Every splash there can be at once, hidden until something falls into the water.
pub(super) fn build(scene: &mut Scene, clear: &Clear) -> Vec<(Film, NodeId)> {
    let frames = liquid::crown::film();
    (0..MOST + AFTER)
        .map(|_| {
            let crown = clear.film(scene, frames.clone(), "splash", 2.3);
            scene.set_visible(crown.node, false);
            (crown, rings(scene))
        })
        .collect()
}

/// The rings, the column and the foam of one splash. They are no part of the baked hall.
fn rings(scene: &mut Scene) -> NodeId {
    let mut mesh = geo::empty();
    const ROUND: u16 = 56;
    const OUT: u16 = 34;
    let mut sheet = |(round, long): (u16, u16), f: &dyn Fn(f32, f32) -> (Vec3, [f32; 2])| {
        let base = mesh.vertices.len() as u16;
        for j in 0..=long {
            for i in 0..=round {
                let (p, uv) = f(
                    f32::from(i) / f32::from(round),
                    f32::from(j) / f32::from(long),
                );
                mesh.vertices
                    .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], uv));
            }
        }
        for j in 0..long {
            for i in 0..round {
                let a = base + j * (round + 1) + i;
                let (b, c, d) = (a + 1, a + round + 1, a + round + 2);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    };
    sheet((ROUND, OUT), &|a, b| {
        let (sin, cos) = (a * TAU).sin_cos();
        // Closer together in the middle, where the waves are short.
        let r = WIDE * b.powf(1.35);
        (Vec3::new(cos * r, 0.0, sin * r), [a, b])
    });
    reach(&mut mesh, Vec3::new(WIDE, 0.7, WIDE));
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader(RINGS_WGSL))
            .with_name("splash-rings")
            .with_position(Vec3::Y * HIGH)
            .with_cast_shadow(false)
            .with_pickable(false),
    );
    scene.set_visible(node, false);
    node
}
