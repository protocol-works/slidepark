//! The end of the first slide that leads under the hill: the numbers of the hall's nine mouths
//! along the outside of the last bend, counting down to it. Two of them have changed places.

use relic::prelude::*;

use super::super::super::first::BINDINGS_WGSL;
use super::super::stretch::{PLACE_WGSL, Stretch, THROUGH_THE_WALL_WGSL};
use super::{DOWN_WGSL, LEAD, aloft, beyond, inside, put_down};
use crate::assets::{TexKind, register};
use crate::links::meshkit::Batch;
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// In the order in which one comes by them.
const ORDER: [u32; 9] = [9, 8, 7, 6, 5, 4, 2, 3, 1];
/// The middle of the last one, in metres before the course ends; from one to the next; half the
/// length and half the height of the square a digit is drawn in.
const LAST: f32 = 0.55;
const PITCH: f32 = 2.44;
const HALF: Vec2 = Vec2::new(0.86, 0.51);
/// How high on the wall their middles are, in radians round from the bottom.
const HIGH: f32 = 2.10;

/// Sprayed on through a stencil long ago. `uv` = the digit, and on from it, in cells of the sheet.
const PAINT_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    return shown(brought_down(v.pos), unpacked(v.normal_oct), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sheet = textureSample(tex0, tex_sampler, in.uv / 3.0).r;
    let sharp = max(fwidth(sheet), 0.012);
    // Paint that was laid on thick and has come off in flakes, most where the water stands.
    let m = in.uv * vec2<f32>(1.56, 1.0);
    let flakes = noise2(m * 31.0) * 0.5 + noise2(m * 83.0 + 4.0) * 0.3 + noise2(m * 190.0) * 0.2;
    let worn = noise2(m * 2.6 + 7.0) * 0.7 + noise2(m * 7.1) * 0.3;
    let holds = smoothstep(0.69, 0.63, flakes * 0.55 + worn * 0.55);
    let chalk = 0.84 + 0.16 * noise2(m * vec2<f32>(5.0, 60.0));
    let body = smoothstep(0.5 - sharp, 0.5 + sharp, sheet + (noise2(m * 120.0) - 0.5) * 0.03);
    // What went past the edge of the stencil.
    let mist = smoothstep(0.18, 0.52, sheet) * 0.16 * (0.5 + noise2(m * 260.0));
    let v = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let edge = pow(1.0 - abs(dot(n, v)), 5.0);
    let light = light_at(in.world_pos, n);
    let ink = vec3<f32>(0.016, 0.021, 0.036) + vec3<f32>(0.10, 0.085, 0.045) * worn * worn * 0.35;
    let color = ink * light + model.custom[4].rgb * vec3<f32>(0.30, 0.21, 0.035) * edge * 0.6;
    return vec4<f32>(color, clamp(body * holds * 0.97 * chalk + mist * (1.0 - body), 0.0, 1.0));
}
"#;

/// Paints them on the wall of the slide along `rail`.
pub(in crate::links::under) fn paint(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<()> {
    let sheet = ctx
        .assets
        .texture("links/ride_numbers.png", TexKind::Data)?;
    let sheet = register(scene, &sheet);
    let last = rail.length() - LAST;
    let mut batch = Batch::new();
    for (k, digit) in ORDER.into_iter().enumerate() {
        let middle = last - PITCH * (ORDER.len() - 1 - k) as f32;
        let cell = Vec2::new(((digit - 1) % 3) as f32, ((digit - 1) / 3) as f32);
        patch(&mut batch, rail, middle, cell);
    }
    let text = format!(
        "{BINDINGS_WGSL}{COMMON_WGSL}{PLACE_WGSL}{THROUGH_THE_WALL_WGSL}{DOWN_WGSL}{PAINT_WGSL}"
    );
    let paint = Stretch::about(rail, last - PITCH * 4.0)
        .tell(ShaderMaterial::new(text))
        .with_uniform(4, [0.95, 1.0, 0.72, 0.0])
        .with_texture(0, sheet)
        .with_double_sided(true)
        .with_depth_write(false)
        .transparent();
    for mesh in batch.finish() {
        put_down(scene, aloft(mesh), paint.clone(), "nine-numbers");
    }
    Ok(())
}

/// One square on the left wall, `cell` being its part of the sheet.
fn patch(batch: &mut Batch, rail: &Rail, middle: f32, cell: Vec2) {
    const CUTS: (u32, u32) = (12, 8);
    let at = |i: u32, j: u32| {
        let (u, v) = (i as f32 / CUTS.0 as f32, j as f32 / CUTS.1 as f32);
        let s = middle + (2.0 * u - 1.0) * HALF.x;
        let radius = inside(rail, s);
        let phi = -(HIGH + (1.0 - 2.0 * v) * HALF.y / radius);
        let (middle, along, up) = beyond(rail, s);
        let out = along.cross(up) * phi.sin() - up * phi.cos();
        (middle + out * radius, [cell.x + u, cell.y + v], -out)
    };
    for j in 0..CUTS.1 {
        for i in 0..CUTS.0 {
            let c = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)];
            batch.quad_n(c.map(|c| c.0), c.map(|c| c.1), c.map(|c| c.2), c[0].2);
        }
    }
}

const _: () = assert!(
    HALF.x - LAST < LEAD,
    "the last is behind the rider when the hall comes"
);
const _: () = assert!(2.0 * HALF.x < PITCH, "they do not run into each other");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_nine_are_there_and_not_in_order() {
        let mut sorted = ORDER;
        sorted.sort_unstable();
        assert_eq!(sorted, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert!(!ORDER.is_sorted_by(|a, b| a > b));
    }
}
