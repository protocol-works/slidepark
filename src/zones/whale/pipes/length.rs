//! One loose length of the run: a pipe of glass fibre with a flange moulded on at each end, and a
//! sight glass bolted into its side, through which the water can be seen to arrive.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::kit::{self, Batch, sheet};
use super::{HALF, PIPE, whole};
use crate::interact::kit::Parts;

/// How far up from level the sight glass looks, so that somebody who stands there sees into it.
const SIGHT: f32 = 0.30;
/// The sight glass: half of its straight part, and the radius of its round ends.
const GLASS: (f32, f32) = (0.052, 0.030);
/// The radius of the inside. The wall is as thick as the collar of a coat.
const INNER: f32 = PIPE - 0.013;
/// The outer face of a flange, and how thick that is.
const FACE: f32 = HALF - 0.010;
const THICK: f32 = 0.026;

/// What the small parts and the tackle over the gaps are made of, each a cell of the chart that
/// [`fittings`] makes.
#[derive(Clone, Copy)]
pub enum Cell {
    Steel,
    Rubber,
    Laminate,
    Dark,
    Glass,
    Bright,
    Webbing,
    Stitching,
    Enamel,
    Mark,
    Bolt,
}

/// Colour and roughness of every [`Cell`].
const CELLS: [(u32, f32); 11] = [
    (0x8d9293, 0.52),
    (0x161718, 0.80),
    (0xcbbf98, 0.88),
    (0x0b0c0d, 0.95),
    (0x0a1517, 0.10),
    (0xc6cacb, 0.30),
    (0x8d8a6c, 0.92),
    (0x46574f, 0.92),
    (0xc98a1c, 0.42),
    (0xf4cf1e, 0.55),
    (0x4e5355, 0.34),
];

impl Cell {
    /// `mesh` in this stuff.
    pub fn dye(self, mut mesh: MeshData) -> MeshData {
        let u = (self as usize as f32 + 0.5) / CELLS.len() as f32;
        mesh.vertices.iter_mut().for_each(|v| v.uv = [u, 0.5]);
        mesh
    }
}

/// The material of the small parts of all lengths.
pub fn fittings(scene: &mut Scene) -> StandardMaterial {
    const SIZE: usize = 4;
    let strip = |cell: &dyn Fn(&(u32, f32)) -> [u8; 4]| {
        let row: Vec<u8> = CELLS
            .iter()
            .flat_map(|c| [cell(c); SIZE])
            .flatten()
            .collect();
        Texture2D::from_rgba8((CELLS.len() * SIZE) as u32, SIZE as u32, row.repeat(SIZE))
            .with_generate_mipmaps(false)
    };
    let colour = strip(&|(hex, _)| [(hex >> 16) as u8, (hex >> 8) as u8, *hex as u8, 255]);
    let rough = strip(&|(_, r)| {
        let r = (r * 255.0) as u8;
        [r, r, r, 255]
    })
    .with_srgb(false);
    StandardMaterial::new([1.0; 3], 0.0, 1.0)
        .with_rim(0.0)
        .with_albedo_map(scene.add_texture(colour))
        .with_roughness_map(scene.add_texture(rough))
}

/// A point of the pipe's skin, `x` along it and `s` metres round it from the middle of the glass,
/// `up` metres off it.
fn skin(x: f32, s: f32, up: f32) -> Vec3 {
    let (sin, cos) = (SIGHT + s / PIPE).sin_cos();
    Vec3::new(x, sin * (PIPE + up), cos * (PIPE + up))
}

/// The outline of the glass, `wide` from its middle line, at `u` of the way round.
fn oval(u: f32, wide: f32) -> (f32, f32) {
    let straight = 2.0 * GLASS.0;
    let bend = PI * GLASS.1;
    let way = u * 2.0 * (straight + bend);
    let round = |at: f32, d: f32, from: f32| {
        let a = from + d / GLASS.1;
        (at + a.cos() * wide, a.sin() * wide)
    };
    if way < bend {
        round(GLASS.0, way, -FRAC_PI_2)
    } else if way < bend + straight {
        (GLASS.0 - (way - bend), wide)
    } else if way < 2.0 * bend + straight {
        round(-GLASS.0, way - bend - straight, FRAC_PI_2)
    } else {
        (-GLASS.0 + (way - 2.0 * bend - straight), -wide)
    }
}

