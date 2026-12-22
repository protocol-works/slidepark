//! Starting from downloaded files: the browser build's app, which shows a loading screen while
//! the park's files arrive, builds each scene as soon as its files are in, and then opens on
//! the title like the native window.
//!
//! [`Loading`] is the loading state machine, independent of where the files come from (the
//! page in the browser, or a built site's folder with `--site`). [`Park`] is the Rune app's
//! state: the loading screen, then the game's [`Shell`] with the loading screen fading off it.

mod source;
mod view;

pub use source::{FolderSource, Progress, SOUND_GROUP, Source, parse_manifest};

use relic::prelude::WarmBudget;
use relic_rune::{RelicCompositor, RelicConfig, RelicFrame};
use rune::{App, AppSpec, Cx, El, KeyEvent, Live, Mods, Tx, el};

use crate::app::shell::{self, Host, Shell};
use crate::app::window::{self, FONTS, ParkCompositor, WINDOW_SIZE, WarmQueue};
use crate::audio::{Bank, BankLoader};
use crate::bake::BakeQuality;
use crate::files::Files;
use crate::game::Game;
use crate::hud_state::map_stop;
use crate::links::LINKS;
use crate::look;
use crate::quality::{Quality, QualityPreset, TemporalChoice};
use crate::world::{Builder, LoadOptions, Part, World};
use crate::zones::ZONES;

/// Seconds the loading screen takes to fade off the title.
const CURTAIN_SECONDS: f32 = 1.4;
/// Sounds decoded per loading frame so the browser UI stays responsive during FLAC/Ogg decoding.
const SOUNDS_PER_FRAME: usize = 3;
/// Generous per-frame GPU pre-warm budget while behind the loading screen so all 8 scenes and
/// PostFX pipelines compile up front without blocking browser UI responsiveness.
const LOADING_WARM_BUDGET: WarmBudget = WarmBudget {
    max_textures: 8,
    max_meshes: 24,
    max_pipelines: 6,
};

/// Files of one scene that a later one decodes again, as another kind of map or with another
/// relief. The decoded textures of a scene outlive it, its files do not, apart from these.
const KEPT: &[&str] = &[
    "cistern/brick_height.jpg",
    "cistern/hull_height.jpg",
    "whale/ply_height.jpg",
    "whale/sawn_height.jpg",
];

/// Drops the files of the zone `name`, whose scene is built, from memory. Shared textures stay
/// cached in the [`Builder`]'s `Assets` and paths remain known to [`Files::exists`].
fn drop_files(files: &Files, name: &str) {
    let dir = format!("{name}/");
    let bake = format!("bake/{name}.");
    files
        .evict(|path| (path.starts_with(&dir) || path.starts_with(&bake)) && !KEPT.contains(&path));
}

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
    /// Every zone, link and PostFX pipeline compiles & uploads under [`LOADING_WARM_BUDGET`]
    /// behind the loading screen (finishing with Observatory last) so gameplay has zero
    /// first-visit shader stutters.
    Warm {
        world: Box<World>,
        bank: Bank,
        queue: WarmQueue,
    },
    /// Everything is ready.
    Done(Box<World>, Bank),
    /// Something failed; the message says what.
    Failed(String),
}

/// The loading state machine: polls a [`Source`], builds scenes as their files arrive, and
/// ends with the world and the decoded sounds.
pub struct Loading {
    source: Box<dyn Source>,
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
            source,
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

    /// Takes the world and the sounds once [`Self::done`].
    pub fn take(&mut self) -> Option<(World, Bank)> {
        match std::mem::replace(&mut self.stage, Stage::Failed("already started".into())) {
            Stage::Done(world, bank) => Some((*world, bank)),
            other => {
                self.stage = other;
                None
            }
        }
    }

    /// Advances by one frame: takes in the files that arrived and does at most one costly
    /// thing (build one scene, or decode the sounds).
    pub fn step(&mut self) {
        if matches!(self.stage, Stage::Failed(_) | Stage::Done(..)) {
            return;
        }
        match self.source.poll(&self.files) {
            Ok(progress) => self.progress = progress,
            Err(why) => {
                self.stage = Stage::Failed(why);
                return;
            }
        }
        let stage = std::mem::replace(&mut self.stage, Stage::Failed(String::new()));
        self.stage = self.advance(stage);
    }

    /// Incrementally pre-warms every zone, link and PostFX pipeline on the GPU while
    /// [`Stage::Warm`] is active behind the loading screen.
    fn warm_initial_scene(&mut self, frame: &mut RelicFrame<'_>) {
        if let Stage::Warm { world, queue, .. } = &mut self.stage
            && !queue.is_complete()
        {
            queue.step(world, frame, LOADING_WARM_BUDGET);
        }
    }

