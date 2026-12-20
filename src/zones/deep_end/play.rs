//! What can be worked and played with besides the valves: the tap and lockers that swing.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::fittings::{self, LOCKERS, LOOSE_DOORS};
use super::plumbing::{self, TAP};
use super::{Mats, loose};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Toy, Trigger};
use crate::interact::things::Stuff;

/// Adds the tap over the trough and its water.
pub(super) fn tap(scene: &mut Scene, mats: &Mats, game: &mut Gameplay) {
    let wall = plumbing::tap_wall();
    let turn = wall.rotation();
    let (u, v) = TAP;
    let pipe = wall.at(u, v + 0.055, 0.045);
    let mouth = wall.at(u, v - 0.035, 0.2);
    let mut body = Parts::new();
    body.bent(
        &[
            pipe,
            wall.at(u, v + 0.055, 0.09),
            wall.at(u, v + 0.05, 0.14),
            wall.at(u, v + 0.035, 0.18),
            wall.at(u, v + 0.005, 0.2),
            mouth,
        ],
        0.0145,
        16,
    );
    let round = turn * Quat::from_rotation_x(FRAC_PI_2);
    body.turned(
        &[
            (0.0, -0.006),
            (0.024, -0.004),
            (0.026, 0.0),
            (0.026, 0.022),
            (0.018, 0.026),
            (0.0, 0.026),
        ],
        24,
        pipe,
        round,
    );
    body.turned(
        &[
            (0.0175, -0.004),
            (0.0185, 0.0),
            (0.0185, 0.014),
            (0.0145, 0.017),
        ],
        20,
        mouth,
        Quat::IDENTITY,
    );
    let stem = wall.at(u, v + 0.058, 0.115);
    body.turned(
        &[
            (0.016, 0.0),
            (0.016, 0.016),
            (0.011, 0.02),
            (0.008, 0.03),
            (0.006, 0.048),
            (0.0, 0.048),
        ],
        20,
        stem,
        Quat::IDENTITY,
    );
    body.spawn(
        scene,
        mats.brass,
        "tap",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );

    let toy = game.toys.len();
    let cross = Pose3::new(stem + Vec3::Y * 0.05, Quat::IDENTITY);
    let mut handle = Parts::new();
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        handle.cone(Vec3::ZERO, d * 0.034, 0.0065, 0.005, 10);
        handle.egg(Vec3::splat(0.0078), d * 0.036, Quat::IDENTITY);
    }
    handle.turned(
        &[
            (0.0, -0.008),
            (0.011, -0.007),
            (0.012, 0.0),
            (0.009, 0.007),
            (0.0, 0.009),
        ],
        18,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let handle = handle.spawn(scene, mats.brass, "tap-handle", cross);
    game.effects.push(Effect::new(
        Trigger::Used(toy),
        0.0,
        EffectKind::Dial {
            toy,
            node: handle,
            base: Quat::IDENTITY,
            axis: Vec3::Y,
            angle: 2.4,
        },
    ));

    // The stream draws thinner as it falls, and breaks on the water in the trough.
    let length = mouth.y - plumbing::TROUGH_WATER;
    let mut stream = Parts::new();
    let profile: Vec<(f32, f32)> = (0..=14)
        .map(|k| {
            let fall = length * k as f32 / 14.0;
            let r = 0.0105 * (1.0 + fall / 0.055).powf(-0.25);
            (r * (1.0 + 0.06 * (fall * 70.0).sin()), -fall)
        })
        .rev()
        .collect();
    stream.turned(&profile, 14, Vec3::ZERO, Quat::IDENTITY);
    let water = StandardMaterial::from_hex(0xe4f6f0)
        .with_roughness(0.06)
        .with_rim(0.0)
        .with_clearcoat(1.0, 0.04)
        .with_blend_mode(BlendMode::Alpha)
        .with_opacity(0.42);
    let stream = stream.spawn(
        scene,
        water,
        "tap-stream",
        Pose3::new(mouth, Quat::IDENTITY),
    );
    game.effects.push(Effect::new(
        Trigger::Toy { toy, state: 1 },
        0.0,
        EffectKind::Show(stream),
    ));
    let rings = splash(
        scene,
        Vec3::new(mouth.x, plumbing::TROUGH_WATER + 0.003, mouth.z),
    );
    game.effects.push(Effect::new(
        Trigger::Toy { toy, state: 1 },
        0.0,
        EffectKind::Show(rings),
    ));
    game.toys.push(Toy {
        name: "tap",
        verb: "Turn",
        focus: stem,
        radius: 0.15,
        parts: vec![handle],
        states: 2,
        start: 0,
        wheel: None,
    });
}