/// A moulding that goes round the glass: `profile` is `(how wide, how high)` from its outer foot
/// up and over to its inner one.
fn surround(profile: &[(f32, f32)], into: &mut Batch, dye: Option<Cell>) {
    for pair in profile.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let mesh = sheet(32, 1, |u, v| {
            let (x, s) = oval(u, a.0 + (b.0 - a.0) * v);
            (skin(x, s, a.1 + (b.1 - a.1) * v), [x, s])
        });
        into.add(
            &dye.map_or(mesh.clone(), |cell| cell.dye(mesh)),
            Mat4::IDENTITY,
        );
    }
}

/// A patch of the skin as big as the glass, `up` metres off it. Its texture runs along and up.
fn pane(up: f32) -> MeshData {
    sheet(32, 3, |u, v| {
        let (x, s) = oval(u, GLASS.1 * (1.0 - v));
        // The middle line rather than a point, so that the ends stay round.
        (skin(x, s, up), [x, s])
    })
}

/// A length about its middle along X: its shell, which takes the colour, and its small parts. `fat`
/// swells the shell a little, so that it can stand in the same place as another.
pub fn length(fat: f32) -> [MeshData; 2] {
    let (mut shell, mut small) = (Batch::new(), Batch::new());
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let long = 2.0 * FACE - 0.004;
    shell.at(
        &kit::hollow(PIPE + fat, PIPE - INNER + fat, long, 44),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for side in [-1.0_f32, 1.0] {
        let turn = if side > 0.0 {
            along
        } else {
            Quat::from_rotation_y(PI) * along
        };
        // Modelled along Y, its face up, its hub running down on to the pipe.
        let flange = kit::lathe(
            &[
                (PIPE + fat - 0.002, -0.118),
                (PIPE + fat + 0.004, -0.112),
                (PIPE + fat + 0.006, -0.070),
                (PIPE + fat + 0.015, -THICK - 0.010),
                (PIPE + fat + 0.024, -THICK),
                (0.179 + fat, -THICK),
                (0.185 + fat, -THICK + 0.006),
                (0.185 + fat, -0.006),
                (0.180 + fat, 0.0),
                (PIPE + 0.002, 0.0),
            ],
            32,
        );
        let at = Vec3::X * (side * FACE);
        shell.at(&flange, at, turn);
        // The cut edge of the wall, and the gasket round it.
        small.at(
            &Cell::Laminate.dye(kit::lathe(
                &[(PIPE + 0.003, 0.0008), (INNER - 0.001, 0.0008)],
                44,
            )),
            at,
            turn,
        );
        small.at(
            &Cell::Rubber.dye(kit::lathe(
                &[
                    (0.137, 0.0),
                    (0.137, 0.0075),
                    (0.134, 0.009),
                    (PIPE + 0.006, 0.009),
                    (PIPE + 0.004, 0.0),
                ],
                36,
            )),
            at,
            turn,
        );
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8.0 * TAU;
            let p = Vec3::new(0.0, a.cos() * 0.157, a.sin() * 0.157);
            // The holes, and a steel washer let in round each.
            for x in [side * (FACE + 0.0005), side * (FACE - THICK - 0.0005)] {
                let p = p.with_x(x);
                let mut disc = |r: f32, up: f32, cell: Cell| {
                    let out = Vec3::X * (x - side * (FACE - THICK * 0.5)).signum();
                    let round = kit::lathe(&[(r, up), (0.0, up)], 10);
                    small.at(&cell.dye(round), p, Quat::from_rotation_arc(Vec3::Y, out));
                };
                disc(0.0165, 0.0012, Cell::Steel);
                disc(0.0100, 0.0016, Cell::Dark);
            }
            // Ribs between the bolts that brace the flange.
            let rib = kit::extrude(
                &[
                    (-0.092, 0.106),
                    (-THICK + 0.002, 0.106),
                    (-THICK + 0.002, 0.168 + fat),
                    (-THICK - 0.010, 0.163 + fat),
                    (-0.092, 0.117 + fat),
                ],
                0.009,
                true,
            );
            let round = Quat::from_rotation_x(k as f32 / 8.0 * TAU);
            let face = if side > 0.0 { 0.0 } else { PI };
            shell.at(&rib, at, round * Quat::from_rotation_y(face));
        }
    }
    // The sight glass: a boss moulded on the pipe, the frame on it with its bolts, the pane.
    surround(
        &[(0.056, -0.003), (0.054, 0.006), (0.030, 0.006)],
        &mut shell,
        None,
    );
    surround(
        &[
            (0.049, 0.004),
            (0.049, 0.0095),
            (0.0475, 0.011),
            (0.0325, 0.011),
            (0.0310, 0.0095),
            (0.0310, 0.000),
        ],
        &mut small,
        Some(Cell::Steel),
    );
    small.add(
        &Cell::Glass.dye(round_outwards(pane(0.0045))),
        Mat4::IDENTITY,
    );
    for k in 0..10 {
        let (x, s) = oval((k as f32 + 0.5) / 10.0, 0.0405);
        let (foot, top) = (skin(x, s, 0.010), skin(x, s, 0.0165));
        let mut head = Parts::new();
        head.rod(foot, top, 0.0052, 6);
        small.add(&Cell::Bright.dye(head.mesh()), Mat4::IDENTITY);
    }
    [whole(shell), whole(small)]
}

