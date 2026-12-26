//! The evening as somebody plays it who does not know what is wanted: with the real hands, the real reticle and the
//! real goggles, through every mistake there is to make, and out by the tram all the same.

use super::super::{lost, stage};
use super::*;
use crate::bake::BakeQuality;
use crate::game::Game;
use crate::input::Input;
use crate::route::Later;
use crate::script::{ScriptRunner, Step};
use crate::world::{LoadOptions, World};

const TICK: f32 = 1.0 / 60.0;

pub(super) struct Newcomer {
    pub(super) game: Game,
    late: Shared<Late>,
}

impl Newcomer {
    pub(super) fn new() -> Self {
        let depot = crate::world::zone_index("depot").expect("there is a depot");
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(depot),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the depot builds");
        let game = Game::start_in_zone(world, depot).expect("starts").at_later(Later::Late(0));
        let late = LATEST.with(|latest| latest.borrow().clone()).expect("joined");
        Self { game, late }
    }

    /// Does all of that, one after the other.
    pub(super) fn does(&mut self, steps: &[Step]) {
        let mut walk = ScriptRunner::new(steps.to_vec());
        while !walk.finished() {
            let mut view = self.game.player().view();
            view.item = walk.seeks().and_then(|item| self.game.item_at(item));
            let input = walk.tick(TICK, &view).input;
            self.game.step(TICK, &input);
        }
        assert!(walk.stuck().is_empty(), "{:?} at {}", walk.stuck(), self.game.player().feet);
        self.game.step(TICK, &Input::default());
    }

    /// Presses the key of the goggles until they show `year`.
    pub(super) fn turns_to(&mut self, year: Year) {
        for _ in 0..4 {
            if self.late.borrow().night().is_some_and(|(_, now)| now == year) {
                return;
            }
            self.does(&[Step::Goggles, Step::Wait(1.2)]);
        }
        panic!("the goggles do not show {year:?}");
    }

    pub(super) fn night(&self) -> state::Night {
        *self.late.borrow().night().expect("it is the last lap").0
    }

    /// What is written under the reticle on something that cannot be used.
    fn reads(&self) -> &'static str {
        self.game.hud().prompt.map_or("", |prompt| if prompt.available { "" } else { prompt.reason })
    }

    /// What pressing E would do.
    pub(super) fn could(&self) -> (&'static str, &'static str) {
        self.game.hud().prompt.filter(|prompt| prompt.available).map_or(("", ""), |prompt| (prompt.verb, prompt.object))
    }

    /// Presses the hint key until it says nothing plainer.
    fn asks(&mut self) -> &'static str {
        let mut said = Vec::new();
        for _ in 0..3 {
            assert!(self.game.ask(), "the key does nothing");
            self.game.step(TICK, &Input::default());
            said.push(self.game.hud().hint.expect("an answer").says);
        }
        assert!(said[0] != said[1] && said[1] != said[2], "{said:?}");
        said[2]
    }
}

const GATE: Vec3 = Vec3::new(TRACKS[1] - tram::HALF_WID - 0.075, 1.6, DOOR_Z);
/// Where one stands before the shelf, and the way there.
const SHELF: Vec3 = lost::BEFORE;
const AISLE: Vec3 = Vec3::new(0.6, 0.0, 5.6);

