//! The scripted playthrough as a GPU-free state machine: it feeds each zone's script to the
//! real game one tick at a time and says when a screenshot is due.

use crate::game::{Event, Game, Mode};
use crate::input::Input;
use crate::script::ScriptRunner;
use crate::world::World;
use crate::zone::BuildResult;

/// The fixed tick of the playthrough, seconds.
pub const TICK: f32 = 1.0 / 60.0;
/// Seconds a script may idle after its last step before the run is declared stuck.
const IDLE_LIMIT: f32 = 6.0;
/// Seconds the playthrough looks at the title before it presses Enter.
const TITLE_SECONDS: f32 = 2.0;
/// Longest playthrough, in seconds of game time.
const TIME_LIMIT: f32 = 1200.0;

/// Where a playthrough starts and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The whole loop: every zone and link, back to the first zone.
    Full,
    /// One zone, from its spawn into its slide mouth.
    Zone(usize),
    /// One link, top to bottom.
    Link(usize),
}

/// What one tick of the playthrough produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// A screenshot to take now, named `<scene>-<mark>`.
    pub shot: Option<String>,
    /// The playthrough is over.
    pub done: bool,
}

/// A playthrough in progress.
pub struct Playthrough {
    /// The game being driven.
    pub game: Game,
    route: Route,
    runner: Option<ScriptRunner>,
    /// Ride marks already taken on the current link.
    marks_taken: usize,
    idle: f32,
    /// Countdown to the closing screenshot once the route is complete.
    closing: Option<f32>,
    /// Seconds spent on the title, and whether Enter has been pressed.
    title: f32,
    title_started: bool,
    warnings: Vec<String>,
}

impl Playthrough {
    /// Starts `route` in `world`.
    pub fn new(world: World, route: Route) -> BuildResult<Self> {
        let game = match route {
            Route::Full => Game::start_in_zone(world, 0),
            Route::Zone(zone) => Game::start_in_zone(world, zone),
            Route::Link(link) => Game::start_on_link(world, link),
        }
        .ok_or("the scene the playthrough starts in is not loaded")?;
        // A run that starts on foot opens on the title, as the game does (if the zone it
        // starts in has one).
        let game = game.with_title();
        let mut run = Self {
            game,
            route,
            runner: None,
            marks_taken: 0,
            idle: 0.0,
            closing: None,
            title: 0.0,
            title_started: false,
            warnings: Vec::new(),
        };
        run.load_script();
        Ok(run)
    }

