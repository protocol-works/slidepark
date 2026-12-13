//! The three waterslides. Each is a hand-laid curve down the hillside with its own character,
//! handed to the tube builder.
//!
//! 1. Observatory to greenhouse: out of the drum, a drop into a helix round a tower, and a
//!    last open plunge onto the glasshouse roof. Teal, turning coral below the helix.
//! 2. Greenhouse to cinema: long banked S-bends through the trees. Teal.
//! 3. Cinema to depot: a corkscrew, then the fast straight run down into the valley. Coral.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

use relic::prelude::*;

use super::hill::{self, GOLDEN, KeepClear};
use super::rail::{Gaze, Rail, RideSpec};
use super::tube::{Form, Section, TubeStyle, Wear, add_far_tube, add_tube};
use super::{Link, RideMark};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// Faded teal and coral gelcoat, sRGB.
const TEAL: u32 = 0x45ae9c;
const CORAL: u32 = 0xea7550;

/// A stretch of a slide, in fractions of its length, built in a particular way.
type Stretch = (f32, f32, Form);

/// What distinguishes one slide from another.
struct Slide {
    /// The centreline, top to bottom.
    points: fn() -> Vec<Vec3>,
    /// Colour by fraction of the length.
    color: fn(f32) -> u32,
    /// Open and cracked stretches; everything else is closed.
    stretches: &'static [Stretch],
    /// Stretches (fractions) with no towers under them: the helix hangs off its mast.
    no_towers: &'static [(f32, f32)],
    /// Scripted glances.
    gaze: &'static [Gaze],
    /// Playthrough screenshots.
    marks: &'static [RideMark],
    /// How its tube has aged.
    look: TubeLook,
}

/// The parts of a [`TubeStyle`] that differ from slide to slide.
struct TubeLook {
    wear: Wear,
    glow: f32,
    glow_warmth: f32,
    litter: f32,
    patches: f32,
}

/// Points on a helix about the vertical through `center` (`x`, `z`): from `from` to `to`
/// radians (the angle of the position seen from the centre), descending from `y0` to `y1`.
fn helix(center: (f32, f32), radius: f32, from: f32, to: f32, y0: f32, y1: f32) -> Vec<Vec3> {
    let steps = ((to - from).abs() / (PI / 6.0)).ceil() as u32;
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = from + (to - from) * t;
            Vec3::new(
                center.0 + radius * a.cos(),
                y0 + (y1 - y0) * t,
                center.1 + radius * a.sin(),
            )
        })
        .collect()
}

fn observatory_points() -> Vec<Vec3> {
    let mut p = vec![
        Vec3::new(0.5, 65.2, 3.0),
        Vec3::new(2.6, 65.1, 11.2),
        Vec3::new(6.4, 63.8, 20.0),
    ];
    // One and a quarter turns round the mast, entered heading south on its west side.
    p.extend(helix((17.0, 29.0), 7.0, PI, -1.5 * PI, 61.6, 54.6));
    p.extend([
        Vec3::new(24.6, 53.5, 37.4),
        Vec3::new(30.6, 51.7, 42.6),
        Vec3::new(33.8, 49.6, 47.6),
        Vec3::new(34.0, 48.1, 52.0),
        Vec3::new(34.0, 47.7, 58.5),
    ]);
    p
}

fn greenhouse_points() -> Vec<Vec3> {
    vec![
        Vec3::new(23.0, 45.6, 65.0),
        Vec3::new(13.0, 45.5, 65.0),
        Vec3::new(1.0, 44.9, 66.5),
        Vec3::new(-10.0, 43.7, 71.5),
        Vec3::new(-17.0, 42.3, 79.0),
        Vec3::new(-13.5, 40.7, 86.5),
        Vec3::new(-6.5, 39.1, 91.0),
        Vec3::new(-6.0, 37.4, 97.0),
        Vec3::new(-14.5, 35.2, 100.0),
        Vec3::new(-21.2, 32.9, 103.5),
        Vec3::new(-22.0, 30.6, 109.0),
        Vec3::new(-22.0, 30.0, 116.5),
    ]
}

