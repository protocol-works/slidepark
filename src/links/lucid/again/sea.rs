//! Where the river ends: the sea of the last door (`zones/last_door/sea.rs`), under the same sky, and in it
//! the door. It lies there from the first look on, and is as still when one comes to it: in the end it has the very
//! waves it has in the room of the door, wherever one looks.

use relic::prelude::*;

use super::course::Way;
use super::river::dips;
use crate::interact::spec::Pose3;
use crate::links::meshkit::{Batch, smooth};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::{Afar, DAWN_WGSL, LEAST, dawn_there, surface};

/// How wide it is, and how long.
const WIDE: Vec2 = Vec2::new(1900.0, 1580.0);
/// How far beyond the door its middle is: so far that its waves, which are counted from there, are as they are about the
/// door. That is a whole number of waves of both kinds, on both their axes.
const BEYOND_DOOR: f32 = 442.0;
/// How strong its waves are while one is in the valley, from where they would be hard and bright.
const CALMER: [f32; 2] = [0.16, 0.10];
/// Over how many metres the river goes over into it.
const VEIL: f32 = 46.0;
/// How far beyond the end of the river it reaches, and in how many rows of its mesh.
const BEYOND: f32 = 9.0;
const ROWS: u32 = 24;
/// How far to each side of the river it reaches in the end: that is where it is gone.
const BESIDE: f32 = 6.0;

/// The still water as it already lies over the last of the river, thicker and thicker. `uv.y` goes along it.
/// Uniforms: 0 = towards its sun, seconds; 1 = how pale everything is.
const VEIL_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    // Its waves are those of the sea.
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let on = in.world_pos.xz;
    let time = model.custom[0].w;
    let one = sin(dot(on, vec2<f32>(1.48, 1.11)) - time * 0.6 + 2.0 * noise(on * 0.5));
    let two = sin(dot(on, vec2<f32>(-2.35, 4.22)) - time * 1.1 + 3.0 * noise(on * 0.9 + 4.0));
    let wave = (one * vec2<f32>(0.8, 0.6) * 0.030 + two * vec2<f32>(-0.5, 0.9) * 0.022) * exp(-far * 0.05);
    let back = normalize(vec3<f32>(way.x + wave.x, max(-way.y + wave.y, 0.004), way.z + wave.y));
    let sky = dawn_there(back, model.custom[0].xyz, model.custom[0].w, 0.0);
    let shows = 0.35 + 0.65 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 4.0);
    let color = mix(vec3<f32>(0.19, 0.19, 0.25), sky, shows);
    // From afar only the very end of the river is hidden, and near by all of the last stretch.
    let near = smoothstep(0.40, 0.85, model.custom[1].x);
    let thick = mix(smoothstep(0.49, 0.72, in.uv.y), smoothstep(0.0, 0.72, in.uv.y), near);
    // Beyond the end of the river there is only the sea under it, and it ends without an edge.
    let ends = 1.0 - smoothstep(0.85, 1.0, in.uv.y);
    let side = mix(1.0, smoothstep(0.0, 0.18, min(in.uv.x, 1.0 - in.uv.x)), smoothstep(0.47, 0.72, in.uv.y));
    return vec4<f32>(color, thick * ends * side);
}
";

/// See the head of the file.
pub struct Sea {
    veil: NodeId,
    water: NodeId,
    door: Afar,
}

impl Sea {
    /// Lays it, and stands the door in it.
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, way: &Way) -> BuildResult<Self> {
        let Pose3 {
            position: door,
            rotation: turn,
        } = way.door();
        let middle = door + turn * Vec3::NEG_Z * BEYOND_DOOR;
        let water = scene.add_water(
            Water::new(WIDE.x, WIDE.y)
                .with_name("again-sea")
                .with_transform(Transform::from_translation(middle).with_rotation(turn))
                .with_surface(surface()),
        );
        // Over the last of the river, right across it.
        let mut veil = Batch::new();
        let level = middle.y;
        let row = |k: u32| {
            let s = way.stops.sea + BEYOND - (VEIL + BEYOND) * (1.0 - k as f32 / ROWS as f32);
            let (mut at, _, right) = way.water(s);
            at.y = (at.y - dips(way, s)).max(level);
            let sea = way.stops.sea;
            let half = right * (way.half(s) + 0.3 + BESIDE * smooth(sea - 20.0, sea - 6.0, s));
            let over = Vec3::Y * 0.03;
            (at - half + over, at + half + over, k as f32 / ROWS as f32)
        };
        for k in 0..ROWS {
            let ((a, b, u), (d, c, v)) = (row(k), row(k + 1));
            veil.quad(
                [a, b, c, d],
                [[0.0, u], [1.0, u], [1.0, v], [0.0, v]],
                Vec3::Y,
            );
        }
        let look = ShaderMaterial::from_fragment(format!(
            "{DAWN_WGSL}{}{VEIL_WGSL}",
            dawn_there(&way.door())
        ))
        .with_uniform(0, way.dawn().extend(0.0).to_array())
        .with_uniform(1, [0.0; 4])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
        let veil = scene.add(
            Mesh::from_shader(Geometry::custom(veil.finish().swap_remove(0)), look)
                .with_name("again-veil")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
        let door = Afar::new(ctx, scene, &way.door())?;
        Ok(Self { veil, water, door })
    }

    /// The sun is towards `sun`, everything is so far `pale`, and one is so `near` the door.
    pub fn show(&self, scene: &mut Scene, sun: Vec3, (pale, near): (f32, f32), time: f32) {
        if let Some(shader) = scene.shader_mut(self.veil) {
            shader.uniforms[0] = sun.extend(time).to_array();
            shader.uniforms[1][0] = pale;
        }
        if let Some(water) = scene.water_mut(self.water) {
            let last = surface();
            water.surface.caustics = LEAST;
            for (layer, (last, calmer)) in
                (water.surface.layers.iter_mut()).zip(last.layers.iter().zip(CALMER))
            {
                layer.strength = calmer + (last.strength - calmer) * near;
            }
        }
        self.door.show(scene, near, time);
    }
}

#[cfg(test)]
mod tests {
    use super::super::course::{UNDER, way};
    use super::*;

    /// The sea is a little under the river where that ends in it, and reaches from under the land to where the air has
    /// taken everything; and its waves are those about the door.
    #[test]
    fn it_is_the_sea_of_the_door() {
        let way = way();
        let door = way.door();
        let end = way.rail.position(way.stops.sea);
        let lower = end.y - UNDER - door.position.y;
        assert!((0.03..0.08).contains(&lower), "{lower}");
        let ahead = door.rotation.inverse() * (end - door.position);
        assert!(ahead.x.abs() < 0.05 && ahead.z > 60.0, "{ahead}");
        assert!(ahead.z + BEYOND_DOOR + 200.0 < 0.5 * WIDE.y, "{ahead}");
        for (layer, turn) in surface().layers.iter().zip([[0.0, 1.0], [-0.6, 0.8]]) {
            for part in turn.map(|part| part * BEYOND_DOOR / layer.wavelength) {
                assert!((part - part.round()).abs() < 1e-3, "{part}");
            }
        }
    }
}
