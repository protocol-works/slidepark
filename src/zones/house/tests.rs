//! The house played off the script, in the game itself: whatever is dropped, thrown or carried into
//! the wrong year, there is always a way on.

mod last;

use relic::prelude::*;

use super::state::{BALL, DOORLET, PROGRAMMES, REEL};
use super::visits::TRAY;
use super::{props, walks};
use crate::bake::BakeQuality;
use crate::game::Game;
use crate::input::Input;
use crate::interact::kit;
use crate::route::Later;
use crate::script::{ScriptRunner, Step};
use crate::vr::VrPreset;
use crate::world::{LoadOptions, World};
use crate::zones::HOUSE;
use crate::zones::cinema::floor_y;

const DT: f32 = 1.0 / 60.0;

struct Evening(Game);

impl Evening {
    /// The house with so many reels back, and the player on the mat.
    fn new(reels: u8) -> Self {
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(HOUSE),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the house builds");
        let game = Game::start_in_zone(world, HOUSE).expect("starts");
        Self(game.at_later(Later::Summer(reels)))
    }

    fn tick(&mut self, input: &Input) {
        self.0.step(DT, input);
        self.0.prepare_frame();
    }

    fn play(&mut self, steps: impl IntoIterator<Item = Step>) {
        let mut walk = ScriptRunner::new(steps.into_iter().collect());
        for _ in 0..60 * 240 {
            if walk.finished() {
                return;
            }
            let mut view = self.0.player().view();
            view.item = walk.seeks().and_then(|item| self.0.item_at(item));
            let input = walk.tick(DT, &view).input;
            self.tick(&input);
        }
        panic!("the player is stuck: {}", self.says());
    }

    /// Waits until `there`, for so many seconds at most.
    fn wait(&mut self, seconds: f32, what: &str, there: impl Fn(&Self) -> bool) {
        for _ in 0..(seconds / DT) as u32 {
            if there(self) {
                return;
            }
            self.tick(&Input::default());
        }
        panic!("{what}: not after {seconds} s; {}", self.says());
    }

    fn says(&self) -> &'static str {
        self.0.hud().objective
    }

    fn reason(&self) -> &'static str {
        self.0
            .hud()
            .prompt
            .as_ref()
            .map_or("", |prompt| prompt.reason)
    }

    fn holds(&self, item: usize) -> bool {
        self.0.play().held() == Some(item)
    }

    fn at(&self, item: usize) -> Vec3 {
        self.0.item_at(item).expect("there is such a thing")
    }

    /// How many steps are done.
    fn done(&self) -> usize {
        let gameplay = &self.0.world.zone(HOUSE).expect("loaded").zone.gameplay;
        self.0.play().progress(HOUSE, gameplay).0
    }

    /// Takes item `item`, which lies where one can walk to.
    fn take(&mut self, item: usize) {
        self.play([
            Step::WalkToItem(item),
            Step::LookAtItem(item),
            Step::Interact,
            Step::Wait(0.4),
        ]);
        assert!(
            self.holds(item),
            "{item} is out of reach at {}",
            self.at(item)
        );
    }

    /// Off the stage by the steps on the left.
    fn down(&mut self) {
        self.play([
            Step::WalkTo(Vec3::new(-1.6, 1.1, -7.3)),
            Step::WalkTo(Vec3::new(-4.1, 1.1, -6.75)),
            Step::WalkTo(Vec3::new(-4.2, 0.0, -4.85)),
        ]);
    }

    /// Up there again, to the light in the middle.
    fn up(&mut self) {
        self.play([
            Step::WalkTo(Vec3::new(-4.2, 0.0, -4.85)),
            Step::WalkTo(Vec3::new(-4.1, 1.1, -6.75)),
            Step::WalkTo(Vec3::new(-0.7, 1.1, -7.2)),
            Step::LookAt(Vec3::new(0.0, 1.6, 6.0)),
            Step::Wait(1.0),
        ]);
    }

    /// The reel is taken to the hoist, and its scenes are over.
    fn feed(&mut self) {
        let before = self.done();
        self.wait(30.0, "the reel lies there", |e| {
            e.says().contains("Pick it up")
        });
        self.take(REEL);
        self.down();
        self.play([
            Step::Goggles,
            Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
            Step::WalkTo(Vec3::new(0.0, 1.5, 7.6)),
            Step::WalkTo(Vec3::new(1.1, 1.5, 9.5)),
            Step::LookAt(TRAY),
            Step::Wait(0.3),
            Step::Interact,
        ]);
        self.wait(8.0, "the reel is up", |e| e.done() > before);
        self.play([Step::WalkTo(Vec3::new(0.0, 1.5, 7.6)), Step::Wait(16.0)]);
        self.play([Step::WalkTo(Vec3::new(-0.2, 0.0, -4.4))]);
    }
}

