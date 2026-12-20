//! The two ends of the yellow slides: the one the player drops out of, and the one behind the
//! penstock.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::geo;
use super::{SOUTH, Set, WEST, penstock};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::Pose3;
use crate::zone::{BuildResult, Chute, Collider, Exit, Gate, Pose};

/// Height of both mouths' axes over the floor.
pub(super) const HEIGHT: f32 = 1.25;
/// Radius of the hole left for them in the brickwork.
pub(super) const OPENING: f32 = 0.95;
/// The bay of the way out.
pub(super) const EXIT_Z: f32 = -4.5;
/// Inner radius of the tube, the rides' own.
const BORE: f32 = 0.85;
/// How much narrower the lining is that the rides lay in a tube.
const LINING: f32 = 0.055;

/// What the rest of the game needs to know of the two mouths.
pub(super) struct Mouths {
    pub(super) exit: Exit,
    pub(super) way_out: Gate,
    pub(super) way_in: Gate,
    pub(super) arrival: Pose,
    pub(super) gear: penstock::Gear,
}

/// One mouth: a stone portal in the wall at `at`, opening along `out`, with the tube standing
/// `lip` proud of the wall.
fn mouth(set: &mut Set<'_, '_>, at: Vec3, out: Vec3, lip: f32) -> BuildResult<()> {
    let mut stone = geo::empty();
    geo::voussoirs(
        &mut stone,
        at,
        out,
        (OPENING - 0.02, OPENING + 0.23),
        (-0.3, 0.05),
        15,
    );
    let dressed = set.mats.stone.with_normal_scale(0.25);
    if lip < 0.2 {
        // The gate hangs before this one while the light is baked, so it takes the room's.
        set.detail(stone, dressed.with_color_hex(0xb3a28a), "portal");
    } else {
        set.solid(stone, dressed, "portal");
    }
    let mut joints = geo::empty();
    geo::bore(&mut joints, at, out, OPENING - 0.005, (-0.35, 0.03), true);
    let turn = Quat::from_rotation_arc(Vec3::Y, out);
    geo::patch(&mut joints, (48, 1), |a, b| {
        let angle = a * TAU;
        let r = OPENING - 0.005 + 0.22 * b;
        let p = Vec3::new(angle.cos() * r, 0.028, angle.sin() * r);
        (at + turn * p, out, [angle * r, b])
    });
    // What closes the gap round the tube, a hand's depth in.
    geo::patch(&mut joints, (48, 1), |a, b| {
        let angle = a * TAU;
        let r = BORE + (OPENING - BORE) * b;
        let p = Vec3::new(angle.cos() * r, -0.2, angle.sin() * r);
        (at + turn * p, out, [angle * r, b])
    });
    set.solid(joints, set.mats.soot, "joints");

    // The tube: a wall 9 mm thick, its mouth rolled into a bolted flange.
    let gel = set
        .ctx
        .assets
        .material(&mut set.scene, "links", "plastic_grime", 1.7)?
        .with_color_hex(0xd2b748)
        .with_normal_scale(0.4)
        .with_clearcoat(0.35, 0.35);
    let mut tube = geo::empty();
    geo::bore(&mut tube, at, out, BORE, (-2.9, lip), true);
    geo::bore(&mut tube, at, out, BORE + 0.02, (-0.3, lip), false);
    let mut flange = Parts::new();
    flange.add(&tube, Mat4::IDENTITY).turned(
        &[
            (BORE, lip),
            (BORE, lip + 0.006),
            (BORE + 0.006, lip + 0.011),
            (BORE + 0.062, lip + 0.011),
            (BORE + 0.068, lip + 0.005),
            (BORE + 0.068, lip - 0.018),
            (BORE + 0.06, lip - 0.024),
            (BORE + 0.02, lip - 0.024),
        ],
        72,
        at,
        turn,
    );
    let node = set.detail(flange.mesh(), gel.with_double_sided(true), "tube");
    set.probe_lit.push(node);
    let mut bolts = Parts::new();
    for k in 0..20 {
        let a = (k as f32 + 0.5) / 20.0 * TAU;
        bolts.turned(
            &[
                (0.0, 0.0),
                (0.017, 0.0),
                (0.017, 0.003),
                (0.0105, 0.003),
                (0.0105, 0.01),
                (0.008, 0.0125),
                (0.0, 0.0125),
            ],
            6,
            at + turn
                * Vec3::new(
                    a.cos() * (BORE + 0.037),
                    lip + 0.011,
                    a.sin() * (BORE + 0.037),
                ),
            turn * Quat::from_rotation_y(a * 2.7),
        );
    }
    set.detail(bolts.mesh(), set.mats.rust, "tube-bolts");
    // The dark at the far end of the bore, and a sleeve against stray light.
    let plug = set.scene.add(
        Mesh::new(
            CylinderGeometry::new(BORE + 0.1, BORE + 0.1, 0.05, 40),
            StandardMaterial::from_hex(0x000000).with_roughness(1.0),
        )
        .with_name("tube-plug")
        .with_position(at - out * 2.92)
        .with_rotation(turn),
    );
    set.probe_lit.push(plug);
    Ok(())
}

/// Where the two stand: the middle of the wall, the way out of it and how far the tube stands
/// proud of that.
const WAY_IN: (Vec3, Vec3, f32) = (Vec3::new(0.0, HEIGHT, SOUTH + 0.25), Vec3::NEG_Z, 0.5);
const WAY_OUT: (Vec3, Vec3, f32) = (Vec3::new(WEST - 0.25, HEIGHT, EXIT_Z), Vec3::X, 0.09);

