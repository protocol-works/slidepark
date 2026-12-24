//! The greenhouse: the river runs down its nave under palms of glass, green and gold, and their light lies
//! on the water, on sleeves and on hands.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::borrowed::{Hole, raise};
use super::{Site, TIMES};
use crate::assets::register;
use crate::links::hill::{Building, Hour};
use crate::links::lucid::again::course::Way;
use crate::links::meshkit::{hash1, smooth};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Uniforms: 0 = (towards the rose, seconds), 1 = its light. `uv` is across a leaf and along it; whole
/// numbers more along `u` tell one leaf from the next, and the trunks have `u` below nothing.
const PALM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, view) < 0.0) { n = -n; }
    let sun = model.custom[0].xyz;
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0);
    var color: vec3<f32>;
    if (in.uv.x < 0.0) {
        // The trunk: a coil of smoked glass with a thread of amber light in it.
        let ring = mix(0.75, abs(fract(in.uv.y * 0.9) - 0.5) * 2.0, smoothstep(0.35, 0.10, fwidth(in.uv.y * 0.9)));
        let core = pow(max(dot(n, view), 0.0), 2.0);
        color = mix(vec3<f32>(0.014, 0.026, 0.018), vec3<f32>(0.26, 0.15, 0.035), core * core) * (0.62 + 0.45 * smoothstep(0.0, 0.7, ring));
        color += vec3<f32>(0.9, 0.66, 0.30) * edge * 0.25;
    } else {
        let id = floor(in.uv.x);
        let x = fract(in.uv.x) * 2.0 - 1.0;
        let y = in.uv.y;
        // Panes from the rib outwards, in lead.
        let along = (y + 0.22 * abs(x)) * 3.0;
        let vein = 0.5 - abs(fract(along) - 0.5);
        let e = max(fwidth(along), 0.001);
        let ex = max(fwidth(x), 0.001);
        let lead = mix(1.0, smoothstep(0.03, 0.03 + e, vein), smoothstep(0.4, 0.12, e)) * mix(1.0, smoothstep(0.05, 0.05 + ex, abs(x)), smoothstep(0.4, 0.12, ex));
        let cell = hash21(vec2<f32>(id, floor(along) * 2.0 + step(0.0, x)));
        // Whole leaves are of one glass: most are green, one in four has begun to turn gold.
        let own = hash21(vec2<f32>(id, 5.0));
        let green = mix(vec3<f32>(0.010, 0.11, 0.040), vec3<f32>(0.11, 0.30, 0.045), 0.6 * own + 0.4 * cell);
        let glass = mix(green, vec3<f32>(0.62, 0.34, 0.05), smoothstep(0.70, 0.90, own) * (0.35 + 0.65 * y));
        // The light comes through it from behind, and more the straighter one looks into it.
        let through = 0.42 + 0.9 * pow(max(dot(-view, sun), 0.0), 3.0) + 0.35 * abs(dot(n, sun));
        let hot = exp(-pow(fract(along) - 0.5, 2.0) * 7.0);
        color = glass * through * (0.6 + 0.8 * hot) * mix(0.45, 1.0, lead) * 1.35;
        color += model.custom[1].rgb * edge * 0.20;
    }
    let r = reflect(-view, n);
    color += model.custom[1].rgb * pow(max(dot(r, sun), 0.0), 60.0) * 0.8;
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let fog = clamp((far - scene.fog_params.x) / max(scene.fog_params.y, 0.001), 0.0, 1.0);
    return vec4<f32>(mix(color, scene.fog_color.rgb, fog), 1.0);
}
"#;

