//! The room behind the window of the tower: somebody's, with a lamp on. Whoever walks up the wall has it
//! under their feet and looks down into it through the glass.

use relic::prelude::*;

use super::plan::TOWER;
use super::set::Set;
use super::tower::WINDOW;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// Half its width, the heights of its floor and its ceiling, and from where to where it is deep.
const HALF: f32 = 1.45;
const HIGH: (f32, f32) = (4.22, 7.30);
const DEEP: (f32, f32) = (0.50, 3.05);

/// The light in it.
pub fn light() -> PointLight {
    PointLight::new(at(0.72, 1.72, 1.7), 0xffb46a, 7.5, 6.0)
}

/// A place in it: aside, over its floor, and how far behind the front of the tower.
fn at(x: f32, up: f32, deep: f32) -> Vec3 {
    TOWER + Vec3::new(x, HIGH.0 + up, deep)
}

pub fn build(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let mut from = |set: &mut Set<'_>, dir: &'static str, name: &str, size: f32| {
        let mut there = BuildCtx {
            assets: ctx.assets,
            dir,
        };
        there
            .material(set.scene, name, size)
            .map(|m| m.with_rim(0.0))
    };
    let paper = from(set, "cinema", "wallpaper", 1.3)?;
    let boards = from(set, "observatory", "wood", 1.4)?;
    let plush = from(set, "house", "plush", 0.9)?;
    let (brass, slats) = (set.skins.brass, set.skins.slats);

    let (high, long) = (HIGH.1 - HIGH.0, DEEP.1 - DEEP.0);
    let (mid, still) = ((DEEP.0 + DEEP.1) * 0.5, Quat::IDENTITY);
    let mut walls = Parts::new();
    walls.cuboid(
        Vec3::new(HALF * 2.0, high, 0.1),
        at(0.0, high * 0.5, DEEP.1 + 0.05),
        still,
    );
    for side in [-1.0, 1.0] {
        walls.cuboid(
            Vec3::new(0.1, high, long),
            at(side * (HALF + 0.05), high * 0.5, mid),
            still,
        );
    }
    walls.cuboid(
        Vec3::new(HALF * 2.0, 0.1, long),
        at(0.0, high + 0.05, mid),
        still,
    );
    set.lit(walls, paper, "terminus-room-walls", 2);

    let mut wood = Parts::new();
    wood.cuboid(Vec3::new(HALF * 2.0, 0.1, long), at(0.0, -0.05, mid), still);
    // Skirting, a table, a shelf and the frame of a picture.
    super::set::block(
        &mut wood,
        Vec3::new(HALF * 2.0, 0.14, 0.03),
        0.006,
        at(0.0, 0.07, DEEP.1 - 0.015),
        still,
    );
    wood.turned(
        &[
            (0.0, 0.0),
            (0.17, 0.0),
            (0.13, 0.03),
            (0.035, 0.07),
            (0.028, 0.48),
            (0.05, 0.53),
            (0.31, 0.545),
            (0.31, 0.57),
            (0.0, 0.57),
        ],
        28,
        at(0.52, 0.0, 1.35),
        still,
    );
    super::set::block(
        &mut wood,
        Vec3::new(1.15, 0.035, 0.22),
        0.006,
        at(-0.30, 1.95, DEEP.1 - 0.11),
        still,
    );
    for (x, y, w, h) in [(0.78, 1.55, 0.42, 0.035), (0.78, 2.12, 0.42, 0.035)] {
        super::set::block(
            &mut wood,
            Vec3::new(w, h, 0.03),
            0.006,
            at(x, y, DEEP.1 - 0.02),
            still,
        );
    }
    for x in [0.585, 0.975] {
        super::set::block(
            &mut wood,
            Vec3::new(0.035, 0.60, 0.03),
            0.006,
            at(x, 1.835, DEEP.1 - 0.02),
            still,
        );
    }
    set.lit(wood, boards, "terminus-room-wood", 2);

    // An armchair that has been sat in, turned to the window.
    let mut chair = Parts::new();
    let turn = Quat::from_rotation_y(0.32);
    let seat = |x: f32, y: f32, z: f32| at(-0.52, 0.0, 1.95) + turn * Vec3::new(x, y, z);
    for (size, x, y, z, lean) in [
        (Vec3::new(0.62, 0.30, 0.66), 0.0, 0.21, 0.0, 0.0),
        (Vec3::new(0.56, 0.16, 0.58), 0.0, 0.42, -0.05, 0.05),
        (Vec3::new(0.70, 0.76, 0.20), 0.0, 0.66, 0.34, 0.20),
        (Vec3::new(0.17, 0.56, 0.72), -0.38, 0.32, 0.0, 0.0),
        (Vec3::new(0.17, 0.56, 0.72), 0.38, 0.32, 0.0, 0.0),
    ] {
        super::set::block(
            &mut chair,
            size,
            0.07,
            seat(x, y, z),
            turn * Quat::from_rotation_x(lean),
        );
    }
    set.lit(
        chair,
        plush.with_color_hex(0x8ab0a0),
        "terminus-room-chair",
        2,
    );
    let mut rug = Parts::new();
    super::set::block(
        &mut rug,
        Vec3::new(1.75, 0.02, 1.25),
        0.008,
        at(0.0, 0.01, 1.65),
        still,
    );
    // Backs of books, no two as high.
    for k in 0..15 {
        let roll = |salt: f32| ((k as f32 * 12.99 + salt).sin() * 43_758.547).fract().abs();
        if k % 3 == 0 {
            continue;
        }
        let tall = 0.19 + 0.08 * roll(1.0);
        super::set::block(
            &mut rug,
            Vec3::new(0.044, tall, 0.14),
            0.004,
            at(-0.80 + 0.055 * k as f32, 1.97 + tall * 0.5, DEEP.1 - 0.10),
            Quat::from_rotation_z(0.10 * (roll(4.0) - 0.4)),
        );
    }
    set.lit(rug, plush, "terminus-room-rug", 2);
    let mut others = Parts::new();
    for k in (0..15).step_by(3) {
        super::set::block(
            &mut others,
            Vec3::new(0.048, 0.24, 0.15),
            0.004,
            at(-0.80 + 0.055 * k as f32, 2.09, DEEP.1 - 0.10),
            still,
        );
    }
    super::set::block(
        &mut others,
        Vec3::new(0.36, 0.54, 0.012),
        0.004,
        at(0.78, 1.835, DEEP.1 - 0.012),
        still,
    );
    set.lit(others, slats, "terminus-room-books", 2);

    // The lamp, and a cup beside it.
    let foot = at(0.98, 0.0, 2.35);
    let mut metal = Parts::new();
    metal.turned(
        &[
            (0.0, 0.0),
            (0.16, 0.0),
            (0.14, 0.03),
            (0.02, 0.05),
            (0.014, 1.50),
            (0.0, 1.50),
        ],
        20,
        foot,
        still,
    );
    metal.turned(
        &[
            (0.0, 0.0),
            (0.028, 0.0),
            (0.040, 0.07),
            (0.034, 0.07),
            (0.022, 0.01),
            (0.0, 0.01),
        ],
        20,
        at(0.44, 0.57, 1.28),
        still,
    );
    set.lit(metal, brass, "terminus-room-brass", 2);
    let mut shade = Parts::new();
    shade.turned(&[(0.23, 1.40), (0.13, 1.72)], 28, foot, still);
    shade.turned(&[(0.126, 1.72), (0.226, 1.40)], 28, foot, still);
    shade.egg(Vec3::splat(0.045), foot + Vec3::Y * 1.50, still);
    let glows = StandardMaterial::from_hex(0xffcf94)
        .with_emissive(1.3)
        .with_rim(0.0);
    set.lit(shade, glows, "terminus-room-shade", 2);

    let (sill, head, wide) = WINDOW;
    let mut pane = Parts::new();
    pane.cuboid(
        Vec3::new(wide * 2.0, head - sill, 0.012),
        TOWER + Vec3::new(0.0, (sill + head) * 0.5, -0.03),
        still,
    );
    let glass = StandardMaterial::from_hex(0xb8ccd0)
        .with_roughness(0.06)
        .with_clearcoat(1.0, 0.03)
        .with_rim(0.0)
        .transparent(0.13);
    set.lit(pane, glass, "terminus-window", 2);
    Ok(())
}
