//! Where the river ends: the sea of the last door (`zones/last_door/sea.rs`), under the same sky, and in it
//! the door. It lies there from the first look on, and is as still when one comes to it: in the end it has the very
//! waves it has in the room of the door, wherever one looks.

use relic::prelude::*;

use super::course::Way;
use super::river::dips;
use super::sky::Sky;
use crate::interact::spec::Pose3;
use crate::links::meshkit::{Batch, smooth};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::{Afar, LEAST, sees_into, surface};

/// How wide it is, and how long.
const WIDE: Vec2 = Vec2::new(1900.0, 1580.0);
/// How far beyond the door its middle is: so far that its waves, which are counted from there, are as they are about the
/// door. That is a whole number of waves of both kinds, on both their axes.
const BEYOND_DOOR: f32 = 442.0;
/// How strong its waves are while one is in the valley, from where they would be hard and bright.
const CALMER: [f32; 2] = [0.16, 0.10];
/// From how far before the end of the river to how far beyond it there is a skin that takes the one over into the other,
/// and how long a piece of that is, in metres.
const SKIN: (f32, f32) = (76.0, 34.0);
const PIECE: f32 = 2.75;
/// How far to each side of the river it reaches in the end.
const BESIDE: f32 = 5.0;

/// What still water shows along `way` where it leans by `slope`: the sky, and what is under it.
const STILL_WGSL: &str = r"
fn still(way: vec3<f32>, slope: vec2<f32>) -> vec3<f32> {
    let n = normalize(vec3<f32>(slope.x, 1.0, slope.y));
    let to = reflect(way, n);
    let mirrors = 0.2 + 0.8 * pow(1.0 - clamp(-dot(way, n), 0.0, 1.0), 5.0);
    return mix(vec3<f32>(0.19, 0.19, 0.225), sky_now(normalize(vec3<f32>(to.x, max(to.y, 0.004), to.z))), mirrors);
}
";

/// The sea as it comes up the last of the river from both sides of it, and beyond that the last of its current, which
/// runs on in the sea as a lane that is a little smoother. `uv` = from one side to the other, `-1.0..=1.0`, and metres
/// beyond the end of the river. Uniforms: those of the sky, and 5 = how much of all this there is.
const SKIN_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let on = in.world_pos.xz;
    let time = model.custom[3].w;
    let beyond = in.uv.y;
    let aside = in.uv.x;
    // Where the river is under the sea there is only what is left of its current.
    let last = smoothstep(-26.0, -14.0, beyond);
    let far = max(beyond + 14.0, 0.0) / 46.0;
    if (last >= 1.0 && (far > 1.2 || abs(aside) > mix(0.92, 0.45, clamp(far, 0.0, 1.0)) + 0.15)) { discard; }
    // Nothing of it has an edge: long tongues of the one lie in the other, and go with the water.
    let tongues = cloud(vec2<f32>(aside * 3.4 + 0.02 * beyond, (beyond - time * 0.9) * 0.085));
    let comes = beyond + 16.0 * aside * aside + 30.0 * (tongues - 0.5);
    let sea = smoothstep(-62.0, -36.0, comes);
    let narrow = mix(0.92, 0.45, clamp(far, 0.0, 1.0)) + 0.30 * (tongues - 0.5);
    let lane = (1.0 - smoothstep(narrow - 0.40, narrow, abs(aside))) * (1.0 - smoothstep(0.35, 1.0, far + 0.4 * (tongues - 0.5)));
    let edge = 1.0 - smoothstep(0.62, 1.0, abs(aside) + 0.3 * (tongues - 0.5));
    let to = in.world_pos - scene.camera_pos.xyz;
    let way = normalize(to);
    // Whoever looks back sees the hills in the sea, of which this knows nothing.
    let ahead = smoothstep(-0.1, 0.5, dot(way.xz, model.custom[0].xz));
    let there = mix(sea, 0.50 * lane * ahead, last) * mix(1.0, edge, smoothstep(-40.0, -24.0, beyond)) * model.custom[5].x;
    if (there < 0.004) { discard; }
    // Its waves are those of the sea, but for the lane, where fine lines run on.
    let dies = exp(-length(to) * 0.045);
    let points = length(fwidth(on));
    let fine = vec2<f32>(noise(on * 3.1 + time * 0.3), noise(on * 3.1 + 9.0 - time * 0.3)) - 0.5;
    let small = vec2<f32>(noise(on * 7.3 - time * 0.5), noise(on * 7.3 + 4.0 + time * 0.5)) - 0.5;
    var wave = (fine * 0.05 + small * 0.07) * mix(1.0, 0.5, last);
    if (last < 1.0) {
        let one = sin(dot(on, vec2<f32>(1.48, 1.11)) - time * 0.6 + 2.0 * noise(on * 0.5));
        let two = sin(dot(on, vec2<f32>(-2.35, 4.22)) - time * 1.1 + 3.0 * noise(on * 0.9 + 4.0));
        wave += (one * vec2<f32>(0.8, 0.6) + two * vec2<f32>(-0.5, 0.9)) * 0.014 * (1.0 - last);
    }
    if (last < 1.0 && points < 0.07) {
        let least = vec2<f32>(noise(on * 17.0 + time), noise(on * 17.0 + 6.0 - time)) - 0.5;
        wave += least * 0.09 * smoothstep(0.07, 0.02, points) * (1.0 - last);
    }
    wave *= dies;
    // The path of the sun goes on over it: at first as it is on the river, wide close by, and then more and more as it is
    // on the sea, which has its own.
    let sun = model.custom[0].xyz;
    let calms = smoothstep(-46.0, 4.0, beyond);
    let across = dot(normalize(way.xz), vec2<f32>(-sun.z, sun.x)) / (0.026 + 0.15 * max(-way.y, 0.0)) * (1.0 + calms);
    let steep = (-way.y - sun.y) / mix(0.36, 0.12, calms);
    let path = exp(-across * across - max(steep, 0.0) * steep) * step(0.0, dot(way.xz, sun.xz));
    var glint = path * (1.0 - calms);
    if (glint > 0.001) {
        let glints = 0.40 * noise(on * 5.1 + time * vec2<f32>(0.7, -0.5)) + 0.35 * noise(on * 13.0 - time * vec2<f32>(0.4, 0.9)) + 0.25 * noise(on * 29.0 + time * 0.8);
        let sharp = smoothstep(0.56 + 0.05 * calms, 0.80, glints);
        // Within reach they would go past so fast that they flicker: there they fade away.
        let away = smoothstep(2.6, 5.6, length(to));
        glint *= mix(0.004 + 0.046 * away, sharp * sharp, smoothstep(0.11, 0.03, points) * away);
    }
    let shines = vec3<f32>(1.0, 0.74, 0.44) * glint * 16.0;
    return vec4<f32>(still(way, wave) + shines, clamp(there * (1.0 - 0.8 * last * path) + glint * model.custom[5].x, 0.0, 1.0));
}
";

