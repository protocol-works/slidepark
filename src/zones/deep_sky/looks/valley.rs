//! What some of the stars overhead are: the lamps of the park. The whole valley hangs upside down over
//! the night, with its paths, its slides and a tram that still climbs. As long as nothing lights it, it
//! is a handful of faint stars in rather straight rows. With the first star she gets they come on, row by
//! row, and there are paths under them; and when she wakes her light runs over all of it. Its four buildings are left out: there are none anywhere in this place.
//!
//! The hill is the model on the table of the Miniature, a hundred and ten times as large.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::state::Sky;
use super::sky::MOON;
use super::sparks::{self, Spark};
use super::{hash, unseen};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::miniature::ground::{self, CINEMA, DEPOT, DOME, GLASS, on};
use crate::zones::miniature::park::{self, Track};

/// How many times as large as on the table, how high its valley hangs, and what is straight overhead.
pub const TIMES: f32 = 110.0;
const HIGH: f32 = 118.0;
const LEVEL: f32 = 0.80;
const OVER: Vec2 = Vec2::new(-0.30, 0.25);

/// How far along its middle is: over her, so that whoever looks at her from the lawn sees its paths too.
const MIDST: f32 = -OVER.y * TIMES;

/// The colour of the trees.
const LEAVES: [f32; 4] = [0.20, 0.34, 0.10, 0.0];

/// Seconds the tram takes to the dome, and how long it stands there.
const CLIMBS: f32 = 95.0;
const STANDS: f32 = 14.0;

/// Uniform 0 = (its colour, how much it shines by itself), 1 = (where the whale is, how much light she
/// gives), 2 = (the middle of the valley, `1.0` for leaves, how far it reaches), 3 = (the way to the moon, `1.0` where
/// the colour comes from the picture), 4 = (how far its lamps have come on).
const HILL_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let own = model.custom[0];
    let whale = model.custom[1];
    var n = normalize(in.world_normal);
    var albedo = own.rgb;
    var bend = vec3<f32>(0.0);
    if (model.custom[3].w > 0.5) {
        albedo *= textureSample(tex0, tex_sampler, in.uv).rgb;
        // The picture was made for a table: tussocks, scrub and the worn patches between them.
        let q = in.world_pos.xz;
        let scrub = noise2(q * 0.42) * 0.5 + noise2(q * 1.3 + 7.0) * 0.3 + noise2(q * 3.9 + 3.0) * 0.2;
        albedo *= 0.25 + 1.35 * scrub * scrub * 1.6;
        // Two swells across each other, or one sees the squares the noise is made of.
        let r = vec2<f32>(q.x * 0.80 - q.y * 0.60, q.x * 0.60 + q.y * 0.80);
        bend = vec3<f32>(noise2(r * 0.31 + 0.5) - noise2(r * 0.31 - 0.5), 0.0, noise2(q * 0.23 + 9.5) - noise2(q * 0.23 + 8.5));
    }
    if (model.custom[2].z > 0.5) {
        // Leaves: light and dark ones, and no round edge to a crown.
        let p = in.world_pos;
        let leaf = (noise2(p.xz * 5.3) * 0.5 + noise2(p.xz * 13.0 + p.y * 3.0) * 0.5) * 0.5 + (noise2(p.xy * 5.7 + 9.0) * 0.5 + noise2(p.zy * 12.0 + p.x * 3.0) * 0.5) * 0.5;
        let rim = abs(dot(n, normalize(scene.camera_pos.xyz - p)));
        if (rim < 0.16 + 0.75 * (leaf - 0.35)) { discard; }
        albedo *= 0.25 + 1.7 * leaf * leaf * 1.5;
        bend = vec3<f32>(noise2(p.yz * 7.1) - 0.5, noise2(p.xz * 6.7) - 0.5, noise2(p.xy * 7.3) - 0.5) * 2.2;
    }
    n = normalize(n + bend * 0.9);
    let to = whale.xyz - in.world_pos;
    let far = length(to);
    let lights = whale.w * (0.25 + 0.75 * max(dot(n, to / far), 0.0)) / (1.0 + pow(far / 125.0, 4.0));
    let moon = max(dot(n, normalize(model.custom[3].xyz)), 0.0) * 0.10 + 0.02;
    var c = albedo * (vec3<f32>(0.62, 0.66, 1.0) * lights * 0.62 + vec3<f32>(0.55, 0.65, 1.0) * moon * min(whale.w * 3.0, 1.0));
    c += vec3<f32>(1.0, 0.56, 0.22) * own.w;
    // It has no edge: the hill runs out into the night.
    let out = length((in.world_pos.xz - model.custom[2].xy) / vec2<f32>(1.0, 0.72)) / model.custom[2].w;
    let ragged = out + 0.10 * (noise2(in.world_pos.xz * 0.06) - 0.5);
    let there = smoothstep(1.0, 0.62, ragged);
    // What she does not light is not there, rather than black before the stars.
    var alpha = there * max(smoothstep(0.03, 0.26, lights), min(own.w * 0.9, 1.0));
    c += vec3<f32>(0.010, 0.013, 0.030);
    let far_on = model.custom[4].x;
    if (far_on > 0.0) {
        // Under every lamp that is on lies a round of its light.
        var pools = 0.0;
        for (var k = 0; k < MANY; k++) {
            let lamp = LAMPS[k];
            let off = in.world_pos - lamp.xyz;
            pools += exp(-dot(off, off) / 34.0) * smoothstep(0.0, 1.0, (far_on - lamp.w) * 14.0);
        }
        // On the ground, that is; of what stands in it there is hardly more than a hint.
        let share = select(0.28, 1.0, model.custom[3].w > 0.5);
        c += albedo * vec3<f32>(1.0, 0.60, 0.26) * pools * 1.6 * share;
        alpha = max(alpha, there * min(pools * 1.3, 0.92) * share);
    }
    if (alpha < 0.004) { discard; }
    return vec4<f32>(c, alpha);
}
"#;

