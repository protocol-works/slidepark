//! The ice cream counter that stands where the site table is today, its awning on the same two
//! posts, the lantern on the lamp's lead and, in the mixer's place, the one they made it with.

use super::*;

/// The part of `opening.jpg` with the tubs on it.
const TUBS: [f32; 4] = [0.0, 0.0, 0.5, 0.375];

/// Builds it. `toys` are the lamp and the mixer, which get the parts they have here as well.
pub(super) fn ices(past: &mut Past<'_>, props: &Props, toys: &mut [Toy]) {
    counter(past, props);
    awning(past, props);
    let lantern = lantern(past, props);
    let bowl = churn(past, props);
    for (toy, parts) in toys.iter_mut().zip([lantern, bowl]) {
        toy.parts.extend(parts);
    }
}

fn counter(past: &mut Past<'_>, props: &Props) {
    let (mut body, mut steel, mut printed, mut white, mut wafer) = (
        Batch::new(),
        Batch::new(),
        Batch::new(),
        Batch::new(),
        Batch::new(),
    );
    let at = site::TABLE.with_y(0.0);
    let top = site::TABLE.y;
    let p = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    // A cabinet with rounded ends, ribbed in front, on a dark plinth.
    body.block(
        Vec3::new(2.06, 0.66, 0.94),
        0.05,
        p(0.0, 0.42, 0.0),
        Quat::IDENTITY,
    );
    for k in 0..33 {
        let x = (k as f32 - 16.0) * 0.0595;
        for face in [-1.0_f32, 1.0] {
            white.cuboid(
                Vec3::new(0.030, 0.60, 0.022),
                p(x, 0.42, face * 0.472),
                Quat::IDENTITY,
            );
        }
    }
    steel.block(
        Vec3::new(1.96, 0.10, 0.84),
        0.01,
        p(0.0, 0.05, 0.0),
        Quat::IDENTITY,
    );
    // The top has a hole for the tubs: four slabs round it.
    let (wide, deep) = (1.12_f32, 0.72_f32);
    let (cx, cz) = (0.16_f32, 0.02_f32);
    let (l, r) = (cx - wide * 0.5, cx + wide * 0.5);
    let (n, f) = (cz - deep * 0.5, cz + deep * 0.5);
    for (x0, x1, z0, z1) in [
        (-1.1, l, -0.55, 0.55),
        (r, 1.1, -0.55, 0.55),
        (l, r, -0.55, n),
        (l, r, f, 0.55),
    ] {
        white.block(
            Vec3::new(x1 - x0, 0.034, z1 - z0),
            0.008,
            p((x0 + x1) * 0.5, top - 0.017, (z0 + z1) * 0.5),
            Quat::IDENTITY,
        );
    }
    // Eight tubs: the picture, raised where there is ice cream in it.
    let tubs = |u: f32, v: f32| {
        let (cu, cv) = ((u * 4.0).fract() - 0.5, (v * 2.0).fract() - 0.5);
        let edge = (cu.abs() * 1.0).max(cv.abs());
        let full = smooth(0.43, 0.33, edge);
        let swirl = 0.010 * (cu * 14.0 + 5.0 * (cv * 6.0).sin()).sin();
        let y = top - 0.018 - 0.030 * smooth(0.47, 0.42, edge) + full * (0.050 + swirl);
        (
            p(l + wide * u, y, n + deep * v),
            [
                TUBS[0] + (TUBS[2] - TUBS[0]) * u,
                TUBS[1] + (TUBS[3] - TUBS[1]) * v,
            ],
        )
    };
    printed.add(&towards(sheet(72, 40, tubs), Vec3::Y), Mat4::IDENTITY);
    // The price board on the front, and the stripes' worth of a frame round it.
    let board = |u: f32, v: f32| {
        (
            p(0.42 - 0.84 * u, 0.63 - 0.42 * v, -0.497),
            [0.002 + 0.496 * u, 0.377 + 0.246 * v],
        )
    };
    printed.add(&towards(sheet(1, 1, board), Vec3::NEG_Z), Mat4::IDENTITY);
    white.block(
        Vec3::new(0.87, 0.45, 0.02),
        0.006,
        p(0.0, 0.42, -0.485),
        Quat::IDENTITY,
    );

    // Wafers stacked in a rail, a jar of scoops, a box of napkins.
    for k in 0..3 {
        let foot = p(-0.70 + 0.11 * k as f32, top, -0.30);
        for j in 0..3 + k {
            let y = 0.058 + 0.030 * j as f32;
            wafer.at(
                &kit::lathe(
                    &[
                        (0.006, 0.0),
                        (0.033, 0.112),
                        (0.036, 0.114),
                        (0.036, 0.128),
                        (0.030, 0.128),
                        (0.004, 0.012),
                    ],
                    16,
                ),
                foot + Vec3::Y * y,
                Quat::IDENTITY,
            );
        }
        steel.at(
            &kit::lathe(
                &[(0.040, 0.0), (0.040, 0.10), (0.037, 0.10), (0.037, 0.0)],
                20,
            ),
            foot,
            Quat::IDENTITY,
        );
    }
    let jar = p(-0.66, top, 0.04);
    steel.at(
        &kit::lathe(
            &[
                (0.0, 0.004),
                (0.058, 0.004),
                (0.062, 0.15),
                (0.058, 0.15),
                (0.054, 0.010),
                (0.0, 0.010),
            ],
            28,
        ),
        jar,
        Quat::IDENTITY,
    );
    let mut scoops = Parts::new();
    for (x, z, lean) in [(0.016_f32, 0.0_f32, 0.22_f32), (-0.014, 0.018, -0.18)] {
        let foot = jar + Vec3::new(x, 0.02, z);
        let way = Vec3::new(lean, 1.0, lean * 0.4).normalize();
        scoops.rod(foot, foot + way * 0.24, 0.008, 10);
        scoops.egg(Vec3::splat(0.028), foot + way * 0.262, Quat::IDENTITY);
    }
    steel.parts(scoops);
    white.block(
        Vec3::new(0.15, 0.085, 0.13),
        0.010,
        p(0.92, top + 0.043, 0.16),
        Quat::from_rotation_y(-0.2),
    );

    past.coat(body, 0x8fcbc4);
    past.add(
        steel,
        props.stuff.metal(0xd3d6d6, 0.24),
        "then-counter-steel",
    );
    past.coat(white, 0xf3efe3);
    // Right under the lantern: in its own colours it would be blown out.
    let dim = props_kit::scrubbed(props.green.opening, 0.62);
    let tubs = past.add(printed, dim, "then-ices");
    kit::shadowless(past.scene, &tubs);
    past.matt(wafer, 0xd29b52);
    // A curved screen between the tubs and whoever leans over them.
    let screen = |u: f32, v: f32| {
        let a = v * FRAC_PI_2 * 0.92;
        (
            p(
                l - 0.04 + (wide + 0.08) * u,
                top + 0.34 * a.sin(),
                n - 0.10 + 0.30 * (1.0 - a.cos()),
            ),
            [u, v],
        )
    };
    let mut glass = Batch::new();
    glass.add(&sheet(1, 10, screen), Mat4::IDENTITY);
    let look = StandardMaterial::from_hex(0xd9efec)
        .with_roughness(0.04)
        .with_rim(0.0)
        .with_clearcoat(1.0, 0.03)
        .with_double_sided(true)
        .transparent(0.16);
    let nodes = past.add(glass, look, "then-screen");
    kit::shadowless(past.scene, &nodes);
}

