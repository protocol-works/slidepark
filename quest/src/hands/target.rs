//! Proximity/distance hover targeting, socket matching, and target activation for [`super::VrHands`].

use relic::physics::PhysicsWorld;
use relic::prelude::*;
use relic_xr::{XrHand, XrPose};
use slidepark::game::Game;
use slidepark::interact::spec::{Gameplay, Pose3};

use super::grasp::{flashlight_grasp_pose, grasp_pose_for};
use super::slot::{FeedbackCue, HoverHint};
use super::{GrabButton, HandState, HapticQueue, VrTarget};
use crate::toolbelt::{TORCH_GRAB_RADIUS, Toolbelt};

/// Proximity grab sphere radius around each hand's grip pose (metres).
const PROXIMITY_RADIUS: f32 = 0.16;
/// Maximum distance-grab aim-ray reach (metres).
const DISTANCE_REACH: f32 = 3.5;
/// Extra cone assist padding (metres) for aim-ray distance targeting.
const DISTANCE_CONE_PADDING: f32 = 0.14;
/// Extra radius beyond a socket's focus radius for snapping a held item on release (metres).
pub(super) const SOCKET_SNAP_MARGIN: f32 = 0.20;
/// Float-in duration for proximity grabs (seconds).
const PROXIMITY_PULL_SECONDS: f32 = 0.16;
/// Float-in duration for distance grabs (seconds).
const DISTANCE_PULL_SECONDS: f32 = 0.24;

