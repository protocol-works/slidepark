//! How each of the things that are worked is made.

use super::*;
use crate::assets::uv;
use crate::zones::yous::bath::{COMES, RUNS};
use crate::zones::yous::looks::mats::PLANK;

/// Slats of green enamel, with two brass handles nobody can lift.
pub(super) fn shutter(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let door = plan::shutter();
    let (size, at) = (door.size(), door.centre());
    let mut slats = Parts::new();
    let count = 14;
    let high = size.x / count as f32;
    for k in 0..count {
        let x = door.low.x + (k as f32 + 0.5) * high;
        let slat = Vec3::new(high - 0.006, size.y - 0.03, 0.045);
        slats.add(
            &uv::rounded_box_m(slat, 0.016, 1),
            Mat4::from_translation(Vec3::new(x, at.y, at.z)),
        );
    }
    let green = m
        .white
        .with_color_hex(Side::Green.colour())
        .with_roughness(0.4)
        .with_clearcoat(0.7, 0.12);
    let node = works.mover(slats.mesh(), green, "yous-shutter");
    // Top chain-shackle bracket and two brass lift handles on the lower slat.
    let mut trim = Parts::new();
    trim.cuboid(
        Vec3::new(0.04, size.y - 0.02, 0.06),
        Vec3::new(door.high.x - 0.01, at.y, at.z),
        Quat::IDENTITY,
    );
    trim.ring(
        Vec3::new(door.high.x + 0.03, at.y, CAGE.4 - 0.06),
        Vec3::Z,
        0.045,
        0.012,
    );
    for dy in [-0.52, 0.52] {
        let hx = door.low.x + 0.14;
        let hz = door.high.z + 0.005;
        trim.bent(
            &[
                Vec3::new(hx, at.y + dy - 0.09, hz),
                Vec3::new(hx, at.y + dy - 0.08, hz + 0.055),
                Vec3::new(hx, at.y + dy + 0.08, hz + 0.055),
                Vec3::new(hx, at.y + dy + 0.09, hz),
            ],
            0.012,
            8,
        );
    }
    works.mover_on(node, trim.mesh(), m.brass, "yous-shutter-trim");
    node
}

