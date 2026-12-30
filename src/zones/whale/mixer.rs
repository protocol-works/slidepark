//! The tip-up mixer by the site table. Nobody washed it out: cement has run down its drum, the
//! lip is thick with it, and a push sets going what is still in there.

mod load;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet, smooth};
use super::shell::towards;
use super::{Set, pipes};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::zone::{BuildResult, Collider};

/// Where it stands and which way it is turned.
pub const MIXER: Vec3 = Vec3::new(4.9, 0.0, 6.6);
pub const YAW: f32 = -0.9;
/// How long a push keeps its drum going, and how many times round.
pub const SPIN: (f32, f32) = (9.0, 5.0);
/// How far the drum is tipped out of the upright.
const TIP: f32 = 0.85;

/// How the drum lies on its yoke: it is modelled along Y, its mouth tipped towards the table.
pub fn tipped() -> Quat {
    Quat::from_rotation_y(YAW) * Quat::from_rotation_z(-TIP)
}

/// The middle of the drum.
pub fn centre() -> Vec3 {
    MIXER + Quat::from_rotation_y(YAW) * Vec3::new(0.10, 0.92, 0.0)
}

/// The drum's outside, from the middle of its bottom to its mouth: `(radius, height)`.
const DRUM: [(f32, f32); 8] = [
    (0.0, -0.300),
    (0.100, -0.300),
    (0.270, -0.235),
    (0.335, -0.130),
    (0.345, -0.020),
    (0.335, 0.060),
    (0.252, 0.315),
    (0.246, 0.335),
];
/// How thick its sheet is, with what has set on the inside of it.
const SKIN: f32 = 0.014;
/// How high the slurry stands on the drum's axis while that is at rest.
const LEVEL: f32 = -0.035;

/// The radius of the inside at `y` along the drum.
fn inside(y: f32) -> f32 {
    DRUM.windows(2).find(|w| y <= w[1].1).map_or(0.23, |w| {
        let k = ((y - w[0].1) / (w[1].1 - w[0].1).max(1e-4)).clamp(0.0, 1.0);
        w[0].0 + (w[1].0 - w[0].0) * k - SKIN
    })
}

/// The drum with everything that turns with it, its middle, and the axis it turns about.
pub struct Drum {
    pub nodes: Vec<NodeId>,
    pub at: Vec3,
    pub axis: Vec3,
}

/// Builds it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<Drum> {
    frame(set);
    let (tip, at) = (tipped(), centre());
    let enamel = set
        .ctx
        .texture(&mut set.scene, "drum.jpg", TexKind::Color)?;
    let enamel = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(enamel)
        .with_roughness(0.46)
        .with_rim(0.0)
        .with_clearcoat(0.35, 0.3);
    let cement = set
        .mats
        .formed
        .with_color_hex(0xc9c4b8)
        .with_uv_scale(2.4, 2.4);
    let mut nodes = Vec::new();
    let looks = [
        (shell(), enamel, "mixer-drum", true),
        (
            lining(),
            cement.with_color_hex(0xaca798).with_double_sided(true),
            "mixer-inside",
            false,
        ),
        (gear(), set.mats.rust, "mixer-teeth", false),
        (
            stripes(),
            set.mats.fibre.with_color_hex(0xe9e4d6),
            "mixer-stripe",
            false,
        ),
        (crust(), cement, "mixer-crust", false),
    ];
    for (mesh, look, name, shadow) in looks {
        let node = set.scene.add(
            Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_position(at)
                .with_rotation(tip)
                .with_cast_shadow(shadow),
        );
        set.probe_lit.push(node);
        nodes.push(node);
    }
    load::build(set, nodes[0], tip, at);
    set.colliders.push(Collider::cuboid_yaw(
        MIXER + Vec3::Y * 0.6,
        Vec3::new(1.0, 1.2, 0.78),
        YAW,
    ));
    Ok(Drum {
        nodes,
        at,
        axis: tip * Vec3::Y,
    })
}

