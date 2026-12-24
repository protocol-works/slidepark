//! Panes that have come loose from the rose: as one comes near they drift out of it to both sides of the
//! river, turn over once or twice as leaves do on a calm day, and one goes by between them.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::course::Way;
use crate::links::meshkit::{hash1, smooth};
use crate::sea::MODULE_WGSL;
use crate::vision::petal;

const MANY: usize = 26;
/// How far before the rose the first of them hangs, and the last.
const HANGS: (f32, f32) = (122.0, 18.0);
/// How long and how wide the largest are.
const SIZE: (f32, f32) = (3.4, 2.3);
/// The nearest that any comes to the way of the rider's eye, metres.
#[cfg(test)]
const NEAR: f32 = 2.4;

/// Uniforms as the rose's, but 1 = (which it is, how far out in the rose it was, how wide it is).
const LOOSE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> Glass {
    let at = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    var out: Glass;
    out.clip_pos = scene.view_proj * vec4<f32>(at, 1.0);
    out.world_pos = at;
    out.world_normal = normalize((model.normal_mat * vec4<f32>(unpacked(v.normal_oct), 0.0)).xyz);
    out.uv = vec2<f32>(v.pos.x + 0.5, v.uv.y);
    out.own = model.custom[1].xyz;
    return out;
}
"#;

/// Where along the river pane `k` hangs, in metres before the rose.
fn hangs(k: usize) -> f32 {
    HANGS.0 + (HANGS.1 - HANGS.0) * (k as f32 + 0.6 * hash1(k as u32, 971)) / MANY as f32
}

/// How far out in the rose it was, and how large it is.
fn was(k: usize) -> (f32, f32) {
    (
        18.0 + 46.0 * hash1(k as u32, 972),
        0.6 + 0.4 * hash1(k as u32, 973),
    )
}

/// Pane `k` for a rider at `s`, with the middle of the rose at `rose`: where its middle is, and how it is
/// turned. Before it has come loose, and once it is far behind, there is none.
fn drifts(way: &Way, k: usize, (s, time): (f32, f32), rose: Vec3) -> Option<(Vec3, Quat)> {
    let n = k as u32;
    let home = way.stops.rose - hangs(k);
    let past = s - home;
    if !(-104.0..24.0).contains(&past) || s > way.stops.rose - 3.0 {
        return None;
    }
    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
    let (at, on, right) = way.water(home);
    let aside = 4.4 + 5.0 * hash1(n, 974);
    let over = 3.5 + 6.5 * hash1(n, 975) + 0.03 * past;
    let there = at + right * (side * aside) + Vec3::Y * over;
    // It leaves the rose on the side on which it goes by.
    let (out, _) = was(k);
    let a = (0.08 + 0.40 * hash1(n, 976)) * PI;
    let from = rose + (right * (side * a.cos()) + Vec3::Y * a.sin()) * out;
    let gone = smooth(-104.0, -14.0, past);
    let lifts = Vec3::Y * (7.0 * (PI * gone).sin());
    let spins = Vec3::new(hash1(n, 977) - 0.5, 0.4, hash1(n, 978) - 0.5).normalize_or(Vec3::Y);
    let faces = Quat::from_rotation_y((-on.x).atan2(-on.z));
    let turn = Quat::from_axis_angle(
        spins,
        side * (2.6 * gone + 0.22 * time) * gone.min(0.2) * 5.0,
    ) * faces
        * Quat::from_rotation_z(side * (a - 0.5 * PI));
    Some((from.lerp(there, gone) + lifts, turn))
}

/// See the head of the file.
pub struct Loose {
    panes: [NodeId; MANY],
}

impl Loose {
    /// All of them, of the glass that `glass` tells and `look` colours.
    pub fn new(scene: &mut Scene, (consts, glass): (&str, &str), hues: [u32; 6]) -> Self {
        let mut look = ShaderMaterial::new(format!("{MODULE_WGSL}{consts}{glass}{LOOSE_WGSL}"))
            .with_uniform(0, [0.0, 1.0, 0.0, 0.0])
            .with_double_sided(true);
        for (k, hex) in hues.into_iter().enumerate() {
            look = look.with_uniform_color_hex(2 + k, hex, 1.0);
        }
        let mut shape = petal(false, 8);
        for v in &mut shape.vertices {
            v.pos[1] -= 0.5;
        }
        let shape = Geometry::custom(shape);
        let panes = std::array::from_fn(|k| {
            let (out, size) = was(k);
            let own = [k as f32 * 7.0, out / super::WIDE, SIZE.1 * size, 0.0];
            let node = scene.add(
                Mesh::from_shader(shape.clone(), look.clone().with_uniform(1, own))
                    .with_name("again-loose")
                    .with_scale(Vec3::new(SIZE.1, SIZE.0, SIZE.1) * size)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false),
            );
            scene.set_visible(node, false);
            node
        });
        Self { panes }
    }

    /// For a rider at `s`.
    pub fn show(&self, scene: &mut Scene, way: &Way, (s, time): (f32, f32), rose: Vec3) {
        for (k, node) in self.panes.iter().enumerate() {
            let place = drifts(way, k, (s, time), rose);
            if let Some(transform) = scene.transform_mut(*node) {
                transform.visible = place.is_some();
                if let Some((at, turn)) = place {
                    transform.position = at;
                    transform.rotation = turn;
                }
            }
            if let Some(shader) = scene.shader_mut(*node).filter(|_| place.is_some()) {
                shader.uniforms[0][0] = time;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::course::way;
    use super::*;

    /// They come by near enough to be seen and never into anybody's face, and none of them hurries.
    #[test]
    fn they_drift_by_and_touch_nobody() {
        let way = way();
        let rose = way.water(way.stops.rose).0 + Vec3::Y * super::super::OVER;
        for k in 0..MANY {
            let mut last: Option<Vec3> = None;
            let mut nearest = f32::MAX;
            let mut s = way.stops.rose - 240.0;
            while s < way.stops.rose {
                if let Some((at, _)) = drifts(way, k, (s, way.when(s)), rose) {
                    nearest = nearest.min(at.distance(way.rail.position(s)) - 0.5 * SIZE.0);
                    if let Some(last) = last {
                        assert!(at.distance(last) < 2.6, "pane {k} hurries at {s}");
                    }
                    last = Some(at);
                }
                s += 1.0;
            }
            assert!((NEAR..12.0).contains(&nearest), "pane {k}: {nearest} m");
        }
    }
}
