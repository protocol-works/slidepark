//! Unit tests for [`super::VrHud`], [`super::banner::VrBanner`], and [`super::tracker::VrHudTracker`].

use relic::prelude::*;
use relic_xr::{XrPose, XrStereoViews};
use slidepark::goggles::Viewer;
use slidepark::hud_state::{Chapter, HudState, Phase, Prompt, Turning};
use slidepark::zones::HOUSE;

use super::banner::VrBanner;
use super::canvas::{CREAM, PHOSPHOR_1988, UiCanvas};
use super::pins::{
    EXIT_PIN_HEIGHT_PX, EXIT_PIN_WIDTH_PX, ExitKey, HINT_PIN_HEIGHT_PX, HINT_PIN_WIDTH_PX, HintKey,
    place_world_pin, render_exit, render_hint,
};
use super::tracker::{VrHudTracker, VrStatsSnapshot};
use super::lines::wrap;
use super::{UiFont, VrHud};

#[test]
fn peripheral_hud_sits_below_20_degrees_dips_on_look_down_and_auto_hides_strip() {
    let font = UiFont::try_embedded().expect("embedded font");
    let mut hud_ui = VrHud::new(std::sync::Arc::clone(&font));
    let mut tracker = VrHudTracker::default();
    let mut views = XrStereoViews::default();
    let mut state = HudState {
        phase: Phase::Playing,
        zone_index: 0,
        zone_name: "Observatory",
        objective: "",
        ..HudState::default()
    };

    let tracked = tracker.step(0.1, &state);
    assert!(tracked.show_strip, "strip wakes on initial stop arrival");
    hud_ui.step(0.1, &views, &state, &tracked, 0.0, false);
    assert!(hud_ui.is_visible());
    let horizon_pose = hud_ui.pose();
    // atan2(0.52, 1.35) = 21.07 deg below horizon!
    let angle_deg = (-horizon_pose.position.y).atan2(-horizon_pose.position.z).to_degrees();
    assert!(
        (20.0..=23.0).contains(&angle_deg),
        "expected HUD ~21 deg below horizon, got {angle_deg:.2} deg"
    );
    assert!(hud_ui.take_dirty_pixels().is_some());

    // Unchanged tick performs zero re-renders.
    hud_ui.step(0.016, &views, &state, &tracked, 0.0, false);
    assert!(hud_ui.take_dirty_pixels().is_none());

    // Pitching head down (-32 deg) tucks HUD even lower so floor items stay unobstructed!
    let pitch_down = Quat::from_rotation_x(-0.56);
    views.left.pose.orientation = pitch_down;
    views.right.pose.orientation = pitch_down;
    hud_ui.step(0.016, &views, &state, &tracked, 0.0, false);
    assert!(
        hud_ui.pose().position.y < horizon_pose.position.y - 0.15,
        "expected HUD to dip lower when pitching down: {:?} vs {:?}",
        hud_ui.pose().position,
        horizon_pose.position
    );

    // Advance past STRIP_SECONDS.0 (6.5 s): with no objective/prompt/toast/carrying, HUD hides!
    let mut latest = tracked;
    for _ in 0..70 {
        latest = tracker.step(0.1, &state);
    }
    assert!(!latest.show_strip, "strip must auto-hide after 6.5 s");
    hud_ui.step(0.1, &views, &state, &latest, 0.0, false);
    assert!(!hud_ui.is_visible());

    // Solving a puzzle step re-wakes the strip for 6.5 s!
    state.puzzles[0].done = 1;
    state.puzzles[0].total = 2;
    let woke = tracker.step(0.1, &state);
    assert!(woke.show_strip);
    hud_ui.step(0.1, &views, &state, &woke, 0.0, false);
    assert!(hud_ui.is_visible());
}

