//! The switchboard behind the tram: a slate panel in an iron frame with a voltmeter, the clips for
//! the main fuse and a two-bladed knife switch; and the fuse that goes into it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::puzzle::{BOARD_Z, Power};
use super::{HALF_W, TRACKS};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things;

/// Length of the fuse over its caps.
pub const FUSE: f32 = 0.34;
/// How far apart the two blades of the switch are.
const POLES: f32 = 0.045;
/// How far the switch is thrown.
const THROW: f32 = 1.15;

/// Where things are on the sheet of printed faces: the left, top, right and bottom of each.
const DIAL: [f32; 4] = [0.0, 0.0, 0.5, 0.5];
const PLAQUE: [f32; 4] = [0.5, 0.0, 1.0, 0.1621];
const WRAPPER: [f32; 4] = [0.0, 0.502, 0.5, 1.0];
const SLATE: [f32; 4] = [0.502, 0.502, 0.998, 0.998];
/// The three engraved labels.
const fn label(k: usize) -> [f32; 4] {
    let top = 0.166 + 0.09766 * k as f32;
    [0.5, top, 1.0, top + 0.0937]
}

/// What the puzzle needs to know about the board.
pub struct Board {
    /// The middle of the panel.
    pub middle: Vec3,
    /// Where the middle of the fuse goes.
    pub fuse: Vec3,
    /// What the player takes hold of.
    pub handle: Vec3,
    /// The blades and the handle.
    pub switch: Vec<NodeId>,
    /// What the power does to it.
    pub effects: Vec<Effect>,
}

