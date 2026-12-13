//! The greenhouse: an iron-and-glass barrel vault over a nave, with lean-to aisles down both
//! sides, all standing on a brick dwarf wall. The glass is real glass, dirty, with panes
//! missing, so the low sun comes through it and the frame shows as a cage against the sky.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch};
use super::glass::{OldGlass, add_glass, old_glass};
use super::shapes::{ivy_run, lunette, vault};
use super::{GREENHOUSE, Hour};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

const HALF_X: f32 = 15.0;
const HALF_Z: f32 = 8.0;
/// Half the span of the nave.
const NAVE: f32 = 5.0;
/// Heights above the ground: top of the dwarf wall, the aisle eaves, where the aisle roofs
/// meet the nave and the springing of the vault.
const DWARF: f32 = 1.0;
const AISLE_EAVES: f32 = 3.5;
const AISLE_TOP: f32 = 4.9;
const SPRING: f32 = 5.6;
const RISE: f32 = 4.7;
/// Spacing of the ribs.
const BAY: f32 = 2.5;

/// An upright sheet of glass from `a` to `b` along the ground, between heights `y0` and `y1`.
fn sheet(glass: &mut Batch, a: Vec3, b: Vec3, (y0, y1): (f32, f32), normal: Vec3) {
    let length = (b - a).length();
    glass.quad(
        [
            a + Vec3::Y * y0,
            b + Vec3::Y * y0,
            b + Vec3::Y * y1,
            a + Vec3::Y * y1,
        ],
        [[0.0, y1 - y0], [length, y1 - y0], [length, 0.0], [0.0, 0.0]],
        normal,
    );
}

fn glazing(g: Vec3) -> Batch {
    let mut glass = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let n = Vec3::Z * side;
        // Aisle wall, lean-to roof and the strip of clerestory above it.
        let outer = g + Vec3::Z * (side * HALF_Z);
        sheet(
            &mut glass,
            outer - Vec3::X * HALF_X,
            outer + Vec3::X * HALF_X,
            (DWARF, AISLE_EAVES),
            n,
        );
        let inner = g + Vec3::Z * (side * NAVE);
        sheet(
            &mut glass,
            inner - Vec3::X * HALF_X,
            inner + Vec3::X * HALF_X,
            (AISLE_TOP, SPRING),
            n,
        );
        let slope = Vec3::new(0.0, AISLE_TOP - AISLE_EAVES, side * (NAVE - HALF_Z));
        let run = slope.length();
        let eave = outer + Vec3::Y * AISLE_EAVES;
        glass.quad(
            [
                eave - Vec3::X * HALF_X,
                eave + Vec3::X * HALF_X,
                eave + Vec3::X * HALF_X + slope,
                eave - Vec3::X * HALF_X + slope,
            ],
            [
                [0.0, run],
                [2.0 * HALF_X, run],
                [2.0 * HALF_X, 0.0],
                [0.0, 0.0],
            ],
            Vec3::new(0.0, HALF_Z - NAVE, side * (AISLE_TOP - AISLE_EAVES)).normalize(),
        );
    }
    // The ends: the nave's wall and lunette, and the aisles' lean-to ends. The west door is open.
    for side in [-1.0_f32, 1.0] {
        let at = g + Vec3::X * (side * HALF_X);
        let n = Vec3::X * side;
        let door = if side < 0.0 { 1.3 } else { 0.0 };
        for z_side in [-1.0_f32, 1.0] {
            sheet(
                &mut glass,
                at + Vec3::Z * (z_side * door),
                at + Vec3::Z * (z_side * NAVE),
                (DWARF, SPRING),
                n,
            );
            let p = |z: f32, y: f32| at + Vec3::new(0.0, y, z_side * z);
            glass.quad(
                [
                    p(NAVE, DWARF),
                    p(HALF_Z, DWARF),
                    p(HALF_Z, AISLE_EAVES),
                    p(NAVE, AISLE_TOP),
                ],
                [
                    [0.0, AISLE_TOP - DWARF],
                    [HALF_Z - NAVE, AISLE_TOP - DWARF],
                    [HALF_Z - NAVE, AISLE_TOP - AISLE_EAVES],
                    [0.0, 0.0],
                ],
                n,
            );
        }
        lunette(
            &mut glass,
            at + Vec3::Y * SPRING,
            NAVE,
            RISE,
            side,
            (0.0, 0.0),
        );
    }
    glass.append(
        &vault(2.0 * HALF_X, NAVE, RISE, false),
        Mat4::from_translation(g + Vec3::Y * SPRING),
    );
    glass
}

