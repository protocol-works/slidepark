//! Plays the game from a headset's frames.

use relic_xr::{XrFrame, XrHand, XrPose};
use slidepark::app::playthrough::{Playthrough, Route, TICK};
use slidepark::files::Files;
use slidepark::game::{Event, Game, Mode};
use slidepark::input::Input;
use slidepark::route::Later;
use slidepark::streaming::StreamEvent;
use slidepark::world::World;
use slidepark::zone::BuildResult;
use slidepark::zones::OBSERVATORY;

use crate::hands::{HapticQueue, Told, VrHands};
use crate::locomotion::{Locomotion, LocomotionConfig};
use crate::rig::{Head, Rig};
use crate::toolbelt::Toolbelt;
use crate::visuals::VrVisuals;

/// The longest the game is stepped at once; a frame takes as many steps as it needs.
const LONGEST_STEP: f32 = 1.0 / 90.0;

/// State of a live headset player (boxed to keep [`Player`] compact).
pub struct WearerState {
    game: Game,
    /// Set on the first frame, when it is known where the head looks.
    rig: Option<Rig>,
    /// Configurable turn/move/comfort controller.
    locomotion: Locomotion,
    /// Two-handed proximity + distance grab state machine.
    hands: VrHands,
    /// Waist toolbelt & grabbable flashlight.
    toolbelt: Toolbelt,
    /// Pre-spawned VR overlay meshes across zones and links.
    visuals: VrVisuals,
    /// Most recent zone walked in, for releasing held items on ride entry.
    last_walk_zone: Option<usize>,
    /// The game is over, and nobody has asked yet.
    ended: bool,
}

/// Who plays.
pub enum Player {
    /// Whoever wears the headset.
    Wearer(Box<WearerState>),
    /// The scripted route.
    Script {
        run: Box<Playthrough>,
        rig: Rig,
        /// Time not yet stepped; `None` once the route is complete, and the picture stays.
        owed: Option<f32>,
    },
}

impl Player {
    /// A player wearing the headset, in `zone`, on `link`, or where `later` in the story begins.
    pub fn wearer(
        mut world: World,
        files: &Files,
        zone: usize,
        link: Option<usize>,
        later: Option<Later>,
        then: bool,
        locomotion: LocomotionConfig,
    ) -> BuildResult<Self> {
        let visuals = VrVisuals::install(&mut world, files);
        let game = if let Some(link_idx) = link {
            Game::start_on_link(world, link_idx).ok_or("the starting link is not loaded")?
        } else {
            Game::start_in_zone(world, zone).ok_or("the starting scene is not loaded")?
        };
        let game = match later {
            Some(later) => game.at_later(later),
            None => game,
        };
        let mut game = if then {
            game.with_goggles_settled()
        } else {
            game
        };
        game.play_mut().enable_vr_mode();
        let toolbelt = Toolbelt::new(game.player().eye(), game.player().yaw);
        Ok(Self::Wearer(Box::new(WearerState {
            game,
            rig: None,
            locomotion: Locomotion::new(locomotion),
            hands: VrHands::default(),
            toolbelt,
            visuals,
            last_walk_zone: None,
            ended: false,
        })))
    }

