//! What people put down before they went to look at her: towels, shoes in rows, a cloth with lunch on
//! it, a book, a pushchair.

use super::corner::{sack, soles};
use super::furniture::stripe;
use super::notices::{card, of};
use super::*;
use crate::zones::whale::works::TOWER;

/// Places in `sunday.jpg`.
const WIRELESS: [f32; 4] = [384.0, 1216.0, 1152.0, 1600.0];
const COVER: [f32; 4] = [1152.0, 1216.0, 1408.0, 1600.0];
const BLURB: [f32; 4] = [1408.0, 1216.0, 1664.0, 1600.0];
const CRISPS: [f32; 4] = [1664.0, 1216.0, 2048.0, 1600.0];
const PAPER: [f32; 4] = [0.0, 1600.0, 640.0, 2048.0];
const CREAM: [f32; 4] = [640.0, 1600.0, 896.0, 2048.0];
const CHECKS: [f32; 4] = [896.0, 1600.0, 1408.0, 2048.0];
const PUZZLE: [f32; 4] = [1408.0, 1600.0, 2048.0, 2048.0];

/// What is left lying about, by what it is made of.
#[derive(Default)]
struct Left {
    cloth: Batch,
    paper: Batch,
    coral: Batch,
    navy: Batch,
    white: Batch,
    steel: Batch,
    dark: Batch,
    wet: Batch,
    /// Inside what stands in the sun, for the shadow it throws.
    cores: Batch,
}

/// Leaves it all where it was.
pub(super) fn sunday(past: &mut Past<'_>, props: &Props) {
    let mut left = Left::default();
    lunch(&mut left);
    by_the_river(&mut left);
    shoes(&mut left);
    on_the_deck(&mut left);
    at_the_bar(&mut left);
    buggy(&mut left, Vec3::new(13.42, 0.0, -6.36), 1.15);
    lifeguard(&mut left);
    wet::melting(past);
    wet::feet(&mut left.wet);
    let Left {
        cloth,
        paper,
        coral,
        navy,
        white,
        steel,
        dark,
        wet,
        cores,
    } = left;
    past.cloth.add_all(cloth);
    past.paper.add_all(paper);
    past.coat(cores, 0xc8503a);
    past.thin(coral, 0xc8503a);
    past.thin(navy, 0x2f6c94);
    past.thin(white, 0xf0ede2);
    past.thin(steel, 0xd9dcdc);
    past.matt(dark, 0x23262a);
    let wet = past.add(wet, props.green.wet, "then-wet");
    kit::shadowless(past.scene, &wet);
}

/// A towel or a cloth on the ground, not quite flat.
fn spread(into: &mut Batch, at: Vec3, yaw: f32, size: Vec2, uv: impl Fn(f32, f32) -> [f32; 2]) {
    let turn = Quat::from_rotation_y(yaw);
    let lie = |u: f32, v: f32| {
        let (x, z) = ((u - 0.5) * size.x, (v - 0.5) * size.y);
        let ruck = (x * 5.0 + z * 2.0 + at.x).sin() * (z * 4.0 - x * 1.5 + at.z).cos();
        let fold = (1.0 - ((x * 0.8 + z * 0.35 + 0.12 * size.x).abs() * 16.0)).max(0.0);
        let curl = smooth(0.47, 0.5, (u - 0.5).abs()) * 0.010 * (z * 7.0 + at.x).sin().max(0.0);
        let y = 0.005 + 0.007 * ruck.abs() + 0.022 * fold * (z * 2.0).cos().max(0.0) + curl;
        let edge = 0.016 * (z * 6.0 + at.x * 3.0).sin() * (u - 0.5);
        (at + turn * Vec3::new(x + edge, y, z), uv(u, v))
    };
    into.add(&towards(sheet(18, 15, lie), Vec3::Y), Mat4::IDENTITY);
}

