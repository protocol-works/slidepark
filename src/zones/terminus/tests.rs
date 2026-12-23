//! Terminus played in the game itself, by the script and off it.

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

/// The ring only rises if it was taken in the water, and it can always be taken again.
#[test]
fn a_dry_ring_does_not_lift_the_basket() {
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
        Step::Goggles,
        Step::Wait(1.0),
    ]);
    let before = night.done();
    let hangs = [
        Step::SwimTo(hook - plan::THROUGH[0] * 1.5),
        Step::LookAt(hook),
        Step::Wait(0.5),
        Step::Interact,
        Step::Wait(5.0),
    ];
    night.walk(hangs);
    assert_eq!(night.done(), before, "it hangs there and no more");
    night.walk([Step::LookAtItem(RING), Step::Interact, Step::Wait(0.5)]);
    night.walk(hangs);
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

/// Nothing one can carry off is lost for good.
#[test]
fn what_is_thrown_over_the_edge_comes_back() {
    let mut night = Night::new(1);
    for item in [SLABS[1], BALL] {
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

/// All of it at once, both ends of the hall and everybody in it, which is more than one ever sees: whoever
/// adds to it learns here what is dearest.
#[test]
fn it_is_not_made_of_too_much() {
    let night = Night::new(3);
    let scene = &night.0.world.zone(TERMINUS).expect("loaded").zone.scene;
    let mut costs = std::collections::BTreeMap::<String, usize>::new();
    let singles = (scene.meshes().iter()).map(|mesh| (mesh.node, triangles(&mesh.geometry)));
    let many = scene.instanced_meshes().iter().map(|many| {
        let count = many.mesh.matrices().len();
        (many.node, triangles(many.mesh.geometry()) * count)
    });
    for (node, tris) in singles.chain(many) {
        let name = scene.graph().node(node).map_or("?", |node| &node.name);
        *costs.entry(name.to_owned()).or_default() += tris;
    }
    let all: usize = costs.values().sum();
    let mut costs: Vec<_> = costs.into_iter().collect();
    costs.sort_by_key(|(_, tris)| std::cmp::Reverse(*tris));
    costs.truncate(12);
    assert!(
        all < 1_800_000,
        "{all} triangles, most of them in {costs:?}"
    );
}
