//! 3D diegetic world-space Exit & Puzzle Target Hint markers (`XrCompositionLayerQuad` RGBA8
//! sources) mirroring desktop [`slidepark::hud::pins`] and `src/app/shell.rs`.
//!
//! Renders crisp compositor-sampled enamel/brass plaques anchored in 3D space above the active
//! zone's ride mouth (`"TO THE GREENHOUSE"` + live `"12 m"` + roundel & downward verdigris
//! chevron) and up to [`MARKERS`] active puzzle targets (`marker.name` + `marker.note`), with
//! stride-cached physics occlusion checks and stereo-safe depth pullback when behind walls.

use std::sync::Arc;

use relic::physics::PhysicsWorld;
use relic::prelude::*;
use relic_xr::{XrPose, XrStereoViews};
use slidepark::game::Game;
use slidepark::goggles::Viewer;
use slidepark::hud::model::MARKERS;
use slidepark::hud_state::{Chapter, Phase, STOP_COUNT};
use slidepark::links::LINKS;
use slidepark::route;

use super::UiFont;
use super::canvas::{BRASS, CREAM, ENAMEL, INK, UiCanvas, VERDIGRIS};
use super::tracker::TrackedHud;

/// Pixel width of the 3D ride-exit marker quad.
pub const EXIT_PIN_WIDTH_PX: u32 = 384;
/// Pixel height of the 3D ride-exit marker quad.
pub const EXIT_PIN_HEIGHT_PX: u32 = 168;
/// Pixel width of each 3D puzzle-hint marker quad.
pub const HINT_PIN_WIDTH_PX: u32 = 352;
/// Pixel height of each 3D puzzle-hint marker quad.
pub const HINT_PIN_HEIGHT_PX: u32 = 128;

const EXIT_BASE_WIDTH_M: f32 = 0.44;
const EXIT_ASPECT: f32 = EXIT_PIN_HEIGHT_PX as f32 / EXIT_PIN_WIDTH_PX as f32;
const HINT_BASE_WIDTH_M: f32 = 0.40;
const HINT_ASPECT: f32 = HINT_PIN_HEIGHT_PX as f32 / HINT_PIN_WIDTH_PX as f32;

/// Maximum distance (metres) at which puzzle hint markers appear (matches desktop `MARKER_RANGE`).
const MARKER_RANGE: f32 = 14.0;
const MARKER_FADE: f32 = 4.0;
const MARKER_NEAR: f32 = 2.2;
const OCCLUSION_STRIDE: u32 = 4;
const STILL_SQ: f32 = 1.0e-4;
/// Opacity levels a marker's label is drawn at: each change re-rasterizes and re-uploads its quad,
/// so a fade across the band takes a handful of steps rather than one per frame.
const ALPHA_STEPS: f32 = 6.0;

const DESTINATIONS: [&str; STOP_COUNT] = [
    "TO THE OBSERVATORY",
    "TO THE GREENHOUSE",
    "TO THE CINEMA",
    "TO THE DEPOT",
];

#[derive(Clone, Copy, Debug, Default)]
struct OcclusionCache {
    valid: bool,
    zone: usize,
    eye: Vec3,
    target: Vec3,
    hit_dist: Option<f32>,
    frame: u32,
}

