//! All the film there is: the ribbon that one rides on, the strips that hang behind the start of it, and the
//! loops that run through the dark.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::glam::Mat3;
use relic::prelude::*;

use super::super::super::rail::Rail;
use super::super::film::{Film, PLACED_WGSL};
use super::Way;
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// How wide the ribbon is, and from one picture on it to the next.
pub const WIDE: f32 = 4.0;
pub const PITCH: f32 = WIDE * 0.6643;
/// How far it lies under the middle of the ride.
pub const UNDER: f32 = 0.87;
/// Metres it runs on by itself in a second.
pub const RUNS: f32 = 0.7;
/// The pictures of the strips that hang at the start.
const HANGS: f32 = 5.6;
/// The picture that one comes out of.
const CUTTING: f32 = 28.0;

/// Uniform 0 = (metres of film that have run, how far along it the rider is in metres, how bright, how much of it is lit
/// everywhere), 1 to 3 = (where a pulse of light is, how strong).
const RIBBON_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let y = (in.uv.y - how.x) / PITCH;
    let x = in.uv.x;
    let pixel = max(fwidth(x), fwidth(y) * 0.6643);
    let hole = cine_hole(x, y);
    if (hole < 0.0) { discard; }
    let i = floor(y + 0.5);
    let cell = any_cell(hash21(vec2<f32>(i, 11.0)));
    // Each picture as a whole lights up as one comes onto it, and goes on glowing behind.
    let off = (i * PITCH + how.x) - how.y;
    var lit = 0.13 + 0.95 * smoothstep(9.5, 3.0, off) + 0.55 * how.w;
    for (var k = 1; k < 4; k++) {
        let pulse = model.custom[k];
        let d = i * PITCH + how.x - pulse.x;
        lit += pulse.y * exp(-d * d * 0.16);
    }
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    // Close by it all goes past too fast for the eye to follow light and dark: there the one is less bright and the
    // other, the bars between the pictures too, less black.
    let near = smoothstep(8.0, 3.5, far);
    var c = cine(x, y, cell, pixel, 0.0) * min(lit, mix(1.9, 1.15, near)) * how.z;
    // And right beside whoever lies there, most of all.
    let beside = smoothstep(3.4, 1.7, far);
    // Lifted, and not cut off: what is dark on a picture keeps its shape.
    let calm = c + colour_of(cell) * min(lit, 1.1) * how.z * mix(0.10, 0.26, beside);
    c = mix(c, calm / (1.0 + mix(0.6, 1.3, beside) * dot(calm, vec3<f32>(0.2126, 0.7152, 0.0722))), near);
    // The gloss of it, and the light that comes up round its edges.
    let view = away / max(far, 0.01);
    let n = normalize(in.world_normal);
    // Black and glossy: a streak of light lies on it here and there, and goes with whoever looks.
    let f = pow(1.0 - abs(dot(n, view)), 5.0);
    let streak = pow(noise2(vec2<f32>(x * 7.0 + 3.0, (in.uv.y - how.y) * 0.16 + 9.0)), 5.0);
    c += vec3<f32>(1.0, 0.74, 0.46) * f * streak * 0.6;
    c += vec3<f32>(1.0, 0.60, 0.26) * exp(-hole * 160.0) * 0.30 * min(lit, 1.2);
    c += vec3<f32>(1.0, 0.62, 0.30) * smoothstep(0.493, 0.499, abs(x)) * 0.35 * min(lit, 1.2);
    return vec4<f32>(mix(c, HAZE, 1.0 - exp(-far * 0.007)), 1.0);
}
"#;

