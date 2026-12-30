//! What is in the bath and goes round with it: lane ropes, a life ring, ladders, benches, the
//! clock, the names of its ends and the lamps. And what does not: the truss under the trough.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::to_cistern::stretch::{empty, patch};
use super::bath::{Bath, DECK, ENDS, HALF, PITCH, POOL, WATER};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// Where the clock stopped: hours and minutes.
const STOPPED: (f32, f32) = (4.0, 10.0);

/// Both lane ropes: the cable, and the floats, each a barrel with ribs. Returns one of them, and
/// where the white and the red ones are.
fn ropes(metal: &mut Batch, (from, to): (f32, f32)) -> (MeshData, [Vec<Mat4>; 2]) {
    const LONG: f32 = 0.115;
    let mut float = Parts::new();
    float.turned(
        &[
            (0.012, 0.0),
            (0.044, 0.004),
            (0.052, 0.016),
            (0.047, 0.026),
            (0.054, 0.04),
            (0.049, 0.053),
            (0.054, 0.067),
            (0.047, 0.081),
            (0.052, 0.091),
            (0.044, 0.103),
            (0.012, 0.107),
        ],
        12,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let [mut white, mut red] = [Vec::new(), Vec::new()];
    for z in [-1.07_f32, 1.07] {
        let count = ((to - from - 0.5) / LONG) as u32;
        for k in 0..count {
            let x = from + 0.25 + k as f32 * LONG;
            let bob = 0.006 * (x * 1.9 + z).sin() + 0.004 * (hash1(k, 81) - 0.5);
            let tilt = 0.05 * (x * 1.9 + z).cos();
            let place = Mat4::from_rotation_translation(
                Quat::from_rotation_z(tilt - FRAC_PI_2) * Quat::from_rotation_y(k as f32 * 2.4),
                Vec3::new(x, WATER + 0.016 + bob, z + 0.012 * (x * 0.6).sin()),
            );
            // Red for the last five metres at either end, as at any bath, and by turns between.
            let edge = (x - from).min(to - x);
            let coloured = edge < 5.0 || (k / 6) % 2 == 0;
            if coloured { &mut red } else { &mut white }.push(place);
        }
        for (x, way) in [(from, 1.0), (to, -1.0)] {
            let eye = Vec3::new(x, WATER + 0.1, z);
            metal.rod(eye, Vec3::new(x + way * 0.27, WATER + 0.02, z), 0.005, 6);
            let mut plate = Parts::new();
            plate
                .block(
                    Vec3::new(0.012, 0.1, 0.07),
                    0.004,
                    eye + Vec3::X * (way * 0.008),
                    Quat::IDENTITY,
                )
                .ring(eye + Vec3::X * (way * 0.025), Vec3::Z, 0.02, 0.005);
            metal.append(&plate.mesh(), Mat4::IDENTITY);
        }
    }
    (float.mesh(), [white, red])
}

/// A life ring lying on the water: four white quarters, four bands, and its line.
fn life_ring(white: &mut Batch, red: &mut Batch, rope: &mut Batch, at: Vec3, yaw: f32) {
    let place = Mat4::from_rotation_translation(
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(0.03),
        at,
    );
    let (wide, thick) = (0.29, 0.085);
    let arc = |from: f32, to: f32, swell: f32| {
        let mut mesh = empty();
        patch(&mut mesh, (14, 16), |a, b| {
            let (sin, cos) = (from + (to - from) * a).sin_cos();
            let (up, out) = (b * TAU).sin_cos();
            let spoke = Vec3::new(cos, 0.0, sin);
            let n = spoke * out + Vec3::Y * up * 1.25;
            let p = spoke * (wide + (thick + swell) * out) + Vec3::Y * ((thick + swell) * 0.8 * up);
            (p, n, [(from + (to - from) * a) * wide, b * 0.5])
        });
        mesh
    };
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2 + 0.3;
        red.append(&arc(a, a + 0.42, 0.003), place);
        white.append(&arc(a + 0.42, a + FRAC_PI_2, 0.0), place);
        let line: Vec<Vec3> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                let (sin, cos) = (a + 0.21 + t * FRAC_PI_2).sin_cos();
                let sag = (t * PI).sin();
                Vec3::new(cos, 0.0, sin) * (wide + thick + 0.006 + 0.05 * sag)
                    + Vec3::Y * (0.02 * (t * 7.0 + a).sin() * sag)
            })
            .collect();
        let mut cord = Parts::new();
        cord.bent(&line, 0.006, 6);
        rope.append(&cord.mesh(), place);
    }
}

