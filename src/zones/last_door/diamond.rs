//! The diamond out of the goggles: it goes up before one's eyes, hangs there for a moment, and becomes the morning star.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::sea::{DAWN_WGSL, STAR, SUN};
use super::state::{RISES, smooth};
use super::{DOOR, TABLE};
use crate::interact::viewer;

/// How far away it is when it has become a star, and how large it was in the goggles.
const AWAY: f32 = 240.0;
const STONE: f32 = 0.017;
/// How far its own light goes, in stones, and at least, as a share of how far away it is.
const HALO: [f32; 2] = [5.5, 0.016];
/// How high it goes over the table, to where one's eyes are, how much larger it is there, how much of the time it takes to
/// get there, and after how much it leaves.
const HIGH: f32 = 0.75;
const GROWN: f32 = 3.0;
const THERE: f32 = 0.3;
const LEAVES: f32 = 0.55;

/// A cut stone mirrors the sky on its facets, and through them one sees those of its far side, each with a piece of the
/// sky from somewhere else: most are dark, and the few that catch the sun split it. Uniforms: 0 = how much of a star it
/// is, the time, and how much of the night there is; 1 = where the sun is.
const STONE_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let star = model.custom[0].x;
    let time = model.custom[0].y;
    let night = model.custom[0].z;
    let sun = normalize(model.custom[1].xyz);
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let n = normalize(in.world_normal);
    let facing = clamp(-dot(way, n), 0.0, 1.0);
    let out = reflect(way, n);
    var c = sky_at_dawn(out, sun, time) * (0.07 + 0.60 * pow(1.0 - facing, 4.0)) * select(0.55, 1.0, out.y > 0.0);
    // The far side: two sets of kites that point against each other.
    let side = (atan2(in.uv.y, in.uv.x) / 6.2831853 + 0.5) * 16.0;
    let ring = floor(length(in.uv) * 3.4 + abs(fract(side) - 0.5) * 1.6);
    let cell = vec2<f32>(floor(side) + 40.0 * step(0.0, n.y), ring);
    let leans = vec3<f32>(hash(cell + 1.3), hash(cell + 4.7), hash(cell + 8.9)) * 2.0 - 1.0;
    let back = normalize(reflect(refract(way, n, 0.42), normalize(n + leans * 0.9)));
    c += sky_at_dawn(vec3<f32>(back.x, abs(back.y), back.z), sun, time) * (0.08 + 1.5 * pow(hash(cell + 2.1), 2.5));
    // At night it is dark in there but for the colours of what stands round it.
    c *= mix(1.0, 0.32, night);
    // Every colour leaves it another way: a facet that catches a light has one, and as it turns the next.
    let turn = dot(back, normalize(leans + vec3<f32>(0.0, 0.3, 0.0))) * 1.7 + hash(cell + 3.3);
    let one = 0.5 + 0.5 * cos(6.2831853 * (turn + vec3<f32>(0.0, 0.33, 0.67)));
    let catches = pow(hash(cell + 6.6), 3.2) * smoothstep(-0.2, 0.9, dot(back, normalize(vec3<f32>(sun.x, 0.5, sun.z))));
    // The few that catch most are white with only an edge of it.
    c += mix(one * one, vec3<f32>(0.88, 0.94, 1.0), 0.72 * smoothstep(0.35, 0.8, catches)) * catches * mix(5.8, 7.0, night);
    let glare = max(dot(back, sun), 0.0);
    c += (0.32 + 0.68 * one) * (pow(glare, 70.0) * 11.0 + pow(glare, 10.0) * 1.8) * (1.0 - 0.6 * night);
    return vec4<f32>(mix(c, vec3<f32>(5.5, 6.4, 7.0), star), 1.0);
}
";

/// The light round it, as it hangs in the air: the nearer one looks past it the more there is. Uniforms: 0 = where it is
/// and how far its light goes; 1 = how bright, how wide its middle is, and how much of a star.
const HALO_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = model.custom[0];
    let eye = scene.camera_pos.xyz;
    let look = normalize(in.world_pos - eye);
    let to = at.xyz - eye;
    let off = length(to - look * dot(to, look)) / at.w;
    let edge = 1.0 - smoothstep(0.55, 0.98, off);
    let glow = (0.030 / (off * off + model.custom[1].y) + 0.35 * exp(-off * off * 7.0) * (1.0 - model.custom[1].z)) * edge;
    // A little of every colour, farther out.
    let split = 0.5 + 0.5 * cos(6.2831853 * (off * 1.5 + vec3<f32>(0.0, 0.33, 0.67)));
    let c = mix(vec3<f32>(0.80, 0.91, 1.0), split, 0.35 * smoothstep(0.15, 0.6, off));
    return vec4<f32>(c * glow * model.custom[1].x, 1.0);
}
";

