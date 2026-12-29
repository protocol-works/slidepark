//! The observer's desk: a long curved oak bench against the wall with two drawer pedestals, a
//! chart board above it, two lamps that are somehow still burning, books, papers, an armillary
//! sphere and the stool the observer pushed back.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::desktop::{armillary, book, lamp};
use super::kit::{self, Batch, Rng};
use super::{ROOM_RADIUS, Set, dir, wall_point};
use crate::zone::{BuildResult, Collider};

/// Angles around the room the desk spans.
const FROM: f32 = 0.30;
const TO: f32 = 1.02;
/// Radius of the desk's back and front edges from the room's axis.
const BACK: f32 = 4.93;
const FRONT: f32 = 4.14;
/// Height of the desk top.
const TOP: f32 = 0.785;

/// Parts of the `sheets` atlas, as `[u0, v0, u1, v1]`.
pub mod sheet {
    /// The printed star chart (4:3).
    pub const CHART: [f32; 4] = [0.002, 0.002, 0.5605, 0.4199];
    /// The observation log.
    pub const LOG: [f32; 4] = [0.5645, 0.002, 0.7793, 0.3086];
    /// A letter.
    pub const LETTER: [f32; 4] = [0.7832, 0.002, 0.998, 0.3086];
    /// An engineering drawing of the telescope (3:2).
    pub const DRAWING: [f32; 4] = [0.002, 0.4238, 0.498, 0.7534];
    /// Plotted star positions.
    pub const PLOT: [f32; 4] = [0.502, 0.4238, 0.7168, 0.7305];
    /// A blank foxed sheet.
    pub const BLANK: [f32; 4] = [0.7207, 0.4238, 0.9355, 0.7305];
}

/// Where the desk is, for the cameras and the walkthrough.
pub struct Desk {
    /// A close camera position over the desk.
    pub view_from: Vec3,
    /// What that camera looks at.
    pub view_at: Vec3,
    /// Where a visitor stands to read the charts.
    pub stand_at: Vec3,
    /// A clear spot under the first lamp: its place on the desk top and the turn that faces the
    /// room.
    pub clear: (Vec3, Quat),
}

/// The rotation that turns local `+Z` towards the room's axis at `angle` around the room (and
/// local `+X` along the wall).
fn inward(angle: f32) -> Quat {
    Quat::from_rotation_y(-angle - FRAC_PI_2)
}