/// How high the water is at `s`, whichever of the two is on top there.
pub fn level(way: &Way, s: f32) -> f32 {
    (way.water(s).0.y - dips(way, s)).max(way.door().position.y)
}

/// See the head of the file.
pub struct Sea {
    skin: NodeId,
    water: NodeId,
    door: Afar,
}

impl Sea {
    /// Lays it, and stands the door in it.
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        way: &Way,
        sky: &Sky,
    ) -> BuildResult<Self> {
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
        let mut skin = Batch::new();
        let row = |k: u32| {
            let beyond = k as f32 * PIECE - SKIN.0;
            let s = way.stops.sea + beyond;
            let (mut at, _, right) = way.water(s);
            at.y = level(way, s) + 0.03;
            let half = right * (way.half(s) + 0.3 + BESIDE * smooth(-44.0, -24.0, beyond));
            (at - half, at + half, beyond)
        };
        for k in 0..((SKIN.0 + SKIN.1) / PIECE) as u32 {
            let ((a, b, u), (d, c, v)) = (row(k), row(k + 1));
            skin.quad(
                [a, b, c, d],
                [[-1.0, u], [1.0, u], [1.0, v], [-1.0, v]],
                Vec3::Y,
            );
        }
        let look = (sky.stuff(&format!("{STILL_WGSL}{SKIN_WGSL}")))
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        let skin = scene.add(
            Mesh::from_shader(Geometry::custom(skin.finish().swap_remove(0)), look)
                .with_name("again-veil")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
        let door = Afar::new(ctx, scene, &way.door())?;
        Ok(Self { skin, water, door })
    }

    /// So much of the river still runs on in it, and one is so `near` the door, under this `sky`.
    pub fn show(&self, scene: &mut Scene, sky: &Sky, (runs_on, near): (f32, f32), time: f32) {
        scene.set_visible(self.skin, runs_on > 0.0);
        if let Some(shader) = scene.shader_mut(self.skin) {
            shader.uniforms[5][0] = runs_on;
        }
        sky.tell(scene, self.skin);
        if let Some(water) = scene.water_mut(self.water) {
            let last = surface();
            // Out on the open sea one does not see into it any more, as when one comes into the room.
            water.surface.clarity = sees_into(near);
            // It has them before one is out on it.
            let near = smooth(0.0, 0.45, near);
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
        assert!(ahead.x.abs() < 0.05 && ahead.z > 50.0, "{ahead}");
        assert!(ahead.z + BEYOND_DOOR + 200.0 < 0.5 * WIDE.y, "{ahead}");
        for (layer, turn) in surface().layers.iter().zip([[0.0, 1.0], [-0.6, 0.8]]) {
            for part in turn.map(|part| part * BEYOND_DOOR / layer.wavelength) {
                assert!((part - part.round()).abs() < 1e-3, "{part}");
            }
        }
    }
}