/// What is sprayed, stuck and scratched on a length: its picture `pipe.webp` laid round it once.
pub fn marks() -> MeshData {
    let reach = HALF - 0.028;
    round_outwards(sheet(1, 44, |u, v| {
        let p = skin((2.0 * u - 1.0) * reach, (0.5 - v) * TAU * PIPE, 0.0012);
        (p, [u, v])
    }))
}

/// Gives `mesh`, a part of the pipe's skin, the normals of a round thing.
fn round_outwards(mut mesh: MeshData) -> MeshData {
    for v in &mut mesh.vertices {
        v.normal = Vec3::from(v.pos)
            .with_x(0.0)
            .normalize_or(Vec3::Y)
            .to_array();
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// The radius at which the water stands behind the glass: just in front of the pane.
pub const SEEN: f32 = PIPE + 0.0055;

/// The water in the glass. The shader works out from this how it stands in the pipe.
pub fn water() -> MeshData {
    round_outwards(pane(SEEN - PIPE))
}

#[cfg(test)]
mod check {
    use super::*;

    /// A length is closed all round: nothing of its shell is missing where the glass is, and what is
    /// painted on it lies on it.
    #[test]
    fn the_marks_lie_on_the_pipe() {
        for v in &marks().vertices {
            let off = Vec3::from(v.pos).with_x(0.0).length() - PIPE;
            assert!((0.0005..0.003).contains(&off), "{off}");
        }
        let [shell, small] = length(0.0);
        for mesh in [&shell, &small] {
            for v in &mesh.vertices {
                let p = Vec3::from(v.pos);
                assert!(p.x.abs() < HALF && p.with_x(0.0).length() < 0.1855, "{p}");
            }
        }
    }

    /// The water lies before the pane and inside its frame.
    #[test]
    fn the_water_is_in_the_glass() {
        for v in &water().vertices {
            let p = Vec3::from(v.pos);
            let off = p.with_x(0.0).length() - PIPE;
            assert!(off > 0.0045 && off < 0.011, "{off}");
            assert!(p.x.abs() < GLASS.0 + GLASS.1 + 1e-4, "{p}");
        }
    }
}
