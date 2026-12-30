//! The tram ride from the depot back up the hill to the observatory, in the last of the golden
//! hour. The line climbs the east flank so that everything is seen against the low sun: out
//! of the dark shed through its doors, along the valley floor, up the long curve with the
//! greenhouse and the slides across the meadow, and round the summit to the observatory's dome
//! standing against the sunset. The passenger sits on the right-hand bench, looking across
//! the car.

pub(super) mod car;

use std::sync::LazyLock;

use relic::prelude::*;

use super::hill::{self, GOLDEN, Hour, KeepClear};
use super::meshkit::{Batch, add_batch, hash1};
use super::rail::{Gaze, Rail, RideSpec};
use super::{Link, RideMark, slides};
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// The door of the car that passengers board and leave by, in the car's own coordinates: in
/// the rear bulkhead, hung on the platform side, walked through towards the front (`-Z`).
/// The numbers are the car's: the aisle is [`car::SEAT`] to the left of the passenger, the
/// floor 0.55 m above the rail and the bulkhead 3.9 m behind the middle.
pub(super) fn boarding_door() -> crate::zone::Door {
    crate::zone::Door::new(Vec3::new(-car::SEAT, 0.55, 3.9 + 0.075), Vec3::NEG_Z)
}

/// How far to the right of the middle of the track the passenger sits.
pub(super) const SEAT: f32 = car::SEAT;

/// Half the track gauge.
const HALF_GAUGE: f32 = 0.72;

/// The centreline of the track.
fn track_rail() -> &'static Rail {
    static RAIL: LazyLock<Rail> =
        LazyLock::new(|| Rail::from_curve(&CatmullRomCurve::new(hill::track().to_vec()), 0.4));
    &RAIL
}

/// The rail the passenger rides: the track, moved across to the seat on the right-hand bench.
pub(super) fn rail() -> &'static Rail {
    static RAIL: LazyLock<Rail> = LazyLock::new(|| {
        let track = hill::track();
        let last = track.len() - 1;
        let seat: Vec<Vec3> = (0..=last)
            .map(|i| {
                let along = track[(i + 1).min(last)] - track[i.saturating_sub(1)];
                let right = Vec3::new(along.x, 0.0, along.z)
                    .cross(Vec3::Y)
                    .normalize_or(Vec3::X);
                track[i] + right * car::SEAT
            })
            .collect();
        Rail::from_curve(&CatmullRomCurve::new(seat), 0.4)
    });
    &RAIL
}

/// Lays the track: a ballast bed, timber sleepers and two rusted rails.
pub(super) fn add_track(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let rail = track_rail();
    let ballast = ctx.material(scene, "ballast", 2.0)?;
    let timber = ctx
        .material(scene, "hill_sleeper", 2.2)?
        .with_uv_scale(1.0, 2.0);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.7);

    let mut bed = Batch::new();
    let mut rails = Batch::new();
    let mut sleepers = Vec::new();
    let length = rail.length();
    let mut s = 0.0;
    while s < length {
        let next = (s + 1.0).min(length);
        let (p0, (_, r0, _)) = (rail.position(s), rail.frame(s));
        let (p1, (_, r1, _)) = (rail.position(next), rail.frame(next));
        // The bed: a crowned strip with shoulders that fall away into the grass.
        let profile = [(-2.1, -0.7), (-1.25, -0.2), (1.25, -0.2), (2.1, -0.7)];
        for pair in profile.windows(2) {
            let ((xa, ya), (xb, yb)) = (pair[0], pair[1]);
            let corner = |p: Vec3, r: Vec3, x: f32, y: f32| {
                let q = p + r * x;
                Vec3::new(q.x, p.y + y, q.z)
            };
            bed.quad(
                [
                    corner(p0, r0, xa, ya),
                    corner(p0, r0, xb, yb),
                    corner(p1, r1, xb, yb),
                    corner(p1, r1, xa, ya),
                ],
                [[xa, s], [xb, s], [xb, next], [xa, next]],
                Vec3::Y,
            );
        }
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            let (a, b) = (
                p0 + r0 * side - Vec3::Y * 0.06,
                p1 + r1 * side - Vec3::Y * 0.06,
            );
            rails.beam(a, b, 0.065, 0.12);
        }
        s = next;
    }
    let mut s = 0.3;
    while s < length {
        let tangent = rail.tangent(s);
        // Old sleepers have shifted: none lies quite square.
        let skew = (hash1((s * 10.0) as u32, 71) - 0.5) * 0.09;
        let rotation = Quat::from_rotation_y(tangent.x.atan2(tangent.z) + skew)
            * Quat::from_rotation_x(-tangent.y.asin());
        sleepers.push(Mat4::from_rotation_translation(
            rotation,
            rail.position(s) - Vec3::Y * 0.17,
        ));
        s += 0.68;
    }
    add_batch(scene, bed, ballast, "track-bed", false);
    let mut rusty = steel;
    rusty.color = [0.75, 0.62, 0.52];
    add_batch(scene, rails, rusty, "track-rails", false);
    let mut dark = timber;
    dark.color = [0.8, 0.76, 0.72];
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(crate::assets::uv::box_m(Vec3::new(2.15, 0.13, 0.24))),
            dark,
            sleepers,
        )
        .with_name("track-sleepers")
        .with_pickable(false)
        .with_cast_shadow(false),
    );
    Ok(())
}

