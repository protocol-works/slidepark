//! The weed outside the windows: giant kelp, stalk by stalk and blade by blade, rising out of the
//! dark past the glass and moving with the swell.

use relic::core::Vertex;
use relic::prelude::*;

use super::Gallery;
use super::water::{put, sunken};
use crate::assets::{TexKind, register};
use crate::links::meshkit::{Batch, hash1, smooth};
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// How far below and above the tube a stalk reaches, metres.
const REACH: (f32, f32) = (17.0, 13.0);
/// The water kept clear on the left for the whale: metres from the tube to its near and far side.
const LANE: (f32, f32) = (3.5, 9.5);
/// No stalk stands nearer the middle of the tube than this.
const NEAREST: f32 = 2.75;

/// `uv.x` picks one of three blades of the picture and the place across it, or is under zero for a
/// stalk; `uv.y` runs from the foot of a blade to its tip.
const KELP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    var n = unpacked(v.normal_oct);
    var p = v.pos;
    let line = model.custom[0].xyz + model.custom[1].xyz * dot(p - model.custom[0].xyz, model.custom[1].xyz);
    let high = clamp((p.y - line.y + 17.0) / 22.0, 0.0, 1.3);
    // The swell takes the whole stand one way and then the other, each stalk a little after the
    // next, its top after its foot.
    let late = p.x * 0.17 + p.z * 0.23 - p.y * 0.16;
    let surge = sin(t * 0.62 + late) + 0.35 * sin(t * 1.07 + late * 1.9 + 1.0);
    p += (model.custom[1].xyz * 0.50 + vec3<f32>(0.10, 0.0, 0.16)) * surge * high * high;
    // Blades trail after that and ripple to their tips.
    if (v.uv.x >= 0.0) {
        let w = v.uv.y;
        let own = floor(v.uv.x) * 2.1 + p.y * 2.3 + p.x * 1.1;
        p += model.custom[1].xyz * (0.16 * w * w * cos(t * 0.62 + late - 0.8));
        p += n * (0.055 * w * sin(t * 1.9 + own - w * 5.5));
        n = normalize(n + model.custom[1].xyz * (0.45 * w * cos(t * 1.9 + own - w * 5.5)));
    }
    return shown(p, n, v.uv);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let cell = clamp(in.uv.x, 0.0, 2.999);
    let picture = textureSample(tex0, tex_sampler, vec2<f32>((floor(cell) + 0.02 + 0.96 * fract(cell)) / 3.0, 1.0 - in.uv.y));
    if (in.uv.x >= 0.0 && picture.a < 0.45) { discard; }
    var albedo = picture.rgb * picture.rgb * 0.9 + picture.rgb * 0.1;
    var thin = 0.95;
    if (in.uv.x < 0.0) {
        albedo = vec3<f32>(0.20, 0.13, 0.035) * (0.7 + 0.5 * noise2(in.uv * vec2<f32>(30.0, 9.0)));
        thin = 0.15;
    }
    // Light lies on the side towards the surface and glows through to the other.
    let front = daylight(in.world_pos, n);
    let behind = daylight(in.world_pos, -n);
    let r = reflect(-to_eye, n);
    let sheen = water_colour(r) * (0.06 + 0.5 * pow(1.0 - max(dot(n, to_eye), 0.0), 4.0)) * 0.8;
    let color = albedo * front * 0.85 + albedo * vec3<f32>(1.15, 1.05, 0.55) * behind * thin + sheen;
    return vec4<f32>(drowned(color, in.world_pos), 1.0);
}
"#;

/// How closely a stalk is modelled.
#[derive(Clone, Copy)]
struct Detail {
    /// Metres between two blades, and the length of one.
    apart: f32,
    blade: f32,
    /// Strips across a blade and along it.
    across: u32,
    along: u32,
    /// Sides of the stalk.
    sides: u32,
}

const NEAR: Detail = Detail {
    apart: 0.27,
    blade: 0.74,
    across: 2,
    along: 7,
    sides: 5,
};
const FAR: Detail = Detail {
    apart: 0.42,
    blade: 1.05,
    across: 1,
    along: 4,
    sides: 3,
};