/// Uniform 0 = (pictures it has run on, how blurred, how bright, which strip it is), 1 = (whether the picture
/// at nought is the one that one came out of, how large the hole in it is). `uv` = (share of the width,
/// pictures).
const STRIP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let y = in.uv.y - how.x;
    let x = in.uv.x;
    let pixel = max(fwidth(x), fwidth(in.uv.y) * 0.6643);
    let hole = cine_hole(x, y);
    if (hole < 0.0 && pixel < 0.02) { discard; }
    let i = floor(y + 0.5);
    var cell = any_cell(hash21(vec2<f32>(i * 1.3 + 5.0, how.w * 3.7)));
    let home = model.custom[1].x > 0.5 && abs(i) < 0.5;
    if (home) {
        cell = HOME;
        if (length(vec2<f32>(x, y * 0.6643) + vec2<f32>(0.0, model.custom[1].z)) < model.custom[1].y) { discard; }
    }
    var c = cine(x, y, cell, pixel, how.y) * how.z * select(1.0, 2.1, home);
    c += vec3<f32>(1.0, 0.60, 0.26) * exp(-max(hole, 0.0) * 130.0) * 0.18 * how.z;
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    c = c * select(1.0, 0.72, model.custom[1].x < 0.5) + BASE;
    return vec4<f32>(mix(c, HAZE, 1.0 - exp(-far * 0.007)), 1.0);
}
"#;

/// The film, as the nodes that show it.
pub struct Strips {
    ribbon: Vec<NodeId>,
    wall: Vec<NodeId>,
    loops: Vec<NodeId>,
}

impl Strips {
    pub fn new(scene: &mut Scene, rail: &Rail, way: &Way, film: &Film) -> Self {
        let consts = format!(
            "const PITCH = {PITCH:.5};\nconst HOME = {CUTTING:.1};\nconst HAZE = vec3<f32>(0.007, 0.0045, 0.0045);\n"
        );
        let look = |own: &str| {
            film.look(&[&consts, PLACED_WGSL, own])
                .with_double_sided(true)
        };
        let ribbon = ribbon(
            rail,
            (way.mouth - 1.5, way.gate + super::machine::HOUSE - 0.2),
        )
        .into_iter()
        .map(|mesh| {
            let mesh = unseen(Geometry::custom(mesh), look(RIBBON_WGSL), "film-ribbon");
            scene.add(mesh.with_frustum_culled(true))
        })
        .collect();

        // The strips behind the start, side by side: the tube comes out of one picture of one of them.
        let on = rail.tangent(way.mouth);
        let right = on.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = right.cross(on);
        let turn = Quat::from_mat3(&Mat3::from_cols(-right, up, on));
        let at = rail.position(way.mouth) + on * 0.10 + up * 0.35;
        let mut strip = Parts::new();
        strip.sheet(6, 48, |u, v| {
            let (x, y) = (u - 0.5, (v - 0.5) * 15.0);
            let z = 1.1 * x * x - 0.02 * y * y;
            (Vec3::new(x * HANGS, y * HANGS * 0.6643, z), [x, y])
        });
        let strip = Geometry::custom(strip.mesh());
        let wall = (-2..=7)
            .map(|k: i32| {
                let look = look(STRIP_WGSL)
                    .with_uniform(0, [0.0, 0.0, 1.0, k as f32 + 9.0])
                    .with_uniform(
                        1,
                        [f32::from(u8::from(k == 0)), 0.80 / HANGS, 0.35 / HANGS, 0.0],
                    );
                let off =
                    right * (k as f32 * (HANGS + 0.7)) - on * (0.5 * (k * k) as f32).min(18.0);
                scene.add(
                    unseen(strip.clone(), look, "film-wall")
                        .with_position(at + off)
                        .with_rotation(turn),
                )
            })
            .collect();

        let loops = way
            .loops
            .iter()
            .enumerate()
            .map(|(k, path)| {
                let look = look(STRIP_WGSL).with_uniform(0, [0.0, 0.0, 0.8, k as f32 + 31.0]);
                let mesh = Geometry::custom(path.mesh());
                scene.add(unseen(mesh, look, "film-loop"))
            })
            .collect();
        Self {
            ribbon,
            wall,
            loops,
        }
    }

