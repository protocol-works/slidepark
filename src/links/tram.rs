//! The tram ride from the depot back up the hill to the observatory.

use relic::prelude::*;

use super::hill::{self, DEPOT, OBSERVATORY};
use super::rail::{Rail, RideSpec};
use super::{Link, RideMark};
use crate::look;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// Height of the passenger's eye above the rail.
const EYE_HEIGHT: f32 = 2.05;
/// Half the track gauge.
const HALF_GAUGE: f32 = 0.72;

/// The track: out of the depot, a wide curve up the western slope, in beside the observatory.
fn track_curve() -> CatmullRomCurve<Vec3> {
    let flat = [
        Vec3::new(DEPOT.x - 14.0, 0.0, DEPOT.z - 4.0),
        Vec3::new(DEPOT.x - 22.0, 0.0, DEPOT.z - 26.0),
        Vec3::new(-52.0, 0.0, 142.0),
        Vec3::new(-74.0, 0.0, 104.0),
        Vec3::new(-70.0, 0.0, 62.0),
        Vec3::new(-46.0, 0.0, 28.0),
        Vec3::new(-24.0, 0.0, 10.0),
        Vec3::new(OBSERVATORY.x - 11.0, 0.0, OBSERVATORY.z + 2.0),
    ];
    CatmullRomCurve::new(
        flat.iter()
            .map(|p| Vec3::new(p.x, hill::ground(p.x, p.z) + 0.45, p.z))
            .collect(),
    )
}

/// Lays rails, sleepers and a ballast strip along the rail.
fn add_track(scene: &mut Scene, rail: &Rail) {
    let steel = StandardMaterial::from_hex(0x6b5a4e)
        .with_metallic(0.9)
        .with_roughness(0.55);
    let timber = StandardMaterial::from_hex(0x3d2f26).with_roughness(0.9);
    let mut s = 0.0;
    while s < rail.length() {
        let (tangent, right, _) = rail.frame(s);
        let at = rail.position(s);
        let turn = Quat::from_rotation_arc(Vec3::Z, tangent);
        scene.add(
            Mesh::new(BoxGeometry::new(2.2, 0.14, 0.24), timber)
                .with_position(at - Vec3::Y * 0.22)
                .with_rotation(turn),
        );
        for side in [-HALF_GAUGE, HALF_GAUGE] {
            scene.add(
                Mesh::new(BoxGeometry::new(0.07, 0.13, 0.82), steel)
                    .with_position(at + right * side - Vec3::Y * 0.09)
                    .with_rotation(turn),
            );
        }
        s += 0.8;
    }
}

/// The open tram car: a deck, corner posts, a roof and a front rail. Its origin is the rail
/// point under the passenger and it faces `-Z`.
fn add_car(scene: &mut Scene) -> NodeId {
    let car = scene.add_group("tram-car", Transform::default());
    let paint = StandardMaterial::from_hex(0x7a2f26)
        .with_roughness(0.5)
        .with_clearcoat(0.4, 0.3);
    let cream = StandardMaterial::from_hex(0xd8cdb4).with_roughness(0.6);
    let deck = StandardMaterial::from_hex(0x4a3b2e).with_roughness(0.8);
    let brass = StandardMaterial::from_hex(0xb08a3c)
        .with_metallic(1.0)
        .with_roughness(0.35);
    let mut part = |geometry: Geometry, material: StandardMaterial, at: Vec3| {
        scene.add_mesh_to(car, Mesh::new(geometry, material).with_position(at));
    };
    part(
        BoxGeometry::new(2.3, 0.16, 5.2),
        deck,
        Vec3::new(0.0, 0.42, 0.0),
    );
    part(
        BoxGeometry::new(2.5, 0.12, 5.6),
        cream,
        Vec3::new(0.0, 2.75, 0.0),
    );
    for x in [-1.08_f32, 1.08] {
        for z in [-2.5_f32, 0.0, 2.5] {
            part(
                BoxGeometry::new(0.09, 2.3, 0.09),
                paint,
                Vec3::new(x, 1.6, z),
            );
        }
        part(
            BoxGeometry::new(0.06, 0.5, 5.1),
            paint,
            Vec3::new(x, 0.78, 0.0),
        );
        part(
            CylinderGeometry::new(0.025, 0.025, 5.1, 8),
            brass,
            Vec3::new(x, 1.32, 0.0),
        );
    }
    part(
        BoxGeometry::new(2.25, 0.9, 0.08),
        paint,
        Vec3::new(0.0, 0.95, -2.55),
    );
    part(
        BoxGeometry::new(2.25, 0.9, 0.08),
        paint,
        Vec3::new(0.0, 0.95, 2.55),
    );
    car
}

/// Builds the tram link.
pub(super) fn build(_ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = Rail::from_curve(&track_curve(), 0.4);
    let mut scene = hill::hillside_scene();
    add_track(&mut scene, &rail);
    let car = add_car(&mut scene);

    let length = rail.length();
    let mid = rail.position(length * 0.55);
    Ok(Link {
        scene,
        ride: RideSpec::tram(8.5, EYE_HEIGHT),
        post: look::with_shafts(look::base().with_exposure(0.95), 0.2, 0.01),
        shots: vec![
            Shot::new("track", mid + Vec3::new(-14.0, 6.0, 10.0), mid + Vec3::Y).with_fov(50.0),
        ],
        marks: vec![
            RideMark {
                at: 0.12,
                name: "leaving-depot",
            },
            RideMark {
                at: 0.5,
                name: "hillside",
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