    /// Problems met on the way: script steps that timed out.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    fn load_script(&mut self) {
        self.note_stuck();
        self.runner = match self.game.mode() {
            // First the puzzle that opens the exit, then the zone's own walk.
            Mode::Walk { zone } => self.game.world.zone(zone).map(|z| {
                let mut steps = z.zone.gameplay.solve.clone();
                steps.extend_from_slice(&z.zone.script);
                ScriptRunner::new(steps)
            }),
            _ => None,
        };
        self.idle = 0.0;
    }

    fn note_stuck(&mut self) {
        if let (Some(runner), Mode::Walk { zone } | Mode::Enter { zone, .. }) =
            (&self.runner, self.game.mode())
        {
            let name = self.game.world.zone(zone).map_or("?", |z| z.name);
            for (index, step) in runner.stuck() {
                self.warnings.push(format!(
                    "zone '{name}': script step {index} timed out: {step:?}"
                ));
            }
        }
    }

    /// Advances the game by one [`TICK`].
    pub fn advance(&mut self) -> BuildResult<Tick> {
        let mut tick = Tick::default();
        if let Some(left) = &mut self.closing {
            self.game.step(TICK, &Input::default());
            *left -= TICK;
            if *left <= 0.0 {
                tick.shot = Some(format!("{}-return", self.scene_name()));
                tick.done = true;
            }
            return Ok(tick);
        }

        if self.game.in_title() {
            // Look at the title for a moment, press Enter, and catch the glide on its way.
            let before = self.title;
            self.title += TICK;
            let crossed = |at: f32| before < at && self.title >= at;
            let start = self.title > TITLE_SECONDS && !self.title_started;
            self.title_started |= start;
            if crossed(TITLE_SECONDS) {
                tick.shot = Some(format!("{}-title", self.scene_name()));
            } else if crossed(TITLE_SECONDS + crate::title::GLIDE_SECONDS * 0.3) {
                tick.shot = Some(format!("{}-title-glide", self.scene_name()));
            }
            let input = Input {
                start,
                ..Input::default()
            };
            self.game.step(TICK, &input);
            return Ok(tick);
        }

        let mut input = Input::default();
        let scene_before = self.scene_name();
        if let (Mode::Walk { .. }, Some(runner)) = (self.game.mode(), &mut self.runner) {
            let scripted = runner.tick(TICK, &self.game.player().view());
            input = scripted.input;
            if let Some(name) = scripted.shot {
                tick.shot = Some(format!("{scene_before}-{name}"));
            }
            if runner.finished() {
                self.idle += TICK;
                if self.idle > IDLE_LIMIT {
                    let feet = self.game.player().feet;
                    return Err(format!(
                        "zone '{scene_before}': the script ended without entering the slide (player at {feet:.2}); \
                         its last step should walk into `exit.trigger_center`"
                    )
                    .into());
                }
            }
        }
        let event = self.game.step(TICK, &input);

        if let (Mode::Ride { link, .. }, Some(progress)) =
            (self.game.mode(), self.game.ride_progress())
            && let Some(loaded) = self.game.world.link(link)
            && let Some(mark) = loaded.link.marks.get(self.marks_taken)
            && progress >= mark.at
        {
            tick.shot = Some(format!("{}-{}", loaded.name, mark.name));
            self.marks_taken += 1;
        }

        match event {
            Some(Event::RideStarted(_)) => {
                self.note_stuck();
                self.runner = None;
                self.marks_taken = 0;
            }
            Some(Event::Arrived(zone)) => match self.route {
                Route::Full if zone == 0 => self.closing = Some(1.5),
                Route::Full => self.load_script(),
                _ => tick.done = true,
            },
            Some(Event::ZoneCompleted(_)) => {
                self.note_stuck();
                tick.done = true;
            }
            None => {}
        }
        if self.game.time() > TIME_LIMIT {
            return Err(format!(
                "the playthrough did not finish in {TIME_LIMIT} s (in '{scene_before}')"
            )
            .into());
        }
        Ok(tick)
    }

    /// Name of the zone or link the game is in.
    pub fn scene_name(&self) -> &'static str {
        match self.game.mode() {
            Mode::Walk { zone } | Mode::Enter { zone, .. } | Mode::Alight { zone, .. } => {
                self.game.world.zone(zone).map_or("zone", |z| z.name)
            }
            Mode::Ride { link, .. } | Mode::Settle { link, .. } | Mode::Rise { link, .. } => {
                self.game.world.link(link).map_or("link", |l| l.name)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::world::LoadOptions;
    use relic::prelude::Vec3;

    fn world() -> World {
        World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: None,
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("every zone and link builds")
    }

    /// Runs the full route and returns the camera path, the shot names and the warnings,
    /// checking on the way that it is one unbroken movement.
    fn run() -> (Vec<Vec3>, Vec<String>, Vec<String>) {
        let mut run = Playthrough::new(world(), Route::Full).expect("starts");
        let (mut path, mut shots) = (Vec::new(), Vec::new());
        let view = |run: &Playthrough| run.game.view(16.0 / 9.0).expect("a view").camera;
        let mut before = (run.game.stage(), view(&run));
        let mut changes = 0;
        let mut walked = false;
        loop {
            let tick = run.advance().expect("the route does not get stuck");
            let now = (run.game.stage(), view(&run));
            let place = format!(
                "in {:?} at {:.2} s ({:?})",
                now.0,
                run.game.time(),
                run.game.mode()
            );
            // The eye never jumps and the view never swings round. (After a change of
            // scene the eye is in the new scene's coordinates: the one place where its
            // position may differ, and the seams are measured in `seams.rs`.)
            if now.0 == before.0 {
                // On foot the eye is the character controller's, which may climb a step in
                // a tick; everywhere else the game moves the camera itself.
                let walking = matches!(run.game.mode(), Mode::Walk { .. }) && walked;
                let moved = (now.1.eye - before.1.eye).length();
                assert!(walking || moved < 0.4, "the eye jumped {moved} m {place}");
                let turned = (now.1.target - now.1.eye)
                    .normalize()
                    .dot((before.1.target - before.1.eye).normalize());
                assert!(turned > 0.9, "the view swung round in one tick {place}");
            } else {
                changes += 1;
            }
            path.push(now.1.eye);
            before = now;
            walked = matches!(run.game.mode(), Mode::Walk { .. });
            shots.extend(tick.shot);
            if tick.done {
                break;
            }
        }
        assert_eq!(changes, 8, "every ride changes the scene twice");
        (path, shots, run.warnings().to_vec())
    }

    /// Walks each zone's own script without solving its puzzle first: the walk ends at the
    /// exit, and the exit must not take the player.
    #[test]
    fn no_exit_opens_before_its_puzzle_is_solved() {
        for zone in 0..crate::zones::ZONES.len() {
            let world = World::load(&LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                only_zone: Some(zone),
                only_link: None,
                ..LoadOptions::default()
            })
            .expect("the zone builds");
            let mut game = Game::start_in_zone(world, zone).expect("starts");
            let script = game.world.zone(zone).expect("loaded").zone.script.clone();
            let mut runner = ScriptRunner::new(script);
            let mut after = 0.0;
            while after < 1.5 {
                let mut input = runner.tick(TICK, &game.player().view()).input;
                if runner.finished() {
                    after += TICK;
                    // Lean on the key, too.
                    input.interact = true;
                }
                let event = game.step(TICK, &input);
                assert!(event.is_none(), "zone {zone} let the player out: {event:?}");
            }
            assert!(matches!(game.mode(), Mode::Walk { .. }));
            let hud = game.hud();
            assert!(!hud.puzzles[zone].solved);
            assert!(!hud.objective.is_empty(), "zone {zone} gives no nudge");
        }
    }

    #[test]
    fn the_full_route_completes_and_replays_exactly() {
        let (path, shots, warnings) = run();
        assert!(warnings.is_empty(), "{warnings:?}");
        // Every zone and every link produced at least one screenshot, and the loop closed.
        for name in crate::zones::ZONES
            .iter()
            .map(|z| z.name)
            .chain(crate::links::LINKS.iter().map(|l| l.name))
        {
            assert!(
                shots.iter().any(|s| s.starts_with(name)),
                "no screenshot in {name}: {shots:?}"
            );
        }
        // The route went through every puzzle on the way.
        for zone in crate::zones::ZONES {
            let solved = format!("{}-puzzle-solved", zone.name);
            assert!(shots.contains(&solved), "{solved} missing: {shots:?}");
        }
        assert_eq!(shots.first().map(String::as_str), Some("observatory-title"));
        assert_eq!(shots.last().map(String::as_str), Some("observatory-return"));
        assert!(path.iter().all(|p| p.is_finite()));

        let (again, shots_again, _) = run();
        assert_eq!(shots, shots_again);
        assert!(
            path == again,
            "the same script produced a different camera path"
        );
    }
}
