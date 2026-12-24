//! The evening of the last tram: the sun is lower than on the first lap and goes down on the way up,
//! and before the car is in the cloud it is the blue hour. Then there is light in the windows again,
//! on the posts of the paths, under the canopy of the cinema and along the strings of the glasshouse,
//! and by the line itself hang lamps. They come on one after the other.

use relic::core::Vertex;
use relic::prelude::*;

use super::line::{self, along};
use crate::links::hill::{CINEMA, GREENHOUSE, OBSERVATORY};
use crate::links::meshkit::{Batch, add_batch, hash1, smooth};
use crate::sea::MODULE_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// How far the evening has gone, second by second: `0.0` is the light of the first lap, `1.0` the blue
/// hour.
const GOES: [(f32, f32); 4] = [(0.0, 0.16), (8.0, 0.26), (24.0, 0.74), (36.0, 1.0)];

/// See [`GOES`].
pub(super) fn gone(ride: f32) -> f32 {
    let mut gone = GOES[0].1;
    // Without a stop at each of the times.
    for pair in GOES.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        gone += (to - from) * ((ride - a) / (b - a)).clamp(0.0, 1.0);
    }
    gone
}

/// Metres between two lamps of the line, the first of them and the last, how far they stand from the
/// middle of the track, on the passenger's side, and how high they hang over the rails.
const APART: f32 = 27.0;
const FIRST: f32 = 119.0;
const LAST: f32 = 345.0;
const ASIDE: f32 = 2.45;
const HIGH: f32 = 2.95;

/// Lamps as one sees them from far off: a bright spot and the glow round it, turned to the eye. In a
/// vertex `u` is a corner and which of sixteen comes on when, `v` the other corner and how large it is.
/// Uniform 0 = (how far the evening has gone, how much of it is behind cloud).
const GLOW_WGSL: &str = r#"
struct Lamp {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) on: f32,
    @location(2) far: f32,
};
@vertex
fn vs_main(v: VertIn) -> Lamp {
    let turn = floor(v.uv.x * 0.5);
    let size = floor(v.uv.y * 0.5) * 0.1;
    let corner = vec2<f32>(v.uv.x - 2.0 * turn, v.uv.y - 20.0 * size) * 2.0 - 1.0;
    let to = scene.camera_pos.xyz - v.pos;
    let far = length(to);
    let z = to / max(far, 0.01);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), z));
    let y = cross(z, x);
    // Never smaller than a point of light is to the eye.
    let wide = size * (1.0 + 0.012 * far);
    var out: Lamp;
    out.clip_pos = scene.view_proj * vec4<f32>(v.pos + (x * corner.x + y * corner.y) * wide + z * min(0.25, 0.3 * far), 1.0);
    out.corner = corner;
    let starts = 0.30 + 0.034 * turn;
    out.on = smoothstep(starts, starts + 0.10, model.custom[0].x) * (1.0 - model.custom[0].y);
    out.far = far;
    return out;
}
@fragment
fn fs_main(in: Lamp) -> @location(0) vec4<f32> {
    let r = length(in.corner);
    let soft = exp(-r * r * 10.0) * 0.40 + exp(-r * 5.0) * 0.30 * smoothstep(1.0, 0.55, r);
    let core = smoothstep(0.115, 0.05, r) * 3.2;
    let haze = exp(-max(in.far - 20.0, 0.0) / 420.0);
    return vec4<f32>((vec3<f32>(1.0, 0.52, 0.19) * soft + vec3<f32>(1.0, 0.74, 0.42) * core) * in.on * haze, 1.0);
}
"#;

