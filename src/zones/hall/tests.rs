//! What the hall promises: today it gives nothing away where the goggles are needed, every
//! mouth has its clue for every choice, and nothing solid ever changes.

mod budget;
mod gear;
mod light;
mod played;
mod shape;

use super::clues::JUMBLE;
use super::*;
use crate::assets::Assets;
use crate::interact::effects::Signals;
use crate::interact::runtime::ZoneRuntime;
use crate::interact::spec::{EffectKind, Trigger};
use crate::interact::viewer;
use crate::interact::{install, show_then};
use crate::player::{Player, collision_world};
use crate::route::Clue;
use crate::script::ScriptRunner;
use crate::zone::Visit;

/// The player is told that there is one right slide, and not which.
#[test]
fn the_hall_says_what_to_look_for() {
    let stage = Stage::new();
    let line = stage.zone.gameplay.puzzle.solved_objective;
    assert!(line.contains("One of them"), "{line:?}");
    assert!(!line.contains(|c: char| c.is_ascii_digit()), "{line:?}");
}

/// The hall as the game runs it, without its baked light.
struct Stage {
    zone: Zone,
}

/// One thing that is drawn: its node, its name, where it is and how it glows.
type Seen = (NodeId, String, [f32; 16], f32);

impl Stage {
    fn new() -> Self {
        let mut assets = Assets::new();
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "hall",
        };
        let mut zone = build(&mut ctx).expect("the hall builds");
        install(&mut zone);
        Self { zone }
    }

    /// Everything that is drawn, and the strength of every light, at a fixed time.
    fn look(&mut self, clue: Clue, then: bool) -> (Vec<Seen>, Vec<f32>) {
        let signals = Signals {
            then,
            goggles: true,
            astray: true,
            clue: Some(clue),
            ..Signals::default()
        };
        let mut walkers = collision_world(&self.zone.colliders);
        let mut runtime = ZoneRuntime::new(&self.zone.gameplay, &mut walkers);
        runtime.sense(0.1, &self.zone.gameplay, &signals, |_| false, false, false);
        // Twice: the animation reads what the effects wrote the frame before.
        for _ in 0..2 {
            if let Some(animate) = &mut self.zone.animate {
                animate(&mut self.zone.scene, 12.5);
            }
            runtime.write(
                &mut self.zone.scene,
                &self.zone.gameplay,
                |_| false,
                |_| false,
            );
        }
        let scene = &self.zone.scene;
        let seen = scene
            .meshes()
            .iter()
            .filter(|mesh| scene.graph().world_visible(mesh.node))
            .map(|mesh| {
                let name = scene.graph().node(mesh.node).map(|n| n.name.clone());
                (
                    mesh.node,
                    name.unwrap_or_default(),
                    scene.world_matrix(mesh.node).to_cols_array(),
                    mesh.material.emissive,
                )
            })
            .collect();
        let points = scene.point_lights().iter().map(|l| l.intensity);
        let spots = scene.spot_lights().iter().map(|l| l.intensity);
        (seen, points.chain(spots).collect())
    }

    /// Whether what is called `name` shows since the last look: water is no mesh.
    fn shows(&self, name: &str) -> bool {
        let scene = &self.zone.scene;
        let nodes = crate::interact::kit::find(scene, name);
        assert!(!nodes.is_empty(), "there is no {name}");
        nodes.iter().any(|node| scene.graph().world_visible(*node))
    }
}

fn clue(pick: usize, mouth: usize) -> Clue {
    Clue {
        pick,
        mouth,
        mercy: false,
    }
}

/// How many of `seen` are called `name` and in the hall, not put away far under it; and the mouth
/// of the first.
fn called(seen: &[Seen], name: &str) -> (usize, Option<usize>) {
    let mut found = seen
        .iter()
        .filter(|(_, n, m, _)| n == name && m[13] > -10.0);
    let first = found
        .next()
        .map(|(_, _, m, _)| (m[12] / PITCH + 4.0).round() as usize);
    (usize::from(first.is_some()) + found.count(), first)
}

