//! The three places on her where a star is missing: a cup of brass with leaves round it, and what one
//! sees between them in the sea.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::plan::{self, HOLES};
use super::super::unseen;
use super::super::water::sunken;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// How many leaves a place has, and how far from its middle they are hinged.
const LEAVES: usize = 12;
const HINGE: f32 = 0.62;

/// A place a star goes into: a closed cup, and the leaves round it.
#[derive(Clone, Copy, Debug)]
pub struct Socket {
    pub cup: NodeId,
    leaves: [NodeId; LEAVES],
}

impl Socket {
    /// Leans the leaves of hole `hole`, which is at `at` and turned by `turn`: `shut` over it, or back
    /// once it is `lit`.
    pub fn lean(
        &self,
        scene: &mut Scene,
        hole: usize,
        (at, turn): (Vec3, Quat),
        shut: f32,
        lit: f32,
    ) {
        // Once it has its star they lie back, as those of a lily that is over. Over her eye they never
        // shut: it looks at whoever swims past.
        let eye = hole == plan::EYE;
        let back = lit * if eye { 1.0 } else { 0.5 };
        let shut = shut * if eye { 0.52 } else { 1.0 };
        let out = plan::hole(hole).1;
        let foot = at + turn * out * lifts(hole);
        let stands = turn * Quat::from_rotation_arc(Vec3::Y, out);
        for (n, leaf) in self.leaves.into_iter().enumerate() {
            let round = Quat::from_rotation_y(-(n as f32) / LEAVES as f32 * TAU);
            // Every other one goes in under its neighbours.
            let under = if n % 2 == 0 { 0.0 } else { 0.11 };
            let leans = (2.28 + under) * shut - 0.72 * back;
            if let Some(place) = scene.transform_mut(leaf) {
                place.position = foot + stands * round * Vec3::new(HINGE, 0.04, 0.0);
                place.rotation = stands * round * Quat::from_rotation_z(leans);
                // As long as it is from the rim to the middle.
                place.scale = Vec3::splat(1.0 - 0.16 * shut);
            }
        }
    }
}

/// The three of them, in brass: their leaves stand open on the one side a star can come from.
pub fn sockets(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<[Socket; HOLES]> {
    let brass = (ctx.assets.material(scene, "links", "tram_brass", 1.0)?)
        .with_color_hex(0xf2c069)
        .with_metallic(0.45)
        .with_rim(0.25);
    let brass = brass.with_double_sided(true);
    // A leaf, hollowed, that leans out as those of a lily do: about its own hinge, so that it can shut.
    let mut leaf = Parts::new();
    leaf.sheet(6, 8, |u, v| {
        let x = u * 2.0 - 1.0;
        let wide = 0.165 * (v * PI * 0.94 + 0.19).sin().max(0.02);
        let out = 0.62 * v * v + 0.05 * x * x;
        let up = 0.62 * v - 0.18 * v * v * v;
        (Vec3::new(out, up, wide * x), [u * 0.3, v * 0.8])
    });
    let leaf = Geometry::custom(leaf.mesh());
    Ok(std::array::from_fn(|index| {
        let mut parts = Parts::new();
        let (_, out) = plan::hole(index);
        let turn = Quat::from_rotation_arc(Vec3::Y, out);
        let at = out * lifts(index);
        let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
        // A cup; but the one at her eye is only its rim, and in the sea she looks out through it.
        let cup = [
            (0.0, -0.62),
            (0.30, -0.56),
            (0.52, -0.34),
            (0.60, -0.04),
            (0.66, 0.0),
            (0.66, 0.05),
            (0.57, 0.06),
            (0.50, -0.30),
            (0.28, -0.48),
            (0.0, -0.52),
        ];
        let cup = if index == plan::EYE {
            &cup[3..7]
        } else {
            &cup[..]
        };
        parts.turned(cup, 36, at, turn);
        parts.ring(p(0.0, 0.03, 0.0), out, 0.66, 0.045);
        for k in 0..LEAVES {
            let (sin, cos) = (k as f32 / LEAVES as f32 * TAU).sin_cos();
            parts.bead(0.032, p(cos * 0.66, 0.06, sin * 0.66), Quat::IDENTITY);
        }
        let cup = Mesh::new(Geometry::custom(parts.mesh()), brass).with_name("sockets");
        Socket {
            cup: scene.add(cup),
            leaves: std::array::from_fn(|_| {
                let leaf = Mesh::new(leaf.clone(), brass).with_cast_shadow(false);
                scene.add(leaf.with_name("leaf"))
            }),
        }
    }))
}

/// How far a place stands out from her: her brow stands out over her eye.
fn lifts(hole: usize) -> f32 {
    if hole == plan::EYE { 0.16 } else { 0.0 }
}

/// The night, as through a round window: a dark blue with stars in it that stand further off than the
/// window does, and a small moon.
const NIGHT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let look = normalize(in.world_pos - scene.camera_pos.xyz);
    let q = in.uv * 2.0 - 1.0;
    let r = length(q);
    let p = look.xz / max(abs(look.y), 0.3) * 2.2 + q * 1.4;
    var c = mix(vec3<f32>(0.012, 0.020, 0.072), vec3<f32>(0.034, 0.050, 0.150), noise2(p * 1.7));
    for (var layer = 0; layer < 2; layer++) {
        let cells = p * (4.0 + 5.0 * f32(layer));
        let i = floor(cells);
        let h = hash22(i + 0.5 + f32(layer) * 19.0);
        let off = length(fract(cells) - 0.25 - 0.5 * h);
        let bright = hash21(i + 9.7);
        let blinks = 0.8 + 0.2 * sin(scene.time.x * 0.9 + bright * 40.0);
        c += mix(vec3<f32>(0.7, 0.85, 1.0), vec3<f32>(1.0, 0.8, 0.5), h.x) * smoothstep(0.22, 0.0, off) * bright * bright * 2.6 * blinks;
    }
    let moon = length(q - vec2<f32>(0.26, 0.20) - look.xz * 0.10);
    let bite = length(q - vec2<f32>(0.19, 0.25) - look.xz * 0.10);
    c += vec3<f32>(1.0, 0.94, 0.80) * smoothstep(0.155, 0.135, moon) * smoothstep(0.115, 0.145, bite) * 1.5;
    c = mix(c, vec3<f32>(0.10, 0.22, 0.42), smoothstep(0.78, 1.0, r) * 0.7);
    // The water before it takes little of it: it is the darkest thing there.
    return vec4<f32>(mix(c, drowned(c, in.world_pos), 0.28), 1.0);
}
"#;

/// That window, across the mouth of a cup that opens towards `out`, before her skin.
pub fn night(scene: &mut Scene, out: Vec3) -> NodeId {
    const ROUND: u16 = 40;
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    let point = |at: Vec2, wide: f32| {
        let on = turn * Vec3::new(at.x * wide, 0.09, at.y * wide);
        let uv = (at * 0.5 + 0.5).to_array();
        Vertex::new(on.to_array(), out.to_array(), uv)
    };
    let mut mesh = MeshData::new(vec![point(Vec2::ZERO, 0.0)], Vec::new());
    for k in 0..=ROUND {
        let a = f32::from(k) / f32::from(ROUND) * TAU;
        mesh.vertices.push(point(Vec2::from_angle(a), 0.585));
        if k < ROUND {
            mesh.indices.extend([0, k + 1, k + 2]);
        }
    }
    let look = sunken(false, &[NIGHT_WGSL]).with_double_sided(true);
    scene.add(unseen(Geometry::custom(mesh), look, "night-within"))
}
