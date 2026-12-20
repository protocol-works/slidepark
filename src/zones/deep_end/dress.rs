//! What furnishes the hall in both years: planters, deck chairs, a parasol, lamps and a clock.
//! Their hard parts are the same then and now and are baked with the room; what has rotted, gone
//! out or stopped since is added after the bake, once for each year.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{Frame, Sheet};
use super::{Baths, HALL_Z, Mats, SPRING, lamps, palms, strays};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::Stuff;
use crate::zone::Collider;

/// The tubs with a palm in them: on the deck, clear of the way round.
pub(super) const TUBS: [Vec3; 3] = [
    Vec3::new(-2.25, 0.0, 5.08),
    Vec3::new(-2.3, 0.0, -11.52),
    Vec3::new(5.42, 0.0, -11.42),
];
pub(super) const TUB: (f32, f32) = (0.27, 0.46);

/// The deck chairs: where each stands and which way it looks. The first has rotted through.
const CHAIRS: [(Vec3, f32); 3] = [
    (Vec3::new(-3.42, 0.0, 4.72), PI + 0.16),
    (Vec3::new(-4.82, 0.0, 4.74), PI - 0.14),
    (Vec3::new(5.16, 0.0, -5.46), -FRAC_PI_2 - 0.12),
];
/// The parasol between the first two, far enough from the wall for its shade.
pub(super) const PARASOL: Vec3 = Vec3::new(-4.12, 0.0, 4.3);

/// Middle and radius of the clock's face, over the way to the plunge room.
fn clock() -> (Frame, Vec2, f32) {
    (
        Frame::wall_z(HALL_Z.0, 1.0),
        Vec2::new(0.0, SPRING - 0.62),
        0.37,
    )
}

pub(super) const STILL: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);

fn turned(at: Vec3, yaw: f32) -> impl Fn(Vec3) -> Vec3 {
    move |p| at + Quat::from_rotation_y(yaw) * p
}

