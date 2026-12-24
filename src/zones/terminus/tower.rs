//! The clock tower, there from the third visit on. Its front is a floor for whoever has the diamond on:
//! what stands on it stands out from the wall, as if that were the ground.

use relic::prelude::*;

use super::plan::{CORNICE, HATCH, SHAFT, TOWER, TOWER_HALF, TOWER_HIGH};
use super::set::Set;
use super::shelter::{bench, dial};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// How deep it is.
const DEEP: f32 = 4.4;
/// The ledge one steps over, and how far it stands out.
const LEDGE: (f32, f32) = (3.9, 0.26);
/// The window one walks over: its sill, its head, and half its width.
pub const WINDOW: (f32, f32, f32) = (4.9, 6.9, 0.62);
/// The bench and the lamp on the wall: how high up the tower, and how far aside.
const BENCH: (f32, f32) = (6.2, 1.38);
const LAMP: (f32, f32) = (7.6, -1.35);

/// The bulb of the lamp on the wall.
pub fn lamp() -> Vec3 {
    TOWER + Vec3::new(LAMP.1, LAMP.0, -2.10)
}

pub fn build(set: &mut Set<'_>) {
    let (mut stone, mut mould) = (Parts::new(), Parts::new());
    let front = |x: f32, y: f32, out: f32| TOWER + Vec3::new(x, y, -out);
    // The front in four parts round the shaft and the window, the other sides whole.
    let w = TOWER_HALF;
    let mut wall = |x: (f32, f32), y: (f32, f32)| {
        let size = Vec3::new(x.1 - x.0, y.1 - y.0, 0.5);
        let at = front((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, -0.25);
        stone.cuboid(size, at, Quat::IDENTITY);
    };
    let (sill, head, wide) = WINDOW;
    wall((-w, w), (0.0, sill));
    wall((-w, -wide), (sill, head));
    wall((wide, w), (sill, head));
    wall((-w, w), (head, HATCH - SHAFT));
    wall((-w, -SHAFT), (HATCH - SHAFT, HATCH + SHAFT));
    wall((SHAFT, w), (HATCH - SHAFT, HATCH + SHAFT));
    wall((-w, w), (HATCH + SHAFT, TOWER_HIGH));
    for side in [-1.0, 1.0] {
        stone.cuboid(
            Vec3::new(0.5, TOWER_HIGH, DEEP - 0.5),
            TOWER + Vec3::new(side * (w - 0.25), TOWER_HIGH * 0.5, DEEP * 0.5 + 0.25),
            Quat::IDENTITY,
        );
        // The corners, of longer and shorter stones.
        for k in 0..((CORNICE / 0.5) as u32) {
            let long = if k % 2 == 0 { 0.44 } else { 0.30 };
            super::set::block(
                &mut mould,
                Vec3::new(long, 0.47, 0.14),
                0.012,
                front(side * (w - long * 0.5 + 0.05), 0.55 + 0.5 * k as f32, 0.01),
                Quat::IDENTITY,
            );
        }
    }
    // The foot, the ledge, the cornice and what is over it.
    let mut band = |y: f32, high: f32, out: f32| {
        super::set::block(
            &mut mould,
            Vec3::new(w * 2.0 + out * 2.0, high, DEEP + out * 2.0),
            0.02,
            TOWER + Vec3::new(0.0, y + high * 0.5, DEEP * 0.5),
            Quat::IDENTITY,
        );
    };
    band(0.0, 0.42, 0.16);
    band(0.42, 0.1, 0.1);
    band(LEDGE.0, 0.2, LEDGE.1);
    band(CORNICE, 0.22, 0.24);
    band(CORNICE + 0.22, 0.2, 0.42);
    band(CORNICE + 0.42, 0.14, 0.62);
    band(TOWER_HIGH, 0.2, 0.18);
    band(TOWER_HIGH + 0.2, 0.16, 0.34);
    // The frames of the window and of the hatch.
    let mut frame = |x: f32, y: f32, size: Vec2| {
        super::set::block(
            &mut mould,
            size.extend(0.16),
            0.012,
            front(x, y, 0.02),
            Quat::IDENTITY,
        );
    };
    for side in [-1.0, 1.0] {
        frame(
            side * (wide + 0.08),
            (sill + head) * 0.5,
            Vec2::new(0.16, head - sill + 0.32),
        );
        frame(
            0.0,
            if side < 0.0 { sill - 0.08 } else { head + 0.08 },
            Vec2::new(wide * 2.0, 0.16),
        );
    }
    mould.ring(front(0.0, HATCH, 0.0), Vec3::Z, 1.0, 0.09);
    // Between the square shaft and its round rim: a ring of cut stones, as wide as the corners ask for.
    const STONES: u32 = 18;
    for k in 0..STONES {
        let turn = |t: f32| (k as f32 + t) / STONES as f32 * std::f32::consts::TAU;
        super::set::voussoir(
            &mut mould,
            front(0.0, HATCH, 0.0),
            (Vec3::X, Vec3::Y, Vec3::Z),
            (0.985, 1.44),
            (turn(0.012), turn(0.988)),
            0.045,
        );
    }
    roof(&mut stone, &mut mould);
    let (ashlar, dressed) = (set.skins.ashlar, set.skins.stone);
    set.put(stone, ashlar, "terminus-tower", 2);
    set.put(mould, dressed, "terminus-tower-mouldings", 2);
    lived_in(set);
    let mouth = TOWER + Vec3::new(0.0, HATCH, 0.02);
    super::arches::lining(set, &super::arches::course(mouth, Vec3::Z, 1.0), 2);
}

/// A steep roof of lead with a ball on it.
fn roof(stone: &mut Parts, mould: &mut Parts) {
    let top = TOWER + Vec3::new(0.0, TOWER_HIGH + 0.36, DEEP * 0.5);
    let r = TOWER_HALF * std::f32::consts::SQRT_2 * 1.05;
    let turn = Quat::from_rotation_y(std::f32::consts::FRAC_PI_4);
    let mut cone = Parts::new();
    cone.cone(Vec3::ZERO, Vec3::Y * 3.6, r, 0.12, 4);
    stone.add(&cone.mesh(), Mat4::from_rotation_translation(turn, top));
    mould.egg(Vec3::splat(0.2), top + Vec3::Y * 3.75, Quat::IDENTITY);
}

/// The window with somebody's lamp behind it, the bench, the lamp post, and the clock over it all.
fn lived_in(set: &mut Set<'_>) {
    let front = |x: f32, y: f32, out: f32| TOWER + Vec3::new(x, y, -out);
    let (sill, head, wide) = WINDOW;
    let (mut slats, mut iron) = (Parts::new(), Parts::new());
    // Out of the wall is up for them.
    let lie = Mat4::from_rotation_translation(
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        Vec3::ZERO,
    );
    {
        let (mut wood, mut feet) = (Parts::new(), Parts::new());
        bench(&mut wood, &mut feet, Vec3::ZERO, Vec3::NEG_X, 1.5);
        let at = Mat4::from_translation(front(BENCH.1, BENCH.0, 0.0)) * lie;
        slats.add(&wood.mesh(), at);
        iron.add(&feet.mesh(), at);
        let mut post = Parts::new();
        super::shelter::column(&mut post, Vec3::ZERO, 1.9);
        iron.add(
            &post.mesh(),
            Mat4::from_translation(front(LAMP.1, LAMP.0, 0.0)) * lie,
        );
    }
    let mut lights = Parts::new();
    lights.egg(
        Vec3::splat(0.14),
        front(LAMP.1, LAMP.0, 2.02),
        Quat::IDENTITY,
    );
    let burns = StandardMaterial::from_hex(0xffc88a)
        .with_emissive(2.6)
        .with_rim(0.0);
    set.lit(lights, burns, "terminus-wall-lamp", 2);
    for x in [-wide / 3.0, wide / 3.0] {
        iron.cuboid(
            Vec3::new(0.035, head - sill, 0.05),
            front(x, (sill + head) * 0.5, 0.045),
            Quat::IDENTITY,
        );
    }
    for k in 1..4 {
        let y = sill + (head - sill) * k as f32 / 4.0;
        iron.cuboid(
            Vec3::new(wide * 2.0, 0.035, 0.05),
            front(0.0, y, 0.045),
            Quat::IDENTITY,
        );
    }
    let (mut face, mut marks) = (Parts::new(), Parts::new());
    dial(
        &mut face,
        &mut marks,
        front(0.0, 14.15, 0.05),
        Vec3::NEG_Z,
        1.05,
        0.0,
    );
    iron.ring(front(0.0, 14.15, 0.04), Vec3::Z, 1.1, 0.07);
    let (white, black, wood, green) = (
        set.skins.dial,
        set.skins.black,
        set.skins.slats,
        set.skins.iron,
    );
    set.lit(face, white, "terminus-tower-dial", 2);
    set.lit(marks, black, "terminus-tower-strokes", 2);
    set.put(slats, wood, "terminus-wall-bench", 2);
    set.put(iron, green, "terminus-wall-iron", 2);
}

/// What of it is in the way, once it is there. The first few are round the shaft.
pub fn solids() -> [Collider; super::state::TOWER_PARTS as usize] {
    let front = |x: f32, y: f32, z: f32| TOWER + Vec3::new(x, y, z);
    let deep = DEEP * 0.5;
    let (w, top) = (TOWER_HALF, TOWER_HIGH);
    let (low, high) = (HATCH - SHAFT, HATCH + SHAFT);
    let part = |x: (f32, f32), y: (f32, f32)| {
        Collider::cuboid(
            front((x.0 + x.1) * 0.5, (y.0 + y.1) * 0.5, deep),
            Vec3::new(x.1 - x.0, y.1 - y.0, DEEP),
        )
    };
    [
        part((-w, w), (0.0, low)),
        part((-w, -SHAFT), (low, high)),
        part((SHAFT, w), (low, high)),
        part((-w, w), (high, top)),
        // The ledge and the cornice.
        Collider::cuboid(
            front(0.0, LEDGE.0 + 0.1, 0.0),
            Vec3::new(w * 2.0, 0.2, LEDGE.1 * 2.0),
        ),
        Collider::cuboid(front(0.0, CORNICE + 0.3, 0.0), Vec3::new(5.4, 0.6, 1.24)),
        // The bench and the lamp on the wall.
        Collider::cuboid(front(BENCH.1, BENCH.0, -0.24), Vec3::new(0.52, 1.5, 0.48)),
        Collider::cuboid(front(LAMP.1, LAMP.0, -1.0), Vec3::new(0.16, 0.16, 2.0)),
        // The post of the crane.
        Collider::cuboid(
            front(super::third::POST.x, super::third::POST.y, -1.2),
            Vec3::new(0.12, 0.12, 2.4),
        ),
    ]
}
