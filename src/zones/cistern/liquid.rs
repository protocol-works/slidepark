//! Loose water as it is seen: films of a clear skin that shows the hall behind it bent, sixty
//! pictures a second, each a mesh made when the hall is. Nothing is built while one plays: a node
//! is handed the next mesh.

pub(super) mod crown;
pub(super) mod jet;
mod skin;
pub(super) mod spatter;
pub(super) mod spill;

use std::sync::Arc;

use relic::core::Vertex;
use relic::prelude::*;

use super::geo::hash;
use super::wet;
use skin::Tank;

/// Pictures a second.
pub(super) const RATE: f32 = 60.0;
/// How hard loose water falls, upwards.
pub(super) const G: f32 = 9.81;

/// A film of water, and the mesh that shows it.
#[derive(Clone)]
pub(super) struct Film {
    pub(super) node: NodeId,
    frames: Arc<[Geometry]>,
}

/// What every film is drawn with: clear water over the finished picture of the hall, dark along
/// its edges, with the lamps and the daylight in it, and white where it has torn. The engine's
/// own clear material would show the hall without the light off the water.
/// Uniforms: 0 = (how far it has torn already, whether the hall is whitewashed, 0, 0).
const FILM_WGSL: &str = r#"
struct FilmOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    // Where on the skin it is: round it and along it, riding with the water. A drop is at -9.
    @location(2) at: vec2<f32>,
};
fn unfold(e: vec2<f32>) -> vec3<f32> {
    var n = vec3<f32>(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}
@vertex
fn vs_main(v: VertIn) -> FilmOut {
    var out: FilmOut;
    out.world_pos = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    out.normal = (model.normal_mat * vec4<f32>(unfold(v.normal_oct), 0.0)).xyz;
    out.at = v.uv;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
// The hall as a rope of water shows it, upside down and the wrong way round: stone, and between
// the piers the blue of the next bays, brighter the higher one looks.
fn behind(p: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let turn = atan2(way.x, way.z);
    let gap = smoothstep(-0.35, 1.0, sin(turn * 6.0 + 0.8) * 0.7 + sin(turn * 13.0) * 0.3);
    let high = smoothstep(-0.5, 0.7, way.y);
    let stone = mix(vec3<f32>(0.010, 0.010, 0.009), vec3<f32>(0.034, 0.021, 0.014), high);
    let haze = mix(vec3<f32>(0.012, 0.025, 0.030), vec3<f32>(0.026, 0.052, 0.061), high);
    return mix(stone, haze, gap * (1.0 - 0.6 * smoothstep(0.75, 0.98, abs(way.y)))) + lit(p, way) * 0.018;
}
// The lights of the hall, and no more of it: the lamps, the eye in the vault, and the beam that
// stands under it.
fn lights(p: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let eye = vec3<f32>(0.0, 5.0, SHAFT) - p;
    let far = length(eye);
    let wide = min(0.62 / far, 0.9);
    let disc = smoothstep(1.0 - wide * wide, 1.0 - 0.25 * wide * wide, dot(way, eye / far));
    let flat = normalize(eye.xz + vec2<f32>(1e-4));
    let side = way.x * flat.y - way.z * flat.x;
    let on = max(dot(normalize(way.xz + vec2<f32>(1e-4)), flat), 0.0);
    let beam = exp(-side * side * far * far * 1.6) * on * on / (1.0 + 0.05 * far * far);
    var seen = vec3<f32>(0.62, 0.86, 0.92) * (1.9 * disc + 0.22 * beam);
    for (var k = 0; k < 4; k++) {
        let l = model.custom[12 + k];
        let d = l.xyz - p;
        let gone = length(d) + 1e-3;
        let glass = min(0.20 / gone, 0.6);
        seen += WARM * l.w * 1.6 * smoothstep(1.0 - 1.8 * glass * glass, 1.0 - 0.3 * glass * glass, dot(way, d / gone));
    }
    return seen;
}
// The noise of the foam, sown without a sine: the skin rides on for hundreds of metres, and that far
// out a sine is the same everywhere, and the water as smooth as glass.
fn sown(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn cell(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(sown(i), sown(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(sown(i + vec2<f32>(0.0, 1.0)), sown(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// Threads run along the water, finer ones on coarser.
fn wrinkle(q: vec2<f32>) -> f32 {
    return cell(q * vec2<f32>(1.7, 0.42)) * 0.6 + cell(q * vec2<f32>(4.6, 1.1) + 17.0) * 0.4;
}
@fragment
fn fs_main(in: FilmOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let off = scene.camera_pos.xyz - p;
    let far = length(off);
    let see = off / far;
    var n = normalize(in.normal);
    let round = clamp(dot(n, see), 0.0, 1.0);
    let loose = in.at.x < -5.0;
    let q = in.at + vec2<f32>(0.0, fract(scene.time.x * 30.0 / 512.0) * 512.0);
    var grain = 0.0;
    var rough = 0.0;
    // Grains finer than the picture's own are no more than a tone in it.
    let own = fwidth(in.at);
    let blur = clamp(0.22 * max(own.x * 23.0, own.y * 9.0), 0.0, 0.26);
    if (!loose) {
        let e = 0.10;
        let slope = vec2<f32>(wrinkle(q + vec2<f32>(e, 0.0)) - wrinkle(q - vec2<f32>(e, 0.0)),
            wrinkle(q + vec2<f32>(0.0, e)) - wrinkle(q - vec2<f32>(0.0, e))) / (2.0 * e);
        let t = normalize(cross(n, vec3<f32>(0.03, 1.0, 0.02)));
        n = normalize(n - (t * slope.x + cross(n, t) * slope.y) * 0.42);
        rough = clamp(length(slope) * 0.5, 0.0, 1.0);
        grain = cell(q * vec2<f32>(9.0, 3.0)) * 0.55 + cell(q * vec2<f32>(23.0, 9.0)) * 0.45;
    }
    let c = clamp(dot(n, see), 0.0, 1.0);
    let edge = 1.0 - c;
    let m = mirrored(n, see);
    let back = reflect(-see, n);
    // Through it: bent across to the other side, the further the nearer its edge.
    let through = normalize(-see - (n - see * dot(n, see)) * 1.5);
    let shade = 1.0 - 0.88 * smoothstep(0.30, 0.85, 1.0 - round);
    let day = 1.0 + 2.4 * model.custom[0].y;
    let seen = behind(p, through) * day * shade * (0.75 + 0.5 * rough);
    let hides = clamp(0.28 + 0.62 * smoothstep(0.16, 0.80, 1.0 - round) + 0.30 * rough, 0.0, 0.94);
    let glint = lights(p, back) * (m + 0.22) + lights(p, through) * 0.30 * (1.0 - m) + behind(p, back) * m;
    // A drop is as clear as the rest, and has the nearest lamp and the eye on it as hard spots.
    let lamp = normalize(normalize(model.custom[12].xyz - p) + see);
    let eye = normalize(normalize(vec3<f32>(0.0, 5.0, SHAFT) - p) + see);
    let spot = max(pow(max(dot(n, lamp), 0.0), 18.0), pow(max(dot(n, eye), 0.0), 18.0));
    // It whitens where it tears and takes in air, the more the longer it has been under way.
    // What a splash throws up is white at its foot only, where it stands in the foam.
    let high = abs(p.y - model.world[3].y);
    let splash = smoothstep(1.8, 2.3, model.custom[0].x);
    let way = high + model.custom[0].x * (1.0 - splash);
    // Out of a pipe it has some air in it from the start.
    let torn = mix(0.24 + 0.76 * smoothstep(0.0, 1.8, way), smoothstep(0.4, 3.2, way), splash);
    let thin = select(smoothstep(0.78 - 0.29 * torn - blur, 1.0 - 0.28 * torn + blur, grain) * (0.34 + 0.46 * torn), 0.03 + spot * (0.42 + 0.35 * torn), loose);
    let foot = 1.0 - smoothstep(0.02, 0.13, high);
    let churned = splash * select(smoothstep(0.40, 0.72, grain) * (0.10 + 0.66 * foot), 0.03 + 0.5 * spot, loose);
    let foam = white(p, n) * 0.85;
    let air = max(thin, churned);
    let light = mix(seen * hides, foam, air) + glint * (1.0 - 0.5 * air);
    let body = clamp(max(1.0 - (1.0 - hides) * (1.0 - air), 0.6 * max(glint.r, max(glint.g, glint.b))), 0.02, 1.0);
    return vec4<f32>(light / body, body);
}
"#;

/// The clear water that every film is made of.
#[derive(Clone)]
pub(super) struct Clear(ShaderMaterial);

impl Clear {
    pub(super) fn new() -> Self {
        let [r, g, b] = super::SPRAY;
        let film = FILM_WGSL.replace("SHAFT", &format!("{:.3}", super::hall::OCULUS.y));
        let shader = ShaderMaterial::new(wet::head() + super::foam::WHITE_WGSL + &film)
            .transparent()
            .with_depth_write(false)
            .with_uniform(1, [r, g, b, 1.0]);
        Self(shader)
    }

    /// Puts `frames` on a node of their own. `air` is how far the water has torn already where it
    /// starts, in metres of its way.
    pub(super) fn film(
        &self,
        scene: &mut Scene,
        frames: Arc<[Geometry]>,
        name: &str,
        air: f32,
    ) -> Film {
        let first = frames.first().cloned();
        let node = scene.add(
            Mesh::from_shader(
                first.unwrap_or(Geometry::Plane(Vec2::ZERO)),
                self.0.clone().with_uniform(0, [air, 0.0, 0.0, 0.0]),
            )
            .with_name(name)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_reflect_in_mirrors(false),
        );
        Film { node, frames }
    }
}

impl Film {
    /// Shows what there is after `seconds`; nothing before it starts or once it is over.
    pub(super) fn show(&self, scene: &mut Scene, seconds: f32) {
        let k = (seconds * RATE).floor();
        let on = k >= 0.0 && k < self.frames.len() as f32;
        if on {
            self.turn(scene, k as usize);
        }
        scene.set_visible(self.node, on);
    }

    /// Shows a film that has no end.
    pub(super) fn run(&self, scene: &mut Scene, seconds: f32) {
        let k = (seconds * RATE).floor() as usize % self.frames.len();
        self.turn(scene, k);
    }

    fn turn(&self, scene: &mut Scene, k: usize) {
        let (Some(mesh), Some(frame)) = (scene.mesh_mut(self.node), self.frames.get(k)) else {
            return;
        };
        mesh.geometry = frame.clone();
    }
}

/// One picture of a film. All of them stay in memory, so without the room they grew into.
fn picture(mut mesh: MeshData) -> Geometry {
    mesh.vertices.shrink_to_fit();
    mesh.indices.shrink_to_fit();
    Geometry::custom(mesh)
}

/// Wrinkles a second that pass a point, as the shader has it.
const PASS: f32 = 30.0;

/// Lays the wrinkles over `mesh` so that they ride with the water: `old` says for how many seconds
/// what is at a point has been under way.
fn wrinkle(mesh: &mut MeshData, old: impl Fn(Vec3) -> f32) {
    for vertex in &mut mesh.vertices {
        let p = Vec3::from(vertex.pos);
        vertex.uv = [vertex.uv[0] * 22.0, -PASS * old(p)];
    }
}

/// Something smooth between -1 and 1 that comes round again after `period`, with about `waves`
/// waves in that time.
fn wander(t: f32, period: f32, waves: u32, seed: u32) -> f32 {
    let x = (t / period).rem_euclid(1.0) * waves as f32;
    let i = x.floor();
    let f = x - i;
    let at = |k: i32| {
        let k = (i as i32 + k).rem_euclid(waves as i32) as u32;
        hash(seed * 977 + k + 60_000) * 2.0 - 1.0
    };
    let [a, b, c, d] = [at(-1), at(0), at(1), at(2)];
    // Through every point without a corner.
    b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)))
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Where on its skin a drop is, which tells it apart.
const DROP: [f32; 2] = [-9.0, 0.0];

/// How long a drop of `radius` is, in radii, that goes at `fast`: it is drawn out over the time
/// an eye takes.
fn streak(fast: f32, radius: f32) -> f32 {
    1.0 + fast / 190.0 / radius * 0.5
}

/// Adds a drop of `radius` at `c`, drawn out to `long` times that along `way`.
fn drop(mesh: &mut MeshData, c: Vec3, radius: f32, way: Vec3, long: f32) {
    const ROUND: u16 = 6;
    const RINGS: [(f32, f32); 3] = [(-0.62, 0.785), (0.1, 0.995), (0.72, 0.694)];
    if mesh.vertices.len() > 64_000 {
        return;
    }
    let base = mesh.vertices.len() as u16;
    let turn = Quat::from_rotation_arc(Vec3::Y, way);
    let mut put = |p: Vec3| {
        let at = c + turn * (p * Vec3::new(radius, radius * long, radius));
        let n = turn * (p * Vec3::new(long, 1.0, long)).normalize_or(Vec3::Y);
        mesh.vertices
            .push(Vertex::new(at.to_array(), n.to_array(), DROP));
    };
    put(Vec3::NEG_Y);
    for (y, r) in RINGS {
        for k in 0..ROUND {
            let (sin, cos) = (f32::from(k) / f32::from(ROUND) * std::f32::consts::TAU).sin_cos();
            put(Vec3::new(cos * r, y, sin * r));
        }
    }
    put(Vec3::Y);
    let at = |ring: u16, k: u16| base + 1 + ring * ROUND + k % ROUND;
    let last = base + 1 + RINGS.len() as u16 * ROUND;
    for k in 0..ROUND {
        mesh.indices.extend([base, at(0, k), at(0, k + 1)]);
        for ring in 0..RINGS.len() as u16 - 1 {
            let (a, b, c, d) = (
                at(ring, k),
                at(ring, k + 1),
                at(ring + 1, k),
                at(ring + 1, k + 1),
            );
            mesh.indices.extend([a, c, b, b, c, d]);
        }
        mesh.indices.extend([
            last,
            at(RINGS.len() as u16 - 1, k + 1),
            at(RINGS.len() as u16 - 1, k),
        ]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_of_a_film_have_no_spare_room() {
        for frame in crown::film().iter().chain(spatter::film().iter()) {
            let Geometry::Custom(mesh) = frame else {
                panic!("a picture is a custom mesh");
            };
            assert_eq!(mesh.vertices.capacity(), mesh.vertices.len());
            assert_eq!(mesh.indices.capacity(), mesh.indices.len());
        }
    }
}