/// A leaf of glass from `a` to `b`, `half` as wide as that to either side, bulging along `up`.
fn leaf(mesh: &mut MeshData, id: u32, (a, b): (Vec3, Vec3), half: f32, up: Vec3) {
    const PIECES: u32 = 4;
    let side = (b - a).cross(up).normalize_or(Vec3::X);
    let first = mesh.vertices.len() as u16;
    for j in 0..=PIECES {
        let t = j as f32 / PIECES as f32;
        let wide = half * (t.powf(0.55) * (1.0 - t).powf(0.8) * 2.0 + 0.03);
        for u in [-1.0_f32, 0.0, 1.0] {
            let at = a.lerp(b, t) + side * (u * wide) - up * (0.35 * wide * u.abs());
            let normal = (up + side * (0.35 * u)).normalize_or(Vec3::Y);
            // Of eight kinds: larger numbers have no room for how far across one is.
            let uv = [(id % 8) as f32 + 0.5 + 0.49 * u, t];
            mesh.vertices
                .push(Vertex::new(at.to_array(), normal.to_array(), uv));
        }
    }
    for j in 0..PIECES as u16 {
        for i in 0..2 {
            let p = first + j * 3 + i;
            mesh.indices.extend([p, p + 1, p + 4, p, p + 4, p + 3]);
        }
    }
}

/// The palms along both sides of the nave whose floor is at `g`.
fn palms(g: Vec3) -> MeshData {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    let mut id = 0;
    for k in 0..12_u32 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let foot = g + Vec3::new(
            39.0 - 7.0 * k as f32,
            0.0,
            side * (9.8 + 2.0 * hash1(k, 81)),
        );
        let high = 14.0 + 6.5 * hash1(k, 82);
        let lean = Vec3::new(hash1(k, 83) - 0.5, 0.0, -side * 0.9) * 2.8;
        let at = |t: f32| foot + Vec3::Y * (high * t) + lean * (t * t);
        // The trunk, thick at its foot.
        let first = all.vertices.len() as u16;
        const ROUND: u16 = 12;
        for j in 0..=14_u16 {
            let t = f32::from(j) / 14.0;
            let r = 0.62 - 0.30 * smooth(0.0, 0.35, t) + 0.05 * (t * 44.0).sin().abs();
            for i in 0..=ROUND {
                let a = f32::from(i) / f32::from(ROUND) * TAU;
                let n = Vec3::new(a.cos(), 0.0, a.sin());
                all.vertices.push(Vertex::new(
                    (at(t) + n * r).to_array(),
                    n.to_array(),
                    [-1.0, t * high],
                ));
            }
        }
        for j in 0..14 {
            for i in 0..ROUND {
                let p = first + j * (ROUND + 1) + i;
                let q = p + ROUND + 1;
                all.indices.extend([p, q, p + 1, p + 1, q, q + 1]);
            }
        }
        let crown = at(1.0);
        for frond in 0..12_u32 {
            let n = k * 31 + frond;
            let a = (frond as f32 + 0.8 * hash1(n, 84)) / 12.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let long = 6.0 + 2.2 * hash1(n, 85);
            let rise = 1.6 + 2.2 * hash1(n, 86);
            let rib = |t: f32| {
                crown + out * (long * t) + Vec3::Y * (rise * 1.7 * t - (rise + 3.8) * t * t)
            };
            let across = out.cross(Vec3::Y);
            for j in 1..=9_u32 {
                let t = j as f32 / 9.5;
                let (p, on) = (rib(t), (rib(t + 0.02) - rib(t)).normalize_or(out));
                let up = across.cross(on).normalize_or(Vec3::Y);
                let up = if up.y < 0.0 { -up } else { up };
                let reach = 2.1 * (1.0 - 0.55 * t) * (0.5 + 0.5 * smooth(0.0, 0.25, t));
                for side in [-1.0_f32, 1.0] {
                    let to = p + (across * side + on * 0.75 - up * 0.32) * reach;
                    leaf(&mut all, id, (p, to), 0.34, up);
                    id += 1;
                }
            }
        }
    }
    all
}

