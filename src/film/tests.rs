use std::path::{Path, PathBuf};

use relic::prelude::*;
use relic::wgpu;
use relic_rune::RelicConfig;

use super::*;
use crate::quality::{QualityPreset, Rendering, TemporalAa};
use crate::render::{FrameView, Headless};
use crate::zone::blank_scene;

const RED: [f32; 3] = [0.6, 0.05, 0.02];

/// The film as a room of the game has it, with two leaks and something that stays grey.
fn film() -> Film {
    Film::new()
        .with_grey(0.9)
        .with_tint([1.03, 1.0, 0.95])
        .with_grain(0.035)
        .with_contrast(1.35)
        .with_patches(&[
            FilmPatch::new(Vec3::new(1.5, 0.7, -3.25), 1.2).with_softness(0.45),
            FilmPatch::new(Vec3::new(-7.1, 1.3, 0.4), 0.8).with_strength(0.35),
            FilmPatch::drain(Vec3::new(1.2, 0.7, -3.0), 0.2).with_softness(0.05),
        ])
}

#[test]
fn a_patch_keeps_colour_inside_and_fades_smoothly_to_its_radius() {
    let patch = FilmPatch::new(Vec3::new(1.0, 2.0, 3.0), 2.0);
    let at = |d: f32| patch.weight_at(patch.center + Vec3::X * d);
    assert_eq!((at(0.0), at(1.0), at(2.0), at(9.0)), (1.0, 1.0, 0.0, 0.0));
    assert!((at(1.5) - 0.5).abs() < 1e-6);
    let hard = FilmPatch::new(Vec3::ZERO, 1.0).with_softness(0.0);
    assert_eq!(hard.weight_at(Vec3::X * 0.99), 1.0);
    assert_eq!(hard.weight_at(Vec3::X * 1.01), 0.0);
}

#[test]
fn the_strongest_patch_counts_less_what_is_drained() {
    let film = Film::new().with_patches(&[
        FilmPatch::new(Vec3::ZERO, 4.0).with_strength(0.4),
        FilmPatch::new(Vec3::ZERO, 4.0).with_strength(0.7),
        FilmPatch::drain(Vec3::X, 0.5).with_softness(0.2),
    ]);
    assert!((film.colour_at(Vec3::ZERO) - 0.7).abs() < 1e-6);
    assert_eq!(film.colour_at(Vec3::X), 0.0);
    assert_eq!(film.colour_at(Vec3::X * 9.0), 0.0);
    let half = film.with_grey(0.5);
    assert!((half.colour_at(Vec3::X * 9.0) - 0.5).abs() < 1e-6);
    assert!((half.colour_at(Vec3::ZERO) - 0.85).abs() < 1e-6);
}

#[test]
fn grey_is_neutral_and_its_contrast_turns_about_middle_grey() {
    let [r, g, b] = Film::new().grade(RED, Vec3::ZERO);
    assert!((r - g).abs() < 1e-6 && (g - b).abs() < 1e-6);
    assert!((r - Vec3::from_array(RED).dot(LUMA)).abs() < 1e-6);
    let hard = Film::new().with_contrast(1.6);
    assert!((hard.grade([PIVOT; 3], Vec3::ZERO)[0] - PIVOT).abs() < 1e-6);
    assert!(hard.grade([0.05; 3], Vec3::ZERO)[0] < 0.05);
    assert!(hard.grade([0.6; 3], Vec3::ZERO)[0] > 0.6);
    let leak = Film::new().with_patches(&[FilmPatch::new(Vec3::ZERO, 1.0)]);
    assert_eq!(leak.grade(RED, Vec3::ZERO), RED);
}

#[test]
fn a_scene_gives_its_film_back() {
    let mut scene = blank_scene(0x336699);
    assert!(!scene.in_film() && scene.film().is_none());
    // A scene in its own colours stays so.
    scene.set_film_patches(&[FilmPatch::new(Vec3::ZERO, 1.0)]);
    assert!(!scene.in_film());

    for given in [
        film(),
        Film::new(),
        Film::new().with_grey(0.0),
        film()
            .with_patches(&[FilmPatch::new(Vec3::ONE, 2.0).with_softness(0.0); Film::MAX_PATCHES]),
    ] {
        scene.set_film(Some(given));
        assert!(scene.in_film());
        assert_eq!(scene.film(), Some(given));
        assert_eq!(scene.clear_color, Some(given.grade_sky(scene.background)));
        // And again, with what came back.
        let values = scene.color_hook;
        scene.set_film(scene.film());
        assert_eq!(scene.color_hook, values);
    }

    scene.set_film(Some(film()));
    let one = FilmPatch::new(Vec3::Y, 1.05).with_strength(0.5);
    scene.set_film_patches(&[one]);
    assert_eq!(scene.film(), Some(film().with_patches(&[one])));
    scene.set_film_patches(&[one.with_strength(0.0)]);
    assert_eq!(scene.film(), Some(film().with_patches(&[])));

    scene.set_film(None);
    assert!(!scene.in_film() && scene.clear_color.is_none());
}

