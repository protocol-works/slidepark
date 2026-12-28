//! Tests of the loading state machine.

use std::path::Path;

use relic::core::{FootprintLedger, SceneFootprint};
use relic::prelude::{EmbeddedViewport, Scene, TargetFormats};

use super::*;
use crate::files::Bytes;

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

/// The scene of `part` of the park as far as it is built.
fn built(loading: &mut Loading, part: Part) -> &mut Scene {
    let scene = match &mut loading.stage {
        Stage::Scenes { builder, .. } | Stage::Uploading { builder, .. } => builder.scene_mut(part),
        _ => None,
    };
    scene.expect("it has just been built")
}

const MIB: usize = 1 << 20;

/// Loads the whole site as the browser does, on a phone's textures: each zone's files are dropped
/// once its scene is built, and each scene's pixels once they are on a GPU, which no native run
/// without a window does. Every later scene must do without them. As in the browser, the GPU is
/// not there yet when the first scenes are built.
///
/// It also holds the park to a budget, because a page has 4 GiB for everything and nothing else
/// notices when a scene grows. Over it? Look first for what is held twice, or held for nothing:
/// most of a texture's scene is its pictures, most of a ride's its meshes.
#[test]
fn the_site_loads_scene_by_scene_within_its_memory() {
    /// Meshes, instances and probes: of the greediest scene, and of the park.
    const SCENE_GEOMETRY: usize = 48 * MIB;
    const PARK_GEOMETRY: usize = 640 * MIB;
    /// Textures at a phone's size: of the greediest scene, and of the park. On a computer they
    /// are up to sixteen times that, and only one scene's at a time.
    const SCENE_TEXTURES: usize = 64 * MIB;
    const PARK_TEXTURES: usize = 640 * MIB;

    let start = Start {
        pixel_budget: (1600, 900),
        mute: true,
        quality: None,
        taa: TemporalChoice::Automatic,
        textures: TextureSize::Phone,
        home_hint: false,
        zone: 0,
    };
    let gpu = relic::prelude::GpuContext::headless().ok();
    let mut viewport = (gpu.as_ref()).map(|gpu| {
        let stock = crate::film::Stock::load().expect("the film");
        stock.viewport(&gpu.device, TargetFormats::default(), None)
    });
    let mut loading = Loading::new(Box::new(Arrived), start);
    loading.in_page = gpu.is_some();
    let upload = |loading: &mut Loading, viewport: &mut Option<EmbeddedViewport>| {
        if let (Some(gpu), Some(viewport), Stage::Uploading { builder, upload }) =
            (&gpu, viewport, &mut loading.stage)
        {
            while !upload.is_done() {
                upload.step(builder, viewport, (&gpu.device, &gpu.queue));
            }
            loading.step();
        }
    };
    let mut seen = std::collections::HashSet::new();
    let mut park_textures = 0;
    for part in Part::all() {
        let before = loading.scenes.0;
        while matches!(loading.stage, Stage::Scenes { .. }) && loading.scenes.0 == before {
            loading.step();
        }
        assert_eq!(
            loading.failure(),
            None,
            "a file that a later scene decodes again belongs in KEPT"
        );
        let mut textures = 0;
        for texture in built(&mut loading, part).textures() {
            if seen.insert(texture.content_id()) {
                assert!(
                    texture.has_pixels(),
                    "{} makes a texture of one that has let go of its pixels: ask for \
                     Assets::pixels",
                    part.name()
                );
                textures += texture.rgba().len();
            }
        }
        park_textures += textures;
        println!(
            "{:<32} {:>4} MiB of new textures",
            part.name(),
            textures / MIB
        );
        assert!(textures <= SCENE_TEXTURES, "{}", part.name());
        upload(&mut loading, &mut viewport);
        if gpu.is_some() && !loading.has_gpu && loading.scenes.0 == MAX_WAITING {
            for _ in 0..50 {
                loading.step();
            }
            assert_eq!(loading.scenes.0, MAX_WAITING, "it waits for the GPU");
            loading.has_gpu = true;
            loading.step();
            upload(&mut loading, &mut viewport);
        }
    }
    while matches!(loading.stage, Stage::Scenes { .. }) {
        loading.step();
    }
    assert_eq!(loading.scenes.0, loading.scenes.1);
    println!("the park: {} MiB of textures", park_textures / MIB);
    assert!(park_textures <= PARK_TEXTURES);

    let Stage::Sound { world, .. } = &loading.stage else {
        panic!("every scene is built");
    };
    let mut ledger = FootprintLedger::default();
    let (mut park, mut left) = (SceneFootprint::default(), 0);
    for part in Part::all() {
        let scene = match part {
            Part::Zone(index) => &world.zone(index).expect("loaded").zone.scene,
            Part::Link(index) => &world.link(index).expect("loaded").link.scene,
        };
        let own = ledger.add(scene);
        println!(
            "{:<32} {:>4} MiB {own:?}",
            part.name(),
            own.geometry() / MIB
        );
        assert_eq!(own.mesh_bvhs, 0, "{} keeps a search tree", part.name());
        assert!(own.geometry() <= SCENE_GEOMETRY, "{}", part.name());
        left += own.textures;
        park += own;
    }
    println!("the park: {} MiB {park:?}", park.geometry() / MIB);
    assert!(park.geometry() <= PARK_GEOMETRY);
    // What no material shows until something happens stays, to be uploaded then.
    assert!(gpu.is_none() || left <= park_textures / 8, "{left} left");

    // With all of it on the GPU, nothing the scenes show is missing there.
    if let (Some(gpu), Some(viewport)) = (&gpu, &mut viewport) {
        for part in Part::all() {
            let scene = match part {
                Part::Zone(index) => &world.zone(index).expect("loaded").zone.scene,
                Part::Link(index) => &world.link(index).expect("loaded").link.scene,
            };
            viewport.warm_scene(&gpu.device, &gpu.queue, scene, WarmBudget::unlimited());
            let missing = viewport.renderer().missing_textures();
            assert_eq!(missing, 0, "{}", part.name());
        }
    }
}

/// The hook that draws the game asks for it with the device it is about to draw on.
#[test]
fn a_game_whose_textures_went_with_their_device_is_not_drawn_once_more() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        only_zone: Some(0),
        max_texels: Some(64),
        ..LoadOptions::default()
    });
    let game = Game::start_in_zone(world.expect("the observatory builds"), 0);
    let mut park = Park::Playing {
        shell: Box::new(Shell::play(game.expect("it is loaded"), (1280, 720), None)),
        curtain: Live::new(0.0),
        fade: Fade::Over,
        loaded: (0, 0),
        kept_on: Some(3),
    };
    assert!(park.shell_on(3).is_some(), "the device that has them");
    assert!(park.shell_on(4).is_none(), "another one");
    assert!(matches!(park, Park::Lost { shown: false }));
    assert!(park.shell_on(3).is_none(), "and that is that");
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
