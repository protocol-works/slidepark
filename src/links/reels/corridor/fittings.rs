//! The doors and lamps of the corridor, and the shoes outside its doors. They are modelled on a corridor that was never turned and
//! then twisted with it, point by point.

use relic::prelude::*;

use super::{GROUND, HALF, PITCH, twist};
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;

/// Width and height of a door leaf.
pub(super) const LEAF: (f32, f32) = (0.86, 2.06);
/// The first and last door, and the first and last lamp, in door widths of [`PITCH`].
const DOORS: std::ops::RangeInclusive<u32> = 4..=19;
const LAMPS: std::ops::RangeInclusive<u32> = 0..=16;
/// The door that opens in 1936: its place in [`DOORS`], on the right.
pub(super) const OPENS: u32 = 6;

/// What a face is made of; the shader reads it from the texture coordinates.
#[derive(Clone, Copy)]
enum Made {
    Door = 0,
    Wood = 1,
    Brass = 2,
    Digit = 3,
    Shade = 4,
    Leather = 5,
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

/// The second texture coordinate `v` of a face made of `made`: the shader tells what it is by the
/// whole twos of it.
fn marked(v: f32, made: Made) -> f32 {
    let within = match made {
        Made::Wood | Made::Brass => (v * 0.37).rem_euclid(1.0) * 0.98 + 0.01,
        _ => v.clamp(0.01, 0.99),
    };
    within + 2.0 * made as u32 as f32
}

/// Collects what is on the walls in meshes as large as their indices allow, turned with the corridor.
struct Walls(Vec<MeshData>);

impl Walls {
    fn new() -> Self {
        Self(vec![MeshData::new(Vec::new(), Vec::new())])
    }

    fn put(&mut self, wall: &Wall, parts: Parts, made: Made) {
        let all = &mut self.0;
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
            v.uv[1] = marked(v.uv[1], made);
            to.vertices.push(v);
        }
        to.indices.extend(mesh.indices.iter().map(|i| base + i));
    }
}

/// Meshes of everything that is always on the walls.
pub(super) fn meshes() -> Vec<MeshData> {
    let mut walls = Walls::new();
    let mut put = |wall: &Wall, parts: Parts, made: Made| walls.put(wall, parts, made);
    for k in DOORS {
        for side in [-1.0_f32, 1.0] {
            let wall = Wall {
                x: k as f32 * PITCH,
                side,
            };
            let number = 100 + (k - DOORS.start()) * 2 + u32::from(side > 0.0) + 1;
            let opens = k == OPENS && side > 0.0;
            door(number, opens, |parts, made| put(&wall, parts, made));
        }
    }
    for k in LAMPS {
        for side in [-1.0_f32, 1.0] {
            let wall = Wall {
                x: super::LAMPS.0 + k as f32 * PITCH,
                side,
            };
            lamp(|parts, made| put(&wall, parts, made));
        }
        if k % 2 == 0 {
            let middle = Wall {
                x: super::LAMPS.0 + k as f32 * PITCH,
                side: 0.0,
            };
            bowl(|parts, made| put(&middle, parts, made));
        }
    }
    walls.0
}

/// A glass bowl under the ceiling.
fn bowl(mut put: impl FnMut(Parts, Made)) {
    let v = Vec3::new;
    let top = super::HIGH;
    let mut glass = Parts::new();
    glass.sheet(28, 6, |a, b| {
        let (turn, down) = (a * std::f32::consts::TAU, b * std::f32::consts::FRAC_PI_2);
        let r = 0.21 * down.sin();
        let y = top - 0.075 - 0.095 * down.cos();
        (v(r * turn.cos(), y, r * turn.sin()), [a, 0.5 + 0.4 * b])
    });
    put(glass, Made::Shade);
    let mut brass = Parts::new();
    brass.ring(v(0.0, top - 0.072, 0.0), Vec3::Y, 0.212, 0.009);
    for i in 0..3_u8 {
        let (s, c) = (f32::from(i) * std::f32::consts::TAU / 3.0).sin_cos();
        brass.rod(
            v(0.21 * c, top - 0.07, 0.21 * s),
            v(0.05 * c, top, 0.05 * s),
            0.005,
            6,
        );
    }
    brass.egg(
        v(0.018, 0.022, 0.018),
        v(0.0, top - 0.175, 0.0),
        Quat::IDENTITY,
    );
    put(brass, Made::Brass);
}

