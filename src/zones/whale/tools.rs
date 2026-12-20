//! Somebody's tools, put down in the air in a row as he would hang them on a wall. They stay
//! where they are let go.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::{self, Eased, sheet, smooth};
use super::stock::worn;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;

/// The middle of the row and the way it runs: across the way in from the tube.
const ROW: (Vec3, Vec3) = (Vec3::new(-1.35, 1.42, 9.05), Vec3::new(0.56, 0.0, 0.83));

/// Makes them, where they hang.
pub fn items(scene: &mut Scene, stuff: &Stuff) -> Vec<Item> {
    let along = ROW.1.normalize();
    let turn = Quat::from_rotation_arc(Vec3::X, along);
    let hang = |x: f32, y: f32| Pose3::new(ROW.0 + along * x + Vec3::Y * y, turn);
    let wood = stuff.timber(0xc79a5e);
    let steel = worn(0xa3a6a6);
    vec![
        level(scene, stuff, hang(0.02, 0.42)),
        hammer(scene, wood, steel, hang(-0.46, 0.0)),
        trowel(scene, wood, worn(0xb4b7b6), hang(-0.16, 0.02)),
        plane(scene, wood, steel, hang(0.13, 0.01)),
        brush(scene, wood, stuff, hang(0.42, 0.01)),
    ]
}

/// One of them: it hangs where it is, and a push sends it slowly off.
fn tool(name: &'static str, parts: Vec<NodeId>, half: Vec3, home: Pose3, mass: f32) -> Item {
    let nature = Nature {
        light: false,
        ..Nature::HOVERS.with_bounce(0.30).with_density(3.0)
    };
    Item {
        name,
        parts,
        half,
        home,
        mass,
        hold: Quat::from_rotation_y(0.35),
        nature,
    }
}

fn hammer(scene: &mut Scene, wood: StandardMaterial, steel: StandardMaterial, home: Pose3) -> Item {
    let shaft = |u: f32, v: f32| {
        let (s, c) = (u * 2.0 * PI).sin_cos();
        let swell =
            1.0 + 0.30 * smooth(0.45, 0.0, v) - 0.14 * smooth(0.40, 0.62, v) * smooth(1.0, 0.70, v);
        let end = smooth(0.0, 0.03, v).powf(0.5);
        (
            Vec3::new(
                c * 0.0165 * swell * end,
                -0.165 + 0.32 * v,
                s * 0.0115 * swell * end,
            ),
            [v * 0.32, u * 0.09],
        )
    };
    let mut handle = Parts::new();
    handle.add(&sheet(16, 22, shaft), Mat4::IDENTITY);
    let mut head = Parts::new();
    head.eased(
        Vec3::new(0.036, 0.034, 0.030),
        0.005,
        Vec3::new(0.0, 0.142, 0.0),
        Quat::IDENTITY,
    );
    head.cone(
        Vec3::new(0.016, 0.142, 0.0),
        Vec3::new(0.048, 0.142, 0.0),
        0.0125,
        0.0105,
        18,
    );
    head.cone(
        Vec3::new(0.048, 0.142, 0.0),
        Vec3::new(0.054, 0.142, 0.0),
        0.0105,
        0.0150,
        18,
    );
    head.rod(
        Vec3::new(0.054, 0.142, 0.0),
        Vec3::new(0.070, 0.142, 0.0),
        0.0150,
        22,
    );
    // The claw curves down to its two points.
    for side in [-1.0_f32, 1.0] {
        let claw = |u: f32, v: f32| {
            let a = v * 1.05;
            let thin = 0.0125 * (1.0 - 0.86 * v);
            let wide = 0.0062 * (1.0 - 0.35 * v);
            let middle = Vec3::new(
                -0.014 - 0.075 * a.sin(),
                0.143 - 0.062 * (1.0 - a.cos()),
                side * (0.0066 + 0.006 * v),
            );
            let (s, c) = (u * 2.0 * PI).sin_cos();
            let up = Vec3::new(-a.sin(), a.cos(), 0.0);
            (
                middle + up * (s * thin) + Vec3::Z * (c * wide),
                [u * 0.04, v * 0.08],
            )
        };
        head.add(&sheet(12, 10, claw), Mat4::IDENTITY);
    }
    let parts = vec![
        handle.spawn(scene, wood, "hammer-shaft", home),
        head.spawn(scene, steel, "hammer-head", home),
    ];
    tool("hammer", parts, Vec3::new(0.08, 0.165, 0.018), home, 0.8)
}