/// What the palms throw down: fans of green and gold.
fn dapples() -> Texture2D {
    const SIZE: u32 = 256;
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / SIZE as f32 * 6.0;
            let mut light = Vec3::splat(0.05);
            for n in 0..34_u32 {
                let at = Vec2::new(hash1(n, 961), hash1(n, 962)) * 6.0;
                let off = p - at;
                let r = off.length();
                if r > 1.1 {
                    continue;
                }
                let a = off.y.atan2(off.x) + hash1(n, 963) * TAU;
                let finger = ((a * 1.75).rem_euclid(1.0) - 0.5).abs() * 2.0;
                let there = smooth(0.62, 0.30, finger * (0.7 + 0.5 * r))
                    * smooth(1.05, 0.75, r)
                    * smooth(0.04, 0.2, r);
                let glass = Vec3::new(0.30, 0.80, 0.16)
                    .lerp(Vec3::new(1.0, 0.72, 0.16), smooth(0.4, 0.6, hash1(n, 964)));
                light = light.max(glass * there);
            }
            let edge = (Vec2::splat(3.0) - p).length() / 3.0;
            light *= smooth(1.0, 0.75, edge);
            for c in light.to_array() {
                texels.push((c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(SIZE, SIZE, texels)
}

/// See the head of the file.
pub struct House {
    palms: NodeId,
    light: usize,
}

impl House {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        (way, hour): (&Way, &Hour),
        site: &Site,
    ) -> BuildResult<Self> {
        let (water, on, _) = way.water(0.5 * (way.stops.nave.0 + way.stops.nave.1));
        // In at one gable and out at the other, with nothing in the way between them.
        let hole = Hole::arch(water, on, (-70.0, 70.0), 5.2, (-1.9, 4.4));
        let place =
            Mat4::from_scale_rotation_translation(Vec3::splat(TIMES), Quat::IDENTITY, site.at);
        raise(scene, ctx, hour, Building::Greenhouse, place, &[hole])?;
        let warm = crate::links::meshkit::tint(hour.sun_color, 1.2);
        let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{PALM_WGSL}"))
            .with_uniform(0, hour.sun_dir.extend(0.0).to_array())
            .with_uniform(1, [warm[0], warm[1], warm[2], 0.0])
            .with_double_sided(true);
        let palms = scene.add(
            Mesh::from_shader(Geometry::custom(palms(site.at)), look)
                .with_name("again-palms")
                .with_pickable(false)
                .with_cast_shadow(false),
        );
        let picture = register(scene, &dapples());
        let light =
            SpotLight::new(water, Vec3::NEG_Y, 0xffffff, 0.0, 40.0, 0.62).with_gobo(picture);
        Ok(Self {
            palms,
            light: scene.add_spot_light(light),
        })
    }

    /// Their light goes with a rider at `s`.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32, rose: Vec3) {
        let nave = way.stops.nave;
        let lit = smooth(nave.0 - 14.0, nave.0 + 8.0, s) * smooth(nave.1 + 6.0, nave.1 - 8.0, s);
        // It hangs over the rider and sways, as if it came through one crown after the other.
        let (at, on, right) = way.water(s);
        let from = at + Vec3::Y * 17.0 + on * 4.0 + right * (2.5 * (s * 0.07).sin());
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.position = from;
            light.direction =
                (at + on * (3.0 + 2.0 * (s * 0.11).sin()) - from).normalize_or(Vec3::NEG_Y);
            light.intensity = 620.0 * lit;
        }
        if let Some(shader) = scene.shader_mut(self.palms) {
            let sun = (rose - at).normalize_or(Vec3::Z);
            shader.uniforms[0][..3].copy_from_slice(&sun.to_array());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palms_fit_into_one_mesh() {
        let mesh = palms(Vec3::ZERO);
        assert!(mesh.vertices.len() < 65_000, "{}", mesh.vertices.len());
        assert!(mesh.triangle_count() < 50_000, "{}", mesh.triangle_count());
        assert!(mesh.vertices.iter().all(|v| Vec3::from(v.pos).is_finite()));
    }
}