/// Whichever year a programme has been in, and wherever it was left, there is a grey one to be had.
#[test]
fn a_programme_that_has_been_in_today_is_followed_by_a_fresh_one() {
    let mut evening = Evening::new(1);
    // The first reel wants to be looked at, and followed.
    evening.play([Step::LookAt(Vec3::new(-1.0, 1.3, -7.3)), Step::Wait(9.0)]);
    evening.down();
    evening.play([
        Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(0.0, 1.5, 7.6)),
        Step::Wait(3.0),
    ]);
    evening.feed();
    let near = Step::WalkTo(Vec3::new(-2.4, 0.0, -4.95));
    for round in 0..5 {
        evening.play([near]);
        let fresh = PROGRAMMES
            .into_iter()
            .find(|index| evening.at(*index).y > 1.0)
            .expect("somebody holds one up");
        evening.play([Step::LookAtItem(fresh), Step::Interact, Step::Wait(0.3)]);
        assert!(evening.holds(fresh), "round {round}: {}", evening.says());
        // Into today with it, and back: the film does not want it any more, and says what to do.
        evening.play([
            Step::Goggles,
            Step::Wait(0.3),
            Step::Goggles,
            Step::Wait(1.0),
        ]);
        assert!(evening.says().contains("fresh one"), "{}", evening.says());
        evening.play([
            Step::LookAt(props::HOOK),
            Step::Wait(0.1),
            Step::LookAt(walks::DOOR_IN_FILM),
            Step::Interact,
            Step::Wait(0.3),
        ]);
        assert!(evening.holds(fresh));
        match round {
            // It is dropped, thrown at somebody, thrown between the rows, or left in today.
            0 => evening.play([Step::Drop]),
            1 => evening.play([Step::LookAt(Vec3::new(-1.6, 2.2, -3.4)), Step::Throw]),
            2 => evening.play([Step::LookAt(Vec3::new(-3.0, 3.4, 0.0)), Step::Throw]),
            3 => evening.play([
                Step::Goggles,
                Step::Wait(0.6),
                Step::Drop,
                Step::Wait(0.4),
                Step::Goggles,
            ]),
            _ => evening.play([Step::Drop]),
        }
        evening.play([Step::Wait(4.0)]);
    }
    // And with a fresh one it goes on, by way of today once more.
    evening.play([near]);
    let fresh = PROGRAMMES
        .into_iter()
        .find(|index| evening.at(*index).y > 1.0)
        .expect("somebody holds one up");
    evening.play([
        Step::LookAtItem(fresh),
        Step::Interact,
        Step::Wait(0.3),
        Step::WalkTo(Vec3::new(-0.4, 0.0, -4.6)),
        Step::LookAt(walks::DOOR_IN_FILM),
        Step::Interact,
        Step::Wait(1.6),
    ]);
    assert!(evening.holds(DOORLET), "{}", evening.says());
    evening.play([
        Step::Goggles,
        Step::Wait(0.6),
        Step::Drop,
        Step::Wait(1.0),
        Step::Goggles,
        Step::Wait(0.5),
    ]);
    assert!(evening.says().contains("today"), "{}", evening.says());
    evening.play([Step::Goggles, Step::Wait(0.6)]);
    evening.take(DOORLET);
    evening.play([
        Step::Goggles,
        Step::WalkTo(Vec3::new(-4.9, 0.0, -5.2)),
        Step::LookAt(props::HOOK),
        Step::Wait(0.2),
    ]);
    assert!(evening.holds(DOORLET), "{}", evening.says());
    assert_eq!(evening.reason(), "", "{}", evening.says());
    evening.play([Step::Interact, Step::Wait(3.0)]);
    assert_eq!(evening.done(), 4, "{}", evening.says());
}

