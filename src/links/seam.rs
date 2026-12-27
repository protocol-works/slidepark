//! The seams: where each ride meets the building at either end, and what the game needs to
//! carry the player across without a visible change of scene.
//!
//! [`join`] is called once per link after every scene is built and lit. For a slide it lays a
//! hidden bend of tube between the tube each building models and the slide's course, builds
//! it into both scenes, and lengthens the link's rail to run from the mouth in one room to
//! the lip in the next. For the tram it hangs the same door in the car and in each building. A ride
//! that begins or ends in the open has nothing built there: see `seam/gap.rs`.

mod crossing;
mod ends;
mod gap;
mod gates;
mod lining;
mod tubes;

use relic::prelude::*;

use super::door::{self, Leaf};
use super::join::{self, Approach, Placement};
use super::rail::{Gaze, Rail};
use super::{Bore, Link, LinkDef, tram};
use crate::world::LoadedZone;
use crate::zone::{BuildCtx, BuildResult, Door, Gate, Zone};

pub use ends::Change;
use gap::Begun;
pub use gap::GapEnd;
use gates::{door_in, way_in, way_out};
use lining::same_path;
pub use lining::{Lining, Opening, contested};
use tubes::{Lined, line_link, line_zone, lined};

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
    /// Through an opening, in the open.
    Gap(GapEnd),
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

/// Where a zone's rides join it, read off the zone once: all that laying a link's own end of
/// the tube needs to know of the rooms, so that it can be done where the rooms are not at hand
/// (on the streaming worker, while the rooms are in play).
#[derive(Clone, Debug, PartialEq)]
pub struct Gates {
    /// The zone's registry name.
    pub name: &'static str,
    /// How the ride leaving by each way out joins the zone, in the order of `Zone::exits`.
    pub ways_out: Vec<Option<Gate>>,
    /// How the ride that arrives joins the zone.
    pub way_in: Gate,
}

impl Gates {
    /// The gates of `zone`, called `name`.
    pub fn of(name: &'static str, zone: &Zone) -> Self {
        Self {
            name,
            ways_out: (0..zone.exits.len())
                .map(|exit| way_out(name, zone, exit))
                .collect(),
            way_in: way_in(name, zone),
        }
    }
}

/// A link's own side of its joins, laid by [`lay`]: what [`join_laid`] completes in the rooms.
pub enum Laid {
    /// A slide, with what was laid at each end whose room's gates were known.
    Slide {
        /// The end in the zone the ride leaves.
        out: Option<Box<LaidEnd>>,
        /// The end in the zone the ride arrives in.
        into: Option<Box<LaidEnd>>,
        /// The ends in the open, out and into. There is nothing to be built at them.
        gaps: [Option<Box<End>>; 2],
    },
    /// The tram: its doors are hung when it is joined.
    Tram,
}

/// One end of a slide as laid into its link: the approach at every mouth it serves, and the
/// tube end without the zone's side of it.
pub struct LaidEnd {
    ways: Vec<(usize, Approach)>,
    end: TubeEnd,
    /// The end complete with the zone's side, when [`join_into`] built it ahead of the game.
    done: Option<End>,
}

impl Laid {
    /// Whether [`join_into`] has built the arriving zone's side already.
    pub fn joined_into(&self) -> bool {
        matches!(self, Self::Slide { into: Some(end), .. } if end.done.is_some())
    }

    /// Forgets what [`join_into`] built, for a zone that is no longer the one it was built into:
    /// [`join_laid`] then builds it again in the zone at hand.
    pub fn forget_join_into(&mut self) {
        if let Self::Slide {
            into: Some(end), ..
        } = self
        {
            end.done = None;
        }
    }
}

