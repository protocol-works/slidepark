//! The yellow tubes: the one the visitor comes out of in the changing room, and the one behind
//! the grating at the bottom of the deep end.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::gates::SLOT;
use super::{Baths, MOUTH, ROOM_A};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Chute, Gate};

/// Inner radius of the tubes.
pub(super) const BORE: f32 = 0.85;
/// How much narrower the lining is that the rides lay in a tube.
const LINING: f32 = 0.055;
/// Radius of the hole a tube goes through a wall by.
pub(super) const COLLAR: f32 = 0.93;
/// Outer radius of the steel ring that covers the edge of that hole.
pub(super) const RING: f32 = BORE + 0.163;
/// The lamp that burns in the one that goes out, somewhere below.
pub(super) const LAMP: Vec3 = Vec3::new(MOUTH.x + 0.15, MOUTH.y + 0.05, MOUTH.z - 2.2);
/// Height of the middle of the tube that comes in.
pub(super) const IN_Y: f32 = 1.2;

/// Facets round the tubes and their lips, which meet edge to edge.
const FACETS: u16 = 72;
/// How far the lip of the tube that comes in stands out of the wall.
const PROUD: f32 = 0.28;
/// How much of that is the roll.
const ROLL: f32 = 0.02;

/// The inside of a tube along `path`: `u` runs along it and `v` round it from the bottom, both
/// `0..1` over the gelcoat's 2.4 m of tube.
fn bore(path: &CatmullRomCurve3, radius: f32, sides: u16, inward: bool) -> MeshData {
    let length: f32 = (0..64)
        .map(|k| (path.point((k + 1) as f32 / 64.0) - path.point(k as f32 / 64.0)).length())
        .sum();
    let rings = ((length / 0.12).ceil() as u16).max(4);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=rings {
        let t = f32::from(ring) / f32::from(rings);
        let centre = path.point(t);
        let along = (path.point((t + 0.004).min(1.0)) - path.point((t - 0.004).max(0.0)))
            .normalize_or(Vec3::NEG_Z);
        let right = along.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(along);
        for k in 0..=sides {
            let v = f32::from(k) / f32::from(sides);
            let a = v * TAU - FRAC_PI_2;
            let out = right * a.cos() + up * a.sin();
            let normal = if inward { -out } else { out };
            mesh.vertices.push(Vertex::new(
                (centre + out * radius).to_array(),
                normal.to_array(),
                [t * length / 2.4, v],
            ));
        }
    }
    let stride = sides + 1;
    for ring in 0..rings {
        for k in 0..sides {
            let a = ring * stride + k;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            if inward {
                mesh.indices.extend([a, c, b, b, c, d]);
            } else {
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

/// The rolled lip of a tube where it stands out of a wall, `proud` metres, its steel ring and
/// the bolts in it. `out` points out of the wall, and the tube itself ends `tube` metres out.
fn lip(
    baths: &mut Baths<'_, '_>,
    centre: Vec3,
    out: Vec3,
    (tube, proud): (f32, f32),
    (gelcoat, steel): (StandardMaterial, StandardMaterial),
) {
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    let mut roll = Parts::new();
    let mut profile = Vec::new();
    if proud - ROLL > tube {
        profile.push((BORE, tube));
    }
    for k in 0..=8 {
        let a = std::f32::consts::PI - k as f32 / 8.0 * std::f32::consts::PI * 1.15;
        profile.push((
            BORE + 0.028 + 0.028 * a.cos(),
            proud - ROLL + 0.028 * a.sin(),
        ));
    }
    profile.push((BORE + 0.032, -0.02));
    roll.turned(&profile, u32::from(FACETS), centre, turn);
    baths.fitting("tube-lip", roll.mesh(), gelcoat);
    let mut ring = Parts::new();
    ring.turned(
        &[
            (RING, -0.002),
            (RING, 0.008),
            (RING - 0.008, 0.014),
            (BORE + 0.03, 0.014),
            (BORE + 0.03, 0.002),
        ],
        72,
        centre,
        turn,
    );
    for k in 0..20 {
        let a = (k as f32 + 0.5) / 20.0 * TAU;
        let at =
            centre + turn * (Vec3::new(a.cos(), 0.0, a.sin()) * (BORE + 0.105) + Vec3::Y * 0.014);
        ring.turned(
            &[
                (0.018, 0.0),
                (0.018, 0.003),
                (0.012, 0.003),
                (0.012, 0.012),
                (0.009, 0.015),
                (0.0, 0.015),
            ],
            6,
            at,
            turn,
        );
    }
    baths.fitting("tube-ring", ring.mesh(), steel);
}

/// The yellow of the two lips: the one that comes in, and the one at the bottom of the pool. No
/// probe sees much of the latter: the tube behind it lights it.
fn lips(paint: StandardMaterial) -> [StandardMaterial; 2] {
    let worn = paint.with_color_hex(0xc8b27c).with_double_sided(true);
    [worn, glow(worn.with_emissive(0.24))]
}

/// `material` with its own picture for what light it gives.
fn glow(material: StandardMaterial) -> StandardMaterial {
    match material.albedo_map {
        Some(map) => material.with_emissive_map(map),
        None => material,
    }
}

/// Closes the step between each lip and the lining the rides lay in the tubes, which is narrower by
/// [`LINING`]: a collar that turns in from the roll to the lining's end. Added once the light is
/// worked out, as the lining is.
pub(super) fn collars(scene: &mut Scene, mats: &super::Mats) {
    // Clear of what the rides take for something standing in their way.
    const IN: f32 = BORE - LINING + 0.0015;
    let [coming, going] = lips(mats.paint);
    let wall = Vec3::new(0.0, IN_Y, ROOM_A.1.1);
    let end = PROUD - ROLL;
    let first = [
        (BORE + 0.004, end + 0.012),
        (0.838, PROUD - 0.002),
        (0.820, PROUD + 0.003),
        (0.804, PROUD + 0.002),
        (IN, PROUD - 0.005),
        (IN, PROUD - 0.05),
    ];
    // The lining is not quite square to the wall: it leans as the last of the way in does, and a
    // cuff that leans with it lies behind its end, where one would see in between the two.
    const LEAN: Vec3 = Vec3::new(0.0386, 0.030, -1.0);
    let lip = wall + Vec3::NEG_Z * PROUD;
    let cuff = [(IN, -0.01), (IN, -0.25)];
    let second = [
        (BORE + 0.003, 0.045),
        (0.840, 0.028),
        (0.820, 0.013),
        (0.803, 0.005),
        (IN, -0.003),
        (IN, -0.020),
    ];
    let coming_in = [(wall, Vec3::NEG_Z, &first[..]), (lip, LEAN, &cuff[..])];
    let going_out = [(MOUTH, Vec3::Z, &second[..])];
    for (turns, skin) in [(&coming_in[..], coming), (&going_out[..], going)] {
        let mut collar = Parts::new();
        for (at, out, profile) in turns {
            let turn = Quat::from_rotation_arc(Vec3::Y, out.normalize());
            collar.turned(profile, u32::from(FACETS), *at, turn);
        }
        scene.add(
            Mesh::new(Geometry::custom(collar.mesh()), skin)
                .with_name("tube-collar")
                .with_cast_shadow(false),
        );
    }
}

/// The inside of the way out. A lamp burns somewhere below, the first metre has the light of the
/// pool, and its bottom is wet. Uniform 0 is the lamp, 1 the mouth.
const WAY_OUT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let eye = normalize(scene.camera_pos.xyz - p);
    let skin = textureSample(tex0, tex_sampler, in.uv).rgb;
    let mouth = model.custom[1].xyz;
    let deep = max(mouth.z - p.z, 0.0);
    let gold = vec3<f32>(1.0, 0.80, 0.40);
    // The shell glows a little all round; the lamp does the rest.
    let way = model.custom[0].xyz - p;
    let d2 = dot(way, way);
    let facing = 0.35 + 0.65 * max(dot(n, way) / sqrt(d2), 0.0);
    var light = gold * (0.10 + 1.15 * facing / (d2 + 0.55));
    light += relic_probe_light(mouth + vec3<f32>(0.0, 0.25, 1.1), vec3<f32>(0.0, 0.0, 1.0)) * exp(-deep * 2.1) * 0.55;
    // And none of it from further down.
    light *= smoothstep(3.3, 1.6, deep) * 0.88 + 0.12 * smoothstep(3.6, 2.9, deep);
    // Sections of two thirds of a metre, bolted together, with dirt in the joints.
    let along = in.uv.x * 2.4;
    let joint = abs(fract(along / 0.66 + 0.35) - 0.5) * 0.66;
    let seam = 1.0 - smoothstep(0.002, 0.009, 0.33 - joint);
    // Where the water runs.
    let low = min(in.uv.y, 1.0 - in.uv.y);
    let wander = 0.016 * sin(along * 5.0) + 0.008 * sin(along * 13.0 + 1.0);
    let wet = 1.0 - smoothstep(0.050, 0.075, low + wander);
    let silt = 1.0 - smoothstep(0.06, 0.13, low + wander);
    var rgb = skin * mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.40, 0.30), 0.55 * silt) * (1.0 - 0.62 * seam) * mix(1.0, 0.66, wet);
    rgb *= light;
    let back = reflect(-eye, normalize(n + vec3<f32>(0.10 * sin(along * 31.0 + low * 160.0), 0.0, 0.0) * wet));
    let lamp = max(dot(back, way / sqrt(d2)), 0.0);
    rgb += gold * (pow(lamp, 30.0) * 0.9 * wet + pow(lamp, 12.0) * 0.16);
    return vec4<f32>(rgb, 1.0);
}
"#;

/// The slot the grating runs in: a dark gap round the tube between two steel hoops.
fn slot(baths: &mut Baths<'_, '_>) {
    let turn = Quat::from_rotation_arc(Vec3::Y, Vec3::Z);
    let middle = MOUTH - Vec3::Z * SLOT;
    let mut gap = Parts::new();
    gap.turned(
        &[(BORE - 0.0015, 0.024), (BORE - 0.0015, -0.024)],
        72,
        middle,
        turn,
    );
    let mut hoops = Parts::new();
    for s in [-1.0_f32, 1.0] {
        let y = s * 0.026;
        hoops.turned(
            &[
                (BORE, y + 0.007),
                (BORE - 0.009, y + 0.006),
                (BORE - 0.011, y),
                (BORE - 0.009, y - 0.006),
                (BORE, y - 0.007),
            ],
            72,
            middle,
            turn,
        );
    }
    let dark = StandardMaterial::from_hex(0x060705)
        .with_roughness(1.0)
        .with_double_sided(true);
    baths.fitting("slot", gap.mesh(), dark);
    let steel = baths.mats.steel.with_double_sided(true);
    baths.fitting("slot-hoops", hoops.mesh(), steel);
}

/// Builds both tubes and says how the rides join them.
pub(super) fn build(baths: &mut Baths<'_, '_>) -> BuildResult<(Gate, Gate)> {
    let skin = baths.mats.gelcoat;
    let rough = baths
        .ctx
        .assets
        .texture("links/tube_wall_worn_roughness.jpg", TexKind::Data)?;
    let rough = register(&mut baths.scene, &rough);
    let gelcoat = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(skin)
        .with_roughness(0.75)
        .with_roughness_map(rough)
        .with_clearcoat(0.3, 0.25)
        .with_double_sided(true);

    // The way in comes down from above and levels out before the lip.
    let wall = ROOM_A.1.1;
    let way_in = vec![
        Vec3::new(1.9, IN_Y + 2.3, wall + 4.6),
        Vec3::new(1.2, IN_Y + 1.25, wall + 3.3),
        Vec3::new(0.45, IN_Y + 0.35, wall + 1.9),
        Vec3::new(0.0, IN_Y, wall + 0.7),
        Vec3::new(0.0, IN_Y, wall - PROUD),
    ];
    // The way out drops away under the plunge room.
    let way_out = vec![
        MOUTH,
        MOUTH + Vec3::new(0.0, -0.06, -0.9),
        MOUTH + Vec3::new(0.0, -0.45, -2.1),
        MOUTH + Vec3::new(0.0, -1.25, -3.6),
    ];
    // What is seen of a tube ends at its lip, and what is round it inside the wall.
    let ending = |z: f32| {
        let mut path = way_in.clone();
        if let Some(last) = path.last_mut() {
            last.z = z;
        }
        path
    };
    // No probe sees into the tube behind the wall of the pool.
    let lamp = LAMP;
    let glowing = ShaderMaterial::from_fragment(WAY_OUT_WGSL)
        .with_texture(0, skin)
        .with_uniform(0, [lamp.x, lamp.y, lamp.z, 0.0])
        .with_uniform(1, [MOUTH.x, MOUTH.y, MOUTH.z, 0.0])
        .with_double_sided(true);
    for (inside, outside, shader) in [
        (ending(wall - PROUD + ROLL), ending(wall + 0.02), None),
        (way_out.clone(), way_out.clone(), Some(glowing)),
    ] {
        let inside = CatmullRomCurve3::new(inside);
        let outside = CatmullRomCurve3::new(outside);
        let tube = Geometry::custom(bore(&inside, BORE, FACETS, true));
        let tube = match shader {
            Some(shader) => Mesh::from_shader(tube, shader),
            None => Mesh::new(tube, gelcoat),
        };
        let tube = baths.scene.add(tube.with_name("tube"));
        baths.probe_lit.push(tube);
        let sleeve = baths.scene.add(
            Mesh::new(
                Geometry::custom(bore(&outside, BORE + 0.05, 32, false)),
                StandardMaterial::from_hex(0x0a0c08).with_roughness(1.0),
            )
            .with_name("tube-sleeve"),
        );
        baths.probe_lit.push(sleeve);
    }
    for (at, way) in [
        (way_in[0], way_in[0] - way_in[1]),
        (way_out[3], way_out[3] - way_out[2]),
    ] {
        let plug = baths.scene.add(
            Mesh::new(
                CylinderGeometry::new(BORE + 0.1, BORE + 0.1, 0.05, 48),
                StandardMaterial::from_hex(0x000000).with_roughness(1.0),
            )
            .with_name("tube-plug")
            .with_position(at)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y))),
        );
        baths.probe_lit.push(plug);
    }
    let [coming, going] = lips(baths.mats.paint);
    lip(
        baths,
        Vec3::new(0.0, IN_Y, wall),
        Vec3::NEG_Z,
        (PROUD - ROLL, PROUD),
        (coming, baths.mats.steel),
    );
    let steel = baths
        .mats
        .paint
        .with_color_hex(0x8f928a)
        .with_emissive(0.15);
    lip(baths, MOUTH, Vec3::Z, (0.0, 0.07), (going, glow(steel)));
    slot(baths);
    // Nobody climbs back up the one they came by.
    baths.solid(
        Vec3::new(-0.95, 0.0, wall - 0.27),
        Vec3::new(0.95, 2.2, wall + 0.1),
    );
    // Light from further up the tube, as it is on the ride.
    baths.baked.points.push(PointLight::new(
        Vec3::new(0.6, IN_Y + 0.7, wall + 2.2),
        0xf2e6a4,
        1.4,
        5.0,
    ));
    baths.baked.points.push(PointLight::new(
        MOUTH + Vec3::new(0.2, 0.25, -1.5),
        0xf2e6a4,
        5.0,
        4.0,
    ));
    Ok((
        Gate::Chute(Chute::new(way_in).with_turn(-2.0)),
        Gate::Chute(Chute::new(way_out).with_turn(2.0)),
    ))
}
