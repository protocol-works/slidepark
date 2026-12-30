//! Lost property: three things that belong on a head, and the shelf that keeps them today.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::super::{TRACKS, WRECK_Z, tram};
use super::sparing::board;
use super::state::{CAP, SHADES};
use super::{Kit, sheet};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;

/// The top of the shelf: its middle, and half of it. It stands at the near end of the queue, and looks at whoever comes in.
pub const TOP: Vec3 = Vec3::new(2.55, 1.0, 4.62);
const HALF: Vec2 = Vec2::new(0.65, 0.17);
/// Where one stands before it.
pub const BEFORE: Vec3 = Vec3::new(TOP.x, 0.0, TOP.z + 0.80);
/// The middle of its top as it is built: over the origin, with its front to `-Z`.
const HERE: Vec3 = Vec3::new(0.0, TOP.y, 0.0);

/// Where that stands in the shed.
fn stands() -> Pose3 {
    Pose3::new(TOP.with_y(0.0), Quat::from_rotation_y(PI))
}

/// `at`, on the shelf as it is built, in the shed.
fn in_the_shed(at: Vec3) -> Vec3 {
    let Pose3 { position, rotation } = stands();
    position + rotation * at
}

/// Where each of the three lies today. The clean places in the dust are painted for them.
pub fn homes() -> [Pose3; 3] {
    [
        Pose3::new(in_the_shed(HERE + Vec3::new(0.37, 0.042, 0.0)), Quat::from_rotation_x(-FRAC_PI_2)),
        Pose3::new(in_the_shed(HERE + Vec3::new(-0.01, 0.026, -0.03)), Quat::IDENTITY),
        // Somebody hung it over the headlamp of the wreck, the badge to whoever comes in.
        Pose3::new(
            Vec3::new(TRACKS[0] - 0.045, 1.345, WRECK_Z + tram::HALF_LEN + 0.115),
            Quat::from_rotation_z(0.10) * Quat::from_rotation_y(PI + 0.35),
        ),
    ]
}

/// From the middle of a head that is not there to the middle of thing `item`, for somebody who looks
/// along `-Z`.
pub fn sits(item: usize) -> Vec3 {
    match item {
        SHADES => Vec3::new(0.0, 0.025, -0.092),
        CAP => CAP_SITS,
        _ => Vec3::new(0.0, 0.005, 0.0),
    }
}

/// The headphones of a pocket cassette player: a steel band and two pads of orange foam.
pub fn headphones(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    let arc = |r: f32| -> Vec<Vec3> {
        (0..=12)
            .map(|i| {
                let a = PI * i as f32 / 12.0;
                Vec3::new(-r * a.cos(), r * a.sin() * 1.12, 0.0)
            })
            .collect()
    };
    let mut steel = Parts::new();
    steel.strap(&arc(0.083), Vec3::Z, 0.012, 0.0016);
    let mut black = Parts::new();
    let mut foam = Parts::new();
    for side in [1.0_f32, -1.0] {
        let ear = Vec3::new(side * 0.081, -0.022, 0.0);
        let out = Quat::from_rotation_z(-side * FRAC_PI_2);
        steel.rod(ear + Vec3::new(side * 0.004, 0.03, 0.0), ear, 0.0028, 6);
        black
            .block(
                Vec3::new(0.012, 0.03, 0.018),
                0.003,
                ear + Vec3::new(side * 0.006, 0.018, 0.0),
                Quat::IDENTITY,
            )
            .turned(
                &[
                    (0.0, 0.017),
                    (0.018, 0.016),
                    (0.024, 0.011),
                    (0.025, 0.004),
                    (0.022, 0.0),
                    (0.0, 0.0),
                ],
                20,
                ear,
                out,
            );
        foam.egg(
            Vec3::new(0.013, 0.028, 0.028),
            ear - Vec3::X * side * 0.006,
            Quat::IDENTITY,
        );
        // The lead leaves each pad and the two of them meet under the chin.
        black.bent(
            &[
                ear - Vec3::Y * 0.022,
                ear + Vec3::new(-side * 0.012, -0.055, -0.012),
                Vec3::new(0.0, -0.105, -0.022),
            ],
            0.0014,
            5,
        );
    }
    let parts = vec![
        steel.spawn(scene, kit.stuff.metal(0xc9c6c0, 0.3), "phones-band", home),
        black.spawn(scene, kit.stuff.plastic(0x24242a), "phones-cups", home),
        foam.spawn(scene, kit.stuff.matt(0xe8722c), "phones-foam", home),
    ];
    Item {
        name: "headphones",
        parts,
        half: Vec3::new(0.1, 0.1, 0.035),
        home,
        mass: 0.12,
        hold: Quat::from_rotation_y(0.4),
        nature: Nature::PLAIN,
    }
}

