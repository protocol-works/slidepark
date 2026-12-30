//! The things that stand on the desk, as meshes: books cut from the spine atlas, a spun-shade
//! lamp and an armillary sphere.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{self, Batch};

/// A ball of `radius` on the origin.
pub fn ball(radius: f32, rings: u32) -> MeshData {
    let profile: Vec<(f32, f32)> = (0..=rings)
        .map(|k| {
            let a = -FRAC_PI_2 + PI * k as f32 / rings as f32;
            (radius * a.cos(), radius * a.sin())
        })
        .collect();
    kit::lathe(&profile, rings * 2)
}

/// Left edges of the book spines in the `books` atlas, in 1024ths.
const SPINES: [f32; 18] = [
    0.0, 64.0, 122.0, 201.0, 286.0, 328.0, 409.0, 475.0, 538.0, 612.0, 680.0, 717.0, 781.0, 819.0,
    872.0, 922.0, 980.0, 1024.0,
];

/// A book: thickness along `x`, height along `y`, spine on `+z`. Returns it with its thickness.
pub fn book(index: usize, height: f32, depth: f32) -> (MeshData, f32) {
    let index = index % (SPINES.len() - 1);
    let (u0, u1) = (
        (SPINES[index] + 3.0) / 1024.0,
        (SPINES[index + 1] - 3.0) / 1024.0,
    );
    let thick = (u1 - u0) * 0.72;
    let (x, y, z) = (thick * 0.5, height * 0.5, depth * 0.5);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut quad = |corners: [[f32; 3]; 4], normal: [f32; 3], uv: [[f32; 2]; 4]| {
        let base = mesh.vertices.len() as u16;
        for k in 0..4 {
            mesh.vertices.push(Vertex::new(corners[k], normal, uv[k]));
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    let rect = |u0: f32, v0: f32, u1: f32, v1: f32| [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
    let pages = |along: f32| [[0.0, 0.868], [0.0, 0.82], [along, 0.82], [along, 0.868]];
    // Spine, then fore-edge.
    quad(
        [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]],
        [0.0, 0.0, 1.0],
        rect(u0, 0.004, u1, 0.808),
    );
    quad(
        [
            [-x, -y, -z + 0.004],
            [x, -y, -z + 0.004],
            [x, y, -z + 0.004],
            [-x, y, -z + 0.004],
        ],
        [0.0, 0.0, -1.0],
        pages(height * 2.0),
    );
    // Head and tail.
    quad(
        [
            [-x, y - 0.003, z],
            [x, y - 0.003, z],
            [x, y - 0.003, -z],
            [-x, y - 0.003, -z],
        ],
        [0.0, 1.0, 0.0],
        pages(depth * 2.0),
    );
    quad(
        [
            [-x, -y + 0.003, -z],
            [x, -y + 0.003, -z],
            [x, -y + 0.003, z],
            [-x, -y + 0.003, z],
        ],
        [0.0, -1.0, 0.0],
        pages(depth * 2.0),
    );
    // Boards.
    for side in [-1.0_f32, 1.0] {
        quad(
            [
                [side * x, -y, -z],
                [side * x, -y, z],
                [side * x, y, z],
                [side * x, y, -z],
            ],
            [side, 0.0, 0.0],
            rect(u0, 0.885, u1, 0.992),
        );
    }
    kit::fix_winding(&mut mesh);
    (mesh, thick)
}

/// A desk lamp at `foot` with its arm reaching towards `reach`; returns where its bulb is.
pub fn lamp(
    metal: &mut Batch,
    enamel: &mut Batch,
    glow: &mut Batch,
    foot: Vec3,
    reach: Vec3,
) -> Vec3 {
    let reach = reach.normalize_or(Vec3::X);
    metal.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.085, 0.0),
                (0.085, 0.008),
                (0.07, 0.02),
                (0.03, 0.028),
                (0.016, 0.045),
                (0.012, 0.06),
            ],
            20,
        ),
        foot,
        Quat::IDENTITY,
    );
    let head = foot + Vec3::Y * 0.36 + reach * 0.17;
    metal.at(
        &kit::pipe(
            &[
                foot + Vec3::Y * 0.05,
                foot + Vec3::Y * 0.24,
                foot + Vec3::Y * 0.36 + reach * 0.03,
                foot + Vec3::Y * 0.40 + reach * 0.1,
                head + Vec3::Y * 0.02,
            ],
            0.007,
            8,
            true,
        ),
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    // The shade: a spun cone, enamelled outside, white inside.
    let tilt = Quat::from_rotation_arc(Vec3::Y, (Vec3::Y - reach * 0.25).normalize());
    let outside = [
        (0.125, -0.085),
        (0.128, -0.08),
        (0.075, -0.02),
        (0.035, 0.0),
        (0.022, 0.02),
        (0.0, 0.024),
    ];
    enamel.at(&kit::lathe(&outside, 24), head, tilt);
    let inside = [(0.124, -0.087), (0.072, -0.024), (0.03, -0.004)];
    glow.at(&kit::lathe(&inside, 24), head, tilt);
    let bulb = head + tilt * (Vec3::Y * -0.068);
    glow.at(&ball(0.028, 8), bulb, Quat::IDENTITY);
    bulb
}