    /// The rider is `s` metres along the ride, and `wound` metres of film have run; `pulses` run along the ribbon,
    /// and `all` of it is lit.
    pub fn show(
        &self,
        scene: &mut Scene,
        (s, wound): (f32, f32),
        pulses: &[[f32; 4]; 3],
        all: f32,
    ) {
        let time = wound / RUNS;
        for node in &self.ribbon {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [wound, s, 1.05, all];
                shader.uniforms[1..4].copy_from_slice(pulses);
            }
        }
        for (k, node) in self.wall.iter().enumerate() {
            if let Some(shader) = scene.shader_mut(*node) {
                // They run, one up and one down, but for the one that one came by.
                let way = if k % 2 == 0 { 0.10 } else { -0.13 };
                let runs = if k == 2 { 0.0 } else { way * time };
                shader.uniforms[0][0] = runs;
                shader.uniforms[0][2] = 0.85 + 0.5 * all;
            }
        }
        for (k, node) in self.loops.iter().enumerate() {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][0] = time * (0.30 + 0.06 * k as f32);
                shader.uniforms[0][2] = 0.60 + 0.65 * all;
            }
        }
    }
}

/// The ribbon from `from` to `to` metres along `rail`, a little hollow, in lengths.
fn ribbon(rail: &Rail, (from, to): (f32, f32)) -> Vec<MeshData> {
    const LENGTH: f32 = 18.0;
    let pieces = ((to - from) / LENGTH).ceil();
    (0..pieces as u32)
        .map(|piece| {
            let mut parts = Parts::new();
            parts.sheet(8, 60, |u, v| {
                let s = from + (to - from) * (piece as f32 + v) / pieces;
                let (_, right, up) = rail.frame(s);
                let x = u - 0.5;
                let at = rail.position(s) + right * (x * WIDE)
                    - up * (UNDER - 0.16 * (2.0 * x).abs().powf(3.0));
                (at, [x, s])
            });
            parts.mesh()
        })
        .collect()
}

/// A loop of film in the air: where it goes, closed, and how wide it is.
#[derive(Clone, Debug)]
pub struct Loop {
    pub middle: Vec3,
    /// The two ways that it is wide.
    pub axes: (Vec3, Vec3),
    pub wide: f32,
    /// How far it leaves its plane, twice a turn.
    pub waves: f32,
}

impl Loop {
    pub fn at(&self, share: f32) -> Vec3 {
        let (s, c) = (share * TAU).sin_cos();
        let out = self.axes.0.cross(self.axes.1).normalize_or(Vec3::Y);
        self.middle
            + self.axes.0 * c
            + self.axes.1 * s
            + out * (self.waves * (2.0 * share * TAU).sin())
    }

    fn mesh(&self) -> MeshData {
        const STEPS: usize = 180;
        let out = self.axes.0.cross(self.axes.1).normalize_or(Vec3::Y);
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let mut far = vec![0.0];
        for k in 1..=STEPS {
            let step = self
                .at(k as f32 / STEPS as f32)
                .distance(self.at((k - 1) as f32 / STEPS as f32));
            far.push(far[k - 1] + step);
        }
        // A whole number of pictures go round it.
        let long = far[STEPS];
        let many = (long / (self.wide * 0.6643)).round().max(1.0);
        for (k, far) in far.iter().enumerate() {
            let share = k as f32 / STEPS as f32;
            let at = self.at(share);
            let on = (self.at(share + 0.003) - self.at(share - 0.003)).normalize_or(Vec3::X);
            // It turns over a little on its way round.
            let lean = Quat::from_axis_angle(on, 0.35 * (share * TAU + PI * 0.3).sin());
            let side = lean * (out - on * out.dot(on)).normalize_or(Vec3::Y);
            let n = on.cross(side).to_array();
            for x in [-0.5_f32, 0.5] {
                let place = at + side * (x * self.wide);
                (mesh.vertices).push(Vertex::new(place.to_array(), n, [x, far / long * many]));
            }
            if k > 0 {
                let a = (2 * k - 2) as u16;
                mesh.indices.extend([a, a + 1, a + 3, a, a + 3, a + 2]);
            }
        }
        mesh
    }
}
