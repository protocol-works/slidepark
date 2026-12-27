//! The mist that rises from the shore once one is out on the sea, and takes the valley: before the last door there is
//! nothing but the sea, wherever one looks.

use relic::prelude::*;

use super::course::Way;
use crate::links::meshkit::Batch;
use crate::zones::{DAWN_WGSL, dawn_there};

/// Where it stands: metres to each side of the river, and out from its end. It goes round the hills on both sides, which
/// reach further out than the valley between them.
const STANDS: [(f32, f32); 5] = [
    (0.0, 21.0),
    (110.0, 21.0),
    (200.0, 70.0),
    (270.0, 84.0),
    (WIDE, 96.0),
];
/// How much of it there has to be until nobody sees the valley behind it, as a share.
pub const HIDES: f32 = 0.9;
/// How wide it is to each side, and how high.
const WIDE: f32 = 720.0;
const HIGH: f32 = 90.0;

/// Its colour is that of the sky behind it, so that nobody sees where it ends. Uniforms: 0 = towards the sun, seconds;
/// 1 = how much of it there is. `uv` = metres along the shore, and over the water.
const MIST_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let there = model.custom[1].x;
    let time = model.custom[0].w;
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let color = dawn_there(way, model.custom[0].xyz, time, 1.0);
    // It comes up from the water in long soft banks.
    let on = in.uv;
    let banks = cloud(vec2<f32>(on.x * 0.021 + time * 0.020, on.y * 0.055 - time * 0.012));
    let up = on.y / 90.0 + 0.34 * (banks - 0.5);
    let front = there * 1.75 - 0.22;
    let thick = smoothstep(0.0, 0.62, front - up);
    // Seen from nearer than this one would be in it.
    let near = smoothstep(3.0, 14.0, distance(in.world_pos, scene.camera_pos.xyz));
    // Nor does anybody see where it ends beside the hills.
    let aside = 1.0 - smoothstep(520.0, 720.0, abs(on.x));
    // Once it has all of the valley, one sees the water going on into it at its foot.
    let foot = mix(1.0, smoothstep(0.12, 0.90, on.y), smoothstep(HIDES, 1.0, there));
    return vec4<f32>(color, thick * near * aside * foot);
}
";

/// See the head of the file.
pub struct Mist(NodeId);

impl Mist {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let (at, on, right) = way.water(way.stops.sea);
        let foot = |(side, out): (f32, f32)| at + right * side + on * out - Vec3::Y * 0.2;
        let mut wall = Batch::new();
        for pair in STANDS.windows(2) {
            for side in [-1.0, 1.0] {
                let ends = [pair[0], pair[1]].map(|(aside, out)| (side * aside, out));
                let [a, b] = ends.map(foot);
                let up = Vec3::Y * HIGH;
                wall.quad(
                    [a, b, b + up, a + up],
                    [
                        [ends[0].0, 0.0],
                        [ends[1].0, 0.0],
                        [ends[1].0, HIGH],
                        [ends[0].0, HIGH],
                    ],
                    on,
                );
            }
        }
        let look = ShaderMaterial::from_fragment(format!(
            "const HIDES = {HIDES:?};{DAWN_WGSL}{}{MIST_WGSL}",
            dawn_there(&way.door())
        ))
        .with_uniform(0, [0.0, 0.0, 1.0, 0.0])
        .with_uniform(1, [0.0; 4])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
        Self(
            scene.add(
                Mesh::from_shader(Geometry::custom(wall.finish().swap_remove(0)), look)
                    .with_name("again-mist")
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false),
            ),
        )
    }

    /// So much of it is `there`, with the sun towards `sun`.
    pub fn show(&self, scene: &mut Scene, sun: Vec3, there: f32, time: f32) {
        scene.set_visible(self.0, there > 0.0);
        if let Some(shader) = scene.shader_mut(self.0) {
            shader.uniforms[0] = sun.extend(time).to_array();
            shader.uniforms[1][0] = there;
        }
    }
}
