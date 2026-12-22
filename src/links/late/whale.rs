//! The whale (`crate::links::whale`), as large as she is up here: out of the top of the cloud, up
//! beside the car, and with one eye before the window across the aisle.

use relic::prelude::*;

use super::line::along;
use super::sky::Now;
use crate::assets::{TexKind, register};
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, Look, SKIN_WGSL, SPINE_WGSL, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::whale::body;

/// How many times as long as in the sea.
const SIZE: f32 = 8.0;

/// Where her eye is: metres ahead of the passenger, to the left of the middle of the car and over the
/// rails, second by second.
const AHEAD: [(f32, f32); 5] = [
    (41.5, 165.0),
    (47.6, 5.0),
    (50.0, 0.6),
    (53.2, -0.6),
    (62.0, -96.0),
];
const ASIDE: [(f32, f32); 5] = [
    (41.5, 74.0),
    (46.8, 9.5),
    (49.4, 4.3),
    (52.8, 4.4),
    (60.0, 26.0),
];
const OVER: [(f32, f32); 5] = [
    (41.5, 1.0),
    (45.0, 7.0),
    (49.4, 1.9),
    (53.0, 1.8),
    (61.0, -19.0),
];
/// When she can be seen at all.
const THERE: (f32, f32) = (41.5, 62.0);

/// What she is made of, the same as beside the first slide of the second lap, whose mesh this is.
const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (112, 82),
        over: 0.36,
        fins: (54, 13),
    },
    held: [
        Held {
            up: -0.62,
            back: 0.62,
        },
        Held {
            up: 0.16,
            back: 0.2,
        },
    ],
    straps: &[],
    from_below: false,
    one_side: true,
};

/// Uniform 0 = (towards the last light, how much of the night there is), 1 = (where the lamps of the
/// car are, how bright), 2 = how far her eye has come round.
const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return scene.time.x; }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(q, 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(d, 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return normalize((transpose(model.world) * vec4<f32>(d, 0.0)).xyz); }
fn looks() -> f32 { return model.custom[2].x; }
"#;

const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let hide = hide_of(in, view);
    // As large as this, the folds of the lids are too coarse to shade: round the eye the light falls
    // as on the head they lie on.
    let lids = (1.0 - hide.eye) * smoothstep(EYE_WIDE, EYE_WIDE * 0.72, length(in.own - EYE_AT));
    let n = normalize(mix(hide.n, turned(EYE_OUT), lids * 0.75));
    let skin = min(hide.albedo, vec3<f32>(mix(1.0, 0.085, lids))) * mix(1.0, 0.72, lids);
    let last = normalize(model.custom[0].xyz);
    let left = 1.0 - model.custom[0].w;
    // The cloud below throws the dusk back up at her.
    let above = vec3<f32>(0.13, 0.12, 0.30);
    let below = vec3<f32>(0.30, 0.17, 0.24);
    var light = mix(below, above, n.y * 0.5 + 0.5) * (0.25 + 0.95 * left);
    light += vec3<f32>(1.25, 0.50, 0.28) * max(dot(n, last) * 0.8 + 0.2, 0.0) * 1.5 * left;
    // The windows of the car go along her flank.
    let lamp = model.custom[1];
    let off = lamp.xyz - in.world_pos;
    let d = dot(off, off);
    light += vec3<f32>(1.0, 0.60, 0.30) * lamp.w * max(dot(n, off / sqrt(max(d, 0.01))) * 0.7 + 0.3, 0.0) / (1.0 + d * 0.030);
    var color = skin * light * 1.35;
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0) * (1.0 - lids);
    color += mix(below, above, r.y * 0.5 + 0.5) * (0.03 + 0.45 * edge) * hide.wet * (0.3 + left);
    color += vec3<f32>(1.0, 0.45, 0.25) * pow(max(dot(r, last), 0.0), 26.0) * hide.wet * 0.5 * left;
    if (hide.eye > 0.5) {
        // The row of windows stands in the wet of it.
        let right = normalize(cross(view, vec3<f32>(0.0, 1.0, 0.0)));
        let g = vec2<f32>(dot(r, right), r.y);
        let pane = smoothstep(0.06, 0.13, abs(fract(g.x * 6.0) - 0.5)) * (1.0 - 0.8 * g.x * g.x);
        let row = smoothstep(0.62, 0.42, abs(g.x)) * smoothstep(0.115, 0.055, abs(g.y - 0.15 - 0.10 * g.x * g.x)) * pane;
        color = color * 1.2 + vec3<f32>(1.0, 0.56, 0.24) * row * (1.0 - hide.lid) * 0.26 * (0.4 + lamp.w);
        let gleam = smoothstep(0.965, 0.99, dot(r, normalize(view * 0.9 + vec3<f32>(0.0, 1.0, 0.0))));
        color += vec3<f32>(0.85, 0.75, 0.95) * gleam * (1.0 - hide.lid) * 0.8;
    }
    // Far off she is as blue as everything is.
    let haze = mix(scene.fog_color.rgb, vec3<f32>(0.21, 0.12, 0.23), 0.4) * (0.4 + 0.6 * left);
    color = mix(color, haze, clamp(1.0 - exp(-max(far - 12.0, 0.0) / 210.0), 0.0, 0.85));
    return vec4<f32>(color, 1.0);
}
"#;

