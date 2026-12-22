//! The cloud Terminus lies in: banks of it all round the setts, near ones that lap at the rim and far
//! ones as high as hills. They have a body: the last light comes through their edges, the lamps of the
//! station warm what is near, and behind every arch the cloud has the colour of the room.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::{MIDDLE, ROUND, THROUGH, arch};
use crate::sea::COMMON_WGSL;
use crate::zones::cinema::hash;

/// Uniform 0 = (towards the last light, how much of the night there is), 1 = (seconds, how bright the
/// lamps are, 0, 0), 2 to 4 = where the light behind each arch is.
const BANK_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let night = model.custom[0].w;
    let late = model.custom[1].x * 0.012;
    let big = clamp(far / 40.0, 1.0, 4.0);
    let p = in.world_pos * 0.34 / big + vec3<f32>(late, 0.0, late * 0.6);
    let wool = noise2(p.xy + p.z * vec2<f32>(0.7, 0.3)) * 0.50 + noise2(p.zy * 2.3 + p.x) * 0.31 + noise2(p.xz * 5.1 + p.y * 2.0) * 0.19;
    let slope = vec3<f32>(noise2(p.zy * 2.3 + p.x + 0.35), noise2(p.xy + p.z * 0.7 + 0.35), noise2(p.xz * 2.1 + 0.35)) - 0.5;
    let n = normalize(normalize(in.world_normal) + slope * 1.1);
    let last = normalize(vec3<f32>(model.custom[0].x, 0.16, model.custom[0].z));
    let open = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let edge = max(dot(normalize(in.world_normal), view), 0.0);
    // The night from above, blue, and nearly nothing from below.
    var color = mix(vec3<f32>(0.010, 0.010, 0.026), vec3<f32>(0.060, 0.062, 0.135), open * open * (0.55 + 0.7 * wool));
    // What is left of the day: on the side that faces it, and through every edge against it.
    let faces = clamp(dot(n, last) * 0.7 + 0.25, 0.0, 1.0);
    let through = pow(max(dot(-view, last), 0.0), 3.0) * (1.0 - edge);
    let rose = vec3<f32>(0.62, 0.22, 0.21) * (1.25 - night);
    color += rose * (faces * faces * (0.35 + 0.6 * wool) * 0.55 + through * 1.5);
    // The lamps of the station.
    let lamp = vec3<f32>(-13.0, 4.5, 8.0) - in.world_pos;
    let near = 1.0 / (1.0 + dot(lamp, lamp) * 0.0045);
    color += vec3<f32>(1.0, 0.54, 0.23) * model.custom[1].y * near * near * (0.4 + 0.7 * wool) * clamp(dot(n, normalize(lamp)) * 0.7 + 0.3, 0.0, 1.0);
    // And what falls out behind the arches.
    for (var k = 0; k < 3; k++) {
        let off = model.custom[2 + k].xyz - in.world_pos;
        var tint = vec3<f32>(0.10, 0.52, 0.72);
        if (k == 1) { tint = vec3<f32>(0.85, 0.36, 0.12); }
        if (k == 2) { tint = vec3<f32>(0.42, 0.66, 0.66); }
        color += tint * 0.42 * (0.4 + 0.8 * wool) * clamp(dot(n, normalize(off)) * 0.6 + 0.4, 0.0, 1.0) / (1.0 + dot(off, off) * 0.028);
    }
    let alpha = smoothstep(0.10, 0.85, edge + (wool - 0.5) * 1.15) * smoothstep(1.2, 9.0, far);
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// How many heaps there are.
const HEAPS: u32 = 92;

/// The banks.
pub struct Clouds {
    banks: NodeId,
}

