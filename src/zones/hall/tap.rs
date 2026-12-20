//! The tap over the sink: a quarter turn lets the water run. It fills the sink, runs over its
//! front edge and across the floor to a drain, and goes back down when the tap is closed.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::fittings::SPOUT;
use super::geo::{Point, Sheets, smooth};
use super::paint::Paint;
use super::spray::{Crowd, Look};
use super::wet::{self, lay, pool, ribbon, running, standing};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Toy, Trigger};
use crate::interact::things::Stuff;

/// The sink: half its inner width, its inner back and front, its floor, its rim and the outside
/// of its front.
const HALF: f32 = 0.243;
const SINK: (f32, f32) = (7.935, 7.565);
const FLOOR: f32 = 0.101;
const RIM: f32 = 0.34;
const FRONT: f32 = 7.5;
/// The drain in the floor.
const DRAIN: Vec3 = Vec3::new(SPOUT.x, 0.0, 6.88);
/// Seconds it takes to fill, and to run over as far as the drain.
const FILL: f32 = 5.5;
const OVER: f32 = 2.4;

/// Water from the tap: a clear rope of it, turning as it falls. `uv.x` is once round it.
const FALL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let n0 = normalize(in.world_normal);
    let a = in.uv.x * 6.28318;
    let y = in.world_pos.y;
    let fall = y * 26.0 + t * 44.0;
    let ripple = sin(a * 2.0 + fall) * 0.35 + sin(a * 5.0 - y * 41.0 - t * 63.0) * 0.22 + sin(a * 3.0 + y * 90.0 + t * 110.0) * 0.16;
    let n = normalize(n0 + vec3<f32>(ripple * 0.55, ripple * 0.35, -ripple * 0.5));
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let light = relic_probe_ambient(in.world_pos) + vec3<f32>(0.1, 0.1, 0.09);
    // Dark where it bends the wall away, bright where it gathers a lamp.
    let rim = pow(1.0 - ndv, 2.5);
    let bend = smoothstep(0.82, 0.5, ndv) * (1.0 - rim);
    let streak = smoothstep(0.22, 0.5, ripple) * smoothstep(0.35, 0.8, ndv);
    let white = smoothstep(0.45, 0.1, y) * 0.35;
    let colour = light * (vec3<f32>(0.62, 0.74, 0.74) * (1.0 - 0.75 * bend) + vec3<f32>(2.1, 2.3, 2.3) * (rim * 0.5 + streak + white));
    return vec4<f32>(colour, clamp(0.4 + rim * 0.4 + bend * 0.3 + streak * 0.5 + white, 0.0, 0.97));
}
"#;

/// The water in the sink: rings out of the place the rope goes in, and froth about it. `uv` is in
/// metres from there. Its node's height is the level, and its scale along Y how hard it runs.
const SINKFUL: &str = r#"
fn high(p: vec2<f32>, t: f32, on: f32) -> f32 {
    let r = length(p);
    let ring = sin(r * 120.0 - t * 17.0) * exp(-r * 6.5) * smoothstep(0.0, 0.05, r);
    let back = sin((0.48 - abs(p.x)) * 105.0 - t * 17.0) * 0.16 + sin((0.46 - abs(p.y)) * 105.0 - t * 17.0) * 0.16;
    return (ring + back) * 0.0042 * on + (noise(p * 24.0 + vec2<f32>(t * 0.9, -t * 0.7)) - 0.5) * 0.0035 * (0.15 + on);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let on = clamp(model.world[1].y, 0.0, 1.0);
    let p = in.uv;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let e = 0.004;
    let h = high(p, t, on);
    let tilt = vec2<f32>(high(p + vec2<f32>(e, 0.0), t, on) - h, high(p + vec2<f32>(0.0, e), t, on) - h) / e;
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.04 + 0.96 * pow(1.0 - ndv, 4.0);
    let light = relic_probe_light(in.world_pos + vec3<f32>(0.0, 0.1, 0.0), vec3<f32>(0.0, 1.0, 0.0));
    let mirror = room(in.world_pos, reflect(-view, n), 0.1) + light * 0.12;
    let deep = clamp((in.world_pos.y - 0.1) / 0.24, 0.0, 1.0);
    let r = length(p);
    let lace = noise(p * 150.0 + vec2<f32>(t * 5.0, -t * 4.0));
    let froth = smoothstep(0.075, 0.012, r + 0.045 * (lace - 0.5)) * on;
    let specks = smoothstep(0.72, 0.86, noise(p * 75.0 - normalize(p + vec2<f32>(1e-4, 0.0)) * t * 3.0)) * smoothstep(0.2, 0.05, r) * on;
    let crest = clamp(tilt.x * 0.6 + tilt.y * 0.9, 0.0, 1.0);
    let body = vec3<f32>(0.33, 0.56, 0.57) * light;
    let cover = mix(0.2, 0.62, deep) * smoothstep(0.0, 0.02, deep);
    let white = clamp(froth + specks * 0.7, 0.0, 1.0);
    let a = clamp(cover + fresnel * 0.8 + white + crest * 0.35, 0.0, 0.98) * smoothstep(0.0, 0.02, deep);
    let colour = (body * cover + mirror * fresnel + light * vec3<f32>(1.2, 1.3, 1.3) * (white + crest * 0.3)) / max(a, 1e-3);
    return vec4<f32>(colour, a);
}
"#;

