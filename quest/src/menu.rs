//! Left-Menu floating VR Settings Overlay (`XrCompositionLayerQuad` RGBA8 source) with right-hand
//! laser pointer hit-testing and Touch Plus haptic feedback.
//!
//! Toggled by the Left Controller Menu button (`XrButtons::MENU`). Interactive controls cover
//! Preset (`Performance`/`Crisp`/`Balanced`/`Fidelity`), MSAA (`1×`/`2×`/`4×`), Render Scale,
//! Turn Mode (`Snap 30°`/`Snap 45°`/`Smooth`), Move Mode (`Smooth`/`Teleport`), Comfort Vignette,
//! Audio Mute, 3D Diegetic Puzzle Hints (`Off`/`On`), Live Telemetry `Stats` (`Off`/`On`), Zone
//! Jump across all 12 rooms, Reset Position, and a Touch Plus VR Controls Reference.

mod layout;

use std::sync::Arc;

use relic::prelude::*;
use relic_xr::{XrActions, XrButtons, XrHand, XrPose, XrStereoViews};
use slidepark::vr::VrPreset;

use crate::hands::HapticQueue;
use crate::hud::UiFont;
use crate::hud::canvas::{
    AMBER_1988, BRASS, CREAM, ENAMEL, ENAMEL_ACTIVE, ENAMEL_HOVER, INK, UiCanvas, VERDIGRIS,
};
use crate::hud::tracker::VrStatsSnapshot;
use crate::locomotion::{LocomotionConfig, MoveMode, TurnMode};
pub use layout::{ControlId, intersect_quad};
use layout::{ButtonRect, build_layout, command_for, is_active};

/// Width of the VR Settings Menu quad texture in pixels.
pub const MENU_WIDTH_PX: u32 = 896;
/// Height of the VR Settings Menu quad texture in pixels.
pub const MENU_HEIGHT_PX: u32 = 680;
/// Physical width of the floating Settings Menu quad in metres.
pub const MENU_WIDTH_M: f32 = 0.88;
/// Physical height of the floating Settings Menu quad in metres.
pub const MENU_HEIGHT_M: f32 = MENU_WIDTH_M * (MENU_HEIGHT_PX as f32 / MENU_WIDTH_PX as f32);

/// Render-scale choices offered in the VR Settings Menu.
pub const MENU_SCALES: [(f32, &str); 5] = [
    (0.58, "0.58×"),
    (0.64, "0.64×"),
    (0.75, "0.75×"),
    (0.85, "0.85×"),
    (1.00, "1.00×"),
];

/// Snapshot of active runtime settings displayed on the VR Settings Menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuValues {
    /// Active VR preset (`None` when custom/raw).
    pub preset: Option<VrPreset>,
    /// Active MSAA sample count (`1`, `2`, or `4`).
    pub msaa_samples: u32,
    /// Active per-axis render scale.
    pub render_scale: f32,
    /// Active locomotion and comfort configuration.
    pub locomotion: LocomotionConfig,
    /// Whether game audio is currently muted.
    pub muted: bool,
    /// Whether 3D diegetic puzzle hint markers are enabled (`Off` by default).
    pub hints: bool,
    /// Whether the live in-play render statistics badge is pinned (`Off` by default).
    pub stats: bool,
    /// Quantized live frame telemetry shown in the menu header.
    pub telemetry: VrStatsSnapshot,
    /// Current zone registry index.
    pub active_zone: usize,
}

/// Command emitted when the player clicks a control on the VR Settings Menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MenuCommand {
    /// Switch to a named [`VrPreset`].
    SetPreset(VrPreset),
    /// Switch MSAA sample count (`1`, `2`, or `4`).
    SetMsaa(u32),
    /// Switch per-axis render scale (`0.58..=1.00`).
    SetScale(f32),
    /// Switch right-stick turn mode.
    SetTurn(TurnMode),
    /// Switch left-stick movement mode.
    SetMove(MoveMode),
    /// Enable or disable comfort vignette.
    SetComfort(bool),
    /// Mute or unmute audio.
    SetMute(bool),
    /// Enable or disable 3D diegetic puzzle target hint markers.
    SetHints(bool),
    /// Enable or disable the live in-play render statistics badge.
    SetStats(bool),
    /// Jump immediately to a zone, by registry index.
    JumpZone(usize),
    /// Reset the player to the current zone's spawn point.
    ResetPosition,
    /// Close the settings menu and resume play.
    Close,
}

