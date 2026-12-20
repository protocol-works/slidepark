//! What hangs in the culvert because it floats, falls up or stands on its chain: the water, a
//! rowing boat, the drops off the trough's rim and the lanterns, and the daylight through it all.

use std::f32::consts::{PI, TAU};

use relic::core::{Vertex, Water, WaterSurface, WaveLayer};
use relic::prelude::*;

use super::boat::boat;
use super::culvert::{ENDS, Plan, WIDE};
use super::stretch::{HEAD_WGSL, Stretch, empty, patch, speck};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

/// The rim's drops. They gather on it, let go and fall to the water, which is up; a ring runs
/// out where each goes in. Uniforms: 0 = (level of the water, how hard things fall); 1 = light.
/// The whole part of `uv.x` is the corner, plus four for a ring, eight for a drop of a thread
/// and twelve for the froth where the thread goes in.
const DROPS_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let kind = floor(v.uv.x / 4.0);
    let corner = corner_of(v.uv.x - kind * 4.0);
    let seed = v.uv.y;
    let level = model.custom[0].x;
    let g = model.custom[0].y;
    let rise = max(level - v.pos.y, 0.1);
    let flight = sqrt(2.0 * rise / g);
    var out: VertOut;
    out.at = corner;
    if (kind < 0.5 || (kind > 1.5 && kind < 2.5)) {
        let thread = step(1.5, kind);
        let hang = mix(0.5, 0.0, thread);
        let period = mix(flight + hang + 0.2 + 1.9 * hash11(seed * 7.3), flight, thread);
        let t = fract(scene.time.x / period + seed) * period;
        let fly = max(t - hang, 0.0);
        let wander = vec2<f32>(hash11(seed * 3.1 + floor(scene.time.x / period + seed)) - 0.5, hash11(seed * 5.7) - 0.5);
        var c = v.pos + vec3<f32>(wander.x, 0.0, wander.y) * 0.05 * fly * (1.0 + thread);
        c.y += 0.5 * g * fly * fly + 0.004 * min(t / max(hang, 0.01), 1.0);
        let gone = step(c.y, level) ;
        let size = mix(0.0042 + 0.0016 * hash11(seed * 3.7), 0.0026 + 0.0022 * hash11(seed * 11.0), thread);
        let grown = smoothstep(0.0, 0.9, t / max(hang, 0.01));
        let far = distance(c, scene.camera_pos.xyz);
        // Never thinner than a pixel far off, and it dims for that instead.
        let r = max(size * grown, 0.0009 * far);
        out.world_pos = drop(c, vec3<f32>(0.0, g * fly / 48.0, 0.0), r * gone, corner);
        out.look = vec4<f32>(model.custom[1].rgb * min(size / (0.0009 * far), 1.0), 1.0);
    } else if (kind < 1.5) {
        let period = flight + 0.5 + 0.2 + 1.9 * hash11(seed * 7.3);
        // The ring starts as its drop arrives and outlives it into the next one's turn.
        let t = fract(scene.time.x / period + seed - (flight + 0.5) / period) * period;
        let r = 0.03 + 0.42 * t;
        out.world_pos = vec3<f32>(v.pos.x + corner.x * r, level - 0.012, v.pos.z + corner.y * r);
        out.look = vec4<f32>(model.custom[1].rgb * exp(-t * 3.0) * 0.3, 2.0);
    } else {
        out.world_pos = vec3<f32>(v.pos.x + corner.x * 0.42, level - 0.014, v.pos.z + corner.y * 0.42);
        out.look = vec4<f32>(model.custom[1].rgb, 3.0);
    }
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let light = in.look.rgb;
    let d = length(in.at);
    if (d > 1.0) { discard; }
    if (in.look.w < 1.5) {
        let rim = smoothstep(0.3, 0.85, d) * (1.0 - smoothstep(0.85, 1.0, d));
        let g = in.at - vec2<f32>(-0.28, 0.3);
        return vec4<f32>(light * (0.07 + 0.3 * rim + 1.1 * exp(-9.0 * dot(g, g))), 1.0);
    }
    let t = scene.time.x;
    if (in.look.w < 2.5) {
        let w = 0.012 * sin(atan2(in.at.y, in.at.x) * 5.0 + t * 2.0);
        let a = (d + w - 0.84) / 0.08;
        let b = (d - w - 0.58) / 0.1;
        return vec4<f32>(light * (exp(-a * a) + 0.4 * exp(-b * b)) * (0.55 + 0.45 * in.at.x), 1.0);
    }
    let a = atan2(in.at.y, in.at.x);
    let ring = pow(0.5 + 0.5 * sin(d * 30.0 - t * 12.0 + 0.7 * sin(a * 3.0 + t)), 5.0) * exp(-d * 3.6);
    return vec4<f32>(light * (0.3 * ring + 0.8 * exp(-d * d * 40.0)) * (1.0 - d), 1.0);
}
"#;