/// The iron: arched ribs over the nave, posts, rafters, eaves, purlins and a crested ridge.
fn frame(g: Vec3) -> Batch {
    let mut iron = Batch::new();
    let arc = |x: f32, j: u32, out: f32| {
        let t = j as f32 / 14.0 * PI;
        g + Vec3::new(x, SPRING + t.sin() * (RISE + out), -t.cos() * (NAVE + out))
    };
    let ribs = (2.0 * HALF_X / BAY) as u32;
    for i in 0..=ribs {
        let x = -HALF_X + BAY * i as f32;
        for j in 0..14 {
            iron.beam(arc(x, j, 0.05), arc(x, j + 1, 0.05), 0.1, 0.16);
        }
        for side in [-1.0_f32, 1.0] {
            let nave = g + Vec3::new(x, 0.0, side * (NAVE + 0.03));
            let outer = g + Vec3::new(x, 0.0, side * (HALF_Z + 0.03));
            iron.beam(nave + Vec3::Y * 0.2, nave + Vec3::Y * SPRING, 0.12, 0.12);
            iron.beam(
                outer + Vec3::Y * DWARF,
                outer + Vec3::Y * AISLE_EAVES,
                0.09,
                0.09,
            );
            iron.beam(
                outer + Vec3::Y * (AISLE_EAVES + 0.03),
                nave + Vec3::Y * (AISLE_TOP + 0.03),
                0.08,
                0.1,
            );
        }
    }
    // Long members: eaves, gutters, purlins round the vault and the ridge.
    let mut long = |y: f32, z: f32, size: f32| {
        iron.beam(
            g + Vec3::new(-HALF_X - 0.08, y, z),
            g + Vec3::new(HALF_X + 0.08, y, z),
            size,
            size,
        );
    };
    for side in [-1.0_f32, 1.0] {
        long(AISLE_EAVES, side * (HALF_Z + 0.04), 0.14);
        long(DWARF + 0.04, side * (HALF_Z + 0.02), 0.1);
        long(AISLE_TOP, side * (NAVE + 0.04), 0.12);
        long(SPRING, side * (NAVE + 0.05), 0.16);
        long(2.3, side * (HALF_Z + 0.03), 0.05);
    }
    for j in [3, 5, 7, 9, 11] {
        let p = arc(0.0, j, 0.04);
        long(p.y - g.y, p.z - g.z, 0.07);
    }
    // Cresting: a low rail of spikes along the ridge with a finial at each end.
    let ridge = SPRING + RISE + 0.1;
    long(ridge + 0.28, 0.0, 0.04);
    let mut x = -HALF_X;
    while x <= HALF_X + 0.01 {
        let foot = g + Vec3::new(x, ridge, 0.0);
        iron.rod(foot, foot + Vec3::Y * 0.42, 0.018, 5);
        x += 0.5;
    }
    for side in [-1.0_f32, 1.0] {
        let foot = g + Vec3::new(side * HALF_X, ridge, 0.0);
        iron.rod(foot, foot + Vec3::Y * 1.3, 0.035, 6);
        iron.cone(foot + Vec3::Y * 0.8, foot + Vec3::Y * 1.0, 0.03, 0.12, 8);
        iron.cone(foot + Vec3::Y * 1.0, foot + Vec3::Y * 1.5, 0.12, 0.0, 8);
        // Uprights and a transom in each end wall; a door frame to the west.
        for z in [-NAVE, -2.5, 2.5, NAVE, -HALF_Z, HALF_Z] {
            let top = if z.abs() > NAVE + 0.1 {
                AISLE_EAVES
            } else if z.abs() > NAVE - 0.1 {
                SPRING
            } else {
                SPRING + RISE * (1.0 - (z / NAVE).powi(2)).sqrt()
            };
            let at = g + Vec3::new(side * (HALF_X + 0.03), 0.0, z);
            iron.beam(at + Vec3::Y * DWARF, at + Vec3::Y * top, 0.1, 0.1);
        }
        let at = g + Vec3::new(side * (HALF_X + 0.03), SPRING, 0.0);
        iron.beam(at - Vec3::Z * NAVE, at + Vec3::Z * NAVE, 0.12, 0.12);
    }
    iron
}

