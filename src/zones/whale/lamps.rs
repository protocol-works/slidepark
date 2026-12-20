//! The light: cold from the sea above the panes, warm from the builders' lamps that nobody has
//! switched off.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::kit::{self, Batch};
use super::{BACK_X, SEA, Set, WALL_Z, water};
use crate::assets::uv;
use crate::interact::kit::{Parts, find};
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::sea;
use crate::zone::{BuildResult, Collider};

/// The colour of a halogen tube.
pub const HALOGEN: u32 = 0xffb268;

/// The flood that lights the pipe run, well back from where one walks along it.
pub const BY_THE_RUN: Vec3 = Vec3::new(-1.0, 2.18, -6.9);
pub const BY_THE_RUN_POWER: f32 = 34.0;

/// The lamp over the slide, and how bright it is before there is water and after.
pub const WAY: Vec3 = Vec3::new(BACK_X, 3.02, -WALL_Z + 0.02);
pub const WAY_POWER: (f32, f32) = (1.6, 9.0);

/// Builds the lamps and the sun. Returns the light over the slide among the point lights.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<usize> {
    // The sun through the water, through the panes: narrow and far off, so its rays are nearly
    // level with each other.
    let sun = SEA.sun.normalize_or(Vec3::Y);
    let target = Vec3::new(-0.9, 4.0, 0.0);
    const FAR: f32 = 34.0;
    set.scene.add_spot_light(
        SpotLight::look_at(
            target + sun * FAR,
            target,
            0xd6f4ee,
            6.4 * FAR * FAR,
            80.0,
            0.42,
        )
        .with_angles(0.40, 0.42)
        .with_cast_shadow(true)
        .with_shadow_bias(0.000_008),
    );
    dance(set);
    flood(
        set,
        Vec3::new(12.3, 0.0, 8.7),
        Vec3::new(-1.0, 5.2, -4.0),
        Some(300.0),
        true,
    );
    flood(
        set,
        BY_THE_RUN.with_y(0.0),
        Vec3::new(-0.8, 1.0, -12.0),
        Some(BY_THE_RUN_POWER),
        false,
    );
    hand_lamp(set, Vec3::new(12.35, 2.15, -WALL_Z + 0.075));
    Ok(way_lamp(set))
}

/// An oval lamp in a cast guard on the wall over the slide. It burns low until there is water.
fn way_lamp(set: &mut Set<'_, '_>) -> usize {
    let on = |x: f32, y: f32, z: f32| WAY + Vec3::new(x, y, z);
    let facing = Quat::from_rotation_x(FRAC_PI_2);
    let wide = Vec3::new(1.55, 1.0, 1.0);
    let oval = |profile: &[(f32, f32)]| {
        let mesh = kit::lathe(profile, 28);
        (
            mesh,
            Mat4::from_scale_rotation_translation(wide, facing, WAY),
        )
    };
    let mut cast = Batch::new();
    let (foot, at) = oval(&[
        (0.0, 0.0),
        (0.112, 0.0),
        (0.112, 0.030),
        (0.104, 0.042),
        (0.092, 0.044),
        (0.088, 0.036),
    ]);
    cast.add(&foot, at);
    // The guard: a bar along it and three across, bowed over the glass.
    let mut bars = Parts::new();
    let bow = |from: Vec3, to: Vec3| {
        let high = Vec3::Z * 0.078;
        [
            from,
            from.lerp(to, 0.12) + high,
            from.lerp(to, 0.5) + high * 1.12,
            from.lerp(to, 0.88) + high,
            to,
        ]
    };
    bars.bent(
        &bow(on(-0.152, 0.0, 0.036), on(0.152, 0.0, 0.036)),
        0.0055,
        6,
    );
    for (x, y) in [(-0.075_f32, 0.086_f32), (0.0, 0.098), (0.075, 0.086)] {
        bars.bent(&bow(on(x, -y, 0.036), on(x, y, 0.036)), 0.0055, 6);
    }
    // Its pipe comes down the wall.
    bars.rod(on(0.0, 0.09, 0.016), on(0.0, 4.4, 0.016), 0.011, 10);
    cast.parts(bars);
    set.trim(cast, set.stuff.paint(0x7f858a), "way-lamp");
    let (glass, at) = oval(&[(0.088, 0.034), (0.080, 0.058), (0.055, 0.076), (0.0, 0.084)]);
    let mut bright = Batch::new();
    bright.add(&glass, at);
    set.single(
        bright,
        StandardMaterial::emissive_hex(HALOGEN, WAY_GLOWS.0),
        "way-glass",
        false,
    );
    set.scene.add_point_light(PointLight::new(
        on(0.0, -0.10, 0.62),
        HALOGEN,
        WAY_POWER.0,
        6.5,
    ));
    set.scene.point_lights().len() - 1
}

