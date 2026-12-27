//! The ride to the Deep Sky, the star tube. Out of Terminus the roof stops, and the trough runs on by
//! itself through the night, in a lattice of iron hoops with a lamp at every joint and lit glass from
//! lamp to lamp: a constellation one can slide through. Then it dips into the great cloud, and under
//! the cloud is the sea. It comes up again, runs along over the top of the cloud, and what were fish
//! beside it down there leap out and fly on as shooting stars; and then it goes under for good, with
//! the shoal wound round it as far as the mouth of the tube.
//!
//! `down/lattice.rs` builds the lattice, `down/escort.rs` the shoal that goes with the rider.

mod escort;
mod lattice;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::smooth;
use super::super::rail::Rail;
use super::kit::{RIDER, along, quiet_rings, round};
use super::strike::{IN_A_ROW, Strikes, glow};
use crate::interact::kit::{Parts, find_all};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::life::shoals::{BLUE, SILVER, School, Shoal};
use crate::zones::deep_sky::looks::sky::VEIL_WGSL;
use crate::zones::deep_sky::looks::water::sunken;
use crate::zones::deep_sky::looks::{ground, puffs, sky, unseen, water};
use crate::zones::deep_sky::plan::Puff;
use crate::zones::guests::Act;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use escort::Escort;
use lattice::{LIFT, lattice, rod_at};

/// Where the trough has no roof, as fractions of the ride, and where the glass is in reach.
pub const OPEN: (f32, f32) = (0.099, 0.903);
pub const REACH: (f32, f32) = (0.102, 0.885);
/// Where the eye goes into the sea, comes up again and goes in for good, about, for whoever has not got the rail
/// ([`Dives`]).
pub const DIVES: [f32; 3] = [0.365, 0.520, 0.605];
/// The highest point of the stretch over the cloud, as a fraction of the ride, and how far the cloud is
/// under it, metres.
const CREST: f32 = 0.549;
const CLEAR: f32 = 1.1;
/// How far the eye is over the middle of the ride.
const EYE: f32 = 0.3;
/// How far one sees under the cloud.
const MURK: f32 = 36.0;

/// The light that the swell gathers, running over the trough. `uv` = metres along it and across.
const THREADS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = -normalize(in.world_normal);
    let q = (in.world_pos.xz - SUN.xz / SUN.y * in.world_pos.y) / 1.15;
    let threads = net(q, scene.time.x * 0.7);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let c = vec3<f32>(0.34, 0.80, 0.72) * pow(threads, 2.0) * clamp(dot(n, SUN) * 0.8 + 0.2, 0.0, 1.0);
    return vec4<f32>(c * 0.62 * exp(-far * 0.05) * in.uv.y * (1.0 - veil(far)), 1.0);
}
"#;

/// The sea in the mouth of a tube: green walls with the light of the swell on them, that thin out
/// further in. `uv` = metres in, how much of it there is.
const LINING_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = -normalize(in.world_normal);
    let p = in.world_pos;
    let threads = net(vec2<f32>(p.x + p.y * 0.7, p.z - p.y * 0.6) / 0.75, scene.time.x * 0.8);
    let within = exp(-in.uv.x * 0.16);
    // Threads that go past at arm's length would flash: close by they are wide and faint.
    let beside = smoothstep(4.5, 1.8, distance(scene.camera_pos.xyz, p));
    let light = mix(pow(threads, 2.0) * 0.8, 0.06 + 0.20 * threads, beside);
    let c = vec3<f32>(0.020, 0.150, 0.150) * (0.5 + 0.6 * within) + vec3<f32>(0.30, 0.80, 0.66) * light * within;
    return vec4<f32>(drowned(c, p), 0.47 * in.uv.y);
}
"#;

/// The outside of the last tube: the water swallows it long before it ends, as one would see from the trough that it
/// leads nowhere. Uniform 0 = (how high the top of the sea is), 1 = its paint.
const PIPE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let away = p - scene.camera_pos.xyz;
    let far = length(away);
    let n = normalize(in.world_normal);
    let coat = model.custom[1].rgb * (0.75 + 0.35 * noise2(vec2<f32>(p.y * 2.3, p.x * 0.7 + p.z * 0.9)));
    if (scene.camera_pos.y > model.custom[0].x) {
        return vec4<f32>(veiled(coat * (0.05 + 0.10 * max(n.y, 0.0)), far), 1.0);
    }
    let keep = exp(-vec3<f32>(0.145, 0.052, 0.041) * max(far - 0.8, 0.0)) * smoothstep(26.0, 11.0, far);
    let c = mix(water_colour(away / max(far, 0.01)), coat * daylight(p, n), keep);
    return vec4<f32>(veiled(c, far), 1.0);
}
"#;