/// Windows with somebody at home: `u` holds when the light comes on, as in [`GLOW_WGSL`].
const PANES_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let turn = floor(in.uv.x * 0.5);
    let p = vec2<f32>(in.uv.x - 2.0 * turn, in.uv.y);
    let starts = 0.30 + 0.034 * turn;
    let on = smoothstep(starts, starts + 0.12, model.custom[0].x) * (1.0 - model.custom[0].y);
    // An arched head, and glazing bars.
    let head = smoothstep(1.02, 0.97, length(vec2<f32>((p.x - 0.5) * 2.0, max(p.y - 0.76, 0.0) * 4.2)));
    let bars = smoothstep(0.03, 0.06, abs(fract(p.x * 3.0 + 0.5) - 0.5)) * smoothstep(0.03, 0.06, abs(fract(p.y * 5.0 + 0.5) - 0.5));
    let edge = smoothstep(0.02, 0.06, p.x) * smoothstep(0.98, 0.94, p.x) * smoothstep(0.01, 0.04, p.y);
    // A lamp somewhere in the room.
    let lamp = 0.45 + 0.75 * exp(-dot(p - vec2<f32>(0.4, 0.62), p - vec2<f32>(0.4, 0.62)) * 7.0);
    return vec4<f32>(vec3<f32>(1.0, 0.50, 0.17) * 1.25 * lamp * head * bars * edge * on, 1.0);
}
"#;

/// Everything that is lit by itself, and what of the hill has the light of the first lap in it.
pub(super) struct Evening {
    glow: NodeId,
    panes: NodeId,
    /// The lamps by the line, by their numbers in the scene, and where along it each is.
    line: Vec<(usize, f32)>,
    /// Those in the glasshouse.
    house: Vec<usize>,
    /// Old glass and mist: the numbers they were lit with.
    lit: Vec<(NodeId, [[f32; 4]; 3], bool)>,
}