/// The wheel on its post, and the counterweight on its chain, which goes past the eyes of whoever winds to the shutter
/// on the wall.
pub(super) fn winch(works: &mut Works<'_>, m: &Mats) -> (NodeId, NodeId, NodeId) {
    let mut wheel = Parts::new();
    wheel.ring(Vec3::ZERO, Vec3::Z, 0.42, 0.028);
    wheel.ring(Vec3::ZERO, Vec3::Z, 0.17, 0.016);
    for k in 0..3 {
        let way = Quat::from_rotation_z(k as f32 * PI / 3.0) * Vec3::X * 0.42;
        wheel.rod(-way, way, 0.017, 10);
        for end in [-1.0, 1.0] {
            wheel.egg(Vec3::splat(0.036), way * end, Quat::IDENTITY);
        }
    }
    wheel.cone(Vec3::Z * -0.10, Vec3::Z * 0.05, 0.07, 0.05, 24);
    let grip = Vec3::new(0.297, 0.297, 0.0);
    wheel.rod(grip, grip + Vec3::Z * 0.15, 0.024, 12);
    wheel.bead(0.034, grip + Vec3::Z * 0.15, Quat::IDENTITY);
    let wheel = works.mover(wheel.mesh(), m.brass, "yous-wheel");
    let mut weight = Parts::new();
    weight.turned(
        &[
            (0.0, -0.42),
            (0.10, -0.40),
            (0.15, -0.34),
            (0.15, -0.06),
            (0.10, 0.0),
            (0.03, 0.03),
            (0.0, 0.03),
        ],
        28,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    weight.ring(Vec3::Y * -0.20, Vec3::Y, 0.152, 0.012);
    let weight = works.mover(
        weight.mesh(),
        m.of(Of::Painted(Side::Pink))
            .with_roughness(0.45)
            .with_clearcoat(0.5, 0.15),
        "yous-weight",
    );
    let mut link = Parts::new();
    let l = LINK * 0.72;
    link.bent(
        &[
            Vec3::new(0.0, -l, 0.0),
            Vec3::new(0.017, -l * 0.6, 0.0),
            Vec3::new(0.017, l * 0.6, 0.0),
            Vec3::new(0.0, l, 0.0),
            Vec3::new(-0.017, l * 0.6, 0.0),
            Vec3::new(-0.017, -l * 0.6, 0.0),
            Vec3::new(0.0, -l, 0.0),
        ],
        0.0065,
        6,
    );
    let links = InstancedMesh::new(Geometry::custom(link.mesh()), m.brass, LINKS)
        .with_name("yous-chain")
        .with_pickable(false);
    let links = works.crowd(links);
    (wheel, weight, links)
}

/// Two beams with boards across, that a chain at either side lets down.
pub(super) fn bridge(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let long = MOAT - ISLAND;
    let mut boards = Parts::new();
    let count = 24;
    for k in 0..count {
        let z = (k as f32 + 0.5) * long / count as f32;
        let board = Vec3::new(BRIDGE * 2.0, 0.045, long / count as f32 - 0.012);
        let mut mesh = uv::rounded_box_m(board, 0.008, 1);
        // The paint is worn off along the middle, where one walks, and each lies within one of the five boards of the
        // picture, so that no joint of those runs across it.
        let aside = PLANK * 0.5 - BRIDGE + ((k * 7 % 5) as f32 - 2.0) * 0.035;
        let within = PLANK / 5.0 * ((k * 2 % 5) as f32 + 0.05 + 0.38 * (k / 5 % 2) as f32);
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] + aside, v.uv[1] + within];
        }
        boards.add(&mesh, Mat4::from_translation(Vec3::new(0.0, 0.097, z)));
    }
    for x in [-0.62, 0.62] {
        boards.cuboid(
            Vec3::new(0.10, 0.075, long),
            Vec3::new(x, 0.037, long * 0.5),
            Quat::IDENTITY,
        );
    }
    let bridge = works.mover(boards.mesh(), m.planks, "yous-bridge");
    let mut edge = Parts::new();
    for x in [-BRIDGE, BRIDGE] {
        edge.rod(Vec3::new(x, 0.09, 0.0), Vec3::new(x, 0.09, long), 0.022, 10);
        // Brass rope tie-down padeye at the far end of the deck.
        edge.ring(
            Vec3::new(x - x.signum() * 0.04, 0.11, long - 0.25),
            Vec3::X,
            0.036,
            0.011,
        );
    }
    works.mover_on(bridge, edge.mesh(), m.brass, "yous-bridge-edge");
    // The two posts it hangs from, with base flanges and top rope sheaves, and a sign of what it does.
    let mut posts = Parts::new();
    let at = |x: f32, y: f32, z: f32| Side::Blue.lies(x, y, z);
    for x in [-BRIDGE - 0.10, BRIDGE + 0.10] {
        posts.rod(
            at(x, 0.0, ISLAND - 0.04),
            at(x, POST, ISLAND - 0.04),
            0.045,
            12,
        );
        posts.cone(
            at(x, 0.0, ISLAND - 0.04),
            at(x, 0.07, ISLAND - 0.04),
            0.095,
            0.055,
            12,
        );
        posts.ring(at(x, POST - 0.08, ISLAND - 0.04), Side::Blue.down(), 0.055, 0.014);
        posts.ring(at(x, POST - 0.02, ISLAND - 0.04), Vec3::X, 0.068, 0.015);
        posts.bead(0.085, at(x, POST + 0.04, ISLAND - 0.04), Quat::IDENTITY);
    }
    let foot = Vec3::new(BRIDGE + 0.55, 0.0, MOAT + 0.6);
    posts.rod(at(foot.x, 0.0, foot.z), at(foot.x, 0.95, foot.z), 0.035, 10);
    posts.cone(
        at(foot.x, 0.0, foot.z),
        at(foot.x, 0.055, foot.z),
        0.075,
        0.042,
        10,
    );
    let turn = Side::Blue.turn().inverse() * Quat::from_rotation_x(-0.35);
    let middle = at(foot.x, 1.22, foot.z);
    let mut board = Parts::new();
    board.card(
        Vec3::Z * 0.014,
        Vec3::X * 0.62,
        Vec3::Y * 0.62,
        [0.0, 0.0, 1.0, 1.0],
    );
    let board = works.mover(board.mesh(), m.bridge, "yous-bridge-sign");
    put(works.scene, board, middle, turn);
    let mut back = Parts::new();
    back.cuboid(Vec3::new(0.64, 0.64, 0.02), Vec3::ZERO, Quat::IDENTITY);
    let back = works.mover(back.mesh(), m.enamel(), "yous-sign-back");
    put(works.scene, back, middle, turn);
    sign_frame(
        &mut posts,
        0.64,
        Mat4::from_rotation_translation(turn, middle),
    );
    works.mover(posts.mesh(), m.brass, "yous-bridge-posts");
    bridge
}

