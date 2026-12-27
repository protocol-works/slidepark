//! The thread of gold light that stands over each star that has fallen, up through the cloud, so that it is seen from
//! every island by night; and the light of the telescope, which goes to the star it was turned to.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::plan::{CAUGHT, SCOPE};
use super::super::state::scope::shown_at;
use super::super::state::{STARS, Sky};
use super::unseen;
use crate::sea::MODULE_WGSL;

/// How far over the star a thread goes, and at least how high.
const LONG: f32 = 9.0;
const HIGH: f32 = 13.0;
/// How bright it is by night, and how much brighter while the telescope shows its star.
const NIGHT: f32 = 0.9;
const SHOWN: f32 = 1.4;
/// Where the tube of the telescope ends.
const TUBE: f32 = 0.66;

/// A straight line of light. `uv.x` is how far along; uniform 0 = where it starts and how bright it is, 1 = where it
/// ends and how wide it is, 2 = (how far it has come, how much of its end is thin air).
const THREAD_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) left: f32,
};
@vertex
fn vs_main(v: VertIn) -> Lit {
    let start = model.custom[0].xyz;
    let way = (model.custom[1].xyz - start) * model.custom[2].x;
    let p = start + way * v.uv.x;
    let away = p - scene.camera_pos.xyz;
    let side = normalize(cross(away, way));
    // Far off it stays a few points of the picture wide, and gets fainter for it.
    let own = model.custom[1].w;
    let wide = max(own, length(away) * 0.0055);
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(p + side * v.uv.y * wide, 1.0);
    out.at = v.uv;
    out.left = mix(1.0, own / wide, 0.30);
    return out;
}
@fragment
fn fs_main(in: Lit) -> @location(0) vec4<f32> {
    let r = abs(in.at.y);
    let glow = exp(-r * r * 40.0) * 1.2 + exp(-r * 4.5) * (1.0 - r) * 0.45;
    let ends = 1.0 - smoothstep(1.0 - model.custom[2].y, 1.0, in.at.x);
    // Something goes up in it, slowly.
    let runs = 0.86 + 0.14 * sin(in.at.x * 31.0 - scene.time.x * 1.6);
    return vec4<f32>(mix(vec3<f32>(1.0, 0.42, 0.09), vec3<f32>(1.0, 0.76, 0.38), exp(-r * 9.0)) * glow * ends * runs * in.left * model.custom[0].w, 1.0);
}
"#;

/// Its mesh.
fn thread() -> MeshData {
    const STEPS: u16 = 16;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=STEPS {
        let k = f32::from(i) / f32::from(STEPS);
        for side in [-1.0, 1.0] {
            (mesh.vertices).push(Vertex::new([k, 0.0, 0.0], [0.0, 1.0, 0.0], [k, side]));
        }
        if i < STEPS {
            let a = i * 2;
            mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
    mesh
}

/// All of them, and how bright each is just now.
pub struct Threads {
    over: [(NodeId, f32); STARS],
    beam: NodeId,
    tube: NodeId,
    then: f32,
}

impl Threads {
    /// `tube` is the telescope, which points along its own `Y`.
    pub fn new(scene: &mut Scene, tube: NodeId) -> Self {
        let mesh = Geometry::custom(thread());
        let mut one = |name| {
            let look = ShaderMaterial::new(format!("{MODULE_WGSL}{THREAD_WGSL}"))
                .additive()
                .with_depth_write(false)
                .with_double_sided(true);
            scene.add(unseen(mesh.clone(), look, name))
        };
        Self {
            over: std::array::from_fn(|_| (one("star-thread"), 0.0)),
            beam: one("telescope-light"),
            tube,
            then: 0.0,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let shines = sky.scope.shines();
        for (index, (node, bright)) in self.over.iter_mut().enumerate() {
            let star = &sky.things[index];
            let shown = shines.map_or(0.0, |(of, came, left)| {
                f32::from(u8::from(of == index && came >= 1.0)) * left
            });
            // The one that falls is only marked where it can be had.
            let night = f32::from(u8::from(star.waits() && !sky.wet));
            let to = NIGHT * night + SHOWN * shown;
            *bright += (to - *bright) * (1.0 - (-dt * 2.5).exp());
            scene.set_visible(*node, *bright > 0.01);
            let Some(shader) = scene.shader_mut(*node) else {
                continue;
            };
            let from = if star.waits() {
                star.pose.position
            } else {
                CAUGHT
            };
            let to = from.with_y((from.y + LONG).max(HIGH));
            shader.uniforms[0] = from.extend(*bright).to_array();
            shader.uniforms[1] = to.extend(0.055).to_array();
            shader.uniforms[2] = [1.0, 0.45, 0.0, 0.0];
        }
        if let Some(place) = scene.transform_mut(self.tube) {
            place.rotation = Quat::from_rotation_arc(Vec3::Y, sky.scope.way);
        }
        scene.set_visible(self.beam, shines.is_some());
        if let (Some((star, came, left)), Some(shader)) = (shines, scene.shader_mut(self.beam)) {
            let from = SCOPE + sky.scope.way * TUBE;
            shader.uniforms[0] = from.extend(0.8 * left).to_array();
            shader.uniforms[1] = shown_at(&sky.things[star]).extend(0.045).to_array();
            shader.uniforms[2] = [came.max(0.02), 0.02, 0.0, 0.0];
        }
    }
}