/// What stands there in both years.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    lamps::burn(baths);
    let stuff = baths.stuff;
    let mut clay = Parts::new();
    let mut earth = Parts::new();
    for at in TUBS {
        let (r, h) = TUB;
        clay.turned(
            &[
                (r * 0.72, 0.0),
                (r * 0.74, 0.02),
                (r * 0.9, h - 0.09),
                (r * 0.91, h - 0.085),
                (r * 1.0, h - 0.08),
                (r * 1.02, h - 0.03),
                (r * 1.0, h),
                (r * 0.9, h + 0.002),
                (r * 0.87, h - 0.01),
                (r * 0.85, h - 0.07),
            ],
            36,
            at,
            Quat::IDENTITY,
        );
        earth.turned(
            &[(r * 0.87, h - 0.075), (r * 0.5, h - 0.05), (0.0, h - 0.045)],
            28,
            at,
            Quat::IDENTITY,
        );
        baths.solid(
            at - Vec3::new(r * 0.9, 0.0, r * 0.9),
            at + Vec3::new(r * 0.9, h, r * 0.9),
        );
    }
    baths.fitting("tub", clay.mesh(), stuff.matt(0xa9674a));
    baths.fitting("tub-earth", earth.mesh(), stuff.matt(0x33281d));

    // The frames of the chairs that still stand.
    let (mut wood, mut spare) = (Parts::new(), [Parts::new(), Parts::new()]);
    for (at, yaw) in &CHAIRS[1..] {
        strays::chair(
            &mut wood,
            &mut spare,
            turned(*at, *yaw),
            Quat::from_rotation_y(*yaw),
        );
    }
    // The parasol's pole in its foot.
    wood.rod(PARASOL, PARASOL + Vec3::Y * 2.12, 0.018, 14);
    baths.fitting("deckchair-wood", wood.mesh(), stuff.timber(0xa08462));
    let mut foot = Parts::new();
    foot.turned(
        &[
            (0.2, 0.0),
            (0.2, 0.035),
            (0.18, 0.05),
            (0.03, 0.06),
            (0.03, 0.2),
            (0.0, 0.2),
        ],
        28,
        PARASOL,
        Quat::IDENTITY,
    );
    let iron = baths.mats.white;
    baths.fitting("parasol-foot", foot.mesh(), iron);
    // A seat and the top of a back for each, the one that came down too: in August it stands.
    for (at, yaw) in CHAIRS {
        for (z, deep, high) in [(0.02, 1.0, 0.45), (-0.40, 0.18, 0.95)] {
            baths.colliders.push(Collider::cuboid_yaw(
                turned(at, yaw)(Vec3::new(0.0, high * 0.5, z)),
                Vec3::new(0.60, high, deep),
                yaw,
            ));
        }
    }
    baths
        .colliders
        .push(Collider::cylinder(PARASOL, 0.04, 2.12));

    lamps::iron(baths);

    // The clock: a dished steel case and a white face with twelve strokes and no figures.
    let (frame, at, r) = clock();
    let out = Quat::from_rotation_arc(Vec3::Y, frame.n);
    let middle = frame.at(at.x, at.y, 0.0);
    let mut case = Parts::new();
    case.turned(
        &[
            (r + 0.02, 0.0),
            (r + 0.03, 0.05),
            (r + 0.022, 0.07),
            (r + 0.002, 0.072),
            (r - 0.006, 0.058),
        ],
        56,
        middle,
        out,
    );
    let steel = baths.mats.steel;
    fixed(baths, "clock-case", case, steel);
    let mut face = Parts::new();
    face.turned(&[(r, 0.052), (0.0, 0.052)], 48, middle, out);
    fixed(baths, "clock-face", face, stuff.paint(0xe4e0d2));
    let mut strokes = Parts::new();
    for k in 0..60 {
        let a = k as f32 / 60.0 * TAU;
        let (long, wide) = if k % 5 == 0 {
            (0.07, 0.017)
        } else {
            (0.022, 0.005)
        };
        let way = frame.u * a.sin() + frame.v * a.cos();
        let turn = frame.rotation() * Quat::from_rotation_z(-a);
        strokes.cuboid(
            Vec3::new(wide, long, 0.002),
            middle + way * (r - 0.028 - long * 0.5) + frame.n * 0.0535,
            turn,
        );
    }
    let node = baths.fitting("clock-strokes", strokes.mesh(), stuff.matt(0x1c1f22));
    baths.no_shadow(node);
}

/// Adds a fitting that takes baked light of its own.
pub(super) fn fixed(
    baths: &mut Baths<'_, '_>,
    name: &str,
    parts: Parts,
    material: StandardMaterial,
) {
    let mesh = Geometry::custom(parts.mesh());
    baths.scene.add(Mesh::new(mesh, material).with_name(name));
}

/// Adds what differs: today's wrecks, and the same things as they were.
pub(super) fn years(scene: &mut Scene, mats: &Mats, stuff: &Stuff) -> Vec<Effect> {
    let mut effects = Vec::new();
    let mut show = |when: Trigger, nodes: Vec<NodeId>| {
        effects.extend(
            nodes
                .into_iter()
                .map(|node| Effect::new(when, 0.0, EffectKind::Show(node))),
        );
    };
    show(Trigger::Now, seats_now(scene, stuff));
    show(Trigger::Then, seats_then(scene, stuff));
    show(Trigger::Now, palms::palms(scene, stuff, false));
    show(Trigger::Then, palms::palms(scene, stuff, true));
    show(Trigger::Now, lamps::glasses(scene, stuff, false));
    show(Trigger::Then, lamps::glasses(scene, stuff, true));
    show(Trigger::Now, hands(scene, mats, stuff, false));
    show(Trigger::Then, hands(scene, mats, stuff, true));
    effects
}

