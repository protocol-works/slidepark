//! Terminus played in the game itself, by the script and off it.

mod guests;
mod later;
mod naive;
mod newcomers;
mod players;

use relic::prelude::*;

use super::state::{BALL, RING, SLABS};
use super::{plan, script};
use crate::bake::BakeQuality;
use crate::game::{Game, Mode};
use crate::input::Input;
use crate::route::Later;
use crate::script::{ScriptRunner, Step};
use crate::world::{LoadOptions, World};
use crate::zone::Visit;
use crate::zones::TERMINUS;

const DT: f32 = 1.0 / 60.0;

/// What the script is told on visit `lit`.
fn visit(lit: u8) -> Visit {
    Visit {
        clue: None,
        reels: 0,
        lit: Some(lit),
        take: usize::from(lit),
    }
}

struct Night(Game);

impl Night {
    fn new(lit: u8) -> Self {
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(TERMINUS),
            ..LoadOptions::default()
        })
        .expect("Terminus builds");
        let game = Game::start_in_zone(world, TERMINUS).expect("starts");
        Self(game.at_later(Later::Late(lit)))
    }

    /// Plays `steps`; returns whether they were done before `there`.
    fn play(&mut self, steps: Vec<Step>, there: impl Fn(&Self) -> bool) -> bool {
        let mut walk = ScriptRunner::new(steps);
        for _ in 0..60 * 200 {
            if there(self) {
                return true;
            }
            if walk.finished() {
                return false;
            }
            let mut view = self.0.player().view();
            view.item = walk.seeks().and_then(|item| self.0.item_at(item));
            let input = walk.tick(DT, &view).input;
            self.0.step(DT, &input);
            self.0.prepare_frame();
        }
        panic!(
            "the player is stuck at {}: {}",
            self.0.player().feet,
            self.0.hud().objective
        );
    }

    fn walk(&mut self, steps: impl IntoIterator<Item = Step>) {
        self.play(steps.into_iter().collect(), |_| false);
    }

    fn done(&self) -> usize {
        let gameplay = &self.0.world.zone(TERMINUS).expect("loaded").zone.gameplay;
        self.0.play().progress(TERMINUS, gameplay).0
    }

    fn feet(&self) -> Vec3 {
        self.0.player().feet
    }
}

/// Each visit can be played to the end, and ends in the mouth whose turn it is.
#[test]
fn every_visit_leads_to_its_mouth() {
    for lit in 0..4 {
        let mut night = Night::new(lit);
        let visit = visit(lit);
        let mouth = plan::exits()[usize::from(lit)].mouth;
        let there = |night: &Night| matches!(night.0.mode(), Mode::Enter { .. });
        assert!(
            night.play(script::again(&visit), there),
            "visit {lit}: the script ends at {}, {} steps are done",
            night.feet(),
            night.done()
        );
        assert!(night.feet().distance(mouth) < 4.0, "visit {lit}");
    }
}

/// A ring that was taken in dry air pulls upwards in the hand as soon as the goggles are switched, hangs down again when
/// they are switched back, and lifts the basket all the same.
#[test]
fn a_ring_turns_in_the_hand_with_the_goggles() {
    let mut night = Night::new(0);
    let hook = plan::hook();
    let all = script::first();
    let swims = all
        .iter()
        .position(|step| matches!(step, Step::Shot("beside")))
        .expect("the diamond is on by then");
    night.walk(all[..swims].to_vec());
    night.walk([
        Step::Goggles,
        Step::Wait(1.5),
        Step::WalkTo(Vec3::new(-10.6, 0.0, 3.4)),
        Step::WalkToItem(RING),
        Step::LookAtItem(RING),
        Step::Interact,
        Step::Wait(0.5),
    ]);
    let says = |night: &Night| night.0.hud().objective;
    for _ in 0..2 {
        assert!(says(&night).contains("only hangs down"), "{}", says(&night));
        night.walk([Step::Goggles, Step::Wait(0.2)]);
        assert!(says(&night).starts_with("It pulls"), "{}", says(&night));
        night.walk([Step::Wait(1.0), Step::Goggles, Step::Wait(1.0)]);
    }
    night.walk([Step::Goggles, Step::Wait(1.0)]);
    let before = night.done();
    night.walk([
        Step::SwimTo(hook - plan::THROUGH[0] * 1.5),
        Step::LookAt(hook),
        Step::Wait(0.5),
        Step::Interact,
        Step::Wait(6.5),
    ]);
    assert_eq!(night.done(), before + 1, "{}", night.0.hud().objective);
}