    /// The script, through `zone` or the whole park.
    pub fn script(
        world: World,
        zone: Option<usize>,
        later: Option<Later>,
        then: bool,
    ) -> BuildResult<Self> {
        let route = zone.map_or(Route::Full, Route::Zone);
        let mut run = Playthrough::new(world, route)?.at_later(later);
        if then {
            run.game = run.game.with_goggles_settled();
        }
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
            Self::Wearer(state) => &mut state.game,
            Self::Script { run, .. } => &mut run.game,
        }
    }

    /// The game being played.
    pub fn game(&self) -> &Game {
        match self {
            Self::Wearer(state) => &state.game,
            Self::Script { run, .. } => &run.game,
        }
    }

    /// The hands of whoever wears the headset.
    pub fn hands(&self) -> Option<&VrHands> {
        match self {
            Self::Wearer(state) => Some(&state.hands),
            Self::Script { .. } => None,
        }
    }

    /// The hands let go of what they hold.
    pub fn let_go(&mut self) {
        if let Self::Wearer(state) = self {
            let zone = match state.game.mode() {
                Mode::Walk { zone } => Some(zone),
                _ => state.last_walk_zone,
            };
            (state.hands).release_all(zone, &mut state.game, &mut state.toolbelt);
        }
    }

    /// What the HUD says about the player's hands.
    pub fn told(&self) -> Told {
        match self {
            Self::Wearer(state) => state.hands.told(),
            Self::Script { .. } => Told::default(),
        }
    }

    /// Current VR locomotion and comfort configuration.
    pub fn locomotion_config(&self) -> LocomotionConfig {
        match self {
            Self::Wearer(state) => state.locomotion.config,
            Self::Script { .. } => LocomotionConfig::default(),
        }
    }

    /// Updates VR locomotion and comfort configuration live.
    pub fn set_locomotion_config(&mut self, config: LocomotionConfig) {
        if let Self::Wearer(state) = self {
            state.locomotion.config = config;
        }
    }

    /// Whether the game has come to its end since this was asked last.
    pub fn take_ended(&mut self) -> bool {
        match self {
            Self::Wearer(state) => std::mem::take(&mut state.ended),
            Self::Script { .. } => false,
        }
    }

    /// It is all over: the game begins again in the observatory, which is loaded.
    pub fn open_again(&mut self) -> bool {
        self.jump_to_zone(OBSERVATORY) && self.game_mut().open_again()
    }

    /// Releases any held items, jumps to `zone`'s spawn point, and re-centers the tracked rig.
    pub fn jump_to_zone(&mut self, zone: usize) -> bool {
        let Self::Wearer(state) = self else {
            return false;
        };
        let prev = state.last_walk_zone.take().or(match state.game.mode() {
            Mode::Walk { zone } => Some(zone),
            _ => None,
        });
        state
            .hands
            .release_all(prev, &mut state.game, &mut state.toolbelt);
        if state.game.jump_to_zone(zone) {
            state.rig = None;
            state.toolbelt = Toolbelt::new(state.game.player().eye(), state.game.player().yaw);
            true
        } else {
            false
        }
    }

    /// Releases held items, resets the player to the current zone's spawn, and re-centers the rig.
    pub fn reset_position(&mut self) -> bool {
        let Self::Wearer(state) = self else {
            return false;
        };
        let prev = state.last_walk_zone.take().or(match state.game.mode() {
            Mode::Walk { zone } => Some(zone),
            _ => None,
        });
        state
            .hands
            .release_all(prev, &mut state.game, &mut state.toolbelt);
        if state.game.reset_player_in_zone() {
            state.rig = None;
            state.toolbelt = Toolbelt::new(state.game.player().eye(), state.game.player().yaw);
            true
        } else {
            false
        }
    }

    /// Installs VR hand/torch/vignette overlay nodes into a freshly streamed-in `zone`.
    pub fn install_streamed_zone_visuals(&mut self, zone: usize) {
        if let Self::Wearer(state) = self
            && let Some(loaded) = state.game.world.zones.get_mut(zone).and_then(Option::as_mut)
        {
            state
                .visuals
                .install_streamed_zone(zone, &mut loaded.zone.scene);
        }
    }

    /// Forgets the VR overlay nodes of an evicted `zone` or `link` scene.
    pub fn evict_streamed_visuals(&mut self, zone: Option<usize>, link: Option<usize>) {
        if let Self::Wearer(state) = self {
            if let Some(zone) = zone {
                state.visuals.evict_zone(zone);
            }
            if let Some(link) = link {
                state.visuals.evict_link(link);
            }
        }
    }

    /// Installs VR comfort-vignette overlay nodes into a freshly streamed-in `link`.
    pub fn install_streamed_link_visuals(&mut self, link: usize) {
        if let Self::Wearer(state) = self
            && let Some(loaded) = state.game.world.links.get_mut(link).and_then(Option::as_mut)
        {
            state
                .visuals
                .install_streamed_link(link, &mut loaded.link.scene);
        }
    }

    /// Installs the VR hand, toolbelt, and comfort-vignette overlay nodes into newly streamed-in scenes
    /// and forgets those of evicted ones.
    pub fn install_streamed(&mut self, events: &[StreamEvent]) {
        for &event in events {
            match event {
                StreamEvent::ZoneInstalled(z) => self.install_streamed_zone_visuals(z),
                StreamEvent::LinkInstalled(l) => self.install_streamed_link_visuals(l),
                StreamEvent::ZoneEvicted(z) => self.evict_streamed_visuals(Some(z), None),
                StreamEvent::LinkEvicted(l) => self.evict_streamed_visuals(None, Some(l)),
            }
        }
    }

    /// Advances the game to `frame`. Returns where the tracked space then stands in the scene
    /// on screen plus any Touch Plus haptic pulses emitted this frame.
    pub fn step(&mut self, frame: &XrFrame, dt: f32) -> BuildResult<(XrPose, HapticQueue)> {
        self.step_with_menu(frame, dt, false)
    }

    /// Like [`Self::step`], suppressing locomotion and hand interactions while `menu_open` is
    /// `true` so pointing and clicking on the Left-Menu VR Settings panel never fires tools.
    pub fn step_with_menu(
        &mut self,
        frame: &XrFrame,
        dt: f32,
        menu_open: bool,
    ) -> BuildResult<(XrPose, HapticQueue)> {
        let head = Head::between(&frame.views);
        match self {
            Self::Wearer(state) => {
                let WearerState {
                    game,
                    rig,
                    locomotion,
                    hands,
                    toolbelt,
                    visuals,
                    last_walk_zone,
                    ended,
                } = state.as_mut();
                let rig = rig.get_or_insert_with(|| Rig::facing(game.player().yaw, head));
                let (yaw, pitch) = (game.player().yaw, game.player().pitch);
                let mut input = if menu_open {
                    rig.rest(head, &frame.actions);
                    Input::default()
                } else {
                    rig.input_with(dt, head, &frame.actions, yaw, pitch, locomotion.config, true)
                };
                let button_goggles = input.goggles;
                if !menu_open {
                    input.goggles |= hands.take_goggles_toggle();
                }
                if !matches!(game.mode(), Mode::Walk { .. }) {
                    // The ride has its own idea of where to look; the head looks for itself.
                    (input.look_yaw, input.look_pitch) = (0.0, 0.0);
                }
                let steps = (dt / LONGEST_STEP).ceil().max(1.0);
                for _ in 0..steps as u32 {
                    let over = game.step(dt / steps, &input) == Some(Event::Ended);
                    *ended |= over;
                    if let Mode::Walk { zone } = game.mode() {
                        // Some rooms of the last lap put the player elsewhere, and so does its last door.
                        let put = (game.play().film(zone)).is_some_and(|film| film.acts.put.is_some());
                        if put || (over && !game.in_title()) {
                            rig.face(game.player().yaw, head);
                        }
                    }
                    // Turns and presses happen once.
                    input = Input {
                        forward: input.forward,
                        strafe: input.strafe,
                        sprint: input.sprint,
                        goggles_held: input.goggles_held,
                        ..Input::default()
                    };
                }

                let walk_zone = match game.mode() {
                    Mode::Walk { zone } => Some(zone),
                    _ => None,
                };
                let walking = walk_zone.is_some();
                let mut stage_origin = origin(game, rig, !walking, dt)?;
                let mut actions_world = frame.actions.transformed_by(stage_origin);
                let mut haptics = HapticQueue::default();
                if button_goggles && walking && game.goggles_found() {
                    haptics.push(XrHand::Left, 0.34, 0.035, 115.0);
                }

                let head_local_pos =
                    (frame.views.left.pose.position + frame.views.right.pose.position) * 0.5;
                let mut head_world = XrPose::new(
                    stage_origin.position + stage_origin.orientation * head_local_pos,
                    (stage_origin.orientation * frame.views.left.pose.orientation).normalize(),
                );

                if let Some(zone) = walk_zone {
                    *last_walk_zone = Some(zone);
                    if menu_open {
                        hands.rest(&actions_world);
                    } else {
                        let physics = game.world.zone(zone).map(|z| &z.physics);
                        if let Some(landing) =
                            locomotion.step(dt, true, false, &actions_world, physics)
                        {
                            game.teleport_player(landing);
                            stage_origin = origin(game, rig, false, 0.0)?;
                            actions_world = frame.actions.transformed_by(stage_origin);
                            head_world = XrPose::new(
                                stage_origin.position
                                    + stage_origin.orientation * head_local_pos,
                                (stage_origin.orientation * frame.views.left.pose.orientation)
                                    .normalize(),
                            );
                            haptics.push(XrHand::Left, 0.35, 0.035, 110.0);
                        }
                        let hand_haptics = hands.step(
                            dt,
                            zone,
                            head_world.position,
                            &actions_world,
                            game,
                            toolbelt,
                        );
                        for pulse in hand_haptics.iter() {
                            haptics.push(
                                pulse.hand,
                                pulse.amplitude,
                                pulse.duration,
                                pulse.frequency_hz,
                            );
                        }
                    }
                } else {
                    if let Some(prev_zone) = last_walk_zone.take() {
                        hands.release_all(Some(prev_zone), game, toolbelt);
                    }
                    hands.rest(&actions_world);
                    locomotion.step(dt, false, true, &actions_world, None);
                }

                game.set_flashlight_override(Some(toolbelt.light_override()));

                visuals.update(
                    game,
                    head_world,
                    &actions_world,
                    hands,
                    toolbelt,
                    &locomotion.teleport,
                    locomotion.vignette(),
                    walking,
                );
                Ok((stage_origin, haptics))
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
                Ok((origin(&run.game, rig, true, dt)?, HapticQueue::default()))
            }
        }
    }
}

fn origin(game: &Game, rig: &mut Rig, riding: bool, dt: f32) -> BuildResult<XrPose> {
    let camera = game
        .view(1.0)
        .ok_or("the scene on screen is not loaded")?
        .camera;
    Ok(rig.origin(camera.eye, camera.target - camera.eye, riding, dt))
}
