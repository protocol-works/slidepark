//! Plays the game from a headset's frames.

use relic_xr::{XrFrame, XrPose};
use slidepark::app::playthrough::{Playthrough, Route, TICK};
use slidepark::game::{Game, Mode};
use slidepark::input::Input;
use slidepark::world::World;
use slidepark::zone::BuildResult;

use crate::rig::{Head, Rig};

/// The longest the game is stepped at once; a frame takes as many steps as it needs.
const LONGEST_STEP: f32 = 1.0 / 90.0;

/// Who plays.
pub enum Player {
    /// Whoever wears the headset.
    Wearer {
        game: Box<Game>,
        /// Set on the first frame, when it is known where the head looks.
        rig: Option<Rig>,
    },
    /// The scripted route.
    Script {
        run: Box<Playthrough>,
        rig: Rig,
        /// Time not yet stepped; `None` once the route is complete, and the picture stays.
        owed: Option<f32>,
    },
}

impl Player {
    /// A player wearing the headset, in `zone` or where the game begins.
    pub fn wearer(world: World, zone: Option<usize>) -> BuildResult<Self> {
        let game = Game::start_in_zone(world, zone.unwrap_or(0))
            .ok_or("the starting scene is not loaded")?;
        Ok(Self::Wearer {
            game: Box::new(game),
            rig: None,
        })
    }

    /// The script, through `zone` or the whole park.
    pub fn script(world: World, zone: Option<usize>) -> BuildResult<Self> {
        let route = zone.map_or(Route::Full, Route::Zone);
        let run = Playthrough::new(world, route)?;
        let camera = run
            .game
            .view(1.0)
            .ok_or("the starting scene is not loaded")?
            .camera;
        Ok(Self::Script {
            rig: Rig::along(camera.target - camera.eye, Head::default()),
            run: Box::new(run),
            owed: Some(0.0),
        })
    }

    /// The game being played.
    pub fn game_mut(&mut self) -> &mut Game {
        match self {
            Self::Wearer { game, .. } => game,
            Self::Script { run, .. } => &mut run.game,
        }
    }

    /// Advances the game to `frame`. Returns where the tracked space then stands in the scene
    /// on screen.
    pub fn step(&mut self, frame: &XrFrame, dt: f32) -> BuildResult<XrPose> {
        let head = Head::between(&frame.views);
        match self {
            Self::Wearer { game, rig } => {
                let rig = rig.get_or_insert_with(|| Rig::facing(game.player().yaw, head));
                let (yaw, pitch) = (game.player().yaw, game.player().pitch);
                let mut input = rig.input(head, &frame.actions, yaw, pitch);
                if !matches!(game.mode(), Mode::Walk { .. }) {
                    // The ride has its own idea of where to look; the head looks for itself.
                    (input.look_yaw, input.look_pitch) = (0.0, 0.0);
                }
                let steps = (dt / LONGEST_STEP).ceil().max(1.0);
                for _ in 0..steps as u32 {
                    game.step(dt / steps, &input);
                    // Turns and presses happen once.
                    input = Input {
                        forward: input.forward,
                        strafe: input.strafe,
                        sprint: input.sprint,
                        interact_held: input.interact_held,
                        ..Input::default()
                    };
                }
                let riding = !matches!(game.mode(), Mode::Walk { .. });
                origin(game, rig, riding)
            }
            Self::Script { run, rig, owed } => {
                if let Some(time) = owed {
                    *time += dt;
                }
                while let Some(time) = owed.filter(|time| *time >= TICK) {
                    *owed = Some(time - TICK);
                    if run.advance()?.done {
                        println!("slidepark: the script is complete");
                        *owed = None;
                    }
                }
                origin(&run.game, rig, true)
            }
        }
    }
}

fn origin(game: &Game, rig: &mut Rig, riding: bool) -> BuildResult<XrPose> {
    let camera = game
        .view(1.0)
        .ok_or("the scene on screen is not loaded")?
        .camera;
    Ok(rig.origin(camera.eye, camera.target - camera.eye, riding))
}
