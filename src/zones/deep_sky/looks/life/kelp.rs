//! The kelp wood round the edge of it all.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::plan::{ISLANDS, LAWN};
use super::super::bed::sand;
use super::super::ground::HEDGES;
use super::super::water::sunken;
use super::super::{hash, unseen};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// Kelp. `uv.x` picks one of three blades of the picture and the place across it, or is under nought
/// for a stalk; `uv.y` runs from the foot of a blade to its tip.
const KELP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    var n = normalize((model.world * vec4<f32>(unpacked(v.normal_oct), 0.0)).xyz);
    var p = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    let high = clamp(v.pos.y / 30.0, 0.0, 1.2);
    // The swell takes the whole stand one way and then the other, its top after its foot.
    let late = p.x * 0.10 + p.z * 0.13 - v.pos.y * 0.10;
    let surge = sin(t * 0.42 + late) + 0.35 * sin(t * 0.79 + late * 1.9 + 1.0);
    p += vec3<f32>(1.5, 0.0, 0.8) * surge * high * high;
    if (v.uv.x >= 0.0) {
        let w = v.uv.y;
        let own = floor(v.uv.x) * 2.1 + p.y * 2.3 + p.x * 1.1;
        p += vec3<f32>(0.30, 0.0, 0.16) * (w * w * cos(t * 0.42 + late - 0.8));
        p += n * (0.09 * w * sin(t * 1.5 + own - w * 5.5));
        n = normalize(n + vec3<f32>(0.45 * w * cos(t * 1.5 + own - w * 5.5), 0.0, 0.2 * w));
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
    let sheen = water_colour(reflect(-to_eye, n)) * (0.06 + 0.5 * pow(1.0 - max(dot(n, to_eye), 0.0), 4.0)) * 0.8;
    let color = albedo * front * 0.85 + albedo * vec3<f32>(1.15, 1.05, 0.55) * behind * thin + sheen;
    return vec4<f32>(drowned(color, in.world_pos), 1.0);
}
"#;

/// How deep a stand of it goes down into the sand.
const ROOTS: f32 = 1.6;

/// A dozen stalks of kelp together, thirty metres tall, standing at the origin.
fn stand(blades: f32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for stalk in 0..12_u32 {
        grow(&mut mesh, &Stem::of_a_stand(stalk), ROOTS + 0.9, blades);
    }
    mesh
}

/// The holdfasts: what every stalk of the wood grips the sand with, right where it comes out.
fn holds() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (index, (x, z, turn, tall)) in STANDS.into_iter().enumerate() {
        let stands = Transform::from_translation(Vec3::new(x, sand(x, z), z))
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::new(1.0, tall, 1.0))
            .local_matrix();
        for stalk in 0..12_u32 {
            let stem = Stem::of_a_stand(stalk);
            let out = |y: f32| stands.transform_point3(stem.at(y));
            let near = out(ROOTS);
            let up = sand(near.x, near.z);
            let foot = out(ROOTS + (up - near.y) / tall).with_y(up);
            let own = hash(stalk + 12 * index as u32, 390);
            let base = mesh.vertices.len() as u16;
            const SIDES: u16 = 5;
            for (ring, (wide, high)) in [(0.24, -0.10), (0.09, 0.05), (0.03, 0.26)]
                .into_iter()
                .enumerate()
            {
                for side in 0..=SIDES {
                    let b = f32::from(side % SIDES) / f32::from(SIDES) * TAU + own * 6.0;
                    let n = Vec3::new(b.cos(), 0.6, b.sin()).normalize();
                    // Its fingers are not all of one length.
                    let lobe = 0.75 + 0.6 * hash(stalk * 7 + u32::from(side % SIDES), 391);
                    let wide = wide * if ring == 0 { lobe } else { 1.0 } * (0.8 + 0.5 * own);
                    let p = foot + Vec3::new(b.cos() * wide, high, b.sin() * wide);
                    let uv = [-1.0 + 0.1 * f32::from(side), ring as f32 * 0.4];
                    (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), uv));
                }
            }
            for ring in 0..2 {
                for side in 0..SIDES {
                    let a = base + ring * (SIDES + 1) + side;
                    let b = a + SIDES + 1;
                    mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
                }
            }
        }
    }
    mesh
}