impl Evening {
    /// Lights the hill of `scene`, which holds that and nothing else yet. `posts` are the lanterns of
    /// its lamp posts.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        posts: &[Vec3],
    ) -> BuildResult<Self> {
        let lit = (scene.meshes().iter())
            .filter_map(|mesh| {
                let shader = mesh.shader.as_ref()?;
                let name = &scene.graph().node(mesh.node)?.name;
                let day = std::array::from_fn(|k| shader.uniforms[k + 1]);
                (name != "sky-dome").then(|| (mesh.node, day, name == "valley-fog"))
            })
            .collect();
        let mut glow = MeshData::new(Vec::new(), Vec::new());
        let mut lamp = |at: Vec3, turn: f32, size: f32| {
            let base = glow.vertices.len() as u16;
            for (u, v) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                let uv = [u + 2.0 * turn.floor(), v + 2.0 * (size * 10.0).round()];
                glow.vertices
                    .push(Vertex::new(at.to_array(), [0.0, 1.0, 0.0], uv));
            }
            glow.indices
                .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        };
        for (k, at) in posts.iter().enumerate() {
            lamp(*at, 15.0 * hash1(k as u32, 610), 1.4);
        }
        // From post to post hang strings of small ones, as on every last evening of a summer.
        for (k, pair) in posts.windows(2).enumerate() {
            let far = pair[0].distance(pair[1]);
            if !(6.0..46.0).contains(&far) {
                continue;
            }
            let bulbs = (far / 2.4) as u32;
            for n in 1..bulbs {
                let along = n as f32 / bulbs as f32;
                let sag = Vec3::Y * (0.035 * far * 4.0 * along * (1.0 - along));
                lamp(
                    pair[0].lerp(pair[1], along) - sag,
                    3.0 + 9.0 * hash1(k as u32, 613),
                    0.5,
                );
            }
        }
        // Strings of lamps along the nave of the glasshouse and down its aisles.
        for (row, (y, z)) in [(9.4, 0.0), (5.0, 4.4), (5.0, -4.4)]
            .into_iter()
            .enumerate()
        {
            for k in 0..13_u32 {
                let x = -13.2 + 2.2 * k as f32;
                let sag = 0.35 * ((k % 4) as f32 / 4.0 * std::f32::consts::PI).sin();
                lamp(
                    GREENHOUSE + Vec3::new(x, y - sag, z),
                    3.0 + k as f32 * 0.5 + row as f32,
                    0.7,
                );
            }
        }
        lamp(GREENHOUSE + Vec3::Y * 5.0, 5.0, 15.0);
        // Under the canopy of the cinema, and in its doorway.
        for k in 0..8_u32 {
            let x = -4.0 + 8.0 * k as f32 / 7.0;
            lamp(CINEMA + Vec3::new(x, 3.05, 14.0), 6.0 + (k % 3) as f32, 0.6);
        }
        lamp(CINEMA + Vec3::new(0.0, 3.4, 15.0), 6.0, 7.0);

        // The windows of the observatory (`hill/observatory.rs`): two storeys, eight bays, and no lower
        // one at the door and behind the porch.
        let mut panes = MeshData::new(Vec::new(), Vec::new());
        for bay in 0..8_u32 {
            for (storey, (y0, y1)) in [(1.75, 4.1), (5.6, 8.0)].into_iter().enumerate() {
                let dark = hash1(bay * 2 + storey as u32, 611) < 0.25;
                if bay == 7 || (bay == 2 && storey == 0) || dark {
                    continue;
                }
                let out = |k: f32| {
                    let a = k / 64.0 * std::f32::consts::TAU;
                    Vec3::new(a.cos(), 0.0, a.sin())
                };
                let k = bay as f32 * 8.0;
                let normal = out(k + 1.0);
                let back = -normal * 0.385;
                let (a, b) = (out(k) * 6.5 + back, out(k + 2.0) * 6.5 + back);
                let turn = 2.0 * (4.0 + 9.0 * hash1(bay * 2 + storey as u32, 612)).floor();
                let base = panes.vertices.len() as u16;
                for (p, y, u, v) in [
                    (a, y0, 0.0, 0.0),
                    (b, y0, 1.0, 0.0),
                    (b, y1, 1.0, 1.0),
                    (a, y1, 0.0, 1.0),
                ] {
                    let at = OBSERVATORY + p + Vec3::Y * y;
                    panes.vertices.push(Vertex::new(
                        at.to_array(),
                        normal.to_array(),
                        [u * 0.999 + turn, v],
                    ));
                }
                panes
                    .indices
                    .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
            }
        }

        // The lamps by the line: a bent pipe on the end of a sleeper with an enamelled shade on it.
        let rail = line::middle();
        let mut iron = Batch::new();
        let mut shades = Batch::new();
        let mut lights = Vec::new();
        let count = ((LAST - FIRST) / APART) as u32;
        for k in 0..=count {
            let s = FIRST + APART * k as f32;
            let (_, right, _) = rail.level_frame(s);
            let foot = rail.position(s) + right * 1.02 - Vec3::Y * 0.22;
            let p = |x: f32, y: f32| foot + right * x + Vec3::Y * y;
            let bulb = p(ASIDE - 1.02, HIGH + 0.22);
            let bend = [
                p(0.0, 0.0),
                p(1.95, 0.10),
                p(2.02, 0.5),
                p(2.02, 3.1),
                p(1.96, 3.45),
                p(1.75, 3.62),
                p(1.50, 3.55),
                bulb + Vec3::Y * 0.22,
            ];
            for pair in bend.windows(2) {
                iron.rod(pair[0], pair[1], 0.026, 7);
            }
            shades.cone(bulb + Vec3::Y * 0.02, bulb + Vec3::Y * 0.24, 0.23, 0.05, 18);
            lamp(bulb - Vec3::Y * 0.03, 0.4 * (k + 3) as f32, 0.8);
            let light = PointLight::new(bulb - Vec3::Y * 0.1, 0xffb060, 0.0, 9.0);
            lights.push((scene.add_point_light(light), s));
        }
        let dark = (ctx.material(scene, "tram_paint", 1.4)?).with_color_hex(0x2c3a36);
        let enamel = (ctx.material(scene, "tram_paint", 1.4)?)
            .with_color_hex(0x35584c)
            .with_double_sided(true);
        add_batch(scene, iron, dark, "late-lamps", false);
        add_batch(scene, shades, enamel, "late-lamps", false);

        let house = [-9.0, 0.0, 9.0]
            .map(|x| {
                let at = GREENHOUSE + Vec3::new(x, 5.2, 0.0);
                scene.add_point_light(PointLight::new(at, 0xffa050, 0.0, 17.0))
            })
            .to_vec();
        let mut unseen = |mesh: MeshData, shader: ShaderMaterial, name: &str| {
            scene.add(
                Mesh::from_shader(
                    Geometry::custom(mesh),
                    shader
                        .additive()
                        .with_depth_write(false)
                        .with_double_sided(true),
                )
                .with_name(name)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
            )
        };
        let shader = ShaderMaterial::new(format!("{MODULE_WGSL}{GLOW_WGSL}"));
        let glow = unseen(glow, shader, "late-glows");
        let panes = unseen(
            panes,
            ShaderMaterial::from_fragment(PANES_WGSL),
            "late-panes",
        );
        Ok(Self {
            glow,
            panes,
            line: lights,
            house,
            lit,
        })
    }

    /// Makes it as late as it is after `ride` seconds, `s` metres on. `cloud` is how much of that is
    /// between.
    pub(super) fn show(&self, scene: &mut Scene, ride: f32, s: f32, cloud: f32) {
        let gone = gone(ride);
        let there = ride < super::sky::GONE && super::passage::opens(ride);
        for node in [self.glow, self.panes] {
            scene.set_visible(node, there);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [gone, cloud, 0.0, 0.0];
            }
        }
        let lights = scene.point_lights_mut();
        for (k, (index, at)) in self.line.iter().enumerate() {
            if let Some(light) = lights.get_mut(*index) {
                let near = smooth(34.0, 22.0, (at - s).abs());
                let from = 0.30 + 0.034 * (0.4 * (k + 3) as f32).floor();
                light.intensity = 5.0 * near * smooth(from, from + 0.1, gone) * (1.0 - cloud);
            }
        }
        for index in &self.house {
            if let Some(light) = lights.get_mut(*index) {
                light.intensity = if there {
                    26.0 * smooth(0.42, 0.75, gone)
                } else {
                    0.0
                };
            }
        }
        if !there {
            return;
        }
        // Nothing glows against a sun that has gone.
        let sun = 1.0 - smooth(0.25, 0.85, gone);
        let sky = [0.42, 0.50, 0.78].map(|c| 1.0 + (c - 1.0) * gone);
        for (node, day, mist) in &self.lit {
            let Some(shader) = scene.shader_mut(*node) else {
                continue;
            };
            if *mist {
                let cold = Vec3::new(0.15, 0.17, 0.29);
                let [r, g, b, a] = day[0];
                let now = Vec3::new(r, g, b).lerp(cold, along(&[(0.1, 0.0), (0.8, 1.0)], gone));
                shader.uniforms[1] = now.extend(a).to_array();
                continue;
            }
            let [r, g, b, a] = day[0];
            shader.uniforms[1] = [r * sun, g * sun * (0.6 + 0.4 * sun), b * sun * sun, a];
            for (k, day) in day.iter().enumerate().skip(1) {
                let dim = 1.0 - 0.45 * gone;
                shader.uniforms[k + 1] = [
                    day[0] * sky[0] * dim,
                    day[1] * sky[1] * dim,
                    day[2] * sky[2] * dim,
                    day[3],
                ];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::late::line::CRUISE;
    use crate::links::tram::car::HALF_WIDTH;

    /// The lamps by the line go by no more than once in two seconds, and clear of the car.
    #[test]
    fn the_lamps_go_by_slowly() {
        const { assert!(APART / CRUISE > 2.0) };
        const { assert!(ASIDE - 0.24 - HALF_WIDTH > 0.6) };
        assert!(gone(0.0) < 0.2 && gone(36.0) > 0.99);
        for tick in 0..400 {
            let t = tick as f32 * 0.1;
            assert!(
                gone(t + 0.1) - gone(t) < 0.004,
                "it gets dark in a jump at {t}"
            );
        }
    }
}
