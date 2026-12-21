//! What the bucket throws at the ceiling: the film of the water on its way up, and the wash it
//! makes of itself up there, which runs out over the water on all sides with a white lip and
//! leaves foam behind. Neither is there while the hall is baked.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::boat::BOATS;
use super::super::foam::{CELL_WGSL, FOAM_WGSL, WHITE_WGSL};
use super::super::fx::{quad, reach};
use super::super::geo;
use super::super::liquid::{self, Clear, Film};
use super::super::{HIGH, SPRAY, wet};

/// How long the wash is seen.
pub(super) const WASHES: f32 = 5.0;
/// How far out the wash is followed.
const WIDE: f32 = 2.5;

/// Uniforms: 0 = (seconds since the water got there, how much of it there is, seed, 0); 2 = the
/// boat it runs round: its middle and half its width and length. The node lies in the water.
const WASH_WGSL: &str = r#"
struct WashOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    // Metres from the middle, or a drop's corner; and which.
    @location(1) at: vec3<f32>,
};
// How far it has run, that way.
fn front(th: f32) -> f32 {
    let seed = model.custom[0].z;
    let t = model.custom[0].x;
    let lobes = 1.0 + 0.11 * sin(th * 3.0 + seed * 40.0) + 0.07 * sin(th * 7.0 - seed * 23.0) + 0.04 * sin(th * 13.0 + seed * 61.0)
        + 0.025 * sin(th * 29.0 + t * 2.0);
    return (0.16 + 1.95 * (1.0 - exp(-1.55 * t))) * lobes * (0.5 + 0.5 * model.custom[0].y);
}
// How far the water hangs down at `q`.
fn swell(q: vec2<f32>) -> f32 {
    let t = model.custom[0].x;
    let seed = model.custom[0].z;
    let r = length(q);
    let th = atan2(q.y, q.x);
    let x = r - front(th);
    let fresh = exp(-0.85 * t);
    let wide = 0.055 + 0.05 * t;
    // The lip it pushes before it, with a steep face, and the ripples that run ahead of that.
    let steep = select(x / wide, x / (wide * 0.55), x > 0.0);
    let around_it = vec2<f32>(cos(th), sin(th));
    var h = 0.085 * fresh * exp(-steep * steep) * (0.55 + 0.9 * cell(around_it * 5.0 + seed * 17.0 + 30.0));
    h += 0.010 * fresh * sin(x * 52.0) * exp(-max(x, 0.0) * 6.0) * step(0.0, x);
    // Streaks in the thin water behind it.
    let behind = smoothstep(0.0, -0.12, x);
    h += 0.022 * fresh * behind * (cell(vec2<f32>(r * 5.0 - t * 5.0, 0.0) + around_it * 9.0 + 60.0) - 0.5);
    h += 0.010 * exp(-0.4 * t) * behind * (cell(q * 11.0 + vec2<f32>(t * 0.9, -t * 0.7) + 80.0) - 0.5);
    // It boils where more of it comes down.
    let here = exp(-r * r / 0.10) * smoothstep(0.0, 0.08, t) * smoothstep(1.35, 0.55, t);
    h += here * 0.14 * cell(q * 8.0 + vec2<f32>(t * 5.0, -t * 4.0) + 40.0);
    return h * model.custom[0].y;
}
// How much foam there is where it was before it ran out: thick on the lip, drawn out in streaks
// behind that, churned up in the middle; then lace that drifts apart.
fn much(d: vec2<f32>) -> f32 {
    let t = model.custom[0].x;
    let seed = model.custom[0].z;
    let q = d * (0.5 + 0.75 * (1.0 - exp(-1.55 * t)));
    let r = length(q);
    let th = atan2(q.y, q.x);
    let x = r - front(th);
    let streak = cell(vec2<f32>(r * 3.2 - t * 2.2, 3.0) + vec2<f32>(cos(th), sin(th)) * 8.5 + seed * 11.0);
    let patches = cell(d * 6.5 + seed * 30.0) * 0.6 + cell(d * 15.0 - seed * 12.0) * 0.4;
    let wide = 0.07 + 0.05 * t;
    let lip = 1.1 * exp(-x * x / (wide * wide)) * exp(-0.5 * t);
    let wake = 0.95 * smoothstep(0.03, -0.05, x) * smoothstep(-1.25, -0.1, x) * exp(-0.45 * t) * smoothstep(0.38, 0.70, streak * 0.55 + patches * 0.45);
    let heart = 1.15 * exp(-r * r / 0.16) * smoothstep(0.02, 0.10, t) * exp(-0.6 * max(t - 0.6, 0.0));
    let lace = smoothstep(0.26, 0.60, patches + 0.30 * exp(-0.8 * t));
    return max(max(lip, wake), heart) * lace * model.custom[0].y * smoothstep(5.0, 3.2, t);
}
@vertex
fn vs_main(v: VertIn) -> WashOut {
    let centre = model.world[3].xyz;
    let t = model.custom[0].x;
    var out: WashOut;
    if (v.uv.x > 2.5) {
        // What the lip flings off as it runs: it leaves the ceiling and falls back to it.
        let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 4.0));
        let s = v.uv.y + model.custom[0].z;
        let left = 0.9 * hash11(s * 3.1) * hash11(s * 4.7);
        let age = max(t - left, 0.0);
        let th = 6.2831853 * hash11(s * 5.9);
        let way = vec3<f32>(cos(th), 0.0, sin(th));
        let start = (0.16 + 1.95 * (1.0 - exp(-1.55 * left))) * (0.5 + 0.5 * model.custom[0].y);
        let speed = way * (0.5 + 2.0 * hash11(s * 8.3) * exp(-left)) + vec3<f32>(0.0, -(0.7 + 2.9 * hash11(s * 2.3)) * exp(-0.8 * left), 0.0);
        let c = centre + way * start + speed * age + vec3<f32>(0.0, 4.905 * age * age, 0.0);
        let big = hash11(s * 7.7);
        let r = (0.003 + 0.0085 * big * big) * step(c.y, centre.y + 0.001) * step(0.002, age);
        out.world_pos = drop(c, (speed + vec3<f32>(0.0, 9.81 * age, 0.0)) / 130.0, r, corner);
        out.at = vec3<f32>(corner, 1.0);
    } else {
        let q = vec2<f32>(v.pos.x, v.pos.z);
        out.world_pos = centre + vec3<f32>(q.x, -0.014 - max(swell(q), -0.012), q.y);
        out.at = vec3<f32>(q, 0.0);
    }
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: WashOut) -> @location(0) vec4<f32> {
    let see = normalize(scene.camera_pos.xyz - in.world_pos);
    let p = in.world_pos;
    let t = model.custom[0].x;
    let seed = model.custom[0].z;
    // How wide a pixel is on a drop and on the sheet, taken before either returns: a browser
    // compares neighbouring pixels only where all of them still run.
    let d = length(in.at.xy);
    let d_pixel = fwidth(d);
    let q = in.at.xy;
    let grown = 0.5 + 0.75 * (1.0 - exp(-1.55 * t));
    let flow = q / grown + 0.02 * sin(q.yx * 11.0 + vec2<f32>(t * 0.6 + seed * 9.0, -t * 0.5));
    let flow_pixel = length(fwidth(flow));
    if (in.at.z > 0.5) {
        if (d > 1.0) { discard; }
        let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), see) + vec3<f32>(1e-4, 0.0, 0.0));
        let n = normalize(side * in.at.x + cross(see, side) * in.at.y + see * sqrt(max(1.0 - d * d, 0.0)));
        let m = mirrored(n, see);
        let colour = around(p, reflect(-see, n)) * m + around(p, refract(-see, n, 0.75)) * (1.0 - m) * 0.85 + lit(p, n) * 0.14;
        let wet = clear(colour, 0.2 + 0.35 * d * d);
        return vec4<f32>(wet.rgb, wet.a * (1.0 - smoothstep(1.0 - 1.5 * d_pixel, 1.0, d)));
    }
    let r = length(q);
    let th = atan2(q.y, q.x);
    let run = front(th);
    let x = r - run;
    // Not inside the boat, and not where none of it has come to.
    let hull = (p.xz - model.custom[2].xy) / model.custom[2].zw;
    if (x > 0.5 || r > 2.45 || abs(hull.x) < 1.0 - pow(min(abs(hull.y), 1.0), 2.6)) { discard; }
    let e = 0.009;
    let slope = vec2<f32>(
        swell(q + vec2<f32>(e, 0.0)) - swell(q - vec2<f32>(e, 0.0)),
        swell(q + vec2<f32>(0.0, e)) - swell(q - vec2<f32>(0.0, e))) / (2.0 * e);
    let n = normalize(vec3<f32>(-slope.x, -1.0, -slope.y));
    let fade = smoothstep(2.45, 1.95, r) * smoothstep(0.0, 0.05, t);

    let bent = around(p, reflect(-see, n));
    let level = around(p, reflect(-see, vec3<f32>(0.0, -1.0, 0.0)));
    let tilt = smoothstep(0.02, 0.4, length(slope)) * fade;
    let more = max(bent - level * 0.85, vec3<f32>(0.0)) * (0.55 + mirrored(n, see)) + lit(p, n) * 0.05;
    let wet = clear(more * tilt, 0.24 * tilt);
    let raft = foam_sized(flow, seed, p, see, flow_pixel);
    let white = raft.a * fade;
    let body = mix(wet.a, 1.0, white);
    return vec4<f32>(mix(wet.rgb * wet.a, raft.rgb, white) / max(body, 1e-3), body);
}
"#;

