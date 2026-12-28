//! The scripted playthrough as a GPU-free state machine: it feeds each zone's script to the
//! real game one tick at a time and says when a screenshot is due.

use std::f32::consts::PI;

use relic::prelude::Vec3;

use crate::game::{Event, Game, Mode};
use crate::input::Input;
use crate::route::{Later, MOUTHS};
use crate::script::{ScriptRunner, Step};
use crate::world::World;
use crate::zone::{BuildResult, Visit};
use crate::zones::{GREENHOUSE, HALL, LAST_DOOR, ZONES};

/// The fixed tick of the playthrough, seconds.
pub const TICK: f32 = 1.0 / 60.0;
/// Seconds a script may idle after its last step before the run is declared stuck.
const IDLE_LIMIT: f32 = 6.0;
/// Seconds the playthrough looks at the title before it presses Enter.
const TITLE_SECONDS: f32 = 2.0;
/// Seconds for which somebody goes on into the room at the very end, and in which they then turn round once.
const GOES_IN: f32 = 0.9;
const LOOKS_ROUND: f32 = 2.0;
/// Longest playthrough, in seconds of game time.
const TIME_LIMIT: f32 = 4800.0;
/// Where the full route ends: the second time the player reaches it, after everything.
const LAST_STOP: usize = GREENHOUSE;

/// Where a playthrough starts and ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The whole story: round the park, down the slide that is the wrong colour, and out again
    /// into the greenhouse, with one wrong mouth on the way.
    Full,
    /// One zone, from its spawn into its slide mouth.
    Zone(usize),
    /// One link, top to bottom.
    Link(usize),
}

/// What one tick of the playthrough produced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tick {
    /// A screenshot to take now, named `<scene>-<mark>`.
    pub shot: Option<String>,
    /// Where it is taken from and what it looks at, if not what the player sees.
    pub from: Option<(Vec3, Vec3)>,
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
    /// Whether they are back in the first room through the last door.
    came_through: bool,
    /// Seconds spent on the title, and whether Enter has been pressed.
    title: f32,
    title_started: bool,
    warnings: Vec<String>,
    /// Times the player has come to [`LAST_STOP`].
    homecomings: u8,
    /// Whether the one wrong mouth has been taken.
    missed: bool,
    /// The strip being filmed, if any, and whether strips are wanted.
    film: Option<Film>,
    filming: bool,
}

/// A strip of pictures being taken.
#[derive(Clone, Copy, Debug)]
struct Film {
    name: &'static str,
    taken: u8,
    frames: u8,
    every: f32,
    /// Seconds until the next.
    left: f32,
}

impl Playthrough {
    /// Starts `route` in `world`.
    pub fn new(world: World, route: Route) -> BuildResult<Self> {
        let game = match route {
            // A world that is loaded as one goes along has only the rooms around the first.
            Route::Full => {
                let first = world.zones.iter().position(Option::is_some);
                Game::start_in_zone(world, first.unwrap_or(0))
            }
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
            came_through: false,
            title: 0.0,
            title_started: false,
            warnings: Vec::new(),
            homecomings: 0,
            missed: false,
            film: None,
            filming: false,
        };
        run.load_script();
        Ok(run)
    }

    /// Takes the pictures of every [`crate::script::Step::Film`] as well.
    pub fn with_film(mut self, on: bool) -> Self {
        self.filming = on;
        self
    }

    /// Starts wherever in the story `later` is.
    pub fn at_later(mut self, later: Option<Later>) -> Self {
        if let Some(later) = later {
            self.game = self.game.at_later(later);
            // The first lap went through it once, and the end of the second is there.
            self.homecomings = 1 + u8::from(self.game.route().home());
            self.load_script();
        }
        self
    }

