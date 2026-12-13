//! The three waterslides. Each is a course laid out down the hillside with its own character
//! (`slides/course.rs`), handed to the tube builder and stood on its steelwork
//! (`slides/structure.rs`, `hill/lattice.rs`).
//!
//! 1. Observatory to greenhouse: over the edge of the summit with the whole park below, a
//!    helix hung from a mast high over the slope, and a plunge at the glasshouse roof. Teal,
//!    turning coral where the tube closes for the roof.
//! 2. Greenhouse to cinema: out of the west gable, back along the glass roof, long banked
//!    bends across the hill and a hook round the back of the cinema. Teal.
//! 3. Cinema to depot: a wide sweep over the meadow looking back at the cinema, then the fast
//!    run down the valley at the depot's roof. Coral.
//!
//! Distances along a slide are in metres from its top.

mod course;
pub(super) mod structure;

use std::sync::LazyLock;

use relic::prelude::*;

use super::hill::{self, CINEMA, DEPOT, GOLDEN, GREENHOUSE, KeepClear, OBSERVATORY};
use super::rail::{Gaze, Rail, RideSpec};
use super::tube::{Form, Section, TubeStyle, Wear, add_far_tube, add_tube, sections};
use super::{Link, RideMark};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};
use structure::{Frames, Trestles};

/// Faded teal and coral gelcoat, sRGB.
const TEAL: u32 = 0x45ae9c;
const CORAL: u32 = 0xea7550;

/// The flumes are banked for a rider at this speed (metres per second), up to this angle.
const BANK_SPEED: f32 = 7.5;
const BANK_LIMIT: f32 = 0.7;

/// A review camera: name, eye, target (hill space) and vertical field of view in degrees.
type View = (&'static str, [f32; 3], [f32; 3], f32);

/// What distinguishes one slide from another.
struct Slide {
    /// The centreline, top to bottom.
    points: fn() -> Vec<Vec3>,
    /// Colour by distance.
    color: fn(f32) -> u32,
    /// Open and cracked stretches; everything else is closed.
    stretches: &'static [(f32, f32, Form)],
    /// The stretch that hangs from a mast instead of standing on towers, if any.
    hung: Option<(f32, f32)>,
    /// Catwalks: from, to, and the side (`1.0` right, `-1.0` left).
    catwalks: &'static [(f32, f32, f32)],
    /// Scripted glances: distance, radians to the left, radians up.
    gaze: &'static [(f32, f32, f32)],
    /// Playthrough screenshots.
    marks: &'static [(f32, &'static str)],
    /// Review cameras.
    views: &'static [View],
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