/// Who floats beside the first bend, in a swimming ring, and waves for nothing with their feet.
const FLOATER: [Outfit; 1] = [Outfit::new(
    Top::Shirt {
        cloth: 0xf2ece0,
        trim: Some(0xe8543a),
    },
    Bottom::Shorts(0xe8543a),
)
.bands(0xe8543a)
.ring(0xe8543a)];

/// The inside of the trough from `from` to `to`, a hair above it, for the light that runs over it.
fn threads(rail: &Rail, from: f32, to: f32) -> MeshData {
    const ACROSS: u32 = 14;
    let mut parts = Parts::new();
    // In lengths, each short enough for its share of the patches.
    let pieces = ((to - from) / 12.0).ceil();
    for piece in 0..pieces as u32 {
        parts.sheet(ACROSS, 20, |u, v| {
            let s = from + (to - from) * (piece as f32 + v) / pieces;
            let (_, right, up) = rail.frame(s);
            let a = (u * 2.0 - 1.0) * 1.5;
            let at = rail.position(s) + (right * a.sin() - up * a.cos()) * 0.838;
            (at, [s, smooth(from, from + 5.0, s)])
        });
    }
    parts.mesh()
}

/// Where the ride goes into the sea and comes out of it, all in metres along it.
#[derive(Clone, Copy, Debug)]
pub struct Dives {
    /// How high the top of the sea is.
    pub surface: f32,
    /// Where the eye goes under, comes up again and goes under for good.
    pub under: f32,
    pub up: f32,
    pub down: f32,
    /// Where the roof begins again.
    pub mouth: f32,
}

impl Dives {
    fn new(rail: &Rail) -> Self {
        let length = rail.length();
        let crest = CREST * length;
        let surface = rail.position(crest).y - CLEAR;
        let wet = |s: f32| rail.position(s).y + EYE < surface;
        // From the crest back to where it came up, on back to where it first went under, and forward.
        let first = |from: f32, way: f32, wanted: bool| {
            (0..400)
                .map(|k| from + way * 0.1 * k as f32)
                .find(|s| wet(*s) == wanted)
                .unwrap_or(from)
        };
        let up = first(crest, -1.0, true);
        Self {
            surface,
            under: first(up - 0.2, -1.0, false),
            up,
            down: first(crest, 1.0, true),
            mouth: OPEN.1 * length,
        }
    }

    /// How far a rider at `s` is from the nearest place where the eye crosses the top of the sea:
    /// metres, more than nothing in the sea.
    fn deep(&self, s: f32) -> f32 {
        if s < 0.5 * (self.up + self.under) {
            s - self.under
        } else if s < 0.5 * (self.up + self.down) {
            self.up - s
        } else {
            s - self.down
        }
    }
}

/// The vapour at the three places where the trough goes through the top of the cloud.
struct Vapour {
    puffs: Vec<NodeId>,
}

impl Vapour {
    fn new(scene: &mut Scene, rail: &Rail, dives: &Dives) -> Self {
        let shape = puffs::round();
        let mut index = 60;
        let mut at = |cross: f32, all: &[(f32, f32, f32, f32)]| -> Vec<NodeId> {
            (all.iter())
                .map(|&(off, aside, high, radius)| {
                    index += 1;
                    let (at, right, up) = round(rail, cross + off, 0.0);
                    let puff = Puff {
                        at: at.with_y(dives.surface) + right * aside + up * high,
                        radius,
                    };
                    let mut look = puffs::vapour(&puff, index);
                    look.uniforms[2][3] = 0.55;
                    // One goes through up to four at once, each as large as the picture.
                    look.uniforms[14][0] = 18.0;
                    let mut cloud = unseen(shape.clone(), look, "wisp");
                    cloud.transform =
                        Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
                    scene.add(cloud)
                })
                .collect()
        };
        Self {
            puffs: [
                at(
                    dives.under,
                    &[
                        (-4.6, 3.6, 0.9, 3.2),
                        (-1.0, -1.6, 1.9, 4.0),
                        (1.8, 1.4, 1.7, 4.2),
                        (5.0, -2.4, 0.9, 3.8),
                    ],
                ),
                at(
                    dives.up,
                    &[
                        (-3.6, -1.6, 1.0, 3.8),
                        (-0.4, 1.4, 1.7, 4.0),
                        (3.4, -3.8, 1.0, 3.2),
                    ],
                ),
                at(
                    dives.down,
                    &[
                        (-4.2, -3.8, 0.8, 3.2),
                        (-0.8, 1.5, 1.8, 4.0),
                        (2.2, -1.4, 1.7, 4.4),
                        (5.4, 2.4, 0.9, 3.8),
                    ],
                ),
            ]
            .concat(),
        }
    }

