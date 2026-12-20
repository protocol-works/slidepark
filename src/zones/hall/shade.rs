//! What throws the live shadows. Two lamps and the sun would each draw the whole hall once more;
//! instead they draw a coarse copy of the big shapes, hidden in the thickness of the real ones, and
//! the few loose things whose shadow tells where they are. The baked light has all the others.

use relic::prelude::*;

use super::geo::{Point, Sheets, tube};
use super::shell::{COLUMN, COLUMNS};
use super::tenth;
use super::trough::{END, LIP, OPENED, OPENING, STEP_FRONT, STEP_TOP, Section, section};
use super::{BACK, MOUTH_HEIGHT, SLAB, fixings, mouth};
use crate::interact::kit::{self, Parts, plain};
use crate::route::MOUTHS;

/// How far inside the skin of a trough its copy lies.
const INSET: f32 = 0.04;

/// What casts besides the copies.
const CASTS: [&str; 12] = [
    "panes-steel",
    "panes-board",
    "hanging-ring",
    "ring-white",
    "ring-colour",
    "ball",
    "duck-body",
    "kickboard",
    "sign-board",
    "chair-shell",
    "chair-frame",
    "bucket-pail",
];

/// Both sides of the sheet `rows`.
fn both(to: &mut Sheets, rows: &[Vec<Point>]) {
    to.whole(rows, false).whole(rows, true);
}

/// Trough `index` in one sheet a side, its skirts, its end, its step and its collar.
fn trough(to: &mut Sheets, solid: &mut Parts, index: usize) {
    const STATIONS: usize = 12;
    let x = mouth(index).x;
    let z = |k: usize| LIP + (END - 0.02 - LIP) * k as f32 / STATIONS as f32;
    let at = |p: Vec2, z: f32| (Vec3::new(x + p.x, p.y, z), Vec2::ZERO);
    let rows: Vec<Vec<Point>> = (0..=STATIONS)
        .map(|k| {
            let s = section(z(k));
            let within = Section {
                half: s.half + INSET,
                floor: s.floor - INSET,
                round: s.round + INSET,
                ..s
            };
            let points = within.inside();
            points
                .iter()
                .step_by(2)
                .map(|(p, _)| at(*p, z(k)))
                .collect()
        })
        .collect();
    both(to, &rows);
    for side in [-1.0, 1.0] {
        let skirt = |z: f32| {
            let s = section(z);
            let out = s.half + 0.068 - INSET;
            vec![
                at(Vec2::new(side * out, s.rim), z),
                at(Vec2::new(side * (out + 0.035), 0.03), z),
            ]
        };
        let spans: &[(f32, f32)] = if index == OPENED && side < 0.0 {
            &[(LIP, OPENING.0), (OPENING.1, END - 0.02)]
        } else {
            &[(LIP, END - 0.02)]
        };
        for (from, until) in spans {
            let rows: Vec<_> = (0..=STATIONS)
                .map(|k| skirt(from + (until - from) * k as f32 / STATIONS as f32))
                .collect();
            both(to, &rows);
        }
    }
    let end = section(END);
    solid.cuboid(
        Vec3::new(2.0 * end.half, end.floor - 0.06, 0.01),
        Vec3::new(x, end.floor * 0.5, END - 0.02),
        Quat::IDENTITY,
    );
    let deep = STEP_FRONT - END;
    solid.cuboid(
        Vec3::new(1.28, STEP_TOP - 0.02, deep - 0.02),
        Vec3::new(x, STEP_TOP * 0.5 - 0.01, END + deep * 0.5),
        Quat::IDENTITY,
    );
    // Open below: the bore goes down behind the lip, and the trough keeps the light off there.
    let collar: Vec<Vec<Point>> = (0..=16)
        .map(|k| {
            let a = (k as f32 / 16.0 - 0.5) * 2.0 * 2.35;
            let p = Vec2::new(a.sin() * 0.92, MOUTH_HEIGHT + a.cos() * 0.92);
            vec![at(p, BACK + 0.005), at(p, BACK + 0.94)]
        })
        .collect();
    both(to, &collar);
}

/// Adds the copies; nothing of them is ever seen.
fn copies(scene: &mut Scene, swing: NodeId) {
    let (mut sheets, mut solid) = (Sheets::new(), Parts::new());
    for index in 0..MOUTHS {
        trough(&mut sheets, &mut solid, index);
        for side in [-1.0, 1.0] {
            let path = fixings::rail(mouth(index).x + side * 0.82);
            let round = TubeOptions::new(0.015)
                .with_radial_segments(4)
                .with_tubular_segments(24);
            let mesh = tube_mesh(&CatmullRomCurve::new(path.to_vec()), &round);
            solid.add(&mesh, Mat4::IDENTITY);
        }
    }
    for at in COLUMNS {
        solid.cuboid(
            Vec3::new(COLUMN - 0.05, SLAB - 0.04, COLUMN - 0.05),
            Vec3::new(at.x, SLAB * 0.5, at.y),
            Quat::IDENTITY,
        );
    }
    sheets.mesh(&solid.mesh(), Mat4::IDENTITY);
    let dark = plain(0x14140f, 1.0, 0.0);
    sheets.spawn(scene, dark, "shade-room");
    // The tenth slide swings, and its copy with it.
    let line = tenth::coarse();
    let home = Mat4::from_translation(-tenth::PIN);
    let mut curl = Sheets::new();
    let rows = tube(&line, (tenth::INNER + tenth::OUTER) * 0.5, 14, Vec2::ONE);
    both(&mut curl, &rows);
    for mut mesh in curl.finish() {
        for v in &mut mesh.vertices {
            v.pos = home.transform_point3(Vec3::from(v.pos)).to_array();
        }
        let mesh = Mesh::new(Geometry::custom(mesh), dark).with_name("shade-tenth");
        scene.add_mesh_to(swing, mesh);
    }
}

/// Leaves the live shadows to the copies and to [`CASTS`]. Call it when all is built: the bake is
/// to know the real shapes.
pub(super) fn draw(scene: &mut Scene, swing: NodeId) {
    for node in kit::find_all(scene, |name| !CASTS.contains(&name)) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
    // The mirror wants them too: what is left out of it casts no shadow in it either.
    copies(scene, swing);
    super::panes::outside(scene);
}
