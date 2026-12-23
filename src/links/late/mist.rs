//! What can be made out within the cloud: another tram, that goes by without a sound, and behind the
//! milk the shadow of something large.

use relic::prelude::*;

use super::line::along;
use super::sky::Now;
use crate::links::meshkit::Batch;
use crate::sea::COMMON_WGSL;

/// When the other tram is there, how far ahead of this one, and how much of it can be seen.
const AHEAD: [(f32, f32); 2] = [(36.8, 21.0), (43.4, -3.0)];
const SEEN: [(f32, f32); 4] = [(37.4, 0.0), (39.4, 1.0), (40.8, 1.0), (43.0, 0.0)];
/// How far beside this one it goes, and half its length and its height.
const ASIDE: f32 = 6.2;
const HALF: Vec2 = Vec2::new(6.4, 2.4);
/// When the shadow comes, and when the cloud is too thin for it.
const SHADOW: [(f32, f32); 4] = [(37.6, 0.0), (40.4, 1.0), (41.4, 1.0), (43.0, 0.0)];

/// The other tram, metres along it and over its rails in `uv`. Uniform 0 = (how much of it can be seen,
/// seconds).
const TRAM_WGSL: &str = r#"
fn box2(p: vec2<f32>, mid: vec2<f32>, half: vec2<f32>, soft: f32) -> f32 {
    let d = abs(p - mid) - half;
    return smoothstep(soft, -soft, max(d.x, d.y));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv;
    let seen = model.custom[0].x;
    let mist = 0.72 + 0.5 * (noise2(p * 0.8 + vec2<f32>(model.custom[0].y * 0.35, 0.0)) - 0.5);
    let hull = max(box2(p, vec2<f32>(0.0, 1.55), vec2<f32>(4.8, 1.25), 0.38), box2(p, vec2<f32>(0.0, 2.85), vec2<f32>(4.3, 0.25), 0.35));
    var panes = 0.0;
    var folk = 0.0;
    for (var k = -3; k <= 3; k++) {
        let x = f32(k) * 1.28;
        panes = max(panes, box2(p, vec2<f32>(x, 1.95), vec2<f32>(0.50, 0.40), 0.17));
        // They sit with their backs to the glass, and one of them does not.
        if (k != 0 && k != 2) {
            let q = p - vec2<f32>(x + 0.13 * f32(k % 2), 1.60);
            folk = max(folk, smoothstep(1.25, 0.70, length(q / vec2<f32>(0.25, 0.42))));
        }
    }
    let lamp = p - vec2<f32>(-5.0, 1.15);
    let r = length(lamp);
    let beam = exp(-r * 2.4) * 0.9 + exp(-r * 0.75) * 0.30;
    let glow = exp(-max(abs(p.y - 1.95) - 0.4, 0.0) * 1.5) * smoothstep(6.2, 3.2, abs(p.x)) * 0.16;
    let warm = vec3<f32>(1.0, 0.60, 0.30) * (panes * (1.0 - 0.72 * folk) * 0.62 + glow) + vec3<f32>(1.0, 0.76, 0.50) * beam;
    let dark = hull * (1.0 - panes) * 0.50;
    let alpha = clamp(max(dark, max(warm.r * 0.9, 0.0)), 0.0, 1.0) * seen * mist;
    let body = vec3<f32>(0.050, 0.052, 0.080);
    let color = mix(body, warm / max(warm.r, 0.001) * clamp(warm.r * 1.15, 0.12, 1.1), clamp(warm.r * 3.0, 0.0, 1.0));
    return vec4<f32>(color, alpha);
}
"#;