#[test]
fn today_gives_nothing_away_where_the_goggles_are_needed() {
    let mut stage = Stage::new();
    let first = stage.look(clue(2, 0), false);
    for mouth in 1..MOUTHS {
        assert!(
            first == stage.look(clue(2, mouth), false),
            "the third choice looks different today when mouth {mouth} is right"
        );
    }

    // At the last choice the board names a number, and nothing else may differ.
    let mut split = |mouth: usize| {
        let (seen, lights) = stage.look(clue(3, mouth), false);
        let (board, rest): (Vec<Seen>, Vec<Seen>) = seen
            .into_iter()
            .partition(|(_, name, ..)| name == "board-number");
        assert_eq!(board.len(), 1, "one number on the board");
        assert_eq!(
            called(&rest, "plates-in-order").0,
            0,
            "the plates have gone"
        );
        assert_eq!(
            called(&rest, "plates-jumbled").0,
            0,
            "and say nothing today"
        );
        (board[0].0, (rest, lights))
    };
    let (mut numbers, first) = (Vec::new(), split(0));
    numbers.push(first.0);
    for mouth in 1..MOUTHS {
        let (number, rest) = split(mouth);
        assert!(
            rest == first.1,
            "mouth {mouth} shows in more than the number"
        );
        assert!(!numbers.contains(&number), "every mouth has its own number");
        numbers.push(number);
    }
}

/// How high the surface stands today at each visit, what there is on the floor, what drips.
#[test]
fn the_hall_is_never_found_as_it_was_left() {
    let mut stage = Stage::new();
    let mut found = Vec::new();
    for pick in 0..4 {
        let (seen, _) = stage.look(clue(pick, 4), false);
        let high = seen.iter().find(|(_, name, ..)| name == "air-surface");
        let high = high.expect("the surface is there").2[13];
        assert!((high - level::of_visit(pick)).abs() < 1e-4, "{high}");
        let wet = ["hall-flood", "hall-drips"].map(|name| stage.shows(name));
        found.push((high.to_bits(), wet));
        stage.look(clue(pick, 4), true);
        for name in ["hall-flood", "hall-drips"] {
            assert!(!stage.shows(name), "{name} in 1988");
        }
    }
    for k in 1..4 {
        assert!(!found[..k].contains(&found[k]), "visit {k} is an old one");
    }
}

/// In 1988 as today, no thing on the floor stands nearer to the right slide than to another.
#[test]
fn what_people_left_lies_the_same_whichever_slide_is_right() {
    let mut stage = Stage::new();
    let left = |seen: Vec<Seen>| -> Vec<Seen> {
        let mut seen = seen;
        seen.retain(|(_, name, ..)| name.starts_with("sunday-"));
        seen
    };
    let first = left(stage.look(clue(0, 0), true).0);
    assert!(first.len() >= 7, "{}", first.len());
    for (pick, mouth) in (0..4).flat_map(|pick| (0..MOUTHS).map(move |mouth| (pick, mouth))) {
        assert!(left(stage.look(clue(pick, mouth), true).0) == first);
        assert!(left(stage.look(clue(pick, mouth), false).0).is_empty());
    }
}

#[test]
fn every_choice_has_its_clue_for_every_mouth() {
    let mut stage = Stage::new();
    for mouth in 0..MOUTHS {
        let (seen, _) = stage.look(clue(0, mouth), false);
        assert_eq!(called(&seen, "hall-stream"), (1, Some(mouth)));
        assert_eq!(called(&seen, "hall-spill"), (1, Some(mouth)));
        assert_eq!(called(&seen, "hall-glimmer"), (1, Some(mouth)));
        for wet in ["hall-spray", "hall-mist", "hall-breath"] {
            assert_eq!(called(&seen, wet).0, 1, "{wet} at one slide");
        }

        let (seen, _) = stage.look(clue(1, mouth), false);
        for wet in ["hall-stream", "hall-spray", "hall-breath", "hall-glimmer"] {
            assert_eq!(called(&seen, wet).0, 0, "{wet} with no slide running");
        }
        let strung: Vec<f32> = seen
            .iter()
            .filter(|(_, name, m, _)| name == "hanging-ring" && m[13] > 0.0)
            .map(|(_, _, m, _)| m[12])
            .collect();
        assert_eq!(strung.len(), RINGS, "one line of rings");
        let at = strung[RINGS - 1];
        assert!(
            (at - super::mouth(mouth).x).abs() < 0.2,
            "{at} for mouth {mouth}"
        );

        let (seen, _) = stage.look(clue(2, mouth), true);
        assert_eq!(called(&seen, "closed-chain").0, MOUTHS - 1);
        assert_eq!(called(&seen, "closed-board").0, MOUTHS - 1);
        assert_eq!(called(&seen, "open-mat"), (1, Some(mouth)));
        assert_eq!(called(&seen, "open-board"), (1, Some(mouth)));

        let (seen, _) = stage.look(clue(3, mouth), true);
        assert_eq!(called(&seen, "plates-jumbled").0, 1);
        assert_eq!(called(&seen, "plates-then").0, 0);
        assert_eq!(called(&seen, "board-number").0, 1);
    }
}

