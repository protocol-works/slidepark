//! What goes by outside the window of the plant room, today, while the pool is full. From the deck
//! there is nothing in the pool.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::answers::MODULE_WGSL;
use super::plant::ROOM;
use super::porthole::{self, MIDDLE, SOURCE};
use super::skin::NOISE_WGSL;
use super::water::CAUSTIC_WGSL;

/// Half the length, the width and the height of its shell.
const SHELL: Vec3 = Vec3::new(0.36, 0.165, 0.46);
/// Seconds it takes for its round, and how far into it the turtle is when somebody comes in: the
/// window is at half of it.
const ROUND: f32 = 34.0;
const FIRST: f32 = 0.10;

/// Uniforms: the beat of its flippers, how far they go, how far the head is turned and the level of
/// the pool; the way the sun is.
const STATE: usize = 0;

const TURTLE_WGSL: &str = r#"
// `uv.x` is how far out on a flipper a point is, or the place along the shell; `uv.y` the part: 0 the
// shell, 1 a front flipper, 2 a hind one, 3 the head, 4 an eye.
fn turn_z(p: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a); let s = sin(a);
    return vec3<f32>(c * p.x - s * p.y, s * p.x + c * p.y, p.z);
}
fn turn_x(p: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a); let s = sin(a);
    return vec3<f32>(p.x, c * p.y - s * p.z, s * p.y + c * p.z);
}
fn turn_y(p: vec3<f32>, a: f32) -> vec3<f32> {
    let c = cos(a); let s = sin(a);
    return vec3<f32>(c * p.x + s * p.z, p.y, c * p.z - s * p.x);
}
struct TurtleOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) own: vec3<f32>,
};
@vertex
fn vs_main(@location(0) pos: vec3<f32>, @location(1) nrm: vec3<f32>, @location(2) uv: vec2<f32>) -> TurtleOut {
    var p = pos;
    var n = nrm;
    let state = model.custom[0];
    let side = sign(pos.x);
    if (uv.y > 0.5 && uv.y < 1.5) {
        // The stroke runs out along the wing, and the blade feathers on its way up.
        let w = uv.x;
        let root = vec3<f32>(side * 0.27, -0.02, 0.27);
        let beat = sin(state.x - 1.15 * w) * state.y;
        let lift = (0.12 + 0.62 * beat) * (0.35 + 0.65 * w);
        let feather = -0.55 * cos(state.x - 1.15 * w) * state.y * w;
        var q = p - root;
        q = turn_x(q, feather);
        n = turn_x(n, feather);
        q = turn_z(q, side * lift);
        n = turn_z(n, side * lift);
        p = root + q;
    } else if (uv.y > 1.5 && uv.y < 2.5) {
        let root = vec3<f32>(side * 0.17, -0.03, -0.38);
        let a = side * 0.22 * sin(state.x * 0.5 + side * 0.6) * uv.x;
        p = root + turn_y(p - root, a);
        n = turn_y(n, a);
    } else if (uv.y > 2.5) {
        let root = vec3<f32>(0.0, 0.0, 0.40);
        let k = smoothstep(0.40, 0.60, pos.z);
        p = root + turn_y(p - root, state.z * k);
        n = turn_y(n, state.z * k);
    }
    var out: TurtleOut;
    out.world_pos = (model.world * vec4<f32>(p, 1.0)).xyz;
    out.world_normal = normalize((model.normal_mat * vec4<f32>(n, 0.0)).xyz);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.uv = uv;
    out.own = pos;
    return out;
}
// Distance to the nearest border of cells scattered one to a square, and what the cell is.
fn cells(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    var one = 9.0;
    var two = 9.0;
    var which = 0.0;
    for (var y = -1; y < 2; y++) {
        for (var x = -1; x < 2; x++) {
            let c = i + vec2<f32>(f32(x), f32(y));
            let at = c + 0.5 + 0.62 * (vec2<f32>(hash(c), hash(c + 7.7)) - 0.5);
            let d = length(p - at);
            if (d < one) { two = one; one = d; which = hash(c + 3.1); } else if (d < two) { two = d; }
        }
    }
    return vec2<f32>(two - one, which);
}
@fragment
fn fs_main(in: TurtleOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let eye = normalize(scene.camera_pos.xyz - p);
    let t = scene.time.x;
    let level = model.custom[0].w;
    let sun = normalize(model.custom[1].xyz);
    let own = in.own;
    var skin_ = vec3<f32>(0.30, 0.26, 0.17);
    var gloss = 0.25;
    if (in.uv.y < 0.5 && own.y > -0.035) {
        // Five plates down the middle, four on each side, a row of small ones round the rim.
        let z = (own.z + 0.46) / 0.92;
        let x = abs(own.x) / (0.36 * sqrt(max(1.0 - pow(abs(own.z) / 0.47, 2.4), 0.03)));
        let wave = 0.030 * sin(z * 31.4159);
        let in_middle = step(abs(own.x), 0.115 + wave);
        let row = select(z * 4.0 + 0.5 + 0.5 * x * (z - 0.5), z * 5.0, in_middle > 0.5);
        let f = abs(fract(row) - 0.5);
        var line_ = smoothstep(0.43, 0.495, f);
        line_ = max(line_, smoothstep(0.016, 0.003, abs(abs(own.x) - 0.115 - wave)) * step(x, 0.86));
        let rim = step(0.86, x);
        line_ = max(line_, smoothstep(0.045, 0.01, abs(x - 0.86)));
        line_ = max(line_, rim * smoothstep(0.42, 0.49, abs(fract(z * 11.0) - 0.5)));
        // Every plate is streaked from its hind corner, light in dark.
        let id = floor(row) * 7.0 + in_middle * 31.0 + rim * 57.0 + step(0.0, own.x) * 3.0;
        let fan = atan2(fract(row) - 0.1, own.x * 7.0 - sign(own.x) * 1.0);
        let streak = noise(vec2<f32>(fan * 9.0 + id * 5.0, length(vec2<f32>(own.x * 4.0, fract(row))) * 2.2 + id));
        skin_ = mix(vec3<f32>(0.060, 0.040, 0.018), vec3<f32>(0.46, 0.285, 0.10), smoothstep(0.36, 0.74, streak));
        skin_ = mix(skin_, vec3<f32>(0.030, 0.026, 0.018), line_ * 0.85);
        // Thirty years of weed on it.
        let weed = smoothstep(0.50, 0.80, noise(own.xz * 9.0 + 3.0) * 0.6 + noise(own.xz * 27.0) * 0.4);
        skin_ = mix(skin_, vec3<f32>(0.050, 0.085, 0.030), weed * 0.45);
        gloss = 0.42 * (1.0 - weed);
    } else if (in.uv.y < 0.5) {
        skin_ = vec3<f32>(0.52, 0.47, 0.30) * (0.85 + 0.3 * noise(own.xz * 22.0));
    } else if (in.uv.y > 3.5) {
        skin_ = vec3<f32>(0.006, 0.006, 0.005);
        gloss = 1.0;
    } else {
        // Dark scales in a pale net, smaller towards the edges.
        let wide = select(26.0, 34.0, in.uv.y > 2.5);
        let c = cells(own.xz * wide + own.y * 11.0);
        let scale = smoothstep(0.05, 0.20, c.x);
        let top = smoothstep(-0.35, 0.25, n.y);
        skin_ = mix(vec3<f32>(0.54, 0.49, 0.31), mix(vec3<f32>(0.10, 0.082, 0.045), vec3<f32>(0.20, 0.155, 0.080), c.y), scale * mix(0.35, 1.0, top));
    }
    // Light comes down through the swell, and up from the tiles.
    let depth = max(level - p.y, 0.0);
    let net = caustic(p.xz * 1.15 + sun.xz * (depth / sun.y) * 1.15, t * 0.75, 1.0);
    let down = max(dot(n, normalize(vec3<f32>(sun.x * 0.7, sun.y, sun.z * 0.7))), 0.0);
    var light = vec3<f32>(0.30, 0.44, 0.40) * (0.50 + 0.50 * n.y) + vec3<f32>(0.15, 0.21, 0.17) * max(-n.y, 0.0);
    light += vec3<f32>(1.25, 1.65, 1.38) * down * (0.30 + 0.85 * max(net - 0.45, 0.0)) * exp(-depth * 0.35);
    var rgb = skin_ * light;
    let half_ = normalize(eye + normalize(vec3<f32>(sun.x, sun.y, sun.z)));
    rgb += vec3<f32>(0.30, 0.42, 0.38) * pow(max(dot(n, half_), 0.0), 34.0) * gloss * net;
    // It stands out from the light behind it.
    rgb += vec3<f32>(0.022, 0.075, 0.068) * pow(1.0 - max(dot(n, eye), 0.0), 3.0);
    let through = water_between(p, level);
    let haze = pool_haze(p, through, 1.0);
    // It passes so close that there is hardly water before it.
    return vec4<f32>(mix(rgb, haze.rgb, haze.a * smoothstep(0.2, 2.6, through)), 1.0);
}
"#;

