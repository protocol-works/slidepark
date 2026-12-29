//! `slidepark`: a first-person walk through four abandoned hillside buildings joined by
//! waterslides, built on the Relic engine.
//!
//! ```text
//! cargo run --release                                   # play in a window
//! cargo run --release -- --playthrough out/play         # scripted playthrough, headless
//! cargo run --release -- --shots out/shots              # every scene's named shots, headless
//! cargo run --release -- --shots out/shots --zone cinema
//! cargo run --release -- --playthrough out/play --hud   # the same, with the Rune HUD composited
//! cargo run --release -- --hud-tour out/hud             # one image per HUD element
//! ```
//!
//! Run with `--help` for every flag.

use std::path::PathBuf;

use slidepark::app::playthrough::Route;
use slidepark::bake::BakeQuality;
use slidepark::quality::{QualityPreset, TemporalAa, TemporalChoice};
use slidepark::route::Later;
use slidepark::world::{LoadOptions, World};
use slidepark::zone::BuildResult;
use slidepark::{app, assets, game, links, quality, world, zones};

const HELP: &str = "\
slidepark [FLAGS]

With no mode flag, opens a window: the Relic scene with a HUD written in Rune over it.
Enter or a click starts the game.
  WASD move   Shift sprint   Space jump   F flashlight   M sound   H puzzle hints   N narrator
  V then and now, once the goggles are found
  Esc pause (releases the mouse)
  E / left mouse   pick up, fit, operate, ride (hold it to turn a valve)
  Q   put down     right mouse   throw     F1 render statistics     F5 restart
A game controller (Xbox layout) works too; A or Start leaves the title.
  left stick walk (click it, or hold LT, to run)   right stick look   Y jump   X flashlight
  RB then and now
  A   pick up, fit, operate, ride (hold it to turn a valve)   B put down   RT throw
  Start pause (D-pad picks Quit or Resume, A presses it, B resumes)   View render statistics
  D-pad up puzzle hints   D-pad down sound

Modes
  --playthrough DIR   play the scripted route headlessly, writing numbered PNGs to DIR
  --shots DIR         render every loaded scene's named shots to DIR
  --seams DIR         ride every link (or just --link NAME) from room to room and write the
                      frames around each change of scene to DIR, with how much they differ
  --then              with --shots: the zones as the goggles show them
  --hud               with --playthrough: composite the HUD into the screenshots
  --film              with --playthrough: also write the strips of key frames the scripts ask
                      for (Step::Film), to check how things move
  --pace              play the scripted route headlessly, drawing it as the window does, and
                      print how long the frames of each scene take
  --hud-tour DIR      write one image per HUD element and state to DIR (with --size and --dpr
                      a phone's screen: --size 2532x1170 --dpr 3)
  --by-word DIR       play from lines on standard input, each answered with a picture in DIR:
                      see src/app/by_word.rs for what can be said

Web & VR build
  --export-web DIR    bake every scene at final quality (or take it from the cache) and write
                      the bakes and the list of files the game reads to DIR (normally web/),
                      for scripts/web-build.sh
  --bake-vr DIR       pre-bake procedural VR lookup textures (caustic_lut.png,
                      deep_end_grime.png) into DIR (normally cache/vr-bake/) for Quest ASTC
  --icons DIR         render the web app's Home Screen and manifest icons to DIR (normally
                      web/icons/)
  --site DIR          play from a built web site's folder, through its loading screen, as the
                      browser does
  --loading-shots DIR with --site: write frames of the loading screen and the start to DIR,
                      headless

Scope
  --zone NAME         load only this zone (observatory, greenhouse, cinema, depot, hall,
                      whale, cistern, deep-end, house, pier, hotel, miniature, terminus,
                      deep-sky, cutting, yous, last-door); with --site, load all and
                      start on foot there
  --lap-two           start on the second lap, once the tram has been round
  --pick N            start on the second lap with the Landing Hall at its choice 1 to 4,
                      or with 5 at its end, in the greenhouse with the evening still to come
  --reels N           start in the picture house of the third lap with N of its reels, 0 to 3,
                      and go on from there; with --zone house, that one visit only
  --late N            start on the last lap with N constellations lit, 0 to 3: with 0 in the
                      picture house after the film, else at Terminus; and go on from there, or
                      with --zone, that one visit only
  --link NAME         load only this link (see src/links/mod.rs for the names)

Lighting
  --bake draft|final|off   bake quality (default draft); results are cached under cache/
  --no-bake                same as --bake off: baked-only lights become runtime lights

Other
  --size WxH          image size in pixels, and the most pixels the window renders the
                      scene at, whatever the display's density (default 1600x900)
  --dpr N             with --hud-tour: device pixels per point, so --size is the screen's
                      pixels and the HUD is laid out on its points (default 1)
  --auto-quit SECS    close the window after this many seconds and print the frame rate
  --no-vsync          do not wait for the display between frames (for measuring)
  --skip-title        start in play, without the title
  --mute              start with the sound off (M toggles it in the window)
  --mobile            load textures as a phone or tablet does in the browser (each halved
                      until it has at most 512 x 512 texels), to see and measure what it sees;
                      with --site, also render at the phone's pixel budget
  --quality low|balanced|high|auto
                      render quality (default auto in the window: picked from the GPU, and
                      lowered while frames stay slow; high for captures)
  --taa off|native|upscaled
                      temporal anti-aliasing (default: upscaled, TAA rebuilding the full
                      resolution from a lower render scale, or native TAA on a display over
                      1.5 times the pixel budget); off smooths edges with SMAA