/// The rope of water from the spout down to the floor of the sink: it draws in as it speeds up,
/// and twists.
fn rope() -> Sheets {
    const SIDES: usize = 18;
    const ROWS: usize = 30;
    let long = SPOUT.y - FLOOR;
    let rows: Vec<Vec<Point>> = (0..=ROWS)
        .map(|r| {
            let t = r as f32 / ROWS as f32;
            let thick = 0.0165 - 0.0052 * smooth(0.0, 0.55, t);
            let flat = 0.2 * smooth(0.0, 0.12, t) * (1.0 - 0.6 * t);
            (0..=SIDES)
                .map(|k| {
                    let s = k as f32 / SIDES as f32;
                    let a = -s * TAU;
                    let r = thick * (1.0 + flat * (2.0 * a + t * 11.0).cos());
                    let at = Vec3::new(r * a.cos(), -long * t, r * a.sin());
                    (at, Vec2::new(s, t))
                })
                .collect()
        })
        .collect();
    let mut sheet = Sheets::new();
    sheet.whole(&rows, true);
    sheet
}

/// The way over the front edge and across the floor to the drain, how far along it the floor
/// begins, and its whole length.
fn over() -> (Sheets, f32, f32) {
    const ACROSS: i32 = 6;
    let mut line = vec![
        (SINK.1 + 0.012, RIM + 0.0005, 0.2),
        (SINK.1 - 0.01, RIM + 0.004, 0.2),
        (FRONT + 0.02, RIM + 0.004, 0.19),
        (FRONT + 0.003, RIM - 0.006, 0.18),
        (FRONT - 0.005, RIM - 0.03, 0.17),
        (FRONT - 0.005, 0.2, 0.15),
        (FRONT - 0.005, 0.03, 0.15),
        (FRONT - 0.02, 0.006, 0.17),
    ];
    let floor = line.len() - 1;
    for k in 1..=6 {
        let t = k as f32 / 6.0;
        line.push((
            FRONT - 0.02 + (DRAIN.z - FRONT + 0.02) * t,
            0.006,
            0.17 + 0.03 * (t * 3.0).sin(),
        ));
    }
    let rows: Vec<Vec<Vec3>> = line
        .iter()
        .map(|(z, y, half)| {
            (-ACROSS..=ACROSS)
                // It runs towards -Z, so from its right to its left.
                .map(|i| Vec3::new(SPOUT.x - i as f32 / ACROSS as f32 * half, *y, *z))
                .collect()
        })
        .collect();
    let (rows, runs) = ribbon(&rows, 0.2);
    let mut sheet = Sheets::new();
    sheet.whole(&rows, true);
    (sheet, runs[floor], runs[runs.len() - 1])
}

/// The drain: a cast ring with bars across, let into the floor.
fn drain(scene: &mut Scene, paint: &Paint) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let (mut iron, mut hole) = (Parts::new(), Parts::new());
    let lid = [(0.092, 0.0), (0.092, 0.0035), (0.115, 0.0035), (0.12, 0.0)];
    iron.turned(&lid, 36, DRAIN, Quat::IDENTITY);
    for k in -4..=4 {
        let x = k as f32 * 0.02;
        let half = (0.095_f32.powi(2) - x * x).max(0.0).sqrt();
        iron.cuboid(
            Vec3::new(0.0075, 0.003, half * 2.0),
            DRAIN + Vec3::new(x, 0.0022, 0.0),
            Quat::IDENTITY,
        );
    }
    hole.turned(&[(0.095, 0.0012), (0.0, 0.0012)], 28, DRAIN, Quat::IDENTITY);
    for (parts, look, name) in [
        (iron, paint.rust.with_color_hex(0x9c9488), "tap-drain"),
        (hole, paint.dark, "tap-hole"),
    ] {
        let node = parts.spawn(scene, look, name, still);
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
}