    /// The script for the zone the player has come to: on the second lap the zone's own for that
    /// visit, else its puzzle's solution and its walk.
    fn steps(&mut self, zone: usize) -> Option<Vec<Step>> {
        let route = self.game.route();
        let loaded = self.game.world.zone(zone)?;
        let home = self.homecomings == 2 && !route.summer() && !route.is_late();
        let reels = route.reels();
        let lit = route.is_late().then(|| route.lit());
        let again = route.astray() || home || (route.summer() && reels > 0) || lit.is_some();
        if let (true, Some(revisit)) = (again, loaded.zone.revisit) {
            let clue = route.clue().filter(|_| zone == HALL);
            let mut take = clue.map_or(0, |clue| clue.mouth);
            if clue.is_some() && !self.missed && self.route == Route::Full {
                // Once, the wrong one: it has to bring the player back.
                self.missed = true;
                take = (take + 4) % MOUTHS;
            }
            let mut steps = revisit(&Visit {
                clue,
                reels,
                lit,
                take,
            });
            if home && self.route == Route::Full {
                // And on into the third lap, by the slide the lens has opened.
                let exit = loaded.zone.exits.first().map(|exit| exit.trigger_center);
                steps.extend(exit.into_iter().flat_map(crate::zones::to_the_matinee));
            }
            return Some(steps);
        }
        let mut steps = loaded.zone.gameplay.solve.clone();
        steps.extend_from_slice(&loaded.zone.script);
        Some(steps)
    }