/// The hill, its lamps and its tram.
pub struct Valley {
    hill: Vec<NodeId>,
    lamps: NodeId,
    tram: NodeId,
    track: Track,
    lit: f32,
    /// How far down their rows its lamps have come on.
    runs: f32,
    then: Option<f32>,
}

/// Seconds they take to that, and how bright they are before.
const RUNS: f32 = 6.0;
const FAINT: f32 = 0.07;

/// The paths, from house to house.
const PATHS: [(Vec2, Vec2); 4] = [
    (DOME, GLASS),
    (GLASS, CINEMA),
    (CINEMA, DEPOT),
    (DOME, CINEMA),
];

/// Trees, in clumps: round heads of leaves, none on the paths.
fn trees() -> MeshData {
    let mut crowns = Parts::new();
    for k in 0..150_u32 {
        let roll = |j: u32| hash(k, 950 + j);
        let clump = Vec2::new(hash(k / 7, 961) - 0.5, hash(k / 7, 962) - 0.5);
        let at = clump * Vec2::new(3.3, 2.3) + Vec2::new(roll(3) - 0.5, roll(4) - 0.5) * 0.24;
        let clear = PATHS.iter().all(|(a, b)| {
            let way = *b - *a;
            let t = ((at - *a).dot(way) / way.length_squared()).clamp(0.0, 1.0);
            at.distance(*a + way * t) > 0.07
        });
        if !clear {
            continue;
        }
        let r = 0.012 + 0.017 * roll(5);
        for (off, size) in [
            (Vec3::Y, 1.0),
            (Vec3::new(0.7, 0.7, 0.3), 0.7),
            (Vec3::new(-0.5, 0.6, -0.6), 0.75),
            (Vec3::new(0.1, 1.6, 0.4), 0.7),
            (Vec3::new(-0.8, 1.0, 0.5), 0.6),
        ] {
            let turn = Quat::from_rotation_y(roll(6) * 6.0);
            crowns.bead(r * size, on(at) + turn * off * r, turn);
        }
    }
    crowns.mesh()
}