/// Taking the diamond off half way up the tower ends on the setts, on one's feet.
#[test]
fn the_wall_lets_go_gently() {
    let mut night = Night::new(2);
    let all = script::again(&visit(2));
    let up = all
        .iter()
        .position(|step| matches!(step, Step::Shot("window")))
        .expect("the script goes by the window");
    night.walk(all[..up].to_vec());
    assert!(night.feet().y > 4.0, "{}", night.feet());
    night.walk([Step::Goggles, Step::Wait(3.0)]);
    assert!(night.feet().y < 0.2, "{}", night.feet());
    night.walk([
        Step::WalkTo(plan::TOWER - Vec3::Z * 1.5),
        Step::Goggles,
        Step::Wait(1.0),
        Step::WalkTo(plan::TOWER + Vec3::Y * 3.0),
    ]);
    assert!(night.feet().y > 2.5, "one can go up again");
}

/// Whichever way one gets on to the wall and off it, one's eyes are where they were. On it one looks along the street,
/// whatever one looked at before, and off it at the same as before.
#[test]
fn the_eyes_stay_where_they_are() {
    let mut night = Night::new(2);
    night.walk([Step::Wait(9.0)]);
    let foot = |x: f32, z: f32| plan::TOWER + Vec3::new(x, 0.0, -z);
    let ticks = |night: &mut Night, steps: Vec<Step>| {
        let mut walk = ScriptRunner::new(steps);
        let mut turned = 0;
        while !walk.finished() {
            let view = night.0.player().view();
            let was = (night.0.player().eye(), night.0.player().look_dir());
            let up = night.0.player().up();
            let input = walk.tick(DT, &view).input;
            night.0.step(DT, &input);
            let now = night.0.player();
            if now.up().dot(up) < 0.5 {
                turned += 1;
                let (moved, looks) = (now.eye() - was.0, now.look_dir().dot(was.1));
                // Only somebody nearer to the wall than they are tall has to be taken off it, straight out.
                let short = (plan::TOWER.z - was.0.z - crate::player::EYE_HEIGHT).min(0.0);
                let out = if up.y > 0.5 { short } else { 0.0 };
                assert!(
                    (moved - Vec3::Z * out).length() < 0.05,
                    "the eyes went by {moved}"
                );
                if up.y > 0.5 {
                    let look = now.look_dir();
                    assert!(look.y > 0.9 && look.x.abs() < 1e-3, "it looks along {look}");
                } else {
                    assert!(looks > 0.9995, "the view turned: {looks}");
                }
            }
        }
        turned
    };
    // With the diamond: close by, off to a side, and from so far that one falls a little.
    for (x, z) in [(0.0, 1.1), (1.6, 1.4), (-0.9, 2.9)] {
        night.walk([
            Step::WalkTo(foot(x, z)),
            Step::LookAt(foot(0.6, 0.0) + Vec3::Y * 4.0),
            Step::Wait(0.5),
        ]);
        let on = vec![Step::Goggles, Step::Wait(1.5)];
        assert_eq!(ticks(&mut night, on), 1, "on the wall from {x}, {z}");
        let off = vec![Step::Goggles, Step::Wait(1.5)];
        assert_eq!(ticks(&mut night, off), 1, "off it from {x}, {z}");
    }
    // And by pushing against it with the diamond on from before.
    night.walk([
        Step::WalkTo(foot(-3.4, 6.0)),
        Step::Goggles,
        Step::Wait(1.0),
    ]);
    let pushes = vec![
        Step::WalkTo(foot(0.7, 1.2)),
        Step::LookAt(foot(0.2, 0.0) + Vec3::Y * 2.0),
        Step::WalkTo(foot(0.7, 0.0)),
    ];
    let mut walk = ScriptRunner::new(pushes);
    let mut turned = false;
    for _ in 0..60 * 20 {
        let view = night.0.player().view();
        let was = night.0.player().eye();
        let up = night.0.player().up();
        let input = walk.tick(DT, &view).input;
        night.0.step(DT, &input);
        let now = night.0.player();
        if now.up().dot(up) < 0.5 {
            turned = true;
            let moved = now.eye() - was;
            assert!(
                moved.truncate().length() < 0.05 && moved.z < 0.05,
                "{moved}"
            );
            break;
        }
    }
    assert!(turned, "one gets on to it by walking at it");
}