/// The canvas of the chairs, gone grey, torn out of its frame on the first, and the parasol's
/// bare ribs.
fn seats_now(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let (mut wood, mut cloth) = (Parts::new(), [Parts::new(), Parts::new()]);
    for (at, yaw) in &CHAIRS[1..] {
        strays::chair(
            &mut Parts::new(),
            &mut cloth,
            turned(*at, *yaw),
            Quat::from_rotation_y(*yaw),
        );
    }
    // The first: one leg of the back has gone through at the pin, so it has come down sideways,
    // and what is left of the canvas hangs from the top bar in strips.
    let (at, yaw) = CHAIRS[0];
    let lean = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.23);
    let put = |p: Vec3| at + lean * p + Vec3::Y * 0.03;
    let side = lean * Vec3::X;
    let (low, back) = (Vec3::new(0.0, 0.0, 0.50), Vec3::new(0.0, 0.86, -0.50));
    let (heel, knee) = (Vec3::new(0.0, 0.0, -0.40), Vec3::new(0.0, 0.32, 0.46));
    for s in [-1.0_f32, 1.0] {
        let x = |w: f32| Vec3::X * (s * w);
        let top = if s > 0.0 { back } else { low.lerp(back, 0.44) };
        wood.strap(
            &[put(low + x(0.29)), put(top + x(0.29))],
            side,
            0.022,
            0.042,
        );
        wood.strap(
            &[put(heel + x(0.262)), put(knee + x(0.262))],
            side,
            0.022,
            0.042,
        );
    }
    // The piece that broke off, on the tiles beside it.
    let lost = at + Vec3::new(0.52, 0.022, -0.2);
    wood.strap(
        &[lost, lost + Vec3::new(-0.16, 0.004, -0.62)],
        Vec3::X,
        0.022,
        0.042,
    );
    for (p, wide) in [(low, 0.29), (heel, 0.262), (knee, 0.262)] {
        wood.rod(put(p - Vec3::X * wide), put(p + Vec3::X * wide), 0.0125, 10);
    }
    wood.rod(
        put(back + Vec3::X * 0.29),
        put(back + Vec3::new(-0.27, -0.11, 0.03)),
        0.0125,
        10,
    );
    for k in 0..6_usize {
        let x = 0.23 - 0.085 * k as f32;
        let h = |s: f32| ((k as f32 * 12.9898 + s).sin() * 43_758.547).fract().abs();
        let long = 0.22 + 0.5 * h(1.0);
        let top = back + Vec3::new(x, -0.02 - 0.2 * (0.29 - x) * 0.6, 0.012);
        let path: Vec<Vec3> = (0..=9)
            .map(|j| {
                let t = j as f32 / 9.0;
                let curl = 0.05 * (t * 5.0 + k as f32).sin() * t;
                let p = put(top) - Vec3::Y * (long * t) + lean * Vec3::new(curl, 0.0, 0.09 * t * t);
                p.with_y(p.y.max(0.012 + 0.004 * k as f32))
            })
            .collect();
        cloth[k % 2].strap(&path, side, 0.066 * (0.7 + 0.3 * h(2.0)), 0.0025);
    }
    // What fell out of it.
    for (k, (dx, dz, long)) in [
        (0.12_f32, 0.28_f32, 0.34_f32),
        (-0.2, 0.1, 0.26),
        (0.3, -0.4, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let from = at + Vec3::new(dx, 0.008, dz);
        let path: Vec<Vec3> = (0..=8)
            .map(|j| {
                let t = j as f32 / 8.0;
                from + Vec3::new(
                    0.06 * (t * 4.0).sin(),
                    0.02 * (t * 7.0).sin().abs(),
                    long * t,
                )
            })
            .collect();
        cloth[k % 2].strap(&path, Vec3::X, 0.06, 0.002);
    }
    let mut ribs = Parts::new();
    let hub = PARASOL + Vec3::Y * 2.06;
    for k in 0..8_u32 {
        let a = k as f32 / 8.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        // They hang, some of them bent, one gone.
        if k == 3 {
            continue;
        }
        let wide = if matches!(k, 1 | 2 | 4) { 0.62 } else { 0.2 };
        let path: Vec<Vec3> = (0..=6)
            .map(|j| {
                let t = j as f32 / 6.0;
                hub + out * (wide * t.sqrt()) - Vec3::Y * (0.95 * t * (1.0 - 0.45 * wide))
            })
            .collect();
        ribs.bent(&path, 0.0035, 6);
        if k % 2 == 0 {
            // A rag of the canvas on it.
            let rag: Vec<Vec3> = path.iter().take(5).map(|p| *p - Vec3::Y * 0.01).collect();
            cloth[0].strap(
                &rag,
                Vec3::new(-a.sin(), 0.3, a.cos()).normalize_or(Vec3::X),
                0.07,
                0.002,
            );
        }
    }
    let [a, b] = cloth;
    let canvas = |hex: u32| stuff.matt(hex).with_double_sided(true);
    vec![
        wood.spawn(scene, stuff.timber(0x6d5f4c), "wreck", STILL),
        a.spawn(scene, canvas(0x7a5f52), "wreck-cloth", STILL),
        b.spawn(scene, canvas(0x8f8a76), "wreck-cloth", STILL),
        ribs.spawn(scene, stuff.matt(0x5d4231), "wreck-ribs", STILL),
    ]
}