/// A paperback, open, on its face.
fn book(left: &mut Left, at: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    for (side, part) in [(1.0_f32, COVER), (-1.0, BLURB)] {
        let lift = Quat::from_rotation_z(-side * 0.24);
        let cover = |u: f32, v: f32| {
            let out = if side > 0.0 { u } else { 1.0 - u };
            let bow = 0.010 * (out * PI).sin();
            let p = Vec3::Y * 0.030 + lift * Vec3::new(side * 0.112 * out, bow, (v - 0.5) * 0.178);
            (at + turn * p, of(part, u, v))
        };
        left.paper
            .add(&towards(sheet(6, 1, cover), Vec3::Y), Mat4::IDENTITY);
        // Its pages under the cover.
        let middle = Vec3::Y * 0.020 + lift * Vec3::new(side * 0.056, 0.0, 0.0);
        let pages = Vec3::new(0.104, 0.013, 0.170);
        left.cores
            .cuboid(pages * 0.96, at + turn * middle, turn * lift);
        left.white
            .block(pages, 0.004, at + turn * middle, turn * lift);
    }
}

/// Sunglasses, folded open on whatever they lie on.
fn glasses(left: &mut Left, at: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut rim = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let lens = kit::lathe(
            &[
                (0.0, -0.004),
                (0.94, -0.002),
                (1.0, 0.0),
                (0.94, 0.002),
                (0.0, 0.004),
            ],
            16,
        );
        let oval = Mat4::from_scale_rotation_translation(
            Vec3::new(0.029, 1.0, 0.023),
            turn * Quat::from_rotation_x(FRAC_PI_2),
            p(side * 0.034, 0.024, 0.0),
        );
        left.dark.add(&lens, oval);
        let arm = [
            p(side * 0.062, 0.032, 0.0),
            p(side * 0.067, 0.032, 0.005),
            p(side * 0.068, 0.030, 0.07),
            p(side * 0.066, 0.022, 0.098),
            p(side * 0.060, 0.004, 0.125),
        ];
        left.dark.add(&kit::wire(&arm, 0.0028, 5), Mat4::IDENTITY);
    }
    rim.rod(p(-0.012, 0.030, 0.0), p(0.012, 0.030, 0.0), 0.003, 6);
    left.dark.parts(rim);
}

/// A bottle of sun milk.
fn sun_milk(left: &mut Left, foot: Vec3, yaw: f32) {
    let side = |u: f32, v: f32| {
        let a = u * TAU + yaw;
        let r = 0.028 * (1.0 - 0.14 * smooth(0.12, 0.0, v));
        let p = foot + Vec3::new(a.cos() * r * 1.15, 0.140 * (1.0 - v), a.sin() * r * 0.82);
        (p, of(CREAM, 1.0 - (u * 2.0).fract().min(0.999), v))
    };
    let mut skin = sheet(24, 4, side);
    for v in &mut skin.vertices {
        let out = (Vec3::from(v.pos) - foot).with_y(0.0);
        v.normal = out.normalize_or(Vec3::X).to_array();
    }
    kit::fix_winding(&mut skin);
    left.paper.add(&skin, Mat4::IDENTITY);
    let cap = [
        (0.022, 0.138),
        (0.022, 0.142),
        (0.013, 0.146),
        (0.013, 0.172),
        (0.0, 0.173),
    ];
    left.coral.at(&kit::lathe(&cap, 20), foot, Quat::IDENTITY);
    left.cores.rod(foot, foot + Vec3::Y * 0.168, 0.022, 8);
}

/// A bag of crisps, empty.
fn crisps(left: &mut Left, at: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let bag = |u: f32, v: f32| {
        let (x, z) = ((u - 0.5) * 0.155, (v - 0.5) * 0.165);
        let puff = ((u * PI).sin() * (v * PI).sin()).max(0.0).powf(0.6);
        let crease = 0.010 * ((u * 17.0 + v * 9.0).sin() * (v * 21.0 - u * 5.0).sin());
        let y = 0.006 + puff * (0.030 + crease);
        (at + turn * Vec3::new(x, y, z), of(CRISPS, u, v))
    };
    left.paper
        .add(&towards(sheet(14, 14, bag), Vec3::Y), Mat4::IDENTITY);
}