#[expect(
    clippy::too_many_arguments,
    reason = "target activation transitions hand state across items, fixtures, exits, and toolbelt"
)]
pub(super) fn activate_target(
    hand: XrHand,
    target: VrTarget,
    button: GrabButton,
    is_distance: bool,
    grip: Pose3,
    head_eye: Vec3,
    zone: usize,
    game: &mut Game,
    toolbelt: &mut Toolbelt,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    match target {
        VrTarget::Flashlight => {
            if toolbelt.is_grabbable() {
                let pickup_from = toolbelt.pose();
                toolbelt.grab(hand);
                let grasp = flashlight_grasp_pose().for_hand(hand);
                haptics.push(hand, 0.28, 0.025, 130.0);
                (
                    HandState::HoldingFlashlight {
                        pickup_from,
                        grasp,
                        pull_t: 0.0,
                        pull_duration: PROXIMITY_PULL_SECONDS,
                        caught: false,
                        button,
                    },
                    None,
                )
            } else {
                (HandState::Empty, None)
            }
        }
        VrTarget::Item(item) => {
            if let Some(why) = game
                .play()
                .vr_item_withheld(zone, &game.world, item, head_eye)
            {
                let cue = item_focus(zone, item, game)
                    .map(|(pos, r)| FeedbackCue::blocked(pos, r));
                game.play_mut().hud_mut().push_toast(why);
                haptics.push(hand, 0.18, 0.05, 60.0);
                return (HandState::Empty, cue);
            }
            let Some(pickup_from) = game.play_mut().vr_pick_up(zone, item) else {
                return (HandState::Empty, None);
            };
            let item_name = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.items.get(item))
                .map_or("", |def| def.name);
            let grasp = grasp_pose_for(item_name).for_hand(hand);
            let pull_duration = if is_distance {
                DISTANCE_PULL_SECONDS
            } else {
                PROXIMITY_PULL_SECONDS
            };
            let _ = grip;
            haptics.push(hand, 0.28, 0.025, 130.0);
            (
                HandState::HoldingItem {
                    item,
                    pickup_from,
                    grasp,
                    pull_t: 0.0,
                    pull_duration,
                    caught: false,
                    button,
                },
                None,
            )
        }
        VrTarget::Fixture(fixture) => {
            let Some(def) = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.fixtures.get(fixture))
                .cloned()
            else {
                return (HandState::Empty, None);
            };
            let halo_r = def.radius.clamp(0.09, 0.28);
            if let Some(why) = game.play().vr_step_blocked(zone, &game.world, def.step) {
                game.play_mut().hud_mut().push_toast(why);
                haptics.push(hand, 0.18, 0.05, 60.0);
                return (
                    HandState::Empty,
                    Some(FeedbackCue::blocked(def.focus, halo_r)),
                );
            }
            if def.hold <= 0.0 {
                let (play, world) = game.split_mut();
                let cue = if play.vr_complete_fixture(zone, world, fixture) {
                    haptics.push(hand, 0.55, 0.06, 80.0);
                    Some(FeedbackCue::success(def.focus, halo_r))
                } else {
                    None
                };
                (HandState::Empty, cue)
            } else {
                let worked = game.play().vr_fixture_worked(zone, fixture);
                let held = (worked * def.hold).clamp(0.0, def.hold);
                let last_tick = (worked * 8.0) as u32;
                haptics.push(hand, 0.3, 0.03, 100.0);
                (
                    HandState::OperatingFixture {
                        fixture,
                        held,
                        duration: def.hold,
                        last_tick,
                        button,
                    },
                    None,
                )
            }
        }
        VrTarget::Toy(toy) => {
            let focus = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.toys.get(toy))
                .map(|t| (t.focus, t.radius.clamp(0.07, 0.24)));
            let (play, world) = game.split_mut();
            let cue = if play.vr_use_toy(zone, world, toy) {
                haptics.push(hand, 0.36, 0.035, 125.0);
                focus.map(|(pos, r)| FeedbackCue::success(pos, r))
            } else {
                None
            };
            (HandState::Empty, cue)
        }
        VrTarget::Goggles => {
            let focus = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.gameplay.goggles.as_ref())
                .map(|g| (g.focus, g.radius.clamp(0.09, 0.22)));
            game.play_mut().vr_request_find_goggles();
            haptics.push(hand, 0.55, 0.06, 95.0);
            (
                HandState::Empty,
                focus.map(|(pos, r)| FeedbackCue::success(pos, r)),
            )
        }
        VrTarget::Exit(exit) => {
            let mouth = game
                .world
                .zone(zone)
                .and_then(|z| z.zone.exits.get(exit))
                .map(|e| e.mouth);
            if game.play().vr_can_ride(zone, &game.world) {
                game.play_mut().vr_request_exit(exit);
                haptics.push(hand, 0.5, 0.06, 90.0);
                (
                    HandState::Empty,
                    mouth.map(|pos| FeedbackCue::success(pos, 0.28)),
                )
            } else {
                if let Some(locked) = game
                    .world
                    .zone(zone)
                    .map(|z| z.zone.gameplay.puzzle.locked)
                {
                    game.play_mut().hud_mut().push_toast(locked);
                    haptics.push(hand, 0.18, 0.05, 60.0);
                }
                (
                    HandState::Empty,
                    mouth.map(|pos| FeedbackCue::blocked(pos, 0.28)),
                )
            }
        }
    }
}