/// An armillary sphere standing at `foot`, with a turned classical pedestal and wide zodiac band.
pub fn armillary(brass: &mut Batch, foot: Vec3) {
    brass.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.076, 0.0),
                (0.076, 0.008),
                (0.068, 0.014),
                (0.056, 0.018),
                (0.048, 0.028),
                (0.022, 0.038),
                (0.012, 0.058),
                (0.024, 0.078),
                (0.024, 0.088),
                (0.011, 0.104),
                (0.016, 0.125),
                (0.010, 0.145),
                (0.014, 0.152),
            ],
            20,
        ),
        foot,
        Quat::IDENTITY,
    );
    let centre = foot + Vec3::Y * 0.29;
    let radius = 0.135;
    let ring = |r: f32| torus_mesh(r, 0.0042, 6, 40);
    let lay = Quat::from_rotation_x(FRAC_PI_2);
    let tilt = Quat::from_rotation_z(0.41);
    // Meridian in its cradle, horizon band, then the tilted set: equator, tropics, ecliptic.
    brass.at(&ring(radius + 0.01), centre, Quat::IDENTITY);
    brass.at(&ring(radius + 0.012), centre, lay);
    brass.at(&ring(radius), centre, tilt * lay);
    for lat in [-0.41_f32, 0.41] {
        brass.at(
            &ring(radius * lat.cos()),
            centre + tilt * (Vec3::Y * radius * lat.sin()),
            tilt * lay,
        );
    }
    // Wide brass zodiac ecliptic band with beaded rims, tilted across the tropics.
    let zodiac_rot = tilt * Quat::from_rotation_z(0.41);
    let band_r = radius + 0.002;
    let zodiac = kit::lathe(
        &[
            (band_r - 0.003, -0.017),
            (band_r + 0.003, -0.017),
            (band_r + 0.004, -0.013),
            (band_r + 0.002, -0.011),
            (band_r + 0.002, 0.011),
            (band_r + 0.004, 0.013),
            (band_r + 0.003, 0.017),
            (band_r - 0.003, 0.017),
            (band_r - 0.003, -0.017),
        ],
        40,
    );
    brass.at(&zodiac, centre, zodiac_rot);
    brass.at(
        &ring(radius),
        centre,
        tilt * Quat::from_rotation_y(FRAC_PI_2),
    );
    let pole = tilt * (Vec3::Y * (radius + 0.03));
    brass.rod(centre - pole, centre + pole, 0.003, 6);
    brass.at(&ball(0.022, 6), centre, Quat::IDENTITY);
    // The cradle's fork.
    for side in [-1.0, 1.0] {
        brass.at(
            &kit::pipe(
                &[
                    foot + Vec3::Y * 0.14,
                    foot + Vec3::new(side * 0.07, 0.165, 0.0),
                    centre + Vec3::new(side * (radius + 0.012), 0.0, 0.0),
                ],
                0.005,
                6,
                true,
            ),
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    }
}