/// A newspaper, folded, one corner lifted.
fn newspaper(left: &mut Left, at: Vec3, yaw: f32, part: [f32; 4]) {
    let turn = Quat::from_rotation_y(yaw);
    let page = |u: f32, v: f32| {
        let lift = 0.05 * smooth(0.62, 1.0, u) * smooth(0.5, 1.0, v);
        let p = Vec3::new((u - 0.5) * 0.40, 0.010 + lift, (v - 0.5) * 0.28);
        (at + turn * p, of(part, u, v))
    };
    left.paper
        .add(&towards(sheet(10, 8, page), Vec3::Y), Mat4::IDENTITY);
    let under = Vec3::new(0.392, 0.008, 0.272);
    left.white.block(under, 0.003, at + Vec3::Y * 0.004, turn);
}

/// A tumbler with a straw in what is left of the squash.
fn tumbler(left: &mut Left, foot: Vec3, way: f32) {
    let squash = [(0.0, 0.002), (0.027, 0.002), (0.032, 0.070), (0.0, 0.070)];
    left.coral
        .at(&kit::lathe(&squash, 20), foot, Quat::IDENTITY);
    left.cores.rod(foot, foot + Vec3::Y * 0.066, 0.026, 8);
    let d = Vec3::new(way.cos(), 0.0, way.sin());
    left.white.rod(
        foot + Vec3::Y * 0.02,
        foot + d * 0.034 + Vec3::Y * 0.165,
        0.0032,
        6,
    );
}

/// On the floor between the stall and the river.
fn lunch(left: &mut Left) {
    let (at, yaw) = (Vec3::new(0.15, 0.0, 5.35), 0.28);
    let on = |x: f32, z: f32| at + Quat::from_rotation_y(yaw) * Vec3::new(x, 0.010, z);
    spread(&mut left.paper, at, yaw, Vec2::new(1.85, 1.62), |u, v| {
        of(CHECKS, u, v)
    });
    book(left, on(-0.52, 0.38), yaw + 0.5);
    glasses(left, on(-0.22, 0.52), yaw - 0.4);
    crisps(left, on(0.16, -0.10), 1.1);
    sun_milk(left, on(0.62, 0.46), 0.6);
    tumbler(left, on(0.42, -0.36), 0.8);
    tumbler(left, on(0.22, -0.46), 2.6);
    // A plate with half a roll on it.
    let plate = [
        (0.0, 0.004),
        (0.070, 0.005),
        (0.102, 0.014),
        (0.104, 0.017),
        (0.068, 0.010),
        (0.0, 0.009),
    ];
    left.white
        .at(&kit::lathe(&plate, 36), on(-0.10, -0.42), Quat::IDENTITY);
    soles(
        &mut left.navy,
        &mut left.white,
        on(1.16, 0.30),
        yaw + 1.9,
        1.0,
    );
    soles(
        &mut left.coral,
        &mut left.white,
        on(1.08, -0.16),
        yaw + 1.4,
        0.72,
    );
    sack(&mut left.cloth, &mut left.white, on(-1.20, -0.36), 0.7, 0);
    // One more towel, kicked off.
    spread(
        &mut left.cloth,
        Vec3::new(-1.75, 0.0, 4.35),
        -0.42,
        Vec2::new(0.82, 1.58),
        |u, v| stripe(1, u, v),
    );
}