/// The shadow. `uv` goes from her nose to her tail and from her belly to her back.
const SHADOW_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv * vec2<f32>(2.0, 1.0) - vec2<f32>(1.0, 0.5);
    let wave = 0.03 * sin(p.x * 3.0 - model.custom[0].y * 0.5);
    let k = clamp((p.x + 0.78) / 1.5, 0.0, 1.0);
    let thick = 0.17 * pow(sin(3.14159 * pow(k, 0.62)), 0.75) + 0.012;
    let body = smoothstep(0.11, -0.05, abs(p.y + wave) - thick) * smoothstep(-0.92, -0.72, p.x) * smoothstep(0.86, 0.66, p.x);
    let q = p - vec2<f32>(0.74, -wave);
    let flukes = smoothstep(0.10, -0.04, abs(abs(q.y) - (q.x + 0.05) * 0.9) - 0.03) * smoothstep(-0.10, 0.02, q.x) * smoothstep(0.22, 0.10, q.x);
    let f = p - vec2<f32>(-0.32, -0.16);
    let fin = smoothstep(0.09, -0.04, abs(f.x - f.y * -0.7) - 0.035) * smoothstep(0.06, -0.04, f.y) * smoothstep(-0.26, -0.12, f.y);
    let there = max(body, max(flukes, fin)) * (0.8 + 0.4 * noise2(p * 5.0 + model.custom[0].y * 0.1));
    return vec4<f32>(0.075, 0.075, 0.150, clamp(there, 0.0, 1.0) * model.custom[0].x * 0.60);
}
"#;

/// Both of them.
pub(super) struct Mist {
    tram: NodeId,
    shadow: NodeId,
    lamp: usize,
}

impl Mist {
    pub(super) fn new(scene: &mut Scene) -> Self {
        let mut sheet = |half: Vec2, uv: [[f32; 2]; 4], shader: &str, name: &str| {
            let mut quad = Batch::new();
            let (x, y) = (Vec3::X * half.x, Vec3::Y * half.y);
            quad.quad([-x - y, x - y, x + y, -x + y], uv, Vec3::Z);
            let mesh = quad.finish().into_iter().next().unwrap_or_default();
            let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{shader}"))
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true);
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), shader)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            )
        };
        let (a, b) = (HALF.x, 2.0 * HALF.y - 0.9);
        let tram = sheet(
            HALF,
            [[-a, -0.9], [a, -0.9], [a, b], [-a, b]],
            TRAM_WGSL,
            "late-other-tram",
        );
        let shadow = sheet(
            Vec2::new(74.0, 37.0),
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            SHADOW_WGSL,
            "late-shadow",
        );
        let lamp = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffb870, 0.0, 12.0));
        Self { tram, shadow, lamp }
    }

    /// Moves them on.
    pub(super) fn show(&self, scene: &mut Scene, now: &Now) {
        let (seen, shadow) = (along(&SEEN, now.ride), along(&SHADOW, now.ride));
        let right = now.way.cross(Vec3::Y);
        // They run along the line, with their fronts the way they go.
        let level = Quat::from_rotation_arc(Vec3::NEG_X, -now.way);
        let ahead = {
            let ((a, from), (b, to)) = (AHEAD[0], AHEAD[1]);
            from + (to - from) * (now.ride - a) / (b - a)
        };
        let mut put = |node: NodeId, at: Vec3, turn: Quat, much: f32| {
            if let Some(transform) = scene.transform_mut(node) {
                transform.position = at;
                transform.rotation = turn;
                transform.visible = much > 0.0;
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [much, now.time, 0.0, 0.0];
            }
        };
        let beside = now.at + now.way * ahead + right * ASIDE;
        put(self.tram, beside + Vec3::Y * (HALF.y - 0.9), level, seen);
        // Where she comes up a little later.
        let far = now.at + now.way * 112.0 - right * 66.0 + Vec3::Y * 9.0;
        let across = Quat::from_rotation_arc(
            Vec3::NEG_X,
            (now.way * 0.45 + right * 0.9).normalize_or(Vec3::NEG_X),
        );
        put(self.shadow, far, across, shadow);
        if let Some(light) = scene.point_lights_mut().get_mut(self.lamp) {
            light.position = beside - now.way * 4.0 - right * 0.8 + Vec3::Y * 1.9;
            light.intensity = 9.0 * seen;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::tram::car::HALF_WIDTH;

    /// It goes by at a walk and with room to spare, and is out of sight before the cloud is.
    #[test]
    fn the_other_tram_passes_quietly() {
        let speed = (AHEAD[1].1 - AHEAD[0].1) / (AHEAD[1].0 - AHEAD[0].0);
        assert!(speed.abs() < 4.0);
        const { assert!(ASIDE - 1.2 - HALF_WIDTH > 1.5) };
        assert!(SEEN[1].0 - SEEN[0].0 >= 2.0);
    }
}