/// The tap: a brass wheel over the sink; a quarter turn lets the water run.
pub(super) fn tap(
    scene: &mut Scene,
    stuff: &Stuff,
    paint: &Paint,
    toy: usize,
) -> (Toy, Vec<Effect>) {
    let at = SPOUT + Vec3::new(0.0, 0.16, 0.07);
    let home = Pose3::new(at, Quat::IDENTITY);
    let mut body = Parts::new();
    body.turned(
        &[
            (0.02, -0.075),
            (0.026, -0.06),
            (0.026, -0.04),
            (0.014, -0.03),
            (0.012, 0.0),
            (0.0, 0.0),
        ],
        6,
        at,
        Quat::IDENTITY,
    );
    let brass = stuff.metal(0xb08a45, 0.34);
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    body.spawn(scene, brass, "tap-body", still);
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Y, 0.034, 0.0055).turned(
        &[
            (0.0, -0.01),
            (0.011, -0.01),
            (0.011, 0.006),
            (0.005, 0.012),
            (0.0, 0.012),
        ],
        12,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        wheel.rod(
            Vec3::ZERO,
            Vec3::new(a.cos(), 0.0, a.sin()) * 0.033,
            0.0038,
            8,
        );
    }
    let wheel = wheel.spawn(scene, stuff.paint(0xb4372b), "tap-wheel", home);

    drain(scene, paint);
    let effects = water(scene, wheel, Trigger::Toy { toy, state: 1 });
    let toy = Toy {
        name: "tap",
        verb: "Turn",
        focus: at,
        radius: 0.14,
        parts: vec![wheel],
        states: 2,
        start: 0,
        wheel: None,
    };
    (toy, effects)
}

/// Everything wet about the tap, and what it does while `open` holds.
fn water(scene: &mut Scene, wheel: NodeId, open: Trigger) -> Vec<Effect> {
    let fall = ShaderMaterial::from_fragment(FALL).transparent();
    let rope = lay(scene, rope(), fall, "tap-water", SPOUT - Vec3::Y * 0.004);
    let mut top = Sheets::new();
    let edge = |z: f32| -> Vec<Point> {
        [-HALF, HALF]
            .map(|x| (Vec3::new(x, 0.0, z - SPOUT.z), Vec2::new(x, z - SPOUT.z)))
            .to_vec()
    };
    top.whole(&[edge(SINK.0), edge(SINK.1)], false);
    let place = |y: f32| Vec3::new(SPOUT.x, y, SPOUT.z);
    let full = wet::shader(SINKFUL).transparent();
    let full = lay(scene, top, full, "tap-sinkful", place(FLOOR));
    let drops = Crowd {
        look: Look::Drop,
        count: 56,
        spread: Vec3::new(0.016, 0.0, 0.016),
        way: Vec3::new(0.0, 0.95, 0.0),
        wild: Vec3::new(0.42, 0.55, 0.42),
        pull: -9.81,
        floor: FLOOR,
        life: 0.22,
        size: [0.0042, 0.003],
        light: [0.6, 0.66, 0.62],
        solid: 0.8,
        ..Crowd::EMPTY
    }
    .spawn(scene, "tap-drops");
    let (sheet, floor, whole) = over();
    let run = running([0.1, 0.155, 0.7, 1.0], [floor, 0.75, whole + 0.2, 4.2]);
    let run = lay(scene, sheet, run, "tap-over", Vec3::ZERO);
    let mut spot = Sheets::new();
    spot.mesh(&pool(Vec3::ZERO, Vec2::new(1.15, 0.95)), Mat4::IDENTITY);
    let damp = standing([0.75, 5.3, 0.9, 1.0]);
    let damp = lay(
        scene,
        spot,
        damp,
        "tap-damp",
        DRAIN + Vec3::new(0.02, 0.005, 0.06),
    );
    let level = |node: NodeId| EffectKind::Move {
        node,
        from: place(FLOOR),
        to: place(RIM - 0.003),
    };
    vec![
        Effect::new(
            open,
            0.6,
            EffectKind::Turn {
                node: wheel,
                base: Quat::IDENTITY,
                axis: Vec3::Y,
                angle: -2.6,
            },
        ),
        Effect::new(
            open,
            0.28,
            EffectKind::Scale {
                node: rope,
                from: Vec3::new(0.5, 0.002, 0.5),
                to: Vec3::ONE,
            },
        )
        .after(0.35),
        Effect::new(open, 0.0, EffectKind::Show(drops)).after(0.6),
        Effect::new(open, FILL, level(drops)).after(0.6),
        Effect::new(open, FILL, level(full)).after(0.6),
        Effect::new(
            open,
            0.5,
            EffectKind::Scale {
                node: full,
                from: Vec3::new(1.0, 0.001, 1.0),
                to: Vec3::ONE,
            },
        )
        .after(0.55),
        // The way it has come over the edge and along the floor, in thousandths of a metre: see
        // the stream's shader.
        Effect::new(
            open,
            OVER,
            EffectKind::Move {
                node: run,
                from: Vec3::ZERO,
                to: Vec3::Y * 0.001,
            },
        )
        .after(0.6 + FILL * 0.93),
        Effect::new(
            open,
            4.0,
            EffectKind::Scale {
                node: damp,
                from: Vec3::new(0.001, 1.0, 0.001),
                to: Vec3::ONE,
            },
        )
        .after(0.6 + FILL + OVER * 0.45),
    ]
}
