//! What stands in the bathhouse: cabins, benches, the cage, pipes, railings and basins.

use super::*;

/// A bathing cabin of painted boards, white and in the colour of whoever it belongs to, with an awning.
pub(super) fn cabin(s: &mut Shapes, side: Side) {
    let (a, b) = plan::cabin(side);
    let own = Of::Painted(side);
    let deep = HALF.z - SILL;
    // Wide ones: whoever arrives by the slide goes past all of them in a third of a second, and narrow ones flicker.
    const BOARDS: usize = 6;
    let wide = deep / BOARDS as f32;
    for (x, to) in [(a - 0.1, a), (b, b + 0.1)] {
        for k in 0..BOARDS {
            let z = SILL + k as f32 * wide;
            let of = if k % 2 == 0 { own } else { Of::White };
            s.board(
                of,
                side,
                [x + 0.02, 0.10, z + 0.003],
                [to - 0.02, LINTEL, z + wide - 0.003],
            );
        }
        // What holds them: a sill, and a post in front.
        s.board(Of::White, side, [x, 0.0, SILL], [to, 0.10, HALF.z]);
        s.board(
            Of::White,
            side,
            [x - 0.015, 0.0, SILL - 0.03],
            [to + 0.015, LINTEL + 0.02, SILL + 0.09],
        );
    }
    let across = (b - a + 0.2) / 16.0;
    for k in 0..16 {
        let x = a - 0.1 + k as f32 * across;
        let of = if k % 2 == 0 { own } else { Of::White };
        s.board(
            of,
            side,
            [x + 0.003, LINTEL + 0.02, SILL - 0.10],
            [x + across - 0.003, LINTEL + 0.10, HALF.z],
        );
        // The awning hangs from its front edge, in scallops.
        let (from, to) = (x, x + across);
        let front = SILL - 0.11;
        for back in [false, true] {
            s.of(of).sheet(8, 3, |u, v| {
                let u = if back { 1.0 - u } else { u };
                let x = from + (to - from) * u;
                let drop = 0.16 + 0.085 * (u * PI).sin().max(0.0).sqrt();
                let z = front - 0.03 * v + if back { 0.004 } else { 0.0 };
                (side.lies(x, LINTEL + 0.09 - drop * v, z), [x, drop * v])
            });
        }
    }
    // The gap between the boards and the wall behind them.
    for x in [a, b - 0.03] {
        s.board(
            Of::Dark,
            side,
            [x, 0.0, HALF.z - 0.03],
            [x + 0.03, LINTEL, HALF.z],
        );
    }
    // A shelf to sit on, and the hook for the robe.
    for k in 0..3 {
        let z = HALF.z - 0.42 + k as f32 * 0.13;
        s.board(
            Of::Wood,
            side,
            [b - 1.15, 0.42, z],
            [b - 0.005, 0.455, z + 0.115],
        );
    }
    s.board(
        Of::White,
        side,
        [b - 1.12, 0.0, HALF.z - 0.34],
        [b - 1.07, 0.42, HALF.z - 0.06],
    );
    s.board(
        Of::White,
        side,
        [a + 0.05, 1.70, HALF.z - 0.03],
        [b - 0.05, 1.82, HALF.z - 0.002],
    );
    for x in [plan::hook(side), b - 0.45] {
        let root = side.lies(x, 1.76, HALF.z - 0.03);
        let tip = side.lies(x, 1.80, HALF.z - 0.16);
        s.of(Of::Thin)
            .bent(&[root, side.lies(x, 1.73, HALF.z - 0.11), tip], 0.012, 8);
        s.of(Of::Thin).bead(0.02, tip, Quat::IDENTITY);
    }
}

/// How large the five pictures are, and how high their middle is over the floor.
const FRIEZE: Vec2 = Vec2::new(7.6, 1.86);
const OVER: f32 = 1.46;

/// What everybody has to know, in small stones, under the great arch that is opposite the cabin of `side`: one winds
/// and one throws, one lays the ball in the bowl, one crosses the bridge, and all three stand on their plates.
pub(super) fn frieze(s: &mut Shapes, side: Side) {
    let middle = match side {
        // The lamps have the other half of that wall.
        Side::Green => 4.2,
        _ => 0.0,
    };
    let at = side.lies(middle, OVER, 0.014 - HALF.z);
    let (right, up) = (side.back(Vec3::X), side.back(Vec3::Y));
    s.of(Of::Frieze)
        .card(at, right * FRIEZE.x, up * FRIEZE.y, [0.0, 0.0, 1.0, 1.0]);
    let half = FRIEZE * 0.5 + Vec2::splat(0.02);
    let turn = side.turn().inverse();
    for end in [-1.0, 1.0] {
        s.of(Of::Brass).cuboid(
            Vec3::new(half.x * 2.0 + 0.05, 0.05, 0.045),
            at + up * (end * half.y),
            turn,
        );
        s.of(Of::Brass).cuboid(
            Vec3::new(0.05, half.y * 2.0 + 0.05, 0.045),
            at + right * (end * half.x),
            turn,
        );
    }
}