/// Builds the board on the east wall and hangs the switch open.
pub fn build(scene: &mut Scene, power: &Power) -> Board {
    let origin = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let middle = Vec3::new(HALF_W - 0.1, 1.27, BOARD_Z);
    // On the panel: to the right and up as one stands before it, and out towards one.
    let on = |right: f32, up: f32, out: f32| middle + Vec3::new(-out, up, right);
    // The shed is dark: bare metal has little to reflect, so these are the shared, duller ones.
    let copper = power.stuff.metal(0xc2703f, 0.4);
    let bright = power.stuff.metal(0xcfa050, 0.34);
    let dark = kit::plain(0x161412, 0.6, 0.0);
    let (mut iron, mut brass, mut china) = (Parts::new(), Parts::new(), Parts::new());
    let (mut black, mut bars, mut print) = (Parts::new(), Parts::new(), Parts::new());

    // --- The panel and its frame, stood off the bricks on four feet. ------------------------
    black.cuboid(
        Vec3::new(0.05, 1.15, 1.0),
        on(0.0, 0.0, -0.046),
        Quat::IDENTITY,
    );
    print.card(on(0.0, 0.0, -0.020), Vec3::Z, Vec3::Y * 1.15, SLATE);
    for side in [-1.0_f32, 1.0] {
        iron.block(
            Vec3::new(0.09, 1.23, 0.045),
            0.008,
            on(0.522 * side, 0.0, -0.04),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.09, 0.045, 1.089),
            0.008,
            on(0.0, 0.5925 * side, -0.04),
            Quat::IDENTITY,
        );
        for up in [-0.5925_f32, 0.0, 0.5925] {
            // Coach bolts through the frame.
            let at = on(0.522 * side, up, 0.005);
            brass.egg(Vec3::new(0.007, 0.011, 0.011), at, Quat::IDENTITY);
        }
    }

    // The feed, up the wall (clamped to the brickwork) and away towards the overhead line.
    iron.rod(on(0.3, 0.6, -0.03), on(0.3, 3.6, -0.03), 0.03, 10);
    iron.rod(
        on(0.3, 3.6, -0.03),
        Vec3::new(TRACKS[1], 5.1, BOARD_Z + 0.3),
        0.022,
        8,
    );
    for up in [1.15_f32, 2.15, 3.15] {
        iron.block(
            Vec3::new(0.1, 0.05, 0.11),
            0.006,
            on(0.3, up, -0.055),
            Quat::IDENTITY,
        );
    }
    // And the way out of it, down the wall to the floor.
    iron.rod(on(-0.2, -0.6, -0.03), on(-0.2, -1.26, -0.03), 0.026, 10)
        .rod(on(-0.2, -1.255, -0.03), on(-0.2, -1.235, -0.03), 0.045, 12);
    iron.block(
        Vec3::new(0.1, 0.045, 0.1),
        0.006,
        on(-0.2, -0.95, -0.055),
        Quat::IDENTITY,
    );
    china
        .turned(
            &[
                (0.0, 0.0),
                (0.05, 0.0),
                (0.056, 0.02),
                (0.044, 0.045),
                (0.052, 0.07),
                (0.036, 0.11),
                (0.0, 0.11),
            ],
            18,
            on(0.3, 0.612, -0.03),
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.04, 0.0),
                (0.055, 0.03),
                (0.04, 0.06),
                (0.055, 0.09),
                (0.04, 0.12),
                (0.0, 0.12),
            ],
            18,
            Vec3::new(TRACKS[1], 5.07, BOARD_Z + 0.3),
            Quat::IDENTITY,
        );

    // --- The voltmeter: an iron case with a brass rim and a printed face. --------------------
    let meter = |out: f32| on(0.25, 0.335, out);
    let outwards = Quat::from_rotation_z(FRAC_PI_2);
    black.turned(
        &[
            (0.0, 0.0),
            (0.112, 0.0),
            (0.112, 0.022),
            (0.104, 0.03),
            (0.0, 0.03),
        ],
        40,
        meter(-0.02),
        outwards,
    );
    brass.turned(
        &[
            (0.096, 0.026),
            (0.106, 0.03),
            (0.108, 0.04),
            (0.102, 0.046),
            (0.096, 0.044),
            (0.094, 0.034),
            (0.096, 0.026),
        ],
        40,
        meter(-0.02),
        outwards,
    );
    print.dial(meter(0.012), Vec3::Z * 0.097, Vec3::Y * 0.097, 0.0, DIAL);
    brass.egg(Vec3::new(0.007, 0.010, 0.010), meter(0.019), Quat::IDENTITY);
    let mut needle = Parts::new();
    needle
        .cone(Vec3::NEG_Y * 0.022, Vec3::Y * 0.072, 0.0028, 0.0008, 6)
        .rod(Vec3::NEG_Y * 0.03, Vec3::NEG_Y * 0.016, 0.0055, 8);
    let nought = Quat::from_rotation_x(-2.2);
    let needle = needle.spawn(
        scene,
        dark,
        "switchboard-needle",
        Pose3::new(meter(0.017), nought),
    );

    // --- The plaque, the labels, the pilot lamp. --------------------------------------------
    let mut tag = |at: Vec3, wide: f32, tall: f32, part: [f32; 4]| {
        print.card(at - Vec3::X * 0.0062, Vec3::Z * wide, Vec3::Y * tall, part);
        black.cuboid(
            Vec3::new(0.006, tall + 0.006, wide + 0.006),
            at - Vec3::X * 0.003,
            Quat::IDENTITY,
        );
        for end in [-1.0_f32, 1.0] {
            let screw = at + Vec3::new(-0.0065, 0.0, end * (wide * 0.5 - 0.0085));
            brass.egg(Vec3::new(0.002, 0.0038, 0.0038), screw, Quat::IDENTITY);
        }
    };
    tag(on(-0.06, 0.485, -0.02), 0.34, 0.11, PLAQUE);
    tag(on(0.25, -0.245, -0.02), 0.20, 0.0366, label(0));
    tag(on(-0.24, 0.264, -0.02), 0.10, 0.0183, label(1));
    tag(on(0.25, -0.37, -0.02), 0.32, 0.06, label(2));
    let lens = on(-0.24, 0.335, 0.0);
    black.turned(
        &[
            (0.0, 0.0),
            (0.05, 0.0),
            (0.05, 0.012),
            (0.042, 0.018),
            (0.0, 0.018),
        ],
        24,
        on(-0.24, 0.335, -0.02),
        outwards,
    );
    brass.turned(
        &[
            (0.030, 0.0),
            (0.040, 0.0),
            (0.040, 0.012),
            (0.034, 0.022),
            (0.030, 0.018),
            (0.030, 0.0),
        ],
        24,
        on(-0.24, 0.335, -0.003),
        outwards,
    );
    let mut pilot = Parts::new();
    pilot.egg(Vec3::new(0.026, 0.031, 0.031), lens, Quat::IDENTITY);
    let pilot = scene.add(
        Mesh::new(
            Geometry::custom(pilot.mesh()),
            StandardMaterial::emissive_hex(0xffb347, 0.0),
        )
        .with_name("pilot-lamp")
        .with_cast_shadow(false),
    );

    // --- The clips of the fuse: sprung brass on porcelain blocks, open to the front. ----------
    let fuse = on(0.25, 0.02, 0.06);
    for end in [-1.0_f32, 1.0] {
        let at = fuse + Vec3::Y * (end * (FUSE * 0.5 - 0.03));
        china.block(
            Vec3::new(0.034, 0.062, 0.088),
            0.006,
            at.with_x(middle.x + 0.004),
            Quat::IDENTITY,
        );
        brass.cuboid(
            Vec3::new(0.02, 0.036, 0.03),
            at + Vec3::X * 0.056,
            Quat::IDENTITY,
        );
        let round: Vec<Vec3> = (0..=16)
            .map(|k| {
                // From one lip, round the back of the cap, to the other.
                let turn = -2.2 + 4.4 * k as f32 / 16.0;
                let flare = 0.0495 + 0.010 * ((turn.abs() - 1.75) / 0.45).clamp(0.0, 1.0);
                at + Vec3::new(turn.cos() * flare, 0.0, turn.sin() * flare)
            })
            .collect();
        brass.strap(&round, Vec3::Y, 0.036, 0.0035);
    }

    // --- The knife switch: two blades that swing up into two pairs of leaves. ------------------
    let hinge = on(-0.24, -0.20, 0.035);
    let reach = 0.40;
    for (up, tall) in [(0.0, 0.05), (reach, 0.055)] {
        let foot = hinge + Vec3::Y * up;
        china.block(
            Vec3::new(0.034, 0.075, 0.17),
            0.007,
            foot.with_x(middle.x + 0.004),
            Quat::IDENTITY,
        );
        for pole in [-POLES, POLES] {
            brass.block(
                Vec3::new(0.012, tall + 0.008, 0.036),
                0.002,
                foot + Vec3::new(0.016, 0.0, pole),
                Quat::IDENTITY,
            );
            for leaf in [-1.0_f32, 1.0] {
                let at = foot + Vec3::new(-0.008, 0.0, pole + leaf * 0.0062);
                brass.cuboid(Vec3::new(0.046, tall, 0.0035), at, Quat::IDENTITY);
            }
        }
        if up == 0.0 {
            let pin = Vec3::Z * (POLES + 0.016);
            brass.rod(foot - pin, foot + pin, 0.006, 10);
        }
    }
    // The bars that tie the fuse to the switch, let into the slate, and what leaves below.
    for up in [0.16_f32, -0.125] {
        bars.block(
            Vec3::new(0.012, 0.026, 0.40),
            0.002,
            on(0.02, up, -0.015),
            Quat::IDENTITY,
        );
        for right in [-0.15_f32, 0.0, 0.16] {
            brass.rod(on(right, up, -0.01), on(right, up, 0.0), 0.0085, 6);
        }
    }
    for pole in [-POLES, POLES] {
        // Two cloth-covered leads from the foot of the switch, round and out at the bottom.
        let from = on(-0.24 + pole, -0.235, 0.0);
        let to = on(-0.2 + 0.5 * pole, -0.565, -0.01);
        black.bent(
            &[
                from,
                from + Vec3::new(-0.03, -0.05, 0.0),
                on(-0.24 + 1.5 * pole, -0.40, 0.028),
                to + Vec3::new(-0.02, 0.07, 0.0),
                to,
            ],
            0.0085,
            8,
        );
    }
    // Four lesser circuits in a row at the bottom right, each a stud with its nuts.
    for k in 0..4 {
        let right = 0.13 + 0.08 * k as f32;
        china.turned(
            &[(0.0, 0.0), (0.024, 0.0), (0.022, 0.012), (0.0, 0.012)],
            16,
            on(right, -0.445, -0.02),
            outwards,
        );
        brass
            .rod(
                on(right, -0.445, -0.01),
                on(right, -0.445, 0.032),
                0.0055,
                8,
            )
            .rod(
                on(right, -0.445, -0.004),
                on(right, -0.445, 0.008),
                0.0125,
                6,
            )
            .rod(on(right, -0.445, 0.013), on(right, -0.445, 0.021), 0.011, 6);
    }

    iron.spawn(scene, power.iron, "switchboard-frame", origin);
    brass.spawn(scene, bright, "switchboard-brass", origin);
    china.spawn(
        scene,
        power.porcelain.with_color_hex(0xe8e0cf),
        "switchboard-china",
        origin,
    );
    black.spawn(scene, dark, "switchboard", origin);
    bars.spawn(scene, copper, "switchboard-busbars", origin);
    print.spawn(scene, power.print, "switchboard-print", origin);

    // --- What moves: the blades with their bridge, and the turned handle. ---------------------
    let (mut blades, mut handle) = (Parts::new(), Parts::new());
    for pole in [-POLES, POLES] {
        blades
            .cuboid(
                Vec3::new(0.026, reach + 0.03, 0.0052),
                Vec3::new(-0.008, reach * 0.5, pole),
                Quat::IDENTITY,
            )
            .rod(
                Vec3::new(-0.008, 0.0, pole - 0.004),
                Vec3::new(-0.008, 0.0, pole + 0.004),
                0.016,
                14,
            );
    }
    let bridge = Vec3::new(-0.038, reach * 0.80, 0.0);
    blades.rod(bridge, bridge - Vec3::X * 0.05, 0.0075, 10);
    handle
        .block(
            Vec3::new(0.034, 0.034, 2.0 * POLES + 0.03),
            0.006,
            bridge,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.015, 0.0),
                (0.017, 0.008),
                (0.012, 0.018),
                (0.013, 0.045),
                (0.020, 0.085),
                (0.021, 0.108),
                (0.014, 0.126),
                (0.0, 0.131),
            ],
            20,
            bridge - Vec3::X * 0.035,
            outwards,
        );
    let open = Quat::from_rotation_z(THROW);
    let pose = Pose3::new(hinge, open);
    let switch = vec![
        blades.spawn(scene, copper, "knife-switch", pose),
        handle.spawn(
            scene,
            kit::plain(0xc0392a, 0.34, 0.0),
            "knife-switch-grip",
            pose,
        ),
    ];

    let mut effects: Vec<Effect> = switch
        .iter()
        .map(|&node| {
            let turn = EffectKind::Turn {
                node,
                base: open,
                axis: Vec3::Z,
                angle: -THROW,
            };
            Effect::new(Trigger::Step(1), 0.3, turn)
        })
        .collect();
    effects.extend([
        Effect::new(
            Trigger::Solved,
            0.2,
            EffectKind::Glow {
                node: pilot,
                from: 0.0,
                to: 14.0,
            },
        )
        .after(0.3),
        // The needle comes up to 560 volts.
        Effect::new(
            Trigger::Solved,
            0.7,
            EffectKind::Turn {
                node: needle,
                base: nought,
                axis: Vec3::X,
                angle: 4.4 * 560.0 / 600.0,
            },
        )
        .after(0.3),
    ]);
    // It hangs in the shade of the wall: only its frame throws shadows.
    let flush = |name: &str| {
        name.starts_with("switchboard") && name != "switchboard-frame" || name.starts_with("knife-")
    };
    for node in kit::find_all(scene, flush) {
        things::unshadowed(scene, node);
    }
    Board {
        middle,
        fuse,
        handle: hinge + open * (bridge - Vec3::X * 0.06),
        switch,
        effects,
    }
}