/// Towels over the rail, shoes and a bag at the kerb.
fn by_the_river(left: &mut Left) {
    for (x, side, k) in [
        (1.55_f32, 1.0_f32, 0),
        (2.45, 1.0, 1),
        (6.35, 1.0, 0),
        (-0.6, -1.0, 1),
        (3.2, -1.0, 0),
        (7.0, -1.0, 1),
        (11.4, 1.0, 1),
        (-6.3, -1.0, 0),
    ] {
        let (p, along, across) = bank(x, side * (HALF + 0.167));
        let top = p.with_y(RIM + 0.98);
        let long = 0.62 + 0.10 * (x * 3.0).sin();
        let over = |u: f32, v: f32| {
            // Over the bar, more of it on one side than on the other.
            let s = (v - 0.42) * 2.0 * long;
            let round = (s / 0.032).clamp(-FRAC_PI_2, FRAC_PI_2);
            let hang = (s.abs() - 0.050).max(0.0);
            let wave =
                0.018 * (hang * 1.6).min(1.0) * ((u * 9.0 + x).sin() + 0.5 * (u * 21.0).sin());
            let out = round.sin() * 0.027 + wave * s.signum();
            let y = round.cos() * 0.027 - hang;
            let wide = 0.74 * (1.0 - 0.10 * hang);
            let p = top + along * ((u - 0.5) * wide) + across * out + Vec3::Y * y;
            (p, stripe(k, u, v))
        };
        left.cloth.add(&sheet(9, 18, over), Mat4::IDENTITY);
    }
    let (p, along, across) = bank(7.1, HALF + 0.62);
    let yaw = (-along.z).atan2(along.x);
    for (k, long) in [1.0_f32, 0.94, 0.70, 0.66].into_iter().enumerate() {
        let at = p + along * (0.27 * k as f32 - 0.2) + across * (0.02 * (k as f32 * 2.0).sin());
        let sole = if k % 2 == 0 {
            &mut left.navy
        } else {
            &mut left.coral
        };
        soles(
            sole,
            &mut left.white,
            at,
            yaw + 0.12 * (k as f32 * 1.7).sin(),
            long,
        );
    }
    let (p, ..) = bank(3.3, -(HALF + 0.75));
    sack(&mut left.cloth, &mut left.white, p, -0.4, 1);
    newspaper(left, p + Vec3::new(0.52, 0.0, -0.18), 0.35, PAPER);
    spread(
        &mut left.cloth,
        p + Vec3::new(1.5, 0.0, -0.55),
        1.25,
        Vec2::new(0.82, 1.62),
        |u, v| stripe(0, u, v),
    );
    glasses(left, p + Vec3::new(0.95, 0.012, -0.42), 2.2);
}

/// In rows where the board asks for them, on a slatted mat.
fn shoes(left: &mut Left) {
    let at = Vec3::new(-1.35, 0.0, WALL_Z - 0.26);
    for k in 0..4 {
        let z = (k as f32 - 1.5) * 0.095;
        left.white.block(
            Vec3::new(2.30, 0.022, 0.066),
            0.006,
            at + Vec3::new(0.0, 0.036, z),
            Quat::IDENTITY,
        );
    }
    for x in [-0.95_f32, 0.0, 0.95] {
        let bar = at + Vec3::new(x, 0.0125, 0.0);
        left.white
            .block(Vec3::new(0.05, 0.025, 0.38), 0.005, bar, Quat::IDENTITY);
    }
    let mut rng = Rng::new(21);
    for k in 0..9 {
        // Two pairs have gone again.
        if k == 3 || k == 7 {
            continue;
        }
        let x = (k as f32 - 4.0) * 0.245 + rng.jitter(0.012);
        let long = if k % 3 == 1 {
            0.70
        } else {
            rng.range(0.90, 1.04)
        };
        let sole = match k % 3 {
            0 => &mut left.navy,
            1 => &mut left.coral,
            _ => &mut left.dark,
        };
        let p = at + Vec3::new(x, 0.047, rng.jitter(0.02));
        soles(sole, &mut left.white, p, PI + rng.jitter(0.14), long);
    }
}

/// Beside the towels on the sun deck.
fn on_the_deck(left: &mut Left) {
    let at = |x: f32, z: f32| Vec3::new(x, deck::TOP, z);
    book(left, at(-11.50, 4.42), 1.9);
    sun_milk(left, at(-11.62, 4.92), 2.0);
    soles(
        &mut left.coral,
        &mut left.white,
        at(-11.40, 1.45),
        1.2,
        0.92,
    );
    sack(&mut left.cloth, &mut left.white, at(-13.62, 1.55), 0.3, 0);
    glasses(left, at(-12.05, 1.98) + Vec3::Y * 0.012, 2.6);
    newspaper(left, at(-11.55, -3.25), 1.2, PUZZLE);
    soles(&mut left.navy, &mut left.white, at(-11.45, -3.95), 1.7, 1.0);
    tumbler(left, at(-11.62, -8.05), 0.4);
    crisps(left, at(-11.50, -8.60), 0.6);
}