/// A ladder over the pool's edge at `x` on the side `side`.
fn ladder(chrome: &mut Batch, x: f32, side: f32) {
    let mut parts = Parts::new();
    for off in [-0.25_f32, 0.25] {
        let p = |out: f32, y: f32| Vec3::new(x + off, y, side * (POOL + out));
        parts.bent(
            &[
                p(0.62, DECK + 0.0),
                p(0.62, DECK + 0.35),
                p(0.56, DECK + 0.62),
                p(0.36, DECK + 0.74),
                p(0.1, DECK + 0.72),
                p(-0.1, DECK + 0.55),
                p(-0.15, DECK + 0.2),
                p(-0.15, WATER - 0.75),
            ],
            0.021,
            12,
        );
        parts.turned(
            &[
                (0.0, 0.0),
                (0.052, 0.0),
                (0.052, 0.006),
                (0.034, 0.018),
                (0.022, 0.022),
                (0.0, 0.022),
            ],
            18,
            p(0.62, DECK),
            Quat::IDENTITY,
        );
    }
    for k in 0..4 {
        let y = WATER + 0.02 - 0.24 * k as f32;
        parts.block(
            Vec3::new(0.5, 0.026, 0.085),
            0.008,
            Vec3::new(x, y, side * (POOL - 0.15)),
            Quat::IDENTITY,
        );
    }
    chrome.append(&parts.mesh(), Mat4::IDENTITY);
}

/// A slatted bench against the wall, its middle at `x`.
fn bench(wood: &mut Batch, iron: &mut Batch, x: f32, side: f32) {
    let long = 1.9;
    let mut slats = Parts::new();
    let mut legs = Parts::new();
    let at = |off: f32, y: f32, back: f32| Vec3::new(x + off, DECK + y, side * (HALF - back));
    for k in 0..4 {
        slats.block(
            Vec3::new(long, 0.028, 0.082),
            0.008,
            at(0.0, 0.45, 0.17 + 0.096 * k as f32),
            Quat::IDENTITY,
        );
    }
    for k in 0..2 {
        slats.block(
            Vec3::new(long, 0.09, 0.024),
            0.008,
            at(0.0, 0.66 + 0.13 * k as f32, 0.085 - 0.018 * k as f32),
            Quat::from_rotation_x(side * 0.14),
        );
    }
    for off in [-0.72, 0.72] {
        legs.bent(
            &[
                at(off, 0.0, 0.5),
                at(off, 0.22, 0.455),
                at(off, 0.41, 0.46),
                at(off, 0.43, 0.3),
                at(off, 0.43, 0.14),
                at(off, 0.55, 0.1),
                at(off, 0.84, 0.055),
            ],
            0.015,
            8,
        )
        .bent(
            &[at(off, 0.0, 0.1), at(off, 0.2, 0.15), at(off, 0.42, 0.16)],
            0.015,
            8,
        );
        for back in [0.5, 0.1] {
            legs.turned(
                &[(0.0, 0.0), (0.034, 0.0), (0.03, 0.012), (0.015, 0.016)],
                12,
                at(off, 0.0, back),
                Quat::IDENTITY,
            );
        }
    }
    wood.append(&slats.mesh(), Mat4::IDENTITY);
    iron.append(&legs.mesh(), Mat4::IDENTITY);
}

/// An opal globe on a bracket at `wall`, which faces `out`. Returns the middle of the globe.
fn lamp(opal: &mut Batch, brass: &mut Batch, wall: Vec3, out: Vec3) -> Vec3 {
    let globe = wall + out * 0.2 + Vec3::Y * 0.16;
    let mut arm = Parts::new();
    arm.turned(
        &[
            (0.0, 0.0),
            (0.06, 0.0),
            (0.06, 0.008),
            (0.046, 0.02),
            (0.018, 0.03),
            (0.0, 0.03),
        ],
        22,
        wall,
        Quat::from_rotation_arc(Vec3::Y, out),
    )
    .bent(
        &[
            wall + out * 0.02,
            wall + out * 0.13 - Vec3::Y * 0.035,
            wall + out * 0.195,
            wall + out * 0.2 + Vec3::Y * 0.05,
        ],
        0.0095,
        10,
    )
    .turned(
        &[
            (0.0, 0.0),
            (0.03, 0.0),
            (0.048, 0.016),
            (0.05, 0.03),
            (0.0, 0.03),
        ],
        22,
        globe - Vec3::Y * 0.112,
        Quat::IDENTITY,
    )
    .rod(
        wall + out * 0.014 + Vec3::Y * 0.05,
        wall + out * 0.014 + Vec3::Y * 0.92,
        0.008,
        8,
    )
    .ring(wall + out * 0.014 + Vec3::Y * 0.45, Vec3::Y, 0.013, 0.005);
    brass.append(&arm.mesh(), Mat4::IDENTITY);
    let mut glass = Parts::new();
    glass.egg(Vec3::splat(0.095), globe, Quat::IDENTITY);
    opal.append(&glass.mesh(), Mat4::IDENTITY);
    globe
}

