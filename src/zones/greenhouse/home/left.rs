//! What the water leaves: drips from the ribs of the vault and the tips of the ivy, each with its
//! ring on the pool, a ribbon of kelp across the panes, and a starfish on the stone by the pool,
//! where no water has been.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::flora::open_water;
use super::super::shell::{COPING_W, COPING_Y, POOL};
use super::super::{HALF_L, SPRING_Y, VAULT_R, WATER_Y, sun_direction};
use super::course::passes;
use super::wake::roll;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// What the drips are called, the kelp and the starfish.
pub const DRIPS: &str = "fallen-drips";
pub const KELP: &str = "stranded-kelp";
pub const STAR: &str = "starfish";

/// How many places are tried along the ribs, and how many in the ivy.
const PLACES: u32 = 130;
const TIPS: usize = 70;
/// How long a drop swells before it falls.
const HANGS: f32 = 0.55;
/// From one drop to the next it takes this long at least, and so many sixteenths of a second more.
/// The shader gets its numbers in halves, so they have to be small and round.
const EVERY: f32 = 2.0;

/// A place that drips, a few times and then no more.
#[derive(Clone, Copy, Debug)]
pub struct Drip {
    from: Vec3,
    /// Seconds after the water has begun to go, from one drop to the next, and how many.
    start: f32,
    every: f32,
    times: f32,
}

impl Drip {
    /// How many of its drops have come down by `since`.
    fn landed(&self, since: f32) -> f32 {
        let falls = (2.0 * (self.from.y - WATER_Y) / 9.81).sqrt();
        ((since - self.start - HANGS - falls) / self.every + 1.0)
            .floor()
            .clamp(0.0, self.times)
    }

    /// Where a drop of it has hit the water between `before` and `now`.
    pub fn hits(&self, before: f32, now: f32) -> Option<[f32; 2]> {
        (self.landed(now) > self.landed(before)).then_some([self.from.x, self.from.z])
    }
}

/// A place at `from` that begins some time after the water has passed it.
fn place(from: Vec3, seed: u32) -> Option<Drip> {
    let own = |n: u32| roll(seed.wrapping_mul(17).wrapping_add(n + 4000));
    let late = own(3);
    let start = passes(from.y) + 0.4 + 7.0 * late * late;
    let wet = from.z.abs() < HALF_L - 0.5 && open_water(from.x, from.z, 0.05);
    wet.then_some(Drip {
        from,
        start: (start * 32.0).round() / 32.0,
        every: EVERY + (40.0 * own(4)).floor() / 16.0,
        times: 2.0 + (own(5) * 5.0).floor(),
    })
}

/// The places: under the ribs and the ivy of `scene`, where there is water to fall into.
pub fn drips(scene: &Scene) -> Vec<Drip> {
    let rib = |k: u32| {
        let own = |n: u32| roll(k.wrapping_mul(17).wrapping_add(n + 4000));
        let round = 0.42 + 2.3 * own(0);
        // Every third runs along the glass a little before it lets go.
        let along = if k.is_multiple_of(3) {
            own(1) * 3.0
        } else {
            own(1) * 0.1 - 0.05
        };
        let z = -12.0 + 3.0 * (own(2) * 7.0).floor() + along;
        let far = VAULT_R - 0.16;
        let from = Vec3::new(round.cos() * far, SPRING_Y + round.sin() * far, z);
        place(from, k)
    };
    // A strand is as long as it is high.
    let tips: Vec<Vec3> = (scene.instanced_meshes().iter())
        .filter(|m| m.mesh.name == "ivy-strands")
        .flat_map(|m| m.mesh.matrices())
        .map(|strand| strand.w_axis.truncate() - strand.y_axis.truncate() * 0.96)
        .filter(|tip| tip.y > 1.4 && open_water(tip.x, tip.z, 0.05))
        .collect();
    let some = (tips.len() / TIPS).max(1);
    let ivy = (tips.iter().step_by(some).zip(0..)).filter_map(|(tip, k)| place(*tip, 900 + k));
    (0..PLACES).filter_map(rib).chain(ivy).collect()
}