const SLIDES: [Slide; 3] = [
    // The newest of the three and the best kept. Open from the drum to the glasshouse roof:
    // there is the whole park to look at.
    Slide {
        points: course::observatory,
        color: |s| if s < 110.0 { TEAL } else { CORAL },
        stretches: &[(8.0, 110.0, Form::Open)],
        hung: Some((37.5, 89.0)),
        catwalks: &[(8.0, 22.0, -1.0)],
        gaze: &[
            (6.0, 0.0, 0.0),
            (13.5, 0.05, -0.12),
            (26.0, 0.0, -0.1),
            (38.0, 0.1, -0.05),
            (71.5, 0.15, 0.0),
            (86.0, 0.0, -0.05),
            (99.0, -0.2, -0.1),
            (110.0, 0.0, 0.0),
        ],
        marks: &[
            (13.5, "over-the-edge"),
            (71.5, "helix-over-the-valley"),
            (99.0, "glasshouse-ahead"),
        ],
        views: &[
            ("hillside", [-42.0, 62.0, 66.0], [10.0, 54.0, 36.0], 46.0),
            ("mast", [-4.0, 51.5, 50.0], [11.0, 58.0, 34.0], 62.0),
            (
                "under-the-drop",
                [27.0, 54.0, 25.0],
                [12.0, 61.5, 22.0],
                66.0,
            ),
        ],
        look: TubeLook {
            wear: Wear::Clean,
            glow: 0.42,
            glow_warmth: 0.2,
            litter: 0.6,
            patches: 0.0,
        },
    },
    // The one that runs across the evening sun, high over the meadow.
    Slide {
        points: course::greenhouse,
        color: |_| TEAL,
        stretches: &[
            (8.0, 50.0, Form::Open),
            (57.0, 59.5, Form::Cracked),
            (64.0, 164.0, Form::Open),
        ],
        hung: None,
        catwalks: &[(35.0, 49.0, 1.0)],
        gaze: &[
            (8.0, 0.0, 0.0),
            (20.0, 0.3, -0.05),
            (31.0, 0.45, 0.0),
            (44.0, 0.4, 0.0),
            (52.0, 0.0, 0.0),
            (66.0, 0.0, -0.05),
            (78.0, 0.15, -0.05),
            (94.0, -0.3, 0.1),
            (107.0, -1.05, 0.36),
            (116.0, 0.25, 0.0),
            (130.0, 0.1, 0.0),
            (141.5, 0.35, 0.12),
            (162.0, 0.0, 0.0),
        ],
        marks: &[
            (31.0, "along-the-glasshouse"),
            (107.0, "the-park-above"),
            (141.5, "round-the-cinema"),
        ],
        views: &[
            ("hillside", [-34.0, 44.0, 150.0], [0.0, 40.0, 95.0], 50.0),
            (
                "glasshouse-turn",
                [-8.0, 44.0, 86.0],
                [12.0, 47.0, 70.0],
                62.0,
            ),
            ("trestles", [10.0, 31.5, 113.0], [2.0, 38.0, 103.0], 66.0),
        ],
        look: TubeLook {
            wear: Wear::Worn,
            glow: 1.1,
            glow_warmth: 0.75,
            litter: 1.0,
            patches: 0.0,
        },
    },
    // The oldest: crazed coral gelcoat, patched, and open to the sky all the way down. Its
    // steel stands tallest, out over the meadow below the cinema.
    Slide {
        points: course::cinema,
        color: |_| CORAL,
        stretches: &[(8.0, 131.0, Form::Open)],
        hung: None,
        catwalks: &[(46.0, 60.0, -1.0), (96.0, 116.0, -1.0)],
        gaze: &[
            (8.0, 0.0, 0.0),
            (26.0, -0.2, -0.03),
            (41.0, -0.45, 0.1),
            (52.0, -0.5, 0.05),
            (61.0, -0.1, 0.0),
            (78.0, 0.25, -0.1),
            (90.0, 0.05, -0.12),
            (112.0, -0.12, -0.08),
            (126.0, 0.0, 0.0),
        ],
        marks: &[
            (41.0, "cinema-front"),
            (78.0, "down-to-the-depot"),
            (112.0, "depot-roof"),
        ],
        views: &[
            ("hillside", [-50.0, 26.0, 186.0], [-10.0, 22.0, 156.0], 50.0),
            ("front", [-22.0, 19.5, 163.0], [-14.0, 28.0, 140.0], 62.0),
            ("the-run", [0.0, 9.5, 192.0], [-12.0, 19.0, 173.0], 66.0),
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
        SLIDES.each_ref().map(|slide| {
            Rail::from_curve(&CatmullRomCurve::new((slide.points)()), 0.3)
                .banked(BANK_SPEED, BANK_LIMIT)
        })
    });
    &RAILS
}

