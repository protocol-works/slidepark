//! What is screwed down: the footbridges, the turnstile at the slide, its step, the whale's gong,
//! and the mosaic where today there is a pool in the wall.

use super::*;
use crate::zones::whale::{hooter, passage, shell, slides};

/// Builds it.
pub(super) fn fittings(past: &mut Past<'_>, props: &Props) {
    bridges(past, props);
    gate(past, props);
    step(past, props);
    gong(past, props);
    mosaic(past, props);
    rings(past, props);
}

/// Varnished slats on white beams, where scaffold boards do today.
fn bridges(past: &mut Past<'_>, props: &Props) {
    let (mut slats, mut white) = (Batch::new(), Batch::new());
    let mut span = |middle: Vec3, along: Vec3, long: f32, wide: f32, top: f32| {
        let turn = Quat::from_rotation_arc(Vec3::X, along);
        let count = (long / 0.112) as i32;
        for k in 0..count {
            let s = (k as f32 + 0.5) / count as f32 - 0.5;
            slats.block(
                Vec3::new(wide, 0.026, long / count as f32 - 0.012),
                0.006,
                (middle + along * (s * long)).with_y(top - 0.013),
                turn * Quat::from_rotation_y(FRAC_PI_2),
            );
        }
        let side = along.cross(Vec3::Y);
        for hand in [-1.0_f32, 1.0] {
            white.block(
                Vec3::new(long + 0.02, 0.085, 0.045),
                0.010,
                (middle + side * (hand * (wide * 0.5 + 0.012))).with_y(top - 0.024),
                turn,
            );
        }
    };
    let (middle, over) = passage::crossing();
    span(middle, over, passage::LONG, passage::WIDE, passage::DECK);
    let (z0, z1) = deck::GAP;
    span(
        Vec3::new(deck::BOARDS_X, 0.0, (z0 + z1) * 0.5),
        Vec3::Z,
        z1 - z0 + 1.0,
        0.93,
        deck::TOP + 0.038,
    );
    past.add(slats, props.mats.glulam, "then-bridge");
    past.coat(white, 0xf2f0ea);
}

/// The gate as it was to be, on the same hinge: bright tube round a pane, one rider at a time.
fn gate(past: &mut Past<'_>, props: &Props) {
    let p = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    let (low, high, far) = (0.46_f32, 1.30_f32, -2.06_f32);
    let mut tube = Parts::new();
    let r = 0.16;
    let mut path = Vec::new();
    for (x, y, from) in [
        (-0.08 - r, high - r, 0.0_f32),
        (far + r, high - r, 1.0),
        (far + r, low + r, 2.0),
        (-0.08 - r, low + r, 3.0),
    ] {
        for k in 0..=5 {
            let a = (from + k as f32 / 5.0) * FRAC_PI_2;
            path.push(p(x + a.cos() * r, y + a.sin() * r));
        }
    }
    path.push(path[0]);
    tube.add(&kit::wire(&path, 0.024, 14), Mat4::IDENTITY);
    for x in [far * 0.36, far * 0.68] {
        tube.rod(p(x, low), p(x, high), 0.014, 12);
    }
    for y in [low + 0.22, high - 0.22] {
        tube.rod(p(-0.09, y), p(0.0, y), 0.020, 12);
    }
    let mut pane = Parts::new();
    pane.block(
        Vec3::new(-far - 0.16, high - low - 0.07, 0.008),
        0.003,
        p((far - 0.08) * 0.5, (low + high) * 0.5),
        Quat::IDENTITY,
    );
    let mut sign = Batch::new();
    let middle = p((far - 0.08) * 0.5, 0.96);
    for face in [-1.0_f32, 1.0] {
        let words = |u: f32, v: f32| {
            (
                middle + Vec3::new(face * (u - 0.5) * 1.28, (0.5 - v) * 0.16, face * 0.0105),
                [0.004 + 0.492 * u, 0.691 + 0.056 * v],
            )
        };
        sign.add(&towards(sheet(1, 1, words), Vec3::Z * face), Mat4::IDENTITY);
    }
    let chrome = props.stuff.metal(0xd6dadb, 0.18);
    let clear = StandardMaterial::from_hex(0x8fd6d6)
        .with_roughness(0.08)
        .with_rim(0.0)
        .with_clearcoat(1.0, 0.05)
        .transparent(0.42);
    for (mesh, look, name, shadow) in [
        (tube.mesh(), chrome, "then-gate", true),
        (pane.mesh(), clear, "then-gate-pane", false),
        (
            pipes::whole(sign),
            props.green.opening,
            "then-gate-sign",
            false,
        ),
    ] {
        let mesh = Mesh::new(Geometry::custom(mesh), look)
            .with_name(name)
            .with_cast_shadow(shadow);
        let node = kit::child(past.scene, props.gate, mesh);
        past.show(node);
    }
}