/// What is on the wall at the deep end, which is at `x`: its name under the hole, the clock to
/// the left of it and the rules of the house to the right.
struct Gable {
    name: MeshData,
    dial: MeshData,
    case: MeshData,
    hands: MeshData,
    rules: MeshData,
}

fn gable(x: f32) -> Gable {
    // The bather sees `+Z` on the right.
    let (right, n) = (Vec3::Z, Vec3::NEG_X);
    let on = |off: f32, y: f32, z: f32| Vec3::new(x - off, y, z);
    let mut name = Parts::new();
    name.card(
        on(0.022, -1.655, 0.0),
        right * 2.95,
        Vec3::Y * 0.416,
        [0.004, 0.508, 0.996, 0.994],
    );
    let mut rules = Parts::new();
    rules.card(
        on(0.016, 0.0, 2.75),
        right * 0.94,
        Vec3::Y * 0.65,
        [0.5035, 0.3575, 0.998, 0.697],
    );
    let clock = on(0.07, -0.12, -2.75);
    let mut dial = Parts::new();
    dial.dial(
        clock,
        right * 0.38,
        Vec3::Y * 0.38,
        0.0,
        [0.015, 0.015, 0.985, 0.985],
    );
    let turn = Quat::from_rotation_arc(Vec3::Y, n);
    let mut case = Parts::new();
    case.turned(
        &[
            (0.0, 0.0),
            (0.425, 0.0),
            (0.438, 0.02),
            (0.438, 0.07),
            (0.424, 0.094),
            (0.402, 0.1),
            (0.386, 0.09),
            (0.38, 0.074),
            (0.38, 0.06),
        ],
        56,
        clock - n * 0.068,
        turn,
    );
    let mut hands = Parts::new();
    for (angle, long, broad, lift) in [
        (
            (STOPPED.0 + STOPPED.1 / 60.0) / 12.0 * TAU,
            0.2,
            0.026,
            0.006,
        ),
        (STOPPED.1 / 60.0 * TAU, 0.3, 0.017, 0.012),
    ] {
        let (sin, cos) = angle.sin_cos();
        let way = right * sin + Vec3::Y * cos;
        let points = [clock + n * lift - way * 0.05, clock + n * lift + way * long];
        hands.strap(&points, n.cross(way), broad, 0.003);
    }
    hands.turned(
        &[(0.0, 0.0), (0.02, 0.0), (0.016, 0.016), (0.0, 0.018)],
        16,
        clock + n * 0.004,
        turn,
    );
    Gable {
        name: name.mesh(),
        dial: dial.mesh(),
        case: case.mesh(),
        hands: hands.mesh(),
        rules: rules.mesh(),
    }
}

/// The truss that carries the trough from one end wall to the other, below its rim: two tubes,
/// struts, and a cradle at every node.
fn truss(steel: &mut Batch, rail: &Rail, (from, to): (f32, f32)) {
    const NODE: f32 = 1.5;
    let count = ((to - from) / NODE) as u32;
    let at = |s: f32, side: f32, down: f32| {
        let (_, right, up) = rail.level_frame(s);
        rail.position(s) + right * side - up * down
    };
    for k in 0..count {
        let (a, b) = (from + k as f32 * NODE, from + (k + 1) as f32 * NODE);
        for side in [-1.0, 1.0] {
            steel.rod(at(a, side * 0.62, 1.0), at(b, side * 0.62, 1.0), 0.034, 10);
            let (p, q) = if k % 2 == 0 { (a, b) } else { (b, a) };
            steel.rod(at(p, side * 0.62, 1.0), at(q, 0.0, 1.42), 0.017, 8);
        }
        steel.rod(at(a, 0.0, 1.42), at(b, 0.0, 1.42), 0.034, 10);
        steel.rod(at(a, -0.62, 1.0), at(a, 0.62, 1.0), 0.02, 8);
        let mut cradle = Parts::new();
        let (tangent, _, _) = rail.level_frame(a);
        let line: Vec<Vec3> = (0..=16)
            .map(|i| {
                let angle = 1.42 * (i as f32 / 8.0 - 1.0);
                at(a, angle.sin() * 1.03, angle.cos() * 1.03)
            })
            .collect();
        cradle.strap(&line, tangent, 0.06, 0.01);
        steel.append(&cradle.mesh(), Mat4::IDENTITY);
    }
}