/// A plain wooden bench: the one level thing in every picture.
pub(super) fn bench(s: &mut Shapes, side: Side) {
    let (from, to) = plan::bench(side);
    let [x0, z0] = from;
    let [x1, z1] = to;
    let deep = (z1 - z0) / 4.0;
    for k in 0..4 {
        let z = z0 + k as f32 * deep;
        s.board(
            Of::Wood,
            side,
            [x0, 0.40, z + 0.008],
            [x1, 0.44, z + deep - 0.008],
        );
    }
    for x in [x0 + 0.18, x1 - 0.24] {
        for z in [z0 + 0.03, z1 - 0.09] {
            s.board(Of::Wood, side, [x, 0.0, z], [x + 0.06, 0.36, z + 0.06]);
        }
        s.board(
            Of::Wood,
            side,
            [x, 0.35, z0 + 0.02],
            [x + 0.06, 0.40, z1 - 0.02],
        );
        s.board(
            Of::Wood,
            side,
            [x + 0.015, 0.12, z0 + 0.05],
            [x + 0.045, 0.16, z1 - 0.05],
        );
    }
}

/// Round where the water leaves a floor.
pub(super) fn jets(s: &mut Shapes) {
    for side in [Side::Pink, Side::Green] {
        let turn = side.turn().inverse();
        let at = side.lies(0.0, 0.0, 0.0);
        let r = JET + 0.12;
        s.of(Of::Thin).turned(
            &[
                (r + 0.10, 0.0),
                (r + 0.08, 0.035),
                (r, 0.045),
                (r - 0.05, 0.02),
                (r - 0.05, 0.004),
            ],
            48,
            at,
            turn,
        );
        s.of(Of::Dark)
            .turned(&[(r, 0.004), (0.0, 0.004)], 48, at, turn);
        // A grate one can stand on.
        for k in -4_i32..=4 {
            let x = k as f32 * 0.2;
            let z = ((r - 0.03).powi(2) - x * x).max(0.0).sqrt();
            s.of(Of::Thin).cuboid(
                Vec3::new(0.035, 0.02, z * 2.0),
                at + turn * Vec3::new(x, 0.02, 0.0),
                turn,
            );
        }
    }
}

/// The cage on the green floor, of painted iron.
pub(super) fn cage(s: &mut Shapes) {
    let (a, b, high, back, front) = CAGE;
    let (left, right, lintel) = DOOR;
    let green = |x: f32, y: f32, z: f32| Side::Green.lies(x, y, z);
    let iron = s.of(Of::Iron);
    let mut bar = |x: f32, z: f32, from: f32, to: f32| {
        iron.rod(green(x, from, z), green(x, to, z), 0.016, 7);
        iron.bead(0.028, green(x, 1.0, z), Quat::IDENTITY);
    };
    let step = |from: f32, to: f32| {
        let count = ((to - from) / 0.17).round().max(1.0);
        (0..=count as u32).map(move |k| from + (to - from) * k as f32 / count)
    };
    for x in step(a, b) {
        if x > left && x < right {
            bar(x, front, lintel, high);
        } else {
            bar(x, front, 0.0, high);
        }
    }
    for x in [a, b] {
        for z in step(back + 0.12, front) {
            bar(x, z, 0.0, high);
        }
    }
    // The rails, below, in the middle and above, and the lid.
    for y in [0.09, high - 0.35, high] {
        for x in [a, b] {
            iron.rod(green(x, y, back), green(x, y, front), 0.026, 8);
        }
        if y > lintel {
            iron.rod(green(a, y, front), green(b, y, front), 0.026, 8);
        } else {
            iron.rod(green(a, y, front), green(left, y, front), 0.026, 8);
            iron.rod(green(right, y, front), green(b, y, front), 0.026, 8);
        }
    }
    for x in step(a, b) {
        iron.rod(green(x, high, front), green(x, high, back), 0.012, 6);
    }
    for x in [left, right] {
        iron.rod(green(x, 0.0, front), green(x, high, front), 0.045, 10);
    }
    iron.rod(
        green(left, lintel, front),
        green(right, lintel, front),
        0.045,
        10,
    );
    // What the bowl hangs from.
    iron.rod(
        green(BOWL[0], high, front),
        green(BOWL[0], high, back),
        0.03,
        8,
    );
    // Cast-iron base flanges anchoring corner and doorway posts.
    for (x, z) in [
        (a, front),
        (b, front),
        (a, back + 0.12),
        (b, back + 0.12),
        (left, front),
        (right, front),
    ] {
        iron.cone(green(x, 0.0, z), green(x, 0.045, z), 0.068, 0.045, 8);
    }
    // Brass shutter guide tracks along both sides of the doorway.
    let turn = Side::Green.turn().inverse();
    for x in [left - 0.02, right + 0.02] {
        s.of(Of::Thin).cuboid(
            Vec3::new(0.032, high, 0.075),
            green(x, high * 0.5, front - 0.06),
            turn,
        );
    }
}