fn trowel(scene: &mut Scene, wood: StandardMaterial, steel: StandardMaterial, home: Pose3) -> Item {
    // Point down: the blade, the crank, the handle.
    let blade = [
        (0.0, -0.175),
        (0.010, -0.168),
        (0.048, -0.075),
        (0.058, -0.035),
        (0.052, -0.012),
        (0.030, 0.0),
        (-0.030, 0.0),
        (-0.052, -0.012),
        (-0.058, -0.035),
        (-0.048, -0.075),
        (-0.010, -0.168),
    ];
    let mut iron = Parts::new();
    iron.add(&kit::extrude(&blade, 0.0022, true), Mat4::IDENTITY);
    let p = Vec3::new;
    iron.bent(
        &[
            p(0.0, -0.030, 0.002),
            p(0.0, -0.004, 0.008),
            p(0.0, 0.014, 0.036),
            p(0.0, 0.030, 0.046),
            p(0.0, 0.062, 0.046),
        ],
        0.0058,
        10,
    );
    iron.rod(p(0.0, 0.052, 0.046), p(0.0, 0.068, 0.046), 0.0130, 18);
    let mut grip = Parts::new();
    grip.turned(
        &[
            (0.0115, 0.0),
            (0.0150, 0.020),
            (0.0165, 0.050),
            (0.0140, 0.085),
            (0.0155, 0.104),
            (0.0130, 0.116),
            (0.0, 0.120),
        ],
        22,
        p(0.0, 0.066, 0.046),
        Quat::IDENTITY,
    );
    let parts = vec![
        iron.spawn(scene, steel.with_double_sided(true), "trowel-blade", home),
        grip.spawn(scene, wood, "trowel-grip", home),
    ];
    tool("trowel", parts, Vec3::new(0.06, 0.18, 0.045), home, 0.5)
}

/// A jack plane, its sole down, its nose along X.
fn plane(scene: &mut Scene, wood: StandardMaterial, steel: StandardMaterial, home: Pose3) -> Item {
    let mut iron = Parts::new();
    iron.eased(
        Vec3::new(0.270, 0.007, 0.062),
        0.002,
        Vec3::Y * -0.0365,
        Quat::IDENTITY,
    );
    // Its cheeks rise to the middle and fall away to both ends.
    let cheek = [
        (0.112, -0.034),
        (0.106, -0.022),
        (0.060, -0.016),
        (0.034, 0.008),
        (-0.018, 0.010),
        (-0.052, -0.014),
        (-0.118, -0.024),
        (-0.126, -0.034),
    ];
    for side in [-1.0_f32, 1.0] {
        iron.add(
            &kit::extrude(&cheek, 0.0035, true),
            Mat4::from_translation(Vec3::Z * (side * 0.029)),
        );
    }
    // The blade lies back on its frog, capped, with the wheel that sets it.
    let lean = Quat::from_rotation_z(0.80);
    let bed = Vec3::new(-0.006, -0.004, 0.0);
    iron.eased(Vec3::new(0.004, 0.112, 0.048), 0.001, bed, lean);
    iron.eased(
        Vec3::new(0.006, 0.078, 0.044),
        0.002,
        bed + lean * Vec3::new(0.005, -0.006, 0.0),
        lean,
    );
    let mut brass = Parts::new();
    brass.rod(
        Vec3::new(-0.050, -0.004, 0.0),
        Vec3::new(-0.040, -0.001, 0.0),
        0.0125,
        22,
    );
    brass.rod(
        bed + lean * Vec3::new(0.006, 0.010, 0.0),
        bed + lean * Vec3::new(0.012, 0.010, 0.0),
        0.0075,
        16,
    );
    let mut grip = Parts::new();
    // The knob in front, and the handle that leans after the push.
    grip.turned(
        &[
            (0.0140, 0.0),
            (0.0100, 0.010),
            (0.0135, 0.024),
            (0.0180, 0.037),
            (0.0165, 0.050),
            (0.0080, 0.057),
            (0.0, 0.058),
        ],
        22,
        Vec3::new(0.082, -0.033, 0.0),
        Quat::IDENTITY,
    );
    let tote = |u: f32, v: f32| {
        let (s, c) = (u * 2.0 * PI).sin_cos();
        let way = Vec3::new(
            -0.094 + 0.030 * (v * PI).sin() - 0.020 * v * v,
            -0.033 + 0.094 * v,
            0.0,
        );
        let end = smooth(1.0, 0.90, v).powf(0.5);
        let deep = (0.0155 + 0.010 * smooth(0.25, 0.0, v) + 0.006 * smooth(0.75, 0.95, v)) * end;
        (
            way + Vec3::new(c * deep, 0.0, s * 0.0115 * end),
            [v * 0.1, u * 0.08],
        )
    };
    grip.add(&sheet(18, 18, tote), Mat4::IDENTITY);
    let parts = vec![
        iron.spawn(scene, steel.with_double_sided(true), "plane-iron", home),
        grip.spawn(scene, wood.with_color_hex(0xa65a38), "plane-grip", home),
        brass.spawn(scene, worn(0xc79a4e), "plane-brass", home),
    ];
    tool("plane", parts, Vec3::new(0.135, 0.055, 0.032), home, 1.7)
}