/// The ball is thrown at a guest who sits anywhere, and goes to those who stand in front of the door.
#[test]
fn a_ball_thrown_at_anybody_opens_the_way() {
    for (from, to) in [
        // At somebody in the front row, on either side.
        (Vec3::new(-0.6, 0.0, -4.7), Vec3::new(-1.6, 1.9, -3.4)),
        (Vec3::new(2.6, 0.0, -4.7), Vec3::new(2.1, 1.9, -3.4)),
        // Far over the first rows.
        (Vec3::new(0.0, 0.0, -4.6), Vec3::new(-2.6, 4.4, 0.4)),
    ] {
        let mut evening = Evening::new(2);
        evening.play([Step::Wait(1.0)]);
        evening.take(BALL);
        evening.down();
        evening.play([
            Step::WalkTo(from),
            Step::Goggles,
            Step::Wait(0.6),
            Step::LookAt(to),
        ]);
        // What is wrong is said, and what to do about it is not yet.
        assert!(
            evening.says().contains("beside the stage"),
            "{}",
            evening.says()
        );
        evening.play([Step::Throw, Step::Wait(0.2)]);
        assert!(!evening.says().contains("ick"), "{}", evening.says());
        evening.wait(30.0, "the crowd has it", |e| e.done() == 5);
    }
}

/// Wherever the ball comes to rest, in either year, one can take it again.
#[test]
fn a_ball_never_stays_where_nobody_gets_to_it() {
    let mut evening = Evening::new(2);
    evening.play([Step::Wait(1.0)]);
    evening.take(BALL);
    evening.down();
    evening.play([Step::WalkTo(Vec3::new(0.0, 0.0, -4.6))]);
    // Today: over the rows to either side, and into the corner behind the rubble.
    for to in [
        Vec3::new(-3.4, 3.2, -0.6),
        Vec3::new(3.4, 3.2, -0.6),
        Vec3::new(5.6, 2.6, -4.0),
        Vec3::new(4.6, 2.4, -3.2),
    ] {
        evening.play([
            Step::WalkTo(Vec3::new(0.0, 0.0, -4.6)),
            Step::LookAt(to),
            Step::Throw,
            Step::Wait(12.0),
        ]);
        assert!(
            !super::lost::out_of_reach(evening.at(BALL)),
            "{}",
            evening.at(BALL)
        );
        evening.take(BALL);
    }
    // In 1936 without its colour, it hangs in the air, and they still pass it on.
    evening.play([
        Step::WalkTo(Vec3::new(3.0, 0.0, -4.7)),
        Step::Goggles,
        Step::Wait(0.5),
        Step::LookAt(super::corn::FOCUS),
        Step::Interact,
        Step::Wait(0.5),
    ]);
    assert!(
        evening.says().contains("Today gives it back"),
        "{}",
        evening.says()
    );
    evening.play([
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.6)),
        Step::LookAt(Vec3::new(-1.6, 1.9, -3.4)),
        Step::Throw,
        Step::Wait(14.0),
    ]);
    evening.take(BALL);
}

