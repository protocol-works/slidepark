//! The model hillside, to the Miniature.
//!
//! It starts as lap one: a flume over an evening hillside, trees, houses, the sun low ahead. At each
//! of three bends everything but the flume is smaller. Trees turn to sponge on wire, the bolts of
//! the flume grow as big as a head, the paint shows its brush strokes, and the sun is a paper disc
//! with a lamp behind it. More and more of what it was made with lies about in it (`clues.rs`), and the
//! land ends at the edge of the table it was built on. Whoever is building it is still at work
//! (`hands.rs`).
//!
//! The land is laid out round the ride (`land.rs`); how small things are is a matter of how far
//! along the nearest piece of the ride they stand ([`size`]).

use relic::prelude::*;

use super::super::{Bore, Link, RideMark};
use super::line::{self, Follow};
use super::trace::{Signs, Trace};
use super::trolley::Trolley;
use super::{
    BEND_IN, BEND_OUT, CORAL, LAPPED, PLATFORM, RUN_IN, TUBE, YELLOW, closed, look, piece, ride,
    style,
};
use crate::assets::TexKind;
use crate::links::meshkit::smooth;
use crate::links::rail::Rail;
use crate::links::slides::course::Course;
use crate::sea::COMMON_WGSL;
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

mod clues;
mod flume;
mod hands;
mod land;
mod models;
mod plants;
mod studio;

use land::Land;

/// The pieces of the open part between its bends, as metres and fall.
const STRAIGHTS: [(f32, f32); 4] = [(10.0, 0.55), (5.0, 0.25), (6.0, 0.30), (15.0, 0.70)];
/// Its bends: radius, degrees to the right, fall.
const BENDS: [(f32, f32, f32); 3] = [(12.0, -62.0, 0.7), (11.0, 84.0, 0.75), (10.0, -72.0, 0.6)];
/// Where each bend makes everything smaller, in metres along the open part, and by how much.
const SHRINKS: [(f32, f32, f32); 3] = [(9.0, 24.0, 0.42), (26.0, 45.0, 0.40), (49.0, 62.0, 0.42)];
/// How fast the ride is: metres along the open part, and metres per second there.
const PACE: [(f32, f32); 6] = [
    (0.0, TUBE),
    (6.0, 6.6),
    (30.0, 6.4),
    (50.0, 5.4),
    (62.0, 4.6),
    (74.0, TUBE),
];

/// How large the world is at `x` metres along the open part: `1.0` is as large as life.
fn size(x: f32) -> f32 {
    (SHRINKS.iter())
        .map(|(from, to, by)| 1.0 + (by - 1.0) * smooth(*from, *to, x))
        .product()
}

fn course() -> Vec<Vec3> {
    let mut course = Course::start(Vec3::ZERO, 0.0)
        .straight(PLATFORM.0, PLATFORM.1)
        .arc(BEND_IN.0, BEND_IN.1, BEND_IN.2);
    for (i, (long, fall)) in STRAIGHTS.into_iter().enumerate() {
        course = course.straight(long, fall);
        if let Some((radius, turn, fall)) = BENDS.get(i) {
            course = course.arc(*radius, *turn, *fall);
        }
    }
    course
        .arc(BEND_OUT.0, BEND_OUT.1, BEND_OUT.2)
        .straight(RUN_IN.0, RUN_IN.1)
        .finish()
}

/// The open part of the ride: its rail, counted from where the tube ends.
struct Open {
    rail: Rail,
    /// Where the sun hangs.
    sun: Vec3,
}

impl Open {
    fn length(&self) -> f32 {
        self.rail.length()
    }

    /// The way to the sun, as the light has it: a little higher than it hangs, so that something
    /// of it gets down between the trees.
    fn sunward(&self) -> Vec3 {
        let way = self.sun - self.rail.position(self.length() * 0.45);
        (way.with_y(0.0).normalize_or(Vec3::X) + Vec3::Y * 0.34).normalize_or(Vec3::Y)
    }
}

