//! What holds the nine slides together and tells them apart: bolts, gaskets, rails, the strips on
//! the steps, and the number plates over the mouths.

use std::f32::consts::TAU;

use relic::core::lathe_mesh;
use relic::prelude::*;

use super::geo::{Cut, Point, Sheets, lying};
use super::paint::Paint;
use super::trough::{BORE, END, JOINTS, OPENED, OWN, STEP_FRONT, STEP_TOP, WAY, section};
use super::{BACK, mouth};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::route::MOUTHS;

/// Height of the number plates, and their radius.
pub(super) const PLATE_Y: f32 = 2.76;
pub(super) const PLATE_R: f32 = 0.29;

/// A dome-headed bolt, 9 mm proud, at `at` pointing along `out`.
fn bolt(parts: &mut Parts, at: Vec3, out: Vec3) {
    let head = [(0.013, 0.0), (0.0125, 0.004), (0.009, 0.0075), (0.0, 0.009)];
    parts.turned(&head, 8, at, Quat::from_rotation_arc(Vec3::Y, out));
}

/// The way of the grab rail that stands at `x`.
pub(super) fn rail(x: f32) -> [Vec3; 8] {
    [
        Vec3::new(x, 0.0, STEP_FRONT + 0.05),
        Vec3::new(x, 0.5, STEP_FRONT + 0.05),
        Vec3::new(x, 0.86, STEP_FRONT),
        Vec3::new(x, 0.95, STEP_FRONT - 0.14),
        Vec3::new(x, 0.95, END - 0.45),
        Vec3::new(x, 0.88, END - 0.6),
        Vec3::new(x, 0.5, END - 0.64),
        Vec3::new(x, 0.0, END - 0.64),
    ]
}