/// Triangles with the part they belong to.
#[derive(Default)]
struct Body {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Body {
    /// A closed skin over `nu` by `nv` points; `f` gives the place and the share along.
    fn skin(&mut self, part: f32, nu: u16, nv: u16, f: impl Fn(f32, f32) -> (Vec3, f32)) {
        let base = self.vertices.len() as u16;
        let e = 1e-3;
        for j in 0..=nv {
            for i in 0..=nu {
                let (u, v) = (f32::from(i) / f32::from(nu), f32::from(j) / f32::from(nv));
                let (p, along) = f(u, v);
                let v0 = v.clamp(0.01, 0.99);
                let du = f(u + e, v0).0 - f(u - e, v0).0;
                let dv = f(u, v0 + e).0 - f(u, v0 - e).0;
                let n = du.cross(dv).normalize_or(Vec3::Y);
                self.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), [along, part]));
            }
        }
        let row = nu + 1;
        for j in 0..nv {
            for i in 0..nu {
                let a = base + j * row + i;
                self.indices
                    .extend([a, a + 1, a + row, a + 1, a + row + 1, a + row]);
            }
        }
    }

    /// A flipper along `line`, `wide` and `thick` at its root, for the side `s`.
    fn flipper(&mut self, part: f32, s: f32, line: &[Vec3], wide: f32, thick: f32) {
        let at = |v: f32| {
            let k = v.clamp(0.0, 1.0) * (line.len() - 1) as f32;
            let i = (k as usize).min(line.len() - 2);
            let f = k - i as f32;
            let g = f * f * (3.0 - 2.0 * f);
            line[i].lerp(line[i + 1], (f + g) * 0.5)
        };
        self.skin(part, 18, 18, |u, v| {
            let a = -u * TAU * s;
            let middle = at(v);
            let along = (at(v + 0.04) - at(v - 0.04)).normalize_or(Vec3::X);
            let side = Vec3::Y.cross(along).normalize_or(Vec3::Z);
            // A blade: fullest a third of the way out, round at the tip, thick before and thin
            // behind.
            let full = ((v * 1.35 + 0.22) * PI * 0.62).sin().max(0.0) * (1.0 - v.powi(6)).sqrt();
            let (x, y) = (a.cos(), a.sin());
            let p = middle
                + side * (x * wide * full)
                + Vec3::Y * (y * thick * (1.0 - 0.75 * v) * (0.65 + 0.35 * x) * full.max(0.05));
            (Vec3::new(p.x * s, p.y, p.z), v)
        });
    }
}