/// Striped canvas over the two posts, with a scalloped edge all round.
fn awning(past: &mut Past<'_>, props: &Props) {
    let at = site::TABLE.with_y(0.0);
    let (half, deep) = (1.68_f32, 0.96_f32);
    let mut posts = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let foot = at + Vec3::X * (side * 1.42);
        posts.add(
            &kit::lathe(
                &[
                    (0.14, 0.0),
                    (0.14, 0.018),
                    (0.045, 0.05),
                    (0.029, 0.10),
                    (0.029, 2.66),
                    (0.0, 2.66),
                ],
                24,
            ),
            Mat4::from_translation(foot),
        );
        // The gable: a bow from edge to edge through the head of the post.
        let end = |z: f32| foot + Vec3::new(0.0, eaves(z / deep) - 0.018, z);
        let bow: Vec<Vec3> = (-4..=4).map(|k| end(k as f32 / 4.0 * deep)).collect();
        posts.bent(&bow, 0.013, 10);
    }
    for (z, r) in [(0.0_f32, 0.020_f32), (-deep, 0.013), (deep, 0.013)] {
        let y = eaves(z / deep) - 0.016;
        posts.rod(
            at + Vec3::new(-half, y, z),
            at + Vec3::new(half, y, z),
            r,
            12,
        );
    }
    past.coat(coat::of(posts), 0xf3efe3);

    let mut canvas = Batch::new();
    let top = |u: f32, v: f32| {
        let z = v * 2.0 - 1.0;
        let x = (u * 2.0 - 1.0) * half;
        // It sags a little between the posts.
        let sag = 0.022 * (1.0 - (x / 1.42).powi(2)).max(0.0) * (1.0 - z * z);
        (
            at + Vec3::new(x, eaves(z) - sag, z * deep),
            broad(u, 0.1 + 0.6 * v),
        )
    };
    canvas.add(&towards(sheet(36, 22, top), Vec3::Y), Mat4::IDENTITY);
    for face in [-1.0_f32, 1.0] {
        let edge = |u: f32, v: f32| {
            let x = (u * 2.0 - 1.0) * half;
            let cut = 0.115 + 0.075 * (u * STRIPES * PI).sin().abs();
            (
                at + Vec3::new(
                    x,
                    eaves(1.0) - cut * v,
                    face * (deep + 0.004 + 0.016 * v * (x * 9.0).sin()),
                ),
                broad(u, 0.75 + 0.2 * v),
            )
        };
        canvas.add(
            &towards(sheet(STRIPES as u32 * 8, 3, edge), Vec3::Z * face),
            Mat4::IDENTITY,
        );
    }
    past.add(
        canvas,
        props
            .signs
            .with_double_sided(true)
            .with_translucency(0.35, 0xffd9b0),
        "then-awning",
    );
}

