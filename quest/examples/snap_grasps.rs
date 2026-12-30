//! Headless studio snapshot generator for visually auditing and calibrating every [`GraspPose`]
//! across all Slidepark zones, the chest-holstered brass flashlight, and the seaside TV goggles.
//!
//! Renders 2 crisp studio angles per item (`Palm / Radial 3/4` + `Dorsal / Front 3/4`) with the
//! sculpted right leather glove articulated at its exact `GraspPose` (`k = 1.0`), grouped into 7
//! contact-sheet PNGs under `out/vr-grasps/`.
//!
//! Usage:
//!   cargo run --manifest-path quest/Cargo.toml --example snap_grasps -- [OUT_DIR]

mod pinky_sheet;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use relic::prelude::*;
use relic_xr::{XrControllerState, XrHand, XrPose};
use slidepark::assets::Assets;
use slidepark::bake::BakeQuality;
use slidepark::files::Files;
use slidepark::interact::spec::{EffectKind, Pose3, Trigger};
use slidepark::quality::{QualityPreset, Rendering, TemporalAa};
use slidepark::render::{FrameView, Headless, write_png};
use slidepark::world::{LoadOptions, World};
use slidepark::zone::BuildResult;
use slidepark::zones::ZONES;
use slidepark_quest::hands::grasp::{flashlight_grasp_pose, grasp_pose_for, grasp_pose_of};
use slidepark_quest::hands::{GrabButton, HandState, HandVisualBlend};
use slidepark_quest::hud::UiFont;
use slidepark_quest::toolbelt::Toolbelt;
use slidepark_quest::visuals::gloved_hand::{
    GRIP_PALM_OFFSET, GloveMaterials, GlovedHandNodes, grip_to_hand_rotation,
};
use slidepark_quest::visuals::torch::{TorchMaterials, TorchNodes};

const TILE_W: u32 = 340;
const TILE_H: u32 = 290;
const PAIR_W: u32 = TILE_W * 2;

const SHEET_SPECS: [(&str, &[&str]); 7] = [
    (
        "01_park.png",
        &[
            "handwheel",
            "star atlas",
            "tin mug",
            "goggles",
            "flashlight",
            "flume section",
            "flowerpot",
            "film reel",
            "popcorn tub",
            "fuse",
            "oil can",
        ],
    ),
    (
        "02_shared.png",
        &[
            "beach ball",
            "rubber ring",
            "lifebuoy",
            "rubber duck",
            "bucket",
            "kickboard",
            "chair",
            "bottle",
        ],
    ),
    (
        "03_whale.png",
        &[
            "length of pipe",
            "paint tin",
            "hammer",
            "trowel",
            "plane",
            "brush",
            "level",
            "hard hat",
            "foam block",
            "offcut",
            "cone",
        ],
    ),
    (
        "04_cistern_hall.png",
        &[
            "foam mat",
            "mop bucket",
            "iron weight",
            "brick",
            "diving brick",
            "net floats",
            "decoy",
            "coil of rope",
            "lantern",
        ],
    ),
    (
        "05_deep_end.png",
        &[
            "pull buoy",
            "torpedo buoy",
            "flipper",
            "dive ring",
            "dive stick",
            "water polo ball",
            "playball",
            "wheel of the sluice",
        ],
    ),
    (
        "06_film.png",
        &[
            "programme",
            "small door",
            "bouquet",
            "plywood fish",
            "moon",
            "grand piano",
            "coconut",
            "fire bucket",
            "cartwheel",
            "reel",
            "can of colour",
            "empty can",
            "jug",
            "snow globe",
        ],
    ),
    (
        "07_late.png",
        &[
            "headphones",
            "sunglasses",
            "cap",
            "strip of photos",
            "ball",
            "tram board",
            "step",
            "plant",
            "star",
            "parasol",
            "key",
        ],
    ),
];