/// Adds the greenhouse.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    ivy: &mut Batch,
) -> BuildResult<()> {
    let g = GREENHOUSE;
    let brick = ctx.material(scene, "brick", 2.0)?;
    let stone = ctx.material(scene, "concrete", 2.0)?;
    // The frame was painted pale green; the paint has chipped to rust.
    let iron = ctx
        .material(scene, "tram_paint", 1.2)?
        .with_color_hex(0xa9bda6);

    // The dwarf wall, with a stone coping, round the aisles; the west doorway cuts it.
    let mut walls = Batch::new();
    let mut coping = Batch::new();
    for side in [-1.0_f32, 1.0] {
        for (batch, y, half_y, out) in [
            (&mut walls, DWARF * 0.5 - 0.3, DWARF * 0.5 + 0.3, 0.16),
            (&mut coping, DWARF + 0.04, 0.06, 0.24),
        ] {
            batch.cuboid(
                g + Vec3::new(0.0, y, side * HALF_Z),
                Vec3::new(HALF_X + out, half_y, out),
                Quat::IDENTITY,
            );
            if side > 0.0 {
                batch.cuboid(
                    g + Vec3::new(HALF_X, y, 0.0),
                    Vec3::new(out, half_y, HALF_Z + out),
                    Quat::IDENTITY,
                );
            } else {
                for z_side in [-1.0_f32, 1.0] {
                    batch.cuboid(
                        g + Vec3::new(-HALF_X, y, z_side * (HALF_Z + 1.3) * 0.5),
                        Vec3::new(out, half_y, (HALF_Z - 1.3) * 0.5 + out),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
    add_batch(scene, walls, brick, "greenhouse-wall", true);
    add_batch(scene, coping, stone, "greenhouse-coping", false);
    add_batch(scene, frame(g), iron, "greenhouse-frame", true);

    // The flood inside, dark and still.
    let water = StandardMaterial::new([0.03, 0.045, 0.035], 0.0, 0.08);
    scene.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(
                2.0 * HALF_X - 0.3,
                2.0 * HALF_Z - 0.3,
            )),
            water,
        )
        .with_name("greenhouse-flood")
        .with_position(g + Vec3::Y * 0.55)
        .with_cast_shadow(false),
    );

    let panes = ctx.texture(scene, "hill_glazing_albedo.png", TexKind::Color)?;
    let material = old_glass(
        hour,
        panes,
        OldGlass {
            tile: [1.0 / 2.4, 1.0 / 2.4],
            glint: 1.4,
            ..OldGlass::default()
        },
    );
    for mesh in glazing(g).finish() {
        add_glass(scene, None, mesh, &material, "greenhouse-glass");
    }

    // What has grown: over the aisle roofs from outside, and down from the ribs within.
    for side in [-1.0_f32, 1.0] {
        let top = g + Vec3::new(0.0, AISLE_EAVES + 0.3, side * (HALF_Z + 0.06));
        ivy_run(
            ivy,
            top - Vec3::X * (HALF_X - 1.0),
            top + Vec3::X * (HALF_X - 9.0),
            Vec3::Z * side,
            6,
            200,
        );
        let top = g + Vec3::new(0.0, SPRING + 0.4, side * (NAVE - 0.3));
        ivy_run(
            ivy,
            top - Vec3::X * (HALF_X - 2.0),
            top + Vec3::X * (HALF_X - 2.0),
            Vec3::Z * -side,
            8,
            220,
        );
    }
    Ok(())
}