/// The daylight under an eye. Uniforms: 0 = (level of the water, how far down it reaches); 1 =
/// light.
const SHAFT_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let see = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let round = pow(abs(dot(normalize(n.xz + vec2<f32>(1e-4, 0.0)), normalize(see.xz + vec2<f32>(1e-4, 0.0)))), 2.2);
    let down = (model.custom[0].x - in.world_pos.y) / model.custom[0].y;
    let t = scene.time.x;
    let way = vec2<f32>(cos(in.uv.x * 6.2831853), sin(in.uv.x * 6.2831853));
    let folds = noise2(way * 3.4 + vec2<f32>(t * 0.22, down * 0.6 + t * 0.1)) * 0.6
        + noise2(way * 8.1 + vec2<f32>(down * 0.9, -t * 0.31)) * 0.4;
    let near = smoothstep(0.5, 3.2, distance(in.world_pos, scene.camera_pos.xyz));
    let k = round * near * exp(-down * 1.1) * smoothstep(0.0, 0.05, down) * pow(1.0 - smoothstep(0.1, 1.0, down), 1.6) * (0.35 + 1.1 * folds * folds);
    return vec4<f32>(model.custom[1].rgb * k, 1.0);
}
"#;

/// The light inside the water: daylight round the eyes, the lamps along its edges. `uv` is where
/// it is in the culvert. Uniforms: 0 = (the two eyes, the first lamp); 1 = light.
const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.uv + 0.12 * vec2<f32>(noise2(in.uv * 2.6 + t * 0.5), noise2(in.uv * 2.6 + vec2<f32>(7.0, -t * 0.45)));
    let far = length(in.world_pos - scene.camera_pos.xyz);
    var day = 0.045;
    for (var i = 0; i < 2; i++) {
        let r = length(p - vec2<f32>(model.custom[0][i], 0.0));
        day += 0.75 * exp(-r * r / 0.5) + 0.5 * exp(-r * 1.1);
    }
    let lamp = (fract((p.x - model.custom[0].z) / 6.0 + 0.5) - 0.5) * 6.0;
    let warm = exp(-lamp * lamp / 1.6) * smoothstep(0.5, 2.1, abs(p.y));
    let lines = mix(net(p / 0.4, t * 0.9), 0.2, smoothstep(9.0, 22.0, far));
    let k = 0.7 + 0.9 * lines;
    let light = model.custom[1].rgb * day + vec3<f32>(0.16, 0.1, 0.035) * warm;
    return vec4<f32>(light * k, 1.0);
}
"#;

/// How far a lantern's chain reaches from its arm, and how far out from the trough it stands.
const CHAIN: f32 = 0.86;
const ARM: f32 = 1.5;

/// What moves: the boat and the lanterns, each a group turned about where it is held.
pub(super) struct Afloat {
    boat: Group,
    boat_at: Vec3,
    yaw: f32,
    lanterns: Vec<(Group, f32)>,
}

impl Afloat {
    /// Rocks the boat and leans the lanterns, as they are at `time`.
    pub(super) fn sway(&self, scene: &mut Scene, time: f32) {
        if let Some(t) = scene.transform_mut(self.boat) {
            t.position = self.boat_at + Vec3::Y * (0.007 * (time * 0.7).sin());
            t.rotation = Quat::from_rotation_y(self.yaw + 0.03 * (time * 0.13).sin())
                * Quat::from_rotation_z(PI + 0.022 * (time * 0.83 + 0.5).sin())
                * Quat::from_rotation_x(0.008 * (time * 0.57).sin());
        }
        for (lantern, phase) in &self.lanterns {
            let w = time + phase * 7.0;
            if let Some(t) = scene.transform_mut(*lantern) {
                t.rotation = Quat::from_rotation_x(0.045 * (w * 1.15).sin())
                    * Quat::from_rotation_z(0.035 * (w * 0.93 + 1.0).sin())
                    * Quat::from_rotation_y(phase * TAU + 0.3 * (w * 0.21).sin());
            }
        }
    }
}

