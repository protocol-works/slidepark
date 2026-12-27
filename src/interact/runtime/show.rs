//! Where everything loose and everything driven by an effect is in the picture.

use relic::prelude::*;

use super::{Place, ZoneRuntime};
use crate::interact::effects::{apply, apply_by_hand, progress};
use crate::interact::spec::{EffectKind, Gameplay, Trigger};

impl ZoneRuntime {
    /// Writes the items and the effects into `scene`. `done` says whether a puzzle step is
    /// complete.
    pub fn write(
        &self,
        scene: &mut Scene,
        gameplay: &Gameplay,
        done: impl Fn(usize) -> bool,
        hidden: impl Fn(NodeId) -> bool,
    ) {
        for (index, (state, item)) in self.items.iter().zip(&gameplay.items).enumerate() {
            // What rides goes by where its bearer is in this picture, not at the last tick.
            let pose = match (state.place, gameplay.carrier(index)) {
                (Place::Riding, Some(carrier)) => carrier.by.borrow().seat(),
                _ => state.pose,
            };
            let (at, size) =
                (state.shown.filter(|_| state.is_held())).unwrap_or((pose.position, 1.0));
            if let Some(film) = &self.film {
                let there = self.there(index) || film.traces.flickers(index);
                for part in &item.parts {
                    if scene.graph().world_visible(*part) != there {
                        scene.set_visible(*part, there);
                    }
                }
            }
            for part in &item.parts {
                if let Some(transform) = scene.transform_mut(*part) {
                    transform.position = at;
                    transform.rotation = pose.rotation;
                    transform.scale = Vec3::splat(size);
                }
            }
        }
        for ((clock, phase), effect) in self.clocks.iter().zip(&self.phases).zip(&gameplay.effects)
        {
            let k = match effect.trigger {
                Trigger::Holding(fixture) => {
                    let step = gameplay
                        .fixtures
                        .get(fixture)
                        .map_or(usize::MAX, |f| f.step);
                    if done(step) {
                        1.0
                    } else {
                        self.worked(fixture)
                    }
                }
                _ => progress(effect, *clock),
            };
            if let EffectKind::TurnItem { item, axis, angle } = effect.kind {
                let turn = Quat::from_axis_angle(axis, angle * k);
                for part in gameplay.items.get(item).map_or(&[][..], |i| &i.parts) {
                    if let Some(transform) = scene.transform_mut(*part) {
                        transform.rotation = turn * transform.rotation;
                    }
                }
            } else if let EffectKind::ShiftItem { item, by } = effect.kind {
                let k = k * k * (3.0 - 2.0 * k);
                for part in gameplay.items.get(item).map_or(&[][..], |i| &i.parts) {
                    if let Some(transform) = scene.transform_mut(*part) {
                        transform.position += by * k;
                    }
                }
            } else if let EffectKind::Dial {
                toy,
                node,
                base,
                axis,
                angle,
            } = effect.kind
            {
                let turned = self.toys.get(toy).map_or(0.0, |t| t.shown);
                if let Some(transform) = scene.transform_mut(node) {
                    transform.rotation = Quat::from_axis_angle(axis, angle * turned) * base;
                }
            } else if matches!(effect.trigger, Trigger::Holding(_)) {
                apply_by_hand(scene, &effect.kind, k, *phase);
            } else if !matches!(effect.kind, EffectKind::Show(node) if hidden(node)) {
                apply(scene, &effect.kind, k, *phase);
            }
        }
    }
}