/// Explicit state machine for the Left-Menu VR Settings panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum MenuState {
    /// Menu hidden; gameplay receives all hand inputs normally.
    #[default]
    Closed,
    /// Menu anchored in tracking space in front of where the player opened it.
    Open {
        /// Tracking-space center pose of the menu quad.
        anchor: XrPose,
        /// Button currently under the right-hand laser ray, if any.
        hovered: Option<ControlId>,
        /// Quantized `(px, py)` laser hit point on the quad canvas, if intersecting.
        cursor_px: Option<[u16; 2]>,
    },
}

/// Interactive floating VR Settings Menu controller and RGBA8 quad surface.
pub struct VrMenu {
    font: Arc<UiFont>,
    canvas: UiCanvas,
    buttons: Vec<ButtonRect>,
    state: MenuState,
    menu_was_down: bool,
    trigger_was_down: bool,
    last_rendered: Option<(MenuValues, Option<ControlId>, Option<[u16; 2]>)>,
    dirty: bool,
    laser_segment: Option<(Vec3, Vec3)>,
}

impl VrMenu {
    /// Builds the VR Settings Menu and lays out its interactive control grid.
    pub fn new(font: Arc<UiFont>) -> Self {
        Self {
            font,
            canvas: UiCanvas::new(MENU_WIDTH_PX, MENU_HEIGHT_PX),
            buttons: build_layout(),
            state: MenuState::Closed,
            menu_was_down: false,
            trigger_was_down: false,
            last_rendered: None,
            dirty: false,
            laser_segment: None,
        }
    }

    /// Texture dimensions `[width, height]` in pixels.
    pub const fn dimensions(&self) -> [u32; 2] {
        self.canvas.dimensions()
    }

    /// Physical quad size `[width_m, height_m]` in metres.
    pub const fn size_meters(&self) -> [f32; 2] {
        [MENU_WIDTH_M, MENU_HEIGHT_M]
    }

    /// Whether the settings menu is currently open.
    pub const fn is_open(&self) -> bool {
        matches!(self.state, MenuState::Open { .. })
    }

    /// Tracking-space pose of the open menu quad (`None` when closed).
    pub const fn pose(&self) -> Option<XrPose> {
        match self.state {
            MenuState::Closed => None,
            MenuState::Open { anchor, .. } => Some(anchor),
        }
    }

    /// Tracking-space `(start, end)` segment of the right-hand pointing laser while open.
    pub const fn laser_segment(&self) -> Option<(Vec3, Vec3)> {
        self.laser_segment
    }

