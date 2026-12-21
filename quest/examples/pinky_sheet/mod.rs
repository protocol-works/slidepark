//! Close-up studio verification sheet (`out/vr-grasps/pinky_curl.png`) inspecting pinky & 4-finger
//! MCP/PIP joint continuity across open (`0.0`), half-curled (`0.5`), tight fist (`1.0`),
//! over-clenched (`1.1`), and left-hand tight fist (`1.0`) from Ulnar, Dorsal, and Palmar angles.

use std::path::Path;

use relic::prelude::*;
use relic_xr::{XrControllerState, XrHand, XrPose};
use slidepark::render::{FrameView, Headless, write_png};
use slidepark::zone::BuildResult;
use slidepark_quest::hands::{FingerPose, HandState, HandVisualBlend};
use slidepark_quest::hud::UiFont;
use slidepark_quest::visuals::gloved_hand::{
    GRIP_PALM_OFFSET, GlovedHandNodes, grip_to_hand_rotation,
};

pub fn render_pinky_curl_sheet(
    path: &Path,
    headless: &mut Headless,
    font: &UiFont,
    scene: &mut Scene,
    (hand_right, hand_left): (&GlovedHandNodes, &GlovedHandNodes),
    (tile_w, tile_h): (u32, u32),
    slot: usize,
) -> BuildResult<()> {
    let cases: [(XrHand, f32, &str); 5] = [
        (XrHand::Right, 0.0, "right curl=0.0 (open)"),
        (XrHand::Right, 0.5, "right curl=0.5 (half)"),
        (XrHand::Right, 1.0, "right curl=1.0 (fist)"),
        (XrHand::Right, 1.1, "right curl=1.1 (tight)"),
        (XrHand::Left, 1.0, "left  curl=1.0 (fist)"),
    ];
    let cols = 3_u32;
    let sheet_w = tile_w * cols;
    let sheet_h = tile_h * cases.len() as u32;
    let mut sheet = vec![16_u8; (sheet_w * sheet_h * 4) as usize];
    for px in sheet.as_chunks_mut::<4>().0 {
        *px = [14, 18, 22, 255];
    }

    let post = PostProcessConfig::new()
        .with_tone_mapping(ToneMapping::AgX)
        .with_exposure(1.08)
        .with_fxaa(false);

    let tile_row_bytes = (tile_w * 4) as usize;
    let sheet_row_bytes = (sheet_w * 4) as usize;

    for (row_idx, (hand, curl, label)) in cases.into_iter().enumerate() {
        let (side, nodes) = match hand {
            XrHand::Right => (1.0_f32, hand_right),
            XrHand::Left => (-1.0_f32, hand_left),
        };
        let fp = FingerPose {
            thumb: (curl * 0.65).clamp(0.08, 0.72),
            index: curl,
            middle: curl,
            ring: curl,
            pinky: curl,
            thumb_oppose: (0.28 + curl * 0.50).clamp(0.28, 0.80),
        };
        let ctrl = XrControllerState::new(hand).with_grip_pose(Some(XrPose::IDENTITY));
        let blend = HandVisualBlend {
            world_pose: None,
            hand_offset_pos: Vec3::ZERO,
            hand_offset_rot: Quat::IDENTITY,
            fingers: Some((fp, 1.0)),
        };
        nodes.update(scene, &ctrl, HandState::Empty, blend, true);

        let hand_rot = grip_to_hand_rotation(side);
        let hand_pos = hand_rot * GRIP_PALM_OFFSET;
        // Focus camera directly on the pinky MCP + PIP joint neighborhood!
        let target = hand_pos + hand_rot * Vec3::new(side * 0.022, -0.010, -0.032);
        let dist = 0.21;

        // 3 angles in glove-local space mapped to world space via `hand_rot`:
        // Col 0: Ulnar profile (`+side * X`, slight dorsal/front elevation)
        // Col 1: Dorsal-ulnar 3/4 (`+Y, +side * X`)
        // Col 2: Palmar-ulnar 3/4 (`-Y, +side * X`)
        let local_dirs = [
            (Vec3::new(side * 0.90, 0.24, -0.36).normalize(), "ulnar"),
            (Vec3::new(side * 0.52, 0.76, -0.38).normalize(), "dorsal"),
            (Vec3::new(side * 0.55, -0.72, -0.42).normalize(), "palmar"),
        ];

        for (col_idx, (ldir, view_tag)) in local_dirs.into_iter().enumerate() {
            let cam_pos = target + (hand_rot * ldir) * dist;
            let cam_up = (hand_rot * Vec3::NEG_Z).normalize_or(Vec3::Y);
            let cam = Camera::perspective(
                cam_pos,
                target,
                cam_up,
                38.0_f32.to_radians(),
                tile_w as f32 / tile_h as f32,
                0.01,
                5.0,
            );
            let fv = FrameView {
                scene,
                camera: cam,
                post,
                slot,
                next: None,
                cut: (row_idx * 3 + col_idx + 10) as u32,
            };
            let mut rgba = headless.capture(&fv)?;
            font.stamp_label(
                &mut rgba,
                tile_w,
                tile_h,
                &format!("{label} [{view_tag}]"),
            );
            let x_byte = col_idx * tile_row_bytes;
            let y0 = row_idx * tile_h as usize;
            for y in 0..tile_h as usize {
                let dst = (y0 + y) * sheet_row_bytes + x_byte;
                let src = y * tile_row_bytes;
                sheet[dst..dst + tile_row_bytes].copy_from_slice(&rgba[src..src + tile_row_bytes]);
            }
        }

        nodes.update(
            scene,
            &XrControllerState::inactive(hand),
            HandState::Empty,
            HandVisualBlend::default(),
            false,
        );
    }

    write_png(path, sheet_w, sheet_h, &sheet)
}