fn cinema_points() -> Vec<Vec3> {
    let mut p = vec![
        Vec3::new(-19.0, 29.5, 120.0),
        Vec3::new(-9.0, 29.4, 120.0),
        Vec3::new(-1.0, 28.6, 122.0),
        Vec3::new(5.5, 27.3, 128.0),
        Vec3::new(10.2, 26.2, 136.0),
    ];
    // The corkscrew: entered heading east at its north point, left heading south at its east.
    p.extend(helix((16.0, 146.0), 6.0, -FRAC_PI_2, TAU, 25.4, 20.1));
    p.extend([
        Vec3::new(22.6, 18.6, 152.0),
        Vec3::new(25.0, 16.5, 160.0),
        Vec3::new(28.0, 14.3, 169.0),
        Vec3::new(29.8, 12.0, 176.0),
        Vec3::new(30.0, 10.3, 181.0),
        Vec3::new(30.0, 9.4, 189.0),
    ]);
    p
}

/// A glance: at `at` along the ride, look `yaw` left and `pitch` up.
const fn glance(at: f32, yaw: f32, pitch: f32) -> Gaze {
    Gaze { at, yaw, pitch }
}

const fn mark(at: f32, name: &'static str) -> RideMark {
    RideMark { at, name }
}

const SLIDES: [Slide; 3] = [
    // The newest of the three and the best kept: out of the dome into an open drop, half way
    // round the helix under the sky, and an open plunge where the teal gives way to coral.
    Slide {
        points: observatory_points,
        color: |t| if t < 0.79 { TEAL } else { CORAL },
        stretches: &[
            (0.09, 0.2, Form::Open),
            (0.3, 0.5, Form::Open),
            (0.58, 0.61, Form::Cracked),
            (0.7, 0.93, Form::Open),
        ],
        no_towers: &[(0.2, 0.72)],
        gaze: &[
            glance(0.07, 0.0, 0.0),
            glance(0.13, -0.25, 0.08),
            glance(0.21, 0.0, 0.0),
            glance(0.3, 0.0, 0.0),
            glance(0.4, 0.3, 0.06),
            glance(0.5, 0.0, 0.0),
            glance(0.7, 0.0, 0.0),
            glance(0.77, -0.1, 0.1),
            glance(0.93, 0.0, 0.0),
        ],
        marks: &[
            mark(0.125, "first-drop"),
            mark(0.4, "helix"),
            mark(0.765, "open-plunge"),
        ],
        look: TubeLook {
            wear: Wear::Clean,
            glow: 0.42,
            glow_warmth: 0.2,
            litter: 0.6,
            patches: 0.0,
        },
    },
    // The one that runs across the evening sun: its west wall glows, the towers' shadows
    // sweep over it, and where panels have gone the light comes in as hard beams.
    Slide {
        points: greenhouse_points,
        color: |_| TEAL,
        stretches: &[
            (0.25, 0.3, Form::Cracked),
            (0.42, 0.68, Form::Open),
            (0.76, 0.79, Form::Cracked),
        ],
        no_towers: &[],
        gaze: &[
            glance(0.4, 0.0, 0.0),
            glance(0.52, -0.15, 0.1),
            glance(0.68, 0.0, 0.0),
        ],
        marks: &[
            mark(0.13, "sun-through-the-wall"),
            mark(0.235, "broken-panels"),
            mark(0.53, "open-flume"),
        ],
        look: TubeLook {
            wear: Wear::Worn,
            glow: 1.1,
            glow_warmth: 0.75,
            litter: 1.0,
            patches: 0.0,
        },
    },
    // The oldest: crazed coral gelcoat patched with riveted plates through the corkscrew, and
    // most of the run down to the valley open to the sky.
    Slide {
        points: cinema_points,
        color: |_| CORAL,
        stretches: &[
            (0.08, 0.2, Form::Open),
            (0.4, 0.43, Form::Cracked),
            (0.64, 0.94, Form::Open),
        ],
        no_towers: &[(0.24, 0.62)],
        gaze: &[
            glance(0.07, 0.0, 0.0),
            glance(0.13, 0.15, 0.08),
            glance(0.21, 0.0, 0.0),
            glance(0.64, 0.0, 0.0),
            glance(0.76, 0.06, 0.12),
            glance(0.94, 0.0, 0.0),
        ],
        marks: &[
            mark(0.13, "out-of-the-cinema"),
            mark(0.375, "corkscrew"),
            mark(0.77, "valley-run"),
        ],
        look: TubeLook {
            wear: Wear::Derelict,
            glow: 0.38,
            glow_warmth: 0.3,
            litter: 1.7,
            patches: 0.5,
        },
    },
];