/// Bolts, seams and the strips on the steps: small things in two materials, all nine at once.
pub(super) fn fixings(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let mut bolts = Parts::new();
    let mut rails = Parts::new();
    let mut dark = Sheets::new();
    let mut gaskets = Parts::new();
    for index in 0..MOUTHS {
        let m = mouth(index);
        for k in 0..16 {
            let a = (k as f32 + 0.5) / 16.0 * TAU;
            let at = Vec3::new(m.x + 1.062 * a.cos(), m.y + 1.062 * a.sin(), BACK + 0.028);
            bolt(&mut bolts, at, Vec3::Z);
        }
        // Where the yellow begins: a gasket squeezed out between two flanges, and their bolts.
        let joint = m + WAY * (OWN + 0.03);
        gaskets.ring(joint, WAY, BORE - 0.012, 0.03);
        for k in 0..20 {
            let a = (k as f32 + 0.5) / 20.0 * TAU;
            let out = Vec3::new(a.cos(), a.sin(), 0.0) * (BORE - 0.012);
            bolt(&mut bolts, joint + out + Vec3::Z * 0.026, Vec3::Z);
        }
        for joint in JOINTS {
            let s = section(joint);
            for side in [-1.0, 1.0] {
                for k in 0..4 {
                    let t = (k as f32 + 0.5) / 4.0;
                    let y = 0.1 + (s.rim - 0.24) * t;
                    let x = s.half + 0.068 + 0.05 * (1.0 - t) + 0.008;
                    bolt(
                        &mut bolts,
                        Vec3::new(m.x + side * x, y, joint + 0.016),
                        Vec3::Z,
                    );
                }
            }
            // The joint inside is filled with sealant that has gone black.
            let line = |z: f32| -> Vec<Point> {
                section(joint)
                    .inside()
                    .into_iter()
                    .map(|(p, s)| {
                        let lift = Vec2::new(-p.x * 0.004, 0.0025);
                        let q = p + lift;
                        (Vec3::new(m.x + q.x, q.y, z), Vec2::new(s, z))
                    })
                    .collect()
            };
            dark.whole(&[line(joint - 0.008), line(joint + 0.008)], true);
        }
        // Rubber strips on the step.
        for k in 0..5 {
            let z = END + 0.09 + k as f32 * 0.085;
            let strip = crate::assets::uv::rounded_box_m(Vec3::new(1.14, 0.008, 0.036), 0.003, 1);
            let at = Vec3::new(m.x, STEP_TOP + 0.003, z);
            dark.mesh(&strip, Mat4::from_translation(at));
        }
        // A grab rail on either side of the steps.
        for side in [-1.0, 1.0] {
            let x = m.x + side * 0.82;
            rails.bent(&rail(x), 0.019, 12);
            for z in [STEP_FRONT + 0.05, END - 0.64] {
                let foot = [
                    (0.048, 0.0),
                    (0.046, 0.007),
                    (0.026, 0.01),
                    (0.024, 0.03),
                    (0.019, 0.032),
                ];
                rails.turned(&foot, 18, Vec3::new(x, 0.0, z), Quat::IDENTITY);
            }
        }
    }
    dark.mesh(&gaskets.mesh(), Mat4::IDENTITY);
    // The frame under the slide that is open at its side.
    let x = mouth(OPENED).x;
    for z in [-6.0, -5.15] {
        let under = section(z).floor - 0.02;
        for side in [-0.42, 0.42] {
            let (foot, top) = (Vec3::new(x + side, 0.0, z), Vec3::new(x + side, under, z));
            bolts.rod(foot, top, 0.021, 10).block(
                Vec3::new(0.11, 0.008, 0.11),
                0.002,
                foot + Vec3::Y * 0.004,
                Quat::IDENTITY,
            );
        }
        bolts
            .rod(
                Vec3::new(x - 0.42, 0.06, z),
                Vec3::new(x + 0.42, under - 0.04, z),
                0.011,
                8,
            )
            .rod(
                Vec3::new(x - 0.5, under - 0.01, z),
                Vec3::new(x + 0.5, under - 0.01, z),
                0.018,
                10,
            );
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut nodes = vec![
        bolts.spawn(
            scene,
            paint.rust.with_color_hex(0xb9aea0),
            "hall-bolts",
            still,
        ),
        rails.spawn(scene, paint.steel, "hall-rails", still),
    ];
    nodes.extend(dark.spawn(scene, paint.rubber, "hall-strips"));
    nodes
}

/// Where a plate was: the paler disc of wall it kept clean, its dirty edge and its two screw
/// holes. Always there, behind the plate.
pub(super) fn ghosts(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    const GHOST: Cut = Cut::new(0.0, 1640.0, 400.0, 400.0);
    let mut marks = Sheets::new();
    for index in 0..MOUTHS {
        let at = Vec3::new(mouth(index).x, PLATE_Y, BACK + 0.008);
        marks.picture(GHOST, at, Vec3::Z, Vec2::splat(PLATE_R * 2.06));
    }
    marks.lay(scene, paint.decals, "hall-ghosts")
}

/// The plate that hangs by one screw today, and how far it has swung round that.
const SWUNG: (usize, f32) = (1, -1.18);

/// Nine enamelled number plates as one mesh; `number(mouth)` is `1..=9`. When they are `old`, one
/// of them has lost a screw.
pub(super) fn plates(number: impl Fn(usize) -> usize, old: bool) -> MeshData {
    const SIZE: f32 = 400.0;
    const PLAIN: Cut = Cut::new(4.0 * SIZE, SIZE, SIZE, SIZE);
    let mut sheet = Sheets::new();
    let dish = [
        (PLATE_R, 0.0),
        (PLATE_R, 0.006),
        (PLATE_R - 0.006, 0.011),
        (0.0, 0.011),
    ];
    let points: Vec<Vec2> = dish.iter().map(|(r, y)| Vec2::new(*r, *y)).collect();
    let mut body = lathe_mesh(&points, &LatheOptions::new(40));
    for v in &mut body.vertices {
        // The rim is the blue of the plate's border.
        v.uv = PLAIN.uv(0.5, 0.025).to_array();
    }
    for index in 0..MOUTHS {
        let k = number(index).clamp(1, 9) - 1;
        let cut = Cut::new((k % 5) as f32 * SIZE, (k / 5) as f32 * SIZE, SIZE, SIZE);
        let at = Vec3::new(mouth(index).x, PLATE_Y, BACK + 0.012);
        // None hangs quite straight.
        let mut lean = Quat::from_rotation_z((index as f32 * 2.4).sin() * 0.035);
        let mut at = at;
        let swung = old && index == SWUNG.0;
        if swung {
            let screw = Vec3::X * (PLATE_R * 0.7);
            lean = Quat::from_rotation_z(SWUNG.1);
            at += screw - lean * screw;
        }
        sheet.mesh(&body, Mat4::from_rotation_translation(lying(), at));
        let mut face = Sheets::new();
        face.disc(cut, Vec3::ZERO, Vec3::Z, PLATE_R - 0.005);
        for mesh in face.finish() {
            let on = Mat4::from_rotation_translation(lean, at + Vec3::Z * 0.0125);
            sheet.mesh(&mesh, on);
        }
        for side in if swung { &[1.0][..] } else { &[-1.0, 1.0] } {
            let mut screw = Parts::new();
            let place = lean * Vec3::new(side * PLATE_R * 0.7, 0.0, 0.012);
            screw.turned(
                &[(0.009, 0.0), (0.008, 0.003), (0.0, 0.0045)],
                10,
                at + place,
                lying(),
            );
            let mut screw = screw.mesh();
            for v in &mut screw.vertices {
                v.uv = PLAIN.uv(0.5, 0.026).to_array();
            }
            sheet.mesh(&screw, Mat4::IDENTITY);
        }
    }
    sheet
        .finish()
        .into_iter()
        .next()
        .unwrap_or(MeshData::new(Vec::new(), Vec::new()))
}