#[test]
fn banner_renders_arrival_cards_then_stamp_home_call_and_farewell_end_card() {
    let font = UiFont::try_embedded().expect("embedded font");
    let mut banner = VrBanner::new(font);
    let mut tracker = VrHudTracker::default();
    let views = XrStereoViews::default();

    // 1. Underground arrival card (zone 4 = Landing Hall, crooked pasted slip) after 0.6 s delay.
    let mut state = HudState {
        phase: Phase::Playing,
        zone_index: 4,
        chapter: Chapter::Astray,
        depth: 1,
        ..HudState::default()
    };
    let t0 = tracker.step(0.1, &state);
    assert!(t0.card.is_none(), "arrival card waits 0.6 s");
    banner.step(0.1, &views, &state, &t0, None, false);
    assert!(!banner.is_visible());

    let t1 = tracker.step(0.8, &state);
    assert!(t1.card.is_some(), "arrival card active at 0.9 s");
    banner.step(0.1, &views, &state, &t1, None, false);
    assert!(banner.is_visible());
    assert!(banner.take_dirty_pixels().is_some());

    // Advance past 6.1 s: arrival card clears and banner becomes completely invisible (`visible=false`).
    let mut t_clear = t1;
    for _ in 0..60 {
        t_clear = tracker.step(0.1, &state);
    }
    assert!(t_clear.card.is_none());
    banner.step(0.1, &views, &state, &t_clear, None, false);
    assert!(!banner.is_visible());

    // 2. Putting on 1988 goggles wakes upper-right phosphor stamp (`THEN ▶ / SUN 14 AUG 1988`).
    state.viewer = Viewer::Then;
    let t_then = tracker.step(0.1, &state);
    banner.step(0.1, &views, &state, &t_then, None, false);
    assert!(banner.is_visible());
    assert!(
        banner.pose().position.y > 0.20,
        "corner-only 1988 stamp sits high in upper periphery"
    );

    // 3. Chapter::Home with goggles off shows "PUT THE GOGGLES ON" once arrival card clears.
    state.zone_index = 1;
    state.chapter = Chapter::Home;
    state.viewer = Viewer::Now;
    let mut t_home = tracker.step(0.1, &state);
    for _ in 0..70 {
        t_home = tracker.step(0.1, &state);
    }
    assert!(t_home.card.is_none());
    banner.step(0.1, &views, &state, &t_home, None, false);
    assert!(banner.is_visible());

    // 4. Chapter::Farewell shows "SEASON 1989 / THANK YOU FOR YOUR VISIT" even when `hud.bare` is true!
    state.chapter = Chapter::Farewell;
    state.bare = true;
    let _ = tracker.step(0.1, &state);
    let t_farewell = tracker.step(0.8, &state);
    assert!(t_farewell.bare);
    assert!(matches!(t_farewell.card, Some((_, Chapter::Farewell, _))));
    banner.step(
        0.1,
        &views,
        &state,
        &t_farewell,
        Some(VrStatsSnapshot::default()),
        false,
    );
    assert!(banner.is_visible());
    assert!(banner.take_dirty_pixels().is_some());
}

#[test]
fn hud_shows_wheel_guide_carried_item_and_stacked_toasts_simultaneously() {
    let font = UiFont::try_embedded().expect("embedded font");
    let mut hud_ui = VrHud::new(font);
    let mut tracker = VrHudTracker::default();
    let views = XrStereoViews::default();
    let mut state = HudState {
        phase: Phase::Playing,
        zone_index: 0,
        objective: "Open the slide",
        carrying: Some("handwheel"),
        prompt: Some(Prompt {
            verb: "Turn",
            object: "supply valve",
            available: true,
            reason: "",
            hold: 0.45,
            wheel: Some(Turning {
                hand: Some(1.2),
                way: -std::f32::consts::PI,
            }),
        }),
        ..HudState::default()
    };
    state.push_toast("Handwheel fitted");
    state.age_toasts(0.3);

    let tracked = tracker.step(0.1, &state);
    hud_ui.step(0.1, &views, &state, &tracked, 0.0, false);
    assert!(hud_ui.is_visible());
    assert!(hud_ui.take_dirty_pixels().is_some());
}

#[test]
fn embedded_font_renders_real_sdf_letterforms_with_hollow_counters_and_zero_files() {
    let font = UiFont::try_embedded().expect("embedded Inter-SemiBold.ttf");
    assert_eq!(font.omitted_glyphs(), 0, "every baked glyph must fit");

    // Render onto a completely blank canvas (no background rect!) without `Files` so any
    // non-zero alpha pixel comes strictly from rendered SDF glyph strokes.
    let mut canvas = UiCanvas::new(200, 96);
    let o_w = UiCanvas::measure_text(&font, "O", 56.0, 0.0);
    canvas.draw_text(&font, "O   I", 16.0, 72.0, 56.0, 0.0, CREAM, 1.0, false);

    let alpha_at = |px: u32, py: u32| -> u8 { canvas.pixels()[((py * 200 + px) * 4 + 3) as usize] };

    // Scan horizontal midline of 'O' (~y = 52): must hit left stroke (> 200), drop to 0 in the
    // hollow interior counter of 'O' (impossible for a tofu rectangle!), hit right stroke (> 200),
    // drop to 0 across the space gap, and hit the stem of 'I' (> 200).
    let mid_y = 52_u32;
    let o_mid_x = (16.0 + 0.5 * o_w).round() as u32;
    assert_eq!(
        alpha_at(o_mid_x, mid_y),
        0,
        "interior counter of 'O' must be transparent (not a solid tofu block)"
    );
    let left_stroke = (16..o_mid_x).map(|x| alpha_at(x, mid_y)).max().unwrap_or(0);
    let right_stroke = ((o_mid_x + 1)..(16 + o_w.ceil() as u32 + 4))
        .map(|x| alpha_at(x, mid_y))
        .max()
        .unwrap_or(0);
    assert!(left_stroke > 200, "expected left stroke of 'O', got {left_stroke}");
    assert!(right_stroke > 200, "expected right stroke of 'O', got {right_stroke}");

    let space_x = 16 + o_w.ceil() as u32 + 14;
    assert_eq!(alpha_at(space_x, mid_y), 0, "inter-word space must be empty");
    let i_stroke = ((space_x + 4)..195)
        .map(|x| alpha_at(x, mid_y))
        .max()
        .unwrap_or(0);
    assert!(i_stroke > 200, "expected stem of 'I', got {i_stroke}");

    // Also verify "THEN ▶" play triangle renders opaque pixels on a blank canvas.
    canvas.clear();
    canvas.draw_text(&font, "▶", 20.0, 60.0, 36.0, 0.0, PHOSPHOR_1988, 1.0, false);
    assert!(
        canvas.pixels().iter().skip(3).step_by(4).any(|&a| a > 200),
        "play triangle ▶ must draw opaque pixels"
    );
}