/// The rails of the three slides, in route order.
pub(super) fn rails() -> &'static [Rail; 3] {
    static RAILS: LazyLock<[Rail; 3]> = LazyLock::new(|| {
        SLIDES
            .each_ref()
            .map(|slide| Rail::from_curve(&CatmullRomCurve::new((slide.points)()), 0.3))
    });
    &RAILS
}

/// The section plan of slide `index` for a rail of `length`.
fn plan(index: usize, length: f32) -> impl Fn(usize, f32) -> Section {
    let slide = &SLIDES[index];
    move |_, mid| {
        let t = mid / length;
        let form = slide
            .stretches
            .iter()
            .find(|(a, b, _)| t >= *a && t < *b)
            .map_or(Form::Closed, |s| s.2);
        Section {
            color: (slide.color)(t),
            form,
        }
    }
}

/// The style of slide `index`.
fn style(index: usize) -> TubeStyle {
    let look = &SLIDES[index].look;
    TubeStyle {
        sun_dir: GOLDEN.sun_dir,
        wear: look.wear,
        glow: look.glow,
        glow_warmth: look.glow_warmth,
        litter: look.litter,
        patches: look.patches,
        ..TubeStyle::default()
    }
}

/// Adds every slide except `hero` as seen from outside, with all their towers.
pub(super) fn add_slides_from_outside(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hero: Option<usize>,
) -> BuildResult<()> {
    let rails = rails();
    let all: Vec<&[Vec3]> = rails.iter().map(Rail::points).collect();
    for (i, rail) in rails.iter().enumerate() {
        let length = rail.length();
        let style = style(i);
        if hero != Some(i) {
            add_far_tube(scene, ctx, rail, &style, &plan(i, length))?;
        }
        let skip: Vec<(f32, f32)> = SLIDES[i]
            .no_towers
            .iter()
            .map(|(a, b)| (a * length, b * length))
            .collect();
        hill::add_towers(
            scene,
            ctx,
            rail.points(),
            rail.spacing(),
            7.2,
            style.radius,
            (style.sleeve + 2.5, length - style.sleeve - 1.0),
            &skip,
            &all,
        )?;
        // The helix hangs from arms off a central mast instead.
        for (a, b) in &skip {
            hill::add_mast(scene, ctx, rail, (*a, *b), style.radius)?;
        }
    }
    Ok(())
}