#[test]
fn odd_numbers_come_back_as_the_shader_reads_them() {
    let odd = Film::new()
        .with_grey(7.0)
        .with_grain(f32::NAN)
        .with_contrast(f32::INFINITY)
        .with_tint([f32::NAN, -1.0, 2.0])
        .with_patches(&[
            FilmPatch::new(Vec3::NAN, 1.0),
            FilmPatch::new(Vec3::ZERO, -1.0),
            FilmPatch::new(Vec3::X, 1.0).with_strength(-3.0),
        ]);
    let seen = Film::from_values(&odd.values()).expect("a film");
    assert_eq!((seen.grey, seen.grain, seen.contrast), (1.0, 0.0, 1.0));
    assert_eq!(seen.tint, [1.0, 0.0, 2.0]);
    assert_eq!(seen.patches[0], FilmPatch::drain(Vec3::X, 1.0));
    assert!(seen.patches[1..].iter().all(|p| *p == FilmPatch::NONE));
    let finite = |v: &[f32; 4]| v.iter().all(|x| x.is_finite());
    assert!(odd.values().as_slice().iter().all(finite));
}

/// Files of Rust below `dir`.
fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("a folder of the repository") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// A renderer without the film shows 1936 in colour and nothing else is wrong with it, so none may
/// be made past [`Stock`].
#[test]
fn whatever_draws_the_park_has_the_film() {
    const MAKERS: [&str; 5] = [
        "Renderer::new",
        "EmbeddedViewport::new",
        "EmbeddedViewport::with_",
        "ViewportPool::",
        "RelicCompositor::",
    ];
    /// These may: the stock itself, this list, and the headset's dial, which is not the park.
    const MAY: [&str; 3] = [
        "src/film/stock.rs",
        "src/film/tests.rs",
        "quest/src/loading.rs",
    ];
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "quest/src", "quest/examples"] {
        sources(&root.join(dir), &mut files);
    }
    assert!(files.len() > 200, "the sources are looked for elsewhere");
    let made = |line: &str| {
        MAKERS.iter().any(|maker| {
            line.match_indices(maker).any(|(at, _)| {
                // `FrameRenderer::new` is another matter, and so is a link in a comment.
                let before = line[..at].chars().next_back();
                !before.is_some_and(|c| c.is_alphanumeric() || c == '`')
            })
        })
    };
    let mut past = Vec::new();
    for file in &files {
        let name = file.strip_prefix(root).expect("below the root");
        let name = name.to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(file).expect("a source file");
        let lines = text.lines().enumerate();
        past.extend(
            lines
                .filter(|(_, line)| !MAY.contains(&name.as_str()) && made(line))
                .map(|(at, line)| format!("{name}:{}: {}", at + 1, line.trim())),
        );
    }
    assert!(
        past.is_empty(),
        "make these with slidepark::film::Stock, or 1936 is in colour there: {past:#?}"
    );
}

const W: u32 = 96;
const H: u32 = 64;

/// A wall two metres off that fills the left half of the picture, before a blue background.
fn wall(paint: [f32; 3]) -> (Scene, Camera) {
    let mut scene = blank_scene(0x2040a0);
    let paint = StandardMaterial {
        emissive: -1.0,
        ..StandardMaterial::new(paint, 0.0, 1.0)
    };
    let shape = Geometry::custom(BoxGeometry::new(8.0, 8.0, 0.1).to_mesh_data());
    scene.add(Mesh::new(shape, paint).with_position(Vec3::new(-4.0, 0.0, -2.0)));
    let camera = *PerspectiveCamera::new(1.05, W as f32 / H as f32, 0.05, 50.0)
        .look_at(Vec3::ZERO, Vec3::NEG_Z);
    (scene, camera)
}

/// The colours in the middle of the wall and of the background.
fn sides(rgba: &[u8]) -> [[u8; 3]; 2] {
    [W / 4, 3 * W / 4].map(|x| {
        let at = ((H / 2 * W + x) * 4) as usize;
        [rgba[at], rgba[at + 1], rgba[at + 2]]
    })
}

fn is_grey([r, g, b]: [u8; 3]) -> bool {
    r.max(g).max(b) - r.min(g).min(b) <= 2 && r > 0
}

/// In colour without a film, grey in one, and in colour again where a patch lies on the wall.
fn check(what: &str, mut draw: impl FnMut(&Scene, &Camera) -> Vec<u8>) {
    let (mut scene, camera) = wall(RED);
    let [red, blue] = sides(&draw(&scene, &camera));
    assert!(
        red[0] > red[1] + 60 && blue[2] > blue[0] + 60,
        "{what}: {red:?} {blue:?}"
    );
    scene.set_film(Some(Film::new()));
    let [wall, back] = sides(&draw(&scene, &camera));
    assert!(is_grey(wall) && is_grey(back), "{what}: {wall:?} {back:?}");
    scene.set_film_patches(&[FilmPatch::new(Vec3::new(-1.0, 0.0, -2.0), 1.5)]);
    let [wall, back] = sides(&draw(&scene, &camera));
    assert!(
        wall[0] > wall[1] + 60 && is_grey(back),
        "{what}: {wall:?} {back:?}"
    );
}

