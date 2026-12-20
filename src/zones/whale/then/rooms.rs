//! The room itself as it was to be: painted walls, tiled floor, the river full, the run of pipes
//! made up, the sign, flags and lamps.

use super::*;

/// Builds it.
pub(super) fn rooms(past: &mut Past<'_>, props: &Props) {
    surfaces(past, props);
    whale::whale(past, props);
    river_full(past);
    run(past, props);
    signs(past, props);
    lights(past, props);
}

/// Everything in the room that was raw and is painted or tiled.
fn surfaces(past: &mut Past<'_>, props: &Props) {
    let fresh = |hex: u32, rough: f32| {
        move |mut m: StandardMaterial| {
            m.albedo_map = None;
            m.roughness_map = None;
            m.with_color_hex(hex)
                .with_roughness(rough)
                .with_normal_scale(m.normal_scale * 0.55)
        }
    };
    let tile = props.green.tile;
    past.paint("wall-block", fresh(0xe9e6da, 0.62));
    past.paint("frame", fresh(0xf1efe8, 0.5));
    past.paint("tube-panel", fresh(0xf1efe8, 0.5));
    past.paint("floor", move |_| {
        tile.with_color_hex(0xf6ead2)
            .with_uv_scale(0.62, 0.62)
            // Just hosed down: a film of water lies on it and the hall stands in that.
            .with_normal_scale(tile.normal_scale * 0.28)
            .with_wetness(0.86)
    });
    past.paint("channel-kerb", move |_| {
        tile.with_color_hex(0x8fd0dc).with_uv_scale(1.2, 1.2)
    });
    past.paint("channel-bed", move |_| {
        tile.with_color_hex(0x9adbe6).with_uv_scale(1.0, 1.0)
    });
    past.paint("deck", fresh(0xece7da, 0.55));
    past.paint("deck-columns", fresh(0x4f9fb0, 0.4));
    past.paint("stairs", fresh(0xdcd8cc, 0.6));
    past.paint("rails", |m| {
        m.with_color_hex(0xf2f2ee)
            .with_metallic(0.0)
            .with_roughness(0.3)
    });
    for name in ["slide-shell", "slide-bore"] {
        past.paint(name, |mut m| {
            m.albedo_map = None;
            m.roughness_map = None;
            m.with_color_hex(0xe8bd2c)
                .with_roughness(0.22)
                .with_clearcoat(0.8, 0.08)
        });
    }
    past.paint("pipe-run", |mut m| {
        m.albedo_map = None;
        m.roughness_map = None;
        m.with_color_hex(0xeeece4).with_roughness(0.35)
    });
    let mut panes = Batch::new();
    for (at, size) in roof::skylights() {
        let point = |u: f32, v: f32| {
            let p = at + Vec3::new((u - 0.5) * size.x, 0.02, (v - 0.5) * size.y);
            (p, [p.x * 0.030 + 0.5, p.z * 0.030 + 0.5])
        };
        panes.add(&towards(sheet(1, 1, point), Vec3::NEG_Y), Mat4::IDENTITY);
    }
    past.add(panes, props.green.sky, "then-sky");
    past.mesh(rock::finished(), props.mats.rock, "then-rock");
}

