//! The last tram: out of the depot as ever, and then on up into the sky, to Terminus. It is the car of
//! the first lap (`tram.rs`) on a rail of its own, and is boarded and left by the same door.
//!
//! The line for now is a plain curve that rises over sleepers in the evening air.

use relic::prelude::*;

use super::cord::Cord;
use super::hill::GOLDEN;
use super::rail::Rail;
use super::{Link, RideMark, tram};
use crate::assets::uv::box_m;
use crate::shared::Shared;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

/// Colour of the evening, sRGB.
const EVENING: u32 = 0xb7a6c8;
/// Cruising speed in metres per second.
const CRUISE: f32 = 7.5;

/// The way the passenger's seat takes: level out of the depot, then up and round.
const LINE: [Vec3; 8] = [
    Vec3::new(0.0, 0.0, 0.0),
    Vec3::new(0.0, 0.0, -20.0),
    Vec3::new(0.0, 0.8, -40.0),
    Vec3::new(4.0, 5.0, -64.0),
    Vec3::new(16.0, 11.0, -86.0),
    Vec3::new(36.0, 15.0, -100.0),
    Vec3::new(58.0, 16.6, -104.0),
    Vec3::new(80.0, 16.8, -104.0),
];

/// Builds the link.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = Rail::from_curve(&CatmullRomCurve::new(LINE.to_vec()), 0.4);
    let mut scene = blank_scene(EVENING);
    scene.ambient_light = AmbientLight::new(EVENING, 0.6);
    scene.directional_light =
        DirectionalLight::new(Vec3::new(-0.6, 0.35, 0.2).normalize(), 3.0).with_color_hex(0xffd0a0);
    let timber = ctx.material(&mut scene, "hill_sleeper", 2.2)?;
    let sleepers: Vec<_> = (0..(rail.length() / 0.68) as u32)
        .map(|k| {
            let s = k as f32 * 0.68;
            let along = rail.tangent(s);
            // Under the car, which is a seat's width to the left of the passenger.
            let left = -along.cross(Vec3::Y).normalize_or(Vec3::X) * tram::SEAT;
            let turn = Quat::from_rotation_y(along.x.atan2(along.z))
                * Quat::from_rotation_x(-along.y.asin());
            Mat4::from_rotation_translation(turn, rail.position(s) + left - Vec3::Y * 0.17)
        })
        .collect();
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(box_m(Vec3::new(2.15, 0.13, 0.24))),
            timber,
            sleepers,
        )
        .with_name("late-sleepers")
        .with_cast_shadow(false),
    );
    let (carriage, animate) = tram::add_moving_car(&mut scene, ctx, &GOLDEN)?;
    // What the bell calls up on the way, the line has yet to show: a clone of `aboard` is for that.
    let cord = Cord {
        verb: "Pull",
        object: "bell cord",
        within: (0.12, 0.9),
        scripted: &[0.5],
        aboard: Shared::default(),
    };
    Ok(Link {
        scene,
        ride: tram::seated(CRUISE),
        post: crate::look::base(),
        shots: Vec::new(),
        marks: vec![
            RideMark {
                at: 0.1,
                name: "leaving-the-depot",
            },
            RideMark {
                at: 0.55,
                name: "up-into-the-sky",
            },
        ],
        bore: None,
        cord: Some(cord),
        carriage: Some(carriage),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(animate),
        rail,
    })
}
