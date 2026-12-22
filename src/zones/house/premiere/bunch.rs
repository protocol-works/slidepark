//! What the bouquet is made of: seven white carnations, their leaves, and a red ribbon.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::STAGE_Y;

/// The bouquet, the middle of its stalks on the origin and its heads up.
pub fn bouquet(scene: &mut Scene, stuff: &Stuff) -> Item {
    let home = Pose3::new(Vec3::new(-0.4, STAGE_Y + 0.2, -7.6), Quat::IDENTITY);
    let mut green = Parts::new();
    let mut petals = Parts::new();
    // One in the middle, and six round it that lean out.
    for flower in 0..7_u8 {
        let turn = Quat::from_rotation_y(f32::from(flower) * 1.047 + 0.3);
        let (lean, high) = if flower == 0 {
            (0.0, 0.135)
        } else {
            (0.44, 0.105 - 0.012 * f32::from(flower % 2))
        };
        let up = turn * Quat::from_rotation_z(-lean);
        let foot = turn * Vec3::new(-0.05 * lean, -0.17, 0.0);
        let waist = turn * Vec3::new(0.018 * lean, -0.03, 0.0);
        let top = waist + up * Vec3::Y * high;
        green.bent(&[foot, waist, waist.lerp(top, 0.6), top], 0.0032, 6);
        green.egg(Vec3::new(0.012, 0.02, 0.012), top, up);
        // Three frilled collars of petals, one in the other.
        for (ring, (wide, open)) in [(0.05_f32, 1.15_f32), (0.041, 0.75), (0.028, 0.32)]
            .into_iter()
            .enumerate()
        {
            let own = f32::from(flower) * 1.7 + ring as f32 * 2.1;
            petals.sheet(42, 4, |u, v| {
                let a = u * TAU;
                // The edge is cut like lace, and waves.
                let lace =
                    1.0 + v * v * (0.10 * (a * 21.0 + own).sin() + 0.09 * (a * 6.0 + own).sin());
                let r = 0.006 + wide * v * lace * open.sin().max(0.45);
                let rise = 0.012
                    + wide * v * (0.35 + 0.6 * open.cos())
                    + 0.007 * v * (a * 9.0 + own * 2.0).sin();
                (top + up * Vec3::new(r * a.cos(), rise, r * a.sin()), [u, v])
            });
        }
    }
    // Leaves between them, long and grey-green.
    for leaf in 0..8_u8 {
        let turn = Quat::from_rotation_y(f32::from(leaf) * 0.785);
        green.sheet(8, 2, |u, v| {
            let wide = 0.008 * (u * std::f32::consts::PI).sin().max(0.05);
            let out = 0.012 + 0.09 * u * u;
            let at = Vec3::new(out, -0.05 + 0.15 * u - 0.05 * u * u, wide * (2.0 * v - 1.0));
            (turn * at, [u, v])
        });
    }
    // A ribbon round the stalks with a bow and two long ends.
    let mut ribbon = Parts::new();
    ribbon.turned(
        &[
            (0.019, -0.052),
            (0.021, -0.046),
            (0.021, -0.022),
            (0.019, -0.016),
        ],
        18,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for side in [-1.0_f32, 1.0] {
        ribbon.sheet(16, 1, |u, v| {
            let a = u * TAU;
            let loop_ = Vec3::new(
                side * 0.036 * (1.0 - a.cos()),
                -0.034 + 0.020 * a.sin() + 0.02 * (v - 0.5),
                0.024 + 0.006 * a.sin(),
            );
            (loop_, [u, v])
        });
        ribbon.sheet(12, 1, |u, v| {
            let at = Vec3::new(
                side * (0.004 + 0.045 * u + 0.008 * (u * 7.0).sin()) + 0.018 * (v - 0.5),
                -0.036 - 0.15 * u,
                0.025 + 0.012 * (u * 8.0 + side).sin(),
            );
            (at, [u, v])
        });
    }
    let white = stuff
        .matt(0xf6f1e6)
        .with_translucency(0.5, 0xfff4dc)
        .with_double_sided(true);
    let silk = stuff
        .matt(0xc3222e)
        .with_roughness(0.35)
        .with_sheen(0.6, 0.3, 0xff9a9a)
        .with_double_sided(true);
    let leaf = stuff.matt(0x6d8a62).with_double_sided(true);
    let parts = vec![
        petals.spawn(scene, white, "bouquet-petals", home),
        green.spawn(scene, leaf, "bouquet-stalks", home),
        ribbon.spawn(scene, silk, "bouquet-ribbon", home),
    ];
    Item {
        name: "bouquet",
        parts,
        half: Vec3::new(0.075, 0.17, 0.075),
        home,
        mass: 0.2,
        hold: Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(0.25),
        nature: Nature::PLAIN,
    }
}
