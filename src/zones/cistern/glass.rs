//! The gauge glasses: a glass tube beside each enamel strip, with water in it that hangs from the
//! top, as water does here, down to where the pointer stands. It follows the hand on the wheel.

use relic::prelude::*;

use super::valves::{self, Valve};
use super::{Mats, geo};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// The bore of the tube, and how far beside the middle of the strip and off the pier it stands.
const RADIUS: f32 = 0.0115;
const BESIDE: f32 = 0.1695;
const OFF: f32 = 0.052;

/// Uniforms: 0 = how high the water stands in the first glass and in the second, and how fast each
/// of them moves. `u` is which glass, and on from that where across it, `0.0..=0.5`.
const GLASS_WGSL: &str = r#"
fn hash11(n: f32) -> f32 { return fract(sin(n * 91.3458) * 47453.5453); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let second = step(0.75, in.uv.x);
    let a = (in.uv.x - second) * 4.0 - 1.0;
    let level = mix(model.custom[0].x, model.custom[0].y, second);
    let fast = mix(model.custom[0].z, model.custom[0].w, second);
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let light = relic_probe_light(p + n * 0.25, n);
    let sky = relic_probe_light(p + n * 0.25, vec3<f32>(0.0, 1.0, 0.0));
    // The surface bulges down at the glass, and swings while the wheel goes round.
    let bulge = 0.0045 * a * a + 0.0035 * fast * sin(scene.time.x * 31.0) * a;
    let up = p.y - level - bulge;
    let wet = smoothstep(-0.0012, 0.0012, up) * step(abs(a), 0.80);
    let wall = smoothstep(0.72, 0.98, abs(a));
    // Glass: nearly nothing but its edges and one long light.
    let long = exp(-pow((a + 0.52) / 0.13, 2.0));
    var c = light * vec3<f32>(0.10, 0.12, 0.12) * wall + sky * 0.75 * long;
    var body = 0.10 + 0.55 * wall + 0.40 * long;
    // Water draws what is beside the tube together in its middle, the wrong way round.
    let drawn = exp(-pow((a - 0.16) / 0.24, 2.0));
    var water = light * mix(vec3<f32>(0.035, 0.085, 0.082), vec3<f32>(0.30, 0.52, 0.48), drawn);
    water += sky * 0.65 * long;
    // Air goes through it while it moves: the wrong way for anybody but this hall.
    for (var k = 0; k < 5; k++) {
        let s = hash11(f32(k) * 7.1 + second * 31.0);
        let y = level + fract(s - scene.time.x * (0.35 + 0.3 * s)) * 0.22;
        let d = vec2<f32>((a - (s - 0.5) * 0.9) * 0.0115, p.y - y);
        let bead = smoothstep(0.0034, 0.0022, length(d)) * smoothstep(0.15, 0.6, fast);
        water = mix(water, light * 0.75, bead * 0.8);
    }
    c = mix(c, water, wet);
    body = mix(body, 0.90, wet);
    // The skin of the water is a bright line.
    let skin = exp(-pow(up / 0.0016, 2.0)) * step(abs(a), 0.80);
    c += light * vec3<f32>(0.85, 1.0, 0.95) * skin * 0.9;
    body = max(body, skin * 0.9);
    return vec4<f32>(c / max(body, 0.05) * body, body);
}
"#;

/// Adds both, and returns what shows the water in them.
pub(super) fn build(scene: &mut Scene, mats: &Mats, pair: &[Valve; 2]) -> NodeId {
    let mut brass = Parts::new();
    let mut tubes = geo::empty();
    for (k, valve) in pair.iter().enumerate() {
        let (low, high) = valve.scale();
        let side = valve.side();
        let foot = valve.face + side * BESIDE + valve.out * OFF;
        let turn = Quat::from_rotation_arc(Vec3::Z, valve.out);
        // A cock at either end, plugged, on a stub out of the gauge's tray.
        for (y, way) in [(low - 0.012, 1.0_f32), (high + 0.012, -1.0)] {
            let at = foot + Vec3::Y * y;
            brass
                .block(Vec3::new(0.030, 0.026, 0.030), 0.005, at, turn)
                .rod(at - valve.out * 0.034, at, 0.008, 10)
                .turned(
                    &[
                        (0.0, 0.0),
                        (RADIUS + 0.0055, 0.0),
                        (RADIUS + 0.0055, 0.016),
                        (RADIUS + 0.0030, 0.020),
                        (RADIUS + 0.0012, 0.020),
                    ],
                    12,
                    at + Vec3::Y * (0.010 * way),
                    Quat::from_rotation_arc(Vec3::Y, Vec3::Y * way),
                )
                .rod(at, at + valve.out * 0.026, 0.006, 8)
                .block(
                    Vec3::new(0.030, 0.008, 0.006),
                    0.002,
                    at + valve.out * 0.028,
                    turn,
                );
        }
        geo::patch(&mut tubes, (10, 1), |a, b| {
            let s = a * 2.0 - 1.0;
            let n = side * s + valve.out * (1.0 - s * s).max(0.0).sqrt();
            let y = low + (high - low) * b;
            (foot + n * RADIUS + Vec3::Y * y, n, [k as f32 + a * 0.5, y])
        });
    }
    brass.spawn(
        scene,
        mats.brass,
        "glass-cocks",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    scene.add(
        Mesh::from_shader(
            Geometry::custom(tubes),
            ShaderMaterial::from_fragment(GLASS_WGSL)
                .transparent()
                .with_depth_write(false),
        )
        .with_name("gauge-glass")
        .with_cast_shadow(false)
        .with_pickable(false),
    )
}

/// Shows the water where the pointers of `pair` are, moving as `fast` as their wheels go.
pub(super) fn show(scene: &mut Scene, glass: NodeId, pair: &[Valve; 2], fast: [f32; 2]) {
    let [a, b] = [&pair[0], &pair[1]].map(|valve| valves::stands(scene, valve));
    if let Some(shader) = scene.shader_mut(glass) {
        shader.uniforms[0] = [a, b, fast[0], fast[1]];
    }
}
