//! The seams: where each ride meets the building at either end, and what the game needs to
//! carry the player across without a visible change of scene.
//!
//! [`join`] is called once per link after every scene is built and lit. For a slide it lays a
//! hidden bend of tube between the tube each building models and the slide's course, builds
//! it into both scenes, and lengthens the link's rail to run from the mouth in one room to
//! the lip in the next. For the tram it hangs the same door in the car and in each building.

mod crossing;
mod gates;
mod lining;
mod tubes;

use relic::prelude::*;

use super::door::{self, Leaf};
use super::join::{self, Approach, Placement};
use super::rail::{Gaze, Rail};
use super::{Bore, Link, LinkDef, tram};
use crate::world::LoadedZone;
use crate::zone::{BuildCtx, BuildResult, Door, Gate};

use gates::{way_in, way_out};
use lining::same_path;
pub use lining::{Lining, Opening, contested};
use tubes::{line_link, line_zone, lined};

/// How far the rail runs on past the lip of the last tube, in metres. The ride ends at the
/// lip; the rest only keeps the rider looking ahead rather than down at the end of the rail.
pub const RUN_ON: f32 = 2.0;
/// Length of the dark steel sleeve at each end of a slide's course, lined to match the
/// hidden bend it leads to, in metres.
pub const SLEEVE: f32 = 6.6;
/// Something of a scene that stands in the tube is hidden for good when it is smaller than
/// this in every direction (an end cap); anything larger only while the rider is inside.
const CAP_SIZE: f32 = 3.5;

/// A hidden bend of tube shared by a zone and a link.
#[derive(Clone, Debug, PartialEq)]
pub struct TubeEnd {
    /// Where the tube between room and course starts and ends, as distances along the
    /// link's rail.
    pub span: (f32, f32),
    /// Distance along the rail at which the scenes are exchanged.
    pub swap: f32,
    /// The mouths in the zone the tube may be taken from, in the order of [`Zone::exits`]; an
    /// arriving ride has one.
    pub mouths: Vec<Mouth>,
    /// Things of the link that cross the tube or the sleeve it leads to, hidden while the
    /// rider is inside, each with the distance along the rail at which it crosses for the
    /// last time.
    pub link_screens: Vec<(NodeId, f32)>,
    /// The link's own copy of the lining, and between which distances along the rail it can be
    /// seen down the tube. It has no outside, so a ride with windows must not show it from there.
    pub link_lining: (Vec<NodeId>, (f32, f32)),
}

/// The zone's side of a [`TubeEnd`] at one of its mouths.
#[derive(Clone, Debug, PartialEq)]
pub struct Mouth {
    /// Hill space into the zone: the rider's camera in the zone is the camera on the rail
    /// moved by this.
    pub place: Placement,
    /// Things of the zone that cross the tube, hidden while the rider is inside it, each with
    /// the distance along the rail at which it crosses for the last time.
    pub screens: Vec<(NodeId, f32)>,
    /// The zone's copy of the water in the hidden bend, shown only during the ride.
    pub water: Vec<NodeId>,
}

/// A door shared by a zone and the tram car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorEnd {
    /// The leaf in the zone.
    pub zone_leaf: Leaf,
    /// The leaf in the car, in the car's coordinates.
    pub car_leaf: Leaf,
}

/// How one end of a ride meets its building.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// It does not: the building is not loaded.
    Open,
    /// Through a hidden bend of tube.
    Tube(TubeEnd),
    /// Through a door.
    Door(DoorEnd),
}

/// Both ends of a ride.
#[derive(Clone, Debug, PartialEq)]
pub struct Ends {
    /// The end in the zone the ride leaves.
    pub out: End,
    /// The end in the zone the ride arrives in.
    pub into: End,
}

impl Ends {
    /// A ride that is joined to nothing.
    pub const OPEN: Self = Self {
        out: End::Open,
        into: End::Open,
    };
}

/// One end of a slide, built into its zone and its link.
struct Built {
    /// The approach at the first mouth, which the rail is laid along.
    way: Approach,
    mouths: Vec<Mouth>,
    link_screens: Vec<(NodeId, f32)>,
    link_lining: Vec<NodeId>,
}

