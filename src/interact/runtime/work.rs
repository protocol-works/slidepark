//! Fixtures and toys with a hand on them.

use relic::prelude::*;

use super::ZoneRuntime;
use crate::interact::carry::Handle;
use crate::interact::spec::{Gameplay, Trigger};
use crate::interact::wheel::{Rim, Wheel};

/// Seconds the key alone takes to turn a toy from one state to the next.
const TOY_PACE: f32 = 0.45;
/// Seconds in which something that was only being held down springs back.
const SPRING_BACK: f32 = 0.25;

/// What a hand did in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worked {
    /// How far a wheel turned, radians.
    pub turned: f32,
    /// The fixture has come to its end.
    pub done: bool,
}

/// The wheel of `what`, if it is one.
pub fn wheel_of(gameplay: &Gameplay, what: Handle) -> Option<Wheel> {
    match what {
        Handle::Fixture(index) => gameplay.fixtures.get(index)?.wheel,
        Handle::Toy(index) => gameplay.toys.get(index)?.wheel,
    }
}

impl ZoneRuntime {
    /// How far fixture `index` has been worked.
    pub fn worked(&self, index: usize) -> f32 {
        self.worked.get(index).copied().unwrap_or(0.0)
    }

    /// Sets how far fixture `index` has been worked (`0.0..=1.0`, used by VR hand holds), firing
    /// pawl tooth clicks whenever a toothed wheel crosses into a new notch.
    pub fn set_worked(&mut self, gameplay: &Gameplay, index: usize, progress: f32) {
        if let (Some(def), Some(slot)) =
            (gameplay.fixtures.get(index), self.worked.get_mut(index))
        {
            let was = *slot;
            let now = progress.clamp(0.0, 1.0);
            *slot = now;
            if def.wheel.is_some_and(|w| w.tooth(was) != w.tooth(now)) {
                self.heard.tooth(def.focus);
            }
        }
    }

    /// Works `what` for `dt` seconds with the hand `rim`, which moves by `drag`.
    pub fn work(
        &mut self,
        dt: f32,
        gameplay: &Gameplay,
        what: Handle,
        rim: &mut Rim,
        drag: Vec2,
    ) -> Worked {
        match what {
            Handle::Fixture(index) => {
                let (Some(def), Some(worked)) =
                    (gameplay.fixtures.get(index), self.worked.get_mut(index))
                else {
                    return Worked::default();
                };
                let hold = def.hold.max(1e-3);
                let was = *worked;
                let turned = def
                    .wheel
                    .map(|wheel| rim.step(dt, drag, wheel.travel / hold));
                let to = match (turned, def.wheel) {
                    (Some(turned), Some(wheel)) => was + turned / wheel.travel,
                    _ => was + dt / hold,
                };
                if !(0.0..=1.0).contains(&to) {
                    rim.stopped();
                }
                *worked = to.clamp(0.0, 1.0);
                if def.wheel.is_some_and(|w| w.tooth(was) != w.tooth(*worked)) {
                    self.heard.tooth(def.focus);
                }
                Worked {
                    turned: turned.unwrap_or(0.0),
                    done: to >= 1.0 - 1e-4,
                }
            }
            Handle::Toy(index) => {
                let Some(wheel) = wheel_of(gameplay, what) else {
                    return Worked::default();
                };
                let turned = rim.step(dt, drag, wheel.travel / TOY_PACE);
                self.turn(gameplay, index, turned / wheel.travel);
                Worked {
                    turned,
                    done: false,
                }
            }
        }
    }

    /// Lets every unfinished fixture that no hand is on run back as far as it does.
    pub fn relax(&mut self, dt: f32, gameplay: &Gameplay, hand: Option<Handle>) {
        for (index, (worked, def)) in self.worked.iter_mut().zip(&gameplay.fixtures).enumerate() {
            if hand != Some(Handle::Fixture(index)) && *worked > 0.0 && *worked < 1.0 - 1e-4 {
                *worked = match def.wheel {
                    Some(wheel) => wheel.let_go(*worked, dt),
                    None => (*worked - dt / SPRING_BACK).max(0.0),
                };
            }
        }
    }

    /// Turns toy `index` by `states`, either way. Each state it comes to is a use of it.
    pub fn turn(&mut self, gameplay: &Gameplay, index: usize, states: f32) {
        let (Some(toy), Some(def)) = (self.toys.get_mut(index), gameplay.toys.get(index)) else {
            return;
        };
        let was = toy.turns.round();
        toy.turns += states;
        let now = toy.turns.round();
        if now != was {
            toy.state = now.rem_euclid(f32::from(def.states.max(1))) as u8;
            let state = toy.state;
            self.heard.play(def, state);
            self.fire(gameplay, Trigger::Used(index));
            self.call(gameplay, Trigger::Toy { toy: index, state });
        }
    }

    /// The hand has left toy `index`: it settles in the state it is nearest to.
    pub fn settle(&mut self, index: usize) {
        if let Some(toy) = self.toys.get_mut(index) {
            toy.turns = toy.turns.round();
        }
    }

    /// Advances direct `Turn` / `Move` effect clocks on `parts` matching `trigger` to `at_k`
    /// (`0.0..=1.0`) so a lever physically pulled to completion in VR does not jump back to `0.0`.
    pub fn advance_lever_clocks(
        &mut self,
        gameplay: &Gameplay,
        trigger: Trigger,
        parts: &[NodeId],
        at_k: f32,
    ) {
        let k = at_k.clamp(0.0, 1.0);
        for (clock, effect) in self.clocks.iter_mut().zip(&gameplay.effects) {
            if effect.trigger != trigger {
                continue;
            }
            let on_part = match effect.kind {
                crate::interact::spec::EffectKind::Turn { node, .. }
                | crate::interact::spec::EffectKind::Move { node, .. } => parts.contains(&node),
                _ => false,
            };
            if on_part {
                *clock = Some(effect.delay + effect.seconds * k);
            }
        }
    }
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod tests;
