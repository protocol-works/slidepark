//! What hangs either side of the arriving tube: the lost property shelf under its own lamp, with
//! room in its middle for one more thing, and the poster that says how to slide.

use std::f32::consts::PI;

use relic::prelude::*;

use super::NEAR;
use super::fittings;
use super::geo::{Cut, Point, Sheets};
use super::junk::{Piles, flip_flop};
use super::paint::Paint;
use crate::interact::viewer;
use crate::zone::Collider;

/// Middle of the top of the shelf, at the wall.
const SHELF: Vec3 = Vec3::new(1.79, 1.4, NEAR);
/// The place kept clear on the shelf for a pair of goggles: their middle as they stand there,
/// turned half round so that their tube looks into the hall.
pub(super) const GOGGLES: Vec3 = Vec3::new(SHELF.x, SHELF.y + viewer::REST, NEAR - 0.135);
/// The tube of the lamp over the shelf.
pub(super) const LAMP: Vec3 = Vec3::new(SHELF.x, SHELF.y + 0.86, NEAR - 0.23);
/// Middle of the poster.
const POSTER: Vec3 = Vec3::new(-1.52, 1.77, NEAR);

/// A rectangle of the picture all the paper here is cut from.
const fn cut(x: f32, y: f32, width: f32, height: f32) -> Cut {
    Cut {
        texels: [x, y, width, height],
        side: Vec2::splat(1024.0),
    }
}

/// The shelf, its board and hooks, and what nobody came back for.
fn shelf(piles: &mut Piles, paper: &mut Sheets, solid: &mut Vec<Collider>) {
    // To the right, up, and out of the wall for somebody looking at it.
    let at = |x: f32, y: f32, z: f32| SHELF + Vec3::new(-x, y, -z);
    let flat = Quat::IDENTITY;
    fittings::plank(
        &mut piles.wood,
        Vec3::new(0.96, 0.024, 0.25),
        0.005,
        at(0.0, -0.012, 0.125),
    );
    fittings::plank(
        &mut piles.wood,
        Vec3::new(0.96, 0.03, 0.012),
        0.004,
        at(0.0, 0.0, 0.252),
    );
    piles.card.block(
        Vec3::new(0.94, 0.5, 0.014),
        0.004,
        at(0.0, 0.262, 0.008),
        flat,
    );
    fittings::framed(
        &mut piles.wood,
        at(0.0, 0.625, 0.0225),
        Vec2::new(0.95, 0.167),
        0.025,
    );
    paper.picture(
        cut(0.0, 0.0, 1024.0, 180.0),
        at(0.0, 0.625, 0.0235),
        Vec3::NEG_Z,
        Vec2::new(0.95, 0.167),
    );
    for x in [-0.34, 0.34] {
        piles
            .steel
            .rod(at(x, -0.028, 0.215), at(x, -0.2, 0.008), 0.006, 8);
        piles.steel.block(
            Vec3::new(0.03, 0.23, 0.006),
            0.002,
            at(x, -0.13, 0.004),
            flat,
        );
        piles.steel.block(
            Vec3::new(0.03, 0.006, 0.23),
            0.002,
            at(x, -0.027, 0.118),
            flat,
        );
    }
    for (x, y) in [(-0.45, 0.04), (0.45, 0.04), (-0.45, 0.48), (0.45, 0.48)] {
        piles
            .steel
            .egg(Vec3::new(0.006, 0.006, 0.003), at(x, y, 0.015), flat);
    }
    for x in [-0.36, -0.22, 0.34] {
        let hook = [
            at(x, 0.4, 0.013),
            at(x, 0.385, 0.045),
            at(x, 0.39, 0.06),
            at(x, 0.41, 0.064),
        ];
        piles.steel.bent(&hook, 0.0038, 8);
        piles
            .steel
            .egg(Vec3::new(0.012, 0.016, 0.004), at(x, 0.4, 0.016), flat);
    }
    let pin = at(0.0, 0.49, 0.018);
    // Over the place that is kept clear.
    let note = Vec3::new(GOGGLES.x, SHELF.y + 0.437, NEAR - 0.0165);
    paper.picture(
        cut(620.0, 200.0, 390.0, 250.0),
        note,
        Vec3::NEG_Z,
        Vec2::new(0.19, 0.122),
    );
    piles.orange.egg(Vec3::new(0.006, 0.006, 0.005), pin, flat);

    // Keys with their tag, and a guard's whistle on its cord.
    piles
        .steel
        .ring(at(-0.36, 0.368, 0.058), Vec3::Z, 0.016, 0.0016);
    for (lean, long) in [(-0.22_f32, 0.05_f32), (0.12, 0.042)] {
        let swing = Quat::from_rotation_z(lean);
        let hang = |down: f32| at(-0.36, 0.354, 0.058 + lean * 0.02) + swing * (Vec3::NEG_Y * down);
        piles.steel.ring(hang(0.01), Vec3::Z, 0.0085, 0.0024);
        piles.steel.block(
            Vec3::new(0.006, long, 0.0022),
            0.0008,
            hang(0.018 + long * 0.5),
            swing,
        );
        piles.steel.block(
            Vec3::new(0.013, 0.012, 0.0022),
            0.0008,
            hang(0.012 + long),
            swing,
        );
    }
    let tag = at(-0.335, 0.292, 0.052);
    piles
        .card
        .block(Vec3::new(0.075, 0.038, 0.0016), 0.0006, tag, flat);
    paper.picture(
        cut(620.0, 470.0, 180.0, 90.0),
        tag - Vec3::Z * 0.0012,
        Vec3::NEG_Z,
        Vec2::new(0.074, 0.037),
    );
    let cord = [
        at(-0.22, 0.396, 0.062),
        at(-0.245, 0.32, 0.05),
        at(-0.224, 0.235, 0.046),
        at(-0.2, 0.32, 0.05),
        at(-0.218, 0.396, 0.062),
    ];
    piles.rubber.bent(&cord, 0.0024, 6);
    piles.orange.egg(
        Vec3::new(0.0125, 0.0125, 0.0095),
        at(-0.226, 0.218, 0.046),
        flat,
    );
    piles.orange.block(
        Vec3::new(0.034, 0.011, 0.013),
        0.003,
        at(-0.206, 0.2245, 0.046),
        flat,
    );

    // Folded towels with a pair of armbands on them.
    for (k, (w, h)) in [(0.215, 0.034), (0.2, 0.03), (0.205, 0.028)]
        .into_iter()
        .enumerate()
    {
        let pile = if k == 1 {
            &mut piles.blue
        } else {
            &mut piles.white
        };
        let lift = [0.017, 0.049, 0.078][k];
        let turn = Quat::from_rotation_y(0.05 * (k as f32 - 1.0));
        pile.block(
            Vec3::new(w, h, 0.165),
            h * 0.46,
            at(-0.345, lift, 0.125),
            turn,
        );
    }
    piles
        .orange
        .ring(at(-0.375, 0.11, 0.12), Vec3::Y, 0.038, 0.0185);
    piles.orange.ring(
        at(-0.31, 0.125, 0.14),
        Vec3::new(0.45, 1.0, 0.1),
        0.038,
        0.0185,
    );

    // One flip-flop without its fellow, and sunglasses.
    flip_flop(&mut piles.orange, at(0.37, 0.003, 0.1), 0.25, 1.0);
    for s in [-1.0, 1.0] {
        let lens = at(0.28 + s * 0.026, 0.024, 0.205);
        piles
            .rubber
            .ring(lens, Vec3::new(0.0, 0.2, 1.0), 0.02, 0.0026);
        piles.rubber.egg(
            Vec3::new(0.019, 0.019, 0.0012),
            lens,
            Quat::from_rotation_x(-0.2),
        );
        piles.rubber.rod(
            at(0.28 + s * 0.047, 0.032, 0.2),
            at(0.28 + s * 0.05, 0.006, 0.09),
            0.0018,
            6,
        );
    }
    piles
        .rubber
        .rod(at(0.274, 0.03, 0.205), at(0.286, 0.03, 0.205), 0.002, 6);

    // A child's towel by its corner from the last hook.
    let design = Cut {
        texels: [1024.0 + 256.0, 0.0, 256.0, 1024.0],
        side: Vec2::new(2048.0, 1024.0),
    };
    let rows: Vec<Vec<Point>> = (0..=14)
        .map(|r| {
            let t = 1.0 - r as f32 / 14.0;
            let half = 0.012 + 0.085 * (1.0 - (1.0 - t).powi(3));
            (0..=20)
                .map(|c| {
                    let s = c as f32 / 10.0 - 1.0;
                    let fold = 0.5 + 0.5 * (s * 8.0 + t * 1.3).cos();
                    let out = 0.024 + 0.03 * fold * (0.35 + 0.65 * t) + 0.03 * (1.0 - t).powi(4);
                    let low = 0.02 * s.abs() * t;
                    (
                        at(0.34 + half * s, 0.402 - 0.33 * t - low, out),
                        design.uv(0.5 + 0.5 * s, t * 0.62),
                    )
                })
                .collect()
        })
        .collect();
    piles.cloth.whole(&rows, false);

    fittings::picture_lamp(piles, LAMP + Vec3::Y * 0.03, 0.27);
    solid.push(Collider::aabb(at(0.48, -0.03, 0.25), at(-0.48, 0.74, 0.0)));
}