fn body() -> MeshData {
    let mut body = Body::default();
    // The shell: a dome over a flat belly, broad before the middle and drawn out behind.
    body.skin(0.0, 48, 26, |u, v| {
        let (a, b) = (u * TAU, v * PI);
        let z = b.cos();
        let round = b.sin().max(0.0);
        let wide = round.powf(0.82) * (1.0 + 0.16 * z - 0.10 * z * z);
        let (x, y) = (a.cos(), a.sin());
        let high = if y > 0.0 { 1.0 } else { 0.42 };
        let brim = 1.0 + 0.10 * (1.0 - y.abs()).powi(4);
        let p = Vec3::new(
            x * wide * brim * SHELL.x,
            y * round.powf(0.9) * high * SHELL.y,
            z * SHELL.z,
        );
        (p, z)
    });
    // Neck and head in one, with a beak.
    body.skin(3.0, 22, 18, |u, v| {
        let a = u * TAU;
        let z = 0.36 + 0.34 * v;
        let neck = 0.070 + 0.018 * ((v - 0.15) * 6.0).clamp(0.0, PI).sin();
        let head = ((v - 0.38) / 0.62).clamp(0.0, 1.0);
        let r = if v < 0.38 {
            neck
        } else {
            neck * (1.0 - head.powf(2.6)).max(0.0).sqrt()
        };
        let p = Vec3::new(
            a.cos() * r * (1.0 - 0.30 * head * head),
            a.sin() * r * 0.92 + 0.02 - 0.030 * head * head,
            z,
        );
        (p, v)
    });
    for s in [-1.0_f32, 1.0] {
        body.flipper(
            1.0,
            s,
            &[
                Vec3::new(0.24, -0.02, 0.28),
                Vec3::new(0.42, -0.02, 0.30),
                Vec3::new(0.58, -0.03, 0.19),
                Vec3::new(0.71, -0.04, 0.00),
                Vec3::new(0.78, -0.05, -0.20),
            ],
            0.098,
            0.030,
        );
        body.flipper(
            2.0,
            s,
            &[
                Vec3::new(0.15, -0.03, -0.36),
                Vec3::new(0.21, -0.04, -0.46),
                Vec3::new(0.24, -0.05, -0.56),
                Vec3::new(0.23, -0.05, -0.66),
            ],
            0.075,
            0.020,
        );
        let eye = Vec3::new(s * 0.066, 0.028, 0.598);
        body.skin(4.0, 10, 8, |u, v| {
            let (a, b) = (u * TAU, v * PI);
            let d = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            (eye + d * Vec3::new(0.009, 0.013, 0.015), 1.0)
        });
    }
    MeshData::new(body.vertices, body.indices)
}