pub(in crate::links) fn house_to_miniature(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let rail = Rail::from_curve(&CatmullRomCurve::new(course()), 0.3);
    let length = rail.length();
    let from = PLATFORM.0 + BEND_IN.0 * BEND_IN.1.to_radians() + LAPPED;
    let to = length - RUN_IN.0 - BEND_OUT.0 * BEND_OUT.1.to_radians() - LAPPED;
    let mut scene = blank_scene(0x000000);
    closed(&mut scene, ctx, &rail, (0.0, from), CORAL, true)?;
    closed(&mut scene, ctx, &rail, (to, length), YELLOW, false)?;

    let open = piece(&rail, (from, to));
    let end = open.length();
    let (ahead, right, _) = open.level_frame(end - 3.0);
    let sun = open.position(end) + ahead * 17.0 - right * 5.0 + Vec3::Y * 6.0;
    let open = Open { rail: open, sun };
    let land = Land::new(&open);

    // The slide as it is seen from the land: painted card as well.
    let beyond: Vec<Vec3> = (0..=20)
        .map(|i| rail.position(to + 0.05 + i as f32 / 20.0 * (length - to - 0.6)))
        .collect();
    let shared = |body: &str| {
        ShaderMaterial::from_fragment(format!(
            "{COMMON_WGSL}{}{body}",
            include_str!("hillside/light.wgsl")
        ))
        .with_uniform(3, [-10.0, 0.0, 0.0, 0.0])
        .with_uniform(4, open.sunward().extend(0.0).to_array())
        .with_uniform(5, sun.extend(studio::SUN_SIZE).to_array())
        .with_uniform(6, land.edge.extend(end).to_array())
        .with_uniform(7, land.over.extend(0.0).to_array())
        .with_uniform(8, SHRINKS.map(|s| s.0).map_into4())
        .with_uniform(9, SHRINKS.map(|s| s.1).map_into4())
        .with_uniform(10, SHRINKS.map(|s| s.2).map_into4())
    };
    let brush = look::picture(&mut scene, ctx, "reel_brush.jpg", TexKind::Data)?;
    let mut nodes = Vec::new();
    let before: Vec<Vec3> = (0..=(from * 2.0) as u32)
        .map(|i| rail.position(i as f32 * 0.5))
        .collect();
    let made = Made {
        open: &open,
        before: &before,
        beyond: &beyond,
        land: &land,
        shared: &shared,
        brush,
    };
    let trees = plants::build(&mut scene, ctx, &made, &mut nodes)?;
    land::build(&mut scene, ctx, &made, &trees, &mut nodes)?;
    flume::build(&mut scene, ctx, &made, &mut nodes)?;
    models::build(&mut scene, ctx, &made, &mut nodes)?;
    studio::build(&mut scene, ctx, &made, &mut nodes)?;

    let hands = hands::Hands::new(&mut scene, ctx, &made)?;

    let rider = scene.add_group(line::RIDER, Transform::from_translation(rail.position(0.0)));
    let trolley = Trolley::new(&mut scene, ctx, (-1.0, end + 0.5))?.lit(&mut scene, 0xffd9a0, 2.4);
    let mut follow = Follow::default();
    let path = rail.clone();
    let animate: Animator = Box::new(move |scene: &mut Scene, time| {
        follow.step_rail(scene, rider, &path, from, time);
        let s = from + trolley.along(follow.x);
        let (ahead, right, up) = path.level_frame(s);
        let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(ahead, up, right));
        let place = Transform::from_translation(path.position(s)).with_rotation(turn);
        trolley.stand(scene, place);
        let at = path.position(from + follow.x + 0.9) - Vec3::Y * 0.5;
        look::colours_at(scene, at, follow.x.min(end - follow.x));
        hands.step(scene, follow.x);
        look::tell(scene, &nodes, [follow.x, size(follow.x), follow.pace, time]);
    });

    let mark = |x: f32, name| RideMark {
        at: (from + x) / length,
        name,
    };
    Ok(Link {
        ride: ride(&PACE, from, length),
        post: crate::look::base().with_exposure(1.05),
        shots: Vec::new(),
        marks: vec![
            mark(2.0, "evening"),
            mark(14.0, "bend"),
            mark(25.0, "sponge"),
            mark(40.0, "bolts"),
            mark(56.0, "paint"),
            mark(66.0, "lamp"),
            mark(74.0, "edge"),
        ],
        bore: Some(Bore {
            style: style(),
            colors: (CORAL, YELLOW),
            gaze: &[],
            open: (false, false),
            signs: Some(Signs {
                traces: (Trace::Grass, Trace::Screw),
                closed: (from, to),
            }),
        }),
        cord: None,
        carriage: Some(rider),
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(animate),
        scene,
        rail,
    })
}

/// What every part of the hillside is built with.
struct Made<'a> {
    open: &'a Open,
    /// The way the ride comes in its tube.
    before: &'a [Vec3],
    /// The way it goes on in its tube.
    beyond: &'a [Vec3],
    land: &'a Land,
    /// A shader from its fragment stage, knowing the light and the sizes.
    shared: &'a dyn Fn(&str) -> ShaderMaterial,
    /// Strokes of a brush.
    brush: TextureId,
}

/// Adds a mesh laid out in the scene's own axes.
fn put(scene: &mut Scene, mesh: MeshData, look: ShaderMaterial, name: &str) -> NodeId {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), look)
            .with_name(name)
            .with_cast_shadow(false)
            .with_pickable(false),
    )
}

/// Three numbers for a uniform of four.
trait IntoFour {
    fn map_into4(self) -> [f32; 4];
}

impl IntoFour for [f32; 3] {
    fn map_into4(self) -> [f32; 4] {
        [self[0], self[1], self[2], 0.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_smaller_after_each_bend() {
        assert_eq!(size(0.0), 1.0);
        let after = SHRINKS.map(|(_, to, _)| size(to));
        assert!(after[0] < 0.5 && after[1] < 0.2 && after[2] < 0.08);
        for i in 0..80 {
            assert!(size(i as f32 + 1.0) <= size(i as f32));
        }
    }
}
