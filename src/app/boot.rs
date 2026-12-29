//! Starting from downloaded files: the browser build's app, which shows a loading screen while
//! the park's files arrive, builds each scene as soon as its files are in, and then opens on
//! the title like the native window.
//!
//! [`Loading`] is the loading state machine, independent of where the files come from (the
//! page in the browser, or a built site's folder with `--site`). [`Park`] is the Rune app's
//! state: the loading screen, then the game's [`Shell`] with the loading screen fading off it.

mod source;
mod upload;
mod view;

pub use source::{FolderSource, Progress, SOUND_GROUP, Source, parse_manifest};

use relic::prelude::WarmBudget;
use relic_rune::{RelicConfig, RelicFrame};
use rune::{App, AppSpec, Cx, El, KeyEvent, Live, Mods, Tx, el};

use self::upload::{Device, Upload};
use crate::app::shell::{self, Host, Shell};
use crate::app::window::{self, FONTS, ParkCompositor, WINDOW_SIZE, WarmQueue};
use crate::assets::TexKind;
use crate::assets::shrink::TextureSize;
use crate::audio::{Bank, BankLoader};
use crate::bake::BakeQuality;
use crate::files::Files;
use crate::film::Stock;
use crate::game::Game;
use crate::hud_state::map_stop;
use crate::links::LINKS;
use crate::look;
use crate::quality::{Quality, QualityPreset, TemporalChoice};
use crate::world::{Builder, LoadOptions, Part, World};
use crate::zone::BuildResult;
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

/// Most scenes the browser builds before it has a GPU to upload them to: a few may start while it
/// takes its time to hand one out, but memory does not hold the textures of all.
const MAX_WAITING: usize = 3;