/// How bright its glass looks, before and after.
const WAY_GLOWS: (f32, f32) = (0.9, 2.6);

/// Turns it up when the water comes out of the ring.
pub fn way_on(scene: &Scene, index: usize, effects: &mut Vec<Effect>) {
    let (from, to) = WAY_POWER;
    let after = |kind| Effect::new(Trigger::Solved, 0.5, kind).after(water::ARRIVES - 0.15);
    effects.push(after(EffectKind::PointLight { index, from, to }));
    for node in find(scene, "way-glass") {
        let (from, to) = WAY_GLOWS;
        effects.push(after(EffectKind::Glow { node, from, to }));
    }
}

/// A fitter's hand lamp, hooked on a nail over the valve and left on.
fn hand_lamp(set: &mut Set<'_, '_>, at: Vec3) {
    let on = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    let mut bright = Batch::new();
    bright.rod(on(0.0, -0.17, 0.0), on(0.0, 0.17, 0.0), 0.016, 14);
    let mut black = Parts::new();
    black
        .rod(on(0.0, 0.168, 0.0), on(0.0, 0.215, 0.0), 0.024, 16)
        .cone(on(0.0, -0.21, 0.0), on(0.0, -0.168, 0.0), 0.019, 0.025, 16)
        .rod(on(0.0, -0.36, 0.0), on(0.0, -0.20, 0.0), 0.018, 16);
    black.add(
        &kit::wire(
            &[
                on(0.0, 0.21, 0.0),
                on(0.0, 0.27, 0.0),
                on(0.0, 0.295, -0.02),
                on(0.0, 0.29, -0.06),
            ],
            0.003,
            6,
        ),
        Mat4::IDENTITY,
    );
    for x in [-1.0_f32, 1.0] {
        black.rod(
            on(x * 0.022, -0.18, -0.012),
            on(x * 0.022, 0.18, -0.012),
            0.0025,
            6,
        );
    }
    // The lead, down the wall and away behind the pipe.
    black.bent(
        &[
            on(0.0, -0.35, 0.0),
            on(0.01, -0.60, -0.03),
            on(-0.02, -1.30, -0.05),
            on(0.02, -1.95, -0.03),
            on(0.10, -2.11, 0.04),
            on(0.32, -2.138, 0.10),
            on(0.62, -2.138, 0.05),
            on(0.9, -2.138, -0.02),
        ],
        0.0045,
        7,
    );
    let mut rubber = Batch::new();
    rubber.parts(black);
    set.trim(rubber, set.stuff.matt(0x191a1b), "flood-rubber");
    set.trim(
        bright,
        StandardMaterial::emissive_hex(HALOGEN, 4.05),
        "flood-glass",
    );
    set.scene
        .add_point_light(PointLight::new(at + Vec3::Z * 0.16, HALOGEN, 2.6, 7.0));
}

/// What shines does so at its full strength for the bake. For the eye it is turned down, and the ring
/// in the pool, close over the light there, gets duller paint: the lens throws rings and ghosts right
/// across the picture from anything much brighter than white. Runs after the bake.
pub fn turn_down(scene: &mut Scene) {
    let shines = |m: &&MeshEntry| m.material.emissive > 4.0;
    let mut glaring: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter(shines)
        .map(|m| m.node)
        .collect();
    let filament = find(scene, "lamp-filament");
    glaring.retain(|node| !filament.contains(node));
    for node in glaring {
        if let Some(glass) = scene.material_mut(node) {
            glass.emissive = if glass.emissive > 9.0 { 2.8 } else { 2.0 };
        }
    }
    for name in ["ring-white", "ring-colour"] {
        for node in find(scene, name) {
            if let Some(paint) = scene.material_mut(node) {
                paint.color = paint.color.map(|c| c * 0.5);
            }
        }
    }
}