#[test]
fn what_marks_each_mouth_is_of_today_and_says_nothing() {
    let mut stage = Stage::new();
    let kept = |seen: Vec<Seen>| -> Vec<Seen> {
        let mut seen = seen;
        seen.retain(|(_, name, ..)| name.starts_with("keep-"));
        seen
    };
    let first = kept(stage.look(clue(0, 0), false).0);
    assert!(first.len() >= 10);
    for (pick, mouth) in (0..4).flat_map(|pick| (0..MOUTHS).map(move |mouth| (pick, mouth))) {
        assert!(
            kept(stage.look(clue(pick, mouth), false).0) == first,
            "something left at a mouth has moved for choice {pick}, mouth {mouth}"
        );
        assert!(kept(stage.look(clue(pick, mouth), true).0).is_empty());
    }
    // One walks up the middle of a trough, past what lies in it.
    let scene = &stage.zone.scene;
    for mesh in scene.meshes() {
        let name = scene.graph().node(mesh.node).map(|n| n.name.clone());
        let name = name.unwrap_or_default();
        if !name.starts_with("keep-") {
            continue;
        }
        for v in mesh.geometry.to_mesh_data().vertices {
            let p = scene
                .world_matrix(mesh.node)
                .transform_point3(Vec3::from(v.pos));
            let off = p.x - (p.x / PITCH).round() * PITCH;
            let above = p.y - trough::section(p.z).floor;
            assert!(
                !(-7.9..trough::END).contains(&p.z) || off.abs() > 0.2 || above < 0.06,
                "{name} is in the way at {p}"
            );
        }
    }
}

#[test]
fn the_plates_carry_their_numbers_in_the_shots_of_1988() {
    let mut stage = Stage::new();
    let shown = |stage: &Stage, name: &str| {
        let scene = &stage.zone.scene;
        let nodes = crate::interact::kit::find(scene, name);
        assert_eq!(nodes.len(), 1, "{name}");
        scene.graph().world_visible(nodes[0]) && scene.world_matrix(nodes[0]).w_axis.y > -1.0
    };
    assert!(shown(&stage, "plates-in-order") && !shown(&stage, "plates-then"));
    show_then(&mut stage.zone);
    assert!(shown(&stage, "plates-then"));
    assert!(!shown(&stage, "plates-in-order") && !shown(&stage, "plates-jumbled"));
}

#[test]
fn no_stain_is_on_the_ceiling_twice() {
    let laid = ceiling::laid();
    let mut stained: Vec<ceiling::Put> = laid.into_iter().filter(|put| put.stained()).collect();
    let all = stained.len();
    assert!((16..=48).contains(&all), "{all} stained tiles");
    stained.sort_unstable();
    stained.dedup();
    assert_eq!(stained.len(), all, "the same stain the same way round");
}

#[test]
fn a_drop_comes_down_to_the_air_and_no_further() {
    let (from, to) = tenth::fall();
    assert!((to.y - air::AIR).abs() < 1e-4 && from.y > air::AIR + 0.5);
    for tick in 0..2000 {
        let time = tick as f32 * 0.01;
        for place in 0..tenth::PLACES {
            let (at, since) = motion::last_hit(place, time, from, to);
            assert!((0.0..4.5).contains(&since), "{since}");
            let (drop, _) = motion::drop_at(place * 3, time, from, to);
            assert!(drop.y >= air::AIR, "the drop is at {drop}");
            if since < 0.2 {
                assert!(drop.y < air::AIR + 0.1, "the drop is at {drop}");
                assert!((drop.x - at.x).hypot(drop.z - at.z) < 1e-3);
            }
        }
    }
}

#[test]
fn everything_loose_floats_at_one_height() {
    let stage = Stage::new();
    let play = &stage.zone.gameplay;
    let hall = play.waters.last().expect("the hall is full");
    assert!((hall.max.y - air::AIR).abs() < 1e-4);
    // The bucket is the one thing that stands.
    for item in play.items.iter().filter(|i| i.name != "mop bucket") {
        assert!(item.nature.density < 1.0, "a {} sinks", item.name);
        let half = if item.nature.ball {
            item.half.x
        } else {
            item.half.y
        };
        let rest = air::AIR + half * (1.0 - 2.0 * item.nature.density);
        let home = item.home.position;
        assert!(
            (home.y - rest).abs() < 0.02,
            "a {} is put at {} and floats at {rest}",
            item.name,
            home.y
        );
        // Nothing is moored in a column.
        for column in shell::COLUMNS {
            let off = (Vec2::new(home.x, home.z) - column).abs();
            let wide = item.half.x.max(item.half.z) + 0.22;
            assert!(off.x > wide || off.y > wide, "a {} at {home}", item.name);
        }
    }
}

