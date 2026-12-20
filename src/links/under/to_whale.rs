//! The ride to Phase Two, across a beach at the bottom of the sea (see `seabed.rs`): rows of
//! parasols up the slope on the left, a lamplit pier in the hollow on the right, and something
//! large going by ahead.

mod drowned;
mod passing;
mod pier;

use relic::prelude::*;

use self::drowned::Water;
use super::super::Link;
use super::super::rail::Rail;
use super::make::Make;
use super::to_cistern::stretch::{Stretch, skin};
use super::{Ride, SICKLY, build, seabed};
use crate::assets::{TexKind, register};
use crate::interact::kit::find;
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Where the trough has no roof, as fractions of the ride.
const OPEN: (f32, f32) = (0.3483, 0.6544);
/// A node that goes with the rider, by which what is round a ride knows where that is.
const RIDER: &str = "rider";

/// From the hall to the building site.
pub(in crate::links) fn hall_to_whale(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| {
                c.arc(9.0, -120.0, 3.0)
                    .straight(38.0, 2.8)
                    .arc(9.0, 160.0, 4.0)
            },
            // Yellow at the mouth, as every mouth of the hall is; then it has been in the sea for
            // as long as the beach has; and by the end it is the building site's.
            color: |_| SICKLY,
            made: &[
                ((0.1742, 0.7072), Make::Drowned),
                ((0.7072, 0.945), Make::Boards),
            ],
            marks: &[
                (0.1847, "something-large"),
                (OPEN.0 + 0.021, "further-in"),
                (0.723, "boards"),
            ],
            open: Some(OPEN),
            glazed: None,
            dress: Some(dress),
        },
    )?;
    link.carriage = find(&link.scene, RIDER).first().copied();
    Ok(link)
}

fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let length = rail.length();
    let beach = seabed::add_beach(scene, ctx, rail, (OPEN.0 * length, OPEN.1 * length))?;
    let stretch = Stretch::find(rail)?;
    let water = Water {
        sea: beach.water,
        stretch,
    };
    let mut map = |file: &str, kind| -> BuildResult<TextureId> {
        Ok(register(scene, &ctx.assets.texture(file, kind)?))
    };
    let timber = map("whale/plank_albedo.jpg", TexKind::Color)?;
    let paint = map("links/tube_paint_albedo.jpg", TexKind::Color)?;
    let canvas = map("links/beach_canvas_albedo.jpg", TexKind::Color)?;
    let hide = (
        map("links/first_whale_albedo.jpg", TexKind::Color)?,
        map("links/first_skin_height.jpg", TexKind::Data)?,
    );
    let web = map("whale/webbing.jpg", TexKind::Color)?;

    let place = stretch.place(stretch.origin.y);
    pier::build(scene, &water, [timber, paint, canvas], &|x, z| {
        let p = place.transform_point3(Vec3::new(x, 0.0, z));
        beach.ground.height(p.x, p.z) - stretch.origin.y
    });
    let whale = passing::build(scene, &water, hide, web, skin(&beach.sand, 0.012));

    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let adrift = beach.adrift;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let at = scene
            .transform_mut(rider)
            .map_or(Vec3::ZERO, |t| t.position);
        whale.swim(scene, stretch.along(at));
        for thing in &adrift {
            thing.sway(scene, time);
        }
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;

    /// She goes by above the parasols and under the surface, and never near the trough or the
    /// lamps of the pier.
    #[test]
    fn the_whale_keeps_its_distance() {
        let mut assets = Assets::new();
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut link = hall_to_whale(&mut ctx).expect("the ride builds");
        let rider = link.carriage.expect("it knows the rider");
        let whale = find(&link.scene, "whale-going-by")[0];
        let line: Vec<Vec3> = (0..=link.rail.length() as u32)
            .map(|s| link.rail.position(s as f32))
            .collect();
        let stretch = Stretch::find(&link.rail).expect("there is a straight");
        let lamps: Vec<Vec3> = (0..pier::LAMPS.2)
            .map(|k| pier::LAMPS.0 + pier::LAMPS.1 * k as f32)
            .map(|x| Vec3::new(x, pier::LIGHT.0, pier::LIGHT.1))
            .map(|p| stretch.place(stretch.origin.y).transform_point3(p))
            .collect();
        // Her body and her fins as she lies still; her stroke lifts no more than a metre of her.
        let skin: Vec<Vec3> = (crate::links::whale::whole(&passing::MAKE).vertices.iter())
            .step_by(11)
            .map(|v| Vec3::from(v.pos))
            .collect();
        let animate = link.animate.as_mut().expect("it moves");
        for at in line.iter().step_by(3) {
            if let Some(t) = link.scene.transform_mut(rider) {
                t.position = *at;
            }
            animate(&mut link.scene, 1.0);
            let t = *link.scene.transform_mut(whale).expect("it is there");
            for body in skin.iter().map(|p| t.position + t.rotation * *p) {
                for p in line.iter().chain(&lamps) {
                    let off = body.distance(*p);
                    assert!(off > 2.6, "{off} m from {p}");
                }
            }
        }
    }
}