/// Tiled steps: one up to the slide, four down into the river.
fn step(past: &mut Past<'_>, props: &Props) {
    let at = slides::step();
    let (mut tile, mut nose) = (Batch::new(), Batch::new());
    tile.cuboid(
        Vec3::new(1.34, 0.185, 0.58),
        at.with_y(0.0925),
        Quat::IDENTITY,
    );
    for z in [-0.262_f32, 0.262] {
        nose.block(
            Vec3::new(1.36, 0.030, 0.075),
            0.012,
            at.with_y(0.186) + Vec3::Z * z,
            Quat::IDENTITY,
        );
    }
    for (top, yaw, high) in shell::treads() {
        let turn = Quat::from_rotation_y(yaw);
        tile.cuboid(
            Vec3::new(1.49, high - 0.004, 0.30),
            top - Vec3::Y * (high * 0.5 + 0.002),
            turn,
        );
        // Their edge stands towards the middle of the bed.
        let out = (shell::bank(top.x, 0.0).0 - top).with_y(0.0).normalize();
        nose.block(
            Vec3::new(1.5, 0.020, 0.05),
            0.008,
            top - Vec3::Y * 0.009 + out * 0.130,
            turn,
        );
    }
    past.add(
        tile,
        props
            .green
            .tile
            .with_color_hex(0x9fd6dd)
            .with_uv_scale(1.2, 1.2),
        "then-step",
    );
    past.thin(nose, 0xf3efe3);
}

/// Round the plate one throws at: what it is for.
fn gong(past: &mut Past<'_>, props: &Props) {
    const R: f32 = 0.96;
    let at = hooter::HOOTER.with_z(-WALL_Z + 0.30);
    let mut back = Parts::new();
    back.add(
        &kit::lathe(
            &[
                (0.0, -0.030),
                (R, -0.030),
                (R + 0.012, -0.018),
                (R + 0.012, -0.004),
                (R, 0.002),
                (R - 0.02, 0.0),
            ],
            72,
        ),
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), at),
    );
    // The arm it is sprung from, and two brackets to the wall.
    back.rod(at, at + Vec3::Z * 0.10, 0.045, 20);
    for x in [-0.45_f32, 0.45] {
        back.rod(
            at + Vec3::new(x, 0.0, -0.03),
            Vec3::new(at.x + x, at.y, -WALL_Z),
            0.02,
            12,
        );
    }
    past.coat(coat::of(back), 0xf3efe3);
    let face = |u: f32, v: f32| {
        let (a, r) = (u * TAU, v * (R - 0.012));
        let d = Vec2::new(a.cos(), a.sin());
        (
            at + Vec3::new(d.x * r, d.y * r, 0.004),
            [0.75 + 0.2445 * d.x * v, 0.75 - 0.2445 * d.y * v],
        )
    };
    let face = towards(sheet(72, 2, face), Vec3::Z);
    past.mesh(
        face,
        props.green.opening.with_clearcoat(0.6, 0.15),
        "then-gong-face",
    );
    for (name, colour) in [
        ("hooter-plate", 0xd9a441_u32),
        ("hooter-ring", 0xf3efe3),
        ("hooter-boss", 0xd9a441),
    ] {
        past.paint(name, |m| {
            m.with_color_hex(colour)
                .with_metallic(if colour == 0xf3efe3 { 0.0 } else { 0.8 })
                .with_roughness(0.3)
        });
    }
}