#[test]
fn a_hit_on_the_sign_brings_a_tile_down_as_far_as_the_air() {
    let mut stage = Stage::new();
    let lowest = |stage: &Stage| {
        let scene = &stage.zone.scene;
        let fallen = crate::interact::kit::find(scene, "hall-fallen");
        let high = |node: &NodeId| scene.world_matrix(*node).w_axis.y;
        let up = fallen.iter().filter(|node| high(node) > 2.0).count();
        let least = fallen.iter().map(high).fold(f32::MAX, f32::min);
        (up, least)
    };
    let cue = stage
        .zone
        .gameplay
        .effects
        .iter()
        .find_map(|effect| match effect.kind {
            EffectKind::Move { node, .. } if effect.trigger == Trigger::Struck(0) => Some(node),
            _ => None,
        })
        .expect("the sign tells the ceiling");
    let run = |stage: &mut Stage, from: f32, seconds: f32| {
        for tick in 0..(seconds * 60.0) as i32 {
            if let Some(animate) = &mut stage.zone.animate {
                animate(&mut stage.zone.scene, from + tick as f32 / 60.0);
            }
        }
    };
    run(&mut stage, 1.0, 1.0);
    let before = lowest(&stage).0;
    if let Some(t) = stage.zone.scene.transform_mut(cue) {
        t.position.x = 1.0;
    }
    run(&mut stage, 2.0, 8.0);
    let (after, least) = lowest(&stage);
    assert_eq!((before, after), (2, 1), "one of two tiles has come down");
    assert!(least > air::AIR - 0.12, "and lies at {least}");
}

#[test]
fn the_queue_grows_by_one_pair_of_shoes_for_every_right_slide() {
    let mut stage = Stage::new();
    for found in 0..4 {
        let (seen, _) = stage.look(clue(found, 6), false);
        assert_eq!(called(&seen, "shoes-upper").0, found);
        assert_eq!(called(&seen, "shoes-sole").0, found);
        let (then, _) = stage.look(clue(found, 6), true);
        assert_eq!(called(&then, "shoes-upper").0, 0, "nobody had gone yet");
    }
}

#[test]
fn whoever_the_counter_lets_in_goes_to_the_basin_and_to_no_mouth() {
    let mut stage = Stage::new();
    let scene = &mut stage.zone.scene;
    let cue = scene.add_group("cue", Transform::IDENTITY);
    let visitor = Visitor::build(scene, cue);
    let steps = visitor.steps();
    assert!(steps.len() > 20);
    for step in steps {
        assert!(step.y > 0.9, "a print at {step}, towards the slides");
        for column in shell::COLUMNS {
            assert!(
                (*step - column).abs().max_element() > 0.45,
                "{step} is in a column"
            );
        }
    }
    let last = steps[steps.len() - 1];
    assert!(shell::inside_basin(last), "they end at {last}");
    // Within a hand's reach of the tenth slide, in front of its lip.
    let (lip, way) = tenth::lip();
    let off = last - Vec2::new(lip.x, lip.z);
    assert!((0.3..0.7).contains(&off.length()), "{off} from the lip");
    assert!(off.dot(Vec2::new(way.x, way.z)) > 0.3, "behind the lip");
}

#[test]
fn the_tenth_slide_takes_their_weight_and_comes_to_rest() {
    assert!(tenth::under_weight(0.0).angle_between(Quat::IDENTITY) < 1e-3);
    let (lip, _) = tenth::lip();
    let arm = lip - tenth::PIN;
    let moved = |since: f32| (tenth::under_weight(since) * arm).distance(arm);
    let most = (0..60).map(|k| moved(k as f32 * 0.25)).fold(0.0, f32::max);
    assert!((0.2..0.6).contains(&most), "its lip moves {most} m");
    // It goes down under them, and hardly higher than it was once they have gone.
    let height = |since: f32| (tenth::under_weight(since) * arm).y - arm.y;
    let heights = || (0..60).map(|k| height(k as f32 * 0.25));
    let (low, high) = heights().fold((0.0, 0.0), |(l, h): (f32, f32), y| (l.min(y), h.max(y)));
    assert!(low < -0.18 && high < 0.1, "from {low} to {high} m");
    assert!((1..5).all(|k| height(k as f32 * 0.25) < 0.0));
    for k in 0..60 {
        let t = k as f32 * 0.25;
        assert!(
            (moved(t + 0.016) - moved(t)).abs() < 0.03,
            "a jump at {t} s"
        );
    }
    assert!(moved(15.0) < 1e-3);
}

