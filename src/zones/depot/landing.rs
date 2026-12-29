//! Where the slide lets you out: a lamp left burning over the trough, the boards that send
//! riders on to the trams, and the duckboard they stepped out onto.

use relic::prelude::*;

use super::kit::{Emit, Part, Rng, Stage};
use super::props::{TROUGH, TUBE_X};
use super::{EAVES, Mats};

/// The bulb of the lamp over the trough.
pub(super) const LAMP: Vec3 = Vec3::new(TUBE_X, 4.0, 12.6);

/// An enamel board: its face from the sheet (`row` 0 or 1) on a rusted back plate, hung on two
/// rods from `hang_y`.
fn board(sign: &mut Part, rust: &mut Part, iron: &mut Part, c: Vec3, right: Vec3, row: f32) {
    let up = Vec3::Y * 0.255;
    let n = right.cross(Vec3::Y).normalize();
    sign.quad_facing(
        [
            c - right - up,
            c + right - up,
            c + right + up,
            c - right + up,
        ]
        .map(|p| p + n * 0.012),
        [
            Vec2::new(0.0, row * 0.5 + 0.5),
            Vec2::new(1.0, row * 0.5 + 0.5),
            Vec2::new(1.0, row * 0.5),
            Vec2::new(0.0, row * 0.5),
        ],
        n,
    );
    rust.bxr(
        c,
        Vec3::new(right.length() * 2.0 + 0.03, 0.54, 0.02),
        Quat::from_rotation_arc(Vec3::X, right.normalize()),
    );
    for s in [-0.8_f32, 0.8] {
        let top = c + right * s + up;
        let roof_pt = Vec3::new(top.x, EAVES - 0.25, top.z);
        iron.rod(top, roof_pt, 0.008, 5);
        iron.bx(top - Vec3::Y * 0.02, Vec3::new(0.045, 0.065, 0.036));
        // Turnbuckle sleeve midway up each drop rod.
        let mid = top.lerp(roof_pt, 0.28);
        iron.tube(
            mid - Vec3::Y * 0.06,
            mid + Vec3::Y * 0.06,
            0.016,
            0.016,
            6,
            true,
        );
    }
}

/// Builds the lamp, the two boards and the duckboard.
pub(super) fn build(stage: &mut Stage, mats: &Mats) {
    let mut iron = Part::new();
    let mut shade = Part::new();
    let mut bulb = Part::new();
    let mut sign = Part::new();
    let mut rust = Part::new();
    let mut wood = Part::new();
    let mut rng = Rng::new(404);

    // A conduit between two trusses carries the lamp on a drop rod.
    let y = EAVES - 0.25;
    iron.rod(
        Vec3::new(TUBE_X, y, 10.0),
        Vec3::new(TUBE_X, y, 15.0),
        0.02,
        6,
    );
    iron.rod(Vec3::new(TUBE_X, y, LAMP.z), LAMP + Vec3::Y * 0.3, 0.012, 6);
    iron.tube(
        LAMP + Vec3::Y * 0.3,
        LAMP + Vec3::Y * 0.14,
        0.04,
        0.05,
        10,
        true,
    );
    shade.tube(
        LAMP + Vec3::Y * 0.17,
        LAMP - Vec3::Y * 0.02,
        0.06,
        0.27,
        20,
        false,
    );
    bulb.ball(LAMP, 0.085, 12);

    // "To the trams", facing whoever climbs out of the trough; and over the mouth of the tube,
    // facing down the shed, what the trough is.
    board(
        &mut sign,
        &mut rust,
        &mut iron,
        Vec3::new(0.3, 4.55, 0.0),
        Vec3::X * 0.8,
        0.0,
    );
    board(
        &mut sign,
        &mut rust,
        &mut iron,
        Vec3::new(TUBE_X, 3.05, 14.3),
        Vec3::NEG_X * 0.8,
        1.0,
    );

    // The duckboard at the low end of the trough.
    let [x0, z0, x1, _] = TROUGH;
    for x in [x0 + 0.25, x1 - 0.25] {
        wood.bx(Vec3::new(x, 0.025, z0 - 0.42), Vec3::new(0.07, 0.05, 0.72));
    }
    for k in 0..7 {
        let z = z0 - 0.1 - k as f32 * 0.105;
        wood.bxr(
            Vec3::new((x0 + x1) * 0.5 + rng.jitter(0.03), 0.062, z),
            Vec3::new(x1 - x0 - 0.1, 0.024, 0.085),
            Quat::from_rotation_y(rng.jitter(0.02)),
        );
    }

    stage.emit(iron, mats.iron, Emit::GHOST.no_mirror());
    stage.emit(shade, mats.enamel, Emit::GHOST.no_mirror());
    stage.emit(bulb, mats.bulb, Emit::GHOST.no_mirror());
    stage.emit(sign, mats.waysign, Emit::GHOST.no_mirror());
    stage.emit(rust, mats.rust, Emit::PROP.no_mirror());
    stage.emit(wood, mats.wood_dark, Emit::PROP.no_mirror());
}
