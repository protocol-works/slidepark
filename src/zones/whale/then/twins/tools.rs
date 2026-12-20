//! What the tools were: toys, a hairbrush, and the board that tells the depth of the river.

use super::*;

/// An inflatable hammer off a fairground stall.
pub(super) fn squeaker(stuff: &Stuff) -> Vec<Part> {
    let (mut red, mut blue) = (Parts::new(), Parts::new());
    blue.rod(Vec3::Y * -0.165, Vec3::Y * 0.10, 0.0115, 16);
    blue.egg(Vec3::splat(0.017), Vec3::Y * -0.160, Quat::IDENTITY);
    let along = Quat::from_rotation_z(-FRAC_PI_2);
    let at = Mat4::from_rotation_translation(along, Vec3::Y * 0.118);
    // Bellows in the middle, two fat ends.
    let mut bellows = vec![(0.030, -0.034)];
    for k in 0..5 {
        let y = -0.034 + 0.068 * (k as f32 + 0.5) / 5.0;
        bellows.extend([(0.041, y), (0.030, y + 0.0068)]);
    }
    red.add(&kit::lathe(&bellows, 28), at);
    for side in [-1.0_f32, 1.0] {
        let (a, b, c) = (0.034 * side, 0.050 * side, 0.092 * side);
        let mut profile = [
            (0.0, a),
            (0.038, a),
            (0.046, b),
            (0.046, c * 0.90),
            (0.038, c),
            (0.0, c),
        ];
        if side < 0.0 {
            profile.reverse();
        }
        blue.add(&kit::lathe(&profile, 32), at);
    }
    vec![
        (red.mesh(), stuff.plastic(0xe0b53a), "then-squeaker"),
        (blue.mesh(), stuff.plastic(0xd2503a), "then-squeaker-ends"),
    ]
}

/// A spade for the sandpit.
pub(super) fn spade(stuff: &Stuff) -> Vec<Part> {
    let mut body = Parts::new();
    let blade = |u: f32, v: f32| {
        let x = u * 2.0 - 1.0;
        let wide = 0.054 * (1.0 - 0.55 * smooth(0.72, 1.0, v).powi(2));
        let y = -0.012 - 0.160 * v + 0.016 * x * x * smooth(0.6, 1.0, v);
        (
            Vec3::new(x * wide, y, 0.020 * x * x - 0.010 * (v * PI).sin()),
            [u, v],
        )
    };
    body.add(&sheet(10, 12, blade), Mat4::IDENTITY);
    for side in [-1.0_f32, 1.0] {
        let rim: Vec<Vec3> = (0..=10)
            .map(|k| blade(0.5 + 0.5 * side, k as f32 / 10.0).0)
            .collect();
        body.add(&kit::wire(&rim, 0.0035, 6), Mat4::IDENTITY);
    }
    body.cone(
        Vec3::new(0.0, -0.050, -0.006),
        Vec3::new(0.0, 0.008, -0.002),
        0.006,
        0.0125,
        14,
    );
    body.rod(
        Vec3::new(0.0, 0.004, -0.002),
        Vec3::new(0.0, 0.120, 0.0),
        0.0125,
        16,
    );
    // A handle like a stirrup.
    body.bent(
        &[
            Vec3::new(0.0, 0.112, 0.0),
            Vec3::new(-0.036, 0.132, 0.0),
            Vec3::new(-0.040, 0.168, 0.0),
            Vec3::new(0.0, 0.178, 0.0),
            Vec3::new(0.040, 0.168, 0.0),
            Vec3::new(0.036, 0.132, 0.0),
            Vec3::new(0.0, 0.112, 0.0),
        ],
        0.0085,
        12,
    );
    vec![(
        body.mesh(),
        stuff.plastic(0x2f7fa6).with_double_sided(true),
        "then-spade",
    )]
}