/// What it stands on: bent tube on two wheels, the engine in its box, the yoke and the wheel one
/// tips it with.
fn frame(set: &mut Set<'_, '_>) {
    let yaw = Quat::from_rotation_y(YAW);
    let at = |x: f32, y: f32, z: f32| MIXER + yaw * Vec3::new(x, y, z);
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        frame.bent(
            &[
                at(0.52, 0.02, side * 0.30),
                at(0.40, 0.45, side * 0.24),
                at(0.10, 0.62, side * 0.20),
                at(-0.28, 0.45, side * 0.24),
                at(-0.36, 0.22, side * 0.26),
            ],
            0.019,
            12,
        );
        frame.bent(
            &[
                at(0.10, 0.62, side * 0.30),
                at(0.12, 0.64, side * 0.40),
                at(0.12, 0.92, side * 0.415),
            ],
            0.022,
            12,
        );
    }
    frame
        .rod(at(-0.36, 0.22, -0.36), at(-0.36, 0.22, 0.36), 0.016, 12)
        .rod(at(0.52, 0.03, -0.32), at(0.52, 0.03, 0.32), 0.019, 12)
        .rod(at(0.10, 0.62, -0.30), at(0.10, 0.62, 0.30), 0.022, 12);
    let hand = at(0.12, 0.92, 0.50);
    frame.ring(hand, yaw * Vec3::Z, 0.17, 0.011);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        frame.rod(
            hand,
            hand + yaw * (Vec3::new(a.cos(), a.sin(), 0.0) * 0.17),
            0.007,
            8,
        );
    }
    frame.rod(at(0.12, 0.92, 0.40), at(0.12, 0.92, 0.53), 0.016, 12);
    let mut painted = Batch::new();
    painted.parts(frame);
    painted.block(
        Vec3::new(0.34, 0.30, 0.26),
        0.02,
        at(-0.30, 0.70, -0.02),
        yaw,
    );
    for k in 0..5 {
        painted.block(
            Vec3::new(0.012, 0.02, 0.18),
            0.003,
            at(-0.475, 0.62 + 0.035 * k as f32, -0.02),
            yaw,
        );
    }
    let (mut tyres, mut hubs) = (Parts::new(), Parts::new());
    for side in [-1.0_f32, 1.0] {
        let hub = at(-0.36, 0.22, side * 0.36);
        tyres.ring(hub, yaw * Vec3::Z, 0.165, 0.052);
        for (half, r) in [(0.03_f32, 0.12_f32), (0.045, 0.03)] {
            hubs.rod(
                hub - yaw * Vec3::Z * half,
                hub + yaw * Vec3::Z * half,
                r,
                20,
            );
        }
        // Rubber foot caps on the front stand leg.
        tyres.rod(
            at(0.52, 0.03, side * 0.31),
            at(0.52, 0.03, side * 0.355),
            0.025,
            10,
        );
    }
    // Engine housing micro-detail: recessed louvre backing, fuel cap, pull-starter & exhaust.
    let mut rubber = Batch::new();
    rubber.parts(tyres);
    let mut engine = Batch::new();
    engine.cuboid(Vec3::new(0.006, 0.18, 0.19), at(-0.471, 0.69, -0.02), yaw);
    engine.rod(at(-0.24, 0.850, -0.06), at(-0.24, 0.878, -0.06), 0.028, 10);
    engine.rod(at(-0.30, 0.70, -0.150), at(-0.30, 0.70, -0.185), 0.068, 12);
    engine.rod(at(-0.30, 0.74, -0.195), at(-0.30, 0.74, -0.222), 0.010, 6);
    engine.rod(at(-0.33, 0.74, -0.222), at(-0.27, 0.74, -0.222), 0.011, 6);
    let mut exhaust = Batch::new();
    exhaust.cuboid(Vec3::new(0.11, 0.13, 0.065), at(-0.34, 0.73, 0.138), yaw);
    exhaust.rod(at(-0.34, 0.78, 0.145), at(-0.38, 0.86, 0.175), 0.016, 8);
    let mut hub = Batch::new();
    hub.parts(hubs);
    // Where it was shovelled into: what missed lies on the frame.
    let mut rng = Rng::new(83);
    let mut spilt = Batch::new();
    for _ in 0..14 {
        let p = at(0.10 + rng.jitter(0.05), 0.642, rng.jitter(0.27));
        let r = rng.range(0.010, 0.030);
        let mut lump = Parts::new();
        lump.add(
            &sphere_mesh(1.0, 5, 8),
            Mat4::from_scale_rotation_translation(Vec3::new(r, r * 0.45, r * 0.8), yaw, p),
        );
        spilt.parts(lump);
    }
    set.detail(painted, set.stuff.paint(0xb04a22), "mixer-frame");
    set.detail(rubber, set.stuff.matt(0x1a1b1c), "mixer-tyres");
    set.trim(engine, set.stuff.matt(0x1a1b1c), "mixer-engine");
    set.trim(exhaust, set.mats.rust, "mixer-exhaust");
    set.trim(hub, set.stuff.paint(0xd8cfb8), "mixer-hubs");
    set.trim(spilt, set.stuff.matt(0x9b978d), "mixer-spilt");
}

