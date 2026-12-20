//! The three marks on the lane: the plates of 1988, and where they were. Today two have left the
//! same behind: a rectangle of cleaner tiles and four screw holes, which the skin of the walls
//! shows (see [`super::skin`]). The first is in the plant room, where nobody has been since to take
//! it down.

use relic::prelude::*;

use super::kit::Frame;
use super::plant::ROOM;
use super::signs::{self, Cell, DEPTH};
use super::{HALL_H, HALL_X, Mats, ROOM_A, ROOM_C};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};

/// Side of the sheet of lime and crusts in its own pixels.
const GRIME: f32 = 1024.0;

/// Where the first is on the plant room's side of the pool: beside the window.
pub(super) const FIRST: (f32, f32) = (-0.30, ROOM.2.0 + 1.55);

/// Places of the three marks: the wall or ceiling each is on, and where on it.
pub(super) fn places() -> [(Frame, f32, f32); 3] {
    [
        (Frame::wall_x(ROOM.0.0, 1.0), FIRST.0, FIRST.1),
        (Frame::ceiling(HALL_H), -5.0, -9.12),
        (Frame::wall_x(-ROOM_C.0, 1.0), 18.2, 1.62),
    ]
}

/// A flat piece of a sheet of `side` pixels, `size` metres across, facing `+Z`.
pub(super) fn card(size: Vec2, cell: Cell, side: f32) -> MeshData {
    use relic::core::Vertex;
    let h = size * 0.5;
    let corner = |x: f32, y: f32, u: f32, v: f32| {
        let uv = [(cell.0 + u * cell.2) / side, (cell.1 + v * cell.3) / side];
        Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], uv)
    };
    MeshData::new(
        vec![
            corner(-h.x, -h.y, 0.0, 1.0),
            corner(h.x, -h.y, 1.0, 1.0),
            corner(h.x, h.y, 1.0, 0.0),
            corner(-h.x, h.y, 0.0, 0.0),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )
}

/// The name of the plate in the plant room.
pub(super) const SEALED: &str = "depth-sealed";

/// One of the six runs of lime and rust.
pub(super) fn run(k: usize) -> Cell {
    ((k % 6) as f32 * 160.0, 0.0, 160.0, 512.0)
}

/// Hangs the plates. `answer` gives the state of each valve that its mark asks for; only they
/// know it.
pub(super) fn build(scene: &mut Scene, mats: &Mats, answer: [u8; 3]) -> Vec<Effect> {
    let mut effects = Vec::new();
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    for (k, ((frame, u, v), state)) in places().iter().zip(answer).enumerate() {
        let mut plate = Parts::new();
        plate.add(
            &signs::plate(DEPTH, signs::depth_plate(state), false),
            signs::on(frame, *u, *v, 0.001),
        );
        if k == 0 {
            // It hangs there to this day; whoever can see it has been to 1988.
            plate.spawn(scene, mats.boards, SEALED, still);
            continue;
        }
        let much = if frame.n.y < -0.5 { 0.34 } else { 0.16 };
        let enamel = signs::glowing(mats.boards, much);
        let node = plate.spawn(scene, enamel, "depth-then", still);
        effects.push(Effect::new(Trigger::Then, 0.0, EffectKind::Show(node)));
    }
    effects
}

/// Runs of lime and rust under whatever leaks or is bolted to the tiles, for good.
pub(super) fn weep(baths: &mut super::Baths<'_, '_>) {
    let mut runs = Parts::new();
    let left = Frame::wall_x(-HALL_X, 1.0);
    let right = Frame::wall_x(HALL_X, -1.0);
    let changing = Frame::wall_x(-ROOM_A.0, 1.0);
    let plunge = Frame::wall_x(-ROOM_C.0, 1.0);
    for (k, (frame, u, top, size)) in [
        (left, 1.3, 0.62, 0.55),
        (left, 2.9, 0.62, 0.6),
        (left, 3.6, 0.62, 0.5),
        (left, -2.6, 2.42, 0.9),
        (left, -4.1, 2.42, 0.7),
        (left, 8.2, 2.42, 1.0),
        (right, -9.3, 2.17, 0.8),
        (right, 3.2, 1.48, 0.5),
        (right, -10.9, 1.48, 0.6),
        (right, -3.6, 4.17, 2.0),
        (right, -5.6, 4.17, 1.4),
        (right, 4.7, 4.17, 1.8),
        (right, -9.0, 4.17, 1.6),
        (left, 6.3, 4.17, 1.9),
        (left, -1.4, 4.17, 1.7),
        (left, 10.7, 4.17, 2.1),
        (changing, -11.4, 2.9, 1.1),
        (plunge, 16.0, 0.82, 0.6),
        (plunge, 16.5, 0.8, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let at = signs::on(&frame, u, top - size * 0.5, 0.0035);
        runs.add(
            &card(Vec2::new(size * 0.3125, size), run(k * 5 + 1), GRIME),
            at,
        );
    }
    let grime = baths.mats.grime;
    let node = baths.fitting("weeps", runs.mesh(), grime);
    baths.no_shadow(node);

    // Where the roof has leaked for years, a wide stain each: its middle, width and height.
    let near = Frame::wall_z(super::HALL_Z.1, -1.0);
    let mut stains = Parts::new();
    for (k, (frame, u, top, wide, high)) in [
        (left, -3.9, 4.19, 2.9, 2.2),
        (left, 5.6, 4.19, 2.6, 2.3),
        (left, 9.8, 4.19, 3.0, 2.6),
        (right, -10.6, 4.19, 2.6, 2.4),
        (right, -6.4, 4.19, 3.1, 2.5),
        (right, 2.4, 4.19, 2.9, 2.7),
        (near, -4.4, 4.19, 2.9, 2.2),
        (near, 2.6, 4.19, 2.4, 1.7),
        (changing, -10.4, 2.98, 2.6, 1.9),
    ]
    .into_iter()
    .enumerate()
    {
        let cell = (
            (k % 2) as f32 * 512.0,
            (k / 2 % 2) as f32 * 512.0,
            512.0,
            512.0,
        );
        let at = signs::on(&frame, u, top - high * 0.5, 0.0022);
        stains.add(&card(Vec2::new(wide, high), cell, 1024.0), at);
    }
    let stain = baths.mats.stain;
    let node = baths.fitting("stains", stains.mesh(), stain);
    baths.no_shadow(node);
}