/// Uniforms: 0 = seconds since the water began to go. `uv` holds the corner, how many times the
/// place drips and how often, all in one number, and when it begins.
const DRIPS_WGSL: &str = r#"
const HANGS: f32 = 0.55;
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let code = u32(v.uv.x + 0.5);
    let corner = code & 3u;
    let times = f32((code >> 2u) & 7u);
    let every = 2.0 + f32(code >> 5u) / 16.0;
    let age = model.custom[0].x - v.uv.y;
    let turn = floor(age / every);
    let u = age - turn * every;
    let fall = max(u - HANGS, 0.0);
    var at = v.pos;
    at.y -= 4.905 * fall * fall;
    let live = step(0.0, age) * step(turn + 0.5, times) * step(0.14, at.y);
    let swells = smoothstep(0.0, HANGS, u);
    let pixel = length(at - scene.camera_pos.xyz) * 0.0016;
    // A falling drop is drawn out by the time a picture takes.
    let long = max(0.004 + 9.81 * fall * 0.006, pixel) * swells;
    let wide = max(0.0035, pixel * 0.9) * swells;
    let right = vec3<f32>(scene.view[0].x, scene.view[1].x, scene.view[2].x);
    let side = select(-1.0, 1.0, corner == 1u || corner == 2u);
    let end = select(-1.0, 1.0, corner >= 2u);
    at += (right * side * wide + vec3<f32>(0.0, end * long, 0.0)) * live;
    var out = shown(at, vec3<f32>(0.0, 1.0, 0.0), vec2<f32>(side, end));
    // One that falls close by is gone before it is seen.
    let close = smoothstep(0.9, 2.6, pixel / 0.0016);
    out.world_normal = vec3<f32>(min(0.0100 / (pixel * 0.9), 1.0) * close, 0.0, 0.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let across = 1.0 - in.uv.x * in.uv.x;
    let along = 1.0 - pow(abs(in.uv.y), 3.0);
    let lit = vec3<f32>(1.9, 1.55, 1.10) * (0.35 + 0.65 * smoothstep(0.3, -0.9, in.uv.y));
    return vec4<f32>(lit, across * along * 0.95 * in.world_normal.x);
}
"#;

/// A card for each of `places`.
pub fn falling(places: &[Drip]) -> Mesh {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for drip in places {
        let base = mesh.vertices.len() as u16;
        let code = drip.times * 4.0 + ((drip.every - EVERY) * 16.0).round() * 32.0;
        for corner in 0..4_u8 {
            let uv = [code + f32::from(corner), drip.start];
            (mesh.vertices).push(Vertex::new(drip.from.to_array(), [0.0, 1.0, 0.0], uv));
        }
        (mesh.indices).extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let shader = ShaderMaterial::new(format!("{MODULE_WGSL}{DRIPS_WGSL}"))
        .with_double_sided(true)
        .transparent()
        .with_depth_write(false);
    Mesh::from_shader(Geometry::custom(mesh), shader).with_name(DRIPS)
}

/// Uniforms: 6 = the evening sun. `uv.x` is the blade of the picture and the place across it, or
/// over 3 the stalk.
const KELP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sun = normalize(model.custom[6].xyz);
    let picture = textureSample(tex0, tex_sampler, vec2<f32>((floor(min(in.uv.x, 2.999)) + 0.02 + 0.96 * fract(in.uv.x)) / 3.0, 1.0 - in.uv.y));
    var skin = picture.rgb * picture.rgb;
    var thin = 1.0;
    if (in.uv.x >= 3.0) {
        skin = vec3<f32>(0.10, 0.06, 0.02);
        thin = 0.15;
    } else if (picture.a < 0.45) {
        discard;
    }
    // It lies on the far side of the glass: what is seen is the evening through it.
    let n = normalize(in.world_normal);
    let folds = 0.75 + 0.5 * noise2(in.world_pos.xz * 17.0 + in.world_pos.y * 9.0);
    let through = (0.45 + 1.5 * max(dot(n, sun), 0.0)) * folds * thin;
    let d = normalize(in.world_pos - scene.camera_pos.xyz);
    let gloss = pow(max(dot(reflect(d, -n), vec3<f32>(0.0, -0.6, 0.8)), 0.0), 20.0) * 0.10;
    return vec4<f32>(skin * vec3<f32>(1.75, 1.38, 0.36) * through + gloss, 1.0);
}
"#;

