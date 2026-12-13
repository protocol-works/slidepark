//! The three waterslides. Each is a curve down the hillside handed to the tube builder.

use relic::prelude::*;

use super::hill::{self, CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};
use super::rail::{Rail, RideSpec};
use super::tube::{TubeStyle, add_tube};
use super::{Link, RideMark};
use crate::look;
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// What distinguishes one slide from another.
struct SlideSpec {
    /// Building the slide leaves, in hill space.
    from: Vec3,
    /// Building it arrives at.
    to: Vec3,
    /// Sideways swing of the S-bends in metres; the sign picks the first bend's side.
    bend: f32,
    /// Number of half-bends between the buildings.
    waves: f32,
    /// The two section colours.
    colors: [u32; 2],
}

/// The centreline of a slide: level and straight through each wall, then S-bends that stay
/// above the ground and only ever descend.
fn slide_curve(spec: &SlideSpec) -> CatmullRomCurve<Vec3> {
    let (a, b) = (hill::on_ground(spec.from), hill::on_ground(spec.to));
    let along = Vec3::new(b.x - a.x, 0.0, b.z - a.z).normalize_or(Vec3::Z);
    let side = along.cross(Vec3::Y);
    let (start, end) = (a + along * 5.0, b - along * 9.0);
    // Plan positions first, then heights from the bottom up so the tube clears the ground
    // everywhere and still never climbs.
    const STEPS: usize = 9;
    let mut points = vec![start, start + along * 7.0];
    for i in 1..STEPS {
        let t = i as f32 / STEPS as f32;
        let swing = (t * std::f32::consts::PI * spec.waves).sin()
            * spec.bend
            * (t * (1.0 - t) * 4.0).sqrt();
        points.push((start + along * 7.0).lerp(end - along * 7.0, t) + side * swing);
    }
    points.push(end - along * 7.0);
    points.push(end);
    let mut floor = f32::MIN;
    for p in points.iter_mut().rev() {
        p.y = (hill::ground(p.x, p.z) + 3.2).max(floor + 0.35);
        floor = p.y;
    }
    CatmullRomCurve::new(points)
}

fn build_slide(spec: &SlideSpec) -> BuildResult<Link> {
    let rail = Rail::from_curve(&slide_curve(spec), 0.3);
    let mut scene = hill::hillside_scene();
    let style = TubeStyle {
        colors: spec.colors,
        ..TubeStyle::default()
    };
    let tube = add_tube(&mut scene, &rail, &style);
    hill::add_supports(
        &mut scene,
        rail.points(),
        rail.spacing(),
        9.0,
        style.radius + 0.1,
    );

    let length = rail.length();
    let mid = rail.position(length * 0.5);
    let side = rail.frame(length * 0.5).1;
    let shots = vec![
        Shot::new("vista", mid + side * 26.0 + Vec3::Y * 9.0, mid).with_fov(48.0),
        Shot::new(
            "inside",
            rail.position(length * 0.4) - Vec3::Y * 0.3,
            rail.position(length * 0.4 + 5.0),
        ),
    ];

    // The water runs downhill: scroll its texture along the tube.
    let water = tube.water;
    let animate = Box::new(move |scene: &mut Scene, time: f32| {
        for node in &water {
            if let Some(material) = scene.material_mut(*node) {
                material.uv_offset = [0.0, -(time * 0.9).fract()];
            }
        }
    });

    Ok(Link {
        scene,
        rail,
        ride: RideSpec::slide(style.radius),
        post: look::with_shafts(look::base().with_exposure(0.95), 0.25, 0.012),
        shots,
        marks: vec![
            RideMark {
                at: 0.22,
                name: "drop",
            },
            RideMark {
                at: 0.5,
                name: "bend",
            },
            RideMark {
                at: 0.8,
                name: "run-in",
            },
        ],
        carriage: None,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(animate),
    })
}

/// Observatory to greenhouse: teal and coral.
pub(super) fn observatory_to_greenhouse(_ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(&SlideSpec {
        from: OBSERVATORY,
        to: GREENHOUSE,
        bend: 11.0,
        waves: 2.0,
        colors: [0x3aa99c, 0xe07a5f],
    })
}

/// Greenhouse to cinema: coral and cream.
pub(super) fn greenhouse_to_cinema(_ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(&SlideSpec {
        from: GREENHOUSE,
        to: CINEMA,
        bend: -13.0,
        waves: 3.0,
        colors: [0xe07a5f, 0xe9d8b4],
    })
}

/// Cinema to depot: teal and faded yellow.
pub(super) fn cinema_to_depot(_ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(&SlideSpec {
        from: CINEMA,
        to: DEPOT,
        bend: 9.0,
        waves: 2.0,
        colors: [0x2f8f96, 0xd9b44a],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_slide_descends_and_clears_the_ground() {
        for (from, to, bend, waves) in [
            (OBSERVATORY, GREENHOUSE, 11.0, 2.0),
            (GREENHOUSE, CINEMA, -13.0, 3.0),
            (CINEMA, DEPOT, 9.0, 2.0),
        ] {
            let spec = SlideSpec {
                from,
                to,
                bend,
                waves,
                colors: [0, 0],
            };
            let rail = Rail::from_curve(&slide_curve(&spec), 0.3);
            let points = rail.points();
            assert!(points[0].y > points[points.len() - 1].y + 8.0);
            // Outside the sleeves the tube never dips into the hillside.
            for p in &points[30..points.len() - 30] {
                assert!(
                    p.y - hill::ground(p.x, p.z) > 1.2,
                    "tube underground at {p}"
                );
            }
        }
    }
}