/// A surface turned about Y through `profile`, with the normals on its outside or its inside.
fn turned(
    profile: &[(f32, f32)],
    across: u32,
    along: u32,
    out: f32,
    shape: impl Fn(f32, f32, f32) -> f32,
    uv: impl Fn(f32, f32) -> [f32; 2],
) -> MeshData {
    let parts = (profile.len() - 1) as f32;
    let point = |u: f32, v: f32| {
        let k = (v * parts).min(parts - 1e-3);
        let (a, b) = (profile[k as usize], profile[k as usize + 1]);
        let y = a.1 + (b.1 - a.1) * k.fract();
        let r = shape(a.0 + (b.0 - a.0) * k.fract(), u * TAU, y);
        let (s, c) = (u * TAU).sin_cos();
        (Vec3::new(c * r, y, s * r), uv(u, v))
    };
    let mut mesh = sheet(across, along, point);
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        let n = Vec3::from(v.normal);
        let side = p.with_y(0.0).normalize_or(Vec3::Y * p.y.signum());
        if n.dot(side) * out < 0.0 {
            v.normal = (-n).to_array();
        }
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// The sheet steel: the picture goes round it twice. A few dents.
fn shell() -> MeshData {
    let dents = |r: f32, a: f32, y: f32| {
        let dent = |at: f32, h: f32, w: f32, deep: f32| {
            let d = ((a - at + PI).rem_euclid(TAU) - PI) * 0.33;
            deep * (-(d * d + (y - h).powi(2)) / (w * w)).exp()
        };
        r - dent(0.9, 0.03, 0.05, 0.010)
            - dent(3.7, -0.10, 0.04, 0.009)
            - dent(5.2, 0.16, 0.045, 0.008)
    };
    turned(&DRUM, 64, 28, 1.0, dents, |u, v| [u * 2.0, 0.02 + 0.80 * v])
}

/// Its inside, rough with what has set there, its blades and the rolled edge of its mouth.
fn lining() -> MeshData {
    let walls: Vec<(f32, f32)> = DRUM
        .iter()
        .map(|(r, y)| ((r - SKIN).max(0.0), *y + 0.004))
        .collect();
    let rough = |r: f32, a: f32, y: f32| {
        let set = 0.5 + 0.5 * (a * 4.0 + (y * 23.0).sin() * 1.3).sin() * (a * 9.0 - y * 31.0).cos();
        r - 0.012 * set * smooth(0.0, 0.10, r)
    };
    let mut inner = Batch::new();
    inner.add(
        &turned(&walls, 72, 28, -1.0, rough, |u, v| [u * 1.6, v * 0.7]),
        Mat4::IDENTITY,
    );
    inner.add(
        &kit::lathe(
            &[
                (0.244, 0.325),
                (0.262, 0.332),
                (0.264, 0.345),
                (0.252, 0.354),
                (0.236, 0.349),
                (0.232, 0.330),
            ],
            64,
        ),
        Mat4::IDENTITY,
    );
    blades(&mut inner);
    pipes::whole(inner)
}

/// The toothed ring it is driven by.
fn gear() -> MeshData {
    let mut teeth = Parts::new();
    for k in 0..48 {
        let a = k as f32 / 48.0 * TAU;
        let p = Vec3::new(a.cos() * 0.352, -0.05, a.sin() * 0.352);
        teeth.cuboid(Vec3::new(0.018, 0.034, 0.024), p, Quat::from_rotation_y(-a));
    }
    teeth.add(
        &kit::lathe(
            &[
                (0.342, -0.072),
                (0.352, -0.072),
                (0.352, -0.028),
                (0.342, -0.028),
            ],
            48,
        ),
        Mat4::IDENTITY,
    );
    teeth.mesh()
}

/// Two bars somebody painted on it, to count its turns by.
fn stripes() -> MeshData {
    let mut bars = Batch::new();
    for (from, wide, low, high) in [
        (0.35_f32, 0.30_f32, 0.02_f32, 0.29_f32),
        (3.30, 0.17, 0.05, 0.22),
    ] {
        let bar = |u: f32, v: f32| {
            let y = low + (high - low) * v;
            let ragged = 0.018 * (y * 61.0 + from).sin() * (y * 143.0).cos();
            let a = from + wide * u + ragged;
            let r = inside(y) + SKIN + 0.0018;
            (
                Vec3::new(a.cos() * r, y, a.sin() * r),
                [u * 0.09 + from, v * 0.25],
            )
        };
        let mut bar = sheet(6, 12, bar);
        for v in &mut bar.vertices {
            let p = Vec3::from(v.pos).with_y(0.0).normalize_or(Vec3::X);
            v.normal = (p + Vec3::Y * 0.3).normalize().to_array();
        }
        kit::fix_winding(&mut bar);
        bars.add(&bar, Mat4::IDENTITY);
    }
    pipes::whole(bars)
}

/// What ran out over the lip and set: a thick uneven collar with tongues down the outside, lumps
/// where it was knocked with a shovel. Where there is none it is under the paint.
fn crust() -> MeshData {
    // Tongues: where, how wide, how far down.
    const RUNS: [(f32, f32, f32); 9] = [
        (0.1, 0.10, 0.26),
        (0.95, 0.16, 0.17),
        (1.5, 0.08, 0.31),
        (2.2, 0.20, 0.12),
        (2.95, 0.09, 0.23),
        (3.9, 0.13, 0.33),
        (4.4, 0.07, 0.15),
        (4.95, 0.17, 0.28),
        (5.75, 0.10, 0.19),
    ];
    let deep = |a: f32, down: f32| {
        // How thick it is, `down` metres from the lip.
        let collar = 0.016 * smooth(0.055, 0.010, down) * (0.75 + 0.25 * (a * 7.0).sin());
        let tongue = RUNS.iter().fold(0.0_f32, |most, (at, wide, long)| {
            let d = ((a - at + PI).rem_euclid(TAU) - PI).abs();
            let narrow = wide * (0.45 + 0.55 * smooth(*long, 0.0, down));
            let end = smooth(*long, *long - 0.05, down);
            let bead = 1.0 + 0.7 * smooth(0.07, 0.02, (*long - 0.04 - down).abs());
            most.max(0.0125 * smooth(narrow, narrow * 0.35, d) * end * bead)
        });
        let grain = 0.0016 * ((a * 37.0 + down * 60.0).sin() * (a * 23.0 - down * 83.0).cos());
        collar.max(tongue) + grain - 0.0035
    };
    let mut all = Batch::new();
    let outer = |u: f32, v: f32| {
        let a = u * TAU;
        let down = 0.36 * v;
        let y = 0.338 - down * 0.93;
        let r = inside(y.min(0.333)) + SKIN + deep(a, down) + 0.012 * smooth(0.03, 0.0, down);
        (Vec3::new(a.cos() * r, y, a.sin() * r), [a * 0.30, down])
    };
    let mut outer = sheet(126, 16, outer);
    for v in &mut outer.vertices {
        let side = Vec3::from(v.pos).with_y(0.0);
        if Vec3::from(v.normal).dot(side) < 0.0 {
            v.normal = (-Vec3::from(v.normal)).to_array();
        }
    }
    kit::fix_winding(&mut outer);
    all.add(&outer, Mat4::IDENTITY);
    // Over the lip and a hand down inside.
    let over = |u: f32, v: f32| {
        let a = u * TAU;
        let b = v * PI;
        let fat =
            0.0165 + 0.006 * (a * 5.0 + 1.0).sin() * (a * 3.0).cos() + 0.002 * (a * 31.0).sin();
        let r = 0.248 + b.cos() * (fat + 0.004);
        let y = 0.342 + b.sin() * fat - 0.10 * smooth(0.75, 1.0, v);
        (Vec3::new(a.cos() * r, y, a.sin() * r), [a * 0.25, v * 0.09])
    };
    all.add(&towards(sheet(90, 8, over), Vec3::Y), Mat4::IDENTITY);
    let mut rng = Rng::new(19);
    let mut lumps = Parts::new();
    for _ in 0..22 {
        let a = rng.range(0.0, TAU);
        let y = rng.range(-0.02, 0.31);
        let r = inside(y) + SKIN;
        let size = rng.range(0.006, 0.017);
        lumps.add(
            &sphere_mesh(1.0, 4, 7),
            Mat4::from_scale_rotation_translation(
                Vec3::new(size * 0.5, size * 1.2, size),
                Quat::from_rotation_y(-a),
                Vec3::new(a.cos() * r, y, a.sin() * r),
            ),
        );
    }
    all.parts(lumps);
    pipes::whole(all)
}

/// Three blades inside, bent like ploughshares, caked along their feet.
fn blades(all: &mut Batch) {
    for k in 0..3 {
        let from = k as f32 / 3.0 * TAU;
        let blade = |u: f32, v: f32| {
            // Along the wall from the bottom towards the mouth, winding a little.
            let y = -0.20 + 0.44 * v;
            let a = from + 0.75 * v;
            let stands = 0.115 * smooth(0.0, 0.18, v) * smooth(1.0, 0.72, v);
            let r = inside(y) + 0.004 - stands * u;
            let curl = 0.30 * u * u;
            (
                Vec3::new((a + curl).cos() * r, y, (a + curl).sin() * r),
                [u * 0.12, v * 0.45],
            )
        };
        all.add(&sheet(4, 14, blade), Mat4::IDENTITY);
    }
}
