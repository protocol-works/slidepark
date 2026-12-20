//! What is worked by hand on the near wall: the switch for its lamps and the visitor counter. The
//! tap over the sink has a file of its own.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::NEAR;
use super::geo::{Cut, Sheets};
use super::motion::Cues;
use super::paint::Paint;
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Toy, Trigger};
use crate::interact::things::Stuff;

/// The wall plate with the switch, and the middle of the counter's window.
const SWITCH: Vec3 = Vec3::new(-4.75, 1.32, NEAR - 0.012);
const COUNTER: Vec3 = Vec3::new(-5.3, 1.46, NEAR);
/// Radius of the counter's wheels, their width and the distance from one to the next.
const WHEEL: f32 = 0.092;
const WIDE: f32 = 0.052;
const STEP: f32 = 0.06;
/// Where their axle is, behind the face of the wall: only their fronts stand out of it.
const AXLE: f32 = 0.03;

/// The switch for the near wall's lamps: a rocker in a grey box, its conduit up the wall.
pub(super) fn switch(
    scene: &mut Scene,
    stuff: &Stuff,
    cues: &Cues,
    toy: usize,
) -> (Toy, Vec<Effect>) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut case = Parts::new();
    case.block(
        Vec3::new(0.105, 0.15, 0.05),
        0.014,
        SWITCH - Vec3::Z * 0.02,
        Quat::IDENTITY,
    )
    .rod(
        SWITCH + Vec3::new(0.0, 0.07, -0.012),
        SWITCH + Vec3::new(0.0, 1.9, -0.012),
        0.01,
        12,
    );
    for y in [0.5, 1.2] {
        case.ring(SWITCH + Vec3::new(0.0, y, -0.012), Vec3::Y, 0.012, 0.004);
    }
    case.spawn(scene, stuff.paint(0x8f9690), "switch-case", still);
    let pin = Pose3::new(SWITCH - Vec3::Z * 0.044, Quat::from_rotation_x(0.2));
    let mut rocker = Parts::new();
    rocker.block(
        Vec3::new(0.042, 0.066, 0.022),
        0.006,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let rocker = rocker.spawn(scene, stuff.plastic(0xe4ded0), "switch-rocker", pin);
    let on = Trigger::Toy { toy, state: 1 };
    let effects = vec![
        Effect::new(
            on,
            0.09,
            EffectKind::Turn {
                node: rocker,
                base: pin.rotation,
                axis: Vec3::X,
                angle: -0.4,
            },
        ),
        Effect::new(
            on,
            2.6,
            EffectKind::Move {
                node: cues.near,
                from: Vec3::ZERO,
                to: Vec3::X,
            },
        )
        // Old tubes think about it first: there is time to turn round and look.
        .after(0.55),
    ];
    let toy = Toy {
        name: "light switch",
        verb: "Press",
        focus: SWITCH,
        radius: 0.16,
        parts: vec![rocker],
        states: 2,
        start: 0,
        wheel: None,
    };
    (toy, effects)
}

/// A wheel of ten figures round `at`, with `first` towards the room.
fn digits(sheets: &mut Sheets, at: Vec3, first: usize) {
    for k in 0..10 {
        let cut = Cut {
            texels: [0.0, k as f32 * 128.0, 104.0, 128.0],
            side: Vec2::new(360.0, 1280.0),
        };
        let rows: Vec<Vec<_>> = (0..=4)
            .map(|r| {
                let t = r as f32 / 4.0;
                let a = (k as f32 - first as f32 + t - 0.5) / 10.0 * TAU;
                let out = Vec3::new(0.0, a.sin(), -a.cos()) * WHEEL;
                [0.0, 1.0]
                    .map(|s: f32| (at + out + Vec3::X * ((0.5 - s) * WIDE), cut.uv(s, 1.0 - t)))
                    .to_vec()
            })
            .collect();
        sheets.whole(&rows, false);
    }
}