/// Its lamps, and when each comes on, `0.0..1.0`: up the line of the tram, and then one path after the
/// other from house to house.
fn lamps(track: &Track) -> Vec<(Spark, f32)> {
    let mut rows: Vec<Vec<(Vec3, f32, f32)>> = Vec::new();
    let climbs = (0..18).map(|k| {
        let (at, way) = track.at(track.length() * (k as f32 + 0.5) / 18.0);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        (at + side * 0.05, 1.7, 0.75)
    });
    rows.push(climbs.collect());
    for (from, to) in PATHS {
        let along = (1..8).map(|k| {
            let k = k as f32 / 8.0;
            let bow = (to - from).perp() * 0.10 * (k * PI).sin();
            (on(from.lerp(to, k) + bow), 1.9, 0.9)
        });
        rows.push(along.collect());
    }
    let houses = [DOME, GLASS, CINEMA, DEPOT].map(|at| (on(at + Vec2::new(0.0, 0.34)), 2.8, 0.8));
    rows.push(houses.to_vec());
    let many = rows.len() as f32;
    (rows.iter().enumerate())
        .flat_map(|(row, all)| {
            (all.iter().enumerate()).map(move |(k, (at, size, warm))| {
                let spark = Spark {
                    at: over(*at + Vec3::Y * 0.03),
                    size: *size,
                    warm: *warm,
                };
                (spark, (row as f32 + k as f32 / all.len() as f32) / many)
            })
        })
        .collect()
}

/// From the table into the room: upside down.
fn over(p: Vec3) -> Vec3 {
    root().transform_point3(p)
}

fn root() -> Mat4 {
    let turn = Quat::from_rotation_z(PI);
    let at = turn * (Vec3::new(OVER.x, LEVEL, OVER.y) * -TIMES) + Vec3::Y * HIGH;
    Mat4::from_scale_rotation_translation(Vec3::splat(TIMES), turn, at)
}

impl Valley {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let picture = ctx.assets.texture("miniature/ground.jpg", TexKind::Color)?;
        let grass = register(scene, &picture);
        let track = Track::new();
        let (scale, rotation, position) = root().to_scale_rotation_translation();
        let place = Transform::from_translation(position)
            .with_rotation(rotation)
            .with_scale(scale);
        let lamps = lamps(&track);
        let list: String = (lamps.iter())
            .map(|(spark, turn)| {
                let at = spark.at;
                format!(
                    "vec4<f32>({:.2}, {:.2}, {:.2}, {turn:.4}), ",
                    at.x, at.y, at.z
                )
            })
            .collect();
        let many = lamps.len();
        let list = format!(
            "const MANY = {many};
var<private> LAMPS: array<vec4<f32>, {many}> = array<vec4<f32>, {many}>({list});
"
        );
        let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{list}{HILL_WGSL}"))
            .transparent()
            .with_double_sided(true);
        let mut hill = Vec::new();
        let mut add =
            |scene: &mut Scene, mesh: MeshData, colour: [f32; 4], map: Option<TextureId>| {
                let from = f32::from(u8::from(map.is_some()));
                let mut look = (look.clone())
                    .with_uniform(0, colour)
                    .with_uniform(
                        2,
                        [0.0, MIDST, f32::from(u8::from(colour == LEAVES)), 175.0],
                    )
                    .with_uniform(3, MOON.extend(from).to_array());
                if let Some(map) = map {
                    look = look.with_texture(0, map);
                }
                let mut mesh = unseen(Geometry::custom(mesh), look, "valley");
                mesh.transform = place;
                hill.push(scene.add(mesh));
            };
        add(scene, ground::mesh(), [0.85, 0.95, 0.85, 0.0], Some(grass));
        add(scene, trees(), LEAVES, None);
        // The line of the tram, and the three slides from one lamp-lit yard to the next.
        let mut line = Parts::new();
        let ways: Vec<(Vec3, Vec3)> = (0..=70)
            .map(|k| track.at(track.length() * k as f32 / 70.0))
            .collect();
        for side in [-0.011, 0.011] {
            let rail: Vec<Vec3> = (ways.iter())
                .map(|(at, way)| *at + way.cross(Vec3::Y).normalize_or(Vec3::X) * side)
                .collect();
            for pair in rail.windows(2) {
                line.rod(pair[0], pair[1], 0.0022, 5);
            }
        }
        for (at, _) in ways.iter().step_by(4) {
            line.rod(at.with_y(ground::height(at.x, at.z) - 0.01), *at, 0.004, 5);
        }
        add(scene, line.mesh(), [0.30, 0.22, 0.17, 0.0], None);
        for ((_, way), colour) in park::slides().into_iter().zip([
            [0.10, 0.42, 0.40, 0.02],
            [0.62, 0.20, 0.13, 0.02],
            [0.70, 0.46, 0.10, 0.02],
        ]) {
            let mut tube = Parts::new();
            tube.bent(&way, 0.027, 14);
            add(scene, tube.mesh(), colour, None);
        }