#[test]
fn somebody_who_gets_everything_wrong_still_catches_the_tram() {
    let mut player = Newcomer::new();
    let people = Queue::default();
    let beside = |who: usize| people.all[who].manner.feet() + Vec3::X * -1.15;
    let chest = |who: usize| people.all[who].head() - Vec3::Y * 0.3;

    // First to the tram with its lights on, and its gate is shut.
    player.does(&[
        Step::Wait(0.6),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(Vec3::new(-0.8, 0.0, -3.0)),
        Step::WalkTo(Vec3::new(0.3, 0.0, DOOR_Z)),
        Step::LookAt(GATE),
        Step::Interact,
        Step::Wait(0.1),
    ]);
    assert_eq!(player.reads(), "Shut. The late tram ran in August 1988");
    assert!(player.asks().contains("August 1988"));

    // Then to whoever is there, and to the shelf that they point at.
    player.turns_to(Year::Then);
    player.does(&[Step::LookAt(GATE), Step::Wait(0.1)]);
    assert_eq!(player.reads(), "Shut until everybody is complete");
    player.does(&[
        Step::WalkTo(Vec3::new(-0.8, 0.0, -3.0)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(AISLE),
        Step::WalkTo(SHELF),
        Step::LookAt(state::SHELF),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.reads(), "Nothing here yet. It is only 1988");
    assert!(player.asks().starts_with("Press V until it is today. Take the headphones"));

    // The headphones, to the wrong one, who holds them out again.
    player.turns_to(Year::Today);
    player.does(&[Step::LookAtItem(PHONES), Step::Wait(0.1), Step::Interact, Step::Wait(0.2)]);
    assert_eq!(player.game.hud().carrying, Some("headphones"));
    // On the way through 1936 there is a board, and full hands.
    player.turns_to(Year::Film);
    player.does(&[
        Step::WalkTo(AISLE),
        Step::WalkTo(Vec3::new(-0.8, 0.0, -3.0)),
        Step::WalkTo(Vec3::new(0.8, 0.0, -9.7)),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -15.3)),
        Step::LookAtItem(SKY),
        Step::Interact,
        Step::Wait(0.1),
    ]);
    assert_eq!(player.reads(), "Our hands are full. That goes down first");
    player.does(&[
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(0.0, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(-0.8, 0.0, 0.0)),
    ]);
    player.turns_to(Year::Then);
    let wrong = queue::DANCER;
    player.does(&[Step::WalkTo(beside(wrong)), Step::LookAt(chest(wrong)), Step::Wait(0.1)]);
    assert_eq!(player.could(), ("Hand to", "guest"));
    player.does(&[Step::Interact, Step::Wait(5.0)]);
    assert_eq!(player.night().heads[0], Head::Offered { who: wrong });
    player.does(&[Step::LookAt(chest(wrong) + Vec3::Y * 0.25), Step::Wait(0.1)]);
    assert_eq!(player.reads(), "Wrong collar. They want to go to somebody else");
    assert!(player.asks().contains("take the headphones back"));
    player.does(&[
        Step::LookAtItem(PHONES),
        Step::Interact,
        Step::Wait(0.2),
        Step::WalkTo(beside(LISTENER)),
        Step::LookAt(chest(LISTENER)),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.could(), ("Hand to", "the one with the Walkman"));
    player.does(&[Step::Interact, Step::Wait(1.0)]);
    assert!(matches!(player.night().heads[0], Head::Worn(_)));

    // The sunglasses, let go of far too early, and thrown at last.
    player.turns_to(Year::Today);
    player.does(&[
        Step::WalkTo(AISLE),
        Step::WalkTo(SHELF),
        Step::LookAtItem(SHADES),
        Step::Interact,
        Step::Wait(0.2),
        Step::WalkTo(AISLE),
    ]);
    player.turns_to(Year::Then);
    player.does(&[Step::LookAt(Vec3::new(-1.0, 1.4, 4.0)), Step::Throw, Step::Wait(1.5)]);
    assert!(player.asks().starts_with("They go up to the lifeguard"));
    player.does(&[
        Step::WalkToItem(SHADES),
        Step::LookAtItem(SHADES),
        Step::Interact,
        Step::Wait(0.2),
        Step::WalkTo(Vec3::new(1.0, 0.0, queue::CHAIR.z)),
        Step::LookAt(people.all[LIFEGUARD].head()),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.could().1, "lifeguard");
    player.does(&[Step::Interact, Step::Wait(1.8)]);
    assert!(matches!(player.night().heads[1], Head::Worn(_)), "{:?}", player.night().heads);

    // The lamp of No. 9 has nothing on it in 1988 either.
    player.does(&[
        Step::WalkTo(Vec3::new(-2.2, 0.0, 5.5)),
        Step::LookAt(lost::homes()[2].position),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.reads(), "Nothing on it yet. It is only 1988");
    player.turns_to(Year::Today);
    player.does(&[Step::LookAtItem(CAP), Step::Wait(0.1), Step::Interact, Step::Wait(0.2)]);
    player.turns_to(Year::Then);
    player.does(&[
        Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)),
        Step::WalkTo(Vec3::new(-0.8, 0.0, -2.4)),
        Step::LookAt(chest(CONDUCTOR)),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.could(), ("Hand to", "conductor"));
    player.does(&[Step::Interact, Step::Wait(3.0)]);
    assert!(matches!(player.night().call, Call::Boards(_)));

    // In the way of everybody for a while, and then to the bracket, which is empty.
    player.does(&[Step::WalkTo(Vec3::new(1.2, 0.0, -7.2)), Step::Wait(6.0), Step::WalkTo(Vec3::new(1.9, 0.0, -5.3))]);
    player.does(&[Step::LookAt(state::NOSE), Step::Wait(0.1)]);
    assert_eq!(player.reads(), "Empty. It held a board once");
    assert!(player.asks().contains("1936"));
    player.turns_to(Year::Film);
    player.does(&[
        Step::WalkTo(Vec3::new(0.0, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(0.8, 0.0, -9.7)),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -15.3)),
        Step::LookAtItem(SKY),
        Step::Wait(0.1),
        Step::Interact,
        Step::Wait(0.2),
        // To the red tram with it, without a thought for the year.
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(1.9, 0.0, -5.3)),
        Step::LookAt(state::NOSE),
        Step::Interact,
        Step::Wait(0.1),
    ]);
    assert_eq!(player.reads(), "Nobody is here to ride it. They wait in August 1988");
    assert!(!player.night().named);
    // So it is no use, and is dropped, and hangs where it hung when they come back for it.
    player.does(&[Step::Drop, Step::Wait(0.3)]);
    player.turns_to(Year::Today);
    player.does(&[Step::WalkTo(Vec3::new(-0.2, 0.0, 3.4)), Step::Wait(50.0)]);
    player.turns_to(Year::Film);
    let board = player.game.item_at(SKY).expect("a board");
    assert!(board.distance(stage::BOARD) < 7.0, "{board} is no place for it");
    player.does(&[
        Step::WalkTo(Vec3::new(0.0, 0.0, -6.0)),
        Step::WalkTo(Vec3::new(0.8, 0.0, -9.7)),
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        Step::WalkToItem(SKY),
        Step::LookAtItem(SKY),
        Step::Interact,
        Step::Wait(0.2),
    ]);
    assert_eq!(player.game.hud().carrying, Some("tram board"));
    player.turns_to(Year::Then);
    player.does(&[
        Step::WalkTo(Vec3::new(-1.5, 0.0, -11.6)),
        // To the end that looks out of the gate, which is a nose as well, and to nowhere in particular on it.
        Step::WalkTo(Vec3::new(0.6, 0.0, -15.5)),
        Step::WalkTo(Vec3::new(1.4, 0.0, -19.3)),
        Step::WalkTo(Vec3::new(2.9, 0.0, -19.9)),
        Step::LookAt(state::ENDS[1] + Vec3::new(0.6, 0.7, 0.0)),
        Step::Wait(0.1),
    ]);
    assert_eq!(player.could(), ("Hang on", "bracket"), "{}", player.reads());
    assert!(player.asks().starts_with("Stand before either end"));
    // Thrown at it, it hangs there as well.
    player.does(&[Step::LookAt(state::ENDS[1] + Vec3::Y * 0.5), Step::Throw, Step::Wait(1.5)]);
    assert!(player.night().named && player.night().end == 1);
    let hangs = player.game.item_at(SKY).expect("a board");
    assert!(hangs.distance(state::ENDS[1]) < 0.02, "it hangs at {hangs}");
    player.does(&[Step::WalkTo(Vec3::new(1.4, 0.0, -19.3)), Step::WalkTo(Vec3::new(0.6, 0.0, -15.5))]);

    // Under the door, where the step comes down, until they are told to stand back.
    player.does(&[Step::WalkTo(Vec3::new(0.6, 0.0, -6.4)), Step::Wait(14.0)]);
    assert!(matches!(player.night().call, Call::Rises(_)), "{:?}", player.night().call);
    player.does(&[Step::WalkTo(Vec3::new(1.2, 0.0, DOOR_Z)), Step::Wait(4.0)]);
    if !player.night().ready() {
        assert_eq!(player.game.hud().objective, "It is letting its steps down. Stand back a little.");
    }
    player.does(&[
        Step::WalkTo(Vec3::new(-0.6, 0.0, DOOR_Z)),
        Step::Wait(6.0),
        Step::WalkTo(Vec3::new(TRACKS[1], 0.0, DOOR_Z)),
        Step::WalkTo(Vec3::new(TRACKS[1] + 0.05, 0.0, super::super::super::TRAM_Z + 1.1)),
    ]);
    assert_eq!(player.game.hud().objective, "The late tram is leaving.");
    for _ in 0..60 * 40 {
        if matches!(player.night().call, Call::Goes { .. }) {
            return super::clear::stays_clear(&mut player);
        }
        player.game.step(TICK, &Input::default());
    }
    panic!("it does not go: {:?}", player.night().call);
}