";

enum RunMode {
    Window,
    Pace,
    Playthrough(PathBuf),
    Shots(PathBuf),
    Seams(PathBuf),
    HudTour(PathBuf),
    ByWord(PathBuf),
    ExportWeb(PathBuf),
    BakeVr(PathBuf),
    Icons(PathBuf),
    Site(PathBuf),
}

struct Args {
    mode: RunMode,
    zone: Option<usize>,
    link: Option<usize>,
    quality: BakeQuality,
    size: (u32, u32),
    auto_quit: Option<f32>,
    hud: bool,
    film: bool,
    later: Option<Later>,
    then: bool,
    vsync: bool,
    skip_title: bool,
    mute: bool,
    render: Option<QualityPreset>,
    taa: TemporalChoice,
    loading_shots: Option<PathBuf>,
    mobile: bool,
    dpr: f32,
}

fn parse_args() -> BuildResult<Option<Args>> {
    let mut args = Args {
        mode: RunMode::Window,
        zone: None,
        link: None,
        quality: BakeQuality::Draft,
        size: (1600, 900),
        auto_quit: None,
        hud: false,
        film: false,
        later: None,
        then: false,
        vsync: true,
        skip_title: false,
        mute: false,
        render: None,
        taa: TemporalChoice::Automatic,
        loading_shots: None,
        mobile: false,
        dpr: 1.0,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--playthrough" => args.mode = RunMode::Playthrough(PathBuf::from(value()?)),
            "--shots" => args.mode = RunMode::Shots(PathBuf::from(value()?)),
            "--seams" => args.mode = RunMode::Seams(PathBuf::from(value()?)),
            "--by-word" => args.mode = RunMode::ByWord(PathBuf::from(value()?)),
            "--hud-tour" => args.mode = RunMode::HudTour(PathBuf::from(value()?)),
            "--pace" => args.mode = RunMode::Pace,
            "--hud" => args.hud = true,
            "--film" => args.film = true,
            "--then" => args.then = true,
            "--lap-two" => args.later = args.later.or(Some(Later::LapTwo(0))),
            "--pick" => {
                let pick = value()?.parse::<u8>()?;
                if !(1..=5).contains(&pick) {
                    return Err("--pick expects 1 to 5".into());
                }
                args.later = Some(Later::LapTwo(pick - 1));
            }
            "--reels" => {
                let reels = value()?.parse::<u8>()?;
                if reels > 3 {
                    return Err("--reels expects 0 to 3".into());
                }
                args.later = Some(Later::Summer(reels));
            }
            "--late" => {
                let lit = value()?.parse::<u8>()?;
                if lit > 3 {
                    return Err("--late expects 0 to 3".into());
                }
                args.later = Some(Later::Late(lit));
            }
            "--export-web" => args.mode = RunMode::ExportWeb(PathBuf::from(value()?)),
            "--bake-vr" => args.mode = RunMode::BakeVr(PathBuf::from(value()?)),
            "--icons" => args.mode = RunMode::Icons(PathBuf::from(value()?)),
            "--site" => args.mode = RunMode::Site(PathBuf::from(value()?)),
            "--loading-shots" => args.loading_shots = Some(PathBuf::from(value()?)),
            "--no-vsync" => args.vsync = false,
            "--skip-title" => args.skip_title = true,
            "--zone" => {
                let name = value()?;
                args.zone = Some(world::zone_index(&name).ok_or_else(|| {
                    let known: Vec<_> = zones::ZONES.iter().map(|z| z.name).collect();
                    format!("unknown zone '{name}'; known zones: {}", known.join(", "))
                })?);
            }
            "--link" => {
                let name = value()?;
                args.link = Some(world::link_index(&name).ok_or_else(|| {
                    let known: Vec<_> = links::LINKS.iter().map(|l| l.name).collect();
                    format!("unknown link '{name}'; known links: {}", known.join(", "))
                })?);
            }
            "--bake" => {
                let text = value()?;
                args.quality = BakeQuality::parse(&text)
                    .ok_or_else(|| format!("--bake expects draft, final or off, not '{text}'"))?;
            }
            "--no-bake" => args.quality = BakeQuality::Off,
            "--size" => {
                let text = value()?;
                let (w, h) = text.split_once('x').ok_or("--size expects WxH")?;
                args.size = (w.parse::<u32>()?.max(1), h.parse::<u32>()?.max(1));
            }
            "--auto-quit" => args.auto_quit = Some(value()?.parse::<f32>()?),
            "--mute" => args.mute = true,
            "--mobile" => args.mobile = true,
            "--dpr" => args.dpr = value()?.parse::<f32>()?.clamp(0.5, 4.0),
            "--quality" => {
                let text = value()?;
                args.render = match text.as_str() {
                    "auto" => None,
                    _ => Some(QualityPreset::parse(&text).ok_or_else(|| {
                        format!("--quality expects low, balanced, high or auto, not '{text}'")
                    })?),
                };
            }
            "--taa" => {
                let text = value()?;
                args.taa = TemporalChoice::Picked(TemporalAa::parse(&text).ok_or_else(|| {
                    format!("--taa expects off, native or upscaled, not '{text}'")
                })?);
            }
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            other => return Err(format!("unknown argument {other}; try --help").into()),
        }
    }
    if args.zone.is_some() && args.link.is_some() {
        return Err("use --zone or --link, not both".into());
    }
    Ok(Some(args))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    slidepark::web::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> BuildResult<()> {
    let Some(args) = parse_args()? else {
        return Ok(());
    };
    let max_texels = args.mobile.then_some(assets::shrink::MOBILE_TEXELS);
    // Captures draw the full look unless asked for a preset.
    let capture_quality =
        quality::Quality::fixed(args.render.unwrap_or(QualityPreset::High)).with_temporal(args.taa);
    // A capture is its own budget: never denser than it.
    let capture = capture_quality.rendering(args.size, args.size.0 * args.size.1);
    let window_quality = quality::Quality::chosen(args.render).with_temporal(args.taa);
    match &args.mode {
        RunMode::ExportWeb(dir) => return app::export::export_web(dir),
        RunMode::BakeVr(dir) => return slidepark::vr::bake::export_vr_bakes(dir),
        RunMode::Icons(dir) => return app::icons::write(dir),
        RunMode::Site(site) => {
            let start = app::boot::Start {
                pixel_budget: if args.mobile {
                    quality::web_pixel_budget(true)
                } else {
                    args.size
                },
                mute: args.mute,
                quality: args.render,
                taa: args.taa,
                textures: assets::shrink::TextureSize::of(
                    args.mobile,
                    quality::starting_preset(args.render, &quality::host_hints()),
                ),
                home_hint: false,
                zone: args.zone.unwrap_or(0),
            };
            return match &args.loading_shots {
                Some(out) => app::export::loading_shots(site, out, start, args.size),
                None => app::export::play_site(site, start, args.vsync),
            };
        }
        _ => {}
    }
    let options = LoadOptions {
        quality: args.quality,
        only_zone: args.zone,
        only_link: args.link,
        max_texels,
        plain_halved: args.mobile,
        ..LoadOptions::default()
    };
    if let RunMode::Seams(out) = &args.mode {
        // A ride needs the rooms at both its ends.
        let (world, rides) = match args.link {
            Some(link) => (World::load_ride(&options, link)?, vec![link]),
            None => (World::load(&options)?, (0..links::LINKS.len()).collect()),
        };
        return app::seams::measure(world, &rides, Some(out), args.size, capture).map(|_| ());
    }
    let world = match (&args.mode, args.zone, args.link) {
        // Filmed with the rooms at both its ends, as it is in the game: they reach into its scene.
        (RunMode::Playthrough(_), None, Some(link)) => World::load_ride(&options, link)?,
        _ => World::load(&options)?,
    };
    let route = match (args.zone, args.link) {
        (Some(zone), _) => Route::Zone(zone),
        (_, Some(link)) => Route::Link(link),
        _ => Route::Full,
    };
    match args.mode {
        RunMode::Playthrough(out) if args.hud => app::hud_capture::playthrough(
            world,
            route,
            &out,
            args.size,
            capture_quality,
            (args.film, args.later),
        ),
        RunMode::Playthrough(out) => app::capture::playthrough(
            world,
            route,
            &out,
            args.size,
            capture,
            (args.film, args.later),
        ),
        RunMode::HudTour(out) => app::hud_capture::tour(world, &out, args.size, args.dpr),
        RunMode::Shots(out) => app::capture::shots(world, &out, args.size, capture, args.then),
        RunMode::Seams(_)
        | RunMode::ExportWeb(_)
        | RunMode::BakeVr(_)
        | RunMode::Icons(_)
        | RunMode::Site(_) => Ok(()),
        RunMode::Pace => app::pace::pace(world, route, args.size, capture, args.later),
        RunMode::Window | RunMode::ByWord(_) => {
            let game = match route {
                Route::Link(link) => game::Game::start_on_link(world, link),
                Route::Zone(zone) => game::Game::start_in_zone(world, zone),
                Route::Full => game::Game::start_in_zone(world, 0),
            }
            .ok_or("the starting scene is not loaded")?;
            let game = match args.later {
                Some(later) => game.at_later(later),
                None => game,
            };
            if let RunMode::ByWord(out) = &args.mode {
                return app::by_word::play(game, out, args.size, capture_quality);
            }
            let game = if args.skip_title {
                game
            } else {
                game.with_title()
            };
            let shell = app::shell::Shell::play(game, args.size, args.auto_quit)
                .with_quality(window_quality);
            app::window::run(shell, args.vsync, args.mute)
        }
    }
}