fn main() -> BuildResult<()> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root_dir = manifest_dir.join("..");
    let assets_dir = root_dir.join("assets");
    let out_dir = std::env::args()
        .nth(1)
        .map_or_else(|| root_dir.join("out/vr-grasps"), PathBuf::from);
    std::fs::create_dir_all(&out_dir)?;

    let mut headless = Headless::new(
        TILE_W,
        TILE_H,
        Rendering {
            settings: QualityPreset::High.settings(),
            temporal: TemporalAa::Off,
        },
    )?;
    let font = UiFont::try_embedded()?;
    let files = Files::disk(&assets_dir);

    let mut rendered: HashMap<String, Vec<u8>> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();

    for zone_idx in 0..ZONES.len() {
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-snap-grasps"),
            only_zone: Some(zone_idx),
            max_texels: Some(256 * 256),
            files: files.clone(),
            ..LoadOptions::default()
        })?;
        let Some(loaded) = world.zones.get_mut(zone_idx).and_then(Option::as_mut) else {
            continue;
        };
        let scene = &mut loaded.zone.scene;
        prepare_studio_scene(scene);

        let mut assets = Assets::with_files(files.clone());
        let (glove_mats, torch_mats) = load_vr_materials(scene, &mut assets);
        let hand_right = GlovedHandNodes::spawn(scene, "snap-hand-right", 1.0, glove_mats);
        let hand_left = GlovedHandNodes::spawn(scene, "snap-hand-left", -1.0, glove_mats);
        let torch = TorchNodes::spawn(scene, torch_mats);

        if zone_idx == 0 {
            pinky_sheet::render_pinky_curl_sheet(
                &out_dir.join("pinky_curl.png"),
                &mut headless,
                &font,
                scene,
                (&hand_right, &hand_left),
                (TILE_W, TILE_H),
                zone_idx,
            )?;
        }

        // 1. In Observatory (`zone_idx == 0`), render `flashlight` (both right & left!) and `goggles`.
        if zone_idx == 0 {
            if seen.insert(String::from("flashlight")) {
                let mut lr_pairs: HashMap<String, Vec<u8>> = HashMap::new();
                for (hand, hand_nodes, label) in [
                    (XrHand::Right, &hand_right, "flashlight"),
                    (XrHand::Left, &hand_left, "flashlight (left)"),
                ] {
                    let grasp = flashlight_grasp_pose().for_hand(hand);
                    let grip = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
                    let held_pose = grasp.item_world_pose(hand, grip, 1.0);
                    let mut belt = Toolbelt::new(Vec3::new(0.0, 1.6, 0.0), 0.0);
                    belt.grab(hand);
                    belt.set_held_pose(hand, held_pose);
                    torch.update(scene, &belt, true);
                    let pair = render_item_pair_for_hand(
                        &mut headless,
                        &font,
                        scene,
                        hand,
                        hand_nodes,
                        label,
                        grasp,
                        held_pose.position,
                        Vec3::splat(0.11),
                        zone_idx,
                    )?;
                    hand_nodes.update(
                        scene,
                        &XrControllerState::inactive(hand),
                        HandState::Empty,
                        HandVisualBlend::default(),
                        false,
                    );
                    if hand == XrHand::Right {
                        rendered.insert(String::from("flashlight"), pair.clone());
                    }
                    lr_pairs.insert(String::from(label), pair);
                    torch.update(scene, &belt, false);
                }
                write_sheet(
                    &out_dir.join("flashlight_lr.png"),
                    &["flashlight", "flashlight (left)"],
                    &lr_pairs,
                )?;
            }
            if let Some(found) = &loaded.zone.gameplay.goggles
                && seen.insert(String::from("goggles"))
            {
                let grasp = grasp_pose_for("goggles").for_hand(XrHand::Right);
                let grip = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
                let held_pose = grasp.item_world_pose(XrHand::Right, grip, 1.0);
                for &part in &found.parts {
                    scene.set_visible(part, true);
                    if let Some(t) = scene.transform_mut(part) {
                        t.position = held_pose.position;
                        t.rotation = held_pose.rotation;
                    }
                }
                let pair = render_item_pair(
                    &mut headless,
                    &font,
                    scene,
                    &hand_right,
                    "goggles",
                    grasp,
                    held_pose.position,
                    Vec3::new(0.11, 0.08, 0.06),
                    zone_idx,
                )?;
                rendered.insert(String::from("goggles"), pair);
                for &part in &found.parts {
                    scene.set_visible(part, false);
                }
            }
        }

        // 2. Render every new unique `Item` in this zone (showing `Now` meshes only, not 1988
        // `Trigger::Then` twins overlaid on the same item).
        let then_only: HashSet<NodeId> = loaded
            .zone
            .gameplay
            .effects
            .iter()
            .filter_map(|eff| match (eff.trigger, &eff.kind) {
                (Trigger::Then, EffectKind::Show(node)) => Some(*node),
                _ => None,
            })
            .collect();
        for item in &loaded.zone.gameplay.items {
            if !seen.insert(item.name.to_owned()) {
                continue;
            }
            let grasp = grasp_pose_of(item).for_hand(XrHand::Right);
            let grip = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
            let held_pose = grasp.item_world_pose(XrHand::Right, grip, 1.0);
            for &part in &item.parts {
                if then_only.contains(&part) {
                    continue;
                }
                show_with_children(scene, part, true);
                if let Some(t) = scene.transform_mut(part) {
                    t.position = held_pose.position;
                    t.rotation = held_pose.rotation;
                }
            }
            let pair = render_item_pair(
                &mut headless,
                &font,
                scene,
                &hand_right,
                item.name,
                grasp,
                held_pose.position,
                item.half,
                zone_idx,
            )?;
            rendered.insert(item.name.to_owned(), pair);
            for &part in &item.parts {
                show_with_children(scene, part, false);
            }
        }
    }

    for (sheet_name, names) in SHEET_SPECS {
        write_sheet(&out_dir.join(sheet_name), names, &rendered)?;
    }
    println!(
        "snap_grasps: rendered {} unique items across 7 sheets in {}",
        rendered.len(),
        out_dir.display()
    );
    Ok(())
}