    /// Problems met on the way: script steps that timed out.
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    fn load_script(&mut self) {
        self.note_stuck();
        self.runner = match self.game.mode() {
            // First the puzzle that opens the exit, then the zone's own walk.
            Mode::Walk { zone } => self.steps(zone).map(|mut steps| {
                let route = self.game.route();
                if (route.summer() || route.is_late()) && self.game.goggles_on() {
                    // The rooms of the film are written for somebody who comes in today.
                    steps.splice(0..0, [Step::Goggles, Step::Wait(1.0)]);
                }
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
            let before = *left;
            *left -= TICK;
            let now = *left;
            // Out of the last door they look round once more.
            let turns = self.came_through && now < 0.0;
            let mut input = Input::default();
            if turns && now > -GOES_IN {
                input.forward = 1.0;
            } else if turns {
                input.look_yaw = PI / LOOKS_ROUND * TICK;
                input.look_pitch = -0.12 / LOOKS_ROUND * TICK;
            }
            self.game.step(TICK, &input);
            if before > 0.0 && now <= 0.0 {
                tick.shot = Some(format!("{}-return", self.scene_name()));
                tick.done = !self.came_through;
            } else if now <= -GOES_IN - LOOKS_ROUND {
                tick.shot = Some(format!("{}-way-back", self.scene_name()));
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
            let mut view = self.game.player().view();
            view.item = runner.seeks().and_then(|item| self.game.item_at(item));
            let scripted = runner.tick(TICK, &view);
            input = scripted.input;
            if let Some(name) = scripted.shot {
                tick.shot = Some(format!("{scene_before}-{name}"));
                tick.from = scripted.from;
            }
            if let Some((name, frames, every)) = scripted.film.filter(|_| self.filming) {
                self.film = Some(Film {
                    name,
                    taken: 0,
                    frames,
                    every,
                    left: 0.0,
                });
            }
            let last = self.homecomings == 2 && self.route != Route::Full;
            if runner.finished() && last {
                // Home again, and played enough.
                self.note_stuck();
                self.closing = Some(1.5);
            } else if runner.finished() {
                self.idle += TICK;
                if self.idle > IDLE_LIMIT {
                    self.note_stuck();
                    let feet = self.game.player().feet;
                    let hud = self.game.hud();
                    let route = self.game.route();
                    let trouble = &self.warnings;
                    return Err(format!(
                        "zone '{scene_before}': the script ended without entering the slide (player at {feet:.2}, \
                         {route:?}, told {:?}, {trouble:?}); \
                         its last step should walk into `exit.trigger_center`",
                        hud.objective
                    )
                    .into());
                }
            }
        }
        if let Mode::Ride { link, .. } = self.game.mode()
            && let Some(cord) = (self.game.world.link(link)).and_then(|l| l.link.cord.as_ref())
        {
            input.interact = cord.is_due();
        }
        let event = self.game.step(TICK, &input);
        if let Some(film) = &mut self.film {
            film.left -= TICK;
            if film.left <= 0.0 && tick.shot.is_none() {
                film.taken += 1;
                film.left += film.every;
                tick.shot = Some(format!("{scene_before}-{}-{:02}", film.name, film.taken));
                if film.taken >= film.frames {
                    self.film = None;
                }
            }
        }

        if let (Mode::Ride { link, .. }, Some(progress)) =
            (self.game.mode(), self.game.ride_progress())
            && let Some(loaded) = self.game.world.link(link)
            && let Some(mark) = loaded.link.marks.get(self.marks_taken)
            && progress >= mark.at
        {
            tick.shot = Some(format!("{}-{}", loaded.name, mark.name));
            self.marks_taken += 1;
            if self.filming {
                self.film = Some(Film {
                    name: mark.name,
                    frames: 8,
                    every: 0.4,
                    left: 0.4,
                    taken: 0,
                });
            }
        }

        match event {
            Some(Event::RideStarted(_)) => {
                self.note_stuck();
                self.runner = None;
                self.marks_taken = 0;
            }
            Some(Event::Arrived(zone)) => match self.route {
                Route::Full => {
                    self.homecomings += u8::from(zone == LAST_STOP);
                    self.load_script();
                }
                _ => tick.done = true,
            },
            Some(Event::Ended) => {
                self.note_stuck();
                self.runner = None;
                // The title again, once it has come up out of the dark.
                self.closing = Some(4.5);
                self.came_through = scene_before == ZONES[LAST_DOOR].name;
            }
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
    use crate::game::Stage;
    use crate::hud_state::STOP_COUNT;
    use crate::world::LoadOptions;
    use crate::zones::{HOUSE, PIER};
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

    /// Runs the full route and returns the camera path, the shot names, the warnings and what the
    /// narrator said, checking on the way that it is one unbroken movement.
    fn run() -> (Vec<Vec3>, Vec<String>, Vec<String>, Vec<&'static str>) {
        let mut run = Playthrough::new(world(), Route::Full).expect("starts");
        let (mut path, mut shots) = (Vec::new(), Vec::new());
        let view = |run: &Playthrough| run.game.view(16.0 / 9.0).expect("a view").camera;
        let mut before = (run.game.stage(), view(&run));
        let (mut changes, mut rides) = (0, 0);
        let mut walked = false;
        let (mut said, mut saying) = (Vec::new(), None);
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
                let [was, is] =
                    [&before.1, &now.1].map(|view| (view.target - view.eye).normalize());
                // Who shuts their eyes as one of them opens them as another.
                assert!(
                    is.dot(was) > 0.9 || run.game.eyes_shut(),
                    "the view swung round in one tick {place}, from {was:.2} at {:.2} to {is:.2} at {:.2}",
                    before.1.eye,
                    now.1.eye
                );
            } else {
                changes += 1;
            }
            path.push(now.1.eye);
            let line = run.game.hud().subtitle.map(|line| line.id);
            if line != saying {
                said.extend(line);
                saying = line;
            }
            let hud = run.game.hud();
            assert!(
                line.is_none() || !(run.game.in_title() || hud.quiet || hud.bare),
                "{line:?} is said over a picture that is not to be talked over {place}"
            );
            if let (Stage::Zone(_), Stage::Link(_)) = (before.0, now.0) {
                rides += 1;
            }
            before = now;
            walked = matches!(run.game.mode(), Mode::Walk { .. });
            shots.extend(tick.shot);
            if tick.done {
                break;
            }
        }
        // Four rides round the park, one down to the hall, one wrong, three rooms there and
        // back, and the way out. Then one to the pictures and three there and back, and at last one
        // to the depot, the tram, three there and back and one to the last door.
        assert_eq!(rides, 4 + 1 + 1 + 6 + 1 + 1 + 6 + 2 + 6 + 1);
        assert_eq!(
            changes,
            2 * rides + 1,
            "every ride changes the scene twice, and the end once"
        );
        assert!(
            !run.game.route().astray(),
            "and the park keeps to its map again"
        );
        assert!(run.game.seen_it_all(), "the last door has been reached");
        (path, shots, run.warnings().to_vec(), said)
    }

    /// The picture house is where a game with reels starts, wherever it would have begun, and its
    /// slide leads on to the pier. The end of the second lap is in the greenhouse.
    #[test]
    fn a_later_start_is_in_its_own_room_and_goes_on_from_there() {
        let link = |name| crate::world::link_index(name).expect("a ride");
        let world = |link| {
            let options = LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                ..LoadOptions::default()
            };
            World::load_ride(&options, link).expect("a ride and its two rooms")
        };
        let mut run = Playthrough::new(world(link("film-house-pier")), Route::Zone(PIER))
            .expect("starts")
            .at_later(Some(Later::Summer(0)));
        assert_eq!(run.scene_name(), "house");
        while !run.advance().expect("the slide is found").done {}
        assert_eq!(run.scene_name(), "pier");
        let home = Later::LapTwo(4);
        let run = Playthrough::new(world(link("slide-greenhouse-house")), Route::Zone(HOUSE))
            .expect("starts")
            .at_later(Some(home));
        assert_eq!(run.scene_name(), "greenhouse");
    }

    /// Walks each zone's own script without solving its puzzle first: the walk ends at the
    /// exit, and the exit must not take the player.
    #[test]
    fn no_exit_opens_before_its_puzzle_is_solved() {
        // (A room without a puzzle has nothing to open.)
        for zone in 0..STOP_COUNT {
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

    /// Each visit to the picture house can be played through, and its door stays shut until then.
    #[test]
    fn every_visit_to_the_picture_house_can_be_played() {
        for later in (0..4).map(Later::Summer).chain([Later::Late(0)]) {
            let world = World::load(&LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                only_zone: Some(HOUSE),
                only_link: None,
                ..LoadOptions::default()
            })
            .expect("the zone builds");
            let mut run = Playthrough::new(world, Route::Zone(HOUSE))
                .expect("starts")
                .at_later(Some(later));
            let mut told = false;
            while !run.advance().expect("it does not get stuck").done {
                told |= !run.game.hud().objective.is_empty();
            }
            assert!(told, "nobody says what to do on {later:?}");
            assert!(
                run.warnings().is_empty(),
                "on {later:?}: {:?}",
                run.warnings()
            );
        }
    }

    #[test]
    fn the_full_route_completes_and_replays_exactly() {
        let (path, shots, warnings, said) = run();
        println!("the narrator: {said:?}");
        assert!(warnings.is_empty(), "{warnings:?}");
        // Every zone and every link produced at least one screenshot, and it ended where it began.
        for name in (crate::zones::ZONES.iter().map(|z| z.name))
            .chain(crate::links::LINKS.iter().map(|l| l.name))
        {
            assert!(
                shots.iter().any(|s| s.starts_with(name)),
                "no screenshot in {name}: {shots:?}"
            );
        }
        // The route went through every puzzle on the way.
        for zone in &crate::zones::ZONES[..STOP_COUNT] {
            let solved = format!("{}-puzzle-solved", zone.name);
            assert!(shots.contains(&solved), "{solved} missing: {shots:?}");
        }
        assert_eq!(shots.first().map(String::as_str), Some("observatory-title"));
        assert_eq!(
            shots.last().map(String::as_str),
            Some("observatory-way-back")
        );
        assert!(path.iter().all(|p| p.is_finite()));

        let (again, shots_again, _, said_again) = run();
        assert_eq!(shots, shots_again);
        assert_eq!(said, said_again);
        assert_eq!(said.first(), Some(&"dome-early"));
        let once: std::collections::HashSet<_> = said.iter().collect();
        assert_eq!(once.len(), said.len(), "something is said twice: {said:?}");
        assert!(
            path == again,
            "the same script produced a different camera path"
        );
    }
}