/// A scripted glance.
const fn gaze(at: f32, yaw: f32, pitch: f32) -> Gaze {
    Gaze { at, yaw, pitch }
}

/// Puts the car into `scene`, lit for `hour`, with its lamps. Returns the node that is moved along the
/// passenger's rail, and what moves in the car. See [`car::add_car`] for `tied`
/// and `blind`.
pub(super) fn add_moving_car(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    (tied, blind): (bool, bool),
) -> BuildResult<(NodeId, Animator)> {
    let car = car::add_car(scene, ctx, hour, (tied, blind))?;
    let lights: Vec<(usize, Vec3)> = car
        .lights
        .iter()
        .map(|l| {
            let light = PointLight::new(l.at, l.color, l.intensity, l.range);
            (scene.add_point_light(light), l.at)
        })
        .collect();
    let (body, straps) = (car.body, car.straps);
    // The car's lights ride with it and the straps swing with the motion of the car.
    let animate = move |scene: &mut Scene, time: f32| {
        let world = scene.world_matrix(body);
        for &(index, at) in &lights {
            if let Some(light) = scene.point_lights_mut().get_mut(index) {
                light.position = world.transform_point3(at);
            }
        }
        for (i, strap) in straps.iter().enumerate() {
            let phase = i as f32 * 1.7;
            let angle =
                0.05 * (time * 2.3 + phase).sin() + 0.025 * (time * 3.7 + phase * 2.0).sin();
            if let Some(transform) = scene.transform_mut(*strap) {
                transform.rotation = Quat::from_rotation_z(angle);
            }
        }
    };
    Ok((car.node, Box::new(animate)))
}

/// How a passenger on the right-hand bench rides, at `cruise` metres per second. They look out with a
/// longer lens than a rider in a flume: what is far off has to read through a window.
pub(super) fn seated(cruise: f32) -> RideSpec {
    let mut ride = RideSpec::tram(cruise, car::EYE_HEIGHT);
    ride.fov_y = 0.78;
    ride
}

