//! What stands round the film: one more sheet, a street at night whose houses turn to curtains and
//! whose cobbles turn to a sea of cloth, its lamps, and the sky with the moon that hangs in it.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::line::{FLOOR, Line};
use super::super::look;
use super::super::sheet::{Side, Slice, corner, sheet, stations};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::links::meshkit::{hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the street, how high its houses are, and how deep it lies.
const HALF: f32 = 7.0;
const HIGH: f32 = 12.4;
const DEEP: f32 = 1.35;
/// Where houses and cobbles have gone soft.
const SOFT: (f32, f32) = (40.0, 52.0);
/// Where the moon hangs, seen from the middle of the ride, and how big it is.
const MOON: Vec3 = Vec3::new(68.0, 17.5, -8.5);
const MOON_SIZE: f32 = 3.4;

/// The middle and the size of the sky.
fn dome(line: &Line) -> (Vec3, f32) {
    (Vec3::new(line.length() * 0.5, 0.0, 0.0), 78.0)
}

/// Swell on the ground and pleats in the walls, at `u` metres from the middle of the street.
fn swell(x: f32, u: f32) -> f32 {
    let soft = smooth(SOFT.0, SOFT.1, x);
    let wall = smooth(HALF - 0.6, HALF + 0.8, u.abs());
    let sea = 0.24 * (x * 1.15 + (u * 0.5).sin() * 1.2).sin()
        + 0.10 * (x * 2.7 - u * 0.8).sin()
        + 0.06 * (u * 2.1 + x * 0.7).sin();
    let high = (u.abs() - HALF).max(0.0);
    // Pleats are gathered at the top and spread out towards the floor.
    let pleat = (x * 6.2 + (x * 0.9).sin() * 1.4 + 0.12 * high).sin();
    let hang = 0.30 * pleat + 0.10 * (x * 12.9 + high * 0.2).sin();
    soft * (sea * (1.0 - wall) + hang * wall)
}

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    line: &Line,
) -> BuildResult<Vec<NodeId>> {
    let houses = look::picture(scene, ctx, "reel_street.jpg", TexKind::Color)?;
    let cobbles = look::picture(scene, ctx, "reel_cobbles_albedo.jpg", TexKind::Color)?;
    let relief = look::picture(scene, ctx, "reel_cobbles_height.jpg", TexKind::Data)?;
    let mut nodes = Vec::new();
    let (middle, size) = dome(line);
    let moon = middle + MOON;
    let sky = |body: &str| {
        look::shader(line, body)
            .with_uniform(4, middle.extend(size).to_array())
            .with_uniform(5, moon.extend(MOON_SIZE).to_array())
    };

    let turn = |u: f32| corner(u, HALF, 0.7);
    let side = || Side {
        wide: HALF + HIGH,
        turn: &turn,
    };
    let look = sky(include_str!("street.wgsl"))
        .with_uniform(6, [SOFT.0, SOFT.1, HALF, 0.0])
        .with_texture(0, houses)
        .with_texture(1, cobbles)
        .with_texture(2, relief);
    let step = |x: f32| if x < SOFT.0 { 0.8 } else { 0.11 };
    for mesh in sheet(
        &stations(2.0, line.length() + 3.0, step),
        |_| Slice::new(&side(), &side(), 52, -DEEP),
        swell,
    ) {
        nodes.push(line.put(scene, mesh, look.clone(), "outside-street"));
    }

    let mut inside = sphere_mesh(size, 24, 40);
    for v in &mut inside.vertices {
        v.pos = (Vec3::from(v.pos) + middle).to_array();
    }
    for tri in inside.indices.as_chunks_mut::<3>().0 {
        tri.swap(1, 2);
    }
    nodes.push(line.put(scene, inside, sky(SKY_WGSL), "outside-sky"));

    let (posts, glass, glow) = lamps();
    let iron = ctx.material(scene, "rust_steel", 0.6)?;
    line.stand(scene, posts, iron.with_color_hex(0x2a2b2c), "outside-lamps");
    nodes.push(line.put(scene, glass, sky(GLASS_WGSL), "outside-lamp-glass"));
    let halo = sky(HALO_WGSL).additive().with_double_sided(true);
    nodes.push(line.put(scene, glow, halo, "light-lamps"));
    Ok(nodes)
}

/// Where the street lamps stand, along the street and across it.
fn places() -> impl Iterator<Item = Vec3> {
    (0..5_u32).map(|i| {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        Vec3::new(
            8.0 + i as f32 * 7.5,
            FLOOR - DEEP,
            side * (4.4 + 0.3 * hash1(i, 9)),
        )
    })
}