/// The main fuse, lying along `X`: ribbed porcelain, a printed wrapper, and brass caps with a blade
/// at each end.
pub fn fuse(scene: &mut Scene, power: &Power, home: Pose3) -> Vec<NodeId> {
    const HALF: f32 = FUSE * 0.5;
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let (mut body, mut caps, mut paper) = (Parts::new(), Parts::new(), Parts::new());
    let mut profile = vec![(0.0, -HALF + 0.03), (0.039, -HALF + 0.03)];
    for end in [-1.0_f32, 1.0] {
        // Three ribs between the cap and the wrapper, in order from the bottom up.
        for k in 0..3 {
            let k = if end < 0.0 { k } else { 2 - k } as f32;
            let at = end * (HALF - 0.064 - 0.011 * k);
            for (r, d) in [
                (0.0385, -0.0048),
                (0.0435, -0.0022),
                (0.0435, 0.0022),
                (0.0385, 0.0048),
            ] {
                profile.push((r, at + d));
            }
        }
    }
    profile.extend([(0.039, HALF - 0.03), (0.0, HALF - 0.03)]);
    body.turned(&profile, 28, Vec3::ZERO, along);
    for end in [-1.0_f32, 1.0] {
        let turn = Quat::from_rotation_z(-FRAC_PI_2 * end);
        caps.turned(
            &[
                (0.039, 0.0),
                (0.0485, 0.0),
                (0.0500, 0.003),
                (0.0485, 0.006),
                (0.0462, 0.008),
                (0.0462, 0.046),
                (0.0435, 0.0505),
                (0.0, 0.0515),
            ],
            28,
            Vec3::X * (end * (HALF - 0.0585)),
            turn,
        )
        .block(
            Vec3::new(0.014, 0.004, 0.034),
            0.0012,
            Vec3::X * (end * (HALF - 0.002)),
            Quat::IDENTITY,
        );
        for k in 0..2 {
            // The two pins that hold the cap.
            let around = k as f32 * PI + 0.6;
            let out = Vec3::new(0.0, around.sin(), around.cos());
            caps.egg(
                Vec3::splat(0.004),
                Vec3::X * (end * (HALF - 0.03)) + out * 0.0462,
                Quat::IDENTITY,
            );
        }
    }
    // The wrapper goes round once and carries its print twice.
    for side in 0..2 {
        paper.sheet(1, 14, |u, v| {
            let turn = (v + side as f32 + 0.5) * 0.5 * TAU;
            let at = Vec3::new((u - 0.5) * 0.138, -turn.cos() * 0.0393, turn.sin() * 0.0393);
            let [x0, y0, x1, y1] = WRAPPER;
            (at, [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v])
        });
    }
    // The body runs through all of it, so its shadow is the whole fuse's.
    let caps = caps.spawn(scene, power.stuff.metal(0xcfa050, 0.34), "fuse-caps", home);
    let paper = paper.spawn(scene, power.print, "fuse-wrapper", home);
    for node in [caps, paper] {
        things::unshadowed(scene, node);
    }
    let body = body.spawn(
        scene,
        power.porcelain.with_color_hex(0xe6dfcf),
        "fuse",
        home,
    );
    vec![body, caps, paper]
}