/// Builds the arriving zone's side of slide `index`'s join into `zone`, laid in `laid`, while the
/// zone is still at hand on its own (on the streaming worker, before the game has it); `linings`
/// receives its lining. [`join_laid`] then completes the join with it.
pub fn join_into(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    index: usize,
    bore: &Bore,
    laid: &mut Laid,
    zone: &mut LoadedZone,
) -> BuildResult<()> {
    let Laid::Slide {
        into: Some(end), ..
    } = laid
    else {
        return Ok(());
    };
    let Some((_, way)) = end.ways.first() else {
        return Ok(());
    };
    let to = super::LINKS[index].to;
    let what = format!("{} way in", zone.name);
    let style = lined(bore, way, false);
    let room = &mut zone.zone;
    let lining = line_zone(
        ctx,
        linings,
        index,
        (to, Opening::In),
        &what,
        room,
        way,
        &style,
        bore.colors.1,
        bore.signs.map(|signs| signs.at(false)),
    )?;
    let mouths = vec![linings[lining].mouth(way.place)];
    end.done = Some(with_mouths(end.end.clone(), mouths));
    Ok(())
}

/// `end` with the zone's `mouths`, their screens moved from the start of the approach to where
/// it starts along the rail.
fn with_mouths(end: TubeEnd, mouths: Vec<Mouth>) -> End {
    let start = end.span.0;
    let mouths = (mouths.into_iter())
        .map(|mouth| Mouth {
            screens: (mouth.screens.iter())
                .map(|&(node, at)| (node, start + at))
                .collect(),
            ..mouth
        })
        .collect();
    End::Tube(TubeEnd { mouths, ..end })
}

