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
mod beam;
mod blind;
mod board;
mod booth;
mod bunting;
mod dust;
mod fresh;
mod gear;
mod glass;
mod heard;
mod lost;
mod lid;
mod light;
mod loose;
mod office;
mod path;
mod petals;
mod planks;
mod play;
mod queue;
mod rails;
mod rubble;
mod saloon;
mod scene;
pub(super) mod sheet;
mod sky;
mod sparing;
mod stage;
mod state;
mod steps;
mod tunnel;
mod walk;
mod worn;
#[cfg(test)]
mod tests;

use relic::prelude::*;

use super::{Mats, TRACKS, WRECK_Z, clutter, tram, yard};
use crate::interact::PuzzleBuilder;
use crate::interact::fall::Fall;
use crate::interact::film::{Cradle, Deck, FilmSet, Thing, Year, run_by};
use crate::interact::spec::{Effect, EffectKind, Gameplay, Item, Mark, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::links::late::night;
use crate::shared::Shared;
use crate::zone::{BuildCtx, BuildResult, Collider, Zone};
pub(super) use apart::{Built, Groups};
pub(crate) use lost::{CAP_SITS, cap_parts as conductors_cap};
use queue::{LIFEGUARD, Queue};
use state::{
    BALL, BRACKET, CAP, HEADS, HIGH_CHAIR, Late, OLD, OLD_BALL, PHONES, SHADES, SKY, STRIP,
};

/// How a thing falls that somebody holds out: not at all, it hangs over the hand that is not there.
const HANGS: Fall = Fall {
    way: Vec3::NEG_Y,
    weight: 0.0,
};

/// How the board of the film falls anywhere but on its set: like a board.
const DROPS: Fall = Fall {
    way: Vec3::NEG_Y,
    weight: 1.0,
};

/// The materials all of it is made in.
struct Kit {
    stuff: Stuff,
    /// The sides of the oil drums.
    drum: StandardMaterial,
    /// The enamel of the boards that show the way.
    way: StandardMaterial,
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
    /// What is over the heads in the car.
    overhead: night::Overhead,
    /// The arched windows.
    windows: Vec<(f32, f32)>,
    /// The bulbs under the roof that burn again.
    bulbs: [Vec3; lost::BURN.len()],
}

/// What of the shed of today the last evening moves or does without.
pub(super) struct Today {
    /// The meshes of the tram that leaves.
    pub car: Vec<NodeId>,
    /// Those of them with its roof in it.
    pub lid: [Vec<NodeId>; 3],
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
    let stuff = Stuff::new(ctx, &mut zone.scene);
    let kit = Kit {
        overhead: night::overhead(&mut zone.scene, ctx, saloon::windows(), stuff.matt(0x8a2f2a))?,
        stuff,
        sheet,
        canvas: sheet
            .with_double_sided(true)
            .with_roughness(0.95)
            .with_color_hex(0xf2f2f2),
        way: StandardMaterial { emissive_map: mats.waysign.albedo_map, ..mats.waysign }.with_emissive(0.25),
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
    zone.animate = Some(Box::new(move |scene, time| {
        if let Some(show) = &*drawn.borrow() {
            show.draw(scene, &played.borrow(), time);
        }
    }));
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        let mut gameplay = plan(scene);
        show.replace(Some(add(scene, &kit, then, &mut gameplay, &late)));
        gameplay
    }));
    zone.revisit = Some(walk::revisit);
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
        // On a drum by the photo booth: out of everybody's way, and nobody's foot kicks it from there.
        BALL => Pose3::new(Vec3::new(5.6, 1.09, 9.6), Quat::from_rotation_y(1.2)),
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
    let lights = toys[0].parts[3];
    let radio = [toys[0].parts[0], toys[0].parts[1], lights];
    things::tiny(scene, lights);
    let plays = Trigger::Flag(state::flags::PLAYS);
    gameplay.effects.push(Effect::new(plays, 0.0, EffectKind::Show(lights)));
    gameplay.toys.extend(toys);
    let air = loose::decks(&then.drums.0);
    let parts: Vec<NodeId> = gameplay.items.iter().flat_map(|item| item.parts.iter().copied()).collect();
    let show = scene::build(scene, kit, then, (strip, radio), &parts, &mut gameplay.effects);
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
        radius: 0.60,
        step: None,
        parts: Vec::new(),
    });

    let mut years = vec![Thing::today(1.5).unmarked(); OLD];
    years.extend([Thing::today(1.2).waiting().unmarked(); 3]);
    // White letters on black enamel: a grey patch round it would be seen through the dash it hangs on.
    years.push(Thing::prop(1.0).waiting().unmarked().black_and_white());
    // Only the ball itself keeps its colours on film, and not the shelf it is carried past.
    let of_summer = Thing::of(Year::Then).waiting().unmarked();
    years.extend([of_summer, Thing { glow: 0.30, ..of_summer }]);
    let wall = |(from, to): (Vec3, Vec3)| Collider::aabb(from, to);
    let gate_x = TRACKS[1] - tram::HALF_WID - 0.03;
    let [gate, far_gate] = queue::DOORS.map(|z| {
        (
            Vec3::new(gate_x - 0.10, 0.0, z - 0.52),
            Vec3::new(gate_x + 0.06, tram::FLOOR + 2.0, z + 0.52),
        )
    });
    let shut = queue::DOORS.map(|z| {
        wall((
            Vec3::new(gate_x - 0.10, tram::FLOOR, z - 0.52),
            Vec3::new(gate_x, tram::FLOOR + 2.0, z + 0.52),
        ))
    });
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
            .chain(open_ground().into_iter().chain(steps::solids()).chain([yard::doorway(TRACKS[1])]).chain(planks::solids()).chain([far_gate]).map(wall))
            .collect(),
        decks: car.into_iter().chain(air).chain([shut.to_vec(), blind::stands()]).map(|solids| Deck { solids }).collect(),
        apart: true,
        stays_grey: true,
        // Small things, in hands and on hooks that nobody gets quite close to.
        reach: Some(3.1),
        grasp: 0.12,
        machine: Some(run_by(late)),
        ..FilmSet::default()
    });
    show
}

