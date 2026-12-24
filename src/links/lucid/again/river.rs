//! The river: one surface of real water from the tube to the rose, and what it runs in: a bed between
//! banks on the hill, a gutter on arches or in the air.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{Stops, UNDER, Way};
use super::rose::HUES;
use super::sheen::WEB_WGSL;
use crate::links::meshkit::{Batch, add_batch, smooth};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// Metres between two sections of the water, and of what it runs in.
const SECTION: f32 = 2.0;
/// Metres after which the pictures on it begin again: ten tiles of the moss, eight of the marble, and four panes.
const WRAPS: f32 = 32.0;
/// How far the water goes under its banks.
const TUCKED: f32 = 0.35;
/// Metres between two piers of the arches.
const PIERS: f32 = 13.0;

/// How the water looks. It has no colour of its own to speak of: what is gold in it is the sky.
fn surface(flow: f32) -> WaterSurface {
    WaterSurface::stream(Vec2::new(0.0, flow))
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(-0.25, 1.0), 3.4, 0.5).with_strength(0.55),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(0.6, 1.0), 1.3, 0.35).with_strength(0.42),
        )
        .with_colors_hex(0xe2c6d6, 0x43306e)
        .with_clarity(1.5)
        .with_reflectivity(0.36)
        .with_shoreline_foam(0.35)
        .with_roughness(0.12)
        .with_distortion(0.5)
        .with_shore_softness(0.12)
}

/// The course of the water from the mouth of the tube to the rose.
fn course(way: &Way) -> WaterCourse {
    let (from, to) = (way.stops.mouth - 0.3, way.stops.rose + 0.2);
    let count = ((to - from) / SECTION).ceil() as usize;
    WaterCourse::new((0..=count).map(|k| {
        let s = from + (to - from) * k as f32 / count as f32;
        let (middle, _, right) = way.water(s);
        WaterSection {
            middle,
            right: right * (way.half(s) + TUCKED),
            along: s,
        }
    }))
}

/// The trough of leaded glass: long panes that sweep along with the river, and the light of the rose in
/// them. `uv` is metres to the right of the middle, and metres along it. Uniforms 2 to 7 = the glass.
const TROUGH_WGSL: &str = r#"
fn hue(r: f32) -> vec3<f32> {
    let k = clamp(r, 0.0, 0.999) * 5.0;
    let i = u32(k);
    return mix(model.custom[2u + i].rgb, model.custom[3u + i].rgb, smoothstep(0.0, 1.0, fract(k)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let y = in.uv.y / 32.0;
    // Eight lanes that sway from side to side, each with a lead across it every eight metres.
    let x = in.uv.x * 0.62 + 0.42 * sin(y * 12.566371) + 0.16 * sin(y * 25.132741 + 1.0);
    let lane = floor(x);
    let long = y * 4.0 + 0.5 * (lane - 2.0 * floor(lane * 0.5));
    let pane = fract(floor(long) * 0.25) * 4.0;
    let ex = max(fwidth(in.uv.x) * 0.62, 0.001);
    let ey = max(fwidth(in.uv.y) / 8.0, 0.0005);
    let side = 0.5 - abs(fract(x) - 0.5);
    let over = 0.5 - abs(fract(long) - 0.5);
    let lead = mix(1.0, smoothstep(0.012, 0.012 + ex, side), smoothstep(0.5, 0.12, ex))
        * mix(1.0, smoothstep(0.003, 0.003 + ey, over), smoothstep(0.12, 0.03, ey));
    let own = hash21(vec2<f32>(lane * 3.0 + 1.0, pane + 2.0));
    // Under the water one pane is hardly another colour than the next.
    let pot = mix(hue(0.62), hue(0.20 + 0.60 * own), 0.55);
    let hot = 0.80 + 0.35 * smoothstep(0.0, 0.42, side);
    // The light comes through it from ahead.
    let through = 0.55 + 0.85 * pow(max(dot(-view, normalize(vec3<f32>(0.0, 0.12, 1.0))), 0.0), 2.0);
    let net = web(in.world_pos.xz * 0.55, 0.0);
    let glass = pot * hot * through * (0.30 + 0.38 * net);
    var color = mix(vec3<f32>(0.46, 0.27, 0.085) * through, glass, lead);
    // Where it stands up out of the water before the rose it is full of light.
    let wall = smoothstep(0.35, 0.85, 1.0 - abs(normalize(in.world_normal).y)) * smoothstep(5.9, 6.2, abs(in.uv.x));
    let gold = mix(vec3<f32>(0.30, 0.16, 0.05), hue(0.08 + 0.55 * own) * hot * 1.25, lead);
    color = mix(color, gold, wall);
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let fog = clamp((far - scene.fog_params.x) / max(scene.fog_params.y, 0.001), 0.0, 1.0);
    return vec4<f32>(mix(color, scene.fog_color.rgb, fog * 0.8), 1.0);
}
"#;

fn trough() -> ShaderMaterial {
    (HUES.into_iter().enumerate()).fold(
        ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WEB_WGSL}{TROUGH_WGSL}"))
            .with_double_sided(true),
        |look, (k, hex)| look.with_uniform_color_hex(2 + k, hex, 1.0),
    )
}

/// What the river runs in, right across from the outside of one bank to that of the other: metres from
/// the edge of the water (`true`) or shares of half its width, and metres over the water. First on the
/// hill, then in the air, where it is a trough of glass with thin edges; and last how much further it
/// goes, and higher, where it is half a pipe.
const ACROSS: [(bool, [f32; 2], [f32; 2], [f32; 2]); 7] = [
    (false, [0.0, -1.95], [0.0, -0.95], [0.0, 0.0]),
    (false, [0.66, -1.35], [0.70, -0.72], [0.0, 0.0]),
    (true, [0.0, 0.0], [0.0, 0.02], [0.0, 0.0]),
    (true, [0.22, 0.11], [0.03, 0.04], [0.55, 0.60]),
    (true, [0.75, 0.28], [0.07, 0.08], [1.05, 1.75]),
    (true, [3.6, 0.38], [0.12, 0.05], [1.30, 3.10]),
    (true, [9.5, -3.20], [0.10, -1.20], [1.60, 0.10]),
];

/// How far it is half a pipe at `s`: its sides rise as one comes to the rose, and go down into the still
/// water behind it.
fn pipe(stops: &Stops, s: f32) -> f32 {
    smooth(stops.rose - 88.0, stops.rose - 50.0, s) * smooth(stops.rose - 4.0, stops.rose - 24.0, s)
}

/// Where along the river it is of glass: high over the hill at first, and in the last climb.
fn glazed(stops: &Stops, s: f32) -> bool {
    s < stops.nave.0 - 36.0 || s > stops.lift + 28.0
}

/// What a part of what it runs in is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Of {
    Glass,
    /// Pale marble under the water, up to its edge.
    Marble,
    /// The first hand of the banks, which the water washes.
    Wet,
    /// Dry stone, warm from the sun.
    Stone,
    /// The banks.
    Moss,
}