/// Shows or hides `node` and all that hangs on it: some things are a group of meshes.
fn show_with_children(scene: &mut Scene, node: NodeId, visible: bool) {
    scene.set_visible(node, visible);
    let children: Vec<NodeId> = scene.graph().children(node).collect();
    for child in children {
        show_with_children(scene, child, visible);
    }
}

fn prepare_studio_scene(scene: &mut Scene) {
    let hide: Vec<NodeId> = scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .chain(scene.instanced_meshes().iter().map(|m| m.node))
        .chain(scene.skinned_meshes().iter().map(|m| m.node))
        .chain(scene.waters().iter().map(|w| w.node))
        .chain(scene.reflectors().iter().map(|r| r.node))
        .collect();
    for node in hide {
        scene.set_visible(node, false);
    }
    scene.clear_points();
    scene.clear_sprites();
    scene.fog = None;
    scene.atmosphere = None;
    scene.environment = None;
    scene.irradiance_volume = None;
    scene.environment_intensity = 0.0;
    scene.studio_fill_intensity = 0.85;
    scene.background = [0.016, 0.021, 0.028];
    scene.ambient_light = AmbientLight::new(0xdbe5f2, 0.90);
    scene.directional_light =
        DirectionalLight::new(Vec3::new(-0.52, 0.72, 0.45).normalize(), 3.2)
            .with_cast_shadow(false);
    for light in scene.spot_lights_mut() {
        light.intensity = 0.0;
    }
    for light in scene.point_lights_mut() {
        light.intensity = 0.0;
    }
    scene.add_point_light(PointLight::new(Vec3::new(-0.55, 0.40, 0.55), 0xfff0d8, 2.0, 4.0));
    scene.add_point_light(PointLight::new(Vec3::new(0.60, -0.35, -0.50), 0xc8e0ff, 1.6, 4.0));
    scene.add_point_light(PointLight::new(Vec3::new(0.10, -0.55, 0.45), 0xffe4c4, 1.2, 4.0));
}