/// What there is to do is said by what the player has: where the reel is, until it is in the hand.
#[test]
fn the_reel_is_in_sight_and_the_player_is_told_where() {
    for reels in 2..=3 {
        let mut evening = Evening::new(reels);
        evening.play([Step::Wait(0.2)]);
        assert!(evening.says().contains("slide"), "{}", evening.says());
        evening.play([Step::Wait(6.5)]);
        assert!(
            evening.says().contains("on the stage"),
            "{}",
            evening.says()
        );
        // Nobody has moved: it lies in the picture.
        let view = evening.0.player().view();
        let to = (evening.at(REEL) - view.eye).normalize();
        let ahead = crate::zone::yaw_forward(view.yaw);
        assert!(ahead.dot(to) > 0.75, "{}", ahead.dot(to));
        // The hoist asks for it, in both years.
        evening.down();
        evening.play([
            Step::WalkTo(Vec3::new(-0.2, 0.0, -4.5)),
            Step::WalkTo(Vec3::new(1.1, 1.5, 9.5)),
            Step::LookAt(TRAY),
            Step::Wait(0.2),
        ]);
        assert!(
            evening.reason().contains("film reel"),
            "{}",
            evening.reason()
        );
        evening.play([Step::Goggles, Step::Wait(0.4)]);
        assert!(
            evening.reason().contains("film reel"),
            "{}",
            evening.reason()
        );
        assert!(evening.says().contains("today"), "{}", evening.says());
    }
}

/// Everything that is thrown between the rows comes out again, or is picked up by somebody.
#[test]
fn a_reel_between_the_rows_gets_to_the_hoist() {
    let mut evening = Evening::new(2);
    evening.play([Step::Wait(6.5)]);
    evening.take(REEL);
    evening.down();
    evening.play([
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.6)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(3.6, 3.0, -0.6)),
        Step::Throw,
    ]);
    evening.wait(40.0, "the reel is up", |e| e.done() == 5);
}

#[test]
fn the_carpets_are_clear_in_1936() {
    let mut evening = Evening::new(2);
    evening.play([Step::Goggles]);
    evening.down();
    evening.play([
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.5)),
        Step::WalkTo(Vec3::new(3.9, 0.0, -4.3)),
        Step::WalkTo(Vec3::new(6.35, 0.0, -3.9)),
        Step::WalkTo(Vec3::new(6.35, floor_y(1.0), 1.0)),
        Step::WalkTo(Vec3::new(6.35, 0.0, -3.9)),
    ]);
}

/// "They pass things on": from the edge of the stage the reel is thrown at anybody, high or low, and
/// gets to the booth.
#[test]
fn what_the_cinema_is_told_to_move_or_hide_is_there() {
    let evening = Evening::new(1);
    let scene = &(evening.0.world().zone(HOUSE))
        .expect("the house")
        .zone
        .scene;
    for name in crate::zones::cinema::RUIN {
        assert!(!kit::find(scene, name).is_empty(), "no '{name}'");
    }
    // The exit sign goes up over the shutter with its box and its frame.
    let up = |name: &str| {
        let nodes = kit::find(scene, name);
        assert!(!nodes.is_empty(), "no '{name}'");
        let [low, high] = [Vec3::new(-7.0, 2.36, 0.0), Vec3::new(-7.0, 2.74, 0.0)];
        nodes.into_iter().all(|node| {
            let at = scene.world_matrix(node);
            (at.transform_point3(low).y - 2.955).abs() < 1e-3 && at.transform_point3(high).y < 3.3
        })
    };
    for name in ["exit-sign", "exit-sign-box", "exit-sign-brass"] {
        assert!(up(name), "'{name}' stays behind");
    }
}

#[test]
fn a_reel_thrown_at_anybody_gets_to_the_booth() {
    for (from, to) in [
        // At the lap of somebody in the front row, and at their feet.
        (Vec3::new(-0.6, 1.1, -6.6), Vec3::new(-1.6, 1.0, -3.4)),
        (Vec3::new(1.4, 1.1, -6.6), Vec3::new(2.1, 0.4, -3.7)),
        // At those who stand in front of the door.
        (Vec3::new(-3.0, 1.1, -6.6), Vec3::new(-5.6, 1.6, -5.1)),
    ] {
        let mut evening = Evening::new(2);
        let before = evening.done();
        evening.play([Step::Wait(7.0)]);
        evening.take(REEL);
        evening.play([
            Step::WalkTo(from),
            Step::Goggles,
            Step::Wait(0.6),
            Step::LookAt(to),
            Step::Throw,
        ]);
        evening.wait(40.0, "the reel is up", |e| e.done() > before);
    }
}