/// A glider of balsa wood: it hangs in the air as if it had just been let go.
pub(super) fn glider(props: &Props) -> Vec<Part> {
    let wood = props.stuff.timber(0xe9d2a0).with_double_sided(true);
    let (mut balsa, mut red) = (Parts::new(), Parts::new());
    let slab = |part: &mut Parts, outline: &[(f32, f32)], thick: f32, at: Mat4| {
        part.add(&kit::extrude(outline, thick, true), at);
    };
    // Its nose points along +X like the sole of the plane.
    slab(
        &mut balsa,
        &[
            (0.130, 0.004),
            (0.118, 0.018),
            (0.050, 0.024),
            (-0.130, 0.008),
            (-0.130, -0.002),
            (0.040, -0.016),
            (0.118, -0.012),
        ],
        0.007,
        Mat4::IDENTITY,
    );
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    for side in [-1.0_f32, 1.0] {
        // Wings with a little dihedral, tips rounded off.
        let wing = [
            (0.062, 0.0),
            (0.052, 0.130),
            (0.034, 0.160),
            (0.008, 0.164),
            (-0.008, 0.130),
            (-0.014, 0.0),
        ];
        let wing: Vec<(f32, f32)> = wing.iter().map(|(x, y)| (*x, y * side)).collect();
        let lift = Quat::from_rotation_x(-0.13 * side);
        slab(
            &mut balsa,
            &wing,
            0.004,
            Mat4::from_rotation_translation(lift * flat, Vec3::Y * 0.017),
        );
        let tail = [
            (-0.088, 0.0),
            (-0.098, 0.052),
            (-0.124, 0.056),
            (-0.130, 0.0),
        ];
        let tail: Vec<(f32, f32)> = tail.iter().map(|(x, y)| (*x, y * side)).collect();
        slab(
            &mut balsa,
            &tail,
            0.003,
            Mat4::from_rotation_translation(flat, Vec3::Y * 0.007),
        );
        red.add(
            &kit::extrude(
                &[
                    (0.046, 0.118 * side),
                    (0.041, 0.136 * side),
                    (-0.008, 0.136 * side),
                    (-0.011, 0.118 * side),
                ],
                0.0052,
                true,
            ),
            Mat4::from_rotation_translation(lift * flat, Vec3::Y * 0.017),
        );
    }
    slab(
        &mut red,
        &[
            (-0.092, 0.008),
            (-0.116, 0.054),
            (-0.134, 0.054),
            (-0.130, 0.006),
        ],
        0.004,
        Mat4::IDENTITY,
    );
    red.block(
        Vec3::new(0.030, 0.026, 0.012),
        0.004,
        Vec3::new(0.122, 0.002, 0.0),
        Quat::IDENTITY,
    );
    vec![
        (balsa.mesh(), wood, "then-glider"),
        (
            red.mesh(),
            props.stuff.paint(0xc8503a).with_double_sided(true),
            "then-glider-red",
        ),
    ]
}

/// A hairbrush.
pub(super) fn hairbrush(stuff: &Stuff) -> Vec<Part> {
    let mut body = Parts::new();
    let shape = |u: f32, v: f32| {
        // Up the back: a round head below, a waisted handle above.
        let (s, c) = (u * TAU).sin_cos();
        let y = -0.115 + 0.245 * v;
        let head = smooth(0.0, 0.10, v).sqrt() * smooth(0.56, 0.40, v);
        let wide = 0.034 * head
            + (0.0095 + 0.004 * smooth(0.6, 0.9, v))
                * smooth(0.36, 0.48, v)
                * smooth(1.0, 0.95, v).sqrt();
        let deep = 0.010 * smooth(0.0, 0.06, v) * smooth(1.0, 0.96, v).sqrt();
        (Vec3::new(c * wide, y, s * deep), [u * 0.2, v * 0.3])
    };
    body.add(&sheet(28, 34, shape), Mat4::IDENTITY);
    let mut pins = Parts::new();
    pins.egg(
        Vec3::new(0.026, 0.043, 0.008),
        Vec3::new(0.0, -0.055, 0.0075),
        Quat::IDENTITY,
    );
    for row in 0..7 {
        for k in 0..5 {
            let (x, y) = (
                (k as f32 - 2.0) * 0.0098,
                -0.055 + (row as f32 - 3.0) * 0.0118,
            );
            if (x / 0.026).powi(2) + ((y + 0.055) / 0.043).powi(2) < 0.95 {
                pins.rod(
                    Vec3::new(x, y, 0.010),
                    Vec3::new(x * 1.1, y, 0.028),
                    0.0011,
                    5,
                );
            }
        }
    }
    vec![
        (body.mesh(), stuff.plastic(0xe58b8d), "then-hairbrush"),
        (pins.mesh(), stuff.matt(0xefe9da), "then-hairbrush-pins"),
    ]
}

/// The board that tells the depth of the river, in decimetres.
pub(super) fn gauge(stuff: &Stuff, opening: StandardMaterial) -> Vec<Part> {
    let mut back = Parts::new();
    back.block(
        Vec3::new(0.604, 0.074, 0.014),
        0.005,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for x in [-0.287_f32, 0.287] {
        back.rod(
            Vec3::new(x, 0.0, -0.009),
            Vec3::new(x, 0.0, 0.0105),
            0.006,
            12,
        );
    }
    let mut faces = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let face = |u: f32, v: f32| {
            (
                Vec3::new(side * (u - 0.5) * 0.552, (0.5 - v) * 0.066, side * 0.0074),
                inside(LEVEL, u, v),
            )
        };
        faces.add(&towards(sheet(1, 1, face), Vec3::Z * side), Mat4::IDENTITY);
    }
    vec![
        (back.mesh(), stuff.paint(0xf3efe3), "then-gauge"),
        (pipes::whole(faces), opening, "then-gauge-face"),
    ]
}
