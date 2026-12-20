//! What swims by, ahead of the rider and above the parasols: the whale (`crate::links::whale`),
//! unhurried, with two straps round her that somebody will know about in the room this ride leads
//! to.

use relic::prelude::*;

use super::drowned::{WATER_WGSL, Water};
use crate::links::under::to_cistern::stretch::Stretch;
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, Look, SKIN_WGSL, SPINE_WGSL, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// Where her middle is when the rider comes to `SETS_OUT` along the straight, and how far she
/// swims while the rider goes on by `WHILE`: along the straight, up from the trough's start, and
/// to the right.
const FROM: Vec3 = Vec3::new(27.0, 3.4, -19.5);
const BY: Vec3 = Vec3::new(17.5, 0.9, 14.5);
const SETS_OUT: f32 = -2.0;
const WHILE: f32 = 40.0;

/// What she is made of. She is never nearer than a dozen metres.
pub(super) const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (96, 62),
        over: 0.36,
        fins: (40, 9),
    },
    held: [
        Held {
            up: -0.42,
            back: 0.15,
        },
        Held {
            up: -0.10,
            back: 0.10,
        },
    ],
    straps: &[0.374, 0.572],
    from_below: false,
    one_side: true,
};

const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return scene.time.x; }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(q, 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(d, 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return (transpose(model.world) * vec4<f32>(d, 0.0)).xyz; }
fn looks() -> f32 { return 1.0; }
"#;

const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let to_eye = scene.camera_pos.xyz - p;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let hide = hide_of(in, view);
    let n = hide.n;
    let q = pier_at(p);
    let a = model.custom[7].xyz;
    let facing = vec3<f32>(dot(n, a), n.y, dot(n, cross(a, vec3<f32>(0.0, 1.0, 0.0))));
    // Threads of light from the swell wander over her back; her own body keeps it off her belly.
    let s = (p.xz - sun.xz / max(sun.y, 0.2) * p.y) / 1.5;
    let threads = 0.42 + 1.75 * net(s, t * 0.7);
    let soft = mix(deep * 1.1, haze, smoothstep(-0.7, 0.9, n.y)) * (0.20 + 0.52 * smoothstep(-0.8, 0.5, n.y));
    var color = hide.albedo * (soft + day * vec3<f32>(1.0, 0.97, 0.86) * max(dot(n, sun), 0.0) * threads * 1.15);
    color += hide.albedo * day * hide.thin * max(-dot(n, sun), 0.0) * 0.5;
    color += hide.albedo * LAMP * lamps_at(q, facing) * 2.2;
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0);
    color += mix(deep * 0.5, haze, smoothstep(-0.3, 0.9, r.y)) * (0.03 + 0.30 * edge) * hide.wet;
    color += day * hide.wet * 0.35 * pow(max(dot(r, sun), 0.0), 40.0);
    if (hide.eye > 0.5) {
        let gleam = smoothstep(0.93, 0.98, dot(r, normalize(view * 0.9 + vec3<f32>(0.0, 1.0, 0.0))));
        color = color * 1.3 + day * gleam * (1.0 - hide.lid) * 0.8;
    }
    // She is larger than anything else down here, and the water lets more of her through.
    return vec4<f32>(through_water(color, -view, far * 0.74), 1.0);
}
"#;

/// The whale, and where she swims.
pub(super) struct Whale {
    group: NodeId,
    stretch: Stretch,
}

impl Whale {
    /// Moves her to where she is when the rider is `x` along the straight.
    pub(super) fn swim(&self, scene: &mut Scene, x: f32) {
        let k = ((x - SETS_OUT) / WHILE).clamp(0.0, 1.0);
        let place = self.stretch.place(self.stretch.origin.y);
        let way = place.transform_vector3(BY.normalize());
        let side = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        let turn = relic::glam::Mat3::from_cols(side, side.cross(way), -way);
        if let Some(t) = scene.transform_mut(self.group) {
            t.position = place.transform_point3(FROM + BY * k);
            // She leans into a turn she never quite makes.
            t.rotation = Quat::from_mat3(&turn) * Quat::from_rotation_z(0.05 + 0.20 * k);
        }
    }
}

/// Adds the whale, and lays her shadow and the pier's over the `sand`. `hide` is her colours and
/// her relief, `web` the weave of her straps.
pub(super) fn build(
    scene: &mut Scene,
    water: &Water,
    hide: (TextureId, TextureId),
    web: TextureId,
    sand: MeshData,
) -> Whale {
    let group = scene.add_group("whale-going-by", Transform::default());
    let stroke = skin::stroke();
    let module = [
        MODULE_WGSL,
        COMMON_WGSL,
        WATER_WGSL,
        &stroke,
        PLACE_WGSL,
        SPINE_WGSL,
        SWIM_WGSL,
        SKIN_WGSL,
        LIT_WGSL,
    ];
    let look = Look {
        stroke: (1.30, 0.95),
        bend: 0.008,
        relief: 1.0,
        wet: 0.7,
        straps: MAKE.straps,
    };
    let shader = dressed(water.round(module.concat()), hide, look).with_texture(2, web);
    scene.add_mesh_to(
        group,
        Mesh::from_shader(Geometry::custom(whale::whole(&MAKE)), shader)
            .with_name("whale-body")
            .with_frustum_culled(false)
            .with_cast_shadow(false),
    );
    scene.add(
        Mesh::from_shader(
            Geometry::custom(sand),
            water.on_the_sand(
                FROM.extend(SETS_OUT).to_array(),
                BY.extend(WHILE).to_array(),
            ),
        )
        .with_name("shadows-on-the-sand")
        .with_cast_shadow(false),
    );
    let whale = Whale {
        group,
        stretch: water.stretch,
    };
    whale.swim(scene, SETS_OUT);
    whale
}