/// On the counter of the bar.
fn at_the_bar(left: &mut Left) {
    let top = 1.0435;
    // The wireless, aerial out.
    let (at, turn) = (
        Vec3::new(-7.18, top + 0.128, 0.97),
        Quat::from_rotation_y(0.32),
    );
    let size = Vec3::new(0.46, 0.232, 0.115);
    left.dark.block(size, 0.018, at, turn);
    let out = turn * Vec3::Z;
    card(
        &mut left.paper,
        at + out * 0.0585,
        turn * Vec3::X,
        Vec3::Y,
        0.440,
        WIRELESS,
    );
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut metal = Parts::new();
    metal.bent(
        &[
            p(-0.19, 0.11, 0.0),
            p(-0.185, 0.165, 0.0),
            p(0.185, 0.165, 0.0),
            p(0.19, 0.11, 0.0),
        ],
        0.008,
        10,
    );
    metal.rod(p(0.20, 0.11, -0.045), p(0.46, 0.56, -0.07), 0.0026, 8);
    left.steel.parts(metal);
    for (x, z) in [(-0.17_f32, 0.0_f32), (0.17, 0.0)] {
        left.dark
            .block(Vec3::new(0.03, 0.016, 0.09), 0.004, p(x, -0.122, z), turn);
    }
    // Cups that were not returned.
    for (k, (x, z)) in [(-8.35, 0.98), (-8.62, 0.90), (-9.22, 1.75), (-9.30, 2.35)]
        .into_iter()
        .enumerate()
    {
        let foot = Vec3::new(x, top, z);
        let saucer = [
            (0.0, 0.003),
            (0.045, 0.004),
            (0.072, 0.014),
            (0.073, 0.017),
            (0.044, 0.009),
            (0.0, 0.008),
        ];
        left.white
            .at(&kit::lathe(&saucer, 30), foot, Quat::IDENTITY);
        let cup = [
            (0.020, 0.010),
            (0.024, 0.014),
            (0.037, 0.040),
            (0.041, 0.072),
            (0.038, 0.072),
            (0.034, 0.042),
            (0.0, 0.020),
        ];
        left.white.at(&kit::lathe(&cup, 28), foot, Quat::IDENTITY);
        let tea = [(0.0, 0.044), (0.0345, 0.044)];
        left.dark.at(&kit::lathe(&tea, 24), foot, Quat::IDENTITY);
        let a = k as f32 * 1.9;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let ear = [
            (0.038, 0.062),
            (0.056, 0.064),
            (0.065, 0.054),
            (0.061, 0.038),
            (0.048, 0.029),
            (0.032, 0.030),
        ]
        .map(|(out, up)| foot + d * out + Vec3::Y * up);
        left.white.add(&kit::wire(&ear, 0.004, 6), Mat4::IDENTITY);
    }
    newspaper(left, Vec3::new(-9.24, top, 2.85), 1.35, PUZZLE);
    tumbler(left, Vec3::new(-6.72, top, 1.02), 1.1);
}

