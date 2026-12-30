//! Synchronizes per-hand VR grab, hover, and valve-turn state ([`super::VrHands`]) into
//! [`slidepark::hud_state::HudState`] (`carrying`, `prompt`, `hold`, and `Turning` wheel guide) so
//! [`crate::hud::VrHud`] mirrors desktop prompts when interacting directly with tracked hands.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::game::Game;
use slidepark::goggles::Viewer;
use slidepark::hud_state::{Prompt, Turning};

use super::{Cue, HandState, LeverOwner, VrHands, VrTarget, WheelOwner};

impl VrHands {
    /// Puts what the hands do into the HUD. Returns what the cap of the prompt says.
    pub(super) fn sync_vr_hud(&self, zone: usize, head_eye: Vec3, game: &mut Game) -> Cue {
        let then = game.hud().viewer == Viewer::Then;
        let can_ride = game.play().vr_can_ride(zone, &game.world);
        let carried = [XrHand::Right, XrHand::Left]
            .into_iter()
            .find_map(|hand| match self.state(hand) {
                HandState::HoldingItem { item, .. } => game
                    .world
                    .zone(zone)
                    .and_then(|z| z.zone.gameplay.items.get(item))
                    .map(|def| (item, z_called(game, zone, def.name, then))),
                _ => None,
            });

        // Priority 1: Actively attached to a wheel, lever, or gravity-glove distance lock.
        let operating_prompt =
            [XrHand::Right, XrHand::Left]
                .into_iter()
                .find_map(|hand| match self.state(hand) {
                    HandState::AttachedWheel {
                        owner: WheelOwner::Fixture(fixture),
                        start_unit,
                        accum_angle,
                        angle_per_unit,
                        ..
                    } => {
                        let gp = &game.world.zone(zone)?.zone.gameplay;
                        let def = gp.fixtures.get(fixture)?;
                        let per = if angle_per_unit.abs() > 1e-3 {
                            angle_per_unit
                        } else {
                            1.0
                        };
                        let frac = (start_unit + accum_angle / per).clamp(0.0, 1.0);
                        let wheel = def.wheel.map(|w| Turning {
                            hand: Some(FRAC_PI_2 + frac * w.travel),
                            way: w.travel,
                        });
                        Some(Prompt {
                            verb: def.verb,
                            object: gp.called(def.name, then),
                            available: true,
                            reason: "",
                            hold: frac,
                            wheel,
                        })
                    }
                    HandState::AttachedWheel {
                        owner: WheelOwner::Toy(toy),
                        accum_angle,
                        ..
                    } => {
                        let gp = &game.world.zone(zone)?.zone.gameplay;
                        let def = gp.toys.get(toy)?;
                        let wheel = def.wheel.map(|w| Turning {
                            hand: Some(FRAC_PI_2 + accum_angle),
                            way: w.travel,
                        });
                        Some(Prompt {
                            verb: def.verb,
                            object: gp.called(def.name, then),
                            available: true,
                            reason: "",
                            hold: 0.0,
                            wheel,
                        })
                    }
                    HandState::AttachedLever {
                        owner: LeverOwner::Fixture(fixture),
                        current_k,
                        ..
                    } => {
                        let gp = &game.world.zone(zone)?.zone.gameplay;
                        let def = gp.fixtures.get(fixture)?;
                        Some(Prompt {
                            verb: def.verb,
                            object: gp.called(def.name, then),
                            available: true,
                            reason: "",
                            hold: current_k,
                            wheel: None,
                        })
                    }
                    HandState::AttachedLever {
                        owner: LeverOwner::Toy { index, .. },
                        current_k,
                        ..
                    } => {
                        let gp = &game.world.zone(zone)?.zone.gameplay;
                        let def = gp.toys.get(index)?;
                        Some(Prompt {
                            verb: def.verb,
                            object: gp.called(def.name, then),
                            available: true,
                            reason: "",
                            hold: current_k,
                            wheel: None,
                        })
                    }
                    HandState::DistanceLock { target, .. } => {
                        prompt_for_target(zone, target, head_eye, then, can_ride, game).map(
                            |mut p| {
                                p.verb = "Flick wrist to pull";
                                p
                            },
                        )
                    }
                    _ => None,
                });

        // What the thing in a hand is about to be used on, with the other button.
        let using = [XrHand::Right, XrHand::Left].into_iter().find_map(|hand| {
            let HandState::HoldingItem { item, button, .. } = self.state(hand) else {
                return None;
            };
            let target = self.slot(hand).uses?;
            let prompt = game.play().vr_prompt(zone, &game.world, target, item)?;
            Some((prompt, Cue::other(button)))
        });
        // Looking at something says what to do with what is held.
        let looks = Cue::looking_at(game.play().vr_looks_at(), carried.is_some());

        // Priority 2: Either VR hand hovering a target (proximity or distance ray).
        let hovers = || {
            [XrHand::Right, XrHand::Left]
                .into_iter()
                .find_map(|hand| match self.state(hand) {
                    HandState::HoverProximity { target }
                    | HandState::HoverDistance { target, .. } => {
                        prompt_for_target(zone, target, head_eye, then, can_ride, game)
                    }
                    _ => None,
                })
        };
        let (hands_prompt, cue) = if let Some(prompt) = operating_prompt {
            (Some(prompt), Cue::Grab)
        } else if let Some((prompt, cue)) = using {
            (Some(prompt), cue)
        } else if let Some(prompt) = hovers() {
            (Some(prompt), Cue::Grab)
        } else {
            (None, looks)
        };

        let hud = game.play_mut().hud_mut();
        if let Some((_, item_name)) = carried {
            hud.carrying = Some(item_name);
        }
        if let Some(prompt) = hands_prompt {
            hud.prompt = Some(prompt);
        }
        cue
    }
}

