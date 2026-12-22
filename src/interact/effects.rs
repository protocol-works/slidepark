//! What an [`Effect`] does to the scene at a given moment.

use relic::prelude::*;

use super::film::Year;
use super::film::state::Story;
use super::spec::{Effect, EffectKind, Trigger};
use crate::route::{Clue, Route};

/// What the game tells a zone about the story and the goggles, for the triggers that are states
/// ([`Trigger::is_state`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Signals {
    /// The goggles are on, and show August 1988.
    pub then: bool,
    /// The player has the goggles.
    pub goggles: bool,
    /// The park has stopped keeping to its map.
    pub astray: bool,
    /// The player has been under the hill and is out again.
    pub home: bool,
    /// The last look through the goggles is still to come, or not over.
    pub last_look: bool,
    /// What the Landing Hall shows.
    pub clue: Option<Clue>,
    /// The goggles are on, and show the summer of 1936.
    pub film: bool,
    /// The goggles are on, and show the world next door.
    pub beside: bool,
    /// How far the story has come, for the rooms of the third lap.
    pub story: Story,
    /// Where the ways out lead, or whether they do.
    pub route: Route,
}

impl Signals {
    /// The year the goggles show.
    pub fn year(&self) -> Year {
        match (self.film, self.then, self.beside) {
            (true, ..) => Year::Film,
            (_, true, _) => Year::Then,
            (.., true) => Year::Beside,
            _ => Year::Today,
        }
    }

    /// Whether the goggles lie waiting to be picked up, with the way out shut until they are.
    pub fn waiting(&self) -> bool {
        self.astray && !self.goggles
    }

    /// Whether the story keeps a way out shut that its puzzle has opened.
    pub fn barred(&self) -> bool {
        self.waiting() || self.last_look
    }

    /// Whether `trigger`, a state other than a toy's, holds. `step` and `solved` say what the
    /// zone's puzzle has come to.
    pub fn hold(&self, trigger: Trigger, step: impl Fn(usize) -> bool, solved: bool) -> bool {
        let clue = |pick: usize| self.clue.filter(|clue| clue.pick == pick);
        match trigger {
            Trigger::Step(index) => step(index),
            Trigger::Solved => solved,
            Trigger::Then => self.then,
            Trigger::Now => !self.then,
            Trigger::Past => self.then || self.film,
            Trigger::Present => self.year() == Year::Today,
            Trigger::Beside => self.beside,
            Trigger::Here => !self.beside,
            Trigger::Park => !self.astray,
            Trigger::Astray => self.astray,
            Trigger::Drowned => self.home && self.then,
            Trigger::Dry => !(self.home && self.then),
            Trigger::Unbarred => !self.barred(),
            Trigger::Pick(pick) => clue(pick).is_some(),
            Trigger::Right { pick, mouth } => clue(pick).is_some_and(|c| c.mouth == mouth),
            Trigger::Lit(mouth) => self.clue.is_some_and(|c| c.mouth == mouth),
            Trigger::Wrong { pick, mouth } => clue(pick).is_some_and(|c| c.mouth != mouth),
            Trigger::Film => self.film,
            Trigger::Unfilmed => !self.film,
            Trigger::Mercy => self.clue.is_some_and(|c| c.mercy),
            Trigger::Holding(_)
            | Trigger::Struck(_)
            | Trigger::Used(_)
            | Trigger::Splash(_)
            | Trigger::Flag(_)
            | Trigger::Warm(_)
            | Trigger::Given(_)
            | Trigger::Swapped(_)
            | Trigger::Toy { .. } => false,
        }
    }
}

/// Smoothstep.
pub fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The clock of an effect that follows a state, `dt` later: it runs forwards while `on` and back
/// when not, and jumps to the end when nobody is `watching`.
pub fn follow(
    effect: &Effect,
    clock: Option<f32>,
    on: bool,
    dt: f32,
    watching: bool,
) -> Option<f32> {
    let whole = effect.delay + effect.seconds;
    if on {
        let from = if watching {
            clock.unwrap_or(0.0)
        } else {
            whole
        };
        Some((from + dt).min(whole.max(dt)))
    } else {
        let left = clock?.min(whole) - dt;
        (watching && left > effect.delay && effect.seconds > 0.0).then_some(left)
    }
}