fn load_vr_materials(scene: &mut Scene, assets: &mut Assets) -> (GloveMaterials, TorchMaterials) {
    let leather = assets
        .material(scene, "vr", "leather_glove", 0.24)
        .map(|m| m.with_normal_scale(1.15))
        .unwrap_or_else(|_| StandardMaterial::from_hex(0x5a341d).with_roughness(0.58));
    let guard = leather
        .with_color_hex(0x6b452e)
        .with_roughness(0.76)
        .with_normal_scale(1.0);
    let lining = StandardMaterial::from_hex(0x160e09).with_roughness(0.92);
    let brass = StandardMaterial::from_hex(0x6e5628)
        .with_roughness(0.36)
        .with_metallic(0.88);
    let brass_trim = StandardMaterial::from_hex(0x9a7d44)
        .with_roughness(0.34)
        .with_metallic(0.90);
    let brass_knurl = assets
        .material(scene, "vr", "torch_brass", 0.14)
        .map(|m| m.with_metallic(0.88))
        .unwrap_or(brass_trim);
    let enamel = assets
        .material(scene, "vr", "torch_enamel", 0.22)
        .map(|m| m.with_metallic(0.12))
        .unwrap_or_else(|_| StandardMaterial::from_hex(0x214b39).with_roughness(0.34));
    (
        GloveMaterials {
            leather,
            guard,
            lining,
            brass,
        },
        TorchMaterials {
            brass_knurl,
            brass_trim,
            enamel,
        },
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "renders paired close-up palm and dorsal studio views for one held item"
)]
fn render_item_pair(
    headless: &mut Headless,
    font: &UiFont,
    scene: &mut Scene,
    hand_right: &GlovedHandNodes,
    name: &str,
    grasp: slidepark_quest::hands::GraspPose,
    item_center: Vec3,
    item_half: Vec3,
    slot: usize,
) -> BuildResult<Vec<u8>> {
    render_item_pair_for_hand(
        headless,
        font,
        scene,
        XrHand::Right,
        hand_right,
        name,
        grasp,
        item_center,
        item_half,
        slot,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "renders paired close-up palm and dorsal studio views for either hand"
)]
fn render_item_pair_for_hand(
    headless: &mut Headless,
    font: &UiFont,
    scene: &mut Scene,
    hand: XrHand,
    hand_nodes: &GlovedHandNodes,
    name: &str,
    grasp: slidepark_quest::hands::GraspPose,
    item_center: Vec3,
    item_half: Vec3,
    slot: usize,
) -> BuildResult<Vec<u8>> {
    let side = match hand {
        XrHand::Left => -1.0_f32,
        XrHand::Right => 1.0_f32,
    };
    let ctrl = XrControllerState::new(hand)
        .with_grip_pose(Some(XrPose::IDENTITY))
        .with_squeeze(1.0)
        .with_trigger(0.4);
    let state = HandState::HoldingItem {
        item: 0,
        pickup_from: Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        grasp,
        pull_t: 1.0,
        pull_duration: 0.16,
        caught: true,
        button: GrabButton::Grip,
    };
    let blend = HandVisualBlend {
        world_pose: None,
        hand_offset_pos: grasp.hand_offset_pos,
        hand_offset_rot: grasp.hand_offset_rot,
        fingers: Some((grasp.fingers, 1.0)),
    };
    hand_nodes.update(scene, &ctrl, state, blend, true);

    let hand_rot = (grip_to_hand_rotation(side) * grasp.hand_offset_rot).normalize();
    let hand_pos = hand_rot * (GRIP_PALM_OFFSET + grasp.hand_offset_pos);
    let tunnel = hand_pos + hand_rot * Vec3::new(-side * 0.008, -0.028, -0.045);

    // Bias camera target toward the hand's grip tunnel so fingers-on-handle contact is crystal
    // clear even for large props (`chair`, `length of pipe`, `rubber ring`).
    let max_h = item_half.max_element();
    let bias = if max_h > 0.25 { 0.24 } else { 0.38 };
    let target = tunnel.lerp(item_center, bias);
    let span = (item_half.length() * 0.75 + tunnel.distance(item_center) * 0.65).clamp(0.15, 0.62);
    let dist = (span * 2.05).max(max_h * 1.95 + 0.16);

    // Angle 1 (Left tile): Radial / Thumb-Channel 3/4 view looking down into the grip tunnel!
    let dir_palm = Vec3::new(-side * 0.56, 0.56, -0.61).normalize();
    // Angle 2 (Right tile): Dorsal / Front-Quarter view showing back of hand + prop forward alignment!
    let dir_dorsal = Vec3::new(side * 0.68, 0.50, -0.53).normalize();

    let post = PostProcessConfig::new()
        .with_tone_mapping(ToneMapping::AgX)
        .with_exposure(1.05)
        .with_fxaa(false);

    let mut draw_angle = |cam_dir: Vec3, sub: usize| -> BuildResult<Vec<u8>> {
        let cam = Camera::perspective(
            target + cam_dir * dist,
            target,
            Vec3::Y,
            40.0_f32.to_radians(),
            TILE_W as f32 / TILE_H as f32,
            0.02,
            12.0,
        );
        let fv = FrameView {
            scene,
            camera: cam,
            post,
            slot,
            next: None,
            cut: (sub as u32) + 1,
        };
        headless.capture(&fv)
    };

    let left_rgba = draw_angle(dir_palm, 0)?;
    let right_rgba = draw_angle(dir_dorsal, 1)?;

    let mut pair = vec![0_u8; (PAIR_W * TILE_H * 4) as usize];
    let row_l = (TILE_W * 4) as usize;
    let row_p = (PAIR_W * 4) as usize;
    for y in 0..TILE_H as usize {
        pair[y * row_p..y * row_p + row_l]
            .copy_from_slice(&left_rgba[y * row_l..(y + 1) * row_l]);
        pair[y * row_p + row_l..(y + 1) * row_p]
            .copy_from_slice(&right_rgba[y * row_l..(y + 1) * row_l]);
        // Subtle 1px divider between palm and dorsal views.
        let div = y * row_p + row_l;
        pair[div..div + 4].copy_from_slice(&[95, 108, 122, 255]);
    }
    font.stamp_label(&mut pair, PAIR_W, TILE_H, &format!("{name}  [palm | dorsal]"));
    Ok(pair)
}