/// The winch pedestal under the wheel and the two overhead pulley brackets carrying the shutter chain.
pub(super) fn winch_stand(s: &mut Shapes) {
    let [wx, wy, wz] = WHEEL;
    let pink = |x: f32, y: f32, z: f32| Side::Pink.lies(x, y, z);
    // Dark timber pedestal inside the wheel-stand collider, capped and footed in brass.
    s.of(Of::Wood)
        .cuboid(Vec3::new(0.22, 1.26, 0.22), pink(wx, 0.65, wz - 0.35), Quat::IDENTITY);
    let brass = s.of(Of::Thin);
    brass.cuboid(
        Vec3::new(0.30, 0.055, 0.30),
        pink(wx, 0.0275, wz - 0.35),
        Quat::IDENTITY,
    );
    brass.cuboid(
        Vec3::new(0.28, 0.04, 0.28),
        pink(wx, 1.30, wz - 0.35),
        Quat::IDENTITY,
    );
    // Axle bearing housing and shaft reaching forward to the wheel hub.
    brass.cone(
        pink(wx, wy, wz - 0.24),
        pink(wx, wy, wz - 0.16),
        0.105,
        0.062,
        14,
    );
    brass.rod(
        pink(wx, wy, wz - 0.24),
        pink(wx, wy, wz - 0.06),
        0.040,
        12,
    );
    // Overhead jib post and angled brace supporting the first chain pulley above the counterweight.
    let p1 = pink(wx - 0.62, 3.55, wz - 0.30);
    let across = plan::shutter().centre().y;
    let p2 = Vec3::new(-3.55, across, CAGE.4 - 0.03);
    brass.rod(pink(wx, 1.30, wz - 0.35), pink(wx, 3.62, wz - 0.35), 0.034, 10);
    brass.bead(0.054, pink(wx, 3.64, wz - 0.35), Quat::IDENTITY);
    brass.rod(pink(wx, 3.55, wz - 0.35), pink(wx - 0.68, 3.55, wz - 0.30), 0.026, 8);
    brass.rod(pink(wx, 2.85, wz - 0.35), pink(wx - 0.56, 3.55, wz - 0.30), 0.018, 8);
    let d1_a = (pink(wx - 0.62, 1.5, wz - 0.30) - p1).normalize_or(Vec3::NEG_Y);
    let d1_b = (p2 - p1).normalize_or(Vec3::NEG_Z);
    let n1 = d1_a.cross(d1_b).normalize_or(Vec3::X);
    let c1 = p1 + (d1_a + d1_b).normalize_or(Vec3::NEG_Y) * 0.088;
    brass.ring(c1, n1, 0.105, 0.020);
    brass.rod(c1 - n1 * 0.045, c1 + n1 * 0.045, 0.032, 10);
    // Cantilever bracket off the green cage roof supporting the second pulley above the shutter.
    let root = Side::Green.lies(across, CAGE.2, CAGE.4 - 0.03);
    brass.rod(root, p2, 0.028, 8);
    for dx in [DOOR.0, DOOR.1] {
        brass.rod(Side::Green.lies(dx, CAGE.2, CAGE.4), p2 - Vec3::X * 0.14, 0.018, 8);
    }
    let shutter_top = Vec3::new(plan::shutter().high.x, across, CAGE.4 - 0.06);
    let d2_a = (p1 - p2).normalize_or(Vec3::Z);
    let d2_b = (shutter_top - p2).normalize_or(Vec3::NEG_X);
    let n2 = d2_a.cross(d2_b).normalize_or(Vec3::Z);
    let c2 = p2 + (d2_a + d2_b).normalize_or(Vec3::NEG_X) * 0.088;
    brass.ring(c2, n2, 0.105, 0.020);
    brass.rod(c2 - n2 * 0.045, c2 + n2 * 0.045, 0.032, 10);
}