/// From how far along a tube of `radius` laid along `rail` its place `end` can be seen, for someone
/// in it: `way` is `1.0` further down, `-1.0` further up.
fn sight(rail: &Rail, end: f32, way: f32, radius: f32) -> f32 {
    const STEP: f32 = 0.5;
    let to = rail.position(end);
    let clear = |steps: u32| {
        let from = rail.position(end + way * STEP * steps as f32);
        let along = (to - from).normalize_or(Vec3::X);
        // From wall to wall, a line may stand off the middle by a tube's width at the most.
        (1..steps).all(|k| {
            let off = rail.position(end + way * STEP * k as f32) - from;
            off.reject_from_normalized(along).length() < 2.0 * radius
        })
    };
    let most = if way > 0.0 { rail.length() - end } else { end };
    let steps = (1..=(most / STEP) as u32).take_while(|k| clear(*k)).count();
    (steps + 2) as f32 * STEP
}

/// Joins slide `index` to the zones at its ends.
fn join_slide(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    index: usize,
    def: &LinkDef,
    link: &mut Link,
    bore: &Bore,
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<Ends> {
    let course = link.rail.clone();
    let length = course.length();
    let section = bore.style.section_len;
    // The course's first and last metres, inside its steel sleeves.
    let sleeve = |from: f32| -> Vec<Vec3> {
        (0..=22)
            .map(|i| course.position(from + SLEEVE * i as f32 / 22.0))
            .collect()
    };

    let mut out: Option<Built> = None;
    if let Some(LoadedZone { name, zone, .. }) = zones.get_mut(def.from).and_then(Option::as_mut) {
        // The ride can be taken from every way out of the zone.
        let before = linings.len();
        let mut lined_by: Vec<(usize, Placement)> = Vec::new();
        for exit in 0..zone.exits.len() {
            let Some(Gate::Chute(chute)) = way_out(name, zone, exit) else {
                continue;
            };
            let way = join::leave(&chute, course.position(0.0), course.tangent(0.0), section);
            let what = format!("{name} way out {exit}");
            let style = lined(bore, &way, true);
            let at = (def.from, Opening::Out(exit));
            let color = bore.colors.0;
            let lining = line_zone(ctx, linings, index, at, &what, zone, &way, &style, color)?;
            lined_by.push((lining, way.place));
            if let Some(first) = &out {
                // There is one rail, so every mouth must be the first one moved and turned.
                let laid = |way: &Approach| -> Vec<Vec3> {
                    let home = way.place.inverse();
                    way.path.iter().map(|p| home.point(*p)).collect()
                };
                if !same_path(&laid(&first.way), &laid(&way)) {
                    return Err(format!(
                        "zone '{name}': way out {exit} is not the same tube as its first way out"
                    )
                    .into());
                }
                continue;
            }
            let (link_screens, link_lining) = line_link(
                ctx,
                &what,
                &mut link.scene,
                &way,
                true,
                bore.style.radius,
                &style,
                color,
                &sleeve(0.0),
            )?;
            out = Some(Built {
                way,
                mouths: Vec::new(),
                link_screens,
                link_lining,
            });
        }
        // What has just been built stands in its neighbours' way, and they in its.
        for one in before..linings.len() {
            for other in before..linings.len() {
                if one != other {
                    let neighbour = linings[other].clone();
                    linings[one].cross(&neighbour);
                }
            }
        }
        if let Some(out) = &mut out {
            out.mouths = lined_by
                .into_iter()
                .map(|(lining, place)| linings[lining].mouth(place))
                .collect();
        }
    }
    let mut into = None;
    if let Some(LoadedZone { name, zone, .. }) = zones.get_mut(def.to).and_then(Option::as_mut)
        && let Gate::Chute(chute) = way_in(name, zone)
    {
        let way = join::arrive(
            &chute,
            course.position(length),
            course.tangent(length),
            section,
        );
        let what = format!("{name} way in");
        let style = lined(bore, &way, false);
        let color = bore.colors.1;
        let lining = line_zone(
            ctx,
            linings,
            index,
            (def.to, Opening::In),
            &what,
            zone,
            &way,
            &style,
            color,
        )?;
        let (link_screens, link_lining) = line_link(
            ctx,
            &what,
            &mut link.scene,
            &way,
            false,
            bore.style.radius,
            &style,
            color,
            &sleeve(length - SLEEVE),
        )?;
        into = Some(Built {
            mouths: vec![linings[lining].mouth(way.place)],
            way,
            link_screens,
            link_lining,
        });
    }

    // One rail from the mouth in the first room to the lip in the second, in hill space.
    let mut points: Vec<Vec3> = Vec::new();
    let mut push = |p: Vec3| {
        if points.last().is_none_or(|last| (p - *last).length() > 0.08) {
            points.push(p);
        }
    };
    let mut lead = 0.0;
    if let Some(built) = &out {
        let home = built.way.place.inverse();
        built.way.path.iter().for_each(|p| push(home.point(*p)));
        lead = built.way.length();
    }
    course.points().iter().for_each(|p| push(*p));
    if let Some(built) = &into {
        let home = built.way.place.inverse();
        built.way.path.iter().for_each(|p| push(home.point(*p)));
        let n = points.len();
        let on = (points[n - 1] - points[n - 2]).normalize_or(Vec3::Z);
        let lip = points[n - 1];
        for k in 1..=4 {
            points.push(lip + on * (RUN_ON * k as f32 / 4.0));
        }
    }
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
    let total = rail.length();
    let tail = into.as_ref().map_or(0.0, |b| b.way.length() + RUN_ON);
    // The course keeps its place between the two approaches, whatever resampling did.
    let course_len = total - lead - tail;
    let at = |metres: f32| (lead + metres / length * course_len) / total;
    let gaze: Vec<Gaze> = bore
        .gaze
        .iter()
        .map(|(s, yaw, pitch)| Gaze {
            at: at(*s),
            yaw: *yaw,
            pitch: *pitch,
        })
        .collect();
    link.ride = link.ride.with_gaze(&gaze);
    for mark in &mut link.marks {
        mark.at = at(mark.at * length);
    }
    link.rail = rail;

    let radius = bore.style.radius;
    let finish = |built: Built, start: f32, leaving: bool| {
        let span = (start, start + built.way.length());
        // Only the rides under the hill have windows to look back or ahead through, and one of
        // them gives these lengths an outside of their own.
        let hidden = bore.style.lamps && !join::has_outside(&link.scene);
        let seen = match (hidden, leaving) {
            (false, _) => (f32::MIN, f32::MAX),
            (true, true) => (
                f32::MIN,
                span.1 + SLEEVE + sight(&link.rail, span.1, 1.0, radius),
            ),
            (true, false) => (
                span.0 - SLEEVE - sight(&link.rail, span.0, -1.0, radius),
                f32::MAX,
            ),
        };
        let along = |list: Vec<(NodeId, f32)>| -> Vec<(NodeId, f32)> {
            list.into_iter()
                .map(|(node, at)| (node, start + at))
                .collect()
        };
        End::Tube(TubeEnd {
            span,
            swap: start + built.way.swap,
            mouths: built
                .mouths
                .into_iter()
                .map(|mouth| Mouth {
                    screens: along(mouth.screens),
                    ..mouth
                })
                .collect(),
            link_screens: along(built.link_screens),
            link_lining: (built.link_lining, seen),
        })
    };
    Ok(Ends {
        out: out.map_or(End::Open, |b| finish(b, 0.0, true)),
        into: into.map_or(End::Open, |b| finish(b, lead + course_len, false)),
    })
}

/// Joins the tram to the zones at its ends: one door in the car, and its twin in each zone.
fn join_tram(
    ctx: &mut BuildCtx<'_>,
    def: &LinkDef,
    link: &mut Link,
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<Ends> {
    let Some(car) = link.carriage else {
        return Ok(Ends::OPEN);
    };
    let car_leaf = door::add_leaf(&mut link.scene, ctx, Some(car), &tram::boarding_door())?;
    let mut ends = Ends::OPEN;
    if let Some(LoadedZone { name, zone, .. }) = zones.get_mut(def.from).and_then(Option::as_mut)
        && let Some(Gate::Door(door)) = way_out(name, zone, 0)
    {
        let zone_leaf = door::add_leaf(&mut zone.scene, ctx, None, &door)?;
        ends.out = End::Door(DoorEnd {
            zone_leaf,
            car_leaf,
        });
    }
    if let Some(LoadedZone { name, zone, .. }) = zones.get_mut(def.to).and_then(Option::as_mut)
        && let Gate::Door(door) = way_in(name, zone)
    {
        // Passengers leave the car against the way its door was hung, so the zone's leaf is
        // hung against the way they walk in: both are then seen from the same face.
        let hung = Door {
            through: -door.through,
            ..door
        };
        let zone_leaf = door::add_leaf(&mut zone.scene, ctx, None, &hung)?;
        ends.into = End::Door(DoorEnd {
            zone_leaf,
            car_leaf,
        });
    }
    Ok(ends)
}

/// Joins link `index`, the registry's `def`, to the zone it leaves and the zone it arrives in,
/// where they are loaded. Call after the scenes are lit: nothing added here is baked. `linings`
/// is what the links joined before this one have built into the zones.
pub fn join(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    index: usize,
    def: &LinkDef,
    link: &mut Link,
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<Ends> {
    match link.bore {
        Some(bore) => join_slide(ctx, linings, index, def, link, &bore, zones),
        None => join_tram(ctx, def, link, zones),
    }
}

#[cfg(test)]
#[path = "seam_tests.rs"]
mod tests;
