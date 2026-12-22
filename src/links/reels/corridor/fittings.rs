//! The doors and lamps of the corridor. They are modelled on a corridor that was never turned and
//! then twisted with it, point by point.

use relic::prelude::*;

use super::{GROUND, HALF, PITCH, twist};
use crate::interact::kit::Parts;

/// Width and height of a door leaf.
const LEAF: (f32, f32) = (0.86, 2.06);
/// The first and last door, and the first and last lamp, in door widths of [`PITCH`].
const DOORS: std::ops::RangeInclusive<u32> = 5..=18;
const LAMPS: std::ops::RangeInclusive<u32> = 0..=14;

/// What a face is made of; the shader reads it from the texture coordinates.
#[derive(Clone, Copy)]
enum Made {
    Door = 0,
    Wood = 1,
    Brass = 2,
    Digit = 3,
    Shade = 4,
}

/// Something to put on a wall: `x` along the corridor, `y` up from the floor, `z` out from the wall.
struct Wall {
    x: f32,
    side: f32,
}

impl Wall {
    fn world(&self) -> Mat4 {
        // On the right the corridor runs to the left for whoever faces the wall, and the other way
        // round: turning about the upright keeps every face facing out.
        let turn = Quat::from_rotation_y(if self.side > 0.0 {
            std::f32::consts::PI
        } else {
            0.0
        });
        Mat4::from_rotation_translation(turn, Vec3::new(self.x, GROUND, self.side * HALF))
    }
}

/// Meshes of everything on the walls, each as large as its indices allow.
pub(super) fn meshes() -> Vec<MeshData> {
    let mut all = vec![MeshData::new(Vec::new(), Vec::new())];
    let mut put = |wall: &Wall, parts: Parts, made: Made| {
        let mesh = parts.mesh();
        let world = wall.world();
        if all
            .last()
            .is_some_and(|m| m.vertices.len() + mesh.vertices.len() > 65_000)
        {
            all.push(MeshData::new(Vec::new(), Vec::new()));
        }
        let Some(to) = all.last_mut() else { return };
        let base = to.vertices.len() as u16;
        for v in &mesh.vertices {
            let p = world.transform_point3(Vec3::from(v.pos));
            let n = world.transform_vector3(Vec3::from(v.normal));
            let mut v = *v;
            v.pos = twist(p).to_array();
            v.normal = (Quat::from_rotation_x(super::turned(p.x)) * n).to_array();
            // The shader tells what it is by the whole twos of the second coordinate.
            let within = match made {
                Made::Wood | Made::Brass => (v.uv[1] * 0.37).rem_euclid(1.0) * 0.98 + 0.01,
                _ => v.uv[1].clamp(0.01, 0.99),
            };
            v.uv[1] = within + 2.0 * made as u32 as f32;
            to.vertices.push(v);
        }
        to.indices.extend(mesh.indices.iter().map(|i| base + i));
    };
    for k in DOORS {
        for side in [-1.0_f32, 1.0] {
            let wall = Wall {
                x: k as f32 * PITCH,
                side,
            };
            let number = 100 + (k - DOORS.start()) * 2 + u32::from(side > 0.0) + 1;
            door(number, |parts, made| put(&wall, parts, made));
        }
    }
    for k in LAMPS {
        for side in [-1.0_f32, 1.0] {
            let wall = Wall {
                x: 13.5 + k as f32 * PITCH,
                side,
            };
            lamp(|parts, made| put(&wall, parts, made));
        }
    }
    all
}

fn door(number: u32, mut put: impl FnMut(Parts, Made)) {
    let v = Vec3::new;
    let turn = Quat::IDENTITY;
    let (w, h) = LEAF;
    let mut leaf = Parts::new();
    // In pieces upwards, so that it turns with the corridor.
    leaf.sheet(3, 10, |a, b| (v((a - 0.5) * w, b * h, 0.022), [a, 1.0 - b]));
    put(leaf, Made::Door);
    let mut frame = Parts::new();
    for side in [-1.0, 1.0] {
        for i in 0..6 {
            let y = (i as f32 + 0.5) * (h + 0.1) / 6.0;
            frame.block(
                v(0.10, (h + 0.1) / 6.0 + 0.002, 0.085),
                0.012,
                v(side * (w * 0.5 + 0.05), y, 0.035),
                turn,
            );
        }
    }
    frame.block(v(w + 0.26, 0.14, 0.10), 0.014, v(0.0, h + 0.07, 0.04), turn);
    frame.block(
        v(w + 0.34, 0.04, 0.14),
        0.012,
        v(0.0, h + 0.155, 0.05),
        turn,
    );
    put(frame, Made::Wood);
    let mut brass = Parts::new();
    brass.block(v(0.045, 0.2, 0.012), 0.004, v(w * 0.41, 1.0, 0.026), turn);
    brass.rod(v(w * 0.41, 1.03, 0.02), v(w * 0.41, 1.03, 0.075), 0.011, 10);
    brass.egg(v(0.031, 0.031, 0.024), v(w * 0.41, 1.03, 0.088), turn);
    brass.block(v(w - 0.12, 0.16, 0.006), 0.002, v(0.0, 0.12, 0.026), turn);
    put(brass, Made::Brass);
    let mut digits = Parts::new();
    let text = [number / 100, number / 10 % 10, number % 10];
    for (i, digit) in text.into_iter().enumerate() {
        let cell = (digit + 9) % 10;
        let x = (i as f32 - 1.0) * 0.082;
        digits.card(
            v(x, 1.62, 0.028),
            Vec3::X * 0.10,
            Vec3::Y * 0.125,
            [cell as f32 / 10.0, 0.0, (cell + 1) as f32 / 10.0, 1.0],
        );
    }
    put(digits, Made::Digit);
}

fn lamp(mut put: impl FnMut(Parts, Made)) {
    let v = Vec3::new;
    let mut brass = Parts::new();
    let out = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    brass.turned(
        &[(0.055, 0.0), (0.05, 0.012), (0.02, 0.022), (0.0, 0.026)],
        18,
        v(0.0, 1.58, 0.0),
        out,
    );
    brass.bent(
        &[
            v(0.0, 1.58, 0.015),
            v(0.0, 1.55, 0.07),
            v(0.0, 1.56, 0.13),
            v(0.0, 1.65, 0.15),
        ],
        0.0085,
        8,
    );
    brass.turned(
        &[(0.012, 0.0), (0.03, 0.012), (0.012, 0.03), (0.01, 0.09)],
        12,
        v(0.0, 1.64, 0.15),
        Quat::IDENTITY,
    );
    put(brass, Made::Brass);
    let mut shade = Parts::new();
    shade.sheet(20, 3, |a, b| {
        let angle = a * std::f32::consts::TAU;
        let r = 0.088 - 0.034 * b;
        (
            v(r * angle.cos(), 1.69 + 0.135 * b, 0.15 - r * angle.sin()),
            [a, b],
        )
    });
    put(shade, Made::Shade);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_on_the_walls_reaches_the_rider() {
        for mesh in meshes() {
            assert!(mesh.vertices.len() < 65_535);
            for v in &mesh.vertices {
                let from_the_axis = Vec2::new(v.pos[1], v.pos[2]).length();
                assert!(from_the_axis > 0.7, "{:?}", v.pos);
            }
        }
    }
}