/// What leads from one thing to another: brass pipes along the floors, with a band of enamel in the colour of whoever
/// works it at every length.
pub(super) fn pipes(s: &mut Shapes) {
    let door = (DOOR.0 + DOOR.1) * 0.5;
    let edge = 0.10;
    let pink = [
        Side::Pink.lies(WHEEL[0], 0.03, WHEEL[2] - 0.35),
        Side::Pink.lies(edge - HALF.x, 0.03, WHEEL[2] - 0.35),
        Side::Green.lies(door, 0.03, WHEEL[2] - 0.35),
        Side::Green.lies(door, 0.03, CAGE.4 + 0.75),
    ];
    let [x, _, z] = BOWL;
    let green = [
        Side::Green.lies(x, 0.03, z),
        Side::Green.lies(HALF.y - edge, 0.03, z),
        Side::Blue.lies(HALF.x - 0.7, 0.03, z),
        Side::Blue.lies(HALF.x - 0.7, 0.03, MOAT + 0.6),
        Side::Blue.lies(BRIDGE + 0.3, 0.03, MOAT + 0.6),
    ];
    for (points, side, end_side) in [
        (&pink[..], Side::Pink, Side::Green),
        (&green[..], Side::Green, Side::Blue),
    ] {
        // It comes up out of the floor, under what works it, and anchors at its far end.
        s.of(Of::Thin).cone(
            points[0] + side.down() * 0.03,
            points[0] - side.down() * 0.005,
            0.12,
            0.10,
            16,
        );
        if let Some(&last) = points.last() {
            s.of(Of::Thin).cone(
                last + end_side.down() * 0.03,
                last - end_side.down() * 0.005,
                0.10,
                0.075,
                14,
            );
        }
        for pair in points.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let long = from.distance(to);
            s.of(Of::Thin).rod(from, to, 0.042, 12);
            s.of(Of::Thin).bead(0.062, to, Quat::IDENTITY);
            let way = (to - from) / long.max(1e-3);
            let count = (long / 1.3).max(1.0) as u32;
            for k in 0..count {
                let at = from + way * (long * (k as f32 + 0.5) / count as f32);
                s.of(Of::Painted(side))
                    .rod(at - way * 0.14, at + way * 0.14, 0.052, 12);
                for end in [-0.15, 0.15] {
                    s.of(Of::Thin).rod(
                        at + way * (end - 0.014),
                        at + way * (end + 0.014),
                        0.058,
                        12,
                    );
                }
            }
        }
    }
}

/// The railing round the island: posts with a bead on each, a rail on top and two thinner ones.
pub(super) fn rails(s: &mut Shapes) {
    let brass = s.of(Of::Thin);
    let at = |x: f32, y: f32, z: f32| Side::Blue.lies(x, y, z);
    let (i, gap) = (ISLAND - 0.04, BRIDGE + 0.10);
    for pair in [
        [(-gap, i), (-i, i)],
        [(-i, i), (-i, -i)],
        [(-i, -i), (i, -i)],
        [(i, -i), (i, i)],
        [(i, i), (gap, i)],
    ] {
        let [(ax, az), (bx, bz)] = pair;
        for (y, wide) in [(plan::RAIL, 0.034), (0.70, 0.015), (0.38, 0.015)] {
            brass.rod(at(ax, y, az), at(bx, y, bz), wide, 10);
        }
        let long = (bx - ax).hypot(bz - az);
        let count = (long / 0.95).round().max(1.0) as u32;
        for k in 0..=count {
            let k = k as f32 / count as f32;
            let (x, z) = (ax + (bx - ax) * k, az + (bz - az) * k);
            brass.rod(at(x, 0.0, z), at(x, plan::RAIL, z), 0.026, 10);
            brass.cone(at(x, 0.0, z), at(x, 0.035, z), 0.052, 0.030, 8);
            brass.bead(0.05, at(x, plan::RAIL + 0.03, z), Quat::IDENTITY);
        }
    }
}

/// A tiled post with a small white basin on it, under each tap.
pub(super) fn basins(s: &mut Shapes) {
    for side in Side::ALL {
        let [x, y, z] = plan::tap(side);
        s.board(
            Of::Tile,
            side,
            [x - 0.13, 0.0, z - 0.05],
            [x + 0.13, y + 0.14, z + 0.10],
        );
        let turn = side.turn().inverse();
        let bowl = [
            (0.05, 0.0),
            (0.07, 0.42),
            (0.13, 0.52),
            (0.25, 0.60),
            (0.30, 0.74),
            (0.31, 0.76),
            (0.285, 0.765),
            (0.23, 0.64),
            (0.10, 0.60),
            (0.0, 0.595),
        ];
        s.of(Of::White)
            .turned(&bowl, 32, side.lies(x, 0.0, z - 0.24), turn);
        s.of(Of::Thin)
            .ring(side.lies(x, 0.765, z - 0.24), side.down(), 0.298, 0.012);
    }
}