/// A picture of a pool, in small glass tiles, framed in steel. Nobody has moved in yet.
fn mosaic(past: &mut Past<'_>, props: &Props) {
    let (y0, y1) = (3.46_f32, 6.30_f32);
    let (z0, z1) = (4.30_f32, 7.62_f32);
    let x = WALL_X - 0.05;
    let face = |u: f32, v: f32| {
        (
            Vec3::new(x, y1 + (y0 - y1) * v, z0 + (z1 - z0) * u),
            [0.502 + 0.494 * u, 0.002 + 0.494 * v],
        )
    };
    past.mesh(
        towards(sheet(1, 1, face), Vec3::NEG_X),
        props
            .green
            .opening
            .with_roughness(0.22)
            .with_clearcoat(0.7, 0.12),
        "then-mosaic",
    );
    let mut frame = Batch::new();
    let middle = Vec3::new(x, (y0 + y1) * 0.5, (z0 + z1) * 0.5);
    for side in [-1.0_f32, 1.0] {
        frame.block(
            Vec3::new(0.05, 0.05, z1 - z0 + 0.10),
            0.01,
            middle + Vec3::Y * (side * ((y1 - y0) * 0.5 + 0.02)),
            Quat::IDENTITY,
        );
        frame.block(
            Vec3::new(0.05, y1 - y0 + 0.02, 0.05),
            0.01,
            middle + Vec3::Z * (side * ((z1 - z0) * 0.5 + 0.02)),
            Quat::IDENTITY,
        );
    }
    past.thin(frame, 0xf3efe3);
    // The light over it, on two arms.
    let mut lamp = Parts::new();
    let bar = Vec3::new(x - 0.34, y1 + 0.16, middle.z);
    lamp.rod(bar - Vec3::Z * 0.85, bar + Vec3::Z * 0.85, 0.032, 18);
    for z in [-0.6_f32, 0.6] {
        lamp.bent(
            &[
                Vec3::new(WALL_X - 0.02, y1 + 0.10, middle.z + z),
                Vec3::new(WALL_X - 0.12, y1 + 0.30, middle.z + z),
                bar + Vec3::Z * z,
            ],
            0.010,
            10,
        );
    }
    past.mesh(
        lamp.mesh(),
        props.stuff.metal(0xc79a4e, 0.28),
        "then-mosaic-lamp",
    );
}

/// Rubber rings and balls to float down the river with: a few on the water, the rest on a rack by
/// the way out.
fn rings(past: &mut Past<'_>, props: &Props) {
    let mut adrift = Vec::new();
    for (k, colour) in [0xc9402f_u32, 0xdba42a, 0x2c6f9e, 0x3e8f63]
        .into_iter()
        .enumerate()
    {
        let home = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        let mut ring = things::swim_ring(past.scene, &props.stuff, colour, home);
        if k == 1 {
            for node in ring.parts.drain(..) {
                past.scene.remove_node(node);
            }
            ring = things::beach_ball(past.scene, &props.stuff, [0xc9402f, 0x2c6f9e], home);
        }
        for (j, node) in ring.parts.iter().enumerate() {
            past.show(*node);
            if j > 0 {
                things::unshadowed(past.scene, *node);
            }
        }
        adrift.push(Float {
            nodes: ring.parts,
            start: k as f32 * 6.6 + 2.0,
            lane: [0.55, -0.40, 0.10, -0.62][k],
            rides: if k == 1 { 0.11 } else { 0.02 },
        });
    }
    *props.afloat.borrow_mut() = adrift;
}