        let look = sparks::lit(1.0, 0.16, 0.35);
        let all: Vec<Spark> = lamps.iter().map(|(spark, _)| *spark).collect();
        let rows = Geometry::custom(sparks::in_turn(&all, |k| lamps[k].1));
        let lamps = scene.add(unseen(rows, look.clone(), "valley-lamps"));
        // Its windows, one behind the other.
        let car: Vec<Spark> = (-2..=2)
            .map(|k| Spark {
                at: Vec3::Z * (k as f32 * 1.9),
                size: 1.5,
                warm: 1.0,
            })
            .collect();
        let tram = scene.add(unseen(
            Geometry::custom(sparks::mesh(&car)),
            look,
            "valley-tram",
        ));
        Ok(Self {
            hill,
            lamps,
            tram,
            track,
            lit: 0.0,
            runs: 0.0,
            then: None,
        })
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let begins = self.then.is_none();
        let dt = (time - self.then.replace(time).unwrap_or(time)).clamp(0.0, 0.1);
        for node in self.hill.iter().chain([&self.lamps, &self.tram]) {
            scene.set_visible(*node, !sky.wet);
        }
        // Only its lamps until she wakes, and then all of it.
        let has = sky.alight().iter().filter(|lit| **lit).count() as f32 / 3.0;
        let whole = sky.show.galaxy();
        self.lit += (whole - self.lit) * (1.0 - (-dt * 0.45).exp());
        if has > 0.0 {
            self.runs = (self.runs + dt / RUNS).min(1.1);
        }
        if begins {
            (self.lit, self.runs) = (whole, if has > 0.0 { 1.1 } else { 0.0 });
        }
        if let Some(shader) = scene.shader_mut(self.lamps) {
            shader.uniforms[0][0] = 1.25 + 0.3 * has + 0.4 * self.lit;
            shader.uniforms[1] = [self.runs, FAINT, 1.0, 0.0];
        }
        let at = sky.berth().at;
        for node in &self.hill {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1] = at.extend(self.lit).to_array();
                shader.uniforms[4][0] = self.runs;
            }
        }
        let k = (time / (CLIMBS + STANDS)).fract() * (CLIMBS + STANDS) / CLIMBS;
        let along = self.track.length() * k.min(1.0);
        let (car, turn) = self.track.car(along, 0.09);
        if let Some(place) = scene.transform_mut(self.tram) {
            place.position = over(car + Vec3::Y * 0.02);
            place.rotation = Quat::from_rotation_z(PI) * turn;
        }
    }
}
