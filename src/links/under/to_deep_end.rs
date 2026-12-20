//! The ride to the Deep End. Half way, the trough runs level down the middle of a swimming bath
//! that turns over about it: the rule of the room it leads to.

mod bath;
mod film;
mod fittings;
mod shell;

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use self::bath::{AIR, Bath};
use super::super::Link;
use super::super::meshkit::smooth;
use super::super::rail::Rail;
use super::make::Make;
use super::to_cistern::stretch::Stretch;
use super::{Ride, SICKLY, build};
use crate::interact::kit::find;
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Where the trough has no roof, as fractions of the ride.
const OPEN: (f32, f32) = (0.3093, 0.6867);
/// A node that goes with the rider, by which the bath knows where that is.
const RIDER: &str = "rider";

/// From the hall to the Deep End.
pub(in crate::links) fn hall_to_deep_end(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| {
                c.arc(9.0, -120.0, 3.6)
                    .straight(54.0, 1.3)
                    .arc(9.0, 160.0, 4.4)
            },
            // Yellow at the mouth, as every mouth of the hall is, then glazed, as the baths are.
            color: |_| SICKLY,
            made: &[
                ((0.1573, OPEN.0), Make::Glazed),
                ((OPEN.1, 0.95), Make::Glazed),
            ],
            marks: &[
                (0.1677, "under-glass"),
                (OPEN.0 + 0.0314, "further-in"),
                (0.5347, "over-the-water"),
                (0.7024, "someone-swimming"),
            ],
            open: Some(OPEN),
            glazed: None,
            dress: Some(dress),
        },
    )?;
    link.carriage = find(&link.scene, RIDER).first().copied();
    Ok(link)
}

/// How far the bath has turned when the rider is `x` metres along it, `length` metres long: the
/// pool under the trough, then on the rider's left, then overhead.
fn turned(x: f32, length: f32) -> f32 {
    let at = x / length;
    FRAC_PI_2 * (smooth(0.17, 0.43, at) + smooth(0.53, 0.8, at))
}

fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let stretch = Stretch::find(rail)?;
    let length = stretch.length();
    let bath = Bath::new(scene, rail, &stretch);
    bath::build(scene, ctx, &bath)?;
    let lamps = fittings::build(
        scene,
        ctx,
        &bath,
        rail,
        (OPEN.0 * rail.length(), OPEN.1 * rail.length()),
    )?;
    let lights = bath::light(scene, &bath, &lamps);
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));

    let right = stretch.along.cross(Vec3::Y);
    Ok(Some(Box::new(move |scene: &mut Scene, _| {
        let at = scene
            .transform_mut(rider)
            .map_or(Vec3::ZERO, |t| t.position);
        let aside = (at - stretch.origin).dot(right).abs();
        // The end of the ride runs back beside the bath, out of sight of it.
        let x = if aside < 6.0 {
            stretch.along(at)
        } else {
            length
        };
        let turn = turned(x, length);
        bath.turn(scene, turn);
        lights.turn(scene, &bath, turn);
        // The light stands in the roof, so the level it comes from goes round with it.
        let (high, low) = (0xa9c6be, 0x5f9c92);
        let up = 0.5 - 0.5 * (turn.min(PI)).cos();
        let mix = |a: u32, b: u32| {
            let part = |s: u32| {
                let (a, b) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32);
                ((a + (b - a) * up) as u32) << s
            };
            part(16) | part(8) | part(0)
        };
        scene.hemisphere_light = Some(HemisphereLight::new(mix(low, high), mix(high, low), 0.62));
        let inside =
            smooth(-8.0, 3.0, x) * smooth(length + 6.0, length - 3.0, x) * smooth(6.0, 1.0, aside);
        scene.fog = (inside > 0.02).then(|| Fog::new(AIR, 7.0 / inside, 120.0 / inside));
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;

    #[test]
    fn the_bath_turns_over_once_and_never_back() {
        let length = 54.0;
        assert_eq!(turned(0.0, length), 0.0);
        assert!((turned(length * 0.48, length) - FRAC_PI_2).abs() < 1e-5);
        assert!((turned(length, length) - PI).abs() < 1e-5);
        let steps: Vec<f32> = (0..=540).map(|i| turned(i as f32 * 0.1, length)).collect();
        assert!(steps.windows(2).all(|w| w[1] >= w[0]));
        // At the pace of the ride, no more than a head turns without hurry.
        let most = steps.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        assert!(most / 0.1 * 5.0 < 1.0, "{most}");
    }

    /// However far the bath has turned, nothing of it comes into the trough: every triangle that
    /// goes round stays further from the axis than the tube is wide.
    #[test]
    fn nothing_of_the_bath_sweeps_the_trough() {
        let mut assets = Assets::new();
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let link = hall_to_deep_end(&mut ctx).expect("the ride builds");
        let stretch = Stretch::find(&link.rail).expect("it has a straight");
        let axis = (link.rail.position(stretch.to) - stretch.origin).normalize();
        let across = axis.cross(Vec3::Y).normalize();
        let up = across.cross(axis);
        let mut checked = 0;
        for mesh in link.scene.meshes() {
            let Some(node) = link.scene.graph().node(mesh.node) else {
                continue;
            };
            if !node.name.starts_with("outside-bath") {
                continue;
            }
            checked += 1;
            let shape = mesh.geometry.to_mesh_data();
            let flat: Vec<Vec2> = shape
                .vertices
                .iter()
                .map(|v| Vec3::from(v.pos) - stretch.origin)
                .map(|p| Vec2::new(p.dot(across), p.dot(up)))
                .collect();
            for tri in shape.indices.as_chunks::<3>().0 {
                let t = tri.map(|i| flat[usize::from(i)]);
                let near = [(0, 1), (1, 2), (2, 0)]
                    .into_iter()
                    .map(|(i, j)| {
                        let side = t[j] - t[i];
                        let k = (-t[i].dot(side) / side.length_squared().max(1e-9)).clamp(0.0, 1.0);
                        (t[i] + side * k).length()
                    })
                    .fold(f32::MAX, f32::min);
                let turns = [(0, 1), (1, 2), (2, 0)].map(|(i, j)| t[i].perp_dot(t[j]));
                let round = turns.iter().all(|s| *s > 1e-6) || turns.iter().all(|s| *s < -1e-6);
                assert!(
                    near > 1.0 && !round,
                    "{}: {near} m from the axis",
                    node.name
                );
            }
        }
        assert!(checked > 12, "only {checked} meshes turn");
    }
}
