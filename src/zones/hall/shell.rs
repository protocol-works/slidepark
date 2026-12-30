//! The concrete box: floor, sunken basin, gully, walls, columns and the slab above, with
//! everything the player can stand on or bump into there.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::air::AIR;
use super::geo::{Cut, Point, Sheets, brick, hash};
use super::paint::Paint;
use super::{BACK, HALF_X, NEAR, SLAB, mouth, panes};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::route::MOUTHS;
use crate::zone::Collider;

/// The basin: lowest and highest corner in plan, and its floor and water levels.
pub(super) const BASIN: (Vec2, Vec2) = (Vec2::new(5.5, 0.7), Vec2::new(13.1, 5.5));
pub(super) const BASIN_FLOOR: f32 = -0.3;
pub(super) const WATER: f32 = -0.07;
/// The gully in front of the steps: its middle and half its width.
pub(super) const GULLY: f32 = -2.2;
const GULLY_HALF: f32 = 0.1;
/// Height of the painted dado: as high as the air stands.
const DADO: f32 = AIR;
/// Centres of the columns in plan.
pub(super) const COLUMNS: [Vec2; 8] = [
    Vec2::new(-10.5, -1.2),
    Vec2::new(-4.5, -1.2),
    Vec2::new(4.5, -1.2),
    Vec2::new(10.5, -1.2),
    Vec2::new(-10.5, 3.6),
    Vec2::new(-4.5, 3.6),
    Vec2::new(4.5, 3.6),
    Vec2::new(10.5, 3.6),
];
pub(super) const COLUMN: f32 = 0.42;
/// Where the arriving tube comes through the near wall.
pub(super) const ARRIVAL_HOLE: Vec2 = Vec2::new(0.0, 1.6);

/// A panel of wall with a round hole. `place` takes a point of the panel (right, up) into the
/// room; the panel reaches from `min` to `max`.
pub(super) fn holed(
    sheets: &mut Sheets,
    place: impl Fn(Vec2) -> Vec3,
    (centre, radius): (Vec2, f32),
    (min, max): (Vec2, Vec2),
) {
    let mut angles: Vec<f32> = (0..36).map(|k| k as f32 / 36.0 * TAU).collect();
    for corner in [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y)] {
        let d = corner - centre;
        angles.push(d.y.atan2(d.x).rem_euclid(TAU));
    }
    angles.sort_by(f32::total_cmp);
    angles.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    angles.push(angles[0] + TAU);
    let point = |p: Vec2| -> Point { (place(p), Vec2::new(p.x, -p.y)) };
    let edge = |a: f32| {
        let d = Vec2::new(a.cos(), a.sin());
        let reach = |d: f32, lo: f32, hi: f32| match d {
            d if d > 1e-5 => hi / d,
            d if d < -1e-5 => lo / d,
            _ => f32::MAX,
        };
        let (lo, hi) = (min - centre, max - centre);
        centre + d * reach(d.x, lo.x, hi.x).min(reach(d.y, lo.y, hi.y))
    };
    let rows = [
        angles
            .iter()
            .map(|a| point(centre + Vec2::new(a.cos(), a.sin()) * radius))
            .collect(),
        angles.iter().map(|a| point(edge(*a))).collect(),
    ];
    sheets.whole(&rows, true);
}