fn z_called(game: &Game, zone: usize, name: &'static str, then: bool) -> &'static str {
    game.world
        .zone(zone)
        .map_or(name, |z| z.zone.gameplay.called(name, then))
}

fn prompt_for_target(
    zone: usize,
    target: VrTarget,
    head_eye: Vec3,
    then: bool,
    can_ride: bool,
    game: &Game,
) -> Option<Prompt> {
    let gp = &game.world.zone(zone)?.zone.gameplay;
    match target {
        VrTarget::Item(idx) => {
            let def = gp.items.get(idx)?;
            let object = gp.called(def.name, then);
            if let Some(reason) = game.play().vr_item_withheld(zone, &game.world, idx, head_eye) {
                Some(Prompt {
                    verb: "Pick up",
                    object,
                    available: false,
                    reason,
                    hold: 0.0,
                    wheel: None,
                })
            } else {
                Some(Prompt {
                    verb: "Pick up",
                    object,
                    available: true,
                    reason: "",
                    hold: 0.0,
                    wheel: None,
                })
            }
        }
        VrTarget::Fixture(idx) => {
            let def = gp.fixtures.get(idx)?;
            let object = gp.called(def.name, then);
            if let Some(reason) = game.play().vr_step_blocked(zone, &game.world, def.step) {
                Some(Prompt {
                    verb: def.verb,
                    object,
                    available: false,
                    reason,
                    hold: 0.0,
                    wheel: None,
                })
            } else {
                let worked = game.play().vr_fixture_worked(zone, idx);
                let wheel = def.wheel.map(|w| Turning {
                    hand: None,
                    way: w.travel,
                });
                Some(Prompt {
                    verb: def.verb,
                    object,
                    available: true,
                    reason: "",
                    hold: worked,
                    wheel,
                })
            }
        }
        VrTarget::Toy(idx) => {
            let def = gp.toys.get(idx)?;
            let wheel = def.wheel.map(|w| Turning {
                hand: None,
                way: w.travel,
            });
            Some(Prompt {
                verb: def.verb,
                object: gp.called(def.name, then),
                available: true,
                reason: "",
                hold: 0.0,
                wheel,
            })
        }
        VrTarget::Goggles => Some(Prompt {
            verb: "Pick up",
            object: "goggles",
            available: true,
            reason: "",
            hold: 0.0,
            wheel: None,
        }),
        VrTarget::Flashlight => Some(Prompt {
            verb: "Grab",
            object: "torch",
            available: true,
            reason: "",
            hold: 0.0,
            wheel: None,
        }),
        VrTarget::Exit(_) => {
            if can_ride {
                Some(Prompt {
                    verb: "Enter",
                    object: "slide",
                    available: true,
                    reason: "",
                    hold: 0.0,
                    wheel: None,
                })
            } else {
                Some(Prompt {
                    verb: "Enter",
                    object: "slide",
                    available: false,
                    reason: gp.puzzle.locked,
                    hold: 0.0,
                    wheel: None,
                })
            }
        }
    }
}