/// Where it is on its round, `k` from 0 to 1: its place, the way it swims and how it leans.
fn round(k: f32) -> Vec3 {
    let a = (k - 0.5) * TAU;
    // Past the window from the deep end, round over the shallows and back along the far side.
    let z = MIDDLE.z - 0.1 - 2.35 + 2.35 * a.cos() - 1.05 * a.sin();
    let x = 0.15 + 2.04 * a.cos();
    let y = -0.93 - 0.13 * (a * 2.0 + 0.6).sin() - 0.12 * (1.0 - a.cos());
    Vec3::new(x, y, z)
}

/// The one that swims there.
pub(super) struct Turtle {
    node: NodeId,
    /// How far its flippers have beaten, in radians.
    beat: f32,
}

/// Where its shadow falls in the window: height and `z` in the plane of the glass, half its length
/// there, and how dark it is.
pub(super) type Shadow = [f32; 4];

impl Turtle {
    pub(super) fn build(scene: &mut Scene, sun: Vec3) -> Self {
        let source = [
            MODULE_WGSL,
            NOISE_WGSL,
            CAUSTIC_WGSL,
            &porthole::facts(),
            TURTLE_WGSL,
        ]
        .concat();
        let shader = ShaderMaterial::new(source)
            .with_uniform(1, [sun.x, sun.y, sun.z, 0.0])
            .with_double_sided(true);
        let node = scene.add(
            Mesh::from_shader(Geometry::custom(body()), shader)
                .with_name("turtle")
                .with_cast_shadow(false),
        );
        scene.set_visible(node, false);
        Self { node, beat: 0.0 }
    }

    /// Puts it where it is `inside` seconds after somebody has come in, `passed` after the last time;
    /// `there` is whether it is at all. Gives its shadow in the window.
    pub(super) fn pose(
        &mut self,
        scene: &mut Scene,
        there: bool,
        inside: f32,
        passed: f32,
        level: f32,
    ) -> Shadow {
        if scene.graph().world_visible(self.node) != there {
            scene.set_visible(self.node, there);
        }
        if !there {
            return [0.0, 0.0, 0.5, 0.0];
        }
        // It takes its time before the window, and looks in.
        let at = |inside: f32| {
            let k = FIRST + inside / ROUND;
            let turn = k - 0.095 * (TAU * (k - 0.5)).sin() / PI;
            (round(turn), turn)
        };
        let (here, turn) = at(inside);
        let (soon, _) = at(inside + 0.25);
        let (later, _) = at(inside + 0.9);
        let way = (soon - here) / 0.25;
        let ahead = (later - soon).normalize_or(Vec3::Z);
        let dir = way.normalize_or(Vec3::Z);
        let yaw = dir.x.atan2(dir.z);
        let pitch = -dir.y.clamp(-0.5, 0.5).asin();
        let bend = dir.cross(ahead).y;
        let off = (turn - 0.5).fract();
        let near = (1.0 - (off.abs() / 0.12)).clamp(0.0, 1.0);
        // It beats now and then, and glides past the window.
        let pace = 1.0 - 0.45 * near;
        self.beat = (self.beat + passed * 1.75 * pace) % (TAU * 2.0);
        if let Some(node) = scene.transform_mut(self.node) {
            node.position = here + Vec3::Y * (0.018 * (self.beat + 0.8).sin());
            node.rotation = Quat::from_rotation_y(yaw)
                * Quat::from_rotation_x(pitch)
                * Quat::from_rotation_z((-bend * 1.3).clamp(-0.45, 0.45) + 0.10 * near);
        }
        if let Some(shader) = scene.shader_mut(self.node) {
            shader.uniforms[STATE] = [self.beat, 0.80 * pace, 0.55 * near, level];
        }
        let out = here.x - SOURCE.x;
        if out < 0.12 {
            return [0.0, 0.0, 0.5, 0.0];
        }
        let wide = (ROOM.0.0 - SOURCE.x) / out;
        let in_plane = SOURCE + (here - SOURCE) * wide;
        let dark = ((out - 0.12) / 0.25).clamp(0.0, 1.0) * 0.72;
        [in_plane.y, in_plane.z, 0.50 * wide, dark]
    }
}

/// Whether the round stays in the water of the pool, clear of its sides and floor.
#[cfg(test)]
pub(super) fn keeps_clear() -> bool {
    (0..=240).all(|k| {
        let p = round(k as f32 / 240.0);
        let half = super::POOL_X - 0.62;
        let floor = super::pool_floor(p.z);
        p.x.abs() < half && p.y - 0.12 > floor && p.y + 0.17 < super::WATER_Y - 0.1
    })
}