const SPLASH_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = in.uv;
    let r = length(q);
    let t = scene.time.x;
    let a = atan2(q.y, q.x);
    let rings = sin(r * 210.0 - t * 34.0 + 0.6 * sin(a * 3.0 + t * 5.0)) * exp(-r * 15.0);
    let boil = smoothstep(0.034, 0.010, r + 0.006 * sin(a * 7.0 + t * 21.0) + 0.005 * sin(a * 4.0 - t * 27.0));
    let bright = max(rings, 0.0) * 0.55 + boil * 0.6;
    let fade = 1.0 - smoothstep(0.10, 0.16, r);
    return vec4<f32>(vec3<f32>(0.62, 0.74, 0.68) * bright * fade * 0.55, 1.0);
}
"#;

/// The rings where a stream falls on still water.
fn splash(scene: &mut Scene, at: Vec3) -> NodeId {
    use relic::core::Vertex;
    const R: f32 = 0.13;
    let corner = |x: f32, z: f32| Vertex::new([x, 0.0, z], [0.0, 1.0, 0.0], [x, z]);
    let mesh = MeshData::new(
        vec![corner(-R, R), corner(R, R), corner(R, -R), corner(-R, -R)],
        vec![0, 1, 2, 0, 2, 3],
    );
    scene.add(
        Mesh::from_shader(
            Geometry::custom(mesh),
            ShaderMaterial::from_fragment(SPLASH_WGSL).additive(),
        )
        .with_name("tap-rings")
        .with_position(at)
        .with_cast_shadow(false),
    )
}