impl Clouds {
    pub fn new(scene: &mut Scene) -> Self {
        let mut shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{BANK_WGSL}"))
            .transparent()
            .with_depth_write(false);
        for (k, way) in THROUGH.into_iter().enumerate() {
            let at = arch(k) + way * 7.0 + Vec3::Y * 1.5;
            shader = shader.with_uniform(2 + k, [at.x, at.y, at.z, 0.0]);
        }
        let banks = scene.add(
            Mesh::from_shader(Geometry::custom(banks()), shader)
                .with_name("cloud-banks")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        Self { banks }
    }

    /// Lights them. `west` is where the last light is, `night` how much of the night has come and
    /// `lamps` how bright the station is.
    pub fn show(&self, scene: &mut Scene, west: Vec3, night: f32, lamps: f32, time: f32) {
        if let Some(shader) = scene.shader_mut(self.banks) {
            shader.uniforms[0] = [west.x, west.y, west.z, night];
            shader.uniforms[1] = [time, lamps, 0.0, 0.0];
        }
    }
}

/// Smooth noise in `0.0..1.0` with features about one unit across.
fn noise(x: f32, z: f32) -> f32 {
    let (ix, iz) = (x.floor(), z.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (ease(x - ix), ease(z - iz));
    let at = |i: f32, k: f32| hash((ix + i) as i32 as u32, (iz + k) as i32 as u32 ^ 0x5bd1);
    let row = |k: f32| at(0.0, k) + (at(1.0, k) - at(0.0, k)) * tx;
    row(0.0) + (row(1.0) - row(0.0)) * tz
}

/// Where the middle of heap `k` is, and how large it is: the farthest first, so that they are drawn from
/// the back to the front from anywhere on the setts.
fn heap(k: u32) -> (Vec3, f32) {
    let roll = |salt: u32| hash(k, 900 + salt);
    let near = k as f32 / (HEAPS - 1) as f32;
    let share = 1.0 - near;
    let radius = 3.2 + 3.0 * roll(1) + 24.0 * share * share * (0.5 + 0.7 * roll(2));
    let out = ROUND + 0.9 + radius * 1.32 + 135.0 * share * share;
    // The rails go off to the north and to the south, and the car comes from there.
    let turn = (k as f32 * 0.618_034 + 0.09 * roll(3)).fract() * TAU;
    let way = Vec3::new(turn.cos(), 0.0, turn.sin());
    let low = -radius * (0.62 - 0.34 * share * roll(4)) - 0.7 - 2.2 * (1.0 - share) * roll(5);
    (MIDDLE + way * out + Vec3::Y * low, radius)
}

fn banks() -> MeshData {
    const RINGS: u16 = 13;
    const SIDES: u16 = 24;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..HEAPS {
        let (at, radius) = heap(k);
        // Not over the rails, nor where the tram stands.
        if at.x + radius * 1.3 > -1.0 && at.length() < 60.0 {
            continue;
        }
        let place = |polar: f32, a: f32| {
            let n = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            let lump = |size: f32| {
                let q = n * size + Vec3::splat(k as f32 * 3.7);
                noise(q.x + q.y * 0.6, q.z - q.y * 0.8)
            };
            let r = radius * (0.60 + 0.50 * lump(1.7) + 0.30 * lump(4.1) + 0.10 * lump(8.3));
            at + n * r * Vec3::new(1.2, 0.80, 1.2)
        };
        let base = mesh.vertices.len() as u16;
        for ring in 0..=RINGS {
            // What is under the top of the cloud nobody sees.
            let polar = f32::from(ring) / f32::from(RINGS) * PI * 0.66;
            for side in 0..=SIDES {
                let a = f32::from(side) / f32::from(SIDES) * TAU;
                let p = place(polar, a);
                let e = 0.09;
                let (down, round) = (place(polar + e, a) - p, place(polar.max(0.05), a + e) - place(polar.max(0.05), a));
                let n = round.cross(down);
                let out = (p - at).normalize_or(Vec3::Y);
                let n = if n.dot(out) < 0.0 { -n } else { n };
                let n = (n.normalize_or(out) * 0.75 + out * 0.25).normalize_or(out);
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), [0.0, 0.0]));
            }
        }
        let across = SIDES + 1;
        for ring in 0..RINGS {
            for side in 0..SIDES {
                let a = base + ring * across + side;
                let (b, c, d) = (a + 1, a + across, a + across + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_bank_lies_on_the_setts() {
        let mesh = banks();
        assert!(mesh.vertices.len() < 65_535);
        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.position);
            let off = (at - MIDDLE).with_y(0.0).length();
            assert!(off > ROUND + 0.1 || at.y < -0.6, "{at}");
        }
    }
}