impl Of {
    /// What the strip from point `i` of [`ACROSS`] to the next one is of, on the hill.
    fn strip(i: usize) -> Self {
        match i {
            0 | 1 => Self::Marble,
            2 => Self::Wet,
            3 => Self::Stone,
            _ => Self::Moss,
        }
    }
}

/// The meshes of all of it that is of `what`.
fn bed(way: &Way, what: Of) -> Vec<MeshData> {
    let stops = &way.stops;
    let row = |s: f32| -> Vec<(Vec3, f32)> {
        let (at, _, right) = way.water(s);
        let (half, hill, pipe) = (way.half(s), way.grounded(s), pipe(stops, s));
        let side = |sign: f32| {
            ACROSS.iter().map(
                move |&(edge, [on, over], [on_air, over_air], [on_pipe, over_pipe])| {
                    let aside = if edge {
                        half + on * hill + (on_air + on_pipe * pipe) * (1.0 - hill)
                    } else {
                        half * on
                    };
                    let over = over * hill + (over_air + over_pipe * pipe) * (1.0 - hill);
                    (at + right * (sign * aside) + Vec3::Y * over, sign * aside)
                },
            )
        };
        let left: Vec<_> = side(-1.0).skip(1).collect();
        left.into_iter().rev().chain(side(1.0)).collect()
    };
    let mut meshes = Vec::new();
    let from = stops.mouth - 0.6;
    let rows = ((stops.rose - from) / SECTION).ceil() as usize;
    let wide = 2 * ACROSS.len() - 1;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..rows {
        let (a, b) = (
            from + (stops.rose - from) * k as f32 / rows as f32,
            from + (stops.rose - from) * (k + 1) as f32 / rows as f32,
        );
        let airy = glazed(stops, 0.5 * (a + b));
        if airy != (what == Of::Glass) {
            continue;
        }
        let (near, far) = (row(a), row(b));
        // Texture coordinates have eleven bits, and nothing is left of a hand's breadth after half a mile.
        // So they begin again every so often: after so many metres that the pictures repeat.
        let start = (a / WRAPS).floor() * WRAPS;
        if mesh.vertices.len() + 4 * wide > 60_000 {
            meshes.push(std::mem::replace(
                &mut mesh,
                MeshData::new(Vec::new(), Vec::new()),
            ));
        }
        for i in 0..wide {
            // The last strip is its underside.
            let j = (i + 1) % wide;
            // From the left end of the banks to the middle, on to the right end, and back below.
            let last = ACROSS.len() - 1;
            let part = if i < last { last - 1 - i } else { i - last };
            if !airy && Of::strip(part) != what {
                continue;
            }
            let (a, b) = (a - start, b - start);
            let corners = [(near[i], a), (near[j], a), (far[j], b), (far[i], b)];
            let normal = (near[j].0 - near[i].0)
                .cross(far[i].0 - near[i].0)
                .normalize_or(Vec3::Y);
            let first = mesh.vertices.len() as u16;
            for ((at, aside), s) in corners {
                mesh.vertices
                    .push(Vertex::new(at.to_array(), normal.to_array(), [aside, s]));
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|n: u16| first + n));
        }
    }
    meshes.push(mesh);
    meshes
}