    /// Current straight-alpha RGBA8 pixel buffer.
    pub fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }

    /// Returns `Some(pixels)` once whenever the menu surface re-rendered since the last upload.
    pub fn take_dirty_pixels(&mut self) -> Option<&[u8]> {
        if self.dirty {
            self.dirty = false;
            Some(self.canvas.pixels())
        } else {
            None
        }
    }

    /// Steps the Left-Menu toggle, right-hand laser intersection, trigger click dispatch, and
    /// dirty-checked RGBA8 rendering in tracking space.
    pub fn step(
        &mut self,
        views: &XrStereoViews,
        actions_local: &XrActions,
        values: MenuValues,
        haptics: &mut HapticQueue,
    ) -> Option<MenuCommand> {
        let menu_down = actions_local.left.buttons.contains(XrButtons::MENU);
        let menu_edge = menu_down && !self.menu_was_down;
        self.menu_was_down = menu_down;

        let trigger_down = actions_local
            .right
            .buttons
            .contains(XrButtons::TRIGGER_CLICK)
            || actions_local.right.trigger > 0.72
            || (self.trigger_was_down && actions_local.right.trigger > 0.48);
        let trigger_edge = trigger_down && !self.trigger_was_down;
        self.trigger_was_down = trigger_down;

        if menu_edge {
            haptics.push(XrHand::Left, 0.30, 0.030, 120.0);
            match self.state {
                MenuState::Closed => {
                    let anchor = spawn_anchor_in_front_of_views(views);
                    self.state = MenuState::Open {
                        anchor,
                        hovered: None,
                        cursor_px: None,
                    };
                }
                MenuState::Open { .. } => {
                    self.state = MenuState::Closed;
                    self.laser_segment = None;
                    return Some(MenuCommand::Close);
                }
            }
        }

        let MenuState::Open {
            anchor,
            hovered: prev_hovered,
            ..
        } = self.state
        else {
            self.laser_segment = None;
            return None;
        };

        let (ray_origin, ray_dir) = pointer_ray(actions_local, views);
        let hit = intersect_quad(
            ray_origin,
            ray_dir,
            anchor,
            [MENU_WIDTH_M, MENU_HEIGHT_M],
        );

        let mut new_hovered = None;
        let mut new_cursor = None;
        if let Some((uv, hit_pos)) = hit {
            self.laser_segment = Some((ray_origin, hit_pos));
            let px = (uv[0] * MENU_WIDTH_PX as f32).clamp(0.0, (MENU_WIDTH_PX - 1) as f32);
            let py = (uv[1] * MENU_HEIGHT_PX as f32).clamp(0.0, (MENU_HEIGHT_PX - 1) as f32);
            new_cursor = Some([(px as u16) & !1, (py as u16) & !1]);
            for btn in &self.buttons {
                if btn.contains(px, py) {
                    new_hovered = Some(btn.id);
                    break;
                }
            }
        } else {
            self.laser_segment = Some((ray_origin, ray_origin + ray_dir * 1.4));
        }

        if new_hovered.is_some() && new_hovered != prev_hovered {
            haptics.push(XrHand::Right, 0.12, 0.018, 155.0);
        }

        let mut cmd = None;
        if !menu_edge && trigger_edge {
            if let Some(control) = new_hovered {
                haptics.push(XrHand::Right, 0.34, 0.032, 130.0);
                cmd = Some(command_for(control));
                if matches!(
                    cmd,
                    Some(
                        MenuCommand::Close
                            | MenuCommand::JumpZone(_)
                            | MenuCommand::ResetPosition
                    )
                ) {
                    self.state = MenuState::Closed;
                    self.laser_segment = None;
                    return cmd;
                }
            } else if hit.is_none() {
                haptics.push(XrHand::Right, 0.20, 0.025, 105.0);
                self.state = MenuState::Closed;
                self.laser_segment = None;
                return Some(MenuCommand::Close);
            }
        }

        self.state = MenuState::Open {
            anchor,
            hovered: new_hovered,
            cursor_px: new_cursor,
        };

        let render_key = (values, new_hovered, new_cursor);
        if self.last_rendered != Some(render_key) {
            self.render(&values, new_hovered, new_cursor);
            self.last_rendered = Some(render_key);
            self.dirty = true;
        }
        cmd
    }

    fn render(
        &mut self,
        values: &MenuValues,
        hovered: Option<ControlId>,
        cursor_px: Option<[u16; 2]>,
    ) {
        self.canvas.clear();
        let (w, h) = (MENU_WIDTH_PX as f32, MENU_HEIGHT_PX as f32);

        self.canvas
            .fill_rounded_rect([8.0, 8.0, w - 16.0, h - 16.0], 18.0, INK, 0.94);
        self.canvas
            .fill_rounded_rect([14.0, 14.0, w - 28.0, h - 28.0], 14.0, ENAMEL, 0.94);
        self.canvas
            .stroke_rounded_rect([14.0, 14.0, w - 28.0, h - 28.0], 14.0, 2.0, BRASS, 0.88);
        self.canvas
            .stroke_rounded_rect([22.0, 22.0, w - 44.0, h - 44.0], 10.0, 1.0, BRASS, 0.35);

        self.canvas.draw_text(
            &self.font,
            "SLIDEPARK · VR SETTINGS",
            44.0,
            54.0,
            23.0,
            3.4,
            CREAM,
            0.98,
            true,
        );
        self.canvas.draw_text(
            &self.font,
            "LEFT MENU TO CLOSE · RIGHT TRIGGER TO SELECT",
            44.0,
            74.0,
            11.5,
            1.4,
            BRASS,
            0.82,
            false,
        );

        let stats_line = values.telemetry.format_line();
        self.canvas.draw_text_right(
            &self.font,
            &stats_line,
            w - 44.0,
            56.0,
            12.0,
            1.0,
            VERDIGRIS,
            0.96,
            false,
        );
        self.canvas.draw_hline(40.0, 86.0, w - 80.0, BRASS, 0.55);

        for (label, y) in [
            ("QUALITY PRESET", 119.0),
            ("MULTISAMPLE AA", 161.0),
            ("RENDER SCALE", 203.0),
            ("RIGHT-STICK TURN", 253.0),
            ("LEFT-STICK MOVE", 295.0),
            ("COMFORT & SOUND", 337.0),
            ("HINTS & TELEMETRY", 379.0),
            ("JUMP TO ROOM", 431.0),
        ] {
            self.canvas
                .draw_text(&self.font, label, 44.0, y, 13.0, 1.5, BRASS, 0.92, false);
        }
        self.canvas.draw_hline(40.0, 222.0, w - 80.0, BRASS, 0.26);
        self.canvas.draw_hline(40.0, 398.0, w - 80.0, BRASS, 0.26);
        self.canvas.draw_hline(40.0, 540.0, w - 80.0, BRASS, 0.30);

        // Touch Plus Controls legend (VR parity with desktop `hud::overlay::PAD_CONTROLS`).
        self.canvas
            .fill_rounded_rect([44.0, 550.0, w - 88.0, 54.0], 8.0, INK, 0.62);
        self.canvas.draw_text_centered(
            &self.font,
            "TOUCH PLUS:  L-STICK Walk (Click = Run)  ·  R-STICK Turn  ·  GRIP / TRIGGER Grab, Fit & Turn",
            w * 0.5,
            571.0,
            11.5,
            0.4,
            CREAM,
            0.92,
            false,
        );
        self.canvas.draw_text_centered(
            &self.font,
            "A Jump   ·   X Puzzle Hints   ·   Y / Touch Temple Goggles   ·   Reach Chest Grab Torch",
            w * 0.5,
            592.0,
            11.5,
            0.4,
            BRASS,
            0.92,
            false,
        );

        for btn in &self.buttons {
            let active = is_active(btn.id, values);
            let is_hover = hovered == Some(btn.id);
            let is_resume = btn.id == ControlId::Resume;
            let fill = if is_hover {
                ENAMEL_HOVER
            } else if active {
                ENAMEL_ACTIVE
            } else if is_resume {
                BRASS
            } else {
                INK
            };
            let fill_alpha = if is_resume && !is_hover {
                0.88
            } else if active || is_hover {
                0.95
            } else {
                0.68
            };
            let border = if is_hover {
                CREAM
            } else if active {
                AMBER_1988
            } else if is_resume {
                CREAM
            } else {
                VERDIGRIS
            };
            let border_alpha = if active || is_hover || is_resume {
                0.95
            } else {
                0.38
            };
            let text_col = if is_resume && !is_hover {
                INK
            } else if active {
                AMBER_1988
            } else {
                CREAM
            };

            self.canvas
                .fill_rounded_rect([btn.x, btn.y, btn.w, btn.h], 8.0, fill, fill_alpha);
            self.canvas.stroke_rounded_rect(
                [btn.x, btn.y, btn.w, btn.h],
                8.0,
                if active || is_hover { 1.8 } else { 1.1 },
                border,
                border_alpha,
            );
            self.canvas.draw_text_centered(
                &self.font,
                btn.label,
                btn.x + 0.5 * btn.w,
                btn.y + btn.h * 0.67,
                13.0,
                1.0,
                text_col,
                0.98,
                false,
            );
        }

        if let Some([cx, cy]) = cursor_px {
            self.canvas
                .fill_circle(f32::from(cx), f32::from(cy), 5.0, CREAM, 0.96);
            self.canvas
                .stroke_circle(f32::from(cx), f32::from(cy), 9.0, 1.8, BRASS, 0.90);
        }
    }
}