/// Makes the sun dance as light does that has come through water. The net of light is drawn on a
/// sheet in a little scene of its own, filmed, and the film is hung in front of the sun like a
/// slide: so it runs over the floor, the beams and the whale's back alike.
fn dance(set: &mut Set<'_, '_>) {
    const SHEET: f32 = 8.0;
    /// How far the camera rises in a second. It looks straight down without perspective, so this
    /// changes nothing it sees, and it tells the shader the time: the little scene's own clock
    /// stands still.
    const RISE: f32 = 0.01;
    let pane = || Geometry::custom(uv::plane_m(SHEET, SHEET));
    let mut studio = Scene::new();
    studio.add(
        Mesh::new(pane(), StandardMaterial::emissive_hex(0xffffff, 0.42)).with_name("sun-sheet"),
    );
    let mut net = sea::ripples(&SEA, 0xf4fff8, 2.6, 0.30, (-2.0, -1.0));
    net.wgsl = net
        .wgsl
        .replace("length(in.world_pos - scene.camera_pos.xyz)", "0.0")
        .replace(
            "scene.time.x",
            &format!("(scene.camera_pos.y * {:.1})", 1.0 / RISE),
        )
        .into();
    studio.add(
        Mesh::from_shader(pane(), net)
            .with_name("sun-net")
            .with_position(Vec3::Y * 0.05),
    );
    let camera = |time: f32| {
        OrthographicCamera::new(SHEET * 0.5, 1.0, 0.1, 80.0)
            .into_camera()
            .look_at_with_up(
                Vec3::Y * (4.0 + time.rem_euclid(3600.0) * RISE),
                Vec3::ZERO,
                Vec3::NEG_Z,
            )
    };
    let target = set
        .scene
        .add_render_target(RenderTarget::new(640, 640, camera(0.0)).with_scene(studio));
    // Hung once the light is baked, for until it is first filmed it is black.
    set.animators
        .push(Box::new(move |scene: &mut Scene, time: f32| {
            if let Some(film) = scene.render_target_mut(target) {
                film.camera = camera(time);
            }
            if let Some(sun) = scene.spot_lights_mut().first_mut() {
                sun.gobo = Some(target.texture());
            }
        }));
}