/// The same seats in August: striped canvas, and the parasol up.
fn seats_then(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let mut nodes = Vec::new();
    for (k, (at, yaw)) in CHAIRS.iter().enumerate() {
        let (mut wood, mut cloth) = (Parts::new(), [Parts::new(), Parts::new()]);
        strays::chair(
            &mut wood,
            &mut cloth,
            turned(*at, *yaw),
            Quat::from_rotation_y(*yaw),
        );
        if k == 0 {
            nodes.push(wood.spawn(scene, stuff.timber(0xb98a52), "seat", STILL));
        }
        let colours = [
            [0xd8402c, 0xf2ead2],
            [0x1f7fb4, 0xf2ead2],
            [0xe6a51e, 0xf2ead2],
        ][k];
        for (parts, colour) in cloth.into_iter().zip(colours) {
            let canvas = stuff.matt(colour).with_double_sided(true);
            nodes.push(parts.spawn(scene, canvas, "seat-cloth", STILL));
        }
    }
    let mut shade = [Sheet::new(), Sheet::new()];
    let mut ribs = Parts::new();
    let (reach, drop, high) = (1.16_f32, 0.36_f32, 2.12_f32);
    let canopy = |a: f32, t: f32| {
        let sag = (4.0 * a).sin().powi(2);
        let r = reach * t * (1.0 - 0.05 * sag * t);
        let y = high - drop * t.powf(1.7) - 0.028 * sag * t;
        PARASOL + Vec3::new(r * a.cos(), y, r * a.sin())
    };
    for gore in 0..8_u32 {
        let angle = |i: u32| (gore as f32 + i as f32 / 8.0) * TAU / 8.0;
        let sheet = &mut shade[(gore % 2) as usize];
        sheet.grid(8, 8, |i, j| {
            let (a, t) = (angle(i), 0.02 + 0.98 * j as f32 / 8.0);
            let e = 0.01;
            let n =
                (canopy(a + e, t) - canopy(a - e, t)).cross(canopy(a, t + e) - canopy(a, t - e));
            let n = if n.y < 0.0 { -n } else { n };
            (canopy(a, t), n.normalize_or(Vec3::Y), Vec2::new(a * t, t))
        });
        sheet.grid(8, 2, |i, j| {
            let (a, t) = (angle(i), j as f32 / 2.0);
            let fall = 0.1 + 0.035 * (i as f32 / 8.0 * PI).sin();
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            (
                canopy(a, 1.0) - Vec3::Y * (fall * t),
                out,
                Vec2::new(a, t * fall),
            )
        });
        let a = gore as f32 * TAU / 8.0;
        let rib: Vec<Vec3> = (0..=6)
            .map(|k| canopy(a, 0.06 + 0.93 * k as f32 / 6.0) - Vec3::Y * 0.007)
            .collect();
        ribs.bent(&rib, 0.0035, 5);
        ribs.rod(
            canopy(a, 0.5) - Vec3::Y * 0.01,
            PARASOL + Vec3::Y * 1.58,
            0.003,
            5,
        );
    }
    for (sheet, colour) in shade.into_iter().zip([0xe8b022_u32, 0xf4ecd6]) {
        let mut all = Parts::new();
        for mesh in sheet.finish() {
            all.add(&mesh, Mat4::IDENTITY);
        }
        let canvas = stuff
            .matt(colour)
            .with_double_sided(true)
            .with_translucency(0.45, colour);
        nodes.push(all.spawn(scene, canvas, "seat-shade", STILL));
    }
    nodes.push(ribs.spawn(scene, stuff.matt(0xe4e0d2), "seat-ribs", STILL));
    nodes
}