/// A hurricane lantern on its chain, held at the origin and standing up from it: the metal, the
/// glass and the flame.
fn lantern() -> (MeshData, MeshData, MeshData) {
    let mut metal = Parts::new();
    let link = 0.034;
    let mut y = 0.0;
    let mut turned = 0;
    while y < CHAIN {
        let side = if turned % 2 == 0 { Vec3::X } else { Vec3::Z };
        let points: Vec<Vec3> = (0..=10)
            .map(|k| {
                let a = k as f32 / 10.0 * TAU;
                Vec3::Y * (y + link * 0.5 - a.cos() * link * 0.62) + side * (a.sin() * 0.0105)
            })
            .collect();
        metal.bent(&points, 0.0032, 5);
        y += link;
        turned += 1;
    }
    let base = Vec3::Y * (CHAIN + 0.02);
    metal
        .ring(base - Vec3::Y * 0.012, Vec3::X, 0.02, 0.004)
        .turned(
            &[
                (0.0, 0.0),
                (0.03, 0.002),
                (0.068, 0.012),
                (0.078, 0.024),
                (0.079, 0.056),
                (0.07, 0.072),
                (0.042, 0.082),
                (0.036, 0.096),
                (0.05, 0.1),
                (0.05, 0.108),
                (0.0, 0.11),
            ],
            28,
            base,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.047, 0.0),
                (0.055, 0.004),
                (0.055, 0.016),
                (0.043, 0.026),
                (0.04, 0.05),
                (0.062, 0.056),
                (0.062, 0.062),
                (0.034, 0.084),
                (0.012, 0.092),
                (0.0, 0.094),
            ],
            28,
            base + Vec3::Y * 0.272,
            Quat::IDENTITY,
        )
        .ring(base + Vec3::Y * 0.172, Vec3::Y, 0.074, 0.0028)
        .ring(base + Vec3::Y * 0.212, Vec3::Y, 0.074, 0.0028);
    for s in [-1.0, 1.0] {
        metal.bent(
            &[
                base + Vec3::new(s * 0.066, 0.05, 0.0),
                base + Vec3::new(s * 0.094, 0.1, 0.0),
                base + Vec3::new(s * 0.098, 0.19, 0.0),
                base + Vec3::new(s * 0.092, 0.27, 0.0),
                base + Vec3::new(s * 0.05, 0.315, 0.0),
            ],
            0.0065,
            8,
        );
    }
    // The bail has nothing to pull on and stands up.
    let bail: Vec<Vec3> = (0..=14)
        .map(|k| {
            let a = k as f32 / 14.0 * PI;
            base + Vec3::new(a.cos() * 0.096, 0.2 + 0.23 * a.sin(), 0.004)
        })
        .collect();
    metal.bent(&bail, 0.0026, 6);
    let mut glass = Parts::new();
    glass.turned(
        &[
            (0.043, 0.108),
            (0.058, 0.13),
            (0.066, 0.165),
            (0.064, 0.205),
            (0.052, 0.245),
            (0.044, 0.272),
        ],
        28,
        base,
        Quat::IDENTITY,
    );
    let mut flame = Parts::new();
    flame.turned(
        &[
            (0.0, 0.116),
            (0.009, 0.122),
            (0.0145, 0.138),
            (0.012, 0.158),
            (0.005, 0.184),
            (0.0, 0.198),
        ],
        12,
        base,
        Quat::IDENTITY,
    );
    (metal.mesh(), glass.mesh(), flame.mesh())
}

/// The water under the vault, turned over as it lies.
fn water(scene: &mut Scene, stretch: &Stretch, plan: &Plan, level: f32) {
    let length = plan.length - 2.0 * ENDS;
    let middle = stretch
        .place(level)
        .transform_point3(Vec3::new(plan.length * 0.5, 0.0, 0.0));
    let surface = WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(0.8, 0.6), 1.7, 0.07).with_strength(0.85),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.5, 0.9), 0.7, 0.06).with_strength(0.6),
        )
        .with_distortion(0.28)
        .with_colors_hex(0x3f8278, 0x0d2a27)
        .with_clarity(0.7)
        .with_shore_softness(0.05)
        .with_reflectivity(0.3)
        .with_roughness(0.02)
        .with_planar_reflection(true)
        .with_resolution_scale(0.6)
        .with_max_draw_distance(34.0)
        .with_caustics(0.0)
        .with_shoreline_foam(0.0);
    let yaw = Quat::from_rotation_arc(Vec3::X, stretch.along);
    scene.add_water(
        Water::new(length, WIDE * 2.0)
            .with_name("water")
            .with_transform(
                Transform::from_translation(middle).with_rotation(yaw * Quat::from_rotation_x(PI)),
            )
            .with_surface(surface),
    );
}

