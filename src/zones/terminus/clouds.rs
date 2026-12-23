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
    let wool = noise2(p.xy + p.z * vec2<f32>(0.7, 0.3)) * 0.42 + noise2(p.zy * 2.3 + p.x) * 0.27 + noise2(p.xz * 5.1 + p.y * 2.0) * 0.18 + noise2(p.xy * 11.0 + p.z * 7.0) * 0.13;
    let slope = vec3<f32>(noise2(p.zy * 2.3 + p.x + 0.35), noise2(p.xy + p.z * 0.7 + 0.35), noise2(p.xz * 2.1 + 0.35)) - 0.5 + (vec3<f32>(noise2(p.zy * 7.0 + p.x * 3.0), noise2(p.xy * 6.1 + p.z * 4.0), noise2(p.xz * 6.7 + p.y * 3.0)) - 0.5) * 0.7;
    let n = normalize(normalize(in.world_normal) + slope * 1.5);
    let last = normalize(vec3<f32>(model.custom[0].x, 0.16, model.custom[0].z));
    let open = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    // Between two swells it is dark.
    let deep = smoothstep(-0.15, 0.55, dot(normalize(in.world_normal), vec3<f32>(in.uv.x, sqrt(max(1.0 - dot(in.uv, in.uv), 0.0)), in.uv.y)));
    let edge = max(dot(normalize(in.world_normal), view), 0.0);
    // The night from above, blue, and nearly nothing from below.
    var color = mix(vec3<f32>(0.010, 0.010, 0.026), vec3<f32>(0.046, 0.046, 0.112), open * open * (0.55 + 0.7 * wool));
    // What is left of the day: on the side that faces it, and through every edge against it.
    let faces = clamp(dot(n, last) * 0.7 + 0.25, 0.0, 1.0);
    let through = pow(max(dot(-view, last), 0.0), 3.0) * (1.0 - edge);
    let rose = vec3<f32>(0.62, 0.22, 0.21) * (1.25 - night);
    color += rose * (faces * faces * (0.15 + 0.9 * wool) * 0.48 + through * 1.5);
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
        color += tint * 0.13 * (0.4 + 0.8 * wool) * clamp(dot(n, normalize(off)) * 0.6 + 0.4, 0.0, 1.0) / (1.0 + dot(off, off) * 0.028);
    }
    color *= 0.45 + 0.55 * deep;
    // Far off it goes over into the evening.
    let west = dot(normalize(-view.xz + vec2<f32>(1e-4, 0.0)), normalize(last.xz)) * 0.5 + 0.5;
    color = mix(color, vec3<f32>(0.034, 0.026, 0.066) + vec3<f32>(0.20, 0.070, 0.080) * pow(west, 2.0) * (1.3 - night), smoothstep(30.0, 230.0, far) * 0.75);
    // Thick towards its middle, frayed at its edges, and lost in the top of the cloud below.
    let out = vec3<f32>(in.uv.x, sqrt(max(1.0 - dot(in.uv, in.uv), 0.0)), in.uv.y);
    let thick = max(dot(out, view), 0.0);
    let alpha = smoothstep(0.06, 0.72, thick + (wool - 0.5) * 1.1) * smoothstep(1.2, 9.0, far) * smoothstep(-6.4, -2.6, in.world_pos.y);
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// How many heaps there are.
const HEAPS: u32 = 78;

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

/// How a heap is lumped: the balls it is made of, by where their middles are and how large they are, in
/// radii of the heap.
fn balls(k: u32) -> [(Vec3, f32); 34] {
    std::array::from_fn(|n| {
        let roll = |salt: u32| hash(k * 64 + n as u32, 950 + salt);
        let turn = roll(1) * TAU;
        let up = 0.02 + 0.98 * roll(2);
        let out = (1.0 - up * up).sqrt();
        let way = Vec3::new(turn.cos() * out, up, turn.sin() * out);
        // A dozen large ones, and small ones that sit on them.
        if n < 12 {
            (way * (0.36 + 0.16 * roll(3)), 0.40 + 0.18 * roll(4))
        } else {
            (way * (0.76 + 0.12 * roll(3)), 0.13 + 0.12 * roll(4))
        }
    })
}

/// How far the surface of `balls` is from the middle of the heap along `way`.
fn surface(balls: &[(Vec3, f32)], way: Vec3) -> f32 {
    (balls.iter())
        .filter_map(|(at, r)| {
            let on = way.dot(*at);
            let left = on * on - at.length_squared() + r * r;
            (left > 0.0).then(|| on + left.sqrt())
        })
        .fold(0.52, f32::max)
}

fn banks() -> MeshData {
    const RINGS: u16 = 17;
    const SIDES: u16 = 44;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..HEAPS {
        let (at, radius) = heap(k);
        // Not over the rails, nor where the tram stands.
        if at.x + radius * 1.3 > -1.0 && at.length() < 60.0 {
            continue;
        }
        // Nor in the rooms behind the arches.
        let near = |k: usize| (at - arch(k) - THROUGH[k] * 2.4).with_y(0.0).length();
        if (0..3).any(|k| near(k) < radius * 1.45 + 2.6) {
            continue;
        }
        let balls = balls(k);
        let place = |polar: f32, a: f32| {
            let way = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            let rough = noise(way.x * 7.0 + k as f32 * 3.7, way.z * 7.0 + way.y * 3.0);
            let r = radius * (surface(&balls, way) + 0.05 * rough);
            at + way * r * Vec3::new(1.2, 0.86, 1.2)
        };
        let base = mesh.vertices.len() as u16;
        for ring in 0..=RINGS {
            // What is under the top of the cloud nobody sees.
            let polar = f32::from(ring) / f32::from(RINGS) * PI * 0.5;
            for side in 0..=SIDES {
                let a = f32::from(side) / f32::from(SIDES) * TAU;
                let p = place(polar, a);
                let e = 0.05;
                let round = place(polar.max(0.05), a + e) - place(polar.max(0.05), a - e);
                let down = place(polar + e, a) - place(polar - e, a);
                let out = (p - at).normalize_or(Vec3::Y);
                let n = round.cross(down).normalize_or(out);
                let n = if n.dot(out) < 0.0 { -n } else { n };
                // The shader wants to know which way the middle is: that is where it is thick.
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), [out.x, out.z]));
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
            let at = Vec3::from(vertex.pos);
            let off = (at - MIDDLE).with_y(0.0).length();
            assert!(off > ROUND + 0.1 || at.y < -0.6, "{at}");
        }
    }
}