/// Fits the bath out and returns where its lamps are. `open` is where the trough has no roof, as
/// distances along `rail`.
pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    bath: &Bath,
    rail: &Rail,
    open: (f32, f32),
) -> BuildResult<Vec<Vec3>> {
    let [
        mut white,
        mut red,
        mut rope,
        mut chrome,
        mut wood,
        mut iron,
        mut opal,
        mut brass,
    ] = std::array::from_fn(|_| Batch::new());
    let long = bath.length;
    let (float, floats) = ropes(&mut chrome, bath.pool());
    life_ring(
        &mut white,
        &mut red,
        &mut rope,
        Vec3::new(long * 0.475, WATER + 0.035, -0.28),
        0.5,
    );
    life_ring(
        &mut white,
        &mut red,
        &mut rope,
        Vec3::new(long * 0.86, WATER + 0.035, 1.9),
        1.9,
    );
    for (x, side) in [
        (0.2, 1.0),
        (0.2, -1.0),
        (0.52, -1.0),
        (0.8, 1.0),
        (0.8, -1.0),
    ] {
        ladder(&mut chrome, long * x, side);
    }
    let count = (long / PITCH) as u32;
    let mut globes = Vec::new();
    for k in 1..count {
        let x = k as f32 * PITCH;
        for side in [-1.0_f32, 1.0] {
            if k % 2 == 1 {
                globes.push(lamp(
                    &mut opal,
                    &mut brass,
                    Vec3::new(x, 0.72, side * HALF),
                    Vec3::NEG_Z * side,
                ));
            }
            if (k % 2 == 0) == (side > 0.0) {
                bench(&mut wood, &mut iron, x + PITCH * 0.5, side);
            }
        }
    }
    for side in [-1.0_f32, 1.0] {
        let wall = Vec3::new(long - ENDS, -0.4, side * 1.72);
        globes.push(lamp(&mut opal, &mut brass, wall, Vec3::NEG_X));
    }
    let gable = gable(long - ENDS);
    brass.append(&gable.case, Mat4::IDENTITY);

    let mut map = |file: &str, kind| -> BuildResult<TextureId> {
        let texture = ctx.assets.texture(file, kind)?;
        Ok(register(scene, &texture))
    };
    let dial = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(map("links/baths_clock_albedo.jpg", TexKind::Color)?)
        .with_roughness(0.3)
        .with_clearcoat(0.8, 0.06);
    let names = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(map("deep-end/names_albedo.jpg", TexKind::Color)?)
        .with_roughness(1.0)
        .with_roughness_map(map("deep-end/names_roughness.jpg", TexKind::Data)?);
    let rules = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(map("deep-end/signs_albedo.jpg", TexKind::Color)?)
        .with_roughness(0.45)
        .with_clearcoat(0.4, 0.12);
    let mut made = |dir: &str, name: &str, tile: f32| ctx.assets.material(scene, dir, name, tile);
    let paint = made("links", "tube_paint", 0.7)?;
    let plank = made("links", "wood_planks", 1.1)?.with_color_hex(0xd8b184);
    let gilt = made("links", "tram_brass", 0.6)?.with_metallic(0.75);
    let rust = made("links", "rust_steel", 0.9)?
        .with_normal_scale(0.4)
        .with_metallic(0.3);
    let bright = StandardMaterial::from_hex(0xc9d2d0)
        .with_metallic(0.55)
        .with_roughness(0.28);
    let float = Geometry::custom(float);
    let pale = paint.with_color_hex(0xf3f1e6);
    let deep = paint.with_color_hex(0xc2452f).with_clearcoat(0.35, 0.3);
    for (places, material) in floats.into_iter().zip([pale, deep]) {
        bath.put_copies(scene, &float, places, material, "outside-bath-floats");
    }
    for (batch, material, name) in [
        (white, pale, "outside-bath-floats"),
        (red, deep, "outside-bath-floats"),
        (rope, paint.with_color_hex(0xd9cfae), "outside-bath-cord"),
        (chrome, bright, "outside-bath-chrome"),
        (wood, plank, "outside-bath-bench"),
        (iron, paint.with_color_hex(0x2e6a5c), "outside-bath-bench"),
        (brass, gilt, "outside-bath-brass"),
        (
            opal,
            StandardMaterial::from_hex(0xffe2b4)
                .with_roughness(0.25)
                .with_emissive(1.9),
            "outside-bath-globe",
        ),
    ] {
        bath.put(scene, batch.finish(), material, name);
    }
    let hands = StandardMaterial::from_hex(0x20304e).with_roughness(0.5);
    for (mesh, material, name) in [
        (gable.hands, hands, "outside-bath-hands"),
        (gable.dial, dial, "outside-bath-clock"),
        (gable.name, names, "outside-bath-name"),
        (gable.rules, rules, "outside-bath-rules"),
    ] {
        bath.put(scene, vec![mesh], material, name);
    }

    let mut steel = Batch::new();
    truss(&mut steel, rail, open);
    for mesh in steel.finish() {
        scene.add(
            Mesh::new(Geometry::custom(mesh), rust)
                .with_name("outside-truss")
                .with_cast_shadow(false),
        );
    }
    Ok(globes)
}