    fn advance(&mut self, stage: Stage) -> Stage {
        match stage {
            Stage::Scenes {
                mut builder,
                announced: Some(part),
            } => match builder.step() {
                Ok(_) => {
                    self.scenes.0 += 1;
                    if let Part::Zone(_) = part {
                        drop_files(&self.files, part.name());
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
            } => match next_ready(&builder, self.source.as_ref()) {
                None => {
                    // Every scene is built: drop all remaining non-audio bytes before decoding
                    // sound so peak browser memory stays low.
                    let heard = ["audio/", "voice/"];
                    self.files
                        .evict(|path| !heard.iter().any(|dir| path.starts_with(dir)));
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
            Stage::Sound { world, mut loader } if self.source.group_done(SOUND_GROUP) => {
                match loader.step(&self.files, SOUNDS_PER_FRAME) {
                    Ok(true) => {
                        self.files.evict(|_| true);
                        let bank = loader.finish();
                        if rune::is_headless() {
                            self.status = "Ready".to_owned();
                            Stage::Done(world, bank)
                        } else {
                            let queue =
                                WarmQueue::for_world(&world, self.start.max_texels.is_none());
                            self.status = queue.current().map_or_else(
                                || "Ready".to_owned(),
                                |p| format!("Warming {}", scene_title(p)),
                            );
                            Stage::Warm { world, bank, queue }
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
            Stage::Warm { world, bank, queue } => {
                if let Some(part) = queue.current() {
                    self.status = format!("Warming {}", scene_title(part));
                    Stage::Warm { world, bank, queue }
                } else {
                    self.status = "Ready".to_owned();
                    Stage::Done(world, bank)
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

/// A scene's name as the loading screen says it. The rooms under the hill are not on the park's
/// map, and it does not give them away.
fn scene_title(part: Part) -> String {
    let place = |zone: usize| ZONES[map_stop(zone)].name;
    match part {
        Part::Zone(zone) => format!("the {}", place(zone)),
        Part::Link(index) => {
            let ride = part.name().split('-').next().unwrap_or("ride");
            let to = LINKS.get(index).map_or("park", |link| place(link.to));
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
    /// The zone the game starts in (its index in `ZONES`): the observatory, with the title, unless
    /// the page's address or `--zone` names another.
    pub zone: usize,
}

/// Starts the game in `park` if loading has finished.
fn start_if_ready(park: &mut Park) {
    let Park::Loading(loading) = park else {
        return;
    };
    let start = loading.start;
    let Some((world, bank)) = loading.take() else {
        return;
    };
    let Some(game) = Game::start_in_zone(world, start.zone) else {
        let name = ZONES.get(start.zone).map_or("the first zone", |z| z.name);
        loading.stage = Stage::Failed(format!("the {name} did not load"));
        return;
    };
    let loaded = (loading.progress.total, loading.scenes.1);
    let mut shell = Shell::play(game.with_title(), start.pixel_budget, None)
        .with_sound_on_gesture(bank, start.mute)
        .with_pad(crate::app::pad::Pad::open())
        .with_quality(Quality::chosen(start.quality).with_temporal(start.taa))
        .with_home_hint(start.home_hint);
    shell.mark_warmed();
    *park = Park::Playing {
        shell: Box::new(shell),
        curtain: Live::new(1.0),
        fade: Fade::Pending,
        loaded,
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
            ..
        } => {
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
        RelicConfig::web()
            .features(relic::render::GPU_TIMING_FEATURES)
            .with_hdr_compact(true)
            .with_shader_f16(true)
            .with_subgroups(true)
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
            Park::Playing { shell, fade, .. } => !shell.overlays.paused || *fade != Fade::Over,
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Bytes;
    use std::path::Path;

    /// Everything the site ships, from this checkout, as if it had all arrived at once.
    struct Arrived;

    impl Source for Arrived {
        fn poll(&mut self, files: &Files) -> Result<Progress, String> {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            if files.exists("bake/observatory.bin") {
                return Ok(Progress::default());
            }
            let list = std::fs::read_to_string(root.join("web/files.txt"))
                .map_err(|e| format!("web/files.txt: {e}"))?;
            let paths = list.lines().filter_map(|line| line.split_once('\t'));
            for (group, path) in paths.filter(|(group, _)| *group != SOUND_GROUP) {
                let folder = if path.starts_with("bake/") {
                    "web"
                } else {
                    "assets"
                };
                let bytes = std::fs::read(root.join(folder).join(path))
                    .map_err(|e| format!("{group}: {path}: {e}"))?;
                files.insert(path.to_owned(), Bytes::from(bytes));
            }
            Ok(Progress::default())
        }

        fn group_done(&self, group: &str) -> bool {
            group != SOUND_GROUP
        }
    }

    /// The browser drops a zone's files once its scene is built, which no native run does: every
    /// later scene must do without them.
    #[test]
    fn every_scene_of_the_site_builds_after_the_files_of_the_ones_before_are_dropped() {
        let start = Start {
            pixel_budget: (1600, 900),
            mute: true,
            quality: None,
            taa: TemporalChoice::Automatic,
            max_texels: Some(64),
            home_hint: false,
            zone: 0,
        };
        let mut loading = Loading::new(Box::new(Arrived), start);
        while matches!(loading.stage, Stage::Scenes { .. }) {
            loading.step();
        }
        assert_eq!(
            loading.failure(),
            None,
            "a file that a later scene decodes again belongs in KEPT"
        );
        assert_eq!(loading.scenes.0, loading.scenes.1);
    }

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
        let deep = LINKS.iter().position(|l| l.name == "slide-hall-deep-end");
        let deep = deep.expect("the ride to the Deep End");
        assert_eq!(scene_title(Part::Link(deep)), "the slide to the greenhouse");
        assert_eq!(scene_title(Part::Zone(LINKS[deep].to)), "the greenhouse");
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