/// A pair of halogen floods on a tripod at `foot`, aimed at `target`.
fn flood(set: &mut Set<'_, '_>, foot: Vec3, target: Vec3, power: Option<f32>, shadow: bool) {
    let high = 2.05;
    let top = foot + Vec3::Y * high;
    let way = target - top;
    let yaw = way.x.atan2(way.z);
    let tilt = (way.y / way.with_y(0.0).length()).atan();
    let level = Quat::from_rotation_y(yaw);

    let mut tube = Parts::new();
    tube.rod(foot + Vec3::Y * 0.62, foot + Vec3::Y * 1.45, 0.019, 12)
        .rod(foot + Vec3::Y * 1.30, top, 0.0145, 12)
        .rod(
            top + level * Vec3::new(-0.36, 0.0, 0.0),
            top + level * Vec3::new(0.36, 0.0, 0.0),
            0.014,
            10,
        );
    let mut black = Parts::new();
    black
        .rod(foot + Vec3::Y * 1.40, foot + Vec3::Y * 1.47, 0.027, 14)
        .rod(
            foot + Vec3::Y * 1.43,
            foot + Vec3::new(0.06, 1.43, 0.0),
            0.007,
            8,
        )
        .rod(foot + Vec3::Y * 0.60, foot + Vec3::Y * 0.66, 0.027, 14)
        .rod(foot + Vec3::Y * 0.98, foot + Vec3::Y * 1.04, 0.027, 14);
    for k in 0..3 {
        let a = yaw + 0.4 + k as f32 / 3.0 * TAU;
        let d = Vec3::new(a.sin(), 0.0, a.cos());
        tube.rod(
            foot + Vec3::Y * 1.01 + d * 0.02,
            foot + d * 0.62 + Vec3::Y * 0.02,
            0.0125,
            10,
        );
        tube.rod(
            foot + Vec3::Y * 0.63 + d * 0.02,
            foot + d * 0.335 + Vec3::Y * 0.475,
            0.008,
            8,
        );
        black.rod(
            foot + d * 0.605 + Vec3::Y * 0.045,
            foot + d * 0.635,
            0.017,
            10,
        );
    }
    // The lead, down the mast and off across the floor.
    let side = level * Vec3::X;
    let back = level * Vec3::NEG_Z;
    black.bent(
        &[
            top + back * 0.12 - Vec3::Y * 0.02,
            top + back * 0.16 - Vec3::Y * 0.25,
            foot + back * 0.035 + Vec3::Y * 1.1,
            foot + back * 0.05 + Vec3::Y * 0.4,
            foot + back * 0.22 + Vec3::Y * 0.012,
            foot + back * 0.8 + side * 0.25 + Vec3::Y * 0.008,
            foot + back * 1.3 - side * 0.15 + Vec3::Y * 0.008,
            foot + back * 1.75 + side * 0.1 + Vec3::Y * 0.03,
        ],
        0.0065,
        8,
    );

    let mut body = Batch::new();
    let mut glass = Batch::new();
    let mut bright = Batch::new();
    for k in [-1.0_f32, 1.0] {
        let head = top + level * Vec3::new(k * 0.235, 0.13, 0.0);
        let turn = level * Quat::from_rotation_y(-0.10 * k) * Quat::from_rotation_x(-tilt);
        let place = |p: Vec3| head + turn * p;
        body.block(
            Vec3::new(0.27, 0.19, 0.075),
            0.016,
            place(Vec3::new(0.0, 0.0, -0.01)),
            turn,
        );
        // The bezel, and the fins behind.
        for (size, at) in [
            (Vec3::new(0.30, 0.022, 0.028), Vec3::new(0.0, 0.102, 0.036)),
            (Vec3::new(0.30, 0.022, 0.028), Vec3::new(0.0, -0.102, 0.036)),
            (Vec3::new(0.022, 0.20, 0.028), Vec3::new(0.139, 0.0, 0.036)),
            (Vec3::new(0.022, 0.20, 0.028), Vec3::new(-0.139, 0.0, 0.036)),
        ] {
            body.block(size, 0.006, place(at), turn);
        }
        for j in -4..=4 {
            let at = Vec3::new(j as f32 * 0.026, 0.0, -0.062);
            body.block(Vec3::new(0.007, 0.15, 0.034), 0.0025, place(at), turn);
        }
        bright.cuboid(
            Vec3::new(0.255, 0.175, 0.004),
            place(Vec3::new(0.0, 0.0, 0.031)),
            turn,
        );
        glass.rod(
            place(Vec3::new(-0.10, 0.0, 0.036)),
            place(Vec3::new(0.10, 0.0, 0.036)),
            0.008,
            10,
        );
        let mut guard = Parts::new();
        for j in -2..=2 {
            let x = j as f32 * 0.052;
            guard.add(
                &kit::wire(
                    &[
                        place(Vec3::new(x, 0.105, 0.05)),
                        place(Vec3::new(x, 0.085, 0.075)),
                        place(Vec3::new(x, 0.0, 0.082)),
                        place(Vec3::new(x, -0.085, 0.075)),
                        place(Vec3::new(x, -0.105, 0.05)),
                    ],
                    0.0022,
                    6,
                ),
                Mat4::IDENTITY,
            );
        }
        for y in [-0.05_f32, 0.05] {
            guard.rod(
                place(Vec3::new(-0.13, y, 0.081)),
                place(Vec3::new(0.13, y, 0.081)),
                0.0022,
                6,
            );
        }
        // The stirrup it tilts in.
        guard.add(
            &kit::wire(
                &[
                    place(Vec3::new(-0.155, 0.0, 0.0)),
                    head + level * Vec3::new(-0.155, -0.09, 0.0),
                    head + level * Vec3::new(-0.11, -0.122, 0.0),
                    head + level * Vec3::new(0.11, -0.122, 0.0),
                    head + level * Vec3::new(0.155, -0.09, 0.0),
                    place(Vec3::new(0.155, 0.0, 0.0)),
                ],
                0.006,
                8,
            ),
            Mat4::IDENTITY,
        );
        tube.add(&guard.mesh(), Mat4::IDENTITY);
        for s in [-1.0_f32, 1.0] {
            black.rod(
                place(Vec3::new(s * 0.14, 0.0, 0.0)),
                place(Vec3::new(s * 0.185, 0.0, 0.0)),
                0.016,
                10,
            );
        }
    }
    let mut steel = Batch::new();
    steel.parts(tube);
    let mut rubber = Batch::new();
    rubber.parts(black);
    set.detail(steel, set.mats.galv, "flood-steel");
    set.trim(rubber, set.stuff.matt(0x191a1b), "flood-rubber");
    set.trim(body, set.stuff.paint(0xd79a1e), "flood-heads");
    let lit = power.is_some();
    let glow = if lit { 9.0 } else { 0.0 };
    set.trim(
        bright,
        StandardMaterial::emissive_hex(HALOGEN, glow * 0.45),
        "flood-glass",
    );
    set.trim(
        glass,
        StandardMaterial::emissive_hex(0xffe2b8, glow * 1.1),
        "flood-tubes",
    );
    set.colliders.push(Collider::cylinder(foot, 0.32, 2.3));
    if let Some(power) = power {
        let from = top + level * Vec3::new(0.0, 0.13, 0.12);
        let light = SpotLight::look_at(from, target, HALOGEN, power, 60.0, 0.86)
            .with_angles(
                if shadow { 0.40 } else { 0.60 },
                if shadow { 0.86 } else { 1.15 },
            )
            .with_cast_shadow(shadow)
            .with_shadow_bias(0.000_05);
        let index = set.scene.spot_lights().len();
        set.scene.add_spot_light(light);
        // The goggles scale what is there, so it has to be there anew in every frame.
        set.animators.push(Box::new(move |scene: &mut Scene, _| {
            if let Some(now) = scene.spot_lights_mut().get_mut(index) {
                now.intensity = light.intensity;
            }
        }));
    }
}