/// The pot does not lift anybody who stands on the lid.
#[test]
fn nobody_is_lifted_by_a_flower_pot() {
    let mut night = Night::new(2);
    let mut steps = script::again(&visit(2));
    let opens = (steps.iter())
        .position(|step| matches!(step, Step::Shot("holder")))
        .expect("the script takes the pot there");
    steps.truncate(opens);
    let lid = plan::TOWER + Vec3::Y * (plan::HATCH - 0.7);
    steps.extend([
        Step::WalkTo(lid + Vec3::X * 0.3),
        Step::LookAt(super::third::holder(0.0)),
        Step::Interact,
        Step::Wait(3.0),
    ]);
    night.walk(steps);
    let before = night.done();
    night.walk([Step::WalkTo(plan::TOWER + Vec3::Y * 7.8), Step::Wait(3.0)]);
    assert_eq!(night.done(), before + 1, "{}", night.0.hud().objective);
}

/// Nothing one can carry off is lost for good.
#[test]
fn what_is_thrown_over_the_edge_comes_back() {
    for (lit, item) in [(1, SLABS[1]), (0, BALL), (1, BALL)] {
        let mut night = Night::new(lit);
        if lit == 1 && item == BALL {
            // Out of the air it is plucked while time stands still.
            night.walk([Step::Wait(0.5), Step::Goggles, Step::Wait(1.5)]);
        }
        let home = night.0.item_at(item).expect("it is there");
        night.walk([
            Step::WalkToItem(item),
            Step::LookAtItem(item),
            Step::Interact,
            Step::Wait(0.4),
            Step::WalkTo(Vec3::new(-15.5, 0.0, 18.6)),
            Step::LookAt(Vec3::new(-15.5, 4.0, 40.0)),
            Step::Throw,
            Step::Wait(6.0),
        ]);
        let lies = night.0.item_at(item).expect("it is there again");
        assert!(lies.y > -1.0, "{item} is at {lies}, it was at {home}");
        night.0.step(DT, &Input::default());
    }
}

fn triangles(geometry: &Geometry) -> usize {
    match geometry {
        Geometry::Custom(mesh) => mesh.triangle_count(),
        _ => 0,
    }
}

/// The last visit, both ends of the hall and everybody in it, which is more than one ever sees at once:
/// whoever adds to it learns here what is dearest.
#[test]
fn it_is_not_made_of_too_much() {
    let mut night = Night::new(3);
    night.walk([Step::Wait(20.0)]);
    let scene = &night.0.world.zone(TERMINUS).expect("loaded").zone.scene;
    let mut costs = std::collections::BTreeMap::<String, usize>::new();
    let singles = (scene.meshes().iter()).map(|mesh| (mesh.node, triangles(&mesh.geometry)));
    let many = scene.instanced_meshes().iter().map(|many| {
        let count = many.mesh.matrices().len();
        (many.node, triangles(many.mesh.geometry()) * count)
    });
    for (node, tris) in singles.chain(many) {
        if !scene.graph().world_visible(node) {
            continue;
        }
        let name = scene.graph().node(node).map_or("?", |node| &node.name);
        *costs.entry(name.to_owned()).or_default() += tris;
    }
    let all: usize = costs.values().sum();
    let mut costs: Vec<_> = costs.into_iter().collect();
    costs.sort_by_key(|(_, tris)| std::cmp::Reverse(*tris));
    costs.truncate(16);
    println!("{all} triangles: {costs:?}");
    assert!(
        all < 1_600_000,
        "{all} triangles, most of them in {costs:?}"
    );
}