/// Drops all along the rim between `open`, and a few threads of them where a joint leaks.
fn drops(scene: &mut Scene, rail: &Rail, open: (f32, f32), level: f32) {
    let mut mesh = empty();
    let rim = |s: f32, side: f32| {
        let (_, right, up) = rail.level_frame(s);
        rail.position(s) + right * (side * 0.905) + up * 0.075
    };
    const COUNT: u32 = 190;
    for k in 0..COUNT {
        let s = open.0 + (open.1 - open.0) * (k as f32 + hash1(k, 51)) / COUNT as f32;
        let side = if hash1(k, 52) < 0.5 { -1.0 } else { 1.0 };
        let (at, seed) = (rim(s, side), hash1(k, 53));
        speck(&mut mesh, at, seed);
        let ring = mesh.vertices.len();
        speck(&mut mesh, at, seed);
        for v in &mut mesh.vertices[ring..] {
            v.uv[0] += 4.0;
        }
    }
    for (n, s) in [0.12_f32, 0.3, 0.46, 0.66, 0.84].into_iter().enumerate() {
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let at = rim((open.0 + (open.1 - open.0) * s) / 3.0 * 3.0, side);
        for k in 0..26 {
            let first = mesh.vertices.len();
            speck(&mut mesh, at, (k as f32 + 0.5 * hash1(k, 54)) / 26.0);
            for v in &mut mesh.vertices[first..] {
                v.uv[0] += 8.0;
            }
        }
        let first = mesh.vertices.len();
        speck(&mut mesh, at, 0.0);
        for v in &mut mesh.vertices[first..] {
            v.uv[0] += 12.0;
        }
    }
    // Nothing is drawn from these two: they keep the water in the mesh's bounds.
    for p in [rim(open.0, 1.0), rim(open.1, -1.0)] {
        mesh.vertices.push(Vertex::new(
            p.with_y(level).to_array(),
            [0.0, 1.0, 0.0],
            [0.0; 2],
        ));
    }
    let shader = ShaderMaterial::new(format!("{HEAD_WGSL}{DROPS_WGSL}"))
        .with_uniform(0, [level, 9.81, 0.0, 0.0])
        .with_uniform(1, [1.0, 0.92, 0.76, 0.0])
        .additive()
        .with_double_sided(true);
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name("drops")
            .with_cast_shadow(false)
            .with_pickable(false),
    );
}

/// The daylight standing under the two eyes, and the water it lights on its way.
fn shafts(scene: &mut Scene, stretch: &Stretch, plan: &Plan, level: f32) {
    /// How far down the light can still be seen in the air.
    const REACH: f32 = 2.5;
    let place = stretch.place(level);
    let mut lit = empty();
    patch(&mut lit, (1, 1), |a, b| {
        let x = ENDS + (plan.length - 2.0 * ENDS) * a;
        let z = WIDE * 1.5 * (b - 0.5);
        let p = place.transform_point3(Vec3::new(x, -0.02, z));
        (p, Vec3::NEG_Y, [x, z])
    });
    scene.add(
        Mesh::from_shader(
            Geometry::custom(lit),
            ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{LIT_WGSL}"))
                .with_uniform(0, [plan.eyes[0], plan.eyes[1], plan.lamp, 0.0])
                .with_uniform(1, [0.2, 0.5, 0.46, 0.0])
                .additive()
                .with_double_sided(true),
        )
        .with_name("lit-water")
        .with_cast_shadow(false)
        .with_pickable(false),
    );
    for x in plan.eyes {
        let mut cone = empty();
        patch(&mut cone, (40, 12), |a, b| {
            let (sin, cos) = (a * TAU).sin_cos();
            let y = -REACH * b;
            let out = Vec3::new(cos, 0.0, sin);
            let p = Vec3::new(x, y - 0.01, 0.0) + out * (0.5 - 0.3 * y);
            (
                place.transform_point3(p),
                place.transform_vector3(out),
                [a, b],
            )
        });
        let shader = ShaderMaterial::from_fragment(SHAFT_WGSL)
            .with_uniform(0, [level, REACH, 0.0, 0.0])
            .with_uniform(1, [0.16, 0.26, 0.27, 0.0])
            .additive()
            .with_double_sided(true);
        scene.add(
            Mesh::from_shader(Geometry::custom(cone), shader)
                .with_name("shaft")
                .with_cast_shadow(false)
                .with_pickable(false),
        );
    }
}