/// The point of the vault's outside `s` metres down its western side from near the ridge, at `z`.
fn over(s: f32, z: f32, off: f32) -> (Vec3, Vec3, Vec3) {
    let a = 1.86 + s / VAULT_R;
    let out = Vec3::new(a.cos(), a.sin(), 0.0);
    let at = Vec3::new(0.0, SPRING_Y, z) + out * (VAULT_R + 0.09 + off);
    (at, out, Vec3::new(-a.sin(), a.cos(), 0.0))
}

/// A ribbon of kelp, dropped across the bars of the vault.
fn stranded() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut ribbon = |points: &[(Vec3, Vec3, f32, [f32; 2], f32)]| {
        let base = mesh.vertices.len() as u16;
        for (at, side, half, u, v) in points {
            let n = Vec3::new(at.x, at.y - SPRING_Y, 0.0).normalize_or(Vec3::Y);
            for (x, u) in [(-1.0, u[0]), (1.0, u[1])] {
                let ruffle = n * (0.016 * (v * 23.0 + x * 1.3).sin());
                let p = *at + *side * (x * half) + ruffle;
                let lean = (n + *side * (0.35 * x * (v * 23.0).cos())).normalize_or(n);
                (mesh.vertices).push(Vertex::new(p.to_array(), lean.to_array(), [u, *v]));
            }
        }
        for j in 0..points.len() as u16 - 1 {
            let a = base + j * 2;
            mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    };
    let long = 2.7;
    let wind = |s: f32| -10.6 + 0.34 * (s * 1.9).sin() + 0.16 * s;
    let stalk: Vec<_> = (0..=24)
        .map(|j| {
            let s = long * j as f32 / 24.0;
            let (at, _, _) = over(s, wind(s), 0.01);
            (at, Vec3::Z, 0.022, [3.2, 3.8], j as f32 / 24.0)
        })
        .collect();
    ribbon(&stalk);
    for k in 0..12_u32 {
        let own = |n: u32| roll(k * 13 + n + 900);
        let s0 = 0.05 + 0.22 * k as f32;
        let hand = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        // They leave the stalk aslant and fall in with the slope of the glass.
        let size = 0.75 + 0.5 * own(0);
        let cell = (own(1) * 2.999).floor();
        let blade: Vec<_> = (0..=8)
            .map(|j| {
                let v = j as f32 / 8.0;
                let aside = hand * size * (0.75 * v - 0.33 * v * v) * (0.7 + 0.5 * own(2));
                let down = s0 + size * (0.35 * v + 0.45 * v * v);
                let (at, _, slope) = over(down, wind(s0) + aside, 0.012 + 0.01 * own(3));
                let along = (slope * (0.35 + 0.9 * v) + Vec3::Z * hand * (0.75 - 0.66 * v))
                    .normalize_or(slope);
                let n = Vec3::new(at.x, at.y - SPRING_Y, 0.0).normalize_or(Vec3::Y);
                let half = 0.115 * size / 0.8;
                (at, n.cross(along), half, [cell + 0.001, cell + 0.999], v)
            })
            .collect();
        ribbon(&blade);
    }
    mesh
}

/// The kelp, with the picture of its blades.
pub fn kelp(weed: TextureId) -> Mesh {
    let sun = sun_direction();
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{KELP_WGSL}"))
        .with_uniform(super::brink::LOW_SUN, [sun.x, sun.y, sun.z, 0.0])
        .with_texture(0, weed)
        .with_double_sided(true);
    Mesh::from_shader(Geometry::custom(stranded()), shader).with_name(KELP)
}