/// White plastic sunglasses with dark lenses.
pub fn sunglasses(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    let mut frame = Parts::new();
    let mut lens = Parts::new();
    let rim = |cx: f32| -> Vec<Vec3> {
        // Wide above and drawn in below, as they were worn that year.
        (0..=16)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / 16.0;
                let (s, c) = a.sin_cos();
                let wide = 0.029 + 0.004 * s;
                Vec3::new(cx + c * wide, s * 0.021, c * cx.signum() * 0.004)
            })
            .collect()
    };
    for side in [1.0_f32, -1.0] {
        let cx = side * 0.035;
        frame.bent(&rim(cx), 0.0046, 7);
        lens.egg(
            Vec3::new(0.0285, 0.0205, 0.0026),
            Vec3::new(cx, 0.0, 0.0008),
            Quat::from_rotation_y(-side * 0.1),
        );
        // One glint, always in the same corner.
        frame.rod(
            Vec3::new(cx - 0.014, 0.003, -0.0022),
            Vec3::new(cx - 0.005, 0.012, -0.0022),
            0.0011,
            6,
        );
        let hinge = Vec3::new(side * 0.068, 0.009, 0.006);
        frame.bent(
            &[
                hinge,
                hinge + Vec3::new(side * 0.004, 0.0, 0.05),
                hinge + Vec3::new(side * 0.002, -0.002, 0.095),
                hinge + Vec3::new(-side * 0.003, -0.022, 0.13),
            ],
            0.004,
            6,
        );
    }
    frame.bent(
        &[
            Vec3::new(-0.008, 0.006, 0.0),
            Vec3::new(0.0, 0.0095, -0.002),
            Vec3::new(0.008, 0.006, 0.0),
        ],
        0.003,
        6,
    );
    let parts = vec![
        frame.spawn(scene, kit.stuff.plastic(0xf2efe6), "shades-frame", home),
        lens.spawn(
            scene,
            kit.stuff.plastic(0x15181c).with_roughness(0.06),
            "shades-lens",
            home,
        ),
    ];
    Item {
        name: "sunglasses",
        parts,
        half: Vec3::new(0.075, 0.025, 0.07),
        home,
        mass: 0.05,
        hold: Quat::from_rotation_y(PI + 0.3) * Quat::from_rotation_x(0.2),
        nature: Nature::PLAIN,
    }
}

/// How the cap of the conductor sits over the middle of a head that is not there.
pub const CAP_SITS: Vec3 = Vec3::new(0.0, 0.055, 0.0);

/// The cap of a tram conductor: blue serge, a red band, a black peak and a brass badge.
pub fn cap(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    Item {
        name: "cap",
        parts: cap_parts(scene, &kit.stuff, kit.brass, home),
        half: Vec3::new(0.12, 0.05, 0.12),
        home,
        mass: 0.2,
        hold: Quat::from_rotation_x(0.25),
        nature: Nature::PLAIN,
    }
}