/// Adds all of it. `open` is where the trough has no roof, as distances along the rail.
pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    (rail, open): (&Rail, (f32, f32)),
    stretch: &Stretch,
    plan: &Plan,
    level: f32,
) -> BuildResult<Afloat> {
    water(scene, stretch, plan, level);
    drops(scene, rail, open, level);
    shafts(scene, stretch, plan, level);
    let place = stretch.place(level);

    let mut made = |name: &str, tile: f32| ctx.assets.material(scene, "cistern", name, tile);
    let paint = made("paint", 1.5)?
        .with_color_hex(0xa7b8ae)
        .with_normal_scale(0.35);
    let timber = made("timber", 0.55)?
        .with_color_hex(0xb4a68c)
        .with_normal_scale(0.45)
        .with_wetness(0.1);
    let brass = ctx
        .assets
        .material(scene, "links", "tram_brass", 0.5)?
        .with_metallic(0.7);
    let boat_at = place.transform_point3(Vec3::new(plan.boat, 0.0, -0.42));
    let hull = scene.add_group("boat", Transform::from_translation(boat_at));
    let (outside, inside) = boat();
    for (batch, material, name) in [
        (outside, paint, "boat-hull"),
        (inside, timber, "boat-inside"),
    ] {
        for mesh in batch.finish() {
            scene.add_mesh_to(
                hull,
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }

    let (metal, glass, flame) = lantern();
    let (metal, glass, flame) = (
        Geometry::custom(metal),
        Geometry::custom(glass),
        Geometry::custom(flame),
    );
    let clear = StandardMaterial::from_hex(0xffd9a0)
        .with_roughness(0.08)
        .with_opacity(0.22)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false)
        .with_emissive(0.5);
    let fire = StandardMaterial::from_hex(0xffc46a)
        .with_roughness(1.0)
        .with_emissive(9.0);
    let mut arms = Batch::new();
    let mut lanterns = Vec::new();
    for (n, x) in plan.lanterns.into_iter().enumerate() {
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let axis = plan.trough(x);
        let held = Vec3::new(x, axis - 0.12, side * ARM);
        let mut arm = Parts::new();
        arm.bent(
            &[
                Vec3::new(x, axis - 0.9, side * 0.55),
                Vec3::new(x, axis - 0.8, side * 1.1),
                Vec3::new(x, axis - 0.5, side * (ARM - 0.06)),
                held - Vec3::Y * 0.03,
            ],
            0.014,
            8,
        )
        .ring(held - Vec3::Y * 0.012, Vec3::X, 0.02, 0.005);
        arms.append(&arm.mesh(), place);
        let group = scene.add_group(
            "lantern",
            Transform::from_translation(place.transform_point3(held)),
        );
        for (shape, material, name) in [
            (&metal, brass, "lantern"),
            (&flame, fire, "lantern-flame"),
            (&glass, clear, "lantern-glass"),
        ] {
            scene.add_mesh_to(
                group,
                Mesh::new(shape.clone(), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
        let light = held + Vec3::Y * (CHAIN + 0.18) - Vec3::Z * (side * 0.1);
        scene.add_point_light(PointLight::new(
            place.transform_point3(light),
            0xffb15c,
            1.7,
            5.0,
        ));
        lanterns.push((group, hash1(n as u32, 61)));
    }
    let iron = ctx
        .assets
        .material(scene, "cistern", "iron", 0.8)?
        .with_normal_scale(0.5);
    for mesh in arms.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), iron)
                .with_name("outside-arms")
                .with_cast_shadow(false),
        );
    }
    let afloat = Afloat {
        boat: hull,
        boat_at,
        yaw: stretch.along.x.atan2(stretch.along.z) + 0.16,
        lanterns,
    };
    afloat.sway(scene, 0.0);
    Ok(afloat)
}