/// Every kind of thing that a [`Stock`] makes shows the film. Needs a GPU; skipped without one.
#[test]
fn what_a_stock_makes_shows_the_film() {
    let Ok(gpu) = GpuContext::headless() else {
        eprintln!("no GPU: the film is not checked");
        return;
    };
    let stock = Stock::load().expect("the engine takes the shader");
    let formats = TargetFormats::default();
    let (device, queue) = (&gpu.device, &gpu.queue);

    // As the headset draws: exposed and graded in the shaders of the surfaces.
    for direct in [false, true] {
        let target = OffscreenTarget::new(device, W, H, formats);
        let mut renderer = stock.renderer(device, formats);
        if direct {
            renderer.set_direct_exposure(1.0);
        }
        check("a renderer", |scene, camera| {
            renderer.render(device, queue, scene, camera, &target);
            target.read_rgba(device, queue).expect("a picture")
        });
    }

    let draw = |viewport: &mut EmbeddedViewport, scene: &Scene, camera: &Camera| {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        viewport.encode_frame(
            device,
            queue,
            &mut encoder,
            scene,
            camera,
            W,
            H,
            DEFAULT_COLOR_FORMAT,
        );
        queue.submit([encoder.finish()]);
        let target = viewport.target().expect("a frame was drawn");
        target.read_rgba(device, queue).expect("a picture")
    };
    let mut viewport = stock.viewport(device, formats, None);
    check("a viewport", |scene, camera| {
        draw(&mut viewport, scene, camera)
    });

    // The window's: its viewports are made anew with other samples and on another device.
    let mut relic = stock.compositor::<()>(RelicConfig::new().post_processing(None));
    check("the bridge", |scene, camera| {
        draw(relic.pool_mut().viewport_mut(device, 0), scene, camera)
    });
    assert!(relic.pool_mut().set_samples(1));
    check("the bridge with one sample", |scene, camera| {
        draw(relic.pool_mut().viewport_mut(device, 0), scene, camera)
    });
    relic.pool_mut().release_gpu();
    assert_eq!(relic.pool().slot_count(), 0);
    check("the bridge on another device", |scene, camera| {
        draw(relic.pool_mut().viewport_mut(device, 0), scene, camera)
    });
}

/// The captures too, through the whole look. Needs a GPU; skipped without one.
#[test]
fn captures_show_the_film() {
    let rendering = Rendering::of(QualityPreset::High, TemporalAa::Off);
    let Ok(mut headless) = Headless::new(W, H, rendering) else {
        eprintln!("no GPU: the film is not checked");
        return;
    };
    let mut post = crate::look::base();
    post.vignette.enabled = false;
    post.film_grain.enabled = false;
    check("a capture", |scene, camera| {
        let view = FrameView {
            scene,
            camera: *camera,
            post,
            slot: 0,
            next: None,
            cut: 0,
        };
        headless.capture(&view).expect("a picture")
    });
}

/// What the game works out for itself, the grey of the sky for one, is what the shaders draw.
/// Needs a GPU; skipped without one.
#[test]
fn the_shader_grades_as_the_game_does() {
    let Ok(gpu) = GpuContext::headless() else {
        eprintln!("no GPU: the film is not checked");
        return;
    };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let formats = TargetFormats::default();
    let target = OffscreenTarget::new(device, W, H, formats);
    let stock = Stock::load().expect("the engine takes the shader");
    let mut renderer = stock.renderer(device, formats);
    let at = Vec3::new(-0.6, 0.0, -1.95);
    let films = [
        Film::new(),
        film().with_grain(0.0),
        film().with_grain(0.0).with_grey(0.4),
        Film::new()
            .with_contrast(1.5)
            .with_patches(&[FilmPatch::new(at, 1.0).with_strength(0.6)]),
    ];
    let mut wall_of = |paint: [f32; 3], film: Option<Film>| {
        let (mut scene, camera) = wall(paint);
        scene.set_film(film);
        renderer.render(device, queue, &scene, &camera, &target);
        let rgba = target.read_rgba(device, queue).expect("a picture");
        let [sx, sy] = camera
            .project_to_screen(at, W as f32, H as f32)
            .expect("before the camera");
        let i = ((sy as u32 * W + sx as u32) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2]]
    };
    let [r, _, b] = wall_of(RED, None);
    assert!(r > b + 60, "the wall is not there: {r} {b}");
    for film in films {
        let (drawn, meant) = (wall_of(RED, Some(film)), wall_of(film.grade(RED, at), None));
        let same = (0..3).all(|c| drawn[c].abs_diff(meant[c]) <= 2);
        assert!(same, "{film:?}: {drawn:?} for {meant:?}");
    }
}