/// The diamond, one metre from its girdle to its middle.
fn stone() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let ring = |r: f32, y: f32, from: f32| {
        (0..16).map(move |k| {
            let angle = (k as f32 + from) / 16.0 * TAU;
            Vec3::new(angle.cos() * r, y, angle.sin() * r)
        })
    };
    let table: Vec<Vec3> = ring(0.55, 0.38, 0.0).collect();
    let girdle: Vec<Vec3> = ring(1.0, 0.0, 0.5).collect();
    // Between the girdle and the point below every other edge is a little out, which cuts it into kites.
    let below: Vec<Vec3> = (ring(0.52, -0.5, 0.5).enumerate())
        .map(|(k, at)| {
            if k % 2 == 0 {
                at
            } else {
                at * Vec3::new(0.86, 1.0, 0.86)
            }
        })
        .collect();
    let mut face = |a: Vec3, b: Vec3, c: Vec3| {
        let mut normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let (mut b, mut c) = (b, c);
        if normal.dot(a + b + c) < 0.0 {
            (normal, b, c) = (-normal, c, b);
        }
        for p in [a, b, c] {
            mesh.indices.push(mesh.vertices.len() as u16);
            let uv = [p.x, p.z];
            (mesh.vertices).push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
    };
    for k in 0..16 {
        let next = (k + 1) % 16;
        face(Vec3::Y * 0.38, table[k], table[next]);
        face(table[k], girdle[k], table[next]);
        face(table[next], girdle[k], girdle[next]);
        face(girdle[k], girdle[next], below[k]);
        face(girdle[next], below[next], below[k]);
        face(below[k], below[next], Vec3::NEG_Y * 1.05);
    }
    mesh
}

/// It, its light, and what that falls on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Diamond {
    stone: NodeId,
    halo: NodeId,
    cool: usize,
}

impl Diamond {
    /// Makes it, still out of sight.
    pub fn new(scene: &mut Scene) -> Self {
        let glass = ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{STONE_WGSL}"));
        let stone = scene.add(
            Mesh::from_shader(Geometry::custom(stone()), glass)
                .with_name("diamond")
                .with_cast_shadow(false)
                .with_scale(Vec3::splat(STONE)),
        );
        let halo = ShaderMaterial::from_fragment(HALO_WGSL)
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let halo = scene.add(
            Mesh::from_shader(SphereGeometry::new(1.0, 24), halo)
                .with_name("diamond-halo")
                .with_cast_shadow(false)
                .with_pickable(false),
        );
        let cool = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xd8_ea_ff, 0.0, 2.6));
        Self { stone, halo, cool }
    }

    /// Draws it `laid` seconds after the goggles have been laid down, and returns how much of a star it is.
    pub fn draw(&self, scene: &mut Scene, laid: Option<f32>, night: f32, time: f32) -> f32 {
        let k = laid.map_or(0.0, |t| ((t - 1.2) / RISES).clamp(0.0, 1.0));
        let from = TABLE + Vec3::new(0.0, viewer::REST + 0.03, 0.05);
        let risen = smooth(k / THERE);
        let high = from + Vec3::Y * HIGH * risen;
        // First straight up before one's eyes, where it hangs for two seconds, and then away.
        let gone = ((k - LEAVES) / (1.0 - LEAVES)).clamp(0.0, 1.0).powi(3);
        let at = high.lerp(DOOR + STAR.normalize() * AWAY, gone);
        let large = STONE * (1.0 + (GROWN - 1.0) * risen) * (1.0 + gone * 42.0);
        // It is a stone for as long as one sees that it is one, and light from when it leaves.
        let star = smooth((k - LEAVES + 0.02) / 0.22);
        // By the time it would only be a white flake its own light has taken its place.
        let left = 1.0 - smooth((k - LEAVES + 0.02) / 0.11);
        let up = smooth((k - 0.9) / 0.1);
        let there = laid.is_some() && k < 1.0;
        scene.set_visible(self.stone, there && left > 0.02);
        scene.set_visible(self.halo, there && k > 0.0);
        if let Some(cool) = scene.point_lights_mut().get_mut(self.cool) {
            cool.position = at + Vec3::Z * 0.12;
            cool.intensity = 0.9 * smooth(k * 6.0) * (1.0 - smooth(gone * 40.0));
        }
        if let Some(stone) = scene.transform_mut(self.stone) {
            stone.position = at;
            // A little towards whoever looks at it.
            stone.rotation = Quat::from_rotation_x(0.45) * Quat::from_rotation_y(time * 0.45);
            stone.scale = Vec3::splat(large * left.max(0.01));
        }
        if let Some(stuff) = scene.shader_mut(self.stone) {
            // What it is of a stone and what of a star.
            stuff.uniforms[0] = [star, time, night, 0.0];
            stuff.uniforms[1] = SUN.extend(0.0).to_array();
        }
        // It draws together as the stone leaves, or there would be two suns.
        let near = HALO[0] * STONE * (1.0 + (GROWN - 1.0) * risen) * (1.0 - 0.75 * star);
        let point = HALO[1] * at.distance(DOOR + Vec3::new(0.0, 1.6, 1.6));
        let wide = near + (point - near).max(0.0) * star;
        if let Some(halo) = scene.transform_mut(self.halo) {
            halo.position = at;
            halo.scale = Vec3::splat(wide);
        }
        if let Some(stuff) = scene.shader_mut(self.halo) {
            stuff.uniforms[0] = at.extend(wide).to_array();
            let bright = 0.30 * smooth(k * 5.0) + 1.1 * star;
            stuff.uniforms[1][0] = bright * (1.0 - up);
            // The more of a star it is, the smaller and hotter its middle.
            stuff.uniforms[1][1] = 0.022 - 0.017 * star;
            stuff.uniforms[1][2] = star;
        }
        up
    }
}