/// Victorian brass-capped glass inkwell with hinged lid and a dip pen resting beside it.
pub fn inkwell_set(brass: &mut Batch, dark: &mut Batch, at: Vec3, yaw: f32) {
    let rot = Quat::from_rotation_y(yaw);
    // Heavy dark-glass stepped ink bottle.
    dark.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.034, 0.0),
                (0.036, 0.008),
                (0.032, 0.014),
                (0.034, 0.032),
                (0.022, 0.042),
                (0.015, 0.048),
                (0.0, 0.048),
            ],
            14,
        ),
        at,
        Quat::IDENTITY,
    );
    // Turned brass neck collar & hinged dome cap.
    brass.at(
        &kit::lathe(
            &[
                (0.015, 0.044),
                (0.019, 0.046),
                (0.019, 0.054),
                (0.016, 0.058),
                (0.008, 0.062),
                (0.0, 0.063),
            ],
            14,
        ),
        at,
        Quat::IDENTITY,
    );
    // Dip pen resting on the desk beside the inkwell: wooden shaft, brass nib ferrule & nib.
    let tail = at + rot * Vec3::new(0.055, 0.005, 0.055);
    let nib_base = at + rot * Vec3::new(0.145, 0.005, -0.045);
    let nib_tip = at + rot * Vec3::new(0.168, 0.004, -0.070);
    dark.rod(tail, nib_base, 0.0042, 6);
    brass.rod(nib_base, nib_tip, 0.0032, 6);
}

/// Open pair of brass drafting dividers lying flat on a chart.
pub fn dividers(brass: &mut Batch, dark: &mut Batch, at: Vec3, yaw: f32) {
    let rot = Quat::from_rotation_y(yaw);
    let head = at + Vec3::Y * 0.007;
    // Circular hinge joint & top finial handle.
    brass.at(
        &cylinder_mesh(0.011, 0.011, 0.009, 12, false),
        head,
        Quat::IDENTITY,
    );
    brass.rod(
        head + rot * Vec3::new(0.0, 0.0, -0.011),
        head + rot * Vec3::new(0.0, 0.0, -0.032),
        0.0038,
        6,
    );
    // Two splayed brass legs with fine dark-steel needle points.
    for side in [-1.0_f32, 1.0] {
        let knee = head + rot * Vec3::new(side * 0.034, -0.001, 0.115);
        let tip = head + rot * Vec3::new(side * 0.044, -0.004, 0.152);
        brass.rod(head + rot * Vec3::new(side * 0.005, 0.0, 0.008), knee, 0.0038, 6);
        dark.rod(knee, tip, 0.0018, 5);
    }
    // Curved wing-nut adjustment arc spanning between the two legs.
    let arc_pts = [
        head + rot * Vec3::new(-0.025, 0.002, 0.068),
        head + rot * Vec3::new(0.0, 0.002, 0.078),
        head + rot * Vec3::new(0.025, 0.002, 0.068),
    ];
    brass.at(&kit::pipe(&arc_pts, 0.0022, 5, true), Vec3::ZERO, Quat::IDENTITY);
}

/// Pocket brass celestial/surveying compass resting on the desk.
pub fn pocket_compass(brass: &mut Batch, dark: &mut Batch, at: Vec3, yaw: f32) {
    let rot = Quat::from_rotation_y(yaw);
    // Stepped brass case & knurled bezel.
    brass.at(
        &kit::lathe(
            &[
                (0.0, 0.0),
                (0.032, 0.0),
                (0.034, 0.004),
                (0.034, 0.013),
                (0.030, 0.016),
                (0.027, 0.016),
                (0.027, 0.011),
                (0.0, 0.011),
            ],
            20,
        ),
        at,
        Quat::IDENTITY,
    );
    // Dark dial face and brass pointer needle.
    dark.at(
        &cylinder_mesh(0.0265, 0.0265, 0.002, 18, false),
        at + Vec3::Y * 0.0115,
        Quat::IDENTITY,
    );
    brass.rod(
        at + Vec3::Y * 0.0135 - rot * Vec3::new(0.021, 0.0, 0.006),
        at + Vec3::Y * 0.0135 + rot * Vec3::new(0.021, 0.0, 0.006),
        0.0018,
        4,
    );
    // Suspension pendant ring at the crown.
    brass.at(
        &torus_mesh(0.009, 0.002, 5, 14),
        at + Vec3::Y * 0.008 + rot * Vec3::new(0.0, 0.0, -0.041),
        Quat::from_rotation_x(FRAC_PI_2),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn books_take_their_spine_from_the_atlas() {
        let (mesh, thick) = book(3, 0.25, 0.18);
        assert_eq!(mesh.vertices.len(), 24);
        assert!(thick > 0.02 && thick < 0.08);
    }
}
