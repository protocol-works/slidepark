//! Proximity/distance hover targeting, socket matching, and target activation for [`super::VrHands`].

use relic::physics::PhysicsWorld;
use relic::prelude::*;
use relic_xr::{XrHand, XrPose};
use slidepark::game::Game;
use slidepark::interact::spec::{Gameplay, Pose3};
use slidepark::zones::DEPOT;

use super::attach::{activate_fixture_direct, activate_toy_direct};
use super::flick::{enter_distance_lock, palm_world_pos};
use super::grasp::{flashlight_grasp_pose, grasp_pose_for, grasp_pose_of};
use super::slot::{FeedbackCue, HoverHint};
use super::{GrabButton, HandState, HapticQueue, VrTarget};
use crate::toolbelt::{TORCH_GRAB_RADIUS, Toolbelt};

/// Natural direct-reach radius (`m`) around the gloved palm/finger-tunnel centre (`<= 0.34 m` for
/// compact objects; large props get at most `+0.12 m` surface radius allowance so nothing can be
/// direct-snatched from half a metre away).
pub(super) const DIRECT_REACH_RADIUS: f32 = 0.30;
/// Maximum distance-flick aim-ray reach (`m`) for loose graspable items and goggles.
pub(super) const DISTANCE_REACH: f32 = 2.15;
/// Extra cone assist padding (`m`) for aim-ray distance lock targeting.
pub(super) const DISTANCE_CONE_PADDING: f32 = 0.10;
/// Extra radius beyond a socket's focus radius for snapping a held item on release (`m`).
pub(super) const SOCKET_SNAP_MARGIN: f32 = 0.20;
/// Short snap-into-palm duration (`s`) for direct proximity grabs.
const PROXIMITY_PULL_SECONDS: f32 = 0.14;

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
    aim_origin: Vec3,
    head_eye: Vec3,
    zone: usize,
    game: &mut Game,
    toolbelt: &mut Toolbelt,
    haptics: &mut HapticQueue,
) -> (HandState, Option<FeedbackCue>) {
    let _ = head_eye;
    if is_distance {
        return enter_distance_lock(hand, target, button, aim_origin, zone, game, haptics);
    }

    let player_eye = game.player().eye();
    let palm = palm_world_pos(hand, grip);

    match target {
        VrTarget::Flashlight => {
            if toolbelt.is_grabbable() {
                let pickup_from = toolbelt.pose();
                toolbelt.grab(hand);
                toolbelt.set_held_pose(hand, pickup_from);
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
            let in_envelope = game
                .world
                .zone(zone)
                .and_then(|loaded| {
                    let def = loaded.zone.gameplay.items.get(item)?;
                    let st = game.play().vr_items(zone)?.get(item)?;
                    Some(within_puzzle_envelope(
                        player_eye,
                        palm,
                        st.pose.position,
                        desktop_item_pick_radius(def.half),
                        &loaded.physics,
                    ))
                })
                .unwrap_or(false);
            if !in_envelope {
                return (HandState::Empty, None);
            }
            if let Some(why) = game
                .play()
                .vr_item_withheld(zone, &game.world, item, player_eye)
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
            let grasp = (game.world.zone(zone))
                .and_then(|z| z.zone.gameplay.items.get(item))
                .map_or_else(|| grasp_pose_for(""), grasp_pose_of)
                .for_hand(hand);
            haptics.push(hand, 0.28, 0.025, 130.0);
            (
                HandState::HoldingItem {
                    item,
                    pickup_from,
                    grasp,
                    pull_t: 0.0,
                    pull_duration: PROXIMITY_PULL_SECONDS,
                    caught: false,
                    button,
                },
                None,
            )
        }
        VrTarget::Fixture(fixture) => {
            activate_fixture_direct(hand, fixture, button, grip, zone, game, haptics)
        }
        VrTarget::Toy(toy) => activate_toy_direct(hand, toy, button, grip, zone, game, haptics),
        VrTarget::Goggles => {
            let Some((focus_pos, focus_r, hint_r)) = game
                .world
                .zone(zone)
                .and_then(|loaded| {
                    let g = loaded.zone.gameplay.goggles.as_ref()?;
                    within_puzzle_envelope(player_eye, palm, g.focus, g.radius, &loaded.physics)
                        .then_some((g.focus, g.radius, g.radius.clamp(0.09, 0.22)))
                })
            else {
                return (HandState::Empty, None);
            };
            let _ = focus_r;
            game.play_mut().vr_request_find_goggles();
            haptics.push(hand, 0.55, 0.06, 95.0);
            (HandState::Empty, Some(FeedbackCue::success(focus_pos, hint_r)))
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
            let _ = head_eye;
            let (position, radius) = item_focus(zone, item, game)?;
            let blocked = play
                .vr_item_withheld(zone, &game.world, item, game.player().eye())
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

/// Canonical desktop item selection radius (`src/interact/aim.rs:94`).
pub(super) fn desktop_item_pick_radius(half: Vec3) -> f32 {
    (half.length() * 0.9).max(0.20)
}

/// Enforces Slidepark's canonical `game.player().eye()` puzzle-reach envelope (`<= 2.20 m`) plus
/// dual unoccluded collider line-of-sight (`player_eye -> centre` AND `hand_origin -> centre`).
///
/// Checking `game.player().eye()` alongside the hand prevents overhead controller extension while
/// jumping, roomscale drift outside the collided player capsule, or reaching a controller through
/// bars, glass, grates, or locked gates from bypassing puzzle barriers.
pub(super) fn within_puzzle_envelope(
    player_eye: Vec3,
    hand_origin: Vec3,
    centre: Vec3,
    desktop_pick_r: f32,
    physics: &PhysicsWorld,
) -> bool {
    let to_from_eye = centre - player_eye;
    let eye_dist = to_from_eye.length();
    if eye_dist - desktop_pick_r > slidepark::interact::carry::REACH {
        return false;
    }
    let eye_clear = eye_dist - desktop_pick_r - 0.05;
    if eye_clear > 0.0
        && physics
            .raycast(&Ray::new(player_eye, to_from_eye), eye_clear, None)
            .is_some()
    {
        return false;
    }
    hand_los_clear(player_eye, hand_origin, centre, desktop_pick_r + 0.05, physics)
}

fn hand_los_clear(
    player_eye: Vec3,
    hand_origin: Vec3,
    centre: Vec3,
    margin: f32,
    physics: &PhysicsWorld,
) -> bool {
    let to_from_hand = centre - hand_origin;
    let hand_dist = to_from_hand.length();
    let hand_clear = hand_dist - margin;
    if hand_clear <= 0.0
        || physics
            .raycast(&Ray::new(hand_origin, to_from_hand), hand_clear, None)
            .is_none()
    {
        return true;
    }
    // Waist-high balcony/deck railings (e.g. Phase Two's sun-deck rail when aiming at the berthed
    // whale pallet): if the controller is held below eye level on the player's own side of all
    // colliders (`player_eye -> hand_origin` clear) and raising vertically to just below eye level
    // at the hand's `(x, z)` clears the low railing, allow aiming over the rail.
    if hand_origin.y + 0.08 < player_eye.y {
        let eye_to_hand = hand_origin - player_eye;
        let eh_dist = eye_to_hand.length();
        if eh_dist > 1e-3
            && physics
                .raycast(&Ray::new(player_eye, eye_to_hand), eh_dist, None)
                .is_none()
        {
            let over_rail = hand_origin.with_y(player_eye.y - 0.12);
            let to_over = centre - over_rail;
            let over_clear = to_over.length() - margin;
            if over_clear <= 0.0
                || physics
                    .raycast(&Ray::new(over_rail, to_over), over_clear, None)
                    .is_none()
            {
                return true;
            }
        }
    }
    false
}

/// Mechanism envelope check for fixed `Fixture`s and `Toy`s: accepts unoccluded reach to either
/// the authored `focus` or the live rim/handle `contact` point so adjacent socket colliders (such
/// as Phase Two's filled pipe gap next to its draw-clamp handwheel) cannot self-occlude a wheel
/// rim or open locker door handle in plain view.
pub(super) fn within_mechanism_envelope(
    player_eye: Vec3,
    hand_origin: Vec3,
    focus: Vec3,
    contact: Vec3,
    pick_r: f32,
    physics: &PhysicsWorld,
) -> bool {
    within_puzzle_envelope(player_eye, hand_origin, focus, pick_r, physics)
        || (contact != focus
            && within_puzzle_envelope(player_eye, hand_origin, contact, pick_r, physics))
}

pub(super) fn find_hover(
    hand: XrHand,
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
    let player_eye = game.player().eye();
    let palm = palm_world_pos(hand, grip);

    // 1. Direct natural palm reach (`<= 0.34 m` around palm centre) takes priority over distance lock.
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
            // Cap large-prop surface allowance strictly so big props still require direct palm reach.
            let surface_pad = def.half.min_element().clamp(0.02, 0.12);
            let max_d = (DIRECT_REACH_RADIUS + surface_pad).min(0.42);
            let d = palm.distance(state.pose.position);
            if d <= max_d
                && d < best_prox.0
                && within_puzzle_envelope(
                    player_eye,
                    palm,
                    state.pose.position,
                    desktop_item_pick_radius(def.half),
                    physics,
                )
            {
                best_prox = (d, Some(VrTarget::Item(idx)));
            }
        }
    }
    for (idx, fixture) in gameplay.fixtures.iter().enumerate() {
        if play.vr_is_step_done(zone, fixture.step) || !play.vr_has_fixture(zone, idx) {
            continue;
        }
        let contact = play
            .vr_fixture_mechanism(zone, &game.world, idx)
            .map_or(fixture.focus, |m| m.nearest_contact_point(palm));
        let d = palm.distance(contact);
        if d <= 0.33
            && d < best_prox.0
            && within_mechanism_envelope(
                player_eye,
                palm,
                fixture.focus,
                contact,
                fixture.radius,
                physics,
            )
        {
            best_prox = (d, Some(VrTarget::Fixture(idx)));
        }
    }
    for (idx, toy) in gameplay.toys.iter().enumerate() {
        if !play.vr_has_toy(zone, idx) {
            continue;
        }
        let contact = play
            .vr_toy_mechanism(zone, &game.world, idx)
            .map_or(toy.focus, |m| m.nearest_contact_point(palm));
        let d = palm.distance(contact);
        if d <= 0.32
            && d < best_prox.0
            && within_mechanism_envelope(player_eye, palm, toy.focus, contact, toy.radius, physics)
        {
            best_prox = (d, Some(VrTarget::Toy(idx)));
        }
    }
    if play.vr_goggles_waiting(zone, &game.world)
        && let Some(found) = &gameplay.goggles
    {
        let d = palm.distance(found.focus);
        if d <= 0.34
            && d < best_prox.0
            && within_puzzle_envelope(player_eye, palm, found.focus, found.radius, physics)
        {
            best_prox = (d, Some(VrTarget::Goggles));
        }
    }
    if play.vr_can_ride(zone, &game.world) && best_prox.1.is_none() {
        for (idx, exit) in loaded.zone.exits.iter().enumerate() {
            let d = palm.distance(exit.mouth);
            if d <= (exit.interact_radius * 0.55).min(0.55) && d < best_prox.0 {
                best_prox = (d, Some(VrTarget::Exit(idx)));
            }
        }
    }
    if let Some(target) = best_prox.1 {
        return HandState::HoverProximity { target };
    }

    // 2. Gravity-glove distance aim ray (`0.34..=2.15 m`, bounded by `player.eye()`'s `2.20 m`
    // puzzle-reach & dual-LOS envelope): ONLY graspable loose `Item`s and waiting `Goggles`,
    // and in the rooms of the film also `Fixture`s and `Toy`s.
    let origin = aim.position;
    let dir = (aim.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
    let mut best_dist = (f32::INFINITY, None, Vec3::ZERO);
    let mut consider_ray =
        |target: VrTarget, centre: Vec3, cone_radius: f32, desktop_pick_r: f32| {
            if within_puzzle_envelope(player_eye, origin, centre, desktop_pick_r, physics)
                && let Some((score, hit)) = ray_cone_hit(origin, dir, centre, cone_radius)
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
            let r = (def.half.length() * 0.80).clamp(0.12, 0.32) + DISTANCE_CONE_PADDING;
            consider_ray(
                VrTarget::Item(idx),
                state.pose.position,
                r,
                desktop_item_pick_radius(def.half),
            );
        }
    }
    // The rooms of the third lap are played sitting down too: what is worked there is also to be
    // had from where the reticle would reach it. The depot is such a room on the last lap only.
    if gameplay.film.is_some() && (zone != DEPOT || game.route().is_late()) {
        for (idx, fixture) in gameplay.fixtures.iter().enumerate() {
            if !play.vr_is_step_done(zone, fixture.step) && play.vr_has_fixture(zone, idx) {
                let cone = fixture.radius.clamp(0.10, 0.30) + DISTANCE_CONE_PADDING;
                consider_ray(VrTarget::Fixture(idx), fixture.focus, cone, fixture.radius);
            }
        }
        for (idx, toy) in gameplay.toys.iter().enumerate() {
            if !play.vr_has_toy(zone, idx) {
                continue;
            }
            let cone = toy.radius.clamp(0.08, 0.30) + DISTANCE_CONE_PADDING;
            consider_ray(VrTarget::Toy(idx), toy.focus, cone, toy.radius);
        }
    }
    if play.vr_goggles_waiting(zone, &game.world)
        && let Some(found) = &gameplay.goggles
    {
        consider_ray(
            VrTarget::Goggles,
            found.focus,
            found.radius.max(0.12) + DISTANCE_CONE_PADDING,
            found.radius,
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

/// From the hand at `grip` to the wheel, the handle or the button `target` that it points at: the
/// hand works it from where it is, by as much as if it were there.
pub(super) fn reach_over(
    hand: XrHand,
    zone: usize,
    target: VrTarget,
    grip: Pose3,
    game: &Game,
) -> Option<Vec3> {
    let gameplay = &game.world.zone(zone)?.zone.gameplay;
    let play = game.play();
    let (mechanism, focus) = match target {
        VrTarget::Fixture(i) => (
            play.vr_fixture_mechanism(zone, &game.world, i),
            gameplay.fixtures.get(i)?.focus,
        ),
        VrTarget::Toy(i) => (
            play.vr_toy_mechanism(zone, &game.world, i),
            gameplay.toys.get(i)?.focus,
        ),
        _ => return None,
    };
    let palm = palm_world_pos(hand, grip);
    let contact = mechanism.map_or(focus, |m| m.nearest_contact_point(palm));
    // Just short of it, on the side of the player.
    Some((contact - palm) - (contact - palm).normalize_or_zero() * 0.03)
}

fn ray_cone_hit(
    origin: Vec3,
    dir: Vec3,
    centre: Vec3,
    radius: f32,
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
    let score = off / radius.max(1e-3) + along * 0.08;
    Some((score, centre))
}

pub(super) fn find_matching_socket(zone: usize, item: usize, pos: Vec3, game: &Game) -> Option<usize> {
    let loaded = game.world.zone(zone)?;
    let gameplay: &Gameplay = &loaded.zone.gameplay;
    let physics = &loaded.physics;
    let player_eye = game.player().eye();
    let play = game.play();
    gameplay
        .sockets
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s.accepts.contains(&item)
                && !play.vr_is_step_done(zone, s.step)
                && play.vr_step_blocked(zone, &game.world, s.step).is_none()
                && within_puzzle_envelope(player_eye, pos, s.focus, s.radius, physics)
        })
        .find_map(|(idx, s)| {
            (pos.distance(s.focus) <= s.radius + SOCKET_SNAP_MARGIN).then_some(idx)
        })
}

pub(super) fn pose_of(pose: XrPose) -> Pose3 {
    Pose3::new(pose.position, pose.orientation)
}