pub(super) fn target_hover_hint(
    zone: usize,
    target: VrTarget,
    head_eye: Vec3,
    game: &Game,
) -> Option<HoverHint> {
    const GOLD: [f32; 3] = [1.0, 0.80, 0.40];
    const AMBER: [f32; 3] = [0.94, 0.42, 0.22];
    const VERDIGRIS: [f32; 3] = [0.52, 0.94, 0.74];

    let loaded = game.world.zone(zone)?;
    let gameplay = &loaded.zone.gameplay;
    let play = game.play();
    match target {
        VrTarget::Flashlight => None,
        VrTarget::Item(item) => {
            let (position, radius) = item_focus(zone, item, game)?;
            let blocked = play
                .vr_item_withheld(zone, &game.world, item, head_eye)
                .is_some();
            Some(HoverHint {
                position,
                radius,
                tint: if blocked { AMBER } else { GOLD },
            })
        }
        VrTarget::Fixture(fixture) => {
            let def = gameplay.fixtures.get(fixture)?;
            let blocked = play
                .vr_step_blocked(zone, &game.world, def.step)
                .is_some();
            Some(HoverHint {
                position: def.focus,
                radius: def.radius.clamp(0.09, 0.28),
                tint: if blocked { AMBER } else { GOLD },
            })
        }
        VrTarget::Toy(toy) => {
            let def = gameplay.toys.get(toy)?;
            Some(HoverHint {
                position: def.focus,
                radius: def.radius.clamp(0.07, 0.24),
                tint: GOLD,
            })
        }
        VrTarget::Goggles => {
            let found = gameplay.goggles.as_ref()?;
            Some(HoverHint {
                position: found.focus,
                radius: found.radius.clamp(0.09, 0.22),
                tint: GOLD,
            })
        }
        VrTarget::Exit(exit) => {
            let mouth = loaded.zone.exits.get(exit)?.mouth;
            let open = play.vr_can_ride(zone, &game.world);
            Some(HoverHint {
                position: mouth,
                radius: 0.28,
                tint: if open { VERDIGRIS } else { AMBER },
            })
        }
    }
}

fn item_focus(zone: usize, item: usize, game: &Game) -> Option<(Vec3, f32)> {
    let def = game.world.zone(zone)?.zone.gameplay.items.get(item)?;
    let state = game.play().vr_items(zone)?.get(item)?;
    let radius = def.half.length().clamp(0.08, 0.26);
    Some((state.pose.position, radius))
}