/// The lamp posts, the glass of their lanterns, and the glow round each as a card that faces back
/// along the ride.
fn lamps() -> (MeshData, MeshData, MeshData) {
    let (mut posts, mut glass) = (Parts::new(), Parts::new());
    let mut glow = MeshData::new(Vec::new(), Vec::new());
    for at in places() {
        posts.turned(
            &[
                (0.17, 0.0),
                (0.17, 0.12),
                (0.10, 0.2),
                (0.12, 0.7),
                (0.07, 0.85),
                (0.045, 1.6),
                (0.04, 4.4),
                (0.09, 4.5),
                (0.03, 4.58),
            ],
            14,
            at,
            Quat::IDENTITY,
        );
        posts.rod(
            at + Vec3::new(-0.28, 4.25, 0.0),
            at + Vec3::new(0.28, 4.25, 0.0),
            0.014,
            8,
        );
        let head = at + Vec3::Y * 4.85;
        glass.turned(
            &[(0.12, -0.26), (0.19, 0.16), (0.18, 0.18), (0.02, 0.2)],
            6,
            head,
            Quat::IDENTITY,
        );
        posts.turned(
            &[(0.22, 0.17), (0.2, 0.2), (0.07, 0.33), (0.02, 0.44)],
            6,
            head,
            Quat::IDENTITY,
        );
        let base = glow.vertices.len() as u16;
        for (z, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            glow.vertices.push(Vertex::new(
                (head + Vec3::new(-0.3, y * 1.7, z * 1.7)).to_array(),
                [-1.0, 0.0, 0.0],
                [z, y],
            ));
        }
        glow.indices.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
    }
    (posts.mesh(), glass.mesh(), glow)
}

/// Night, painted on cloth: the moon, clouds and a few stars.
const SKY_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let d = normalize(at - model.custom[4].xyz);
    let to = normalize(model.custom[5].xyz - model.custom[4].xyz);
    let p = vec2<f32>(atan2(d.z, d.x), d.y) * vec2<f32>(3.0, 5.0);
    let cloud = fbm2(p * vec2<f32>(1.0, 2.2) + 3.0);
    let far = acos(clamp(dot(d, to), -1.0, 1.0));
    let size = model.custom[5].w / distance(model.custom[5].xyz, model.custom[4].xyz);
    var c = mix(vec3<f32>(0.020, 0.030, 0.046), vec3<f32>(0.004, 0.007, 0.014), smoothstep(-0.02, 0.5, d.y));
    c += vec3<f32>(0.10, 0.12, 0.15) * exp(-far * 7.0) * (0.4 + cloud);
    c += vec3<f32>(0.05, 0.06, 0.075) * smoothstep(0.55, 0.9, cloud) * exp(-far * 2.4);
    let cell = floor(p * 26.0);
    let star = hash22(cell);
    let dot_ = length(fract(p * 26.0) - 0.2 - 0.6 * star);
    c += vec3<f32>(0.5, 0.55, 0.6) * smoothstep(0.11, 0.02, dot_) * step(0.93, star.x) * smoothstep(0.05, 0.25, d.y) * (1.0 - smoothstep(0.45, 0.6, cloud));
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to));
    let q = vec2<f32>(dot(d, right), dot(d, cross(to, right))) / size;
    let sea = fbm2(q * 1.7 + 11.0);
    let crater = noise2(q * 7.0) * 0.5 + noise2(q * 15.0) * 0.5;
    let round_ = sqrt(max(1.0 - dot(q, q), 0.0));
    let face = vec3<f32>(0.86, 0.84, 0.76) * (0.62 + 0.5 * smoothstep(0.62, 0.40, sea)) * (0.86 + 0.28 * crater) * (0.72 + 0.28 * round_);
    c = mix(c, face * 0.95, smoothstep(1.01, 0.985, length(q)));
    // The rope it hangs on.
    c = mix(c, vec3<f32>(0.05, 0.048, 0.042), smoothstep(0.022, 0.012, abs(q.x)) * step(0.98, q.y));
    return vec4<f32>(c, 1.0);
}
"#;

const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = normalize(turned(in.world_normal));
    let away = normalize(scene.camera_pos.xyz - in.world_pos);
    let k = 0.55 + 0.45 * abs(dot(normalize(in.world_normal), away));
    return vec4<f32>(vec3<f32>(1.0, 0.72, 0.38) * k * (0.9 + 0.2 * n.y), 1.0);
}
"#;

const HALO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let k = pow(max(1.0 - r, 0.0), 2.6) * 0.34;
    return vec4<f32>(vec3<f32>(1.0, 0.66, 0.34) * k, 1.0);
}
"#;
