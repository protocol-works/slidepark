//! Starting from downloaded files: the browser build's app, which shows a loading screen while
//! the park's files arrive, builds each scene as soon as its files are in, and then opens on
//! the title like the native window.
//!
//! [`Loading`] is the loading state machine, independent of where the files come from (the
//! page in the browser, or a built site's folder with `--site`). [`Park`] is the Rune app's
//! state: the loading screen, then the game's [`Shell`] with the loading screen fading off it.

mod source;
mod view;

pub use source::{FolderSource, Progress, SOUND_GROUP, Source};

use relic::prelude::WarmBudget;
use relic_rune::{RelicCompositor, RelicConfig, RelicFrame};
use rune::{App, AppSpec, Cx, El, KeyEvent, Live, Mods, Tx, el};

use crate::app::shell::{self, Host, Shell, VIEWPORT_SLOT};
use crate::app::window::{self, FONTS, ParkCompositor, WINDOW_SIZE};
use crate::audio::{Bank, BankLoader};
use crate::bake::BakeQuality;
use crate::files::Files;
use crate::game::Game;
use crate::look;
use crate::quality::{Quality, QualityPreset, TemporalChoice};
use crate::world::{Builder, LoadOptions, Part, World};

/// Seconds the loading screen takes to fade off the title.
const CURTAIN_SECONDS: f32 = 1.4;
/// Sounds decoded per loading frame so the browser UI stays responsive during FLAC decoding.
const SOUNDS_PER_FRAME: usize = 3;
/// Upper bound on pre-warm frames for the starting zone behind the loading screen.
const MAX_WARM_FRAMES: u32 = 24;

/// Where loading has got to.
enum Stage {
    /// Files are arriving; each scene is built once its files are in.
    Scenes {
        builder: Box<Builder>,
        /// The scene named on screen this frame and built on the next, so the name is
        /// showing while the frame stalls on the build.
        announced: Option<Part>,
    },
    /// Every scene is built; the sounds are decoded a few per frame once they are in.
    Sound {
        world: Box<World>,
        loader: BankLoader,
    },
    /// Zone 0 (the observatory) uploads its GPU textures, meshes and pipelines under a bounded
    /// [`WarmBudget`] behind the loading screen so frame 1 opens without a hitch.
    Warm {
        world: Box<World>,
        bank: Bank,
        frames: u32,
        ready: bool,
    },
    /// Progressive web boot: Observatory (zone 0) is built and warming on the GPU behind the
    /// loading screen while the remaining zones, links and sounds continue downloading in the
    /// background.
    WarmInitial {
        world: Box<World>,
        builder: Box<Builder>,
        frames: u32,
        ready: bool,
    },
    /// Progressive web boot: Observatory is ready to enter immediately while `builder` finishes
    /// the rest of the park in the background.
    ReadyProgressive {
        world: Box<World>,
        builder: Box<Builder>,
    },
    /// Everything is ready.
    Done(Box<World>, Bank),
    /// Something failed; the message says what.
    Failed(String),
}

/// What [`Loading::take_ready`] hands off when the loading screen is ready to enter play.
enum ReadyLoad {
    Full(World, Bank),
    Progressive {
        world: World,
        builder: Box<Builder>,
        source: Box<dyn Source>,
        files: Files,
    },
}

/// Continues downloading, building remaining zones/links, and decoding sound in the background
/// while the player explores the Observatory.
pub struct BackgroundLoad {
    source: Box<dyn Source>,
    files: Files,
    builder: Box<Builder>,
    loader: BankLoader,
    evicted_non_audio: bool,
    mute: bool,
}

impl BackgroundLoad {
    fn new(source: Box<dyn Source>, files: Files, builder: Box<Builder>, mute: bool) -> Self {
        Self {
            source,
            files,
            builder,
            loader: BankLoader::new(),
            evicted_non_audio: false,
            mute,
        }
    }