/// Stripes along the awning.
const STRIPES: f32 = 15.0;

/// Coral and cream by turns, as wide as each other: two places in the picture of the towels.
fn broad(u: f32, v: f32) -> [f32; 2] {
    let k = u * STRIPES;
    let red = k.floor().rem_euclid(2.0) < 1.0;
    [
        if red { 0.18 } else { 0.275 } + 0.03 * (k.fract() - 0.5),
        0.66 + 0.19 * v,
    ]
}

/// Height of the awning at `z` of its half depth: a low barrel.
fn eaves(z: f32) -> f32 {
    2.36 + 0.31 * (1.0 - z * z).max(0.0).powf(0.9)
}

/// A globe of opal glass on the lead of the work lamp, so that the same push swings it.
fn lantern(past: &mut Past<'_>, props: &Props) -> Vec<NodeId> {
    let mut brass = Parts::new();
    brass.rod(Vec3::Y * -0.10, Vec3::Y * -site::LEAD, 0.005, 8);
    brass.add(
        &kit::lathe(
            &[
                (0.0, -site::LEAD - 0.052),
                (0.052, -site::LEAD - 0.052),
                (0.056, -site::LEAD - 0.036),
                (0.030, -site::LEAD + 0.004),
                (0.008, -site::LEAD + 0.020),
            ],
            28,
        ),
        Mat4::IDENTITY,
    );
    brass.ring(Vec3::Y * (-site::LEAD - 0.160), Vec3::Y, 0.121, 0.0045);
    let mut globe = Parts::new();
    globe.egg(
        Vec3::new(0.118, 0.112, 0.118),
        Vec3::Y * (-site::LEAD - 0.160),
        Quat::IDENTITY,
    );
    let looks = [
        (
            brass.mesh(),
            props.stuff.metal(0xc79a4e, 0.28),
            "then-lantern",
        ),
        (
            globe.mesh(),
            StandardMaterial::emissive_hex(0xffe4b4, 2.3),
            "then-lantern-globe",
        ),
    ];
    looks
        .into_iter()
        .map(|(mesh, look, name)| {
            let mesh = Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_cast_shadow(false);
            let node = kit::child(past.scene, props.site.lamp, mesh);
            past.show(node);
            node
        })
        .collect()
}

