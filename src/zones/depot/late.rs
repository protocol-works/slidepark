//! The depot on the last lap: the late tram is in, its gate is shut again, and in August 1988
//! everybody is waiting for it.
//!
//! Somebody has no cap, somebody no headphones, and somebody no sunglasses. All of it is lost
//! property today. When nobody misses anything they get in, and then the tram needs somewhere to go:
//! a board from the film of 1936.
//!
//! [`state`] says what happens, [`queue`] who is there, [`scene`] draws it, and the rest is what it
//! is drawn with.

mod bloom;
mod apart;
mod board;
mod booth;
mod bunting;
mod dust;
mod fresh;
mod lost;
mod loose;
mod office;
mod path;
mod petals;
mod play;
mod queue;
mod rails;
mod rubble;
mod scene;
mod sheet;
mod sky;
mod stage;
mod state;
mod steps;
mod worn;
#[cfg(test)]
mod tests;

use relic::prelude::*;

use super::{Mats, TRACKS, WRECK_Z, clutter, tram};
use crate::interact::PuzzleBuilder;
use crate::interact::fall::Fall;
use crate::interact::film::{Cradle, Deck, FilmSet, Thing, Year, run_by};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Item, Mark, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Collider, Visit, Zone};
pub(super) use apart::{Built, Groups};
use queue::{CAST, CHAIR, CONDUCTOR, DOOR_Z, LIFEGUARD, LISTENER, Queue};
use state::{
    BALL, BRACKET, CAP, HEADS, HIGH_CHAIR, Late, OLD, OLD_BALL, PHONES, SHADES, SKY, STRIP,
};

/// How a thing falls that somebody holds out: not at all, it hangs over the hand that is not there.
const HANGS: Fall = Fall {
    way: Vec3::NEG_Y,
    weight: 0.0,
};

/// The materials all of it is made in.
struct Kit {
    stuff: Stuff,
    /// The sides of the oil drums.
    drum: StandardMaterial,
    /// Signs, tags and papers.
    sheet: StandardMaterial,
    /// The same with a back, for canvas.
    canvas: StandardMaterial,
    brass: StandardMaterial,
    wood: StandardMaterial,
    timber: StandardMaterial,
    rail: StandardMaterial,
    setts: StandardMaterial,
    /// The floor of the shed, where it broke, what is under it, and a line that was painted on it.
    floor: StandardMaterial,
    broken: StandardMaterial,
    line: StandardMaterial,
    /// The green car in its new coat, and what is in its windows.
    green: StandardMaterial,
    glass: StandardMaterial,
    /// What everything else is painted with.
    coats: fresh::Coats,
    earth: StandardMaterial,
    /// What the photo booth takes, and what is in the office of the foreman.
    photos: StandardMaterial,
    office: StandardMaterial,
    /// Iron and glass that is lit from within.
    vision: crate::vision::Stuff,
    /// The arched windows.
    windows: Vec<(f32, f32)>,
    /// The bulbs under the roof that burn again.
    bulbs: [Vec3; lost::BURN.len()],
}

/// What of the shed of today the last evening moves or does without.
pub(super) struct Today {
    /// The meshes of the tram that leaves.
    pub car: Vec<NodeId>,
    /// Where the car stands that is a wreck today.
    pub wreck: Mat4,
    /// What is in the arched windows, where they are, and the leaves of the doors.
    pub panes: Vec<NodeId>,
    pub windows: Vec<(f32, f32)>,
    pub leaves: Vec<NodeId>,
    /// What comes apart.
    pub built: Built,
    /// The valley that is painted beyond the yard.
    pub valley: Vec<NodeId>,
    /// The whole hill: that, the scrub and the ground of the yard.
    pub land: Vec<NodeId>,
    /// What has a little light of its own by day: the glass in the roof and the scrub. And the ground of the yard.
    pub pale: Vec<NodeId>,
    pub yard: Vec<NodeId>,
    /// The solid parts of that tram, its floor first, and the step one gets in by: they move with it.
    pub car_solids: [Vec<Collider>; 2],
    /// The oil drums and their meshes.
    pub drums: (Vec<clutter::Drum>, Vec<NodeId>),
    /// The leaves of the doors, for whoever walks into them.
    pub solids: Vec<Collider>,
}