/// The visitor counter: a push on the lever moves a wheel of figures on by one.
pub(super) fn counter(
    scene: &mut Scene,
    stuff: &Stuff,
    paint: &Paint,
    toy: usize,
) -> (Toy, Vec<Effect>) {
    const DEEP: f32 = 0.086;
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mid = COUNTER - Vec3::Z * (DEEP * 0.5);
    let open = Vec2::new(3.0 * STEP, 0.06);
    let mut case = Parts::new();
    // A cast box with a window: four sides round the wheels, and a post between each two.
    for s in [-1.0, 1.0] {
        case.block(
            Vec3::new(0.034, 0.2, DEEP),
            0.011,
            mid + Vec3::X * (s * (open.x * 0.5 + 0.017)),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(open.x + 0.03, 0.07, DEEP),
            0.009,
            mid + Vec3::Y * (s * (open.y * 0.5 + 0.035)),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(STEP - WIDE, open.y + 0.01, DEEP - 0.016),
            0.002,
            mid + Vec3::X * (s * STEP * 0.5),
            Quat::IDENTITY,
        );
    }
    let case = case.spawn(scene, stuff.paint(0x35655d), "counter-case", still);
    let mut plate = Sheets::new();
    plate.picture(
        Cut {
            texels: [106.0, 2.0, 252.0, 60.0],
            side: Vec2::new(360.0, 1280.0),
        },
        mid + Vec3::new(0.0, open.y * 0.5 + 0.037, -DEEP * 0.5 - 0.0015),
        Vec3::NEG_Z,
        Vec2::new(0.172, 0.041),
    );
    // Outlined with the case, or every window in it would have a line of its own round it.
    let mut parts = plate.lay(scene, paint.figures, "counter-plate");

    // Two wheels that stay, and the units, which move on.
    let axle = COUNTER + Vec3::Z * AXLE;
    let mut still_wheels = Sheets::new();
    digits(&mut still_wheels, axle + Vec3::X * STEP, 3);
    digits(&mut still_wheels, axle, 7);
    parts.extend(still_wheels.lay(scene, paint.figures, "counter-still"));
    let mut units = Sheets::new();
    digits(&mut units, Vec3::ZERO, 0);
    let wheel = units.lay(scene, paint.figures, "counter-wheel")[0];
    if let Some(t) = scene.transform_mut(wheel) {
        t.position = axle - Vec3::X * STEP;
    }
    // Clear of the window, on the right of whoever works it.
    let pin = Pose3::new(mid - Vec3::X * (open.x * 0.5 + 0.036), Quat::IDENTITY);
    let mut lever = Parts::new();
    lever
        .rod(Vec3::ZERO, Vec3::new(-0.026, 0.0, 0.0), 0.011, 12)
        .rod(
            Vec3::new(-0.024, 0.0, 0.0),
            Vec3::new(-0.026, 0.072, -0.055),
            0.0062,
            10,
        )
        .egg(
            Vec3::splat(0.0165),
            Vec3::new(-0.026, 0.08, -0.061),
            Quat::IDENTITY,
        );
    let lever = lever.spawn(scene, stuff.metal(0xc3c6c2, 0.28), "counter-lever", pin);
    let effects = vec![
        Effect::new(
            Trigger::Used(toy),
            0.45,
            EffectKind::Dial {
                toy,
                node: wheel,
                base: Quat::IDENTITY,
                axis: Vec3::X,
                // Away from the player at the top: the next figure comes round from below.
                angle: -TAU / 10.0,
            },
        ),
        Effect::new(
            Trigger::Used(toy),
            0.5,
            EffectKind::Swing {
                node: lever,
                base: Quat::IDENTITY,
                axis: Vec3::X,
                angle: -0.95,
                swings: 1.5,
            },
        ),
    ];
    parts.extend([case, wheel, lever]);
    let toy = Toy {
        name: "visitor counter",
        verb: "Click",
        focus: mid - Vec3::X * 0.05,
        radius: 0.2,
        parts,
        states: 10,
        start: 0,
        wheel: None,
    };
    (toy, effects)
}