/// The mixer of the ice cream kitchen: a tipped bowl in a fork on an enamel foot. It turns with the
/// same push as the cement mixer.
fn churn(past: &mut Past<'_>, props: &Props) -> Vec<NodeId> {
    let yaw = Quat::from_rotation_y(mixer::YAW);
    let at = |x: f32, y: f32, z: f32| mixer::MIXER + yaw * Vec3::new(x, y, z);
    let mut white = Batch::new();
    white.block(Vec3::new(0.92, 0.09, 0.72), 0.03, at(0.0, 0.045, 0.0), yaw);
    white.block(Vec3::new(0.40, 0.52, 0.46), 0.07, at(-0.22, 0.34, 0.0), yaw);
    for side in [-1.0_f32, 1.0] {
        let mut arm = Parts::new();
        arm.bent(
            &[
                at(-0.20, 0.42, side * 0.26),
                at(-0.05, 0.60, side * 0.40),
                at(0.10, 0.80, side * 0.43),
                at(0.10, 0.94, side * 0.43),
            ],
            0.036,
            14,
        );
        arm.rod(
            at(0.10, 0.92, side * 0.39),
            at(0.10, 0.92, side * 0.47),
            0.055,
            24,
        );
        white.parts(arm);
    }
    past.coat(white, 0xf3efe3);
    let mut knobs = Parts::new();
    for (k, y) in [0.46_f32, 0.38].into_iter().enumerate() {
        let face = at(-0.428, y, 0.10 - 0.20 * k as f32);
        knobs.rod(face, face + yaw * Vec3::X * -0.022, 0.026, 18);
    }
    past.thin(coat::of(knobs), 0xc8503a);

    // The bowl, modelled along Y like the drum, with a spiral of coral on it.
    let shell = kit::lathe(
        &[
            (0.0, -0.30),
            (0.16, -0.295),
            (0.29, -0.215),
            (0.342, -0.08),
            (0.346, 0.06),
            (0.322, 0.20),
            (0.300, 0.275),
            (0.312, 0.288),
            (0.306, 0.302),
            (0.288, 0.290),
            (0.306, 0.19),
            (0.328, 0.05),
            (0.317, -0.08),
            (0.262, -0.20),
            (0.0, -0.275),
        ],
        64,
    );
    let mut spiral = Batch::new();
    for k in 0..6 {
        let band = |u: f32, v: f32| {
            let a = (k as f32 + 0.42 * u) / 6.0 * TAU + 1.1 * v;
            let y = -0.20 + 0.45 * v;
            let r = bowl_at(y) + 0.0022;
            (Vec3::new(a.cos() * r, y, a.sin() * r), [u, v])
        };
        let mut band = sheet(5, 14, band);
        for v in &mut band.vertices {
            let n = Vec3::from(v.pos).with_y(0.0).normalize_or(Vec3::X);
            v.normal = n.to_array();
        }
        kit::fix_winding(&mut band);
        spiral.add(&band, Mat4::IDENTITY);
    }
    // Strawberry: folded over itself round the beater, up one side of the bowl.
    let heap = |u: f32, v: f32| {
        let a = u * TAU;
        let r = 0.305 * v;
        let fold = 0.030 * (a * 2.0 + v * 15.0).sin() * smooth(0.0, 0.25, v)
            + 0.012 * (a * 5.0 - v * 21.0).sin();
        let y = 0.085 + 0.055 * smooth(0.55, 1.0, v) + fold + 0.03 * (a - 0.8).cos() * v;
        (
            Vec3::new(a.cos() * r, y, a.sin() * r),
            [
                0.035 + 0.055 * (0.5 + 0.5 * (a * 2.0).cos()),
                0.05 + 0.10 * (0.5 + 0.5 * (v * 9.0 + a).sin()),
            ],
        )
    };
    let mut beater = Parts::new();
    beater.rod(Vec3::Y * 0.02, Vec3::Y * 0.33, 0.014, 12);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        beater.bent(
            &[
                Vec3::Y * 0.29,
                d * 0.13 + Vec3::Y * 0.27,
                d * 0.20 + Vec3::Y * 0.17,
                d * 0.17 + Vec3::Y * 0.05,
            ],
            0.009,
            8,
        );
    }
    let tip = mixer::tipped();
    let place = Mat4::from_rotation_translation(tip, props.site.drum.at);
    let mut nodes = Vec::new();
    for (mesh, look, name) in [
        (
            shell,
            props.stuff.paint(0xf6efe2).with_double_sided(true),
            "then-bowl",
        ),
        (
            pipes::whole(spiral),
            props.stuff.paint(0xe07f7c),
            "then-bowl-stripes",
        ),
        (
            towards(sheet(72, 22, heap), Vec3::Y),
            props
                .green
                .opening
                .with_roughness(0.35)
                .with_clearcoat(0.5, 0.3),
            "then-strawberry",
        ),
        (
            beater.mesh(),
            props.stuff.metal(0xd9dcdc, 0.2),
            "then-beater",
        ),
    ] {
        let (_, rotation, position) = place.to_scale_rotation_translation();
        let node = past.scene.add(
            Mesh::new(Geometry::custom(mesh), look)
                .with_name(name)
                .with_position(position)
                .with_rotation(rotation),
        );
        past.show(node);
        past.effects.push(Effect::new(
            Trigger::Used(1),
            mixer::SPIN.0,
            EffectKind::Turn {
                node,
                base: tip,
                axis: props.site.drum.axis,
                angle: mixer::SPIN.1 * TAU,
            },
        ));
        nodes.push(node);
    }
    nodes
}

/// The radius of the bowl's outside at `y`.
fn bowl_at(y: f32) -> f32 {
    let profile = [
        (-0.295_f32, 0.16_f32),
        (-0.215, 0.29),
        (-0.08, 0.342),
        (0.06, 0.346),
        (0.20, 0.322),
        (0.275, 0.300),
    ];
    profile.windows(2).find(|w| y <= w[1].0).map_or(0.30, |w| {
        let k = ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0);
        w[0].1 + (w[1].1 - w[0].1) * k
    })
}