/// One blade from `foot`, leaving the stalk along `out` and curving over by the weight of itself
/// and the pull of the water along `drift`.
fn blade(
    mesh: &mut MeshData,
    foot: Vec3,
    out: Vec3,
    drift: Vec3,
    size: f32,
    seed: u32,
    how: Detail,
) {
    let roll = |k: u32| hash1(seed, 300 + k);
    let wide = size * (0.085 + 0.035 * roll(1));
    let cell = (roll(2) * 2.999).floor();
    let mut along = (out + Vec3::Y * (0.45 + 0.7 * roll(3))).normalize_or(Vec3::Y);
    let mut at = foot;
    let base = mesh.vertices.len() as u16;
    let piece = size / how.along as f32;
    let twist = (roll(4) - 0.5) * 1.6;
    for j in 0..=how.along {
        let v = j as f32 / how.along as f32;
        let flat = Quat::from_axis_angle(along, twist * v + (roll(5) - 0.5) * 1.2);
        let side = flat * along.cross(Vec3::Y).normalize_or(Vec3::X);
        let face = side.cross(along).normalize_or(Vec3::Y);
        for i in 0..=how.across {
            let u = i as f32 / how.across as f32;
            let x = u * 2.0 - 1.0;
            // The edges ruffle, out of step with each other.
            let ruffle = 0.022 * size * x * (v * 17.0 + x * 1.3 + roll(6) * 6.0).sin();
            let cup = 0.10 * wide * x * x;
            let p = at + side * (x * wide) + face * (ruffle + cup);
            let n = (face - side * (x * 0.35) + along * (0.5 * x * (v * 17.0 + x).cos() * 0.5))
                .normalize_or(face);
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                n.to_array(),
                [cell + u.clamp(0.001, 0.999), v],
            ));
        }
        at += along * piece;
        along = (along
            + (drift * 0.34 - Vec3::Y * (0.10 + 0.22 * v)) * (7.0 / how.along as f32) * 0.62)
            .normalize_or(along);
    }
    let stride = how.across as u16 + 1;
    for j in 0..how.along as u16 {
        for i in 0..how.across as u16 {
            let a = base + j * stride + i;
            mesh.indices
                .extend([a, a + 1, a + stride, a + 1, a + stride + 1, a + stride]);
        }
    }
}

/// One plant, whose stalk passes `foot` at the height of the tube.
fn plant(batch: &mut Batch, foot: Vec3, drift: Vec3, seed: u32, how: Detail) {
    let roll = |k: u32| hash1(seed, 100 + k);
    let (low, high) = (-REACH.0, REACH.1 * (0.35 + 0.65 * roll(1)));
    // Two or three stalks from one holdfast, wound loosely about each other.
    let stalks = if how.sides > 3 {
        2 + u32::from(roll(2) > 0.55)
    } else {
        1
    };
    for stalk in 0..stalks {
        let turn = roll(3 + stalk) * std::f32::consts::TAU;
        let path = |h: f32| {
            let a = h * 0.16 + turn;
            let wide = 0.10 + 0.16 * smooth(-12.0, 8.0, h) * stalks as f32 / 2.0;
            let lean = drift * (0.0035 * (h + 17.0).powi(2) - 0.9);
            foot + Vec3::new(a.cos() * wide, h, a.sin() * wide) + lean
        };
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let top = high - stalk as f32 * 1.7;
        let rings = ((top - low) / 0.9) as u32;
        for j in 0..=rings {
            let h = low + (top - low) * j as f32 / rings as f32;
            let (p, q) = (path(h), path(h + 0.1));
            let up = (q - p).normalize_or(Vec3::Y);
            let side = up.cross(Vec3::Z).normalize_or(Vec3::X);
            let thick = 0.011 * (1.0 - 0.45 * smooth(0.0, top, h));
            for k in 0..=how.sides {
                let a = k as f32 / how.sides as f32 * std::f32::consts::TAU;
                let n = side * a.cos() + side.cross(up) * a.sin();
                mesh.vertices.push(Vertex::new(
                    (p + n * thick).to_array(),
                    n.to_array(),
                    [-1.0, h],
                ));
            }
        }
        let stride = how.sides as u16 + 1;
        for j in 0..rings as u16 {
            for k in 0..how.sides as u16 {
                let a = j * stride + k;
                mesh.indices
                    .extend([a, a + stride, a + 1, a + 1, a + stride, a + stride + 1]);
            }
        }
        // Blades all the way up, taking turns round it; bare towards the foot, close at the top.
        let mut h = low + 5.0;
        let mut k = 0;
        while h < top {
            let own = seed.wrapping_mul(977) + stalk * 4001 + k;
            let a = k as f32 * 2.4 + 0.8 * hash1(own, 11);
            let out = (Vec3::new(a.cos(), 0.0, a.sin()) + drift * 0.55).normalize_or(drift);
            let size =
                how.blade * (0.65 + 0.6 * hash1(own, 12)) * (0.6 + 0.4 * smooth(-12.0, -2.0, h));
            blade(&mut mesh, path(h), out, drift, size, own, how);
            h += how.apart * (0.6 + 0.8 * hash1(own, 13)) * (1.6 - 0.6 * smooth(-10.0, -2.0, h));
            k += 1;
        }
        batch.append(&mesh, Mat4::IDENTITY);
    }
}