/// The floor around the basin and the gully.
fn floor(scene: &mut Scene, paint: &Paint, colliders: &mut Vec<Collider>) {
    let (lo, hi) = BASIN;
    let mut slab = Sheets::new();
    let mut piece = |x0: f32, z0: f32, x1: f32, z1: f32| {
        slab.flat(
            Vec3::new(x0, 0.0, z1),
            Vec3::X * (x1 - x0),
            Vec3::Z * (z0 - z1),
            Vec2::new(x0, z1),
        );
        colliders.push(Collider::floor(
            (x0 + x1) * 0.5,
            (z0 + z1) * 0.5,
            x1 - x0,
            z1 - z0,
            0.0,
        ));
    };
    piece(-HALF_X, BACK, HALF_X, GULLY - GULLY_HALF);
    piece(-HALF_X, GULLY + GULLY_HALF, HALF_X, lo.y);
    piece(-HALF_X, lo.y, lo.x, hi.y);
    piece(hi.x, lo.y, HALF_X, hi.y);
    piece(-HALF_X, hi.y, HALF_X, NEAR);
    slab.spawn(scene, paint.slab, "hall-floor");

    // The gully: a channel with a grating of flat bars let into its edges.
    let mut channel = Sheets::new();
    let deep = Vec3::Y * 0.14;
    let (front, back) = (GULLY + GULLY_HALF, GULLY - GULLY_HALF);
    let run = Vec3::X * (2.0 * HALF_X);
    channel
        .flat(
            Vec3::new(-HALF_X, -0.14, front),
            run,
            Vec3::Z * (back - front),
            Vec2::ZERO,
        )
        .flat(Vec3::new(-HALF_X, -0.14, back), run, deep, Vec2::ZERO)
        .flat(Vec3::new(HALF_X, -0.14, front), -run, deep, Vec2::ZERO);
    channel.spawn(scene, paint.dark, "hall-gully");
    let mut grating = Parts::new();
    let count = (2.0 * HALF_X / 0.036) as i32;
    for k in 0..count {
        // A few bars have gone.
        if hash(k / 2, 3, 5) < 0.02 {
            continue;
        }
        let x = -HALF_X + (k as f32 + 0.5) * 0.036;
        grating.cuboid(
            Vec3::new(0.007, 0.02, 2.0 * GULLY_HALF),
            Vec3::new(x, -0.012, GULLY),
            Quat::IDENTITY,
        );
    }
    for z in [front, back] {
        grating.cuboid(
            Vec3::new(2.0 * HALF_X, 0.026, 0.012),
            Vec3::new(0.0, -0.012, z),
            Quat::IDENTITY,
        );
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    grating.spawn(
        scene,
        paint.rust.with_color_hex(0xa6a29a),
        "hall-grating",
        still,
    );
    colliders.push(Collider::floor(0.0, GULLY, 2.0 * HALF_X, 0.24, -0.002));
}

/// The sunken basin: tiled, with a rounded coping all round.
fn basin(scene: &mut Scene, paint: &Paint, colliders: &mut Vec<Collider>) {
    let (lo, hi) = BASIN;
    let size = hi - lo;
    let wall = Vec3::Y * -BASIN_FLOOR;
    let mut tiles = Sheets::new();
    tiles
        .flat(
            Vec3::new(lo.x, BASIN_FLOOR, hi.y),
            Vec3::X * size.x,
            Vec3::NEG_Z * size.y,
            Vec2::ZERO,
        )
        .flat(
            Vec3::new(lo.x, BASIN_FLOOR, lo.y),
            Vec3::X * size.x,
            wall,
            Vec2::ZERO,
        )
        .flat(
            Vec3::new(hi.x, BASIN_FLOOR, hi.y),
            Vec3::NEG_X * size.x,
            wall,
            Vec2::ZERO,
        )
        .flat(
            Vec3::new(lo.x, BASIN_FLOOR, hi.y),
            Vec3::NEG_Z * size.y,
            wall,
            Vec2::ZERO,
        )
        .flat(
            Vec3::new(hi.x, BASIN_FLOOR, lo.y),
            Vec3::Z * size.y,
            wall,
            Vec2::ZERO,
        );
    tiles.spawn(scene, paint.tile, "hall-basin");

    let mut coping = Parts::new();
    let middle = (lo + hi) * 0.5;
    let wide = 0.3;
    for (length, at, turned) in [
        (
            size.x + 2.0 * wide,
            Vec2::new(middle.x, lo.y - wide * 0.5),
            false,
        ),
        (
            size.x + 2.0 * wide,
            Vec2::new(middle.x, hi.y + wide * 0.5),
            false,
        ),
        (size.y, Vec2::new(lo.x - wide * 0.5, middle.y), true),
        (size.y, Vec2::new(hi.x + wide * 0.5, middle.y), true),
    ] {
        let count = (length / 0.6).round().max(1.0);
        for k in 0..count as i32 {
            let along = (k as f32 + 0.5) / count * length - length * 0.5;
            let each = length / count - 0.006;
            let (dx, dz, sx, sz) = if turned {
                (0.0, along, wide + 0.02, each)
            } else {
                (along, 0.0, each, wide + 0.02)
            };
            // Each stone has settled a little on its own.
            let lift = hash(k, at.x as i32 + at.y as i32 * 7, 9) * 0.006;
            brick(
                &mut coping,
                Vec3::new(sx, 0.05, sz),
                0.016,
                Vec3::new(at.x + dx, 0.004 + lift, at.y + dz),
                Quat::IDENTITY,
            );
        }
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    coping.spawn(
        scene,
        paint.gel.with_color_hex(0x9fc0c9),
        "hall-coping",
        still,
    );
    colliders.push(Collider::floor(
        middle.x,
        middle.y,
        size.x + 0.1,
        size.y + 0.1,
        BASIN_FLOOR,
    ));
}

/// Walls, with the mouths' and the arrival's holes left open.
fn walls(scene: &mut Scene, paint: &Paint, colliders: &mut Vec<Collider>) {
    let mut bare = Sheets::new();
    // The long wall of the mouths, bare concrete to the floor.
    for index in 0..MOUTHS {
        let x = mouth(index).x;
        holed(
            &mut bare,
            |p| Vec3::new(p.x, p.y, BACK),
            (Vec2::new(x, super::MOUTH_HEIGHT), 1.0),
            (Vec2::new(x - 1.5, 0.0), Vec2::new(x + 1.5, SLAB)),
        );
    }
    let up = Vec3::Y * SLAB;
    for x in [-HALF_X, 13.5] {
        bare.flat(
            Vec3::new(x, 0.0, BACK),
            Vec3::X * 0.5,
            up,
            Vec2::new(x, 0.0),
        );
    }
    // Side walls and the near wall: bare above the dado.
    let (length, rest) = (NEAR - BACK, Vec3::Y * (SLAB - DADO));
    let mut painted = Sheets::new();
    let lower = Vec3::Y * DADO;
    let from = Vec2::new(0.0, -DADO);
    panes::wall(&mut bare, DADO);
    bare.flat(Vec3::new(HALF_X, DADO, BACK), Vec3::Z * length, rest, from);
    painted
        .flat(
            Vec3::new(-HALF_X, 0.0, NEAR),
            Vec3::NEG_Z * length,
            lower,
            Vec2::ZERO,
        )
        .flat(
            Vec3::new(HALF_X, 0.0, BACK),
            Vec3::Z * length,
            lower,
            Vec2::ZERO,
        );
    let side = HALF_X - 1.5;
    for x in [HALF_X, -1.5] {
        bare.flat(
            Vec3::new(x, DADO, NEAR),
            Vec3::NEG_X * side,
            rest,
            Vec2::new(-x, -DADO),
        );
        painted.flat(
            Vec3::new(x, 0.0, NEAR),
            Vec3::NEG_X * side,
            lower,
            Vec2::new(-x, 0.0),
        );
    }
    holed(
        &mut bare,
        |p| Vec3::new(-p.x, p.y, NEAR),
        (ARRIVAL_HOLE, 1.02),
        (Vec2::new(-1.5, 0.0), Vec2::new(1.5, SLAB)),
    );
    // The dado goes on under the arriving tube, as far as its hole.
    let edge = |x: f32| {
        let rim = (1.02_f32.powi(2) - x * x).max(0.0).sqrt();
        if rim > 0.0 {
            DADO.min(ARRIVAL_HOLE.y - rim)
        } else {
            DADO
        }
    };
    let strip = |share: f32| -> Vec<Point> {
        (0..=48)
            .map(|k| {
                let x = 1.5 - 3.0 * k as f32 / 48.0;
                let y = edge(x) * share;
                (Vec3::new(x, y, NEAR - 0.002), Vec2::new(-x, -y))
            })
            .collect()
    };
    painted.whole(&[strip(0.0), strip(1.0)], false);
    bare.spawn(scene, paint.shutter, "hall-wall");
    painted.spawn(scene, paint.dado, "hall-dado");

    // The line along the top of the dado, and the coved foot of it.
    let mut line = Parts::new();
    let mut skirt = Parts::new();
    let mut run = |a: Vec3, b: Vec3| {
        let (mid, d) = ((a + b) * 0.5, b - a);
        let size = |h: f32, t: f32| Vec3::new(d.x.abs() + t, h, d.z.abs() + t);
        line.cuboid(size(0.055, 0.008), mid + Vec3::Y * DADO, Quat::IDENTITY);
        skirt.block(
            size(0.12, 0.03),
            0.012,
            mid + Vec3::Y * 0.06,
            Quat::IDENTITY,
        );
    };
    let corner = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    run(corner(-HALF_X, BACK), corner(-HALF_X, NEAR));
    run(corner(HALF_X, BACK), corner(HALF_X, NEAR));
    run(corner(-HALF_X, NEAR), corner(-1.08, NEAR));
    run(corner(1.08, NEAR), corner(HALF_X, NEAR));
    // Column dado trim rings, coved floor plinths, and ceiling-grid collar trim.
    for at in COLUMNS {
        line.cuboid(
            Vec3::new(COLUMN + 0.024, 0.055, COLUMN + 0.024),
            Vec3::new(at.x, DADO, at.y),
            Quat::IDENTITY,
        );
        let top = super::ceiling::height(at);
        line.cuboid(
            Vec3::new(COLUMN + 0.048, 0.036, COLUMN + 0.048),
            Vec3::new(at.x, top - 0.012, at.y),
            Quat::IDENTITY,
        );
        if !inside_basin(at) {
            skirt.cuboid(
                Vec3::new(COLUMN + 0.05, 0.12, COLUMN + 0.05),
                Vec3::new(at.x, 0.06, at.y),
                Quat::IDENTITY,
            );
        }
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    line.spawn(
        scene,
        paint.gel.with_color_hex(0x3f6d80),
        "hall-line",
        still,
    );
    skirt.spawn(
        scene,
        paint.tile.with_color_hex(0x6e8f96),
        "hall-skirt",
        still,
    );

    let thick = 0.5;
    let tall = Vec3::new(0.0, SLAB, 0.0);
    for x in [-1.0, 1.0] {
        colliders.push(Collider::aabb(
            Vec3::new(x * HALF_X, -0.5, BACK - thick),
            Vec3::new(x * (HALF_X + thick), SLAB, NEAR + thick),
        ));
    }
    colliders.push(Collider::aabb(
        Vec3::new(-HALF_X, -0.5, NEAR),
        tall + Vec3::new(HALF_X, 0.0, NEAR + thick),
    ));
}

/// Columns, painted to the height of the dado, and the slab they carry.
fn columns(scene: &mut Scene, paint: &Paint, colliders: &mut Vec<Collider>) {
    let (mut bare, mut painted) = (Parts::new(), Parts::new());
    for at in COLUMNS {
        let base = if inside_basin(at) { BASIN_FLOOR } else { 0.0 };
        let middle = |lo: f32, hi: f32| Vec3::new(at.x, (lo + hi) * 0.5, at.y);
        bare.block(
            Vec3::new(COLUMN, SLAB - DADO + 0.1, COLUMN),
            0.03,
            middle(DADO - 0.1, SLAB),
            Quat::IDENTITY,
        );
        painted.block(
            Vec3::new(COLUMN + 0.008, DADO - base + 0.02, COLUMN + 0.008),
            0.032,
            middle(base - 0.02, DADO),
            Quat::IDENTITY,
        );
        colliders.push(Collider::aabb(
            Vec3::new(at.x - COLUMN * 0.5, base, at.y - COLUMN * 0.5),
            Vec3::new(at.x + COLUMN * 0.5, SLAB, at.y + COLUMN * 0.5),
        ));
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    bare.spawn(scene, paint.shutter, "hall-wall", still);
    painted.spawn(scene, paint.dado, "hall-dado", still);
    let mut slab = Sheets::new();
    slab.flat(
        Vec3::new(-HALF_X, SLAB, BACK),
        Vec3::X * (2.0 * HALF_X),
        Vec3::Z * (NEAR - BACK),
        Vec2::ZERO,
    );
    slab.spawn(scene, paint.shutter.with_color_hex(0x77766f), "hall-slab");
}

/// Whether a point in plan lies in the basin.
pub(super) fn inside_basin(p: Vec2) -> bool {
    let (lo, hi) = BASIN;
    p.x > lo.x && p.x < hi.x && p.y > lo.y && p.y < hi.y
}

/// Water stains, rust runs, damp patches and dust: pictures laid on the surfaces.
fn stains(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    const DRIPS: [Cut; 2] = [
        Cut::new(4.0, 4.0, 1016.0, 1016.0),
        Cut::new(1028.0, 4.0, 1016.0, 1016.0),
    ];
    const DAMP: Cut = Cut::new(4.0, 1028.0, 1016.0, 504.0);
    const RUST: Cut = Cut::new(1028.0, 1028.0, 504.0, 504.0);
    const DUST: Cut = Cut::new(1064.0, 1644.0, 892.0, 392.0);
    let mut marks = Sheets::new();
    // Under the ceiling, between and beside the number plates.
    for k in 0..10 {
        let x = -13.4 + k as f32 * 2.98 + hash(k, 1, 1) * 0.5;
        let size = Vec2::new(1.1 + hash(k, 2, 1) * 0.7, 1.3 + hash(k, 3, 1) * 0.9);
        let at = Vec3::new(x.clamp(-13.2, 13.2), 3.22 - size.y * 0.5, BACK + 0.006);
        marks.picture(DRIPS[k as usize % 2], at, Vec3::Z, size);
    }
    for k in 0..6 {
        let z = -7.4 + k as f32 * 2.7;
        let size = Vec2::new(1.5 + hash(k, 4, 1), 1.5 + hash(k, 5, 1) * 1.1);
        let y = 3.22 - size.y * 0.5;
        let cut = DRIPS[(k as usize + 1) % 2];
        marks.picture(cut, Vec3::new(HALF_X - 0.01, y, z + 0.9), Vec3::NEG_X, size);
    }
    // What has run off every sill, for as long as there has been one.
    for k in 0..panes::COUNT as i32 {
        let (a, b) = panes::span(k as usize);
        for n in 0..2 {
            let h = |salt: u32| hash(k, n, 60 + salt);
            let size = Vec2::new(0.7 + 0.5 * h(0), 0.9 + 0.6 * h(1));
            let z = a + (b - a) * (0.27 + 0.46 * n as f32);
            let at = Vec3::new(-HALF_X + 0.01, panes::SILL + 0.02 - size.y * 0.5, z);
            marks.picture(DRIPS[(k + n) as usize % 2], at, Vec3::X, size);
        }
    }
    for (x, w) in [
        (-12.2, 1.9),
        (-9.1, 1.4),
        (-5.6, 2.2),
        (4.2, 1.7),
        (7.4, 2.4),
        (11.6, 1.8),
    ] {
        let size = Vec2::new(w, 1.5);
        marks.picture(DRIPS[1], Vec3::new(x, 2.46, NEAR - 0.01), Vec3::NEG_Z, size);
    }
    // Rust weeping from the collars' bolts down the concrete.
    for k in 0..MOUTHS as i32 {
        for side in [-1.0, 1.0] {
            let x = mouth(k as usize).x + side * (1.02 + hash(k, 6, 1) * 0.06);
            let size = Vec2::new(0.34, 0.7 + hash(k, 7 + side as i32, 1) * 0.5);
            let at = Vec3::new(x, 1.1 - size.y * 0.5 + 0.1, BACK + 0.007);
            marks.picture(RUST, at, Vec3::Z, size);
        }
    }
    // Damp on the floor below the worst of the ceiling, and dirt along the walls.
    for (x, z, w, d) in [
        (-7.3, 1.4, 3.2, 1.9),
        (2.2, -0.6, 2.4, 1.3),
        (-11.8, -0.4, 2.2, 1.4),
        (-1.6, 5.4, 2.6, 1.2),
        (3.6, 6.6, 2.0, 1.1),
    ] {
        marks.picture(DAMP, Vec3::new(x, 0.004, z), Vec3::Y, Vec2::new(w, d));
    }
    for k in 0..7 {
        let x = -12.0 + k as f32 * 4.0;
        marks.picture_up(
            DUST,
            Vec3::new(x, 0.005, NEAR - 0.46),
            (Vec3::Y, Vec3::Z),
            Vec2::new(3.9, 0.9),
        );
    }
    for x in [-HALF_X + 0.4, HALF_X - 0.4] {
        for z in [-6.2, -2.0, 6.4] {
            marks.picture_up(
                DUST,
                Vec3::new(x, 0.005, z),
                (Vec3::Y, Vec3::X * x.signum()),
                Vec2::new(2.8, 0.8),
            );
        }
    }
    let mut nodes = marks.lay(scene, paint.decals, "hall-stains");
    // Keep clear: a hatched box on the floor before every slide.
    let mut boxes = Sheets::new();
    let hatch = Cut {
        texels: [0.0, 0.0, 1024.0, 592.0],
        side: Vec2::new(1024.0, 592.0),
    };
    for k in 0..MOUTHS {
        let at = Vec3::new(mouth(k).x, 0.0035, GULLY + GULLY_HALF + 0.62);
        boxes.picture(hatch, at, Vec3::Y, Vec2::new(1.9, 1.1));
    }
    nodes.extend(boxes.lay(scene, paint.hatch, "hall-hatch"));
    nodes
}

/// Builds the shell and returns what is too thin for a lightmap.
pub(super) fn build(
    scene: &mut Scene,
    paint: &Paint,
    colliders: &mut Vec<Collider>,
) -> Vec<NodeId> {
    floor(scene, paint, colliders);
    basin(scene, paint, colliders);
    walls(scene, paint, colliders);
    columns(scene, paint, colliders);
    // What loose things that hang or rise come to rest against.
    colliders.push(Collider::aabb(
        Vec3::new(-HALF_X, 3.02, BACK),
        Vec3::new(HALF_X, 3.5, NEAR),
    ));
    stains(scene, paint)
}
