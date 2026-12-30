//! The mist that rises from the shore once one is out on the sea, and takes the valley: before the last door there is
//! nothing but the sea, wherever one looks.

use relic::prelude::*;

use super::course::Way;
use super::sky::Sky;
use crate::links::meshkit::Batch;

/// Where it stands: metres to each side of the river, and out from its end. It goes round the hills on both sides, which
/// reach further out than the valley between them.
const STANDS: [(f32, f32); 7] = [
    (0.0, -MISSES),
    (60.0, -6.0),
    (80.0, 6.0),
    (120.0, 21.0),
    (200.0, 70.0),
    (270.0, 84.0),
    (WIDE, 96.0),
];
/// How far before the end of the river it stands across that: there is nothing more of it there by then.
pub const MISSES: f32 = 12.0;
/// How much of it there has to be until nobody sees the valley behind it, as a share.
pub const HIDES: f32 = 0.9;
/// How wide it is to each side, and how high.
const WIDE: f32 = 720.0;
const HIGH: f32 = 90.0;
/// How far it lies on the water before that, so that there is no line where it begins.
const LIES: f32 = 14.0;

/// Its colour is that of the sky behind it, so that nobody sees where it ends. Uniforms: those of
/// the sky, and 5 = how much of it there is. `uv` = metres along the shore, and over the water:
/// less than nothing are those out on it.
const MIST_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let there = model.custom[5].x;
    let time = model.custom[3].w;
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let color = sky_now(way);
    // It comes up from the water in long soft banks.
    let on = in.uv;
    let banks = cloud(vec2<f32>(on.x * 0.021 + time * 0.020, on.y * 0.055 - time * 0.012));
    let up = max(on.y, 0.0) / 90.0 + 0.34 * (banks - 0.5);
    let lies = smoothstep(-14.0, -0.5, on.y * (1.0 + 1.5 * banks));
    let front = there * 1.75 - 0.22;
    let thick = smoothstep(0.0, 0.62, front - up);
    // Seen from nearer than this one would be in it.
    let near = smoothstep(3.0, 14.0, distance(in.world_pos, scene.camera_pos.xyz));
    // Nor does anybody see where it ends beside the hills.
    let aside = 1.0 - smoothstep(520.0, 720.0, abs(on.x));
    // Once it has all of the valley, it goes itself, and there is the sea behind it.
    let stays = 1.0 - smoothstep(HIDES, 1.0, there);
    return vec4<f32>(color, thick * lies * near * aside * stays);
}
";

/// See the head of the file.
pub struct Mist(NodeId);

impl Mist {
    pub fn new(scene: &mut Scene, way: &Way, sky: &Sky) -> Self {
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
                let [a, b] = [a, b].map(|at| at + Vec3::Y * 0.2);
                let out = on * LIES;
                wall.quad(
                    [a, b, b + out, a + out],
                    [
                        [ends[0].0, 0.0],
                        [ends[1].0, 0.0],
                        [ends[1].0, -LIES],
                        [ends[0].0, -LIES],
                    ],
                    Vec3::Y,
                );
            }
        }
        let look = (sky.stuff(&format!("const HIDES = {HIDES:?};{MIST_WGSL}")))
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

    /// So much of it is `there`, under this `sky`.
    pub fn show(&self, scene: &mut Scene, sky: &Sky, there: f32) {
        scene.set_visible(self.0, there > 0.0 && there < 1.0);
        if let Some(shader) = scene.shader_mut(self.0) {
            shader.uniforms[5][0] = there;
        }
        sky.tell(scene, self.0);
    }
}