    /// Advances background loading by at most one scene build or one small batch of FLAC/Ogg
    /// decodes. Returns `true` once the entire park and sound bank are installed.
    fn step(&mut self, shell: &mut Shell) -> bool {
        if let Err(why) = self.source.poll(&self.files) {
            eprintln!("background load: {why}");
            shell.game_mut().loading_more = false;
            return true;
        }
        if let Some((part, ready)) = next_ready(&self.builder, self.source.as_ref()) {
            if ready {
                match self.builder.step_into_world(&mut shell.game_mut().world) {
                    Ok(Some(Part::Zone(index))) => {
                        shell.game_mut().register_loaded_zone(index);
                        evict_zone_bytes(&self.files, Part::Zone(index));
                    }
                    Ok(Some(Part::Link(_))) => {}
                    Ok(None) => {}
                    Err(e) => {
                        eprintln!("background build {}: {e}", scene_title(part));
                        shell.game_mut().loading_more = false;
                        return true;
                    }
                }
            }
            return false;
        }
        if !self.evicted_non_audio {
            self.files.evict(|path| !path.starts_with("audio/"));
            self.evicted_non_audio = true;
        }
        if !self.source.group_done(SOUND_GROUP) {
            return false;
        }
        match self.loader.step(&self.files, SOUNDS_PER_FRAME) {
            Ok(true) => {
                self.files.evict(|_| true);
                let bank = std::mem::take(&mut self.loader).finish();
                shell.install_sound_bank(bank, self.mute);
                shell.game_mut().loading_more = false;
                true
            }
            Ok(false) => false,
            Err(e) => {
                eprintln!("background sound: {e}");
                shell.game_mut().loading_more = false;
                true
            }
        }
    }
}

fn evict_zone_bytes(files: &Files, part: Part) {
    if let Part::Zone(_) = part {
        let name = part.name();
        let dir = format!("{name}/");
        let bake = format!("bake/{name}.");
        files.evict(|path| path.starts_with(&dir) || path.starts_with(&bake));
    }
}

/// The loading state machine: polls a [`Source`], builds scenes as their files arrive, and
/// ends with the world and the decoded sounds (or hands off Observatory early in the browser).
pub struct Loading {
    source: Option<Box<dyn Source>>,
    files: Files,
    stage: Stage,
    /// The download's progress at the last step.
    pub progress: Progress,
    /// Scenes built so far, and in all.
    pub scenes: (usize, usize),
    /// What is happening, for the screen.
    pub status: String,
    start: Start,
}

impl Loading {
    /// Loads everything from `source`, with the light shipped beside the files.
    pub fn new(source: Box<dyn Source>, start: Start) -> Self {
        let files = Files::memory(Default::default());
        let options = LoadOptions {
            quality: BakeQuality::Shipped,
            files: files.clone(),
            max_texels: start.max_texels,
            ..LoadOptions::default()
        };
        let builder = Builder::new(options, None);
        let total = builder.remaining().count();
        Self {
            source: Some(source),
            files,
            stage: Stage::Scenes {
                builder: Box::new(builder),
                announced: None,
            },
            progress: Progress::default(),
            scenes: (0, total),
            status: "Opening the gates".to_owned(),
            start,
        }
    }

    /// Why loading failed, if it did.
    pub fn failure(&self) -> Option<&str> {
        match &self.stage {
            Stage::Failed(why) => Some(why),
            _ => None,
        }
    }

    /// Takes the world and sounds (or progressive handoff) once ready.
    fn take_ready(&mut self) -> Option<ReadyLoad> {
        match std::mem::replace(&mut self.stage, Stage::Failed("already started".into())) {
            Stage::Done(world, bank) => Some(ReadyLoad::Full(*world, bank)),
            Stage::ReadyProgressive { world, builder } => {
                let source = self.source.take()?;
                Some(ReadyLoad::Progressive {
                    world: *world,
                    builder,
                    source,
                    files: self.files.clone(),
                })
            }
            other => {
                self.stage = other;
                None
            }
        }
    }

    /// Advances by one frame: takes in the files that arrived and does at most one costly
    /// thing (build one scene, or decode a small batch of sounds).
    pub fn step(&mut self) {
        if matches!(
            self.stage,
            Stage::Failed(_) | Stage::Done(..) | Stage::ReadyProgressive { .. }
        ) {
            return;
        }
        let Some(source) = &mut self.source else {
            return;
        };
        match source.poll(&self.files) {
            Ok(progress) => self.progress = progress,
            Err(why) => {
                self.stage = Stage::Failed(why);
                return;
            }
        }
        let stage = std::mem::replace(&mut self.stage, Stage::Failed(String::new()));
        self.stage = self.advance(stage);
    }

    /// Incrementally pre-warms the starting scene (zone 0) on the GPU while [`Stage::Warm`]
    /// or [`Stage::WarmInitial`] is active behind the loading screen.
    fn warm_initial_scene(&mut self, frame: &mut RelicFrame<'_>) {
        let (world, ready) = match &mut self.stage {
            Stage::Warm { world, ready, .. } | Stage::WarmInitial { world, ready, .. } => {
                (world, ready)
            }
            _ => return,
        };
        if !*ready {
            match world.zone(0) {
                Some(zone) => {
                    let progress =
                        frame.warm_scene(VIEWPORT_SLOT, &zone.zone.scene, WarmBudget::default());
                    if progress.complete {
                        *ready = true;
                    }
                }
                None => *ready = true,
            }
        }
    }