/// The section plan of slide `index`.
fn plan(index: usize) -> impl Fn(usize, f32) -> Section {
    let slide = &SLIDES[index];
    move |_, mid| {
        let form = slide
            .stretches
            .iter()
            .find(|(a, b, _)| mid >= *a && mid < *b)
            .map_or(Form::Closed, |s| s.2);
        Section {
            color: (slide.color)(mid),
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
        radial_segments: 28,
        section_len: 3.0,
        ..TubeStyle::default()
    }
}

/// What joining slide `index` to the buildings at its ends needs to know about it.
pub(super) struct Ends {
    /// The slide's tube style, which the hidden tube at each end is built with.
    pub(super) style: TubeStyle,
    /// The slide's colour at the top and at the bottom.
    pub(super) colors: (u32, u32),
    /// The rider's scripted glances as `(metres along the course, yaw, pitch)`.
    pub(super) gaze: &'static [(f32, f32, f32)],
}

/// The ends of slide `index`.
pub(super) fn ends(index: usize) -> Ends {
    let slide = &SLIDES[index];
    Ends {
        style: style(index),
        colors: (
            (slide.color)(0.0),
            (slide.color)(rails()[index].length()),
        ),
        gaze: slide.gaze,
    }
}

/// Whether the ground at `(x, z)` is under one of the buildings, with a little to spare.
fn built_on(x: f32, z: f32) -> bool {
    let inside = |site: Vec3, half_x: f32, half_z: f32| {
        (x - site.x).abs() < half_x + 1.0 && (z - site.z).abs() < half_z + 1.0
    };
    Vec2::new(x - OBSERVATORY.x, z - OBSERVATORY.z).length() < 8.0
        || inside(GREENHOUSE, 15.0, 8.0)
        || inside(CINEMA, 7.0, 11.0)
        || inside(DEPOT, 20.0, 7.0)
}

/// Adds every slide except `hero` as seen from outside, and the steelwork under all of them.
pub(super) fn add_slides_from_outside(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hero: Option<usize>,
) -> BuildResult<()> {
    let rails = rails();
    let all: Vec<&[Vec3]> = rails.iter().map(Rail::points).collect();
    let mut frames = Frames::default();
    for (i, rail) in rails.iter().enumerate() {
        let (slide, style) = (&SLIDES[i], style(i));
        if hero != Some(i) {
            add_far_tube(scene, ctx, rail, &style, &plan(i))?;
        }
        // Steel stands under every joint that is out in the open.
        let (count, step) = sections(rail, &style);
        let joints: Vec<f32> = (0..=count)
            .map(|k| k as f32 * step)
            .filter(|s| {
                let p = rail.position(*s);
                *s > style.sleeve - 1.5
                    && *s < rail.length() - style.sleeve + 1.5
                    && !built_on(p.x, p.z)
            })
            .collect();
        let (Some(&first), Some(&last)) = (joints.first(), joints.last()) else {
            continue;
        };
        frames.spine(rail, &joints, style.radius);
        frames.ivy(rail, &joints, style.radius, 400 + i as u32);
        for (from, to, side) in slide.catwalks {
            frames.catwalk(rail, &joints, (*from, *to), *side, style.radius);
        }
        let hung: Vec<(f32, f32)> = slide.hung.into_iter().collect();
        frames.towers(&Trestles {
            rail,
            every: 3.0 * step,
            tube_radius: style.radius,
            range: (first + step, last),
            skip: &hung,
            avoid: &all,
            taken: &built_on,
        });
        if let Some(range) = slide.hung {
            frames.mast(rail, range, &joints, style.radius);
        }
    }
    frames.finish(scene, ctx)
}

fn build_slide(ctx: &mut BuildCtx<'_>, index: usize) -> BuildResult<Link> {
    let slide = &SLIDES[index];
    let rails = rails();
    let rail = rails[index].clone();
    let length = rail.length();
    let style = style(index);
    let shots: Vec<Shot> = slide
        .views
        .iter()
        .map(|(name, eye, target, fov)| {
            Shot::new(name, Vec3::from(*eye), Vec3::from(*target)).with_fov(*fov)
        })
        .collect();
    // Nothing grows in front of a review camera, nor where the rider is looking when the
    // playthrough takes its pictures.
    let mut views: Vec<(Vec3, Vec3)> = shots.iter().map(|s| (s.eye, s.target)).collect();
    let gaze: Vec<Gaze> = slide
        .gaze
        .iter()
        .map(|(s, yaw, pitch)| Gaze {
            at: s / length,
            yaw: *yaw,
            pitch: *pitch,
        })
        .collect();
    for (s, _) in slide.marks {
        let eye = rail.position(*s);
        let ahead = (rail.position(s + 6.0) - eye).normalize_or(Vec3::Z);
        let yaw = slide
            .gaze
            .iter()
            .min_by(|a, b| (a.0 - s).abs().total_cmp(&(b.0 - s).abs()))
            .map_or(0.0, |g| g.1);
        views.push((eye, eye + Quat::from_rotation_y(yaw) * ahead * 10.0));
    }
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
    add_tube(&mut scene, ctx, &rail, &style, &plan(index))?;

    Ok(Link {
        scene,
        rail,
        ride: RideSpec::slide(style.radius).with_gaze(&gaze),
        post: slide_look(),
        shots,
        marks: slide
            .marks
            .iter()
            .map(|(s, name)| RideMark {
                at: s / length,
                name,
            })
            .collect(),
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

/// Observatory to greenhouse: teal, turning coral for the plunge through the roof.
pub(super) fn observatory_to_greenhouse(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 0)
}

/// Greenhouse to cinema: teal, in long bends across the hill.
pub(super) fn greenhouse_to_cinema(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 1)
}

/// Cinema to depot: coral, the sweep over the meadow and the run into the valley.
pub(super) fn cinema_to_depot(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build_slide(ctx, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn the_slides_keep_clear_of_one_another() {
        let rails = rails();
        for (i, a) in rails.iter().enumerate() {
            for b in &rails[i + 1..] {
                for p in a.points().iter().step_by(4) {
                    for q in b.points().iter().step_by(4) {
                        assert!((*p - *q).length() > 3.0, "two slides meet near {p}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_picture_is_taken_in_order_from_an_open_flume() {
        for (slide, rail) in SLIDES.iter().zip(rails()) {
            let mut last = 0.0;
            for (s, name) in slide.marks {
                assert!(
                    *s > last && *s < rail.length() - 8.0,
                    "{name} is out of order"
                );
                last = *s;
                let open = slide
                    .stretches
                    .iter()
                    .any(|(a, b, form)| *form == Form::Open && s > a && s < b);
                assert!(open, "{name} is taken inside a closed tube");
            }
            assert!(slide.gaze.windows(2).all(|g| g[0].0 < g[1].0));
            assert!(slide.gaze.len() <= 16);
        }
    }

    #[test]
    fn the_flumes_bank_into_their_bends_but_not_at_the_buildings() {
        for rail in rails() {
            let steepest = (0..rail.points().len())
                .map(|i| rail.bank(i as f32 * 0.3).abs())
                .fold(0.0, f32::max);
            assert!(steepest > 0.4 && steepest <= BANK_LIMIT + 1e-3);
            assert!(rail.bank(3.0).abs() < 0.01 && rail.bank(rail.length() - 3.0).abs() < 0.01);
        }
    }

    /// Prints each course: `cargo test --release survey -- --ignored --nocapture`.
    #[test]
    #[ignore = "a survey for laying out the courses, not a check"]
    fn survey() {
        use crate::input::Input;
        use crate::links::rail::Rider;
        for (i, rail) in rails().iter().enumerate() {
            let spec = RideSpec::slide(0.85);
            let mut rider = Rider::new(&spec);
            let (mut time, mut next) = (0.0_f32, 0.0_f32);
            println!("slide {i}: {:.1} m", rail.length());
            while !rider.finished(rail) && time < 120.0 {
                if rider.s >= next {
                    let p = rail.position(rider.s);
                    let t = rail.tangent(rider.s);
                    println!(
                        "  s {:6.1}  t {:.3}  ({:6.1} {:5.1} {:6.1})  up {:5.1}  head {:6.1}  slope {:5.2}  radius {:6.1}  time {:5.1}  v {:4.1}",
                        rider.s,
                        rider.s / rail.length(),
                        p.x,
                        p.y,
                        p.z,
                        p.y - hill::ground(p.x, p.z),
                        t.z.atan2(t.x).to_degrees(),
                        -t.y,
                        1.0 / rail.turn(rider.s),
                        time,
                        rider.speed,
                    );
                    next += 4.0;
                }
                rider.step(1.0 / 60.0, &Input::default(), rail, &spec);
                time += 1.0 / 60.0;
            }
            let end = rail.position(rail.length());
            println!(
                "  end ({:.1} {:.1} {:.1}) after {time:.1} s",
                end.x, end.y, end.z
            );
        }
    }
}