/// What the room is made of in 1988 is known to the renderer before anybody turns the goggles for the first time.
#[test]
fn the_first_turn_of_the_goggles_brings_nothing_new() {
    let mut player = Newcomer::new();
    let maps = |player: &mut Newcomer| -> Vec<(TextureId, String)> {
        player.game.prepare_frame();
        let scene = player.game.view(16.0 / 9.0).expect("a view").scene;
        let named = |node: NodeId| scene.graph().node(node).map_or(String::new(), |node| node.name.clone());
        let plain = scene.meshes().iter().map(|mesh| (mesh.node, mesh.material));
        let many = scene.instanced_meshes().iter().map(|entry| (entry.node, entry.mesh.material));
        plain
            .chain(many)
            .flat_map(|(node, look)| {
                let maps = [look.albedo_map, look.normal_map, look.roughness_map, look.emissive_map, look.ao_map];
                maps.into_iter().flatten().map(move |map| (map, node))
            })
            .map(|(map, node)| (map, named(node)))
            .collect()
    };
    let before = maps(&mut player);
    player.turns_to(Year::Then);
    for (map, name) in maps(&mut player) {
        assert!(before.iter().any(|(known, _)| *known == map), "{name} has a picture that nobody has seen");
    }
    player.turns_to(Year::Today);
}