/// The review cameras of the ride, which nothing on the hill may stand in front of.
fn shots() -> Vec<Shot> {
    let rail = rail();
    let length = rail.length();
    let at = |t: f32| rail.position(length * t);
    vec![
        Shot::new(
            "track",
            at(0.6) + Vec3::new(-6.0, 2.0, 12.0),
            at(0.55) + Vec3::Y * 1.8,
        )
        .with_fov(50.0),
        Shot::new(
            "car",
            at(0.55) + Vec3::new(-7.5, 1.9, 5.0),
            at(0.55) + Vec3::new(0.0, 1.7, 0.0),
        )
        .with_fov(50.0),
        // From the passenger's seat, with the car parked where the review cameras find it.
        Shot::new(
            "cabin",
            at(0.55) + Vec3::Y * car::EYE_HEIGHT,
            at(0.55)
                + rail.tangent(length * 0.55) * 4.0
                + Vec3::new(-2.6, car::EYE_HEIGHT - 0.5, 1.0),
        )
        .with_fov(64.0),
        Shot::new(
            "cabin-across",
            at(0.55) + Vec3::Y * car::EYE_HEIGHT,
            at(0.55) + Vec3::new(-10.0, car::EYE_HEIGHT + 0.6, 2.0),
        )
        .with_fov(64.0),
        Shot::new(
            "park",
            Vec3::new(104.0, 34.0, 236.0),
            Vec3::new(4.0, 30.0, 96.0),
        )
        .with_fov(40.0),
        Shot::new(
            "observatory",
            hill::OBSERVATORY + Vec3::new(-14.0, 3.0, 24.0),
            hill::OBSERVATORY + Vec3::Y * 6.0,
        )
        .with_fov(55.0),
        Shot::new(
            "greenhouse",
            hill::GREENHOUSE + Vec3::new(-30.0, 5.0, 26.0),
            hill::GREENHOUSE + Vec3::Y * 4.0,
        )
        .with_fov(55.0),
        Shot::new(
            "cinema",
            hill::CINEMA + Vec3::new(-9.0, 2.2, 32.0),
            hill::CINEMA + Vec3::Y * 5.0,
        )
        .with_fov(55.0),
        Shot::new(
            "depot",
            hill::DEPOT + Vec3::new(38.0, 4.0, 24.0),
            hill::DEPOT + Vec3::Y * 3.0,
        )
        .with_fov(55.0),
        Shot::new(
            "summit",
            at(0.8) + Vec3::new(8.0, 2.4, -6.0),
            hill::OBSERVATORY + Vec3::Y * 7.0,
        )
        .with_fov(60.0),
    ]
}

/// The hill as it is seen from the tram, with the slides and the line up the east flank.
fn landscape(ctx: &mut BuildCtx<'_>) -> BuildResult<Scene> {
    Ok(landscape_along(ctx, &[], &[])?.0)
}

/// The same for somebody who goes another `way` over it and looks at `sights` from there, each from
/// where to what: it is planted for them. Returns the lanterns of its lamp posts as well.
pub(super) fn landscape_along(
    ctx: &mut BuildCtx<'_>,
    way: &[Vec3],
    sights: &[(Vec3, Vec3)],
) -> BuildResult<(Scene, Vec<Vec3>)> {
    let views: Vec<(Vec3, Vec3)> = (shots().iter().map(|s| (s.eye, s.target)))
        .chain(sights.iter().copied())
        .collect();
    let tubes: Vec<&[Vec3]> = (slides::rails().iter().map(Rail::points))
        .chain((!way.is_empty()).then_some(way))
        .collect();
    let clear = KeepClear {
        tubes: &tubes,
        views: &views,
    };
    let mut scene = hill::hillside_scene(ctx, &GOLDEN, &clear)?;
    add_track(&mut scene, ctx)?;
    slides::add_slides_from_outside(&mut scene, ctx, None)?;
    Ok((scene, hill::lanterns(&clear)))
}

/// Builds the tram link.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = rail().clone();
    let shots = shots();
    let mut scene = landscape(ctx)?;
    let (carriage, animate) = add_moving_car(&mut scene, ctx, &GOLDEN, (true, true))?;

    // The same air as on the slides, exposed a little up for the shade inside the car.
    let mut post = hill::outdoor_look(1.06, 1.0);
    post.ssao.enabled = true;
    post.ssao.radius = 0.4;

    // The passenger sits on the right-hand bench: positive yaw looks left, across the car.
    let ride = seated(7.5).with_gaze(&[
        gaze(0.0, 0.12, 0.0),
        gaze(0.07, 0.4, 0.0),
        gaze(0.16, 0.6, 0.0),
        gaze(0.21, 1.69, 0.1),
        gaze(0.27, 1.69, 0.1),
        gaze(0.58, 2.25, 0.04),
        gaze(0.68, 2.2, 0.04),
        gaze(0.8, 1.35, 0.12),
    ]);

    Ok(Link {
        scene,
        ride,
        post,
        shots,
        marks: vec![
            RideMark {
                at: 0.035,
                name: "leaving-the-depot",
            },
            RideMark {
                at: 0.14,
                name: "valley-floor",
            },
            RideMark {
                at: 0.25,
                name: "the-park-through-the-window",
            },
            RideMark {
                at: 0.62,
                name: "greenhouse-against-the-sun",
            },
            RideMark {
                at: 0.82,
                name: "observatory-against-the-sun",
            },
        ],
        bore: None,
        cord: None,
        carriage: Some(carriage),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(animate),
        rail,
    })
}