/// Adds the lockers whose doors swing, and what was left in them.
pub(super) fn lockers(scene: &mut Scene, mats: &Mats, stuff: &Stuff, game: &mut Gameplay) {
    let wall = fittings::locker_wall();
    let base = wall.rotation();
    for (k, ajar) in LOOSE_DOORS.into_iter().zip([1_u8, 0, 0]) {
        let toy = game.toys.len();
        let at = Pose3::new(fittings::hinge(&LOCKERS, k), base);
        let (leaf, metal, number) = fittings::door(&LOCKERS, k);
        let (fresh, ..) = fittings::door(&LOCKERS, k);
        let fresh = fresh.spawn(scene, stuff.paint(0x78bfa5), "locker-door", at);
        let leaf = leaf.spawn(scene, mats.green, "locker-door", at);
        for (node, year) in [(leaf, Trigger::Now), (fresh, Trigger::Then)] {
            game.effects
                .push(Effect::new(year, 0.0, EffectKind::Show(node)));
        }
        let parts = vec![
            leaf,
            fresh,
            metal.spawn(scene, mats.steel, "locker-door-metal", at),
            number.spawn(scene, mats.signs, "locker-door-metal", at),
        ];
        for node in &parts {
            game.effects.push(Effect::new(
                Trigger::Toy { toy, state: 1 },
                0.75,
                EffectKind::Turn {
                    node: *node,
                    base,
                    axis: Vec3::Y,
                    angle: -1.85,
                },
            ));
        }
        let middle = at.position + base * Vec3::new(LOCKERS.wide * 0.5, 0.85, 0.0);
        game.toys.push(Toy {
            name: if k == LOOSE_DOORS[2] {
                "locker 48"
            } else {
                "locker"
            },
            verb: "Open",
            focus: middle,
            radius: 0.2,
            parts,
            states: 2,
            start: ajar,
            wheel: None,
        });
    }
    // A towel on a hook in one, and a pair of sandals in the next.
    let inside =
        |k: usize, v: f32, n: f32| wall.at(LOCKERS.from + (k as f32 + 0.5) * LOCKERS.wide, v, n);
    let hook = inside(LOOSE_DOORS[0], LOCKERS.top - 0.43, 0.1);
    let towel = towel(hook, wall.u, wall.n, 0.2, 0.78);
    towel.spawn(
        scene,
        stuff.matt(0xb78a5c).with_double_sided(true),
        "towel",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
    let mut shoes = Parts::new();
    let floor = inside(LOOSE_DOORS[1], LOCKERS.foot + 0.016, 0.28);
    sandals(&mut shoes, floor, base * Quat::from_rotation_y(0.15), 0.058);
    shoes.spawn(
        scene,
        stuff.matt(0x5d4630),
        "sandals",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    );
}

/// Cloth gathered on a hook at `at`, hanging `long` and spreading to `wide`.
pub(super) fn towel(at: Vec3, side: Vec3, out: Vec3, wide: f32, long: f32) -> Parts {
    use relic::core::Vertex;
    const ACROSS: u16 = 28;
    const DOWN: u16 = 16;
    let point = |i: u16, j: u16| {
        let s = f32::from(i) / f32::from(ACROSS) * 2.0 - 1.0;
        let t = f32::from(j) / f32::from(DOWN);
        let spread = 0.12 + 0.88 * (t * 2.6).min(1.0).sqrt();
        let fold = (s * 8.5 + 0.8 * t).sin() * 0.022 * (1.0 - 0.35 * t) + (s * 3.1).cos() * 0.018;
        let hem = 0.03 * (s * 2.0 + 0.4).sin();
        at + side * (s * wide * 0.5 * spread) - Vec3::Y * (t * (long + hem) - 0.01)
            + out * (fold + 0.012)
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=DOWN {
        for i in 0..=ACROSS {
            let (l, r) = (point(i.saturating_sub(1), j), point((i + 1).min(ACROSS), j));
            let (a, b) = (point(i, j.saturating_sub(1)), point(i, (j + 1).min(DOWN)));
            let n = (r - l).cross(a - b).normalize_or(out);
            let uv = [f32::from(i) * 0.02, f32::from(j) * 0.05];
            mesh.vertices
                .push(Vertex::new(point(i, j).to_array(), n.to_array(), uv));
        }
    }
    let row = ACROSS + 1;
    for j in 0..DOWN {
        for i in 0..ACROSS {
            let a = j * row + i;
            mesh.indices
                .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    let mut parts = Parts::new();
    parts.add(&mesh, Mat4::IDENTITY);
    parts
}

/// A pair of sandals side by side, `apart` from the middle.
pub(super) fn sandals(parts: &mut Parts, at: Vec3, turn: Quat, apart: f32) {
    for s in [-1.0_f32, 1.0] {
        let put = |p: Vec3| at + turn * (p + Vec3::X * (s * apart));
        let heel = [
            (0.0, 0.0),
            (0.033, 0.0),
            (0.035, 0.004),
            (0.033, 0.016),
            (0.0, 0.016),
        ];
        parts.turned(&heel, 12, put(Vec3::new(0.0, 0.0, -0.085)), turn);
        parts.turned(
            &[
                (0.0, 0.0),
                (0.041, 0.0),
                (0.043, 0.004),
                (0.041, 0.014),
                (0.0, 0.014),
            ],
            24,
            put(Vec3::new(0.0, 0.0, 0.065)),
            turn,
        );
        parts.cuboid(
            Vec3::new(0.062, 0.014, 0.15),
            put(Vec3::new(0.0, 0.0075, -0.01)),
            turn,
        );
        for z in [0.045_f32, 0.085] {
            let strap: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let a = PI * k as f32 / 10.0;
                    put(Vec3::new(0.041 * a.cos(), 0.01 + 0.042 * a.sin(), z))
                })
                .collect();
            parts.strap(&strap, turn * Vec3::Z, 0.02, 0.003);
        }
    }
}

/// The shelf the ducks sit on.
pub(super) fn shelf(baths: &mut super::Baths<'_, '_>) {
    let wall = loose::shelf_wall();
    let ((from, to), high, deep) = loose::SHELF;
    let turn = wall.rotation();
    let mut board = Parts::new();
    let middle = (from + to) * 0.5;
    board.block(
        Vec3::new(to - from, 0.028, deep),
        0.006,
        wall.at(middle, high - 0.014, deep * 0.5),
        turn,
    );
    let mut iron = Parts::new();
    for u in [from + 0.25, to - 0.25] {
        iron.strap(
            &[
                wall.at(u, high - 0.2, 0.003),
                wall.at(u, high - 0.034, 0.003),
                wall.at(u, high - 0.031, 0.008),
                wall.at(u, high - 0.031, deep - 0.03),
            ],
            wall.u,
            0.03,
            0.005,
        );
        iron.bent(
            &[
                wall.at(u, high - 0.18, 0.008),
                wall.at(u, high - 0.11, 0.06),
                wall.at(u, high - 0.037, deep - 0.06),
            ],
            0.006,
            10,
        );
    }
    let (timber, green) = (baths.stuff.timber(0x9a7650), baths.mats.green);
    baths.fitting("shelf", board.mesh(), timber);
    baths.fitting("shelf-iron", iron.mesh(), green);
    let (a, b) = (wall.at(from, high - 0.03, 0.0), wall.at(to, high, deep));
    baths.solid(a.min(b), a.max(b));
}