/// The whale.
pub(super) struct Whale {
    node: NodeId,
}

impl Whale {
    pub(super) fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let mut map = |file: &str, kind| -> BuildResult<TextureId> {
            Ok(register(scene, &ctx.assets.texture(file, kind)?))
        };
        let hide = (
            map("links/first_whale_albedo.jpg", TexKind::Color)?,
            map("links/first_skin_height.jpg", TexKind::Data)?,
        );
        let stroke = skin::stroke();
        let (at, out) = body::eye(1.0);
        let place = format!(
            "const EYE_AT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_OUT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_WIDE: f32 = {:.4};
{PLACE_WGSL}",
            at.x,
            at.y,
            at.z,
            out.x,
            out.y,
            out.z,
            0.25 * body::GROWN,
        );
        let module = [
            MODULE_WGSL,
            COMMON_WGSL,
            &stroke,
            &place,
            SPINE_WGSL,
            SWIM_WGSL,
            SKIN_WGSL,
            LIT_WGSL,
        ];
        let look = Look {
            stroke: (0.55, 0.8),
            bend: 0.004,
            relief: 1.0,
            wet: 0.7,
            straps: &[],
        };
        let shader = dressed(ShaderMaterial::new(module.concat()), hide, look);
        let node = scene.add(
            Mesh::from_shader(Geometry::custom(whale::whole(&MAKE)), shader)
                .with_name("late-whale")
                .with_pickable(false)
                .with_frustum_culled(false)
                .with_cast_shadow(false)
                .with_receive_shadow(false),
        );
        Ok(Self { node })
    }

    /// Where her eye is from the middle of the car, in the car's coordinates, if she is there.
    pub(super) fn eye(ride: f32) -> Option<Vec3> {
        let there = (THERE.0..THERE.1).contains(&ride);
        there.then(|| {
            Vec3::new(
                -along(&ASIDE, ride),
                along(&OVER, ride),
                -along(&AHEAD, ride),
            )
        })
    }

    /// Moves her on. `lamps` is how bright those of the car are.
    pub(super) fn show(&self, scene: &mut Scene, now: &Now, lamps: f32) {
        let eye = Self::eye(now.ride);
        scene.set_visible(self.node, eye.is_some());
        let Some(at) = eye else {
            return;
        };
        let right = now.way.cross(Vec3::Y);
        let world = now.at + right * at.x + Vec3::Y * at.y - now.way * at.z;
        // She comes in from ahead at a slant and leaves at another.
        let slant = along(
            &[(41.5, -0.30), (48.6, -0.03), (52.5, 0.0), (60.0, 0.30)],
            now.ride,
        );
        let lean = along(
            &[(41.5, -0.25), (49.0, 0.06), (53.0, 0.08), (60.0, 0.30)],
            now.ride,
        );
        let heading = (-now.way.x).atan2(-now.way.z);
        let turn = Quat::from_rotation_y(heading + slant) * Quat::from_rotation_z(lean);
        let (own, _) = body::eye(1.0);
        if let Some(transform) = scene.transform_mut(self.node) {
            transform.rotation = turn;
            transform.scale = Vec3::splat(SIZE);
            transform.position = world - turn * (own * SIZE);
        }
        let (_, night) = super::sky::Sky::hours(now.ride);
        if let Some(shader) = scene.shader_mut(self.node) {
            let last = crate::links::hill::GOLDEN.sun_dir.with_y(0.12).normalize();
            shader.uniforms[0] = last.extend(night).to_array();
            shader.uniforms[1] = (now.at + Vec3::Y * 2.0).extend(0.55 * lamps).to_array();
            let looks = along(
                &[(45.0, 0.0), (48.5, 1.0), (54.5, 1.0), (58.0, 0.0)],
                now.ride,
            );
            shader.uniforms[2] = [looks, 0.0, 0.0, 0.0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::tram::car::HALF_WIDTH;
    use crate::links::whale::shape;

    /// She looks in at the window and touches nothing of the car.
    #[test]
    fn her_eye_is_at_the_window_and_her_flank_clear_of_the_car() {
        let (own, _) = body::eye(1.0);
        let hull = shape::hull(&MAKE.weave, &[]);
        let mut beside = 0;
        for tick in 0..205 {
            let ride = 41.5 + tick as f32 * 0.1;
            let Some(eye) = Whale::eye(ride) else {
                continue;
            };
            if eye.z.abs() < 1.6 && eye.x > -5.0 {
                beside += 1;
            }
            let slant = along(
                &[(41.5, -0.30), (48.6, -0.03), (52.5, 0.0), (60.0, 0.30)],
                ride,
            );
            let turn = Quat::from_rotation_y(slant);
            for v in &hull.vertices {
                let p = eye + turn * ((Vec3::from(v.pos) - own) * SIZE);
                if p.z.abs() < 5.6 && (-0.4..3.6).contains(&p.y) {
                    let off = -HALF_WIDTH - 0.2 - p.x;
                    assert!(off > 0.25, "{off} m off the car at {ride} s, {p}");
                }
            }
        }
        // For long enough to look back at her.
        assert!(beside >= 38, "{beside}");
    }
}