/// The river full, with a rail along it and the water falling out of the grotto.
fn river_full(past: &mut Past<'_>) {
    let wave = past
        .scene
        .add_texture(Texture2D::normal_wave(256, 4.0, 0.55));
    let water = StandardMaterial::from_hex(0x3fb3c4)
        .with_roughness(0.05)
        .with_rim(0.0)
        .with_normal_map(wave)
        .with_normal_scale(0.8)
        .with_uv_scale(0.55, 0.55)
        .transparent(0.46);
    let top = |u: f32, v: f32| {
        let x = -WALL_X + 2.0 * WALL_X * u;
        let (p, along, _) = bank(x, (v * 2.0 - 1.0) * (HALF - 0.002));
        (p.with_y(-0.05), [x / along.x, v * 2.0 * HALF])
    };
    if let Some(node) = past.mesh(towards(sheet(140, 4, top), Vec3::Y), water, "then-river") {
        past.effects.push(Effect::new(
            Trigger::Then,
            0.0,
            EffectKind::Scroll {
                node,
                rate: [-0.10, 0.012],
            },
        ));
    }
    let fall = StandardMaterial::from_hex(0xdff4f4)
        .with_roughness(0.2)
        .with_rim(0.0)
        .with_normal_map(wave)
        .with_uv_scale(1.0, 0.8)
        .with_double_sided(true)
        .transparent(0.42);
    if let Some(node) = past.mesh(rock::fall(), fall, "then-fall") {
        kit::shadowless(past.scene, &[node]);
        past.effects.push(Effect::new(
            Trigger::Then,
            0.0,
            EffectKind::Scroll {
                node,
                rate: [0.0, -1.3],
            },
        ));
    }

    // A bright rail where the bars stand today, with the same gaps in it.
    let mut rail = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let mut run: Vec<Vec3> = Vec::new();
        let mut x = -12.6_f32;
        while x < 13.4 {
            let open = shell::passage(x);
            if !open {
                let (p, _, _) = bank(x, side * (HALF + 0.167));
                run.push(p);
            }
            if (open || x + 0.4 >= 13.4) && run.len() > 1 {
                for high in [0.50_f32, 0.98] {
                    let line: Vec<Vec3> = run.iter().map(|p| p.with_y(RIM + high)).collect();
                    rail.add(
                        &kit::wire(&line, if high > 0.9 { 0.021 } else { 0.012 }, 8),
                        Mat4::IDENTITY,
                    );
                }
                for p in run.iter().step_by(4).chain(run.last()) {
                    rail.rod(p.with_y(RIM), p.with_y(RIM + 0.98), 0.017, 8);
                    rail.cone(p.with_y(RIM), p.with_y(RIM + 0.02), 0.05, 0.03, 14);
                }
            }
            if open {
                run.clear();
            }
            x += 0.4;
        }
    }
    past.coat(coat::of(rail), 0xf2f0ea);
}

/// The run made up, painted and named.
fn run(past: &mut Past<'_>, props: &Props) {
    let mut faces = Batch::new();
    for (k, x) in GAPS.into_iter().enumerate() {
        let [shell, _] = pipes::length(0.004);
        let mut whole = Batch::new();
        whole.at(&shell, pipes::on(x), Quat::IDENTITY);
        past.coat(whole, COLOURS[LENGTHS[k]]);
        let (back, face) = plate(k, x);
        past.thin(coat::of(back), 0xe9e5d8);
        faces.add(&face, Mat4::IDENTITY);
    }
    let faces = past.add(faces, props.plates, "then-plate-face");
    kit::shadowless(past.scene, &faces);
}

/// The name of the place, the rules of the river, and flags.
fn signs(past: &mut Past<'_>, props: &Props) {
    let mut faces = Batch::new();
    let mut backs = Batch::new();
    let mut board = |at: Vec3, size: Vec2, turn: Quat, uv: [f32; 4]| {
        backs.block(Vec3::new(size.x, size.y, 0.03), 0.008, at, turn);
        let face = |u: f32, v: f32| {
            let p = at
                + turn
                    * Vec3::new(
                        (u - 0.5) * (size.x - 0.02),
                        (0.5 - v) * (size.y - 0.02),
                        0.0158,
                    );
            (
                p,
                [uv[0] + (uv[2] - uv[0]) * u, uv[1] + (uv[3] - uv[1]) * v],
            )
        };
        faces.add(&towards(sheet(1, 1, face), turn * Vec3::Z), Mat4::IDENTITY);
    };
    board(
        Vec3::new(3.4, 5.50, -WALL_Z + 0.05),
        Vec2::new(4.2, 1.575),
        Quat::IDENTITY,
        [0.002, 0.002, 0.998, 0.373],
    );
    let (p, _, across) = bank(-1.9, HALF + 0.17);
    let turn = Quat::from_rotation_arc(Vec3::Z, across);
    board(
        p + Vec3::Y * 1.12 + across * 0.04,
        Vec2::new(0.84, 0.42),
        turn,
        [0.502, 0.377, 0.998, 0.623],
    );
    past.add(faces, props.signs, "then-signs");
    past.coat(backs, 0xe9e5d8);
    // All of them clear of the whale: along the near wall, across under the roof, along the far wall.
    let strings = [
        (Vec3::new(2.0, 4.2, 11.75), Vec3::new(14.7, 4.4, 11.75), 0.5),
        (Vec3::new(4.0, 8.3, -11.5), Vec3::new(14.6, 8.9, 11.4), 0.5),
        (
            Vec3::new(-9.8, 7.1, -11.75),
            Vec3::new(14.7, 7.3, -11.75),
            0.5,
        ),
    ];
    for node in things::buntings(past.scene, &props.stuff, &strings) {
        past.show(node);
    }
}