/// Young kelp in the place of the clipped hedges on the lawn.
fn hedges() -> MeshData {
    let island = ISLANDS[LAWN];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut stalk = 40;
    for (from, to) in HEDGES {
        let many = ((to - from).to_radians() * island.radius * 5.0) as u32;
        for k in 0..many {
            let roll = |j: u32| hash(stalk, 380 + j);
            let a = (from + (to - from) * (k as f32 + roll(1)) / many as f32).to_radians();
            let r = island.radius - 0.85 + (roll(2) - 0.5) * 0.7;
            let foot = Vec3::new(a.cos() * r, -0.05, a.sin() * r);
            let stem = Stem::new(stalk, foot, 1.3 + 2.6 * roll(3) * roll(4), 0.42);
            grow(&mut mesh, &stem, 0.21, 1.0);
            stalk += 1;
        }
    }
    mesh
}

/// How one stalk stands: `tall` metres from its `foot`, everything on it `large` times as large as
/// in the wood.
struct Stem {
    stalk: u32,
    foot: Vec3,
    tall: f32,
    large: f32,
    lean: Vec3,
}

impl Stem {
    fn new(stalk: u32, foot: Vec3, tall: f32, large: f32) -> Self {
        let roll = |k: u32| hash(stalk, 300 + k);
        let lean = Vec3::new(roll(2) - 0.5, 0.0, roll(3) - 0.5) * 2.4 * large;
        Self {
            stalk,
            foot,
            tall,
            large,
            lean,
        }
    }

    /// One of the dozen of a stand. The sand is not level: every one of them comes up out of it.
    fn of_a_stand(stalk: u32) -> Self {
        let a = stalk as f32 * 2.399;
        let far = 4.6 * ((stalk as f32 + 0.5) / 12.0).sqrt();
        let foot = Vec3::new(a.cos() * far, -ROOTS, a.sin() * far);
        Self::new(stalk, foot, 17.0 + 13.0 * hash(stalk, 301) + ROOTS, 1.0)
    }

    /// Its middle, `y` metres up from its foot.
    fn at(&self, y: f32) -> Vec3 {
        let k = y / self.tall;
        let a = self.stalk as f32 * 2.399;
        self.foot
            + self.lean * k * k
            + Vec3::new((y * 0.7 + a).sin(), 0.0, (y * 0.6).cos()) * 0.10
            + Vec3::Y * y
    }
}

/// One stalk with its blades from `low` metres up, `many` times as many as in the wood.
fn grow(mesh: &mut MeshData, stem: &Stem, low: f32, many: f32) {
    let &Stem {
        stalk, tall, large, ..
    } = stem;
    let at = |y: f32| stem.at(y);
    let base = mesh.vertices.len() as u16;
    const RINGS: u16 = 11;
    for ring in 0..=RINGS {
        let k = f32::from(ring) / f32::from(RINGS);
        for side in 0..=3_u16 {
            let b = f32::from(side) / 3.0 * TAU;
            let n = Vec3::new(b.cos(), 0.0, b.sin());
            let p = at(k * tall) + n * (0.034 - 0.016 * k) * large.sqrt();
            let uv = [-1.0 + 0.1 * f32::from(side), k * 9.0];
            (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), uv));
        }
    }
    for ring in 0..RINGS {
        for side in 0..3 {
            let a = base + ring * 4 + side;
            mesh.indices.extend([a, a + 4, a + 1, a + 1, a + 4, a + 5]);
        }
    }
    // Blades all the way up, thickest near the top.
    let blades = (tall / (0.36 * large) * many) as u32;
    for blade in 0..blades {
        let seed = stalk * 131 + blade;
        let roll = |k: u32| hash(seed, 340 + k);
        let y = low + (tall - low) * (blade as f32 / blades as f32).powf(0.85);
        let size = (0.75 + 0.75 * roll(1)) * large;
        let wide = size * (0.085 + 0.04 * roll(2));
        let turn = blade as f32 * 2.2 + roll(3);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let mut along = (out + Vec3::Y * (0.5 + 0.8 * roll(4))).normalize();
        let mut p = at(y.min(tall));
        let cell = (roll(5) * 2.999).floor();
        let first = mesh.vertices.len() as u16;
        const ALONG: u16 = 3;
        for j in 0..=ALONG {
            let v = f32::from(j) / f32::from(ALONG);
            let side = Quat::from_axis_angle(along, (roll(6) - 0.5) * 2.0 * (0.4 + v))
                * along.cross(Vec3::Y).normalize_or(Vec3::X);
            let face = side.cross(along).normalize_or(Vec3::Y);
            for u in 0..=1_u16 {
                let x = f32::from(u) * 2.0 - 1.0;
                let q = p + side * (x * wide) + face * (0.03 * size * (v * 9.0 + x).sin());
                let n = (face - side * (x * 0.4)).normalize_or(face);
                let uv = [cell + 0.002 + 0.996 * f32::from(u), v];
                (mesh.vertices).push(Vertex::new(q.to_array(), n.to_array(), uv));
            }
            p += along * (size / f32::from(ALONG));
            along = (along - Vec3::Y * (0.10 + 0.30 * v)).normalize_or(along);
        }
        for j in 0..ALONG {
            let a = first + j * 2;
            mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
        }
    }
}