    /// The rider is `deep` from the top of the sea, and sees it by `lamp`. In it the vapour of the scene
    /// is as thick, and hides everything alike; what these are would only cut off what stands in them.
    fn show(&self, scene: &mut Scene, deep: f32, lamp: Vec3, time: f32) {
        // Green before one is quite through.
        let green = smooth(-2.6, 0.8, deep);
        let tint = Vec3::ONE.lerp(Vec3::new(0.16, 1.05, 0.90), green);
        let gone = smooth(-4.5, -1.2, deep);
        for node in &self.puffs {
            scene.set_visible(*node, gone < 0.99);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[1][3] = time;
                shader.uniforms[3] = lamp.extend(0.10).to_array();
                shader.uniforms[4] = tint.extend(gone).to_array();
            }
        }
    }
}

/// The first metres of the closed tube at the end, with the sea still in them.
fn lining(scene: &mut Scene, rail: &Rail, mouth: f32) -> NodeId {
    const LONG: f32 = 12.0;
    let mut parts = Parts::new();
    for piece in 0..2 {
        parts.sheet(36, 14, |u, v| {
            let along = LONG * (piece as f32 + v) / 2.0;
            let s = mouth + 0.02 + along;
            let (_, right, up) = rail.frame(s);
            let a = (u * 2.0 - 1.0) * PI;
            let at = rail.position(s) + (right * a.sin() - up * a.cos()) * 0.832;
            (at, [along, smooth(LONG, 0.42 * LONG, along)])
        });
    }
    let look = sunken(false, &[LINING_WGSL])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(parts.mesh()), look, "sea-lining"))
}

/// The outside of the last tube, from its first ring to its end. The hidden bends know it by its name, and take its
/// look (`links/join.rs`).
fn pipe(scene: &mut Scene, rail: &Rail, dives: &Dives) {
    const WIDE: f32 = 0.96;
    let from = dives.mouth + 0.6;
    let long = (rail.length() - from).max(0.1);
    let mut parts = Parts::new();
    parts.sheet(36, 24, |u, v| {
        // The first row closes the front of it round the tube.
        let (wide, v) = if v == 0.0 {
            (0.86, 0.0)
        } else {
            (WIDE, (v * 24.0 - 1.0) / 23.0)
        };
        let s = from + long * v;
        let (_, right, up) = rail.frame(s);
        let a = (1.0 - u * 2.0) * PI;
        let at = rail.position(s) + (right * a.sin() - up * a.cos()) * wide;
        (at, [s, u])
    });
    let look = sunken(false, &[PIPE_WGSL])
        .with_uniform(0, [dives.surface, 0.0, 0.0, 0.0])
        .with_uniform_color_hex(1, 0x8f92b8, 1.0)
        // The lid over the far end is seen from its back.
        .with_double_sided(true);
    scene.add(unseen(Geometry::custom(parts.mesh()), look, "sea-casing"));
}

/// Shoals in circles about a point, further off: how deep they lie under it, how wide they swim.
fn far_shoals(scene: &mut Scene, school: &School, middle: Vec3) -> Vec<NodeId> {
    [(0.0, 20.0, SILVER), (-4.5, 9.0, BLUE)]
        .into_iter()
        .enumerate()
        .map(|(k, (high, wide, colours))| {
            let k = k as f32;
            let shoal = Shoal {
                round: [
                    (middle + Vec3::Y * high).extend(wide).to_array(),
                    [2.6 + 0.6 * k, 2.4, 2.4, 3.6],
                    [1.6, 0.42, 1.0 + k, 2.4],
                ],
                colours,
            };
            school.fish(scene, &shoal)
        })
        .collect()
}