/// A starfish as wide as a hand, one of its arms lifted.
fn star() -> MeshData {
    const ROUND: u16 = 90;
    const OUT: u16 = 9;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let place = |a: f32, k: f32| {
        // Five arms, none of them quite the same.
        let arm = (a * 5.0 / std::f32::consts::TAU).round();
        let own = roll(arm.rem_euclid(5.0) as u32 + 60);
        let off = a - arm * std::f32::consts::TAU / 5.0;
        let long = 0.150 + 0.045 * own;
        let slim = (off / 0.30).abs();
        let reach = 0.048 + (long - 0.048) / (1.0 + slim * slim * 4.5);
        let r = reach * k;
        let bent = a + (own - 0.5) * 4.0 * r;
        let thick = 0.036 * (1.0 - 0.62 * (r / long)) * (1.0 - k.powi(4)).max(0.0).sqrt();
        let warts = 0.0022 * (a * 41.0).sin() * (r * 420.0).sin() * (1.0 - k);
        let lifts = if own > 0.8 {
            3.0 * (r - 0.05).max(0.0).powi(2)
        } else {
            0.0
        };
        Vec3::new(bent.cos() * r, thick + warts + lifts, bent.sin() * r)
    };
    for i in 0..=ROUND {
        let a = f32::from(i) / f32::from(ROUND) * std::f32::consts::TAU;
        for j in 0..=OUT {
            let k = f32::from(j) / f32::from(OUT);
            let p = place(a, k);
            let (da, dk) = (0.01, 0.02);
            let n = if j == 0 {
                Vec3::Y
            } else {
                let round = place(a + da, k) - place(a - da, k);
                let out = place(a, (k + dk).min(1.0)) - place(a, k - dk);
                round.cross(out).normalize_or(Vec3::Y)
            };
            let n = if n.y < 0.0 { -n } else { n };
            (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), [p.x, p.z]));
        }
    }
    let stride = OUT + 1;
    for i in 0..ROUND {
        for j in 0..OUT {
            let a = i * stride + j;
            (mesh.indices).extend([a, a + stride, a + 1, a + 1, a + stride, a + stride + 1]);
        }
    }
    mesh
}

/// The starfish, on the stone at the far side of the pool.
pub fn starfish() -> Mesh {
    let skin = StandardMaterial::from_hex(0xf2763a)
        .with_roughness(0.42)
        .with_clearcoat(0.4, 0.25)
        .with_double_sided(true);
    Mesh::new(Geometry::custom(star()), skin)
        .with_name(STAR)
        .with_position(Vec3::new(1.12, COPING_Y, POOL.min.y - COPING_W * 0.45))
        .with_rotation(Quat::from_rotation_y(0.5))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::EBB;

    #[test]
    fn it_drips_after_the_water_and_only_for_a_while() {
        let places = drips(&Scene::new());
        assert!((40..=PLACES as usize).contains(&places.len()));
        for drip in &places {
            assert!(drip.start > passes(drip.from.y), "{drip:?}");
            // What the shader is given comes through in half the bits.
            assert!(drip.start < 32.0 && (2.0..8.0).contains(&drip.times));
            assert!((0.0..64.0).contains(&((drip.every - EVERY) * 16.0)));
            let falls = (2.0 * (drip.from.y - WATER_Y) / 9.81).sqrt();
            assert!(drip.every > HANGS + falls, "one drop at a time: {drip:?}");
            assert_eq!(drip.landed(0.0), 0.0);
            assert_eq!(drip.landed(EBB.1 - EBB.0 + 60.0), drip.times);
            // Every one of them leaves its ring.
            let rings = (0..6000).filter(|k| {
                let now = *k as f32 / 60.0;
                drip.hits(now - 1.0 / 60.0, now).is_some()
            });
            assert_eq!(rings.count() as f32, drip.times);
        }
    }

    #[test]
    fn the_kelp_lies_on_the_glass_and_the_starfish_on_the_stone() {
        for v in &stranded().vertices {
            let p = Vec3::from(v.pos);
            let off = Vec2::new(p.x, p.y - SPRING_Y).length() - VAULT_R - 0.07;
            assert!((0.0..0.08).contains(&off), "{p}: {off}");
        }
        let star = star();
        assert!(
            star.vertices
                .iter()
                .all(|v| (-0.004..0.09).contains(&v.pos[1]))
        );
        assert!(star.indices.len() / 3 < 2000);
    }
}