/// Where a stand of kelp grows, how it is turned and how tall it is: a wood round the edge, thinner
/// towards the middle, and none in the way down to the pedal boat, nor where the falling star comes down.
const STANDS: [(f32, f32, f32, f32); 22] = [
    (-21.0, -8.0, 0.4, 1.0),
    (-26.0, 6.0, 1.3, 1.1),
    (-20.0, 20.0, 2.6, 0.9),
    (-30.0, 24.0, 0.2, 1.2),
    (-34.0, -4.0, 3.4, 1.3),
    (-28.0, -22.0, 4.2, 1.1),
    (-13.0, -27.0, 5.0, 0.9),
    (6.0, -31.0, 0.9, 1.2),
    (17.0, -20.0, 2.0, 1.0),
    (27.0, -14.0, 3.9, 1.2),
    (24.0, 3.0, 1.6, 0.8),
    (36.0, 6.0, 5.6, 1.3),
    (38.0, 17.0, 0.6, 1.0),
    (33.0, 28.0, 2.9, 1.2),
    (14.0, 33.0, 4.7, 0.9),
    (3.0, 40.0, 1.1, 1.1),
    (-10.0, 34.0, 3.0, 1.0),
    (-24.0, 38.0, 2.2, 1.2),
    (-42.0, 14.0, 5.3, 1.3),
    (44.0, -12.0, 0.1, 1.3),
    (22.0, -38.0, 3.6, 1.3),
    (-20.0, -42.0, 1.9, 1.3),
];

/// Plants all of it.
pub fn add(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Vec<NodeId>> {
    let picture = ctx
        .assets
        .texture("links/first_kelp.webp", TexKind::Color)?;
    let kelp = sunken(true, &[KELP_WGSL])
        .with_texture(0, register(scene, &picture))
        .with_double_sided(true);
    // Far off in the haze half the blades do, a little wider.
    let wood = [0.66, 0.27].map(|blades| Geometry::custom(stand(blades)));
    let plant = |(x, z, turn, tall): (f32, f32, f32, f32)| {
        let far = Vec2::new(x, z).length() > 31.0;
        let mut mesh = unseen(wood[usize::from(far)].clone(), kelp.clone(), "kelp");
        mesh.transform = Transform::from_translation(Vec3::new(x, sand(x, z), z))
            .with_rotation(Quat::from_rotation_y(turn))
            .with_scale(Vec3::new(1.0, tall, 1.0));
        scene.add(mesh)
    };
    let mut nodes: Vec<NodeId> = STANDS.into_iter().map(plant).collect();
    nodes.push(scene.add(unseen(
        Geometry::custom(holds()),
        kelp.clone(),
        "kelp-holds",
    )));
    let mut low = unseen(Geometry::custom(hedges()), kelp, "kelp-hedge");
    low.transform = Transform::from_translation(ISLANDS[LAWN].at);
    nodes.push(scene.add(low));
    Ok(nodes)
}
