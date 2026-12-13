//! The tram ride from the depot back up the hill to the observatory, at dusk: out of the dark
//! shed, along the foggy valley floor, up the long curve through the trees with the park
//! spread out on the right, and in under the observatory's stone arch.

mod car;

use std::sync::LazyLock;

use relic::prelude::*;

use super::hill::{self, DUSK, KeepClear};
use super::meshkit::{Batch, add_batch, hash1};
use super::rail::{Gaze, Rail, RideSpec};
use super::{Link, RideMark, slides};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// Half the track gauge.
const HALF_GAUGE: f32 = 0.72;

/// The rail the tram rides: the centreline of the track.
fn rail() -> &'static Rail {
    static RAIL: LazyLock<Rail> =
        LazyLock::new(|| Rail::from_curve(&CatmullRomCurve::new(hill::track().to_vec()), 0.4));
    &RAIL
}

/// Lays the track: a ballast bed, timber sleepers and two rusted rails.
pub(super) fn add_track(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let rail = rail();
    let ballast = ctx.material(scene, "ballast", 2.0)?;
    let timber = ctx.material(scene, "wood_boards", 1.0)?;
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
    add_batch(scene, rails, rusty, "track-rails", true);
    let mut dark = timber;
    dark.color = [0.3, 0.26, 0.23];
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

/// Builds the tram link.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = rail().clone();
    let length = rail.length();
    let at = |t: f32| rail.position(length * t);
    let shots = vec![
        Shot::new(
            "track",
            at(0.6) + Vec3::new(2.5, 1.5, 13.0),
            at(0.55) + Vec3::Y * 1.8,
        )
        .with_fov(50.0),
        Shot::new(
            "valley",
            at(0.22) + Vec3::new(-10.0, 3.0, 6.0),
            hill::GREENHOUSE,
        )
        .with_fov(58.0),
        Shot::new(
            "park",
            Vec3::new(-96.0, 34.0, 236.0),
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
            hill::DEPOT + Vec3::new(-38.0, 4.0, 22.0),
            hill::DEPOT + Vec3::Y * 3.0,
        )
        .with_fov(55.0),
        Shot::new(
            "summit",
            at(0.93) + Vec3::new(-6.0, 2.2, 8.0),
            hill::OBSERVATORY + Vec3::Y * 7.0,
        )
        .with_fov(60.0),
    ];
    let views: Vec<(Vec3, Vec3)> = shots.iter().map(|s| (s.eye, s.target)).collect();
    let tubes: Vec<&[Vec3]> = slides::rails().iter().map(Rail::points).collect();
    let mut scene = hill::hillside_scene(
        ctx,
        &DUSK,
        &KeepClear {
            tubes: &tubes,
            views: &views,
        },
    )?;
    add_track(&mut scene, ctx)?;
    slides::add_slides_from_outside(&mut scene, ctx, None)?;
    let car = car::add_car(&mut scene, ctx)?;

    Ok(Link {
        scene,
        ride: RideSpec::tram(7.5, car::EYE_HEIGHT).with_gaze(&[
            Gaze {
                at: 0.0,
                yaw: 0.0,
                pitch: 0.0,
            },
            Gaze {
                at: 0.17,
                yaw: 0.0,
                pitch: 0.0,
            },
            Gaze {
                at: 0.27,
                yaw: -1.08,
                pitch: 0.06,
            },
            Gaze {
                at: 0.37,
                yaw: -1.0,
                pitch: 0.08,
            },
            Gaze {
                at: 0.47,
                yaw: -0.2,
                pitch: 0.02,
            },
            Gaze {
                at: 0.64,
                yaw: -0.55,
                pitch: 0.05,
            },
            Gaze {
                at: 0.8,
                yaw: 0.0,
                pitch: 0.05,
            },
        ]),
        post: hill::outdoor_look(0.86, 0.07),
        shots,
        marks: vec![
            RideMark {
                at: 0.012,
                name: "leaving-the-depot",
            },
            RideMark {
                at: 0.12,
                name: "valley-floor",
            },
            RideMark {
                at: 0.3,
                name: "the-park-through-the-window",
            },
            RideMark {
                at: 0.62,
                name: "through-the-trees",
            },
            RideMark {
                at: 0.9,
                name: "observatory-ahead",
            },
        ],
        carriage: Some(car),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: None,
        rail,
    })
}