/// Shoes put out to be cleaned, a pair here and there. They are there in 1936.
pub(super) fn shoes() -> MeshData {
    let mut walls = Walls::new();
    for k in DOORS {
        for (side, seed) in [(-1.0_f32, 0_u32), (1.0, 1)] {
            let seed = k * 2 + seed;
            if hash1(seed, 5) < 0.3 || (k == OPENS && side > 0.0) {
                continue;
            }
            let wall = Wall {
                x: k as f32 * PITCH + (hash1(seed, 6) - 0.5) * 0.35,
                side,
            };
            let mut pair = Parts::new();
            let heels = hash1(seed, 7) < 0.4;
            for foot in [-1.0_f32, 1.0] {
                let turn = Quat::from_rotation_y(foot * 0.10 + (hash1(seed, 8) - 0.5) * 0.4);
                let at = Vec3::new(foot * 0.058, 0.0, 0.19 + 0.015 * foot);
                let tall = if heels { 0.052 } else { 0.0 };
                pair.egg(
                    Vec3::new(0.043, 0.030, 0.085),
                    at + turn * Vec3::new(0.0, 0.032, 0.070),
                    turn,
                );
                // The sole, longer than the shoe, and the tongue.
                pair.block(
                    Vec3::new(0.074, 0.010, 0.255),
                    0.004,
                    at + turn * Vec3::new(0.0, 0.007 + tall * 0.2, 0.020),
                    turn * Quat::from_rotation_x(tall * 2.0),
                );
                pair.block(
                    Vec3::new(0.040, 0.050, 0.010),
                    0.004,
                    at + turn * Vec3::new(0.0, 0.082, 0.012),
                    turn * Quat::from_rotation_x(-0.6),
                );
                pair.egg(
                    Vec3::new(0.036, 0.040, 0.070),
                    at + turn * Vec3::new(0.0, 0.042 + tall * 0.6, -0.045),
                    turn * Quat::from_rotation_x(tall * 5.0),
                );
                if heels {
                    pair.cone(
                        at + turn * Vec3::new(0.0, 0.0, -0.095),
                        at + turn * Vec3::new(0.0, 0.055, -0.088),
                        0.009,
                        0.021,
                        8,
                    );
                } else {
                    pair.egg(
                        Vec3::new(0.034, 0.034, 0.040),
                        at + turn * Vec3::new(0.0, 0.078, -0.060),
                        turn,
                    );
                    pair.cuboid(
                        Vec3::new(0.066, 0.018, 0.052),
                        at + turn * Vec3::new(0.0, 0.009, -0.075),
                        turn,
                    );
                }
            }
            walls.put(&wall, pair, Made::Leather);
        }
    }
    walls
        .0
        .into_iter()
        .next()
        .unwrap_or_else(|| MeshData::new(Vec::new(), Vec::new()))
}

/// The leaf that opens, with all that is on it: laid out like any door, but about its hinge.
pub(super) fn leaf() -> MeshData {
    let mut all = MeshData::new(Vec::new(), Vec::new());
    let number = 100 + (OPENS - DOORS.start()) * 2 + 2;
    let mut put = |parts: Parts, made: Made| {
        let mesh = parts.mesh();
        let base = all.vertices.len() as u16;
        all.vertices.extend(mesh.vertices.iter().map(|v| {
            let mut v = *v;
            v.pos[0] += LEAF.0 * 0.5;
            v.uv[1] = marked(v.uv[1], made);
            v
        }));
        all.indices.extend(mesh.indices.iter().map(|i| base + i));
    };
    let mut board = Parts::new();
    board.sheet(1, 1, |a, b| {
        (
            Vec3::new((a - 0.5) * LEAF.0, b * LEAF.1, 0.022),
            [a, 1.0 - b],
        )
    });
    put(board, Made::Door);
    on_the_leaf(number, put);
    all
}