/// Plants the forest along the windows.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    line: &Gallery,
) -> BuildResult<()> {
    // The rest of the ride winds through the stand too.
    let in_the_way = |foot: Vec3| {
        (rail.points().iter()).any(|p| {
            let off = *p - foot;
            off.with_y(0.0).length() < 2.6 && (-REACH.0..REACH.1).contains(&off.y)
        })
    };
    let picture = ctx
        .assets
        .texture("links/first_kelp.webp", TexKind::Color)?;
    let picture = register(scene, &picture);
    let mut batch = Batch::new();
    let mut seed = 0;
    // Rows: metres from the tube, metres between plants, the share of them that stands, and how
    // closely they are modelled. The left has the whale's lane in it.
    let rows: [(f32, f32, f32, Detail); 12] = [
        (3.3, 3.2, 0.85, NEAR),
        (4.9, 2.7, 0.85, NEAR),
        (7.2, 2.6, 0.80, FAR),
        (10.2, 2.7, 0.80, FAR),
        (13.6, 3.0, 0.75, FAR),
        (17.5, 3.4, 0.70, FAR),
        (23.0, 4.4, 0.70, FAR),
        (-2.95, 9.5, 0.75, NEAR),
        (-10.8, 4.0, 0.60, FAR),
        (-13.5, 3.2, 0.75, FAR),
        (-17.0, 3.4, 0.75, FAR),
        (-22.5, 4.4, 0.70, FAR),
    ];
    for (across, apart, share, how) in rows {
        let mut s = -8.0 + 2.0 * hash1(seed, 1);
        while s < line.length + 26.0 {
            seed += 1;
            let roll = |k: u32| hash1(seed, k);
            let wide = across.abs() * 0.10 + 0.25;
            let mut x = across + (roll(2) - 0.5) * 2.0 * wide;
            if x < 0.0 && (LANE.0..LANE.1).contains(&-x) {
                x = if -across < LANE.0 { -LANE.0 } else { -LANE.1 };
            }
            let x = x.signum() * x.abs().max(NEAREST);
            let here = s + (roll(3) - 0.5) * apart;
            s += apart * (0.75 + 0.5 * roll(4));
            let foot = line.at(here, x, 0.0);
            if roll(5) > share || in_the_way(foot) {
                continue;
            }
            plant(&mut batch, foot, line.along.with_y(0.0), seed, how);
        }
    }
    let weed = sunken(line, true, &[KELP_WGSL])
        .with_texture(0, picture)
        .with_double_sided(true);
    for mesh in batch.finish() {
        put(scene, mesh, weed.clone(), "outside-kelp");
    }
    Ok(())
}