/// Lays link `link`'s own side of its joins to the zones whose `from` and `to` gates are given:
/// the hidden bends and sleeves in the link's scene, and its rail from mouth to lip. Touches no
/// zone. [`join_laid`] then builds the zones' side.
pub fn lay(
    ctx: &mut BuildCtx<'_>,
    link: &mut Link,
    from: Option<&Gates>,
    to: Option<&Gates>,
) -> BuildResult<Laid> {
    let Some(bore) = link.bore else {
        return Ok(Laid::Tram);
    };
    let course = link.rail.clone();
    let length = course.length();
    let section = bore.style.section_len;
    // The course's first and last metres, inside its steel sleeves.
    let sleeve = |from: f32| -> Vec<Vec3> {
        (0..=22)
            .map(|i| course.position(from + SLEEVE * i as f32 / 22.0))
            .collect()
    };

    // In the open there is nothing at an end but the rail.
    let begins = (from.filter(|_| bore.open.0))
        .map(|gates| Begun::leaving(gates, &course))
        .transpose()?;
    let ends = (to.filter(|_| bore.open.1))
        .map(|gates| Begun::arriving(gates, &course))
        .transpose()?;

    // The ride can be taken from every way out of the zone, all of them the same tube.
    let mut out: Option<(Vec<(usize, Approach)>, Lined)> = None;
    if let Some(gates) = from.filter(|_| !bore.open.0) {
        let name = gates.name;
        for (exit, gate) in gates.ways_out.iter().enumerate() {
            let Some(Gate::Chute(chute)) = gate else {
                continue;
            };
            // The mouths are told by their number.
            if out.as_ref().map_or(0, |(ways, _)| ways.len()) != exit {
                return Err(format!("zone '{name}': way out {exit} is a tube behind others").into());
            }
            let way = join::leave(chute, course.position(0.0), course.tangent(0.0), section);
            if let Some((ways, _)) = &mut out {
                // There is one rail, so every mouth must be the first one moved and turned.
                let laid = |way: &Approach| -> Vec<Vec3> {
                    let home = way.place.inverse();
                    way.path.iter().map(|p| home.point(*p)).collect()
                };
                if !same_path(&laid(&ways[0].1), &laid(&way)) {
                    return Err(format!(
                        "zone '{name}': way out {exit} is not the same tube as its first way out"
                    )
                    .into());
                }
                ways.push((exit, way));
                continue;
            }
            let what = format!("{name} way out {exit}");
            let style = lined(&bore, &way, true);
            let lined = line_link(
                ctx,
                &what,
                &mut link.scene,
                &way,
                true,
                bore.style.radius,
                &style,
                bore.colors.0,
                &sleeve(0.0),
            )?;
            out = Some((vec![(exit, way)], lined));
        }
    }
    let mut into: Option<(Approach, Lined)> = None;
    if let Some(Gates {
        name,
        way_in: Gate::Chute(chute),
        ..
    }) = to.filter(|_| !bore.open.1)
    {
        let way = join::arrive(
            chute,
            course.position(length),
            course.tangent(length),
            section,
        );
        let what = format!("{name} way in");
        let style = lined(&bore, &way, false);
        let lined = line_link(
            ctx,
            &what,
            &mut link.scene,
            &way,
            false,
            bore.style.radius,
            &style,
            bore.colors.1,
            &sleeve(length - SLEEVE),
        )?;
        into = Some((way, lined));
    }

    // One rail from the mouth in the first room to the lip in the second, in hill space.
    let mut points: Vec<Vec3> = Vec::new();
    let mut push = |p: Vec3| {
        if points.last().is_none_or(|last| (p - *last).length() > 0.08) {
            points.push(p);
        }
    };
    let mut lead = 0.0;
    if let Some((ways, _)) = &out {
        let way = &ways[0].1;
        let home = way.place.inverse();
        way.path.iter().for_each(|p| push(home.point(*p)));
        lead = way.length();
    }
    // The metres in the room at either end of one in the open: straight on through the opening.
    const ROOM: u32 = 4;
    if let Some(end) = &begins {
        let (at, back) = (course.position(0.0), -course.tangent(0.0) * end.within);
        (0..ROOM).for_each(|k| push(at + back * (1.0 - k as f32 / ROOM as f32)));
        lead = end.within;
    }
    course.points().iter().for_each(|p| push(*p));
    if let Some(end) = &ends {
        let (at, on) = (course.position(length), course.tangent(length) * end.within);
        (1..=ROOM).for_each(|k| push(at + on * (k as f32 / ROOM as f32)));
    }
    if let Some((way, _)) = &into {
        let home = way.place.inverse();
        way.path.iter().for_each(|p| push(home.point(*p)));
    }
    if into.is_some() || ends.is_some() {
        let n = points.len();
        let on = (points[n - 1] - points[n - 2]).normalize_or(Vec3::Z);
        let lip = points[n - 1];
        for k in 1..=4 {
            points.push(lip + on * (RUN_ON * k as f32 / 4.0));
        }
    }
    let mut rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
    if course.is_upright() {
        rail = rail.upright();
    }
    let total = rail.length();
    let tail = (into.as_ref().map(|(way, _)| way.length()))
        .or(ends.as_ref().map(|end| end.within))
        .map_or(0.0, |last| last + RUN_ON);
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
    link.ride = link.ride.with_gaze(&gaze).moved(|s| at(s * length));
    if let Some(cord) = &mut link.cord {
        cord.moved(|s| at(s * length));
    }
    for mark in &mut link.marks {
        mark.at = at(mark.at * length);
    }
    link.rail = rail;

    let radius = bore.style.radius;
    if let Some(signs) = &bore.signs {
        // Out of sight of the places where the scenes are exchanged.
        let before = out.as_ref().map(|(ways, _)| {
            let swap = ways[0].1.swap;
            let seen = swap + sight(&link.rail, swap, 1.0, radius) + 0.5;
            (seen, at(signs.closed.0) * total)
        });
        // Whoever comes to the second exchange looks ahead, and has all of it behind them.
        let after = into.as_ref().map(|(way, _)| {
            let swap = lead + course_len + way.swap;
            (at(signs.closed.1) * total, swap - 0.5)
        });
        let bore = [
            out.as_ref().map(|(ways, _)| ways[0].1.radius),
            into.as_ref().map(|(way, _)| way.radius),
        ];
        let bore = bore.into_iter().flatten().fold(radius, f32::min);
        signs.lay(ctx, &mut link.scene, (&link.rail, bore), before, after)?;
    }
    // Only the rides under the hill have windows to look back or ahead through, and one of
    // them gives these lengths an outside of their own.
    let hidden = bore.style.lamps && !join::has_outside(&link.scene);
    let finish = |way: &Approach, (link_screens, link_lining): Lined, start: f32, leaving: bool| {
        let span = (start, start + way.length());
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
        TubeEnd {
            span,
            swap: start + way.swap,
            mouths: Vec::new(),
            link_screens: (link_screens.into_iter())
                .map(|(node, at)| (node, start + at))
                .collect(),
            link_lining: (link_lining, seen),
        }
    };
    Ok(Laid::Slide {
        gaps: [
            begins.map(|end| Box::new(end.out())),
            ends.map(|end| Box::new(end.into_room(lead + course_len))),
        ],
        out: out.map(|(ways, lined)| {
            Box::new(LaidEnd {
                end: finish(&ways[0].1, lined, 0.0, true),
                ways,
                done: None,
            })
        }),
        into: into.map(|(way, lined)| {
            Box::new(LaidEnd {
                end: finish(&way, lined, lead + course_len, false),
                ways: vec![(0, way)],
                done: None,
            })
        }),
    })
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

/// Builds the zones' side of the ends of slide `index` laid in `laid`: the lining of every mouth
/// in the zone it leaves and of the opening in the zone it arrives in, where they are loaded.
fn join_slide(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    index: usize,
    def: &LinkDef,
    bore: &Bore,
    (out, into): (Option<Box<LaidEnd>>, Option<Box<LaidEnd>>),
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<Ends> {
    let mut ends = Ends::OPEN;
    if let (Some(laid), Some(LoadedZone { name, zone, .. })) =
        (out, zones.get_mut(def.from).and_then(Option::as_mut))
    {
        let before = linings.len();
        let mut lined_by: Vec<(usize, Placement)> = Vec::new();
        for (exit, way) in &laid.ways {
            let what = format!("{name} way out {exit}");
            let style = lined(bore, way, true);
            let at = (def.from, Opening::Out(*exit));
            let color = bore.colors.0;
            let signs = bore.signs.map(|signs| signs.at(true));
            let lining = line_zone(
                ctx, linings, index, at, &what, zone, way, &style, color, signs,
            )?;
            lined_by.push((lining, way.place));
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
        let mouths = (lined_by.into_iter())
            .map(|(lining, place)| linings[lining].mouth(place))
            .collect();
        ends.out = with_mouths(laid.end, mouths);
    }
    let into = match into {
        // Built ahead into the very zone that is loaded there now.
        Some(laid) if laid.done.is_some() && zones.get(def.to).is_some_and(Option::is_some) => {
            ends.into = laid.done.unwrap_or(End::Open);
            None
        }
        other => other,
    };
    if let (Some(laid), Some(LoadedZone { name, zone, .. })) =
        (into, zones.get_mut(def.to).and_then(Option::as_mut))
        && let Some((_, way)) = laid.ways.first()
    {
        let what = format!("{name} way in");
        let style = lined(bore, way, false);
        let at = (def.to, Opening::In);
        let lining = line_zone(
            ctx,
            linings,
            index,
            at,
            &what,
            zone,
            way,
            &style,
            bore.colors.1,
            bore.signs.map(|signs| signs.at(false)),
        )?;
        let mouths = vec![linings[lining].mouth(way.place)];
        ends.into = with_mouths(laid.end, mouths);
    }
    Ok(ends)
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
        && let Some(door) = door_in(name, zone)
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
    let gates = |z: usize| {
        (zones.get(z).and_then(Option::as_ref)).map(|loaded| Gates::of(loaded.name, &loaded.zone))
    };
    let (from, to) = (gates(def.from), gates(def.to));
    let laid = lay(ctx, link, from.as_ref(), to.as_ref())?;
    join_laid(ctx, linings, index, def, link, laid, zones)
}

/// Completes the joins of link `index` laid by [`lay`] in the zones at its ends that are loaded.
pub fn join_laid(
    ctx: &mut BuildCtx<'_>,
    linings: &mut Vec<Lining>,
    index: usize,
    def: &LinkDef,
    link: &mut Link,
    laid: Laid,
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<Ends> {
    match (laid, link.bore) {
        (Laid::Slide { out, into, gaps }, Some(bore)) => {
            let mut ends = join_slide(ctx, linings, index, def, &bore, (out, into), zones)?;
            let there = |zone: usize| zones.get(zone).is_some_and(Option::is_some);
            let [begins, arrives] = gaps;
            if let Some(end) = begins.filter(|_| there(def.from)) {
                ends.out = *end;
            }
            if let Some(end) = arrives.filter(|_| there(def.to)) {
                ends.into = *end;
            }
            Ok(ends)
        }
        (Laid::Slide { .. }, None) => Ok(Ends::OPEN),
        (Laid::Tram, _) => join_tram(ctx, def, link, zones),
    }
}

#[cfg(test)]
#[path = "seam_tests.rs"]
mod tests;