/// The two of them.
pub(in super::super) struct Spill {
    pub(super) film: Film,
    pub(super) wash: NodeId,
}

fn add(scene: &mut Scene, mesh: MeshData, body: &str, name: &str) -> NodeId {
    let [r, g, b] = SPRAY;
    let shader = ShaderMaterial::new(wet::head() + CELL_WGSL + WHITE_WGSL + FOAM_WGSL + body)
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, [r, g, b, 1.0]);
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name(name)
            .with_position(super::PIVOT)
            .with_cast_shadow(false)
            .with_pickable(false),
    );
    scene.set_visible(node, false);
    node
}

/// Adds `round` by `long` squares, each corner placed and told what it is by `f`.
fn grid(mesh: &mut MeshData, (round, long): (u16, u16), f: impl Fn(f32, f32) -> (Vec3, [f32; 2])) {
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
}

/// Builds both, out of sight.
pub(in super::super) fn build(scene: &mut Scene, clear: &Clear) -> Spill {
    let frames = liquid::spill::film(HIGH - super::PIVOT.y);
    let film = clear.film(scene, frames, "pail-spill", 0.4);
    if let Some(t) = scene.transform_mut(film.node) {
        t.position = super::PIVOT;
    }
    scene.set_visible(film.node, false);

    let mut wash = geo::empty();
    for k in 0..150 {
        quad(&mut wash, [Vec3::ZERO; 2], k as f32 * 0.41);
    }
    // Told apart from the water itself by where they are in `u`.
    for vertex in &mut wash.vertices {
        vertex.uv[0] += 3.0;
    }
    grid(&mut wash, (96, 60), |a, b| {
        let (sin, cos) = (a * TAU).sin_cos();
        let r = WIDE * b.powf(1.15);
        (Vec3::new(cos * r, 0.0, sin * r), [a, b])
    });
    reach(&mut wash, Vec3::new(WIDE, 0.8, WIDE));

    let wash = add(scene, wash, WASH_WGSL, "pail-wash");
    if let Some(shader) = scene.shader_mut(wash) {
        let at = BOATS[0].at;
        shader.uniforms[2] = [at.x, at.y, 0.60, 1.72];
    }
    Spill { film, wash }
}