/// The poster, pinned at three corners; the fourth has come away.
fn poster(piles: &mut Piles, paper: &mut Sheets) {
    let size = Vec2::new(0.5, 0.683);
    let face = cut(1.0, 201.0, 598.0, 818.0);
    let rows: Vec<Vec<Point>> = (0..=12)
        .map(|r| {
            let t = 1.0 - r as f32 / 12.0;
            (0..=10)
                .map(|c| {
                    let s = c as f32 / 10.0;
                    let loose = (s + t - 1.45).max(0.0);
                    let out = 0.004 + 0.4 * loose * loose + 0.002 * (s * PI * 3.0).sin().abs();
                    let p = Vec3::new(
                        (0.5 - s) * size.x + 0.1 * loose * loose,
                        (0.5 - t) * size.y,
                        -out,
                    );
                    (POSTER + p, face.uv(s, t))
                })
                .collect()
        })
        .collect();
    paper.whole(&rows, false);
    for (x, y) in [(-0.46, 0.475), (0.46, 0.475), (-0.46, -0.475)] {
        let at = POSTER + Vec3::new(-x * size.x, y * size.y, -0.007);
        piles
            .steel
            .egg(Vec3::new(0.006, 0.006, 0.004), at, Quat::IDENTITY);
    }
}

/// Builds both.
pub(super) fn build(
    scene: &mut Scene,
    paint: &Paint,
    piles: &mut Piles,
    solid: &mut Vec<Collider>,
) {
    let mut paper = Sheets::new();
    shelf(piles, &mut paper, solid);
    poster(piles, &mut paper);
    paper.spawn(scene, paint.lost, "hall-paper");
}