pub(super) fn find_hover(
    zone: usize,
    grip: Pose3,
    aim: XrPose,
    game: &Game,
    toolbelt: &Toolbelt,
) -> HandState {
    let Some(loaded) = game.world.zone(zone) else {
        return HandState::Empty;
    };
    let gameplay = &loaded.zone.gameplay;
    let physics = &loaded.physics;
    let play = game.play();

    // 1. Proximity grab takes priority over distance grab.
    let mut best_prox = (f32::INFINITY, None);
    if toolbelt.is_grabbable() {
        let d = grip.position.distance(toolbelt.pose().position);
        if d <= TORCH_GRAB_RADIUS && d < best_prox.0 {
            best_prox = (d, Some(VrTarget::Flashlight));
        }
    }
    if let Some(items) = play.vr_items(zone) {
        for (idx, (state, def)) in items.iter().zip(&gameplay.items).enumerate() {
            if !play.vr_item_is_loose(zone, idx) {
                continue;
            }
            let r = def.half.length().clamp(0.08, 0.28) + PROXIMITY_RADIUS;
            let d = grip.position.distance(state.pose.position);
            if d <= r && d < best_prox.0 {
                best_prox = (d, Some(VrTarget::Item(idx)));
            }
        }
    }
    for (idx, fixture) in gameplay.fixtures.iter().enumerate() {
        if play.vr_is_step_done(zone, fixture.step) {
            continue;
        }
        let r = fixture.radius + PROXIMITY_RADIUS;
        let d = grip.position.distance(fixture.focus);
        if d <= r && d < best_prox.0 {
            best_prox = (d, Some(VrTarget::Fixture(idx)));
        }
    }
    for (idx, toy) in gameplay.toys.iter().enumerate() {
        let r = toy.radius + PROXIMITY_RADIUS;
        let d = grip.position.distance(toy.focus);
        if d <= r && d < best_prox.0 {
            best_prox = (d, Some(VrTarget::Toy(idx)));
        }
    }
    if play.vr_goggles_waiting(zone, &game.world)
        && let Some(found) = &gameplay.goggles
    {
        let r = found.radius + PROXIMITY_RADIUS;
        let d = grip.position.distance(found.focus);
        if d <= r && d < best_prox.0 {
            best_prox = (d, Some(VrTarget::Goggles));
        }
    }
    if play.vr_can_ride(zone, &game.world) && best_prox.1.is_none() {
        for (idx, exit) in loaded.zone.exits.iter().enumerate() {
            let d = grip.position.distance(exit.mouth);
            if d <= exit.interact_radius * 0.75 && d < best_prox.0 {
                best_prox = (d, Some(VrTarget::Exit(idx)));
            }
        }
    }
    if let Some(target) = best_prox.1 {
        return HandState::HoverProximity { target };
    }

    // 2. Aim-ray distance grab (up to DISTANCE_REACH with cone assist + occlusion check).
    let origin = aim.position;
    let dir = (aim.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
    let mut best_dist = (f32::INFINITY, None, Vec3::ZERO);
    let mut consider_ray = |target: VrTarget, centre: Vec3, radius: f32| {
        if let Some((score, hit)) = ray_cone_hit(origin, dir, centre, radius, physics)
            && score < best_dist.0
        {
            best_dist = (score, Some(target), hit);
        }
    };
    if let Some(items) = play.vr_items(zone) {
        for (idx, (state, def)) in items.iter().zip(&gameplay.items).enumerate() {
            if !play.vr_item_is_loose(zone, idx) {
                continue;
            }
            let r = (def.half.length() * 0.95).max(0.18) + DISTANCE_CONE_PADDING;
            consider_ray(VrTarget::Item(idx), state.pose.position, r);
        }
    }
    for (idx, fixture) in gameplay.fixtures.iter().enumerate() {
        if !play.vr_is_step_done(zone, fixture.step) {
            consider_ray(
                VrTarget::Fixture(idx),
                fixture.focus,
                fixture.radius + DISTANCE_CONE_PADDING,
            );
        }
    }
    for (idx, toy) in gameplay.toys.iter().enumerate() {
        consider_ray(
            VrTarget::Toy(idx),
            toy.focus,
            toy.radius + DISTANCE_CONE_PADDING,
        );
    }
    if play.vr_goggles_waiting(zone, &game.world)
        && let Some(found) = &gameplay.goggles
    {
        consider_ray(
            VrTarget::Goggles,
            found.focus,
            found.radius + DISTANCE_CONE_PADDING,
        );
    }
    if let Some(target) = best_dist.1 {
        HandState::HoverDistance {
            target,
            hit: best_dist.2,
        }
    } else {
        HandState::Empty
    }
}

fn ray_cone_hit(
    origin: Vec3,
    dir: Vec3,
    centre: Vec3,
    radius: f32,
    physics: &PhysicsWorld,
) -> Option<(f32, Vec3)> {
    let to = centre - origin;
    let dist = to.length();
    let along = to.dot(dir);
    if along <= 0.12 || dist - radius > DISTANCE_REACH {
        return None;
    }
    let off = (to - dir * along).length();
    if off > radius {
        return None;
    }
    let clear = dist - radius - 0.05;
    if clear > 0.0 && physics.raycast(&Ray::new(origin, to), clear, None).is_some() {
        return None;
    }
    let score = off / radius.max(1e-3) + along * 0.08;
    Some((score, centre))
}

pub(super) fn find_matching_socket(zone: usize, item: usize, pos: Vec3, game: &Game) -> Option<usize> {
    let gameplay: &Gameplay = &game.world.zone(zone)?.zone.gameplay;
    let play = game.play();
    gameplay
        .sockets
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s.accepts.contains(&item)
                && !play.vr_is_step_done(zone, s.step)
                && play.vr_step_blocked(zone, &game.world, s.step).is_none()
        })
        .find_map(|(idx, s)| {
            (pos.distance(s.focus) <= s.radius + SOCKET_SNAP_MARGIN).then_some(idx)
        })
}

pub(super) fn pose_of(pose: XrPose) -> Pose3 {
    Pose3::new(pose.position, pose.orientation)
}