/// Globe lamps where the work lamps stand, and the light of a finished room.
fn lights(past: &mut Past<'_>, props: &Props) {
    let mut posts = Parts::new();
    let mut globes = Batch::new();
    for foot in [Vec3::new(12.3, 0.0, 8.7), Vec3::new(-1.6, 0.0, -8.2)] {
        posts.add(
            &kit::lathe(
                &[
                    (0.20, 0.0),
                    (0.20, 0.02),
                    (0.06, 0.06),
                    (0.030, 0.30),
                    (0.026, 2.06),
                    (0.07, 2.10),
                    (0.07, 2.13),
                    (0.0, 2.13),
                ],
                28,
            ),
            Mat4::from_translation(foot),
        );
        let mut globe = Parts::new();
        globe.egg(Vec3::splat(0.17), foot + Vec3::Y * 2.28, Quat::IDENTITY);
        globes.parts(globe);
        let index = past.scene.add_point_light(PointLight::new(
            foot + Vec3::new(0.0, 2.3, 0.0),
            0xffe0b0,
            0.0,
            14.0,
        ));
        past.effects.push(Effect::new(
            Trigger::Then,
            0.0,
            EffectKind::PointLight {
                index,
                from: 0.0,
                to: 5.0,
            },
        ));
    }
    // A small one where the fitter's lamp hangs over the valve.
    let wall = Vec3::new(12.35, 2.15, -WALL_Z);
    posts.add(
        &kit::lathe(
            &[
                (0.11, 0.0),
                (0.11, 0.018),
                (0.08, 0.034),
                (0.07, 0.05),
                (0.0, 0.05),
            ],
            28,
        ),
        Mat4::from_rotation_translation(Quat::from_rotation_x(FRAC_PI_2), wall),
    );
    let mut globe = Parts::new();
    globe.egg(
        Vec3::new(0.095, 0.095, 0.085),
        wall + Vec3::Z * 0.10,
        Quat::IDENTITY,
    );
    globes.parts(globe);
    past.coat(coat::of(posts), 0xf0eee6);
    past.add(
        globes,
        StandardMaterial::emissive_hex(0xffe6bf, 2.6),
        "then-globes",
    );
    // Daylight off white walls.
    for at in [Vec3::new(-6.0, 6.6, 0.0), Vec3::new(6.5, 6.8, 0.0)] {
        let index = past
            .scene
            .add_point_light(PointLight::new(at, 0xeaf4ff, 0.0, 22.0));
        past.effects.push(Effect::new(
            Trigger::Then,
            0.0,
            EffectKind::PointLight {
                index,
                from: 0.0,
                to: 14.0,
            },
        ));
    }
    for index in props.floods.iter().copied() {
        past.effects.push(Effect::new(
            Trigger::Then,
            0.0,
            EffectKind::SpotScale {
                index,
                from: 1.0,
                to: 0.0,
            },
        ));
    }
}