/// What holds a sign of `wide` metres behind, with its front along `+Z`: a rim, and two battens that are riveted to it.
fn sign_frame(parts: &mut Parts, wide: f32, place: Mat4) {
    let half = wide * 0.5;
    for end in [-1.0_f32, 1.0] {
        let long = wide + 0.024;
        let high = end * wide * 0.28;
        for (size, off) in [
            (Vec3::new(long, 0.014, 0.034), Vec3::Y * end * half),
            (Vec3::new(0.014, long, 0.034), Vec3::X * end * half),
            (
                Vec3::new(wide - 0.02, 0.04, 0.012),
                Vec3::new(0.0, high, -0.015),
            ),
        ] {
            parts.add(&uv::box_m(size), place * Mat4::from_translation(off));
        }
        for x in [-0.40, 0.40] {
            let rivet = Mat4::from_scale_rotation_translation(
                Vec3::new(0.012, 0.012, 0.007),
                Quat::IDENTITY,
                Vec3::new(x * wide, high, -0.021),
            );
            parts.add(&sphere_mesh(1.0, 4, 7), place * rivet);
        }
    }
}

/// The bowl on three chains. It has a dent as large as a ball in the middle, with the ball's stripes painted in it.
pub(super) fn bowl(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let mut bowl = Parts::new();
    bowl.turned(
        &[
            (0.0, -0.035),
            (0.20, -0.02),
            (0.36, 0.06),
            (0.46, 0.20),
            (0.485, 0.27),
            (0.50, 0.28),
            (0.485, 0.295),
            (0.455, 0.27),
            (0.40, 0.17),
            (0.30, 0.115),
            (0.205, 0.095),
        ],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..3 {
        let turn = Quat::from_rotation_y((k as f32 + 0.5) * TAU / 3.0);
        bowl.rod(turn * Vec3::new(0.49, 0.28, 0.0), Vec3::Y * 1.05, 0.009, 8);
        bowl.bead(0.022, turn * Vec3::new(0.49, 0.285, 0.0), Quat::IDENTITY);
    }
    bowl.ring(Vec3::Y * 1.08, Vec3::X, 0.04, 0.010);
    bowl.rod(Vec3::Y * 1.1, Vec3::Y * 2.6, 0.012, 8);
    let node = works.mover(bowl.mesh(), m.brass, "yous-bowl");
    for k in 0..6 {
        let hex = [0xd8_45_2c_u32, 0xf0_b2_3c, 0xf4_f0_e6][k % 3];
        let mut stripe = Parts::new();
        stripe.sheet(6, 6, |u, v| {
            let a = -(k as f32 + u) * TAU / 6.0;
            let out = 0.205 * v;
            let y = 0.095 - 0.080 * (1.0 - v * v).max(0.0).sqrt() * 0.9;
            (Vec3::new(out * a.cos(), y, out * a.sin()), [u, v])
        });
        // And up the inside to the rim, to be seen from the doorway.
        stripe.sheet(6, 6, |u, v| {
            let a = -(k as f32 + u) * TAU / 6.0;
            let inside = [(0.205, 0.095), (0.30, 0.115), (0.40, 0.17), (0.455, 0.27)];
            let far = v * 3.0;
            let at = (far as usize).min(2);
            let ((r, y), (to_r, to_y)) = (inside[at], inside[at + 1]);
            let part = far - at as f32;
            let (out, y) = (r + (to_r - r) * part - 0.003, y + (to_y - y) * part + 0.005);
            (Vec3::new(out * a.cos(), y, out * a.sin()), [u, v])
        });
        let enamel = plain(hex, 0.25, 0.0)
            .with_clearcoat(0.7, 0.08)
            .with_double_sided(true);
        works.mover_on(node, stripe.mesh(), enamel, "yous-dent");
    }
    // What it wants, on enamel, for whoever looks up from the pink floor and whoever stands before the cage.
    let mut board = Parts::new();
    let at = Side::Green.lies(4.25, 1.55, CAGE.4 + 0.05);
    let (right, up) = (Vec3::NEG_Y, Vec3::X);
    board.card(at, right * 1.15, up * 1.15, [0.0, 0.0, 1.0, 1.0]);
    works.mover(board.mesh(), m.sign, "yous-sign");
    let mut back = Parts::new();
    let behind = at - Vec3::Z * 0.014;
    back.cuboid(Vec3::new(1.17, 1.17, 0.02), behind, Quat::IDENTITY);
    let turn = Side::Green.turn().inverse();
    sign_frame(
        &mut back,
        1.17,
        Mat4::from_rotation_translation(turn, behind),
    );
    works.mover(back.mesh(), m.enamel(), "yous-sign-back");
    node
}

/// The weight beside the doorway of the cage and the board it sinks along: a mark for every turn of the wheel, and
/// a stripe over the last of it, in which the shutter comes down. Returns the weight.
pub(super) fn gauge(works: &mut Works<'_>, m: &Mats) -> NodeId {
    let turn = Side::Green.turn().inverse();
    let own = m.of(Of::Painted(Side::Pink));
    let (low, high) = plan::GAUGE;
    let long = high - low;
    let mut add = |size: Vec3, y: f32, z: f32, of: StandardMaterial| {
        let mut parts = Parts::new();
        parts.cuboid(size, Vec3::ZERO, Quat::IDENTITY);
        let node = works.mover(parts.mesh(), of, "yous-gauge");
        put(works.scene, node, plan::gauge(y) + Vec3::Z * z, turn);
    };
    add(Vec3::new(0.26, long + 0.30, 0.03), 0.5, -0.04, m.white);
    let last = COMES / RUNS / WOUND;
    add(Vec3::new(0.24, long * last, 0.006), last * 0.5, -0.023, own);
    let mut marks = Parts::new();
    for k in 0..=(WOUND as u32 * 2) {
        let whole = k % 2 == 0;
        let y = long * (k as f32 * 0.5 / WOUND - 0.5);
        let wide = if whole { 0.24 } else { 0.12 };
        marks.cuboid(
            Vec3::new(wide, if whole { 0.028 } else { 0.014 }, 0.008),
            Vec3::new(wide * 0.5 - 0.12, y, 0.0),
            Quat::IDENTITY,
        );
    }
    let node = works.mover(marks.mesh(), own, "yous-gauge");
    put(works.scene, node, plan::gauge(0.5) - Vec3::Z * 0.021, turn);
    // The weight, with a tongue across the board, on a thin rod.
    let mut weight = Parts::new();
    weight.turned(
        &[
            (0.0, -0.10),
            (0.075, -0.09),
            (0.08, 0.0),
            (0.06, 0.09),
            (0.02, 0.12),
            (0.0, 0.12),
        ],
        20,
        Vec3::Z * 0.06,
        Quat::IDENTITY,
    );
    weight.cuboid(
        Vec3::new(0.27, 0.022, 0.014),
        Vec3::Z * 0.004,
        Quat::IDENTITY,
    );
    let weight = works.mover(weight.mesh(), m.brass, "yous-weight");
    let mut rod = Parts::new();
    rod.rod(
        Vec3::new(0.0, -long * 0.5 - 0.12, 0.06),
        Vec3::new(0.0, long * 0.5 + 0.14, 0.06),
        0.010,
        8,
    );
    let rod = works.mover(rod.mesh(), m.brass, "yous-gauge-rod");
    put(works.scene, rod, plan::gauge(0.5), turn);
    weight
}

/// The iris of brass blades in the blue one's island.
pub(super) fn blades(works: &mut Works<'_>, m: &Mats) -> NodeId {
    // From its hinge on the rim over the middle and a little beyond, curved along one side.
    let mut blade = Parts::new();
    for under in [false, true] {
        blade.sheet(8, 10, |u, v| {
            let u = if under { 1.0 - u } else { u };
            let along = v * IRIS * 1.02;
            let half = 0.60 * (1.0 - v).powf(0.55) + 0.02;
            let bend = 0.30 * (v * PI).sin();
            let y = if under { -0.012 } else { 0.0 };
            (
                Vec3::new(-along, y + 0.02 * (1.0 - v), -half + 2.0 * half * u + bend),
                [along, u * half],
            )
        });
    }
    // Raised brass leading-edge spine rib and domed pivot cap for crisp aperture highlights.
    let spine: Vec<Vec3> = (0..=5)
        .map(|k| {
            let v = k as f32 / 5.0;
            let along = v * IRIS * 1.02;
            let half = 0.60 * (1.0 - v).powf(0.55) + 0.02;
            let bend = 0.30 * (v * PI).sin();
            Vec3::new(-along, 0.02 * (1.0 - v) + 0.008, half + bend)
        })
        .collect();
    blade.bent(&spine, 0.013, 6);
    blade.rod(Vec3::NEG_Y * 0.02, Vec3::Y * 0.05, 0.05, 12);
    blade.bead(0.056, Vec3::Y * 0.052, Quat::IDENTITY);
    let mesh = InstancedMesh::new(
        Geometry::custom(blade.mesh()),
        m.brass.with_double_sided(true),
        BLADES,
    )
    .with_name("yous-iris")
    .with_pickable(false);
    works.crowd(mesh)
}

/// What one of them has to stand on: a brass rim with a disc of thick glass in their colour, and two feet on it.
pub(super) fn plate(works: &mut Works<'_>, m: &Mats, side: Side) -> NodeId {
    let mut glass = Parts::new();
    glass.turned(
        &[(PLATE * 0.86, 0.018), (PLATE * 0.80, 0.034), (0.0, 0.036)],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let node = works.mover(glass.mesh(), glow(side, false, SHINES), "yous-plate");
    put(works.scene, node, plan::plate(side), side.turn().inverse());
    let mut rim = Parts::new();
    rim.turned(
        &[
            (PLATE, 0.0),
            (PLATE, 0.03),
            (PLATE * 0.94, 0.045),
            (PLATE * 0.86, 0.030),
            (PLATE * 0.86, 0.0),
        ],
        48,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..12 {
        let out = Quat::from_rotation_y(k as f32 * TAU / 12.0) * Vec3::X * PLATE * 0.94;
        rim.bead(0.016, out + Vec3::Y * 0.04, Quat::IDENTITY);
    }
    works.mover_on(node, rim.mesh(), m.brass, "yous-plate-rim");
    // Where one's feet go.
    let mut feet = Parts::new();
    let flat = sphere_mesh(1.0, 4, 12);
    let mut pad = |half: Vec3, at: Vec3| {
        feet.add(
            &flat,
            Mat4::from_scale_rotation_translation(half, Quat::IDENTITY, at),
        );
    };
    for x in [-0.12_f32, 0.12] {
        pad(Vec3::new(0.052, 0.006, 0.085), Vec3::new(x, 0.037, -0.05));
        pad(
            Vec3::new(0.040, 0.006, 0.050),
            Vec3::new(x * 0.95, 0.037, 0.075),
        );
        for toe in 0..5_i32 {
            let out = x.signum();
            let at = Vec3::new(
                x + out * (toe as f32 - 1.6) * 0.022,
                0.037,
                -0.155 + 0.012 * (toe as f32 - 1.0).powi(2) * 0.6,
            );
            pad(Vec3::new(0.012 - toe as f32 * 0.0012, 0.006, 0.014), at);
        }
    }
    works.mover_on(
        node,
        feet.mesh(),
        plain(0xf6_f2_e8, 0.5, 0.0),
        "yous-plate-feet",
    );
    node
}

/// By every cabin: a tap that says what it is good for, and a strip of their colour on the threshold. Returns what the
/// hand finds.
pub(super) fn cabins(works: &mut Works<'_>, m: &Mats, wheel: NodeId) -> [NodeId; 4] {
    let mut handles = [wheel; 4];
    // A pipe out of the wall of its post, a spout that bends down over the basin, and a cross to turn.
    let mut tap = Parts::new();
    tap.cone(Vec3::Z * -0.04, Vec3::Z * -0.08, 0.075, 0.055, 24);
    tap.bent(
        &[
            Vec3::new(0.0, 0.0, -0.05),
            Vec3::new(0.0, 0.01, -0.20),
            Vec3::new(0.0, -0.03, -0.245),
            Vec3::new(0.0, -0.12, -0.24),
        ],
        0.030,
        14,
    );
    tap.rod(
        Vec3::new(0.0, 0.0, -0.13),
        Vec3::new(0.0, 0.10, -0.13),
        0.018,
        12,
    );
    let middle = Vec3::new(0.0, 0.115, -0.13);
    for k in 0..2 {
        let way = Quat::from_rotation_y((k as f32 + 0.5) * PI * 0.5) * Vec3::X * 0.115;
        tap.rod(middle - way, middle + way, 0.015, 12);
        for end in [-1.0, 1.0] {
            tap.bead(0.026, middle + way * end, Quat::IDENTITY);
        }
    }
    let tap = tap.mesh();
    let mut tag = Parts::new();
    tag.card(
        Vec3::ZERO,
        Vec3::NEG_X * 0.36,
        Vec3::Y * 0.12,
        [0.0, 0.0, 1.0, 1.0],
    );
    let tag = tag.mesh();
    let mut board = Parts::new();
    board.cuboid(
        Vec3::new(0.375, 0.135, 0.02),
        Vec3::Z * 0.012,
        Quat::IDENTITY,
    );
    let board = board.mesh();
    for side in Side::ALL {
        let turn = side.turn().inverse();
        let node = works.mover(tap.clone(), m.brass, "yous-tap");
        let [x, y, z] = plan::tap(side);
        put(works.scene, node, side.lies(x, y, z), turn);
        handles[1 + side as usize] = node;
        for (mesh, material) in [(&tag, m.hurry), (&board, m.of(Of::Painted(side)))] {
            let node = works.mover(mesh.clone(), material, "yous-tag");
            put(works.scene, node, side.lies(x, y + 0.30, z - 0.02), turn);
        }
        let (from, to) = plan::cabin(side);
        let mut strip = Parts::new();
        strip.cuboid(
            Vec3::new(to - from, 0.012, 0.10),
            Vec3::new(plan::inside(side), 0.006, SILL + 0.06),
            Quat::IDENTITY,
        );
        let node = works.mover(strip.mesh(), m.of(Of::Painted(side)), "yous-strip");
        put(works.scene, node, side.lies(0.0, 0.0, 0.0), turn);
        // The bulb under the roof.
        let mut bulb = Parts::new();
        bulb.bead(0.075, Vec3::ZERO, Quat::IDENTITY);
        let lit = plain(0xff_e2_b4, 0.4, 0.0).with_emissive(2.2).with_rim(0.0);
        let node = works.mover(bulb.mesh(), lit, "yous-bulb");
        put(
            works.scene,
            node,
            side.lies(plan::inside(side), plan::LINTEL - 0.12, SILL + 0.9),
            turn,
        );
    }
    handles
}