/// The ends of both tubes as they are seen. The rides take out the tubes the hall was lit with, which
/// run straight where theirs bend, and lay their own lining in them: this is what that shows at its
/// end, a wall round it and a flange that reaches in to it. Added once the light is worked out.
pub(super) fn flanges(scene: &mut Scene) {
    // Clear of what the rides take for something standing in their way.
    const IN: f32 = BORE - LINING + 0.0015;
    let tube = kit::find(scene, "tube").first().copied();
    let gel = tube.and_then(|node| scene.material_mut(node).map(|material| *material));
    let Some(gel) = gel else {
        return;
    };
    let mut both = Parts::new();
    for (at, out, lip) in [WAY_IN, WAY_OUT] {
        both.turned(
            &[
                (IN, lip - 0.06),
                (IN, lip + 0.004),
                (IN + 0.003, lip + 0.010),
                (IN + 0.009, lip + 0.0125),
                (BORE + 0.063, lip + 0.0125),
                (BORE + 0.070, lip + 0.006),
                (BORE + 0.070, lip - 0.019),
                (BORE + 0.061, lip - 0.0255),
                (BORE + 0.022, lip - 0.0255),
                (BORE + 0.022, -0.3),
            ],
            72,
            at,
            Quat::from_rotation_arc(Vec3::Y, out),
        );
    }
    let mesh = Mesh::new(Geometry::custom(both.mesh()), gel)
        .with_name("tube-flanges")
        .with_cast_shadow(false)
        .with_reflect_in_mirrors(false);
    scene.add(mesh);
}

/// Builds both mouths and the penstock.
pub(super) fn build(set: &mut Set<'_, '_>) -> BuildResult<Mouths> {
    // The way in, through the south wall.
    let (wall, inward, lip) = WAY_IN;
    mouth(set, wall, inward, lip)?;
    let end = wall + inward * lip;
    let way_in = Gate::Chute(
        Chute::new(vec![
            wall - inward * 2.6 + Vec3::Y * 0.25,
            wall - inward * 1.2,
            end,
        ])
        .with_turn(2.0),
    );
    set.colliders.push(Collider::aabb(
        Vec3::new(-1.0, 0.0, SOUTH - 0.3),
        Vec3::new(1.0, 2.4, SOUTH + 0.3),
    ));
    // A rubber landing mat, its corner curled.
    let mut mat = Parts::new();
    let mut sheet = geo::empty();
    let (mx, mz) = (0.8_f32, 0.62_f32);
    let lift = |a: f32, b: f32| {
        let c = ((a - 0.8).max(0.0) * 5.0) * ((b - 0.75).max(0.0) * 4.0);
        0.05 * c * c
    };
    for (y, n) in [(0.024, Vec3::Y), (0.002, Vec3::NEG_Y)] {
        geo::patch(&mut sheet, (16, 16), |a, b| {
            let p = Vec3::new((a * 2.0 - 1.0) * mx, y + lift(a, b), (b * 2.0 - 1.0) * mz);
            (p, n, [p.x, p.z])
        });
    }
    for (edge, n) in [
        (0, Vec3::NEG_Z),
        (1, Vec3::Z),
        (2, Vec3::NEG_X),
        (3, Vec3::X),
    ] {
        geo::patch(&mut sheet, (16, 1), |t, v| {
            let (a, b) = match edge {
                0 => (t, 0.0),
                1 => (t, 1.0),
                2 => (0.0, t),
                _ => (1.0, t),
            };
            let y = 0.002 + 0.022 * v + lift(a, b);
            (
                Vec3::new((a * 2.0 - 1.0) * mx, y, (b * 2.0 - 1.0) * mz),
                n,
                [t * 1.6, v * 0.02],
            )
        });
    }
    mat.add(&sheet, Mat4::IDENTITY);
    for i in 0..9 {
        for j in 0..7 {
            mat.add(
                &crate::assets::uv::rounded_box_m(Vec3::new(0.12, 0.008, 0.022), 0.0035, 1),
                Mat4::from_rotation_translation(
                    Quat::from_rotation_y(if (i + j) % 2 == 0 { 0.785 } else { -0.785 }),
                    Vec3::new((i as f32 - 4.0) * 0.17, 0.026, (j as f32 - 3.0) * 0.165),
                ),
            );
        }
    }
    mat.spawn(
        &mut set.scene,
        set.mats.rubber,
        "mat",
        Pose3::new(
            Vec3::new(0.0, 0.0, SOUTH - 1.1),
            Quat::from_rotation_y(0.05),
        ),
    );

    // The way out, through the west wall.
    let (wall, room, lip) = WAY_OUT;
    mouth(set, wall, room, lip)?;
    let mouth_at = wall + room * 0.1;
    let exit = Exit::new(mouth_at, -room, 0.0);
    let way_out = Gate::Chute(
        Chute::new(vec![
            mouth_at,
            mouth_at - room * 1.3 - Vec3::Y * 0.06,
            mouth_at - room * 2.6 - Vec3::Y * 0.3,
        ])
        .with_turn(-2.0),
    );
    let gear = penstock::build(set);
    Ok(Mouths {
        exit,
        way_out,
        way_in,
        arrival: Pose::new(Vec3::new(0.0, 0.0, SOUTH - 1.6), 0.0),
        gear,
    })
}