    fn advance(&mut self, stage: Stage) -> Stage {
        let Some(source) = self.source.as_deref() else {
            return Stage::Failed("download source missing".into());
        };
        match stage {
            Stage::Scenes {
                mut builder,
                announced: Some(part),
            } => match builder.step() {
                Ok(_) => {
                    self.scenes.0 += 1;
                    // Drop this zone's raw bytes from memory once built; shared textures stay
                    // cached in `Builder`'s `Assets` and paths remain known to `Files::exists`.
                    evict_zone_bytes(&self.files, part);
                    // Interactive browser boot: enter Observatory immediately once zone 0 is
                    // built (~25 MB) and stream the remaining zones, links and sounds in the
                    // background while the player explores. Headless `--loading-shots` keeps
                    // the full loading screen sequence.
                    if part == Part::Zone(0) && !rune::is_headless() {
                        let world = builder.take_initial_world();
                        self.status = "Warming the observatory".to_owned();
                        return Stage::WarmInitial {
                            world: Box::new(world),
                            builder,
                            frames: 0,
                            ready: false,
                        };
                    }
                    Stage::Scenes {
                        builder,
                        announced: None,
                    }
                }
                Err(e) => Stage::Failed(format!("{}: {e}", scene_title(part))),
            },
            Stage::Scenes {
                builder,
                announced: None,
            } => match next_ready(&builder, source) {
                None => {
                    // Every scene is built: drop all remaining non-audio bytes before decoding
                    // sound so peak browser memory stays low.
                    self.files.evict(|path| !path.starts_with("audio/"));
                    self.status = "Tuning the sound".to_owned();
                    Stage::Sound {
                        world: Box::new(builder.finish()),
                        loader: BankLoader::new(),
                    }
                }
                Some((part, true)) => {
                    self.status = format!("Building {}", scene_title(part));
                    Stage::Scenes {
                        builder,
                        announced: Some(part),
                    }
                }
                Some((part, false)) => {
                    self.status = format!("Fetching {}", scene_title(part));
                    Stage::Scenes {
                        builder,
                        announced: None,
                    }
                }
            },
            Stage::Sound { world, mut loader } if source.group_done(SOUND_GROUP) => {
                match loader.step(&self.files, SOUNDS_PER_FRAME) {
                    Ok(true) => {
                        self.files.evict(|_| true);
                        let bank = loader.finish();
                        if rune::is_headless() {
                            self.status = "Ready".to_owned();
                            Stage::Done(world, bank)
                        } else {
                            self.status = "Warming the observatory".to_owned();
                            Stage::Warm {
                                world,
                                bank,
                                frames: 0,
                                ready: false,
                            }
                        }
                    }
                    Ok(false) => {
                        let (done, total) = loader.progress();
                        self.status = format!("Tuning the sound ({done}/{total})");
                        Stage::Sound { world, loader }
                    }
                    Err(e) => Stage::Failed(format!("sound: {e}")),
                }
            }
            Stage::Warm {
                world,
                bank,
                frames,
                ready,
            } => {
                let next_frames = frames.saturating_add(1);
                if ready || next_frames >= MAX_WARM_FRAMES {
                    self.status = "Ready".to_owned();
                    Stage::Done(world, bank)
                } else {
                    Stage::Warm {
                        world,
                        bank,
                        frames: next_frames,
                        ready,
                    }
                }
            }
            Stage::WarmInitial {
                world,
                builder,
                frames,
                ready,
            } => {
                let next_frames = frames.saturating_add(1);
                if ready || next_frames >= MAX_WARM_FRAMES {
                    self.status = "Ready".to_owned();
                    Stage::ReadyProgressive { world, builder }
                } else {
                    Stage::WarmInitial {
                        world,
                        builder,
                        frames: next_frames,
                        ready,
                    }
                }
            }
            other => other,
        }
    }
}

/// The next scene to build, and whether its files are all in.
fn next_ready(builder: &Builder, source: &dyn Source) -> Option<(Part, bool)> {
    let part = builder.remaining().next()?;
    Some((part, source.group_done(part.name())))
}

/// A scene's name as the loading screen says it.
fn scene_title(part: Part) -> String {
    match part {
        Part::Zone(_) => format!("the {}", part.name()),
        Part::Link(_) => {
            let mut words = part.name().split('-');
            let ride = words.next().unwrap_or("ride");
            let to = words.next_back().unwrap_or("park");
            format!("the {ride} to the {to}")
        }
    }
}