/// The hands of everybody in reach, and the brackets of the car. Whoever comes with the board and looks anywhere at the
/// front of the car, from a few steps away, may hang it there.
fn cradles(people: &Queue) -> Vec<Cradle> {
    let mut all: Vec<Cradle> = (0..BRACKET)
        .map(state::hands_of)
        .map(|who| Cradle {
            name: state::called(who),
            verb: "Hand to",
            year: Year::Then,
            accepts: HEADS.iter().map(|(item, _)| *item).collect(),
            wrong: "",
            rest: Pose3::new(people.all[who].head(), Quat::IDENTITY),
            focus: people.all[who].head() - Vec3::Y * 0.3,
            radius: 0.14,
        })
        .collect();
    all.extend((0..state::ENDS.len()).map(|end| Cradle {
        name: "bracket",
        verb: "Hang on",
        year: Year::Then,
        accepts: vec![SKY],
        wrong: "",
        rest: board::hung(end, 0.0),
        focus: board::hung(end, 0.0).position,
        radius: 1.3,
    }));
    debug_assert_eq!(all.len(), BRACKET + state::ENDS.len());
    all
}

/// The ground the rails came out of, where nobody goes while they hang over it: the empty track, and before
/// the nose of the car, and all along under that, no higher than its floor.
fn open_ground() -> [(Vec3, Vec3); 3] {
    [
        (Vec3::new(-4.65, 0.0, -20.5), Vec3::new(-1.78, 2.4, path::TORN[0] + 0.6)),
        (Vec3::new(2.05, 0.0, -6.95), Vec3::new(4.5, 1.4, path::TORN[1] + 0.35)),
        (Vec3::new(2.05, 0.0, -20.5), Vec3::new(4.5, 0.6, -6.95)),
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