/// A curved slab between two radii and heights from `a0` to `a1` around the room, ends closed.
fn slab(batch: &mut Batch, (r0, r1): (f32, f32), (y0, y1): (f32, f32), (a0, a1): (f32, f32)) {
    let segments = (((a1 - a0) * r1 / 0.18).ceil() as u32).max(2);
    let profile = [(r1, y0), (r1, y1), (r0, y1), (r0, y0), (r1, y0)];
    batch.at(
        &kit::lathe_arc(&profile, segments, a0, a1 - a0),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for a in [a0, a1] {
        batch.cuboid(
            Vec3::new(r1 - r0, y1 - y0, 0.004),
            wall_point(a, (r0 + r1) * 0.5, (y0 + y1) * 0.5),
            Quat::from_rotation_y(-a),
        );
    }
}

/// Builds the desk and everything on and above it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<Desk> {
    let mut rng = Rng::new(77);
    let mid = (FROM + TO) * 0.5;

    // --- Carcass -------------------------------------------------------------------------
    let mut oak = Batch::new();
    let mut fronts = Batch::new();
    let mut brass = Batch::new();
    // Top, with a thinner lip proud of the frieze.
    slab(
        &mut oak,
        (FRONT - 0.035, BACK),
        (TOP - 0.04, TOP),
        (FROM - 0.012, TO + 0.012),
    );
    slab(
        &mut oak,
        (FRONT + 0.01, BACK - 0.02),
        (TOP - 0.13, TOP - 0.04),
        (FROM, TO),
    );
    // Back panel and a foot rail between the pedestals.
    slab(
        &mut oak,
        (BACK - 0.06, BACK - 0.035),
        (0.2, TOP - 0.13),
        (FROM, TO),
    );
    slab(
        &mut oak,
        (FRONT + 0.3, FRONT + 0.36),
        (0.1, 0.16),
        (FROM, TO),
    );
    let pedestal = 0.135;
    for (a0, a1) in [(FROM, FROM + pedestal), (TO - pedestal, TO)] {
        slab(
            &mut oak,
            (FRONT + 0.03, BACK - 0.03),
            (0.085, TOP - 0.13),
            (a0, a1),
        );
        slab(
            &mut oak,
            (FRONT + 0.07, BACK - 0.06),
            (0.0, 0.085),
            (a0 + 0.008, a1 - 0.008),
        );
        let drawers = [(0.10, 0.275), (0.287, 0.46), (0.472, 0.645)];
        for (k, &(y0, y1)) in drawers.iter().enumerate() {
            // The middle drawer of one pedestal was left a hand's width open.
            let open = if k == 1 && a0 > mid {
                0.09
            } else {
                rng.range(0.0, 0.006)
            };
            slab(
                &mut fronts,
                (FRONT + 0.008 - open, FRONT + 0.03 - open),
                (y0, y1),
                (a0 + 0.008, a1 - 0.008),
            );
            if open > 0.05 {
                slab(
                    &mut oak,
                    (FRONT + 0.03 - open, FRONT + 0.05),
                    (y0 + 0.012, y1 - 0.03),
                    (a0 + 0.012, a1 - 0.012),
                );
            }
            let a = (a0 + a1) * 0.5;
            let knob_at = wall_point(a, FRONT + 0.008 - open, (y0 + y1) * 0.5 + 0.02);
            let knob_rot = Quat::from_rotation_arc(Vec3::Y, -dir(a));
            // Brass backplate rose behind each turned drawer pull.
            brass.at(
                &cylinder_mesh(0.024, 0.024, 0.004, 12, false),
                knob_at,
                knob_rot,
            );
            brass.at(
                &kit::lathe(
                    &[
                        (0.0, 0.03),
                        (0.011, 0.028),
                        (0.016, 0.02),
                        (0.007, 0.01),
                        (0.011, 0.0),
                    ],
                    10,
                ),
                knob_at,
                knob_rot,
            );
        }
    }
    set.solid(oak, set.mats.wood.with_color_hex(0xb9a48c), "desk");
    set.solid(
        fronts,
        set.mats.wood.with_color_hex(0xcdb79c),
        "desk-drawers",
    );
    // The desk is in the way from the floor to its top; in four straight pieces.
    for k in 0..4 {
        let a = FROM + (TO - FROM) * (k as f32 + 0.5) / 4.0;
        set.colliders.push(Collider::cuboid_yaw(
            wall_point(a, (FRONT + BACK) * 0.5, TOP * 0.5),
            Vec3::new(BACK - FRONT + 0.1, TOP, (TO - FROM) / 4.0 * BACK + 0.06),
            -a,
        ));
    }

    // --- The chart board on the wall ---------------------------------------------------------
    let mut board = Batch::new();
    let mut pinned = Batch::new();
    let board_at = mid + 0.02;
    let face = -dir(board_at);
    let hung = Quat::from_axis_angle(face, 0.012) * kit::upright(face);
    let board_r = ROOM_RADIUS - 0.062;
    let centre = wall_point(board_at, board_r, 1.72);
    board.cuboid(Vec3::new(1.5, 0.022, 1.02), centre, hung);
    for (offset, size) in [
        (Vec3::new(0.0, 0.0, -0.53), Vec3::new(1.56, 0.04, 0.045)),
        (Vec3::new(0.0, 0.0, 0.53), Vec3::new(1.56, 0.04, 0.045)),
        (Vec3::new(-0.765, 0.0, 0.0), Vec3::new(0.045, 0.04, 1.02)),
        (Vec3::new(0.765, 0.0, 0.0), Vec3::new(0.045, 0.04, 1.02)),
    ] {
        board.cuboid(size, centre + hung * (offset + Vec3::Y * 0.012), hung);
    }
    set.solid(board, set.mats.wood.with_color_hex(0xc9b59a), "chart-board");
    let mut pin = |rect: [f32; 4], size: (f32, f32), at: (f32, f32), turn: f32, lift: f32| {
        let turned = Quat::from_axis_angle(face, turn) * hung;
        let sheet_centre = centre + hung * Vec3::new(at.0, 0.0125 + lift, at.1);
        pinned.at(
            &kit::curled(size.0, size.1, rect, 0.012 + lift * 6.0, 1.2 + turn * 9.0),
            sheet_centre,
            turned,
        );
        // Brass drawing pins at the top two corners of each pinned sheet.
        for sx in [-1.0_f32, 1.0] {
            let tack = sheet_centre
                + turned * Vec3::new(sx * (size.0 * 0.5 - 0.024), 0.006, -(size.1 * 0.5 - 0.024));
            brass.at(
                &cylinder_mesh(0.008, 0.008, 0.004, 8, false),
                tack,
                Quat::from_rotation_arc(Vec3::Y, face),
            );
        }
    };
    pin(sheet::CHART, (0.98, 0.735), (-0.2, 0.0), -0.014, 0.0);
    pin(sheet::PLOT, (0.2, 0.284), (0.52, -0.3), 0.06, 0.001);
    pin(sheet::LOG, (0.2, 0.284), (0.56, 0.05), -0.09, 0.0018);
    pin(sheet::BLANK, (0.17, 0.24), (0.47, 0.33), 0.22, 0.0026);
    pin(sheet::DRAWING, (0.34, 0.226), (-0.42, -0.36), 0.05, 0.001);

    // --- On the desk -----------------------------------------------------------------------------
    let top = |a: f32, r: f32| wall_point(a, r, TOP);
    let mut papers = Batch::new();
    let mut lay = |rect: [f32; 4], size: (f32, f32), at: Vec3, turn: f32, lift: f32| {
        papers.at(
            &kit::curled(size.0, size.1, rect, 0.006 + lift * 4.0, turn * 7.0 + 0.8),
            at + Vec3::Y * (0.0015 + lift),
            Quat::from_rotation_y(turn),
        );
    };
    lay(
        sheet::CHART,
        (0.62, 0.465),
        top(mid - 0.02, 4.48),
        -mid + 1.75,
        0.0,
    );
    lay(
        sheet::DRAWING,
        (0.45, 0.3),
        top(mid + 0.17, 4.42),
        -mid + 1.2,
        0.001,
    );
    lay(
        sheet::LOG,
        (0.21, 0.297),
        top(mid - 0.115, 4.36),
        -mid + 1.4,
        0.002,
    );
    lay(
        sheet::LETTER,
        (0.21, 0.297),
        top(mid + 0.05, 4.33),
        -mid + 1.95,
        0.003,
    );
    lay(
        sheet::PLOT,
        (0.21, 0.297),
        top(mid + 0.075, 4.3),
        -mid + 1.62,
        0.004,
    );
    lay(
        sheet::BLANK,
        (0.21, 0.297),
        top(FROM + 0.1, 4.4),
        -mid + 2.3,
        0.0,
    );
    lay(
        sheet::LETTER,
        (0.21, 0.297),
        top(TO - 0.17, 4.33),
        -mid + 0.9,
        0.0,
    );
    lay(
        sheet::LOG,
        (0.21, 0.297),
        top(TO - 0.2, 4.4),
        -mid + 1.3,
        0.001,
    );
    // Rolled charts tucked cleanly against the back wall between the standing books and the
    // armillary sphere (clear of both).
    let mut rolls = Batch::new();
    for (a, r, length, turn) in [(mid + 0.01, 4.84, 0.44, 0.03), (mid + 0.025, 4.77, 0.48, -0.04)] {
        let mut roll = cylinder_mesh(0.025, 0.025, length, 12, true);
        for v in &mut roll.vertices {
            v.uv = [0.73 + v.uv[1] * 0.19, 0.44 + v.uv[0] * 0.28];
        }
        rolls.at(
            &roll,
            top(a, r) + Vec3::Y * 0.026,
            inward(a + turn) * Quat::from_rotation_z(FRAC_PI_2),
        );
    }
    let aged = set.mats.paper.with_color_hex(0xe2d5b8);
    set.solid(papers, aged, "desk-papers");
    set.solid(pinned, aged, "pinned-papers");
    set.solid(rolls, set.mats.paper.with_double_sided(true), "chart-rolls");

    // Books: a row against the wall between the lamps and two stacks.
    let mut books = Batch::new();
    let mut a = FROM + 0.165;
    for k in 0..11 {
        let height = rng.range(0.21, 0.3);
        let depth = rng.range(0.15, 0.2);
        let (mesh, thick) = book(k + 2, height, depth);
        // The last two lean on the rest.
        let lean = if k >= 9 { -0.3 } else { rng.jitter(0.012) };
        a += thick * 0.5 / 4.8 + if k >= 9 { 0.012 } else { 0.0 };
        books.at(
            &mesh,
            top(a, 4.9 - depth * 0.5 - rng.range(0.0, 0.03))
                + Vec3::Y * (height * 0.5 * lean.cos()),
            inward(a) * Quat::from_rotation_z(lean),
        );
        a += thick * 0.5 / 4.8 + 0.0006;
    }
    for (at, count, first) in [(top(TO - 0.06, 4.66), 4, 13), (top(FROM + 0.07, 4.66), 2, 6)] {
        let mut y = 0.0;
        for k in 0..count {
            let (mesh, thick) = book(first + k * 3, 0.27 - k as f32 * 0.012, 0.19);
            // Lying flat: thickness up, spine towards the room.
            books.at(
                &mesh,
                at + Vec3::Y * (y + thick * 0.5),
                inward(mid + rng.jitter(0.25)) * Quat::from_rotation_z(FRAC_PI_2),
            );
            y += thick;
        }
    }
    set.solid(books, set.mats.books, "books");

    // Lamps, the armillary sphere and the small things (spaced cleanly with zero overlap).
    let mut enamel = Batch::new();
    let mut glow = Batch::new();
    let mut dark = Batch::new();
    let lamps = [
        (FROM + 0.125, 4.7, 0.9, 0.3_f32),
        (TO - 0.145, 4.74, 0.65, -0.25_f32),
    ];
    for (a, r, power, skew) in lamps {
        let foot = top(a, r);
        let bulb = lamp(
            &mut brass,
            &mut enamel,
            &mut glow,
            foot,
            -dir(a) + dir(a + FRAC_PI_2) * skew,
        );
        set.baked.points.push(PointLight::new(
            bulb - Vec3::Y * 0.03,
            0xffa850,
            power * 0.75,
            6.0,
        ));
        // Cloth flex over the back of the desk.
        dark.at(
            &kit::pipe(
                &[
                    foot + dir(a) * 0.08 + Vec3::Y * 0.012,
                    foot + dir(a) * 0.15 + Vec3::Y * 0.006,
                    wall_point(a + 0.02, BACK + 0.012, TOP + 0.004),
                    wall_point(a + 0.03, BACK + 0.03, TOP - 0.3),
                ],
                0.0035,
                5,
                false,
            ),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
    armillary(&mut brass, top(mid + 0.12, 4.68));
    // Warm runtime specular pool from the desk lamps so the brass armillary sphere, reading
    // glass and curved oak catch warm highlights up close (baked light has no specular).
    set.scene.add_point_light(PointLight::new(
        top(mid + 0.05, 4.55) + Vec3::Y * 0.34,
        0xffa44a,
        0.85,
        3.8,
    ));
    // Inkwell and pen, a mug, a reading glass on the chart.
    let inkwell = top(mid - 0.09, 4.62);
    dark.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.032, 0.0),
                (0.034, 0.03),
                (0.02, 0.042),
                (0.013, 0.05),
                (0.0, 0.05),
            ],
            12,
        ),
        inkwell,
        Quat::IDENTITY,
    );
    dark.rod(
        inkwell + Vec3::new(0.06, 0.004, 0.05),
        inkwell + Vec3::new(0.16, 0.004, -0.06),
        0.004,
        6,
    );
    let glass = top(mid + 0.01, 4.5) + Vec3::Y * 0.009;
    brass.at(
        &torus_mesh(0.045, 0.005, 6, 24),
        glass,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    dark.rod(
        glass + Vec3::new(0.05, 0.0, 0.0),
        glass + Vec3::new(0.15, 0.002, 0.03),
        0.007,
        8,
    );
    dark.at(
        &kit::lathe(
            &[
                (0.0, 0.004),
                (0.036, 0.0),
                (0.04, 0.09),
                (0.036, 0.09),
                (0.033, 0.012),
                (0.0, 0.012),
            ],
            14,
        ),
        top(TO - 0.06, 4.34),
        Quat::IDENTITY,
    );
    set.detail(
        brass,
        set.mats.brass.with_metallic(0.6).with_roughness(0.55),
        "desk-brass",
    );
    set.detail(
        enamel,
        // Spun brass, gone brown: only the rim and the inside catch the bulb.
        set.mats
            .brass
            .with_color_hex(0x9a7a4a)
            .with_double_sided(true),
        "desk-enamel",
    );
    set.detail(
        dark,
        StandardMaterial::from_hex(0x16130f).with_roughness(0.45),
        "desk-dark",
    );
    set.overlay(
        glow,
        StandardMaterial::from_hex(0xffd29a)
            .with_emissive(9.0)
            .with_double_sided(true),
        "lamp-glow",
    );

    // --- The stool, pushed back and left askew -----------------------------------------------------
    let mut stool = Batch::new();
    let seat = wall_point(FROM + 0.1, 3.75, 0.0);
    stool.at(
        &kit::lathe(
            &[
                (0.0, 0.5),
                (0.15, 0.5),
                (0.172, 0.512),
                (0.175, 0.535),
                (0.16, 0.545),
                (0.0, 0.54),
            ],
            20,
        ),
        seat,
        Quat::IDENTITY,
    );
    for k in 0..4 {
        let out = dir(0.5 + k as f32 * FRAC_PI_2);
        stool.rod(
            seat + out * 0.2,
            seat + out * 0.105 + Vec3::Y * 0.51,
            0.017,
            8,
        );
        let next = dir(0.5 + (k + 1) as f32 * FRAC_PI_2);
        stool.rod(
            seat + out * 0.17 + Vec3::Y * 0.17,
            seat + next * 0.17 + Vec3::Y * 0.17,
            0.011,
            6,
        );
    }
    set.detail(stool, set.mats.wood.with_color_hex(0xa08a70), "stool");
    set.colliders.push(Collider::cylinder(seat, 0.2, 0.54));

    Ok(Desk {
        view_from: wall_point(mid - 0.3, 3.55, 1.32),
        view_at: wall_point(mid + 0.07, 4.62, 0.98),
        stand_at: wall_point(mid + 0.12, 3.1, 0.0),
        clear: (top(FROM + 0.235, 4.36), inward(FROM + 0.235)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inward_faces_the_axis() {
        let a = 0.7;
        assert!((inward(a) * Vec3::Z + dir(a)).length() < 1e-5);
        assert!((inward(a) * Vec3::X - dir(a + FRAC_PI_2)).length() < 1e-5);
    }
}