/// The browser build's app state.
pub enum Park {
    /// The loading screen.
    Loading(Box<Loading>),
    /// The game, with the loading screen fading off it.
    Playing {
        /// The game's shell, as in the native window.
        shell: Box<Shell>,
        /// The loading screen's opacity while it fades.
        curtain: Live<f32>,
        /// The fade: when it began (on the frame clock), once it has.
        fade: Fade,
        /// What the curtain shows: the bytes and the scenes loaded.
        loaded: (u64, usize),
        /// Remaining zones, links and sounds streaming in the background during progressive boot.
        background: Option<Box<BackgroundLoad>>,
    },
}

impl Host for Park {
    fn shell_mut(&mut self) -> Option<&mut Shell> {
        match self {
            Self::Playing { shell, .. } => Some(shell),
            Self::Loading(_) => None,
        }
    }
}

/// The loading screen fading off the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fade {
    /// Not begun: it begins on the next frame.
    Pending,
    /// Began at this time on the frame clock.
    Since(f64),
    /// Over: the screen is gone.
    Over,
}

impl Fade {
    /// The curtain's opacity at `now`, and the fade's next state.
    fn at(self, now: f64) -> (f32, Self) {
        let since = match self {
            Self::Pending => now,
            Self::Since(since) => since,
            Self::Over => return (0.0, Self::Over),
        };
        let left = 1.0 - ((now - since) as f32 / CURTAIN_SECONDS).clamp(0.0, 1.0);
        if left <= 0.0 {
            (0.0, Self::Over)
        } else {
            // Smoothstep: the screen lifts gently, then quickly, then settles.
            (left * left * (3.0 - 2.0 * left), Self::Since(since))
        }
    }
}

/// How the game starts once everything is loaded.
#[derive(Clone, Copy, Debug)]
pub struct Start {
    /// Most pixels the scene renders at.
    pub pixel_budget: (u32, u32),
    /// Start with the sound off.
    pub mute: bool,
    /// Render quality: a preset, or `None` for automatic.
    pub quality: Option<QualityPreset>,
    /// Temporal anti-aliasing.
    pub taa: TemporalChoice,
    /// Halve textures over this many texels at load (a phone or tablet); `None` keeps them
    /// whole.
    pub max_texels: Option<u32>,
    /// Offer, once, to add the park to the Home Screen (the page asks this of an iPhone browser
    /// outside the installed app).
    pub home_hint: bool,
}

/// Starts the game in `park` if loading has finished (or Observatory is ready to enter).
fn start_if_ready(park: &mut Park) {
    let Park::Loading(loading) = park else {
        return;
    };
    let start = loading.start;
    let loaded = (loading.progress.total, loading.scenes.1);
    let Some(ready) = loading.take_ready() else {
        return;
    };
    let (world, bank, background) = match ready {
        ReadyLoad::Full(world, bank) => (world, Some(bank), None),
        ReadyLoad::Progressive {
            world,
            builder,
            source,
            files,
        } => (
            world,
            None,
            Some(Box::new(BackgroundLoad::new(
                source, files, builder, start.mute,
            ))),
        ),
    };
    let Some(mut game) = Game::start_in_zone(world, 0) else {
        loading.stage = Stage::Failed("the observatory did not load".into());
        return;
    };
    game.loading_more = background.is_some();
    let mut shell = Shell::play(game.with_title(), start.pixel_budget, None)
        .with_pad(crate::app::pad::Pad::open())
        .with_quality(Quality::chosen(start.quality).with_temporal(start.taa))
        .with_home_hint(start.home_hint);
    if let Some(bank) = bank {
        shell = shell.with_sound_on_gesture(bank, start.mute);
    }
    *park = Park::Playing {
        shell: Box::new(shell),
        curtain: Live::new(1.0),
        fade: Fade::Pending,
        loaded,
        background,
    };
}

fn view(park: &Park, cx: &mut Cx<Park>) -> El {
    let window = cx.window_size();
    match park {
        Park::Loading(loading) => view::screen(loading, window),
        Park::Playing {
            shell,
            curtain,
            fade,
            loaded,
            ..
        } => {
            let game = window::play_view::<Park>(shell, shell::Screen::of(cx));
            if *fade == Fade::Over {
                game
            } else {
                el().key("park")
                    .w_full()
                    .h_full()
                    .child(game)
                    .child(view::curtain(curtain, loaded.0, loaded.1, window))
            }
        }
    }
}