/// How high its bank is over the water, `off` metres from the edge of that.
pub fn bank(off: f32) -> f32 {
    let keys = [3, 4, 5, 6].map(|k: usize| (ACROSS[k].1[0], ACROSS[k].1[1]));
    super::course::along(&keys, off)
}

/// Arches under it where it stands on neither the hill nor nothing at all.
fn arches(way: &Way, ground: impl Fn(f32, f32) -> f32) -> Batch {
    let mut piers = Batch::new();
    let stops = &way.stops;
    // Before the dome nothing holds it.
    let mut s = stops.dome.0;
    while s < stops.nave.0 - 34.0 {
        let inside = (stops.dome.0 - 3.0..stops.dome.1 + 3.0).contains(&s);
        if !inside {
            let (at, _, right) = way.water(s);
            let half = way.half(s);
            for side in [-1.0, 1.0] {
                let top = at + right * (side * half * 0.8) - Vec3::Y * 0.8;
                let foot = at + right * (side * (half * 0.8 + 1.6));
                let foot = foot.with_y(ground(foot.x, foot.z) - 0.5);
                piers.beam(foot, top, 0.7, 0.7);
            }
        }
        s += PIERS;
    }
    piers
}

/// Lays the river, and what it runs in.
pub fn lay(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    way: &Way,
    ground: impl Fn(f32, f32) -> f32,
) -> BuildResult<()> {
    scene.add_water(
        Water::along(course(way))
            .with_name("again-river")
            .with_surface(surface(2.2)),
    );
    let moss = ctx
        .material(scene, "rock_moss", 3.2)?
        .with_color_hex(0xb4cfa6)
        .with_normal_scale(0.6)
        .with_double_sided(true);
    let stone = ctx.material(scene, "stone_wall", 5.0)?;
    // No joints in it: at this speed they would flicker.
    let marble = (ctx.assets)
        .material(scene, "hotel", "marble", 4.0)?
        .with_roughness(0.6)
        .with_normal_scale(0.2)
        .with_double_sided(true);
    for mesh in bed(way, Of::Marble) {
        scene.add(Mesh::new(Geometry::custom(mesh), marble).with_name("again-marble"));
    }
    // Wet it is dark, and where the sun has dried it warm.
    let wet = marble
        .with_color_hex(0x7a5f49)
        .with_roughness(0.16)
        .with_normal_scale(0.4);
    let dry = marble
        .with_color_hex(0xc89f78)
        .with_roughness(0.85)
        .with_normal_scale(0.5);
    for (what, look) in [(Of::Wet, wet), (Of::Stone, dry)] {
        for mesh in bed(way, what) {
            scene.add(Mesh::new(Geometry::custom(mesh), look).with_name("again-kerb"));
        }
    }
    for mesh in bed(way, Of::Moss) {
        scene.add(Mesh::new(Geometry::custom(mesh), moss).with_name("again-bed"));
    }
    let glass = trough();
    for mesh in bed(way, Of::Glass) {
        scene.add(
            Mesh::from_shader(Geometry::custom(mesh), glass.clone())
                .with_name("again-trough")
                .with_cast_shadow(false),
        );
    }
    add_batch(scene, arches(way, ground), stone, "again-arches", true);
    Ok(())
}

const _: () = assert!(UNDER < 0.85, "the water is over the floor of the tube");

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// The water reaches under both banks all the way, faces up, and never folds over itself in a bend.
    #[test]
    fn the_water_stays_between_its_banks() {
        let way = way();
        let course = course(way);
        println!("{} sections of water", course.sections().len());
        for pair in course.sections().windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let out = a.right.length() - way.half(a.along);
            assert!((out - TUCKED).abs() < 0.01, "{out} m at {}", a.along);
            let on = b.middle - a.middle;
            for side in [-1.0, 1.0] {
                let edge = (b.middle + b.right * side) - (a.middle + a.right * side);
                assert!(edge.dot(on) > 0.0, "the bank folds at {}", a.along);
            }
            assert!(a.right.cross(on).y > 0.0, "upside down at {}", a.along);
        }
    }
}