fn write_sheet(
    path: &Path,
    names: &[&str],
    rendered: &std::collections::HashMap<String, Vec<u8>>,
) -> BuildResult<()> {
    let cols = 2_usize;
    let rows = names.len().div_ceil(cols).max(1);
    let sheet_w = PAIR_W * cols as u32;
    let sheet_h = TILE_H * rows as u32;
    let mut sheet = vec![16_u8; (sheet_w * sheet_h * 4) as usize];
    for px in sheet.as_chunks_mut::<4>().0 {
        *px = [14, 18, 22, 255];
    }

    let pair_row_bytes = (PAIR_W * 4) as usize;
    let sheet_row_bytes = (sheet_w * 4) as usize;
    for (idx, &name) in names.iter().enumerate() {
        let Some(pair) = rendered.get(name) else {
            eprintln!("snap_grasps: warning: missing rendered pair for '{name}'");
            continue;
        };
        let col = idx % cols;
        let row = idx / cols;
        let x_byte = col * pair_row_bytes;
        let y0 = row * TILE_H as usize;
        for y in 0..TILE_H as usize {
            let dst = (y0 + y) * sheet_row_bytes + x_byte;
            let src = y * pair_row_bytes;
            sheet[dst..dst + pair_row_bytes].copy_from_slice(&pair[src..src + pair_row_bytes]);
        }
        // Subtle border between item cells.
        for x in (col * PAIR_W as usize)..((col + 1) * PAIR_W as usize) {
            let top = y0 * sheet_row_bytes + x * 4;
            sheet[top..top + 4].copy_from_slice(&[58, 68, 78, 255]);
        }
    }
    write_png(path, sheet_w, sheet_h, &sheet)
}