#[test]
fn after_two_misses_the_lamp_over_the_right_mouth_is_the_bright_one() {
    let mut stage = Stage::new();
    for pick in 0..4 {
        for mouth in 0..MOUTHS {
            let kind = Clue {
                mercy: true,
                ..clue(pick, mouth)
            };
            let (_, lights) = stage.look(kind, false);
            for other in (0..MOUTHS).filter(|other| *other != mouth) {
                assert!(
                    lights[other] < lights[mouth] * 0.4,
                    "{other} next to {mouth}"
                );
            }
        }
    }
}

#[test]
fn the_jumbled_numbers_cannot_be_counted_out() {
    let mut sorted = JUMBLE;
    sorted.sort_unstable();
    assert_eq!(sorted, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    for (index, number) in JUMBLE.into_iter().enumerate() {
        assert_ne!(number, index + 1, "counted from the left");
        assert_ne!(number, MOUTHS - index, "counted from the right");
    }
}

#[test]
fn no_node_is_shown_by_two_effects_and_nothing_solid_changes() {
    let stage = Stage::new();
    let play = &stage.zone.gameplay;
    let mut shown: Vec<NodeId> = play
        .effects
        .iter()
        .filter_map(|effect| match effect.kind {
            EffectKind::Show(node) => Some(node),
            _ => None,
        })
        .collect();
    let all = shown.len();
    shown.sort_unstable();
    shown.dedup();
    assert_eq!(shown.len(), all, "a node has two effects that show it");
    assert!(play.colliders.is_empty() && play.gate.is_empty());
    assert!(play.sockets.iter().all(|socket| socket.solid.is_none()));
    assert!(play.items.len() >= 8 && play.toys.len() >= 2);
}

#[test]
fn the_shelf_has_room_for_the_goggles_within_reach() {
    let stage = Stage::new();
    let at = lost::GOGGLES;
    // What the goggles take up, ears and all.
    let (lo, hi) = (
        at + Vec3::new(-0.14, 0.004 - viewer::REST, -0.06),
        at + Vec3::new(0.14, 0.26, 0.06),
    );
    let scene = &stage.zone.scene;
    let goggles = &stage
        .zone
        .gameplay
        .goggles
        .as_ref()
        .expect("a pair lies there")
        .parts;
    for mesh in scene
        .meshes()
        .iter()
        .filter(|mesh| !goggles.contains(&mesh.node))
    {
        let world = scene.world_matrix(mesh.node);
        let inside = mesh.geometry.to_mesh_data().vertices.iter().any(|v| {
            let p = world.transform_point3(Vec3::from(v.pos));
            p.cmpgt(lo).all() && p.cmplt(hi).all()
        });
        let name = scene.graph().node(mesh.node).map(|n| n.name.clone());
        assert!(!inside, "{name:?} is in the way");
    }
    assert!((lo.y - 1.4).abs() < 0.01 && hi.y < 1.75);
    assert!(
        at.distance(Vec3::new(at.x, 1.62, NEAR - 0.6)) < 0.8,
        "within reach"
    );
}

#[test]
fn the_walk_reaches_every_mouth_from_every_choice() {
    const DT: f32 = 1.0 / 60.0;
    let stage = Stage::new();
    let zone = &stage.zone;
    let world = collision_world(&zone.colliders);
    let script = zone.revisit.expect("the hall has a script");
    for (pick, take) in (0..4).flat_map(|pick| (0..MOUTHS).map(move |take| (pick, take))) {
        for start in [zone.spawn, zone.arrival] {
            let visit = Visit {
                lit: None,
                reels: 0,
                clue: Some(clue(pick, take)),
                take,
            };
            let mut walk = ScriptRunner::new(script(&visit));
            let mut player = Player::at(start);
            let exit = zone.exits[take];
            let mut there = false;
            while !there && !walk.finished() {
                let input = walk.tick(DT, &player.view()).input;
                player.step(DT, &input, &world);
                let off = (player.view().feet - exit.trigger_center).abs();
                there = off.cmple(exit.trigger_half + Vec3::splat(0.05)).all();
                assert!(
                    walk.stuck().is_empty(),
                    "choice {pick}, mouth {take}: {:?}",
                    walk.stuck()
                );
            }
            // The last step ends within the mouth's reach, where the game takes over.
            let left = player.view().feet.distance(exit.trigger_center);
            assert!(
                there || left < 1.2,
                "choice {pick}, mouth {take}: {left} m short"
            );
        }
    }
}