fn brush(scene: &mut Scene, wood: StandardMaterial, stuff: &Stuff, home: Pose3) -> Item {
    let mut handle = Parts::new();
    let shape = |u: f32, v: f32| {
        let (s, c) = (u * 2.0 * PI).sin_cos();
        let wide = 0.046 * smooth(0.36, 0.0, v) + 0.0135 + 0.0035 * smooth(0.5, 0.85, v);
        let end = smooth(1.0, 0.95, v).powf(0.5);
        let square = |t: f32| t.signum() * t.abs().powf(0.7);
        (
            Vec3::new(
                square(c) * wide * end,
                0.005 + 0.165 * v,
                square(s) * 0.0095 * end,
            ),
            [v * 0.2, u * 0.1],
        )
    };
    handle.add(&sheet(24, 20, shape), Mat4::IDENTITY);
    let mut band = Parts::new();
    band.eased(
        Vec3::new(0.104, 0.038, 0.0215),
        0.004,
        Vec3::new(0.0, -0.010, 0.0),
        Quat::IDENTITY,
    );
    for x in [-0.036_f32, 0.036] {
        band.rod(
            Vec3::new(x, -0.010, -0.0118),
            Vec3::new(x, -0.010, 0.0118),
            0.0028,
            8,
        );
    }
    // Bristles, stiff with the orange of the beams.
    let mut hair = Parts::new();
    let tuft = |u: f32, v: f32| {
        let (s, c) = (u * 2.0 * PI).sin_cos();
        let square = |t: f32| t.signum() * t.abs().powf(0.45);
        let ragged = 0.005 * (u * 71.0).sin() * smooth(0.6, 1.0, v);
        let flare = 1.0 + 0.06 * v;
        (
            Vec3::new(
                square(c) * 0.0500 * flare,
                -0.028 - 0.066 * v + ragged,
                square(s) * 0.0092 * (1.0 - 0.45 * v),
            ),
            [u * 0.3, v * 0.07],
        )
    };
    hair.add(&sheet(64, 5, tuft), Mat4::IDENTITY);
    hair.cuboid(
        Vec3::new(0.100, 0.004, 0.0105),
        Vec3::new(0.0, -0.093, 0.0),
        Quat::IDENTITY,
    );
    let parts = vec![
        handle.spawn(scene, wood, "brush-handle", home),
        band.spawn(scene, worn(0xb9bcbb), "brush-band", home),
        hair.spawn(
            scene,
            stuff.matt(0xb0571e).with_double_sided(true),
            "brush-hair",
            home,
        ),
    ];
    tool("brush", parts, Vec3::new(0.054, 0.13, 0.014), home, 0.2)
}

fn level(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    const LONG: f32 = 0.60;
    let mut body = Parts::new();
    // The rails along its edges and the web between, with a window cut for each glass.
    for y in [-0.022_f32, 0.022] {
        body.eased(
            Vec3::new(LONG, 0.012, 0.024),
            0.002,
            Vec3::Y * y,
            Quat::IDENTITY,
        );
    }
    for (x, wide) in [
        (-0.268_f32, 0.064_f32),
        (-0.117, 0.146),
        (0.117, 0.146),
        (0.268, 0.064),
    ] {
        body.cuboid(Vec3::new(wide, 0.034, 0.009), Vec3::X * x, Quat::IDENTITY);
    }
    let mut black = Parts::new();
    for x in [-1.0_f32, 1.0] {
        black.eased(
            Vec3::new(0.008, 0.060, 0.027),
            0.003,
            Vec3::X * (x * (LONG * 0.5 + 0.002)),
            Quat::IDENTITY,
        );
    }
    let mut glass = Parts::new();
    for (x, turn) in [(0.0_f32, FRAC_PI_2), (-0.213, 0.0), (0.213, 0.0)] {
        let way = Quat::from_rotation_z(turn) * Vec3::Y;
        let half = if turn == 0.0 { 0.0155 } else { 0.030 };
        glass.rod(
            Vec3::X * x - way * half,
            Vec3::X * x + way * half,
            0.0065,
            12,
        );
        for side in [-1.0_f32, 1.0] {
            black.rod(
                Vec3::X * x + way * (side * 0.006),
                Vec3::X * x + way * (side * 0.0068),
                0.0068,
                12,
            );
        }
    }
    let parts = vec![
        body.spawn(scene, stuff.paint(0xe2b21c), "level-body", home),
        black.spawn(scene, stuff.matt(0x191a1b), "level-ends", home),
        glass.spawn(
            scene,
            StandardMaterial::emissive_hex(0xb6e33c, 0.22).with_roughness(0.15),
            "level-glass",
            home,
        ),
    ];
    tool(
        "level",
        parts,
        Vec3::new(LONG * 0.5, 0.028, 0.014),
        home,
        0.7,
    )
}