fn build_slide(ctx: &mut BuildCtx<'_>, index: usize) -> BuildResult<Link> {
    let slide = &SLIDES[index];
    let rails = rails();
    let rail = rails[index].clone();
    let length = rail.length();
    let style = style(index);
    let sunward = Vec3::new(GOLDEN.sun_dir.x, 0.0, GOLDEN.sun_dir.z).normalize_or(Vec3::Z);
    let above_ground = |p: Vec3, by: f32| Vec3::new(p.x, p.y.max(hill::ground(p.x, p.z) + by), p.z);
    // Review cameras: the slide on the hillside, the mouth of the tube, and views from inside.
    let at = |t: f32| rail.position(length * t);
    let side = |t: f32| rail.frame(length * t).1;
    let open = slide
        .stretches
        .iter()
        .rev()
        .find(|s| s.2 == Form::Open)
        .map_or(0.5, |s| (s.0 + s.1) * 0.5);
    let closed = slide.marks[0].at + 0.04;
    let shots = vec![
        // From the sunward side, so the slide is lit from behind the camera.
        Shot::new(
            "hillside",
            above_ground(at(0.5) + sunward * 34.0 + Vec3::Y * 3.0, 3.2),
            at(0.5) + Vec3::Y * 2.0,
        )
        .with_fov(50.0),
        Shot::new(
            "mouth",
            at(0.0) + side(0.06) * 7.5 + Vec3::new(0.0, 0.8, 5.0) + rail.tangent(0.0) * 6.0,
            at(0.16),
        )
        .with_fov(55.0),
        Shot::new(
            "inside",
            at(closed) - Vec3::Y * 0.3,
            at(closed) + rail.tangent(length * closed) * 5.0 - Vec3::Y * 0.3,
        )
        .with_fov(80.0),
        Shot::new(
            "flume",
            at(open - 0.03) - Vec3::Y * 0.1,
            at(open + 0.03) - Vec3::Y * 0.4,
        )
        .with_fov(78.0),
        Shot::new(
            "towers",
            above_ground(at(open) - side(open) * 9.0 - Vec3::Y * 3.2, 1.5),
            at(open + 0.05) + Vec3::Y * 0.5,
        )
        .with_fov(60.0),
    ];
    let views: Vec<(Vec3, Vec3)> = shots.iter().map(|s| (s.eye, s.target)).collect();
    let all: Vec<&[Vec3]> = rails.iter().map(Rail::points).collect();
    let mut scene = hill::hillside_scene(
        ctx,
        &GOLDEN,
        &KeepClear {
            tubes: &all,
            views: &views,
        },
    )?;
    super::tram::add_track(&mut scene, ctx)?;
    add_slides_from_outside(&mut scene, ctx, Some(index))?;
    add_tube(&mut scene, ctx, &rail, &style, &plan(index, length))?;

    Ok(Link {
        scene,
        rail,
        ride: RideSpec::slide(style.radius).with_gaze(slide.gaze),
        post: slide_look(),
        shots,
        marks: slide.marks.to_vec(),
        carriage: None,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: None,
    })
}

/// The grade of the slide rides: light shafts through the trees and a little glow.
fn slide_look() -> PostProcessConfig {
    hill::outdoor_look(0.82, 0.07)
}

/// Observatory to greenhouse: teal, turning coral below the helix.
pub(super) fn observatory_to_greenhouse(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 0)
}

/// Greenhouse to cinema: teal S-bends through the trees.
pub(super) fn greenhouse_to_cinema(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 1)
}

/// Cinema to depot: the coral corkscrew and the run into the valley.
pub(super) fn cinema_to_depot(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::hill::{CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};

    #[test]
    fn every_slide_descends_and_clears_the_ground() {
        for rail in rails() {
            let points = rail.points();
            assert!(points[0].y > points[points.len() - 1].y + 12.0);
            for pair in points.windows(2) {
                assert!(
                    pair[1].y <= pair[0].y + 0.02,
                    "the tube climbs at {}",
                    pair[0]
                );
            }
            // Outside the sleeves the tube never dips into the hillside.
            for p in &points[30..points.len() - 30] {
                assert!(
                    p.y - hill::ground(p.x, p.z) > 1.5,
                    "tube too close to the ground at {p}: {}",
                    hill::ground(p.x, p.z)
                );
            }
        }
    }

    #[test]
    fn slides_leave_and_enter_the_right_buildings() {
        let sites = [OBSERVATORY, GREENHOUSE, CINEMA, DEPOT];
        for (i, rail) in rails().iter().enumerate() {
            let (start, end) = (rail.position(0.0), rail.position(rail.length()));
            let flat = |a: Vec3, b: Vec3| Vec2::new(a.x - b.x, a.z - b.z).length();
            assert!(flat(start, sites[i]) < 12.0, "slide {i} starts at {start}");
            assert!(flat(end, sites[i + 1]) < 12.0, "slide {i} ends at {end}");
            assert!(start.y > sites[i].y + 2.0 && end.y > sites[i + 1].y + 2.0);
        }
    }

    #[test]
    fn lengths_of_the_same_tube_never_touch() {
        for rail in rails() {
            let points = rail.points();
            for (i, p) in points.iter().enumerate().step_by(5) {
                for q in points.iter().skip(i + 40).step_by(5) {
                    assert!((*p - *q).length() > 2.3, "the tube crosses itself near {p}");
                }
            }
        }
    }
}