/// Lets `zone`, whose puzzle is `plan`, have a last evening. `bulbs` hang under the roof.
pub(super) fn join(
    ctx: &mut BuildCtx<'_>,
    zone: &mut Zone,
    mats: &Mats,
    plan: PuzzleBuilder,
    then: Today,
    bulbs: &[Vec3],
) -> BuildResult<()> {
    let sheet = ctx
        .material(&mut zone.scene, "late", 1.0)?
        .with_rim(0.0)
        .with_roughness(0.62);
    let kit = Kit {
        stuff: Stuff::new(ctx, &mut zone.scene),
        sheet,
        canvas: sheet
            .with_double_sided(true)
            .with_roughness(0.95)
            .with_color_hex(0xf2f2f2),
        drum: mats.drum,
        brass: mats.brass,
        wood: mats.varnish.with_color_hex(0x9c9484),
        timber: mats.wood_dark,
        rail: mats.rail,
        setts: mats.setts,
        floor: fresh::floor(ctx, &mut zone.scene)?,
        broken: ctx.material(&mut zone.scene, "rubble88", 1.0)?.with_rim(0.0).with_roughness(0.95),
        earth: ctx.material(&mut zone.scene, "earth88", 1.5)?.with_rim(0.0).with_roughness(0.9),
        photos: (ctx.material(&mut zone.scene, "photos88", 1.0)?)
            .with_alpha_cutoff(0.5)
            .with_rim(0.0)
            .with_roughness(0.4),
        office: ctx.material(&mut zone.scene, "office88", 1.0)?.with_rim(0.0).with_roughness(0.62),
        line: mats.paper.with_color_hex(0xcfc7b2),
        green: fresh::green(ctx, &mut zone.scene)?,
        glass: fresh::polished(mats.tram_glass),
        coats: fresh::Coats::new(ctx, &mut zone.scene, mats)?,
        vision: crate::vision::Stuff::new(ctx, &mut zone.scene)?,
        windows: then.windows.clone(),
        bulbs: lost::burning(bulbs),
    };
    let late = Shared::new(Late::default());
    #[cfg(test)]
    tests::LATEST.with(|latest| latest.replace(Some(late.clone())));
    let show: Shared<Option<scene::Show>> = Shared::new(None);
    let (played, drawn) = (late.clone(), show.clone());
    zone.animate = Some(Box::new(move |scene, _| {
        if let Some(show) = &*drawn.borrow() {
            show.draw(scene, &played.borrow());
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let mut gameplay = plan(scene);
        show.replace(Some(add(scene, &kit, then, &mut gameplay, &late)));
        gameplay
    }));
    zone.revisit = Some(revisit);
    Ok(())
}

/// Where item `item` starts, if it is one of the last lap's.
fn home_pose(item: usize) -> Pose3 {
    let [phones, shades, cap] = lost::homes();
    match item {
        PHONES => phones,
        SHADES => shades,
        CAP => cap,
        SKY => Pose3::new(stage::BOARD, Quat::IDENTITY),
        BALL => Pose3::new(Vec3::new(-1.25, 0.2, -0.6), Quat::from_rotation_y(1.2)),
        _ => Pose3::new(booth::SLOT, booth::turned()),
    }
}

/// The place of [`home_pose`]; the ball lies where it has always lain.
fn home(item: usize) -> Vec3 {
    match item {
        OLD_BALL => Vec3::new(1.7, 0.2, 7.2),
        _ => home_pose(item).position,
    }
}

/// The year item `item` belongs to.
fn home_year(item: usize) -> Year {
    match item {
        SKY => Year::Film,
        STRIP | BALL => Year::Then,
        _ => Year::Today,
    }
}

/// Adds the last evening to the first lap's `gameplay`.
fn add(
    scene: &mut Scene,
    kit: &Kit,
    mut then: Today,
    gameplay: &mut Gameplay,
    late: &Shared<Late>,
) -> scene::Show {
    debug_assert_eq!(
        gameplay.items.len(),
        OLD,
        "the first lap's things come first"
    );
    let at = home_pose;
    let items: [Item; 6] = [
        lost::headphones(scene, kit, at(PHONES)),
        lost::sunglasses(scene, kit, at(SHADES)),
        lost::cap(scene, kit, at(CAP)),
        board::sky(scene, kit, at(SKY)),
        booth::strip(scene, kit, at(STRIP)),
        things::beach_ball(scene, &kit.stuff, [0xe8588c, 0x35a6b4], at(BALL)),
    ];
    gameplay.items.extend(items);
    // None of it is large enough for its shadow or its reflection to be missed, and each would cost
    // eight draws.
    for part in gameplay.items.iter().skip(OLD).flat_map(|item| &item.parts) {
        things::tiny(scene, *part);
        // The game shows it in its lap. Whoever draws the zone without a game sees the first.
        scene.set_visible(*part, false);
    }
    let solids = std::mem::take(&mut then.solids);
    let car = std::mem::take(&mut then.car_solids);
    // The first lap has some of it freshly painted in 1988: that is not there either.
    let shows = |effect: &Effect| match effect.kind {
        EffectKind::Show(node) => Some(node),
        _ => None,
    };
    let twins: Vec<NodeId> = (gameplay.effects.windows(2))
        .filter(|pair| shows(&pair[0]).is_some_and(|node| then.leaves.contains(&node)))
        .filter_map(|pair| shows(&pair[1]))
        .collect();
    then.leaves.extend(twins);
    let strip = gameplay.items[STRIP].parts[0];
    let mut shown = Vec::new();
    let toys = booth::toys(scene, kit, &mut shown);
    let radio = [toys[0].parts[0], toys[0].parts[1]];
    gameplay.toys.extend(toys);
    let air = loose::decks(&then.drums.0);
    let show = scene::build(scene, kit, then, (strip, radio), &mut gameplay.effects);
    for node in &shown {
        things::tiny(scene, *node);
    }
    gameplay.effects.extend(shown.into_iter().map(|node| {
        let summer = Trigger::Flag(state::flags::SUMMER);
        Effect::new(summer, 0.0, EffectKind::Show(node))
    }));

    let people = Queue::default();
    debug_assert_eq!(gameplay.marks.len(), HIGH_CHAIR);
    gameplay.marks.push(Mark {
        name: "lifeguard",
        centre: people.all[LIFEGUARD].head(),
        radius: 0.42,
        step: None,
        parts: Vec::new(),
    });

    let mut years = vec![Thing::today(1.5).unmarked(); OLD];
    years.extend([Thing::today(1.2).waiting().unmarked(); 3]);
    years.push(Thing::prop(1.0).waiting().unmarked());
    years.extend([Thing::of(Year::Then).waiting().unmarked(); 2]);
    let wall = |(from, to): (Vec3, Vec3)| Collider::aabb(from, to);
    let gate_x = TRACKS[1] - tram::HALF_WID - 0.03;
    let gate = (
        Vec3::new(gate_x - 0.10, 0.0, DOOR_Z - 0.52),
        Vec3::new(gate_x + 0.06, tram::FLOOR + 2.0, DOOR_Z + 0.52),
    );
    let shelf = (
        lost::TOP - Vec3::new(0.65, lost::TOP.y, 0.17),
        lost::TOP + Vec3::new(0.65, 0.0, 0.17),
    );
    let [chair, booth, crate_] = booth::solids();
    gameplay.film = Some(FilmSet {
        things: years,
        cradles: cradles(&people),
        barriers: ([gate, chair, booth, crate_, shelf].into_iter())
            .chain(stage::solids())
            .map(wall)
            .chain(solids)
            .chain(open_ground().into_iter().chain(steps::solids()).map(wall))
            .collect(),
        decks: car.into_iter().chain(air).map(|solids| Deck { solids }).collect(),
        apart: true,
        stays_grey: true,
        machine: Some(run_by(late)),
        ..FilmSet::default()
    });
    show
}

/// The hands of everybody in reach, and the bracket of the car.
fn cradles(people: &Queue) -> Vec<Cradle> {
    let mut all: Vec<Cradle> = (0..BRACKET)
        .map(state::hands_of)
        .map(|who| Cradle {
            name: match who {
                CONDUCTOR => "conductor",
                _ => "guest",
            },
            verb: "Hand to",
            year: Year::Then,
            accepts: HEADS.iter().map(|(item, _)| *item).collect(),
            wrong: "",
            rest: Pose3::new(people.all[who].head(), Quat::IDENTITY),
            focus: people.all[who].head() - Vec3::Y * 0.3,
            radius: 0.36,
        })
        .collect();
    all.push(Cradle {
        name: "bracket",
        verb: "Hang on",
        year: Year::Then,
        accepts: vec![SKY],
        wrong: "",
        rest: board::hung(0.0),
        focus: board::hung(0.0).position,
        radius: 0.34,
    });
    debug_assert_eq!(all.len(), CAST);
    all
}

/// The ground the rails came out of, where nobody goes while they hang over it: the empty track, and before
/// the nose of the car.
fn open_ground() -> [(Vec3, Vec3); 2] {
    [
        (Vec3::new(-4.65, 0.0, -20.5), Vec3::new(-1.78, 2.4, path::TORN[0] + 0.6)),
        (Vec3::new(2.05, 0.0, -6.95), Vec3::new(4.5, 1.4, path::TORN[1] + 0.35)),
    ]
}

/// The body of the wreck, and what sticks out in front of it no higher than its headlamp, where
/// something hangs.
pub(super) fn wreck_solids() -> [(Vec3, Vec3); 3] {
    let (x0, x1) = (TRACKS[0] - 1.25, TRACKS[0] + 1.25);
    let (z0, z1) = (WRECK_Z - tram::HALF_LEN, WRECK_Z + tram::HALF_LEN);
    [
        (Vec3::new(x0, 0.0, z0 - 0.45), Vec3::new(x1, 3.4, z1 - 0.02)),
        (Vec3::new(x0, 0.0, z1 - 0.02), Vec3::new(x1, 1.0, z1 + 0.45)),
        (
            Vec3::new(TRACKS[0] - 0.17, 1.0, z1 - 0.02),
            Vec3::new(TRACKS[0] + 0.1, 1.335, z1 + 0.22),
        ),
    ]
}

/// The way of somebody who knows: the things of today, the queue of 1988, the board of 1936.
fn revisit(visit: &Visit) -> Vec<Step> {
    let step = TRACKS[1] - tram::HALF_WID;
    if visit.lit.is_none() {
        // Nobody waits here on any other lap: to the tram, and in.
        return vec![
            Step::Wait(0.6),
            Step::WalkTo(Vec3::new(0.8, 0.0, 8.6)),
            Step::WalkTo(Vec3::new(1.2, 0.0, -3.0)),
            Step::WalkTo(Vec3::new(-0.2, 0.0, -6.4)),
            Step::WalkTo(Vec3::new(0.9, 0.0, DOOR_Z + 0.6)),
            Step::WalkTo(Vec3::new(step - 0.9, 0.0, DOOR_Z)),
            Step::LookAt(Vec3::new(TRACKS[1] + 0.5, 1.7, DOOR_Z - 2.6)),
            Step::Shot("again"),
            Step::WalkTo(Vec3::new(TRACKS[1] - 0.3, 0.0, DOOR_Z)),
        ];
    }
    let people = Queue::default();
    let chest = |who: usize| people.all[who].head() - Vec3::Y * 0.3;
    let beside = |who: usize| people.all[who].manner.feet() + Vec3::X * -1.15;
    let gate = Vec3::new(step, 1.5, DOOR_Z);
    let aisle = [Vec3::new(0.6, 0.0, 8.6), Vec3::new(0.0, 0.0, -3.0)];
    let shelf = Vec3::new(6.1, 0.0, 12.15);
    let office = Vec3::new(4.9, 0.0, 12.2);
    let mut steps = vec![
        Step::Wait(0.6),
        Step::Shot("late"),
        // Today: the shelf, and what lies on it.
        Step::WalkTo(Vec3::new(0.9, 0.0, 10.4)),
        Step::WalkTo(office),
        Step::WalkTo(Vec3::new(5.5, 0.0, 12.0)),
        Step::LookAt(lost::TOP + Vec3::new(-0.06, 0.02, 0.0)),
        Step::Wait(0.3),
        Step::Shot("late-shelf"),
        Step::WalkTo(shelf),
        Step::LookAtItem(PHONES),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(office),
        Step::WalkTo(aisle[0]),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::LookAt(Vec3::new(2.3, 1.3, -7.0)),
        Step::Shot("late-gate"),
        // 1988: everybody is there.
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.6),
        Step::Shot("late-queue"),
        Step::WalkTo(Vec3::new(0.9, 0.0, 4.1)),
        Step::LookAt(people.all[LIFEGUARD].head() - Vec3::Y * 0.35),
        Step::Shot("late-lifeguard"),
        Step::WalkTo(beside(LISTENER)),
        Step::LookAt(chest(LISTENER)),
        Step::Shot("late-walkman"),
        Step::Interact,
        Step::Wait(1.6),
        Step::Shot("late-headphones"),
        Step::LookAt(people.all[CONDUCTOR].head() - Vec3::Y * 0.1),
        Step::Wait(1.0),
        Step::Shot("late-conductor"),
    ];
    // While they wait: the ball, the boombox and the photo booth.
    let dancer = people.all[queue::DANCER].manner.feet();
    steps.extend([
        Step::WalkToItem(BALL),
        Step::LookAtItem(BALL),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-0.5, 0.0, -2.6)),
        Step::LookAt(people.all[queue::FIRST + 4].head()),
        Step::Throw,
        Step::Film {
            name: "late-ball",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.4),
        Step::Shot("late-ball"),
        Step::Wait(3.0),
        Step::WalkTo(booth::BOX - Vec3::X * 1.1),
        Step::LookAt(booth::BOX),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("late-music"),
        Step::LookAt(booth::BOX),
        Step::Interact,
        Step::WalkTo(dancer - Vec3::X * 2.4),
        Step::LookAt(dancer + Vec3::Y * 0.9),
        Step::Film {
            name: "late-spin",
            frames: 12,
            every: 0.3,
        },
        Step::Wait(1.0),
        Step::Shot("late-spin"),
        Step::WalkTo(aisle[0]),
        Step::WalkTo(Vec3::new(4.9, 0.0, 11.5)),
        Step::LookAt(booth::BUTTON),
        Step::Interact,
        Step::Wait(2.8),
        Step::Shot("late-booth"),
        Step::Wait(6.0),
        Step::LookAtItem(STRIP),
        Step::Wait(0.3),
        Step::Shot("late-strip"),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("late-photo"),
        Step::Wait(2.2),
        Step::Drop,
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(4.7, 0.0, 12.3)),
        Step::WalkTo(Vec3::new(4.7, 0.0, 14.3)),
        Step::LookAt(Vec3::new(6.95, 1.55, 16.6)),
        Step::Wait(0.3),
        Step::Shot("late-office"),
        Step::WalkTo(Vec3::new(4.7, 0.0, 12.3)),
        Step::WalkTo(aisle[0]),
    ]);
    // Back to today for the other two.
    steps.extend([
        Step::Goggles,
        Step::WalkTo(aisle[0]),
        Step::WalkTo(office),
        Step::WalkTo(shelf),
        Step::LookAtItem(SHADES),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(office),
        Step::WalkTo(Vec3::new(1.0, 0.0, CHAIR.z)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.5),
        Step::LookAt(people.all[LIFEGUARD].head() + Vec3::Y * 0.12),
        Step::Wait(0.2),
        Step::Throw,
        Step::Wait(1.8),
        Step::Shot("late-sunglasses"),
        Step::Goggles,
        Step::WalkTo(Vec3::new(-2.2, 0.0, 5.5)),
        Step::LookAtItem(CAP),
        Step::Wait(0.2),
        Step::Shot("late-cap"),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(aisle[1]),
        Step::WalkTo(Vec3::new(0.1, 0.0, -8.4)),
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.5),
        Step::LookAt(chest(CONDUCTOR)),
        Step::Interact,
        Step::Wait(1.2),
        Step::Shot("late-capped"),
        Step::WalkTo(Vec3::new(-1.3, 0.0, -4.4)),
        Step::LookAt(gate),
        Step::Wait(3.05),
        Step::Shot("late-boarding"),
        // 1936: the only thing in the shed that says where to.
        Step::Goggles,
        Step::Wait(1.0),
        Step::Goggles,
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::LookAt(stage::BOARD),
        Step::Wait(0.4),
        Step::Shot("late-stage"),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -15.3)),
        Step::LookAtItem(SKY),
        Step::Wait(0.3),
        Step::Shot("late-sky"),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -6.0)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::LookAt(state::NOSE - Vec3::Y * 0.2),
        Step::Shot("late-bracket"),
        Step::WalkTo(Vec3::new(1.9, 0.0, -5.3)),
        Step::LookAt(state::NOSE),
        Step::Interact,
        // From where it all comes together: the rails out of the floor, the car, and the way out.
        Step::WalkTo(Vec3::new(-0.6, 0.0, -3.5)),
        Step::LookAt(Vec3::new(-0.4, 2.9, -20.0)),
        // The conductor asks everybody in first; the car lets go at about 3.6 seconds.
        Step::Wait(2.6),
        Step::Shot("late-asks"),
        Step::Wait(3.0),
        Step::Shot("late-rise-2"),
        Step::Wait(3.0),
        Step::Shot("late-rise-5"),
        Step::Wait(3.0),
        Step::Shot("late-rise-8"),
        Step::Wait(3.0),
        Step::Shot("late-rise-11"),
        // Back into the shed, whose roof has begun to go.
        Step::LookAt(Vec3::new(0.6, 6.0, 20.0)),
        Step::Wait(2.6),
        Step::Shot("late-rise-14"),
        Step::LookAt(Vec3::new(-0.4, 4.4, -20.0)),
        Step::Wait(5.4),
        Step::Shot("late-rise-20"),
        Step::WalkTo(Vec3::new(-1.0, 0.0, -10.4)),
        Step::LookAt(Vec3::new(TRACKS[0], 3.4, -20.6)),
        Step::Wait(0.4),
        Step::Shot("late-rails"),
        Step::WalkTo(Vec3::new(-1.0, 0.0, -15.5)),
        Step::LookAt(Vec3::new(2.4, 2.8, -4.0)),
        Step::Wait(0.4),
        Step::Shot("late-hangs"),
        Step::Wait(9.0),
        Step::LookAt(Vec3::new(-1.6, 3.4, 8.0)),
        Step::Wait(0.4),
        Step::Shot("late-35"),
        Step::WalkTo(Vec3::new(-0.9, 0.0, DOOR_Z)),
        Step::LookAt(Vec3::new(TRACKS[1], 2.7, DOOR_Z)),
        Step::Shot("late-aboard"),
        Step::WalkTo(Vec3::new(TRACKS[1] - 0.3, 0.0, DOOR_Z)),
    ]);
    steps
}