/// The steps behind the slide are closed in 1936, and whoever went up there today gets down again.
#[test]
fn the_steps_behind_the_slide_are_closed_and_nobody_is_locked_in() {
    let up = Vec3::new(4.2, 1.1, -6.6);
    let foot = Vec3::new(4.0, 0.0, -4.5);
    let mut evening = Evening::new(3);
    evening.down();
    evening.play([Step::WalkTo(foot), Step::Goggles, Step::Wait(0.6)]);
    let push = Input {
        forward: 1.0,
        ..Input::default()
    };
    evening.play([Step::LookAt(up + Vec3::Y * 1.6), Step::Wait(0.2)]);
    for _ in 0..180 {
        evening.tick(&push);
    }
    assert!(
        evening.0.player().feet.z > -5.0,
        "{}",
        evening.0.player().feet
    );
    evening.play([
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(up),
        Step::Goggles,
        Step::Wait(0.6),
        Step::WalkTo(foot),
    ]);
}

/// What is thrown over the cord comes back.
#[test]
fn a_ball_behind_the_slide_comes_back() {
    let mut evening = Evening::new(2);
    evening.play([Step::Wait(1.0)]);
    evening.take(BALL);
    evening.down();
    evening.play([
        Step::WalkTo(Vec3::new(3.9, 0.0, -4.5)),
        Step::Goggles,
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(4.3, 2.4, -6.8)),
        Step::Throw,
        Step::Wait(0.8),
    ]);
    let there = evening.at(BALL);
    assert!(super::cord::keeps(there), "{there}");
    evening.wait(14.0, "it comes back", |e| {
        let at = e.at(BALL);
        !super::cord::keeps(at) && at.y < 0.7
    });
}

/// Whoever turns to what plays no part, or not yet, hears something about it.
#[test]
fn everything_that_draws_the_eye_has_something_to_say() {
    let mut evening = Evening::new(2);
    evening.play([Step::Wait(1.0)]);
    evening.down();
    evening.play([
        Step::WalkTo(Vec3::new(-0.8, 0.0, -4.7)),
        Step::Goggles,
        Step::Wait(1.0),
    ]);
    for (at, hears) in [
        (Vec3::new(-2.4, 1.5, -5.78), "done their part"),
        (Vec3::new(-5.6, 1.3, -5.1), "something to look at"),
        (super::cord::CORD, "steps on the left"),
    ] {
        if at == super::cord::CORD {
            evening.play([Step::WalkTo(Vec3::new(3.2, 0.0, -4.5))]);
        }
        evening.play([Step::LookAt(at), Step::Wait(0.2)]);
        assert!(
            evening.reason().contains(hears),
            "{at}: {}",
            evening.reason()
        );
    }
    // There is a word about every guest as well.
    evening.play([
        Step::WalkTo(Vec3::new(-1.0, 0.0, -4.8)),
        Step::LookAt(Vec3::new(-1.35, 0.95, -3.4)),
        Step::Wait(0.3),
    ]);
    assert_ne!(evening.reason(), "");
}

#[test]
fn the_headset_draws_a_smaller_picture_only_while_the_house_is_full() {
    let vr = VrPreset::Quest3Crisp.config();
    let full = Evening::new(3);
    assert_eq!(vr.share_of_width(&full.0), 1.0, "nobody is there today");
    let full = full.0.with_goggles_settled();
    assert!((0.8..0.95).contains(&vr.share_of_width(&full)));
    let early = Evening::new(1).0.with_goggles_settled();
    assert_eq!(vr.share_of_width(&early), 1.0);
}