/// Files of one scene that a later one decodes again: as another kind of map, with another
/// relief, or because the first scene only made something else of them. The decoded textures that
/// a scene shows outlive it, its files do not, apart from these.
const KEPT: &[&str] = &[
    "cinema/curtain_height.jpg",
    "cinema/film_atlas.jpg",
    "cistern/brick_height.jpg",
    "cistern/floor_height.jpg",
    "cistern/hull_albedo.jpg",
    "cistern/hull_height.jpg",
    "deep-end/deck_normal.jpg",
    "deep-end/pool_normal.jpg",
    "depot/brick_height.jpg",
    "greenhouse/sky.jpg",
    "hall/ceiling_albedo.jpg",
    "hall/ceiling_height.jpg",
    "hotel/marble_height.jpg",
    "house/sack_height.jpg",
    "observatory/ashlar_normal.jpg",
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
    /// The scene just built goes to the GPU, a few textures per frame, and lets go of their
    /// pixels, before the next one is built. Not without a GPU.
    Uploading {
        builder: Box<Builder>,
        upload: Upload,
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
    /// The device that has the only copy of textures, once there is one ([`Device::now`]).
    kept_on: Option<u32>,
    /// Whether the screen is drawn on a GPU yet. The browser takes its time to hand one out, and
    /// a run without a window may do without.
    has_gpu: bool,
    /// The scenes built and not uploaded yet: those from before there was a GPU, and the last.
    waiting: Vec<Part>,
    /// Whether this is the browser, whose memory does not hold the park without a GPU to put the
    /// textures on.
    in_page: bool,
}

impl Loading {
    /// Loads everything from `source`, with the light shipped beside the files.
    pub fn new(source: Box<dyn Source>, start: Start) -> Self {
        let files = Files::memory(Default::default());
        let options = LoadOptions {
            quality: BakeQuality::Shipped,
            files: files.clone(),
            max_texels: start.textures.max_texels(TexKind::Color),
            data_max_texels: start.textures.max_texels(TexKind::Data),
            plain_halved: start.textures == TextureSize::Phone,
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
            kept_on: None,
            has_gpu: false,
            waiting: Vec::new(),
            in_page: cfg!(target_arch = "wasm32"),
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

    /// The frame's work on the GPU, `device`, behind the loading screen: a few textures of the
    /// scene just built while [`Stage::Uploading`], and the next of every zone, link and PostFX
    /// pipeline while [`Stage::Warm`].
    fn draw_ahead(&mut self, frame: &mut RelicFrame<'_>, device: u32) {
        self.has_gpu = true;
        match &mut self.stage {
            Stage::Uploading { builder, upload } => {
                self.kept_on.get_or_insert(device);
                let (gpu, queue) = (frame.device(), frame.queue());
                let viewport = frame.pool_mut().viewport_mut(gpu, shell::VIEWPORT_SLOT);
                upload.step(builder, viewport, (gpu, queue));
                if upload.is_done() {
                    let renderer = viewport.renderer_mut();
                    crate::links::release_textures(&mut |texture| renderer.keep_texture(texture));
                }
            }
            Stage::Warm { world, queue, .. } if !queue.is_complete() => {
                queue.step(world, frame, LOADING_WARM_BUDGET);
            }
            _ => {}
        }
    }

    /// Whether building goes on only once there is a GPU to take the scenes that wait for one.
    fn needs_gpu_now(&self, builder: &Builder) -> bool {
        self.in_page
            && !self.has_gpu
            && (self.waiting.len() >= MAX_WAITING
                || (!self.waiting.is_empty() && builder.remaining().next().is_none()))
    }

    /// What follows once `builder` has built a scene or got one onto the GPU: the upload of those
    /// that wait for it, then the next scene.
    fn after_scene(&mut self, builder: Box<Builder>) -> Stage {
        if self.has_gpu && !self.waiting.is_empty() {
            let upload = Upload::after(self.waiting.drain(..));
            return Stage::Uploading { builder, upload };
        }
        Stage::Scenes {
            builder,
            announced: None,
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
                    self.waiting.push(part);
                    self.after_scene(builder)
                }
                Err(e) => Stage::Failed(format!("{}: {e}", scene_title(part))),
            },
            Stage::Uploading { builder, upload } if upload.is_done() => self.after_scene(builder),
            Stage::Scenes {
                builder,
                announced: None,
            } if self.has_gpu && !self.waiting.is_empty() => self.after_scene(builder),
            Stage::Scenes {
                builder,
                announced: None,
            } if self.needs_gpu_now(&builder) => {
                self.status = "Waiting for the graphics card".to_owned();
                Stage::Scenes {
                    builder,
                    announced: None,
                }
            }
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
                            let phone = self.start.textures == TextureSize::Phone;
                            let queue = WarmQueue::for_world(&world, !phone);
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
        /// The device that has the only copy of the textures, if one has.
        kept_on: Option<u32>,
    },
    /// The browser took the GPU device away, and with it the only copy of the textures. A screen
    /// says so; only loading the page again brings them back.
    Lost {
        /// Whether the screen is up yet.
        shown: bool,
    },
}

impl Park {
    /// The game to draw on `device`, if there is one. This is asked before anything is drawn, so
    /// that no frame shows the park without its textures.
    fn shell_on(&mut self, device: u32) -> Option<&mut Shell> {
        self.check_device(device);
        self.shell_mut()
    }

    /// Gives the game up if the textures were kept on a device other than `device`.
    fn check_device(&mut self, device: u32) {
        let kept_on = match self {
            Self::Loading(loading) => loading.kept_on,
            Self::Playing { kept_on, .. } => *kept_on,
            Self::Lost { .. } => None,
        };
        if kept_on.is_some_and(|kept_on| kept_on != device) {
            *self = Self::Lost { shown: false };
        }
    }
}

impl Host for Park {
    fn shell_mut(&mut self) -> Option<&mut Shell> {
        match self {
            Self::Playing { shell, .. } => Some(shell),
            Self::Loading(_) | Self::Lost { .. } => None,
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
    /// How large the textures are decoded.
    pub textures: TextureSize,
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
    let kept_on = loading.kept_on;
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
        kept_on,
    };
}

fn view(park: &Park, cx: &mut Cx<Park>) -> El {
    let window = cx.window_size();
    match park {
        Park::Loading(loading) => view::screen(loading, window),
        Park::Lost { .. } => view::lost(window),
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
            ..
        } => {
            let rebuild = shell::poll(shell, now, tx);
            let was = *fade;
            let (opacity, next) = was.at(now);
            curtain.set(opacity);
            *fade = next;
            rebuild || (next == Fade::Over && was != Fade::Over)
        }
        Park::Lost { shown } => !std::mem::replace(shown, true),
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
pub fn app(source: Box<dyn Source>, start: Start) -> BuildResult<App<Park>> {
    let mut spec = AppSpec::without_init("slidepark", WINDOW_SIZE, view);
    spec.min_size = Some((640.0, 360.0));
    spec.fonts = &FONTS;
    spec.families = ("Inter Variable", "IBM Plex Mono");
    spec.poll = Some(poll);
    let device = Device::default();
    let (watched, drawn_on) = (device.clone(), device.clone());
    let relic = Stock::load()?.compositor(
        RelicConfig::web()
            .features(relic::render::GPU_TIMING_FEATURES)
            .with_hdr_compact(true)
            .with_shader_f16(true)
            .with_subgroups(true)
            .post_processing(Some(look::base()))
            .on_release_gpu(move || watched.changed())
            .on_prewarm(move |park: &mut Park, frame| {
                park.check_device(device.now());
                match park {
                    Park::Loading(loading) => loading.draw_ahead(frame, device.now()),
                    Park::Playing { shell, .. } => window::prewarm_scene(shell, frame),
                    Park::Lost { .. } => {}
                }
            })
            .on_frame(move |park: &mut Park, frame| {
                if let Some(shell) = park.shell_on(drawn_on.now()) {
                    window::draw_scene(shell, frame);
                }
            }),
    );
    Ok(App::new(spec)
        .with_state(Park::Loading(Box::new(Loading::new(source, start))))
        .on_key_capture(on_key_down)
        .on_key_up_capture(on_key_up)
        .on_modifiers(on_modifiers)
        .on_focus(on_focus)
        .compositor(ParkCompositor::new(relic, |park: &Park| match park {
            Park::Loading(_) => true,
            Park::Playing { shell, fade, .. } => !shell.overlays.paused || *fade != Fade::Over,
            Park::Lost { shown } => !shown,
        })))
}

#[cfg(test)]
mod tests;