/// A folding pushchair, looking along `-Z` turned by `yaw`, with a balloon's worth of string on it.
fn buggy(left: &mut Left, at: Vec3, yaw: f32) {
    let turn = Quat::from_rotation_y(yaw);
    let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
    let mut tube = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.20;
        // From the front wheel up to the handle, which is bent over like a walking stick.
        tube.bent(
            &[
                p(x, 0.12, -0.36),
                p(x, 0.52, 0.02),
                p(x * 0.97, 0.94, 0.36),
                p(x * 0.96, 1.02, 0.44),
                p(x * 0.96, 1.00, 0.53),
                p(x * 0.96, 0.94, 0.55),
            ],
            0.0105,
            12,
        );
        tube.rod(p(x, 0.12, 0.34), p(x, 0.60, -0.10), 0.0095, 12);
        tube.rod(p(x, 0.40, -0.10), p(x, 0.38, -0.30), 0.0085, 10);
        for z in [-0.36_f32, 0.34] {
            for w in [-0.018_f32, 0.018] {
                let hub = p(x + w, 0.075, z);
                let tyre = [
                    (0.050, -0.009),
                    (0.066, -0.011),
                    (0.074, 0.0),
                    (0.066, 0.011),
                    (0.050, 0.009),
                ];
                let lies = turn * Quat::from_rotation_z(FRAC_PI_2);
                left.dark.at(&kit::lathe(&tyre, 22), hub, lies);
                tube.rod(
                    hub - turn * Vec3::X * 0.006,
                    hub + turn * Vec3::X * 0.006,
                    0.048,
                    18,
                );
            }
            tube.rod(p(x, 0.075, z), p(x, 0.14, z), 0.010, 10);
        }
        left.dark
            .rod(p(x * 0.96, 1.00, 0.53), p(x * 0.96, 0.90, 0.552), 0.015, 12);
    }
    for (y, z) in [(0.12_f32, 0.34_f32), (0.12, -0.36), (0.62, 0.10)] {
        tube.rod(p(-0.20, y, z), p(0.20, y, z), 0.008, 10);
    }
    left.steel.parts(tube);
    // Seat and back, one striped piece of cloth.
    let seat = |u: f32, v: f32| {
        let x = (u - 0.5) * 0.385;
        let sag = 1.0 - (u * 2.0 - 1.0).powi(2);
        let (y, z) = if v < 0.62 {
            let k = v / 0.62;
            (
                0.86 - 0.50 * k - 0.02 * sag,
                0.30 - 0.28 * k + 0.07 * sag * (k * PI).sin(),
            )
        } else {
            let k = (v - 0.62) / 0.38;
            (
                0.36 + 0.02 * k - 0.05 * sag * (k * PI).sin(),
                0.02 - 0.30 * k,
            )
        };
        (p(x, y, z), stripe(1, u, v))
    };
    left.cloth.add(
        &towards(sheet(8, 15, seat), turn * Vec3::new(0.0, 1.0, -1.0)),
        Mat4::IDENTITY,
    );
    // What hangs on its handles.
    let drape = |u: f32, v: f32| {
        let x = (u - 0.5) * 0.34;
        let fold = 0.014 * (u * 11.0).sin() * smooth(0.0, 0.3, v);
        (p(x, 0.985 - 0.46 * v, 0.565 + fold), stripe(0, u, v))
    };
    left.cloth.add(&sheet(9, 5, drape), Mat4::IDENTITY);
}

/// On the high chair: his towel, his glasses, and a pair to look through.
fn lifeguard(left: &mut Left) {
    let (foot, _, seat) = TOWER;
    let at = |out: f32, y: f32, z: f32| foot + Vec3::new(-out, seat + y, z);
    let over = |u: f32, v: f32| {
        let s = (v - 0.5) * 1.1;
        let round = (s / 0.035).clamp(-FRAC_PI_2, FRAC_PI_2);
        let hang = (s.abs() - 0.055).max(0.0);
        let z = 0.45 + round.sin() * 0.032 + 0.010 * (u * 9.0).sin() * (hang * 4.0).min(1.0);
        let y = 0.325 + round.cos() * 0.022 - hang;
        (at(-0.18 + 0.50 * u, y, z), stripe(0, u, v))
    };
    left.cloth.add(&sheet(8, 18, over), Mat4::IDENTITY);
    let mut pair = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let p = |out: f32, r: f32| (at(out, 0.035, side * 0.034), r);
        for ((a, ra), (b, rb)) in [
            (p(0.02, 0.018), p(0.07, 0.020)),
            (p(0.07, 0.024), p(0.15, 0.028)),
        ] {
            pair.cone(a, b, ra, rb, 18);
        }
    }
    pair.rod(at(0.06, 0.035, -0.03), at(0.06, 0.035, 0.03), 0.010, 10);
    left.dark.parts(pair);
    glasses(left, at(0.26, 0.012, 0.16), -1.2);
}