impl OcclusionCache {
    fn query(
        &mut self,
        physics: Option<&PhysicsWorld>,
        zone: usize,
        eye: Vec3,
        target: Vec3,
        frame: u32,
    ) -> Option<f32> {
        let same =
            self.valid && self.zone == zone && self.target.distance_squared(target) <= STILL_SQ;
        let still = same && self.eye.distance_squared(eye) <= STILL_SQ;
        let fresh = same && frame.wrapping_sub(self.frame) < OCCLUSION_STRIDE;
        if still || fresh {
            return self.hit_dist;
        }
        let to = target - eye;
        let dist = to.length();
        // Stop 0.32 m short of the target's focus so the fixture/mouth collider never self-occludes.
        let check_len = dist - 0.32;
        let hit_dist = if check_len > 0.35
            && let Some(phys) = physics
            && let Some(hit) = phys.raycast(&Ray::new(eye, to / dist), check_len, None)
        {
            Some(hit.point.distance(eye))
        } else {
            None
        };
        *self = Self {
            valid: true,
            zone,
            eye,
            target,
            hit_dist,
            frame,
        };
        hit_dist
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ExitKey {
    pub(super) to: usize,
    pub(super) metres: u32,
    pub(super) alpha_step: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct HintKey {
    pub(super) name: &'static str,
    pub(super) note: &'static str,
    pub(super) alpha_step: u8,
}

/// Resolved 3D quad placement for one world-space marker.
#[derive(Clone, Copy, Debug, Default)]
pub struct PinQuadPlacement {
    /// Local OpenXR reference-space pose (`+Z` facing viewer).
    pub pose: XrPose,
    /// Physical quad size `[width_m, height_m]`.
    pub size_meters: [f32; 2],
    /// Whether this pin quad should be composited this frame.
    pub visible: bool,
}

struct ExitPinSlot {
    canvas: UiCanvas,
    last_key: Option<ExitKey>,
    dirty: bool,
    placement: PinQuadPlacement,
    cache: OcclusionCache,
}

struct HintPinSlot {
    canvas: UiCanvas,
    last_key: Option<HintKey>,
    dirty: bool,
    placement: PinQuadPlacement,
    cache: OcclusionCache,
}

/// Controller for the 3D world-space Ride Exit marker and up to [`MARKERS`] Puzzle Hint markers.
pub struct VrPins {
    font: Arc<UiFont>,
    exit: ExitPinSlot,
    hints: [HintPinSlot; MARKERS],
    poll_frame: u32,
}

impl VrPins {
    /// Creates the 3D world-space Exit & Hint marker canvases backed by `font`.
    pub fn new(font: Arc<UiFont>) -> Self {
        Self {
            font,
            exit: ExitPinSlot {
                canvas: UiCanvas::new(EXIT_PIN_WIDTH_PX, EXIT_PIN_HEIGHT_PX),
                last_key: None,
                dirty: false,
                placement: PinQuadPlacement::default(),
                cache: OcclusionCache::default(),
            },
            hints: std::array::from_fn(|_| HintPinSlot {
                canvas: UiCanvas::new(HINT_PIN_WIDTH_PX, HINT_PIN_HEIGHT_PX),
                last_key: None,
                dirty: false,
                placement: PinQuadPlacement::default(),
                cache: OcclusionCache::default(),
            }),
            poll_frame: 0,
        }
    }

    /// Current 3D placement of the Ride Exit marker quad.
    pub const fn exit_placement(&self) -> PinQuadPlacement {
        self.exit.placement
    }

    /// Current 3D placement of Puzzle Hint marker `slot` (`0..MARKERS`).
    pub const fn hint_placement(&self, slot: usize) -> PinQuadPlacement {
        self.hints[slot].placement
    }

    /// Takes dirty RGBA8 pixels for the Ride Exit marker if it re-rendered.
    pub fn take_dirty_exit_pixels(&mut self) -> Option<&[u8]> {
        if self.exit.dirty {
            self.exit.dirty = false;
            Some(self.exit.canvas.pixels())
        } else {
            None
        }
    }

    /// Takes dirty RGBA8 pixels for Puzzle Hint marker `slot` (`0..MARKERS`) if it re-rendered.
    pub fn take_dirty_hint_pixels(&mut self, slot: usize) -> Option<&[u8]> {
        let hint = self.hints.get_mut(slot)?;
        if hint.dirty {
            hint.dirty = false;
            Some(hint.canvas.pixels())
        } else {
            None
        }
    }

    /// Updates all 3D world-space marker placements and re-renders dirty RGBA8 labels.
    pub fn step(
        &mut self,
        views: &XrStereoViews,
        stage_origin: XrPose,
        game: &Game,
        tracked: &TrackedHud,
        hints_enabled: bool,
        suppressed: bool,
    ) {
        self.poll_frame = self.poll_frame.wrapping_add(1);
        if suppressed {
            self.exit.placement.visible = false;
            for hint in &mut self.hints {
                hint.placement.visible = false;
            }
            return;
        }

        let hud = game.hud();
        let eye_local = (views.left.pose.position + views.right.pose.position) * 0.5;
        let head_fwd_local = (views.left.pose.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        let eye_world = stage_origin.position + stage_origin.orientation * eye_local;
        let zone = hud.zone_index;
        let physics = game.world.zone(zone).map(|z| &z.physics);

        self.step_exit(
            eye_local,
            head_fwd_local,
            eye_world,
            stage_origin,
            game,
            tracked,
            physics,
        );
        self.step_hints(
            eye_local,
            head_fwd_local,
            eye_world,
            stage_origin,
            game,
            tracked,
            physics,
            hints_enabled,
        );
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "computes 3D exit-mouth placement from local/world eye poses, physics BVH, and HUD state"
    )]
    fn step_exit(
        &mut self,
        eye_local: Vec3,
        head_fwd_local: Vec3,
        eye_world: Vec3,
        stage_origin: XrPose,
        game: &Game,
        tracked: &TrackedHud,
        physics: Option<&PhysicsWorld>,
    ) {
        let hud = game.hud();
        let shut =
            hud.quiet || hud.chapter == Chapter::Home || tracked.bare || tracked.card.is_some();
        let exit_target = if hud.phase == Phase::Playing && !shut && hud.zone_index < STOP_COUNT {
            game.world
                .zone(hud.zone_index)
                .and_then(|z| z.zone.exits.first())
                .and_then(|ex| {
                    let link = route::on_the_map(hud.zone_index)?;
                    let to = LINKS.get(link)?.to;
                    (to < STOP_COUNT).then_some((ex.mouth, to))
                })
        } else {
            None
        };

        let Some((mouth, to)) = exit_target else {
            self.exit.placement.visible = false;
            return;
        };

        let dist = eye_world.distance(mouth);
        let near_fade = ((dist - 1.6) / 1.6).clamp(0.0, 1.0);
        if near_fade <= 0.02 {
            self.exit.placement.visible = false;
            return;
        }

        let bob = 0.022 * (tracked.time * 1.9).sin();
        let rest_world = mouth + Vec3::Y * 0.20;
        let anchor_world = rest_world + Vec3::Y * bob;
        // The occlusion ray aims at the marker's rest point: the bob moves it more than the
        // cache's stillness tolerance, which would raycast every frame of standing still.
        let hit_dist = self.exit.cache.query(
            physics,
            hud.zone_index,
            eye_world,
            rest_world,
            self.poll_frame,
        );
        let occ_alpha = if hit_dist.is_some() { 0.58 } else { 1.0 };
        let alpha_step = (near_fade * occ_alpha * ALPHA_STEPS)
            .round()
            .clamp(0.0, ALPHA_STEPS) as u8;
        if alpha_step == 0 {
            self.exit.placement.visible = false;
            return;
        }

        let scale = (dist * 0.28).clamp(0.48, 2.50);
        let (base_w, base_h) = (
            EXIT_BASE_WIDTH_M * scale,
            EXIT_BASE_WIDTH_M * EXIT_ASPECT * scale,
        );
        let Some(placement) = place_world_pin(
            eye_local,
            head_fwd_local,
            stage_origin,
            anchor_world + Vec3::Y * (0.48 * base_h),
            [base_w, base_h],
            hit_dist,
        ) else {
            self.exit.placement.visible = false;
            return;
        };

        self.exit.placement = placement;
        let key = ExitKey {
            to,
            metres: dist.round().max(1.0) as u32,
            alpha_step,
        };
        if self.exit.last_key != Some(key) {
            render_exit(&mut self.exit.canvas, &self.font, key);
            self.exit.last_key = Some(key);
            self.exit.dirty = true;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "projects up to MARKERS puzzle targets with cached physics occlusion and stereo pullback"
    )]
    fn step_hints(
        &mut self,
        eye_local: Vec3,
        head_fwd_local: Vec3,
        eye_world: Vec3,
        stage_origin: XrPose,
        game: &Game,
        tracked: &TrackedHud,
        physics: Option<&PhysicsWorld>,
        hints_enabled: bool,
    ) {
        let hud = game.hud();
        let mut collected: [Option<(Vec3, &'static str, &'static str)>; MARKERS] = [None; MARKERS];
        if hints_enabled && hud.phase == Phase::Playing && !tracked.bare {
            let mut slots = collected.iter_mut();
            game.play().markers(hud.zone_index, &game.world, |marker| {
                if marker.at.distance(eye_world) <= MARKER_RANGE
                    && let Some(slot) = slots.next()
                {
                    *slot = Some((marker.at, marker.name, marker.note));
                }
            });
        }

        let then = game.hud().viewer == Viewer::Then;
        let gameplay = game.world.zone(hud.zone_index).map(|z| &z.zone.gameplay);
        for (slot, target_opt) in self.hints.iter_mut().zip(collected) {
            let Some((at, raw_name, note)) = target_opt else {
                slot.placement.visible = false;
                continue;
            };
            let dist = eye_world.distance(at);
            let far = ((MARKER_RANGE - dist) / MARKER_FADE).clamp(0.0, 1.0);
            let near = ((dist - MARKER_NEAR) / 1.1).clamp(0.0, 1.0);
            let range_fade = far * near;
            if range_fade <= 0.02 {
                slot.placement.visible = false;
                continue;
            }
            let anchor_world = at + Vec3::Y * 0.10;
            let hit_dist = slot.cache.query(
                physics,
                hud.zone_index,
                eye_world,
                anchor_world,
                self.poll_frame,
            );
            let occ_alpha = if hit_dist.is_some() { 0.58 } else { 1.0 };
            let alpha_step = (range_fade * occ_alpha * ALPHA_STEPS)
                .round()
                .clamp(0.0, ALPHA_STEPS) as u8;
            if alpha_step == 0 {
                slot.placement.visible = false;
                continue;
            }

            let scale = (dist * 0.27).clamp(0.45, 2.35);
            let (base_w, base_h) = (
                HINT_BASE_WIDTH_M * scale,
                HINT_BASE_WIDTH_M * HINT_ASPECT * scale,
            );
            let Some(placement) = place_world_pin(
                eye_local,
                head_fwd_local,
                stage_origin,
                anchor_world + Vec3::Y * (0.48 * base_h),
                [base_w, base_h],
                hit_dist,
            ) else {
                slot.placement.visible = false;
                continue;
            };

            slot.placement = placement;
            let name = gameplay.map_or(raw_name, |gp| gp.called(raw_name, then));
            let key = HintKey {
                name,
                note,
                alpha_step,
            };
            if slot.last_key != Some(key) {
                render_hint(&mut slot.canvas, &self.font, key);
                slot.last_key = Some(key);
                slot.dirty = true;
            }
        }
    }
}

pub(super) fn place_world_pin(
    eye_local: Vec3,
    head_fwd_local: Vec3,
    stage_origin: XrPose,
    center_world: Vec3,
    base_size: [f32; 2],
    hit_dist: Option<f32>,
) -> Option<PinQuadPlacement> {
    let target_local =
        stage_origin.orientation.conjugate() * (center_world - stage_origin.position);
    let rel = target_local - eye_local;
    let local_dist = rel.length();
    if !(0.45..=40.0).contains(&local_dist) {
        return None;
    }
    let dir = rel / local_dist;
    if head_fwd_local.dot(dir) <= 0.14 {
        return None;
    }
    // Pull occluded markers slightly in front of the occluding wall with proportional size scaling
    // so binocular disparity matches the visible foreground wall without double vision.
    let placed_dist = match hit_dist {
        Some(hd) if hd < local_dist => (hd - 0.12).clamp(0.85, local_dist),
        _ => local_dist,
    };
    let ratio = placed_dist / local_dist;
    let placed_local = eye_local + dir * placed_dist;
    let to_eye = eye_local - placed_local;
    let yaw = to_eye.x.atan2(to_eye.z);
    Some(PinQuadPlacement {
        pose: XrPose::new(placed_local, Quat::from_rotation_y(yaw)),
        size_meters: [base_size[0] * ratio, base_size[1] * ratio],
        visible: true,
    })
}

pub(super) fn render_exit(canvas: &mut UiCanvas, font: &UiFont, key: ExitKey) {
    canvas.clear();
    let alpha = f32::from(key.alpha_step) / ALPHA_STEPS;
    let cx = EXIT_PIN_WIDTH_PX as f32 * 0.5;
    let dest = DESTINATIONS[key.to % STOP_COUNT];
    let dist_str = format!("{} m", key.metres);

    canvas.draw_text_centered(font, dest, cx, 32.0, 15.0, 2.2, CREAM, alpha, true);
    canvas.draw_text_centered(
        font,
        &dist_str,
        cx,
        56.0,
        17.5,
        1.0,
        CREAM,
        0.95 * alpha,
        true,
    );

    // Enamel roundel with cream border and downward verdigris chevron (desktop `pins::exit_marker`).
    let ry = 94.0;
    canvas.fill_circle(cx, ry, 20.0, ENAMEL, 0.92 * alpha);
    canvas.stroke_circle(cx, ry, 20.0, 2.4, CREAM, 0.96 * alpha);
    canvas.draw_line([cx - 7.5, ry - 4.0], [cx, ry + 4.5], 2.6, VERDIGRIS, alpha);
    canvas.draw_line([cx, ry + 4.5], [cx + 7.5, ry - 4.0], 2.6, VERDIGRIS, alpha);

    // Vertical brass tick pointing down to the slide/tram mouth.
    canvas.draw_line([cx, 120.0], [cx, 154.0], 2.0, BRASS, 0.88 * alpha);
    canvas.fill_circle(cx, 158.0, 3.2, BRASS, 0.95 * alpha);
}

pub(super) fn render_hint(canvas: &mut UiCanvas, font: &UiFont, key: HintKey) {
    canvas.clear();
    let alpha = f32::from(key.alpha_step) / ALPHA_STEPS;
    let w = HINT_PIN_WIDTH_PX as f32;
    let cx = w * 0.5;
    let name_up = key.name.to_uppercase();
    let name_w = UiCanvas::measure_text(font, &name_up, 14.5, 1.6);
    let note_w = if key.note.is_empty() {
        0.0
    } else {
        UiCanvas::measure_text(font, key.note, 15.0, 0.4) + 22.0
    };
    let plate_w = (name_w + note_w + 32.0).clamp(112.0, w - 16.0);
    let px = cx - 0.5 * plate_w;

    canvas.fill_rounded_rect([px, 12.0, plate_w, 42.0], 6.0, ENAMEL, 0.90 * alpha);
    canvas.stroke_rounded_rect([px, 12.0, plate_w, 42.0], 6.0, 1.4, BRASS, 0.65 * alpha);

    if key.note.is_empty() {
        canvas.draw_text_centered(font, &name_up, cx, 38.0, 14.5, 1.6, CREAM, alpha, false);
    } else {
        let tx = px + 16.0;
        let end_x = canvas.draw_text(font, &name_up, tx, 38.0, 14.5, 1.6, CREAM, alpha, false);
        let div_x = end_x + 11.0;
        canvas.draw_line([div_x, 22.0], [div_x, 44.0], 1.3, BRASS, 0.55 * alpha);
        canvas.draw_text(
            font,
            key.note,
            div_x + 11.0,
            38.0,
            15.0,
            0.4,
            BRASS,
            alpha,
            false,
        );
    }

    // Vertical brass tick down to a brass-rimmed ink target dot (`pins::target_label`).
    canvas.draw_line([cx, 56.0], [cx, 108.0], 1.8, BRASS, 0.85 * alpha);
    canvas.fill_circle(cx, 114.0, 4.0, INK, 0.70 * alpha);
    canvas.stroke_circle(cx, 114.0, 4.0, 1.6, BRASS, alpha);
}