fn spawn_anchor_in_front_of_views(views: &XrStereoViews) -> XrPose {
    let eye = (views.left.pose.position + views.right.pose.position) * 0.5;
    let fwd = views.left.pose.orientation * Vec3::NEG_Z;
    let yaw = (-fwd.x).atan2(-fwd.z);
    let flat_fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let pos = eye + flat_fwd * 1.10 + Vec3::Y * -0.05;
    XrPose::new(pos, Quat::from_rotation_y(yaw))
}

fn pointer_ray(actions: &XrActions, views: &XrStereoViews) -> (Vec3, Vec3) {
    if actions.right.active
        && let Some(aim) = actions.right.aim_pose.or(actions.right.grip_pose)
    {
        let dir = (aim.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        return (aim.position, dir);
    }
    let eye = (views.left.pose.position + views.right.pose.position) * 0.5;
    let dir = (views.left.pose.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
    (eye, dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_values() -> MenuValues {
        MenuValues {
            preset: Some(VrPreset::Quest3Crisp),
            msaa_samples: 2,
            render_scale: 0.64,
            locomotion: LocomotionConfig::default(),
            muted: false,
            hints: false,
            stats: false,
            telemetry: VrStatsSnapshot {
                fps_tenths: 800,
                cpu_ms_tenths: 58,
                draw_calls: 138,
                tris_k: 210,
            },
            active_zone: 0,
        }
    }

    #[test]
    fn every_room_has_a_button_that_lies_over_no_other() {
        let buttons = layout::build_layout();
        let rooms = buttons.iter().filter(|b| matches!(b.id, ControlId::Zone(_)));
        assert_eq!(rooms.clone().count(), slidepark::zones::ZONES.len());
        assert!(rooms.clone().all(|b| b.y + b.h < 540.0));
        for (k, a) in buttons.iter().enumerate() {
            for b in &buttons[k + 1..] {
                let beside = a.x + a.w <= b.x || b.x + b.w <= a.x;
                let above = a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(beside || above, "{} and {}", a.label, b.label);
            }
        }
    }

    #[test]
    fn left_menu_toggles_open_and_right_laser_clicks_msaa_and_hints_controls() {
        let font = UiFont::try_embedded().expect("embedded Inter-SemiBold.ttf");
        let mut menu = VrMenu::new(font);
        let views = XrStereoViews::default();
        let mut actions = XrActions::default();
        let mut haptics = HapticQueue::default();

        assert!(!menu.is_open());

        actions.left.buttons = XrButtons::MENU;
        assert_eq!(
            menu.step(&views, &actions, default_values(), &mut haptics),
            None
        );
        assert!(menu.is_open());
        assert!(menu.take_dirty_pixels().is_some());

        let mut click_button = |menu: &mut VrMenu, id: ControlId, actions: &mut XrActions| {
            let anchor = menu.pose().expect("open anchor");
            let btn = menu
                .buttons
                .iter()
                .find(|b| b.id == id)
                .expect("target button");
            let u = (btn.x + 0.5 * btn.w) / MENU_WIDTH_PX as f32;
            let v = (btn.y + 0.5 * btn.h) / MENU_HEIGHT_PX as f32;
            let target_world = anchor.position
                + anchor.orientation
                    * Vec3::new(
                        (u - 0.5) * MENU_WIDTH_M,
                        (0.5 - v) * MENU_HEIGHT_M,
                        0.0,
                    );
            let origin = Vec3::new(0.2, 0.0, 0.0);
            let dir = (target_world - origin).normalize();
            actions.right.active = true;
            actions.right.aim_pose = Some(XrPose::new(
                origin,
                Quat::from_rotation_arc(Vec3::NEG_Z, dir),
            ));
            actions.right.buttons = XrButtons::TRIGGER_CLICK;
            actions.right.trigger = 1.0;
            let cmd = menu.step(&views, actions, default_values(), &mut haptics);
            actions.right.buttons = XrButtons::NONE;
            actions.right.trigger = 0.0;
            let _ = menu.step(&views, actions, default_values(), &mut haptics);
            cmd
        };

        actions.left.buttons = XrButtons::NONE;
        assert_eq!(
            click_button(&mut menu, ControlId::Msaa(2), &mut actions),
            Some(MenuCommand::SetMsaa(2))
        );
        assert_eq!(
            click_button(&mut menu, ControlId::Hints(true), &mut actions),
            Some(MenuCommand::SetHints(true))
        );
        assert_eq!(
            click_button(&mut menu, ControlId::Stats(true), &mut actions),
            Some(MenuCommand::SetStats(true))
        );
        assert!(menu.is_open());

        actions.left.buttons = XrButtons::MENU;
        assert_eq!(
            menu.step(&views, &actions, default_values(), &mut haptics),
            Some(MenuCommand::Close)
        );
        assert!(!menu.is_open());
    }
}