/// What it is made of: he wears the same one on the ride.
pub fn cap_parts(scene: &mut Scene, stuff: &Stuff, brass_of: StandardMaterial, home: Pose3) -> Vec<NodeId> {
    let mut cloth = Parts::new();
    cloth.turned(
        &[
            (0.094, 0.0),
            (0.095, 0.042),
            (0.112, 0.062),
            (0.129, 0.078),
            (0.131, 0.084),
            (0.120, 0.089),
            (0.060, 0.094),
            (0.0, 0.092),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut band = Parts::new();
    band.turned(
        &[
            (0.0955, 0.004),
            (0.0972, 0.008),
            (0.0975, 0.034),
            (0.096, 0.039),
        ],
        36,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut peak = Parts::new();
    // Both faces of the peak: a crescent that dips to the front.
    for (face, lift) in [(1.0_f32, 0.0015_f32), (-1.0, -0.0015)] {
        peak.sheet(20, 4, |u, v| {
            let u = if face > 0.0 { u } else { 1.0 - u };
            let a = (u - 0.5) * 2.2;
            let out = 0.094 + 0.056 * v * (1.0 - (a / 1.1).powi(2)).max(0.0).sqrt();
            let dip = 0.004 - 0.030 * v * (a * 1.2).cos().max(0.0);
            let at = Vec3::new(-a.sin() * out, dip + lift, -a.cos() * out);
            (at, [u * 0.2, v * 0.06])
        });
    }
    let mut brass = Parts::new();
    let front = Vec3::new(0.0, 0.026, -0.0985);
    brass
        .turned(
            &[
                (0.0, 0.004),
                (0.010, 0.0035),
                (0.0145, 0.0015),
                (0.015, 0.0),
            ],
            20,
            front,
            Quat::from_rotation_x(-FRAC_PI_2),
        )
        .bent(
            &[
                Vec3::new(-0.092, 0.006, -0.030),
                Vec3::new(-0.055, 0.008, -0.082),
                Vec3::new(0.0, 0.008, -0.1005),
                Vec3::new(0.055, 0.008, -0.082),
                Vec3::new(0.092, 0.006, -0.030),
            ],
            0.0024,
            6,
        );
    vec![
        cloth.spawn(scene, stuff.matt(0x2b3654), "cap-cloth", home),
        band.spawn(scene, stuff.matt(0x8c2a2c), "cap-band", home),
        peak.spawn(scene, stuff.plastic(0x121214).with_roughness(0.2), "cap-peak", home),
        brass.spawn(scene, brass_of, "cap-brass", home),
    ]
}

/// Where the bulb of the lamp over the shelf is, and what it gives: its colour, how much and how far.
const BULB: Vec3 = Vec3::new(-0.30, TOP.y + 0.335, -0.02);
pub fn bulb() -> Vec3 {
    in_the_shed(BULB)
}
pub const GLOW: (u32, f32, f32) = (0xffc684, 0.55, 2.6);
/// How bright the bulb itself is.
pub const BRIGHT: f32 = 3.0;

/// A small lamp on a bent neck, screwed to the end of the shelf: somebody still leaves it on.
pub fn lamp(scene: &mut Scene, kit: &Kit) -> [NodeId; 2] {
    let foot = Vec3::new(HERE.x - HALF.x + 0.05, TOP.y, HERE.z + HALF.y - 0.045);
    let hood = BULB + Vec3::Y * 0.03;
    let mut iron = Parts::new();
    iron.turned(
        &[(0.030, 0.0), (0.030, 0.006), (0.012, 0.014), (0.0, 0.016)],
        18,
        foot,
        Quat::IDENTITY,
    )
    .bent(
        &[
            foot + Vec3::Y * 0.01,
            foot + Vec3::new(0.0, 0.20, 0.004),
            foot + Vec3::new(0.02, 0.345, -0.01),
            foot + Vec3::new(0.10, 0.435, -0.05),
            hood + Vec3::new(-0.045, 0.095, 0.02),
            hood + Vec3::Y * 0.05,
        ],
        0.0055,
        8,
    )
    // The shade: enamel, open below, and seen from within as well.
    .turned(
        &[
            (0.078, -0.022),
            (0.066, 0.004),
            (0.034, 0.034),
            (0.017, 0.048),
            (0.013, 0.066),
            (0.0, 0.068),
        ],
        24,
        hood,
        Quat::IDENTITY,
    )
    .turned(
        &[
            (0.0, 0.044),
            (0.031, 0.031),
            (0.063, 0.002),
            (0.078, -0.022),
        ],
        24,
        hood,
        Quat::IDENTITY,
    );
    let mut bulb = Parts::new();
    bulb.egg(Vec3::new(0.017, 0.022, 0.017), BULB, Quat::IDENTITY);
    let still = stands();
    let warm = kit.stuff.matt(0xffe2b4).with_emissive(BRIGHT);
    [
        iron.spawn(scene, kit.stuff.plastic(0x23302a), "lost-lamp", still),
        bulb.spawn(scene, warm, "lost-bulb", still),
    ]
}

/// Near which places a lamp under the roof burns today that has been dead for thirty years: over the
/// way in, and further down the shed.
pub const BURN: [Vec3; 3] = [
    Vec3::new(0.0, 6.0, 5.0),
    Vec3::new(5.6, 6.0, 5.0),
    Vec3::new(0.0, 6.0, -5.0),
];
/// Their light: its colour, how bright it is and how far it goes.
pub const BURNS: (u32, f32, f32) = (0xffb870, 13.0, 13.0);

/// The light on the cap: from where, seen from that, its colour, how bright and how far it is.
pub const BY_THE_CAP: Vec3 = Vec3::new(0.30, 0.42, 0.80);
pub const SMOULDERS: (u32, f32, f32) = (0xffb060, 3.4, 3.0);

/// Those of `bulbs` that are next to [`BURN`].
pub fn burning(bulbs: &[Vec3]) -> [Vec3; BURN.len()] {
    BURN.map(|near| {
        (bulbs.iter().copied())
            .min_by(|a, b| a.distance(near).total_cmp(&b.distance(near)))
            .unwrap_or(near)
    })
}

/// The glass of those, lit.
pub fn lit(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut glass = Parts::new();
    for bulb in kit.bulbs {
        glass.egg(Vec3::splat(0.052), bulb, Quat::IDENTITY);
    }
    // And the one in the lamp of the wreck.
    glass.egg(
        Vec3::splat(0.022),
        Vec3::new(TRACKS[0], 1.165, WRECK_Z + tram::HALF_LEN + 0.03 + 0.150),
        Quat::IDENTITY,
    );
    glass.spawn(
        scene,
        kit.stuff.matt(0xffd9a0).with_emissive(6.0),
        "late-bulbs",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}

/// The shelf, the board with its name over it, and the dust and the tags there are on it today.
pub fn shelf(scene: &mut Scene, kit: &Kit) -> [NodeId; 3] {
    let still = stands();
    let mut wood = Parts::new();
    for y in [HERE.y, 0.58, 0.16] {
        let size = Vec3::new(HALF.x * 2.0, 0.026, HALF.y * 2.0);
        board(&mut wood, size, 0.004, HERE.with_y(y - 0.013), Quat::IDENTITY);
    }
    for x in [-1.0_f32, 0.0, 1.0] {
        board(
            &mut wood,
            Vec3::new(0.024, HERE.y - 0.026, HALF.y * 2.0 - 0.02),
            0.004,
            Vec3::new(
                HERE.x + x * (HALF.x - 0.012),
                (HERE.y - 0.026) * 0.5,
                HERE.z + 0.005,
            ),
            Quat::IDENTITY,
        );
    }
    // A back of boards, and a rail that nothing falls over.
    for k in 0..5 {
        board(
            &mut wood,
            Vec3::new(HALF.x * 2.0 - 0.03, 0.176, 0.012),
            0.003,
            Vec3::new(HERE.x, 0.1 + 0.18 * k as f32, HERE.z + HALF.y - 0.01),
            Quat::IDENTITY,
        );
    }
    wood.rod(
        Vec3::new(HERE.x - HALF.x + 0.02, HERE.y + 0.05, HERE.z + HALF.y - 0.012),
        Vec3::new(HERE.x + HALF.x - 0.02, HERE.y + 0.05, HERE.z + HALF.y - 0.012),
        0.006,
        8,
    );
    for x in [-1.0_f32, 1.0] {
        let foot = Vec3::new(HERE.x + x * (HALF.x - 0.02), HERE.y, HERE.z + HALF.y - 0.012);
        wood.rod(foot, foot + Vec3::Y * 0.05, 0.005, 8);
    }
    // The posts and the frame of the sign over it.
    for x in [-1.0_f32, 1.0] {
        let post = Vec3::new(x * 0.655, (HEAD.y + 0.15) * 0.5, HALF.y - 0.02);
        board(&mut wood, Vec3::new(0.04, HEAD.y + 0.15, 0.045), 0.005, post, Quat::IDENTITY);
    }
    board(&mut wood, Vec3::new(1.40, 0.235, 0.03), 0.004, HEAD, Quat::IDENTITY);
    let wood = wood.spawn(scene, kit.wood, "lost-shelf", still);

    // Forty years of dust, and where something kept it off.
    let (mut dust, mut gone) = (Parts::new(), Parts::new());
    dust.card(
        HERE + Vec3::Y * 0.0015,
        Vec3::NEG_X * (HALF.x * 2.0 - 0.01),
        Vec3::Z * (HALF.y * 2.0 - 0.03),
        sheet::DUST,
    );
    // The tags hang over the front edge: two of them are tied to things that are still there.
    for (k, x) in ALONG.into_iter().enumerate() {
        let knot = Vec3::new(HERE.x + x, HERE.y + 0.003, HERE.z - HALF.y - 0.003);
        let lean = Quat::from_rotation_z([0.10, -0.07][k.min(1)]) * Quat::from_rotation_y(PI);
        let (right, up) = (lean * Vec3::X * 0.12, lean * Vec3::Y * 0.05);
        if k == 2 {
            // Where the cap lay stands a card, for whoever takes the other two: where it hangs, and which way that is.
            let foot = HERE + Vec3::new(x, 0.004, 0.02);
            let back = Vec3::new(0.0, 0.27, 0.075);
            let wide = Vec3::X * 0.27 * 96.0 / 180.0 * 1.04;
            dust.card(foot + back * 0.5, -wide, back, sheet::CAP_CARD);
            // The same from behind, for whoever comes from the queue. Only the arrow is the other way round there.
            let [left, top, right, bottom] = sheet::CAP_CARD;
            let over = top + (bottom - top) * (1.0 - ARROW);
            let behind = Vec3::Z * 0.002;
            gone.card(foot + behind + back * (0.5 + ARROW * 0.5), wide, back * (1.0 - ARROW), [left, top, right, over])
                .card(foot + behind + back * ARROW * 0.5, wide, back * ARROW, [right, over, left, bottom]);
            continue;
        }
        dust.card(
            knot - Vec3::new(0.0, 0.052, 0.002),
            right,
            up,
            sheet::TAGS[k],
        );
        dust.rod(knot, knot - right * 0.38 - Vec3::Y * 0.047, 0.0012, 4)
            .rod(knot, knot + Vec3::Z * [0.12, 0.13][k.min(1)], 0.0012, 4);
    }
    let dust = dust.spawn(scene, kit.sheet, "lost-tags", still);
    // The lamp is on the other side of it, and shines through the paper.
    let paper = StandardMaterial { emissive_map: kit.sheet.albedo_map, ..kit.sheet }.with_emissive(0.32);
    [wood, dust, gone.spawn(scene, paper, "lost-card", still)]
}

/// How much of the card at the bottom is its arrow.
const ARROW: f32 = 0.225;

/// The middle of the print the cap has left in the dust.
pub fn print() -> Vec3 {
    in_the_shed(HERE + Vec3::X * ALONG[2])
}

/// Along the front edge of the shelf, from its middle: where the headphones and the sunglasses lie, and a cap once did.
const ALONG: [f32; 3] = [0.37, -0.01, -0.43];

/// Where the board with the name of the shelf is, over it on two posts, and how large.
const HEAD: Vec3 = Vec3::new(0.0, 1.98, HALF.y - 0.03);
const NAME: Vec2 = Vec2::new(1.34, 0.187);

/// What says what the shelf is for: an enamel sign over it, to be read from where one comes in and from the queue, and
/// the labels of 1988, which wait for somebody to lose something.
pub fn sign(scene: &mut Scene, kit: &Kit) -> [NodeId; 2] {
    let still = stands();
    let mut sign = Parts::new();
    for side in [-1.0_f32, 1.0] {
        sign.card(HEAD + Vec3::Z * side * 0.0165, Vec3::X * side * NAME.x, Vec3::Y * NAME.y, sheet::NAME);
    }
    let mut labels = Parts::new();
    for (k, x) in ALONG.into_iter().enumerate() {
        // Flat on the boards, to be read by whoever stands before them, in the light of the lamp.
        let at = Vec3::new(HERE.x + x, HERE.y + 0.0025, HERE.z - 0.045);
        labels.card(at, Vec3::NEG_X * 0.20, Vec3::Z * 0.0906, sheet::LABELS[k]);
    }
    [
        sign.spawn(scene, kit.sheet, "lost-sign", still),
        labels.spawn(scene, kit.sheet, "lost-labels", still),
    ]
}

/// The lamp the cap hangs on, close to: a drum with a rolled rim, and a bowl that has gone blind. It covers the
/// one the wreck, which stands at `car`, was built with.
pub fn wreck_lamp(scene: &mut Scene, kit: &Kit, car: Mat4) -> NodeId {
    let mut lamp = Parts::new();
    let nose = Vec3::new(0.0, 1.18, tram::HALF_LEN + 0.03);
    let out = Quat::from_rotation_x(FRAC_PI_2);
    lamp.turned(
        &[
            (0.156, 0.0),
            (0.176, 0.096),
            (0.179, 0.104),
            (0.174, 0.112),
            (0.174, 0.150),
            (0.192, 0.158),
            (0.199, 0.172),
            (0.197, 0.190),
            (0.186, 0.206),
            (0.170, 0.212),
            (0.154, 0.206),
            (0.148, 0.190),
            (0.132, 0.164),
            (0.108, 0.140),
            (0.078, 0.122),
            (0.046, 0.112),
            (0.030, 0.110),
            (0.028, 0.130),
            (0.020, 0.134),
            (0.0, 0.134),
        ],
        56,
        nose,
        out,
    );
    for k in 0..8 {
        let a = (k as f32 + 0.5) * PI * 0.25;
        let at = nose + Vec3::new(a.cos() * 0.186, a.sin() * 0.186, 0.200);
        lamp.bead(0.0075, at, Quat::IDENTITY);
    }
    let (_, turn, at) = car.to_scale_rotation_translation();
    lamp.spawn(scene, kit.stuff.metal(0x6e5644, 0.62), "wreck-lamp", Pose3::new(at, turn))
}