/// The rings of the trough and the water in it are lit by shaders that know of no vapour: seen through it they
/// stood in the air alone, and the wet edges of the stream as black teeth.
///
/// In the last tube, from `mouth` on, the strips over its seams keep to the wall as well: [`quiet_rings`] makes the
/// fittings paler so that none is a blink as it goes past, but these run along with the rider and never do.
pub(super) fn veil_the_rings(scene: &mut Scene, mouth: f32) {
    const LIT: &str = "    let color = albedo * lit";
    let strips = format!(
        "    if (part == 0.0 && around > -0.01 && around < 0.09 && in.uv.x > {mouth:.2}) {{ albedo *= 1.0 - 0.36 * beside; }}\n{LIT}"
    );
    let rings = find_all(scene, |name| {
        matches!(
            name,
            "tube-ribs" | "tube-trim" | "tube-heads" | "tube-couplings" | "tube-water"
        )
    });
    for node in rings {
        if let Some(shader) = scene.shader_mut(node) {
            const FAR: &str = "distance(scene.camera_pos.xyz, in.world_pos)";
            let veiled = (shader.wgsl)
                .replace(
                    "return vec4<f32>(color, 1.0);",
                    &format!("return vec4<f32>(veiled(color, {FAR}), 1.0);"),
                )
                .replace(
                    "return vec4<f32>(out_color, ",
                    &format!("return vec4<f32>(veiled(out_color, {FAR}), "),
                )
                .replace(LIT, &strips);
            shader.wgsl = format!("{VEIL_WGSL}{veiled}").into();
        }
    }
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let (from, to) = (OPEN.0 * length + 0.6, OPEN.1 * length - 0.6);
    quiet_rings(scene, (from, to + 9.0), from);
    let dives = Dives::new(rail);
    veil_the_rings(scene, dives.mouth);
    let lit = lattice(scene, ctx, rail, (from, to))?;

    // The night over the cloud, and the sea under it. The cloud lies a little lower than the sea
    // begins.
    let crest = rail.position(0.5 * (dives.up + dives.down));
    // The cloud keeps clear of the trough as far as one sees by the light of the air.
    let clear = |from: f32, to: f32| -> Vec<Vec3> {
        let many = ((to - from) / 2.2).ceil() as usize;
        (0..=many)
            .map(|k| rail.position(from + (to - from) * k as f32 / many as f32))
            .collect()
    };
    let ways = [
        clear(dives.under - 15.0, dives.under + 7.0),
        clear(dives.up - 7.0, dives.down + 7.0),
    ];
    let middle = crest.with_y(dives.surface + 0.7);
    let mut heavens = sky::Heavens::under(scene, ctx, middle, &[], &ways)?.murky(scene, MURK);
    // The park one is on the way to.
    let way: Vec<Vec3> = (0..=60)
        .map(|k| rail.position(length * k as f32 / 60.0))
        .collect();
    let park = ground::from_afar(scene, ctx, middle, &way)?;
    // The last long bend is a round: its middle, to the left of the ride.
    let bend = 0.5 * (dives.down + 12.0 + dives.mouth - 7.0);
    let (on, right, _) = round(rail, bend, 0.0);
    let under = on - right * 13.0;
    let mut sea = water::add(
        scene,
        under.with_y(rail.position(length).y - 14.0),
        dives.surface,
    );
    let look = sunken(false, &[THREADS_WGSL])
        .additive()
        .with_depth_write(false)
        .with_double_sided(true);
    for (from, to) in [
        (dives.under + 1.0, dives.up - 1.0),
        (dives.down + 1.0, dives.mouth),
    ] {
        let light = Geometry::custom(threads(rail, from, to));
        sea.push(scene.add(unseen(light, look.clone(), "sea-threads")));
    }
    sea.push(lining(scene, rail, dives.mouth));
    pipe(scene, rail, &dives);
    let vapour = Vapour::new(scene, rail, &dives);

    let school = School::new();
    let escort = Escort::new(scene, rail, &school, dives);
    let fish = far_shoals(scene, &school, under);
    let over = rail.position(0.24 * length);
    let stars = [15.0, 34.0].map(|wide| {
        let shoal = Shoal {
            round: [
                (over + Vec3::Y * wide * 0.2).extend(wide).to_array(),
                [5.5 + 0.1 * wide, 2.8, 0.2 * wide, 3.0 + 0.2 * wide],
                [3.0, 0.3, 4.0 + 0.1 * wide, 3.2],
            ],
            colours: SILVER,
        };
        school.streaks(scene, &shoal)
    });

    // Somebody in a swimming ring, right ahead where the first bend turns away.
    let bend = rail.position(16.0) + rail.tangent(16.0) * 13.0 + Vec3::new(0.0, 0.1, 1.9);
    let who = Holiday::new(scene, &FLOATER);
    let mut floater = Casual::on_foot(bend, FRAC_PI_2);
    floater.act(Act::ClapHigh);

    // The lamps nearest to the rider light the trough and the iron a little.
    let near = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffc48a, 2.6, 6.5));
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let mut strikes = Strikes::new(aboard.clone());
    let rail = rail.clone();
    let (mut s, mut then) = (0.0, 0.0);
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - then).clamp(0.0, 0.1);
        then = time;
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        // The eye is a little over the ride; the cloud closes over it.
        let wet = at.y + EYE < dives.surface;
        let deep = {
            let deep = dives.deep(s);
            if wet { deep.max(0.01) } else { deep.min(0.0) }
        };
        heavens.light(scene, wet);
        // In the top of the cloud one sees a few metres, and more and more as one leaves it.
        let thick = if wet {
            smooth(6.5, 1.5, deep)
        } else {
            smooth(-7.5, -1.5, deep)
        };
        heavens.close(scene, wet, thick);
        // Below it, it closes behind the rider at once, or they would still be in it.
        let dents = if wet { 0.0 } else { smooth(-6.0, -1.0, deep) };
        heavens.dent(scene, at, 0.7 * dents);
        for node in &sea {
            scene.set_visible(*node, wet);
        }
        for node in &fish {
            scene.set_visible(*node, wet);
        }
        for node in stars.iter().chain(&park) {
            scene.set_visible(*node, !wet);
        }
        let there = (from..to).contains(&(s + 2.4));
        let (lamp, ..) = round(&rail, (s + 2.4).min(rail.length()), LIFT + 0.9);
        if let Some(light) = scene.point_lights_mut().get_mut(near) {
            let much = if there { 2.6 } else { 0.0 };
            *light = PointLight::new(lamp, 0xffc48a, much, 6.5);
        }
        heavens.lamp(scene, lamp, Vec3::new(1.0, 0.70, 0.46), (0.07, 0.10));
        vapour.show(scene, deep, lamp, time);

        // What rings; and after three in a row a length of the lattice lights up all the way round,
        // and runs on ahead. Before the first, three rods beckon one after the other.
        strikes.step(time, |pull| rod_at(&rail, from, s, pull));
        let answered = strikes.answered();
        let answer = std::array::from_fn(|k| {
            let Some(age) = answered else {
                let shows = strikes.beckon(time, k as u32) * smooth(1.0, 4.0, s - from);
                let ahead = s + 2.0 + 2.2 * k as f32;
                return rod_at(&rail, from, ahead, k as u32).extend(0.9 * shows);
            };
            let much = 2.6 * smooth(0.0, 0.6, age) * smooth(5.6, 3.8, age);
            let ahead =
                (s + 1.0 + 4.6 * age + 5.0 * k as f32 / (IN_A_ROW - 1) as f32 * 2.0).min(to);
            round(&rail, ahead, LIFT).0.extend(much)
        });
        let glows = strikes.glows(answer);
        let wide = if answered.is_some() { 0.10 } else { 0.55 };
        // It stays brighter for the rest of the ride, the shoal too.
        let kept = answered.map_or(0.0, |age| smooth(0.5, 5.0, age));
        escort.show(scene, s, at, wet, 1.0 + 0.45 * kept);
        let sea = f32::from(u8::from(wet));
        // A swell of light goes through the glass, one colour after the other, no faster than a breath.
        for (k, nodes) in lit.glass.iter().enumerate() {
            let swell = 0.26 * (time * 0.9 + k as f32 * TAU / 3.0).sin() + 0.8 * kept;
            for node in nodes {
                if let Some(shader) = scene.shader_mut(*node) {
                    shader.uniforms[1] = [swell, sea, 0.0, 0.0];
                }
                glow(scene, *node, &glows, (0.55, wide));
            }
        }
        if let Some(shader) = scene.shader_mut(lit.halos) {
            // In the sea a hot core and a tight glow.
            shader.uniforms[0][0] = 0.5 + 0.2 * kept;
            shader.uniforms[0][3] = 1.0 - 0.44 * sea;
        }
        for node in lit.lamps.iter().chain([&lit.warm]) {
            if let Some(shader) = scene.shader_mut(*node) {
                let much = 0.10 * (time * 0.7).sin() + 0.7 * sea + 0.3 * kept;
                shader.uniforms[1] = [much, sea, 0.0, 0.0];
            }
            glow(scene, *node, &glows, (0.9, wide));
        }

        // Up and down on nothing at all.
        floater.slide(bend + Vec3::Y * 0.22 * (time * 0.8).sin());
        floater.watch(Some(at));
        floater.step(dt, time * 0.5);
        who.draw(scene, |_| (!wet).then_some(floater));
    })))
}