/// How far `effect` has run, `0.0..=1.0`, given the seconds since its trigger.
pub fn progress(effect: &Effect, clock: Option<f32>) -> f32 {
    match clock {
        None => 0.0,
        Some(t) if effect.seconds <= 0.0 => f32::from(u8::from(t >= effect.delay)),
        Some(t) => ((t - effect.delay) / effect.seconds).clamp(0.0, 1.0),
    }
}

/// Puts the scene in the state `kind` has when a hand has brought it to `k`: what a hand turns or
/// shifts goes with the hand, not at its own ease.
pub fn apply_by_hand(scene: &mut Scene, kind: &EffectKind, k: f32, phase: f32) {
    let transform = |scene: &mut Scene, node, change: &dyn Fn(&mut Transform)| {
        if let Some(transform) = scene.transform_mut(node) {
            change(transform);
        }
    };
    match *kind {
        EffectKind::Move { node, from, to } => {
            transform(scene, node, &|t| t.position = from.lerp(to, k));
        }
        EffectKind::Turn {
            node,
            base,
            axis,
            angle,
        } => transform(scene, node, &|t| {
            t.rotation = Quat::from_axis_angle(axis, angle * k) * base;
        }),
        _ => apply(scene, kind, k, phase),
    }
}

/// Puts the scene in the state `kind` has at progress `k`.
pub fn apply(scene: &mut Scene, kind: &EffectKind, k: f32, phase: f32) {
    match *kind {
        EffectKind::Move { node, from, to } => {
            if let Some(t) = scene.transform_mut(node) {
                t.position = from.lerp(to, ease(k));
            }
        }
        EffectKind::Turn {
            node,
            base,
            axis,
            angle,
        } => {
            if let Some(t) = scene.transform_mut(node) {
                t.rotation = Quat::from_axis_angle(axis, angle * ease(k)) * base;
            }
        }
        // Needs the item's parts or the toy's state: see `ZoneRuntime::write`.
        EffectKind::TurnItem { .. } | EffectKind::ShiftItem { .. } | EffectKind::Dial { .. } => {}
        EffectKind::Swing {
            node,
            base,
            axis,
            angle,
            swings,
        } => {
            if let Some(t) = scene.transform_mut(node) {
                let dying = (1.0 - k).powi(2);
                let swing = (std::f32::consts::TAU * swings * k).sin();
                t.rotation = Quat::from_axis_angle(axis, angle * dying * swing) * base;
            }
        }
        EffectKind::Scale { node, from, to } => {
            if let Some(t) = scene.transform_mut(node) {
                t.scale = from.lerp(to, ease(k));
            }
        }
        EffectKind::Show(node) => {
            // Asked for every frame, so only a change is passed on.
            if scene.graph().world_visible(node) != (k > 0.0) {
                scene.set_visible(node, k > 0.0);
            }
        }
        EffectKind::Glow { node, from, to } => {
            if let Some(m) = scene.material_mut(node) {
                m.emissive = from + (to - from) * k;
            }
        }
        EffectKind::Scroll { node, rate } => {
            if let Some(m) = scene.material_mut(node) {
                m.uv_offset = [(rate[0] * phase).fract(), (rate[1] * phase).fract()];
            }
        }
        EffectKind::GlowScale { node, from, to } => {
            if let Some(m) = scene.material_mut(node) {
                m.emissive *= from + (to - from) * k;
            }
        }
        EffectKind::SpotScale { index, from, to } => {
            if let Some(light) = scene.spot_lights_mut().get_mut(index) {
                light.intensity *= from + (to - from) * k;
            }
        }
        EffectKind::PointLight { index, from, to } => {
            if let Some(light) = scene.point_lights_mut().get_mut(index) {
                light.intensity = from + (to - from) * k;
            }
        }
    }
}