fn poll(park: &mut Park, now: f64, tx: &mut Tx) -> bool {
    match park {
        Park::Loading(loading) => {
            loading.step();
            start_if_ready(park);
            true
        }
        Park::Playing {
            shell,
            curtain,
            fade,
            background,
            ..
        } => {
            if let Some(bg) = background
                && bg.step(shell)
            {
                *background = None;
            }
            let rebuild = shell::poll(shell, now, tx);
            let was = *fade;
            let (opacity, next) = was.at(now);
            curtain.set(opacity);
            *fade = next;
            rebuild || (next == Fade::Over && was != Fade::Over)
        }
    }
}

fn on_key_down(park: &mut Park, event: &KeyEvent, tx: &mut Tx) -> bool {
    park.shell_mut()
        .is_some_and(|s| shell::on_key_down(s, event, tx))
}

fn on_key_up(park: &mut Park, event: &KeyEvent, tx: &mut Tx) -> bool {
    park.shell_mut()
        .is_some_and(|s| shell::on_key_up(s, event, tx))
}

fn on_modifiers(park: &mut Park, mods: Mods, tx: &mut Tx) {
    if let Some(s) = park.shell_mut() {
        shell::on_modifiers(s, mods, tx);
    }
}

fn on_focus(park: &mut Park, focused: bool, tx: &mut Tx) {
    if let Some(s) = park.shell_mut() {
        window::on_focus(s, focused, tx);
    }
}

/// The app: the loading screen over `source`, then the game.
pub fn app(source: Box<dyn Source>, start: Start) -> App<Park> {
    let mut spec = AppSpec::without_init("slidepark", WINDOW_SIZE, view);
    spec.min_size = Some((640.0, 360.0));
    spec.fonts = &FONTS;
    spec.families = ("Inter Variable", "IBM Plex Mono");
    spec.poll = Some(poll);
    let relic = RelicCompositor::with_config(
        RelicConfig::new()
            .post_processing(Some(look::base()))
            .on_prewarm(|park: &mut Park, frame| match park {
                Park::Loading(loading) => loading.warm_initial_scene(frame),
                Park::Playing { shell, .. } => window::prewarm_scene(shell, frame),
            })
            .on_frame(|park: &mut Park, frame| {
                if let Park::Playing { shell, .. } = park {
                    window::draw_scene(shell, frame);
                }
            }),
    );
    App::new(spec)
        .with_state(Park::Loading(Box::new(Loading::new(source, start))))
        .on_key_capture(on_key_down)
        .on_key_up_capture(on_key_up)
        .on_modifiers(on_modifiers)
        .on_focus(on_focus)
        .compositor(ParkCompositor::new(relic, |park: &Park| match park {
            Park::Loading(_) => true,
            Park::Playing {
                shell,
                fade,
                background,
                ..
            } => !shell.overlays.paused || *fade != Fade::Over || background.is_some(),
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curtain_lifts_once_over_its_time_and_stays_lifted() {
        let (start, fade) = Fade::Pending.at(10.0);
        assert!((start - 1.0).abs() < 1e-6 && fade == Fade::Since(10.0));
        let (half, fade) = fade.at(10.0 + f64::from(CURTAIN_SECONDS) / 2.0);
        assert!((half - 0.5).abs() < 1e-3, "{half}");
        let (gone, fade) = fade.at(10.0 + f64::from(CURTAIN_SECONDS));
        assert!(gone == 0.0 && fade == Fade::Over);
        assert_eq!(fade.at(99.0), (0.0, Fade::Over));
    }

    #[test]
    fn scenes_are_named_for_people() {
        assert_eq!(scene_title(Part::Zone(1)), "the greenhouse");
        assert_eq!(scene_title(Part::Link(0)), "the slide to the greenhouse");
        assert_eq!(scene_title(Part::Link(3)), "the tram to the observatory");
    }

    #[test]
    fn bank_loader_decodes_incrementally_in_small_batches() {
        let files = Files::default();
        let mut loader = BankLoader::new();
        let (done, total) = loader.progress();
        assert_eq!(done, 0);
        assert!(total > SOUNDS_PER_FRAME);

        let finished = loader.step(&files, SOUNDS_PER_FRAME).expect("first batch");
        assert!(!finished);
        assert_eq!(loader.progress().0, SOUNDS_PER_FRAME);

        let mut steps = 1;
        while !loader.step(&files, SOUNDS_PER_FRAME).expect("next batch") {
            steps += 1;
        }
        assert_eq!(loader.progress(), (total, total));
        assert!(steps > 1);
        let _bank = loader.finish();
    }
}
