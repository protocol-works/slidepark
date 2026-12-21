//! Headless close-up visual verification for the sculpted leather-gloved hands and vintage
//! brass & enamel flashlight (`qcheck.sh <wt> run --example glove_preview`).
//!
//! Renders three studio angles (dorsal back view, palm view, and 1st-person VR view with the
//! right glove holding the vintage brass torch) into `out/quest/glove_preview_*.png`.

use std::path::PathBuf;

use relic::prelude::*;
use slidepark::assets::Assets;
use slidepark::files::Files;
use slidepark::quality::{Quality, QualityPreset};
use slidepark::render::{FrameView, Headless};
use slidepark::zone::BuildResult;
use slidepark_quest::toolbelt::Toolbelt;
use slidepark_quest::visuals::gloved_hand::{GloveMaterials, GlovedHandNodes, grip_to_hand_rotation};
use slidepark_quest::visuals::torch::{TorchMaterials, TorchNodes};

fn main() -> BuildResult<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("no repo root")?
        .to_path_buf();
    let out_dir = root.join("out").join("quest");
    std::fs::create_dir_all(&out_dir)?;

    let mut headless = Headless::new(
        800,
        600,
        Quality::fixed(QualityPreset::High).rendering((800, 600), 2048),
    )?;

    let files = Files::disk(root.join("assets"));
    let mut assets = Assets::with_files(files);
    let mut scene = Scene::new().with_background(0x1e2024);
    scene.add_directional_light(
        DirectionalLight::new(Vec3::new(-0.5, -0.8, -0.4), 3.2).with_color_hex(0xfff2dc),
    );
    scene.add_directional_light(
        DirectionalLight::new(Vec3::new(0.7, 0.3, 0.6), 1.4).with_color_hex(0x8fb4d8),
    );
    scene.add_point_light(PointLight::new(Vec3::new(0.0, 0.4, 0.4), 0xffdcb0, 2.5, 4.0));

    let leather = assets
        .material(&mut scene, "vr", "leather_glove", 0.24)?
        .with_normal_scale(1.15);
    let guard = leather
        .with_color_hex(0x6b452e)
        .with_roughness(0.76)
        .with_normal_scale(1.0);
    let lining = StandardMaterial::from_hex(0x160e09)
        .with_roughness(0.92)
        .with_metallic(0.0);
    let snap_brass = StandardMaterial::from_hex(0x6e5628)
        .with_roughness(0.36)
        .with_metallic(0.88);
    let brass_trim = StandardMaterial::from_hex(0x9a7d44)
        .with_roughness(0.32)
        .with_metallic(0.90);
    let brass_knurl = assets
        .material(&mut scene, "vr", "torch_brass", 0.14)?
        .with_metallic(0.88)
        .with_normal_scale(1.1);
    let enamel = assets
        .material(&mut scene, "vr", "torch_enamel", 0.22)?
        .with_metallic(0.12);

    let glove_mats = GloveMaterials {
        leather,
        guard,
        lining,
        brass: snap_brass,
    };
    let torch_mats = TorchMaterials {
        brass_knurl,
        brass_trim,
        enamel,
    };

    let left = GlovedHandNodes::spawn(&mut scene, "preview-left", -1.0, glove_mats);
    let right = GlovedHandNodes::spawn(&mut scene, "preview-right", 1.0, glove_mats);
    let torch = TorchNodes::spawn(&mut scene, torch_mats);

    let aspect = headless.aspect();

    // 1. Dorsal (back of hand) close-up of the right glove.
    right.pose_explicit(&mut scene, Vec3::ZERO, Quat::IDENTITY, 0.22, 0.28, 0.22);
    capture(
        &mut headless,
        &scene,
        Camera::perspective(
            Vec3::new(0.02, 0.24, 0.04),
            Vec3::new(0.0, 0.0, -0.01),
            Vec3::NEG_Z,
            0.85,
            aspect,
            0.02,
            10.0,
        ),
        1,
        &out_dir.join("glove_preview_dorsal.png"),
    )?;

    // 2. Palm view close-up of the right glove.
    capture(
        &mut headless,
        &scene,
        Camera::perspective(
            Vec3::new(-0.02, -0.24, 0.03),
            Vec3::new(0.0, 0.0, -0.01),
            Vec3::NEG_Z,
            0.85,
            aspect,
            0.02,
            10.0,
        ),
        2,
        &out_dir.join("glove_preview_palm.png"),
    )?;

    // 3. 1st-person VR view: left hand relaxed at natural Touch grip orientation, right hand
    //    gripping the vintage brass flashlight with beam ON.
    let left_rot = grip_to_hand_rotation(-1.0);
    let right_rot = grip_to_hand_rotation(1.0);
    left.pose_explicit(
        &mut scene,
        Vec3::new(-0.14, -0.05, -0.26),
        left_rot,
        0.22,
        0.28,
        0.22,
    );
    right.pose_explicit(
        &mut scene,
        Vec3::new(0.14, -0.05, -0.26),
        right_rot,
        0.38,
        1.06,
        0.62,
    );
    let mut belt = Toolbelt::new(Vec3::ZERO, 0.0);
    belt.grab(relic_xr::XrHand::Right);
    belt.toggle();
    belt.step(
        0.016,
        Vec3::ZERO,
        0.0,
        None,
        Some(slidepark::interact::spec::Pose3::new(
            Vec3::new(0.14, -0.05, -0.26) - right_rot * Vec3::new(0.0, -0.006, 0.016),
            Quat::IDENTITY,
        )),
    );
    torch.update(&mut scene, &belt, true);
    capture(
        &mut headless,
        &scene,
        Camera::perspective(
            Vec3::new(0.0, 0.06, 0.08),
            Vec3::new(0.0, -0.06, -0.32),
            Vec3::Y,
            0.95,
            aspect,
            0.02,
            10.0,
        ),
        3,
        &out_dir.join("glove_preview_vr.png"),
    )?;

    println!("Wrote glove previews to {}", out_dir.display());
    Ok(())
}

fn capture(
    headless: &mut Headless,
    scene: &Scene,
    camera: Camera,
    cut: u32,
    path: &std::path::Path,
) -> BuildResult<()> {
    let view = FrameView {
        scene,
        camera,
        post: PostProcessConfig::default(),
        slot: 0,
        next: None,
        cut,
    };
    headless.capture_to(&view, path)
}
