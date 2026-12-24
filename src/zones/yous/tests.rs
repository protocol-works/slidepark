//! The room as it is played: with the real player, the real walls and the real hands.

use std::cell::RefCell;

use super::script::{self, blue, green, pink};
use super::state::{Tap, Time, Worth};
use super::*;
use crate::app::playthrough::{Playthrough, Route};
use crate::bake::BakeQuality;
use crate::game::Game;
use crate::input::Input;
use crate::script::{ScriptRunner, Step};
use crate::world::{LoadOptions, World};
use crate::zones::YOUS;

mod bath;
mod nasty;

thread_local! {
    /// What happens in the room this thread has built last.
    pub static LAST: RefCell<Option<Shared<Yous>>> = const { RefCell::new(None) };
}

fn world() -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(YOUS),
        ..LoadOptions::default()
    })
    .expect("the zone builds")
}

/// Somebody who plays.
struct Plays {
    game: Game,
    yous: Shared<Yous>,
    rate: f32,
    /// Ticks so far.
    ticks: u32,
    eye: Vec3,
    /// Ticks since the goggles were switched, or the lids shut for another reason.
    blinked: u32,
}

impl Plays {
    fn new(rate: f32) -> Self {
        let game = Game::start_in_zone(world(), YOUS).expect("starts");
        let yous = LAST.with(|last| last.borrow_mut().take()).expect("it was built here");
        let eye = game.player().eye();
        Self {
            game,
            yous,
            rate,
            ticks: 0,
            eye,
            blinked: 99,
        }
    }

    fn seconds(&self) -> f32 {
        self.ticks as f32 / self.rate
    }

    fn side(&self) -> Side {
        self.yous.borrow().side
    }

    /// The player's feet by the floor of whoever they are.
    fn feet(&self) -> Vec3 {
        let side = self.side();
        let off = self.game.player().feet - side.middle();
        off + Vec3::Y * HALF.y
    }

    fn tick(&mut self, input: &Input) {
        let turned = |yous: &Yous| (yous.side, matches!(yous.time, Time::Out));
        let was = turned(&self.yous.borrow());
        self.game.step(1.0 / self.rate, input);
        self.ticks += 1;
        self.blinked += 1;
        if input.goggles || turned(&self.yous.borrow()) != was {
            self.blinked = 0;
        }
        // Nobody is moved while anything is to be seen, however the room stands: a quarter of a metre in a
        // tick is what running down steps comes to.
        let eye = self.game.player().eye();
        let went = eye.distance(self.eye) * self.rate;
        assert!(
            self.blinked as f32 / self.rate < 0.2 || went < 16.0,
            "moved at {went:.1} m/s at {:.2} s, to {:.2} of {:?} in {:?}",
            self.seconds(),
            self.feet(),
            self.side(),
            self.yous.borrow().time,
        );
        self.eye = eye;
        let feet = self.feet();
        let out = self.open();
        assert!(
            out || (feet.abs().cmple(Vec3::new(8.6, 20.0, 12.1)).all() && feet.y > -4.5),
            "out of the room: {feet:.2}"
        );
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds * self.rate) as u32 {
            self.tick(&Input::default());
        }
    }

    /// Plays `steps`, none of which may get stuck, and returns how long they took.
    fn play(&mut self, steps: Vec<Step>) -> f32 {
        let from = self.ticks;
        let mut runner = ScriptRunner::new(steps);
        while !runner.finished() {
            let mut view = self.game.player().view();
            view.item = runner.seeks().and_then(|item| self.game.item_at(item));
            let scripted = runner.tick(1.0 / self.rate, &view);
            self.tick(&scripted.input);
        }
        assert!(
            runner.stuck().is_empty(),
            "stuck as {:?} at {:.2} in {:?}: {:?}",
            self.side(),
            self.feet(),
            self.yous.borrow().time,
            runner.stuck()
        );
        (self.ticks - from) as f32 / self.rate
    }

    /// The next one's turn, and waits until everything has run back.
    fn turn(&mut self) {
        self.play(vec![Step::Goggles, Step::Wait(3.8)]);
        assert_eq!(self.yous.borrow().time, Time::Waits);
    }

    fn open(&self) -> bool {
        self.yous.borrow().open()
    }

    fn has(&self) -> [bool; 3] {
        let yous = self.yous.borrow();
        Side::ALL.map(|side| yous.hangs(side))
    }
}

fn script_of(side: Side) -> Vec<Step> {
    match side {
        Side::Pink => pink(),
        Side::Green => green(),
        Side::Blue => blue(),
    }
}

/// The whole puzzle by its script, and out through the drain.
#[test]
fn the_other_yous_can_be_played_through() {
    let mut run = Playthrough::new(world(), Route::Zone(YOUS)).expect("starts");
    let mut ticks = 0;
    loop {
        let tick = run.advance().expect("it does not get stuck");
        ticks += 1;
        if let Some(shot) = &tick.shot {
            println!("{:7.2} s {shot}: {:.2}", ticks as f32 / 60.0, run.game.player().feet);
        }
        if tick.done {
            break;
        }
    }
    println!("{:.1} s, {:?}", ticks as f32 / 60.0, run.warnings());
    assert!(run.warnings().is_empty(), "{:?}", run.warnings());
}

/// Each of the three gets done what they have to do in their own time, at any rate.
#[test]
fn three_attempts_do_it_at_any_rate() {
    for rate in [60.0, 72.0, 120.0] {
        let mut plays = Plays::new(rate);
        for side in Side::ALL {
            assert_eq!(plays.side(), side);
            let took = plays.play(script_of(side));
            println!("{rate}: {side:?} took {took:.1} s, the clock says {:.1}", plays.yous.borrow().seconds());
            if side != Side::Blue {
                assert!(!plays.open());
                plays.turn();
            }
        }
        plays.wait(1.0);
        assert!(plays.open(), "{:?}", plays.yous.borrow().bath);
    }
}