/// The hands of the clock: at twenty-five to three in August, off and gone but one today.
fn hands(scene: &mut Scene, mats: &Mats, stuff: &Stuff, going: bool) -> Vec<NodeId> {
    let (frame, at, r) = clock();
    let middle = frame.at(at.x, at.y, 0.056);
    let hand = |parts: &mut Parts, a: f32, long: f32, wide: f32, lift: f32| {
        let way = frame.u * a.sin() + frame.v * a.cos();
        parts.cuboid(
            Vec3::new(wide, long, 0.003),
            middle + way * (long * 0.5 - 0.045) + frame.n * lift,
            frame.rotation() * Quat::from_rotation_z(-a),
        );
    };
    let black = stuff.matt(0x15181b);
    let mut dark = Parts::new();
    if going {
        hand(
            &mut dark,
            (2.0 + 35.0 / 60.0) / 12.0 * TAU,
            r * 0.66,
            0.024,
            0.004,
        );
        hand(&mut dark, 35.0 / 60.0 * TAU, r * 0.95, 0.016, 0.008);
        dark.turned(
            &[(0.02, 0.0), (0.02, 0.016), (0.0, 0.018)],
            16,
            middle,
            Quat::from_rotation_arc(Vec3::Y, frame.n),
        );
        return vec![dark.spawn(scene, black, "clock-hands", STILL)];
    }
    // The hour hand has slipped round to hang straight down.
    hand(&mut dark, PI + 0.05, r * 0.66, 0.024, 0.004);
    // Cracks across the glass that was over it, as fine pale lines.
    let mut cracks = Parts::new();
    let hit = middle + frame.u * 0.11 + frame.v * 0.08 + frame.n * 0.006;
    for j in 0..7_u32 {
        let a = j as f32 * 0.92 + 0.4;
        let way = frame.u * a.cos() + frame.v * a.sin();
        let off = hit - middle;
        let b = off.dot(way);
        let long = -b
            + (b * b + (r - 0.012).powi(2) - off.length_squared())
                .max(0.0)
                .sqrt();
        let bend = frame.n.cross(way) * (0.02 * (j as f32 * 2.1).sin());
        cracks.strap(
            &[hit, hit + way * (long * 0.5) + bend, hit + way * long],
            frame.n.cross(way),
            0.0022,
            0.0006,
        );
    }
    vec![
        dark.spawn(scene, black, "clock-hands", STILL),
        cracks.spawn(scene, mats.glaze, "clock-cracks", STILL),
    ]
}

/// The names of what is too small or thin here for its shadow to be missed.
pub(super) const NO_SHADOW: [&str; 8] = [
    "clock-case",
    "lamp-opal",
    "lamp-shards",
    "clock-hands",
    "clock-cracks",
    "wreck-ribs",
    "seat-ribs",
    "palm-stalks",
];