#[test]
fn world_pins_billboard_cull_behind_head_and_pull_back_preserving_angular_size() {
    let eye = Vec3::new(0.0, 1.65, 0.0);
    let fwd = Vec3::NEG_Z;
    let origin = XrPose::IDENTITY;

    assert!(
        place_world_pin(
            eye,
            fwd,
            origin,
            Vec3::new(0.0, 1.65, 4.0),
            [0.44, 0.20],
            None,
        )
        .is_none()
    );

    let unocc = place_world_pin(
        eye,
        fwd,
        origin,
        Vec3::new(0.0, 1.65, -6.0),
        [0.60, 0.24],
        None,
    )
    .expect("unoccluded pin");
    assert!(unocc.visible);
    assert!((unocc.pose.position.z + 6.0).abs() < 1e-4);
    assert!(((unocc.pose.orientation * Vec3::Z) - Vec3::Z).length() < 1e-4);

    let occ = place_world_pin(
        eye,
        fwd,
        origin,
        Vec3::new(0.0, 1.65, -6.0),
        [0.60, 0.24],
        Some(2.12),
    )
    .expect("occluded pin");
    assert!((occ.pose.position.z + 2.0).abs() < 1e-4);
    assert!((occ.size_meters[0] - 0.20).abs() < 1e-4);
    assert!((occ.size_meters[1] - 0.08).abs() < 1e-4);

    let font = UiFont::try_embedded().expect("embedded font");
    let mut exit_cv = UiCanvas::new(EXIT_PIN_WIDTH_PX, EXIT_PIN_HEIGHT_PX);
    render_exit(
        &mut exit_cv,
        &font,
        ExitKey {
            to: 1,
            metres: 12,
            alpha_step: 16,
        },
    );
    assert!(exit_cv.pixels().iter().skip(3).step_by(4).any(|&a| a > 220));

    let mut hint_cv = UiCanvas::new(HINT_PIN_WIDTH_PX, HINT_PIN_HEIGHT_PX);
    render_hint(
        &mut hint_cv,
        &font,
        HintKey {
            name: "handwheel",
            note: "Pick up",
            alpha_step: 16,
        },
    );
    assert!(hint_cv.pixels().iter().skip(3).step_by(4).any(|&a| a > 220));
}

/// The third lap, on foot in the picture house of 1936 with two reels back.
fn summer() -> HudState {
    HudState {
        phase: Phase::Playing,
        zone_index: HOUSE,
        chapter: Chapter::Summer,
        depth: 2,
        viewer: Viewer::Film,
        ..HudState::default()
    }
}

#[test]
fn nothing_hangs_before_the_eyes_on_a_slide_of_1936() {
    let font = UiFont::try_embedded().expect("embedded font");
    let mut hud = VrHud::new(std::sync::Arc::clone(&font));
    let mut banner = VrBanner::new(font);
    let mut tracker = VrHudTracker::default();
    let views = XrStereoViews::default();
    let mut state = summer();
    for (phase, shows) in [(Phase::Playing, true), (Phase::Riding, false)] {
        state.phase = phase;
        for _ in 0..200 {
            let tracked = tracker.step(0.05, &state);
            hud.step(0.05, &views, &state, &tracked, 0.4, false);
            banner.step(0.05, &views, &state, &tracked, None, false);
            if !shows {
                assert!(!hud.is_visible(), "the strip is up on a ride");
                assert!(!banner.is_visible(), "the stamp is up on a ride");
            }
        }
        assert_eq!(banner.is_visible(), shows, "the stamp of 1936 in {phase:?}");
    }
}

#[test]
fn a_reel_that_was_brought_back_wakes_the_strip() {
    let mut tracker = VrHudTracker::default();
    let mut state = summer();
    assert!(tracker.step(0.1, &state).show_strip);
    for _ in 0..80 {
        tracker.step(0.1, &state);
    }
    assert!(!tracker.step(0.1, &state).show_strip);
    state.depth = 3;
    assert!(tracker.step(0.1, &state).show_strip);
}

#[test]
fn a_long_line_goes_on_in_a_second_one() {
    let font = UiFont::try_embedded().expect("embedded font");
    let long = "The ball still has its colour in 1936. Touch the sandbags with it, and they fall down \
                as heavy as real sandbags do here";
    let width = |text: &str| UiCanvas::measure_text(&font, text, 15.5, 0.4);
    let lines = wrap(&font, long, 15.5, 0.4, 620.0);
    assert!(lines.iter().all(|line| width(line) <= 620.0), "{lines:?}");
    assert_eq!(lines.join(" "), long);
    assert_eq!(wrap(&font, "short", 15.5, 0.4, 620.0), ["short", ""]);
}