fn door(number: u32, opens: bool, mut put: impl FnMut(Parts, Made)) {
    let v = Vec3::new;
    let turn = Quat::IDENTITY;
    let (w, h) = LEAF;
    if !opens {
        let mut leaf = Parts::new();
        // In pieces upwards, so that it turns with the corridor.
        leaf.sheet(3, 10, |a, b| (v((a - 0.5) * w, b * h, 0.022), [a, 1.0 - b]));
        put(leaf, Made::Door);
    }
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
    if !opens {
        on_the_leaf(number, put);
    }
}

/// The handle, the plate and the number of a door.
fn on_the_leaf(number: u32, mut put: impl FnMut(Parts, Made)) {
    let v = Vec3::new;
    let turn = Quat::IDENTITY;
    let w = LEAF.0;
    let mut brass = Parts::new();
    // Stepped Art Deco escutcheon backplate, keyhole collar, knob and kickplate.
    brass.cuboid(v(0.054, 0.23, 0.008), v(w * 0.41, 1.0, 0.024), turn);
    brass.cuboid(v(0.038, 0.18, 0.012), v(w * 0.41, 1.0, 0.027), turn);
    brass.rod(
        v(w * 0.41, 0.94, 0.031),
        v(w * 0.41, 0.94, 0.036),
        0.010,
        8,
    );
    brass.rod(v(w * 0.41, 1.03, 0.02), v(w * 0.41, 1.03, 0.075), 0.011, 8);
    brass.rod(
        v(w * 0.41, 1.03, 0.031),
        v(w * 0.41, 1.03, 0.039),
        0.021,
        10,
    );
    brass.egg(v(0.031, 0.031, 0.024), v(w * 0.41, 1.03, 0.088), turn);
    brass.cuboid(v(w - 0.12, 0.16, 0.006), v(0.0, 0.12, 0.026), turn);
    // Thin hollow brass border framing the room number so digits stay crisp against mahogany.
    for dy in [-0.078_f32, 0.078] {
        brass.cuboid(v(0.31, 0.008, 0.006), v(0.0, 1.62 + dy, 0.025), turn);
    }
    for dx in [-0.151_f32, 0.151] {
        brass.cuboid(v(0.008, 0.164, 0.006), v(dx, 1.62, 0.025), turn);
    }
    for hy in [0.38, 1.68] {
        brass.rod(
            v(-w * 0.495, hy - 0.048, 0.032),
            v(-w * 0.495, hy + 0.048, 0.032),
            0.009,
            6,
        );
    }
    put(brass, Made::Brass);
    let mut digits = Parts::new();
    let text = [number / 100, number / 10 % 10, number % 10];
    for (i, digit) in text.into_iter().enumerate() {
        let cell = (digit + 9) % 10;
        let x = (i as f32 - 1.0) * 0.082;
        digits.card(
            v(x, 1.62, 0.029),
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
    // Stepped Art Deco wall backplate behind the rosette.
    brass.cuboid(v(0.075, 0.19, 0.012), v(0.0, 1.58, 0.006), Quat::IDENTITY);
    brass.turned(
        &[(0.055, 0.0), (0.05, 0.012), (0.02, 0.022), (0.0, 0.026)],
        18,
        v(0.0, 1.58, 0.008),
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
    // Brass gallery bands at the bottom and top rim of the glass shade.
    brass.turned(
        &[(0.088, 0.0), (0.092, 0.004), (0.088, 0.008)],
        16,
        v(0.0, 1.686, 0.15),
        Quat::IDENTITY,
    );
    brass.turned(
        &[(0.054, 0.0), (0.058, 0.0035), (0.054, 0.007)],
        14,
        v(0.0, 1.822, 0.15),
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
