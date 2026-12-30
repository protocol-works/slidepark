//! Frames within frames, all the way to the horizon: each is the next one again, only larger, and
//! stands that much farther out. Whoever goes towards the door sees the whole nest grow about the point it runs
//! to, and as every frame then stands where the last one was, that never ends.
//!
//! There are always as many of them. One that has grown past the player comes again as the smallest, too
//! small to be seen, and in the next colour.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::state::{GROWS, LastDoor, smooth};
use super::{BEHIND, DOOR};
use crate::vision::Stuff;

mod flocks;
mod glass;
mod lamps;
mod order;

use flocks::{Flock, STEPS, Shines, Spins};
use lamps::Lamps;
use order::{
    DAWNS, FRAMES, bright, colour, frame_in, has, leans, size, stands, tint, turned, winds, wound,
};

/// How bright the glass is, and the tubes, at first and in the end. What is dark of itself takes that much more, for its
/// light is only as bright as its colour.
const GLASS: [f32; 2] = [0.8, 2.1];
const TUBES: [f32; 2] = [4.5, 17.0];
/// How much brighter than large panes the small ones are, and drops.
const JEWEL: f32 = 2.0;
/// Which frame is the first with any light of its own, and after how many more all of them have it: it comes towards
/// the player out of the depth.
const LIGHTS: [f32; 2] = [3.0, 4.0];
/// How much brighter ribbons are than the rest, for they have no colour but their light, and their panes in the morning,
/// which comes through them.
const RIBBON: f32 = 1.4;
const MORNING: f32 = 6.0;
/// What is left of the light on the gold round those, which is dark against them, or it could not be told from them.
const LEADS: f32 = 0.22;
/// How much brighter and darker they are in turn when it is at its wildest.
const WAVE: f32 = 0.5;
/// How dark they are behind the door, and how dark in the morning.
const SHADE: [f32; 2] = [0.25, 0.5];
/// What is left of something that fades when it goes out of the mirror, and when it goes altogether, as light does from
/// both at once: or there would be lines over a sea that does not show them.
const MIRRORED: f32 = 0.4;
const SEEN: f32 = 0.05;
/// Things of which a frame has more than this are too small for it to matter whether they are in the shade.
const SHADED: usize = 80;

/// The nest.
#[derive(Clone, Debug)]
pub(super) struct Nest {
    flocks: Vec<Flock>,
    /// Which frame of all there ever were stands in each place.
    ids: [i64; FRAMES],
    lamps: Lamps,
    /// How often it has still to be drawn as it fades, before anybody has seen any of it.
    warms: u8,
}

/// Times it is drawn like that, a point behind the door: what fades is drawn in another way than what does not, and
/// the first time is a slow one.
const WARMS: u8 = 3;

impl Nest {
    /// Hangs it, small and dark until [`Self::draw`]. The frames are gilded with `gilt`.
    pub fn new(scene: &mut Scene, stuff: &Stuff, gilt: StandardMaterial) -> Self {
        Self {
            flocks: flocks::all(scene, stuff, gilt),
            ids: [i64::MIN; FRAMES],
            lamps: Lamps::new(scene),
            warms: WARMS,
        }
    }

    /// Draws it as `door` has it.
    pub fn draw(&mut self, scene: &mut Scene, door: &LastDoor) {
        let warms = self.warms > 0;
        self.warms = self.warms.saturating_sub(1);
        let (open, passed) = (door.open.max(if warms { 0.003 } else { 0.0 }), door.passed);
        let faint = if warms { 0.999 } else { door.there() };
        let there = open > 0.002 && faint > 0.002;
        let light = smooth(open * 1.6);
        let heat = door.heat();
        let of = |[calm, wild]: [f32; 2]| light * (calm + (wild - calm) * heat);
        let point = DOOR - Vec3::Z * BEHIND;
        let grown = size(open);
        let mut fresh = [false; FRAMES];
        let mut frames = [Mat4::IDENTITY; FRAMES];
        let mut straight = [Mat4::IDENTITY; FRAMES];
        let order: [i64; FRAMES] = std::array::from_fn(|slot| frame_in(slot, passed));
        for (slot, id) in order.into_iter().enumerate() {
            // Nobody who looks at the door sees what is behind them.
            if there {
                fresh[slot] = id != self.ids[slot];
                self.ids[slot] = id;
            }
            let far = stands(id, passed) * grown;
            let behind = door.ahead && far > (door.before() + BEHIND) * GROWS;
            let large = far * f32::from(u8::from(!behind));
            frames[slot] = Mat4::from_scale_rotation_translation(
                Vec3::splat(large),
                leans(id, door.turns) * Quat::from_rotation_z(turned(id, door.turns)),
                point + winds(id, door.turns, heat) * large + Vec3::Z * large,
            );
            // Ribbons neither lean nor stray, or they would not meet.
            straight[slot] = Mat4::from_scale_rotation_translation(
                Vec3::splat(large),
                Quat::IDENTITY,
                point + Vec3::Z * large,
            );
        }
        let ids = &self.ids;
        // What is behind the door is dark, so that nothing is as bright as the door.
        let shade: [f32; FRAMES] = std::array::from_fn(|slot| {
            let morning = smooth((ids[slot].abs() - DAWNS + 3) as f32 / 4.0);
            let dark = SHADE[0] + (SHADE[1] - SHADE[0]) * morning;
            let far = stands(ids[slot], passed) * grown;
            dark + (1.0 - dark) * smooth((far - BEHIND * 0.9) / 7.0)
        });
        // Colour comes out of the depth, and goes through it in long waves: how bright something is that is so `far` along
        // the way from one frame to the next.
        let glows = |slot: usize, far: f32| {
            let id = ids[slot] as f32 - far;
            let wave = (TAU * (id * 0.2 + door.turns / 11.0)).sin();
            // As it goes out it is never darker than the morning behind it.
            let shade = 1.0 + (shade[slot] - 1.0) * smooth(faint * 1.6);
            let lit = smooth((id.abs() - LIGHTS[0]) / LIGHTS[1]) * (1.0 + WAVE * heat * wave);
            bright(ids[slot]) * shade * lit
        };
        for flock in &mut self.flocks {
            // Glass goes with the metal it is set in, and only light is left.
            let light = flock.shines == Shines::Tubes;
            let faint = if light {
                faint
            } else {
                faint.min(door.metal(flock.later))
            };
            let there = there && faint > SEEN;
            scene.set_visible(flock.node, there);
            let Some(mesh) = scene.instanced_mesh_mut(flock.node).filter(|_| there) else {
                continue;
            };
            mesh.material.opacity = faint;
            // What is nearly gone is not worth drawing twice.
            mesh.reflect_in_mirrors = light || faint > MIRRORED;
            // Light goes out as a lamp does, and is not painted over by what is behind it.
            mesh.material.blend_mode = match (faint < 1.0, light) {
                (false, _) => BlendMode::Opaque,
                (true, true) => BlendMode::Additive,
                (true, false) => BlendMode::Alpha,
            };
            // What is most solid is drawn first and what is nearly gone last, or that would cut its shape out of the rest;
            // and in the end there is no shade any more where there is hardly anything.
            mesh.render_order = if light {
                -1
            } else {
                -2 - (faint * 1000.0) as i32
            };
            mesh.material.depth_write = if light { faint >= 1.0 } else { faint > 0.1 };
            let each = flock.on.len();
            let round = |seconds: f32| Mat4::from_rotation_z(-door.turns * TAU / seconds);
            let (before, after) = match flock.spins {
                Spins::Not => (Mat4::IDENTITY, Mat4::IDENTITY),
                Spins::Each(seconds) => (Mat4::IDENTITY, round(seconds)),
                Spins::Together(seconds) => (round(seconds), Mat4::IDENTITY),
            };
            let wound: [Mat4; FRAMES] = match flock.winds {
                Some(winds) => std::array::from_fn(|slot| {
                    straight[slot] * Mat4::from_rotation_z(wound(ids[slot], winds, door.turns))
                }),
                None => frames,
            };
            mesh.refit_matrices(|i, matrix| {
                let (on, slot) = (flock.on[i % each], i / each);
                *matrix = if has(ids[slot]) & flock.needs != 0 {
                    wound[slot] * before * on * after
                } else {
                    Mat4::from_scale(Vec3::ZERO)
                };
            });
            mesh.material.emissive = match flock.shines {
                Shines::Not => {
                    // Of the small things on them nobody sees that.
                    for (slot, shade) in shade.iter().enumerate().filter(|_| each <= SHADED) {
                        let against = flock.winds.is_some() && ids[slot].abs() >= DAWNS;
                        let shade = shade * if against { LEADS } else { 1.0 };
                        for k in 0..each {
                            mesh.set_color_at(slot * each + k, [shade; 3]);
                        }
                    }
                    continue;
                }
                Shines::Glass if flock.large => of(GLASS),
                Shines::Glass => of(GLASS) * JEWEL,
                Shines::Tubes => of(TUBES),
            };
            let pieces = flock.hues.len();
            for slot in 0..FRAMES {
                let id = ids[slot];
                // All that lie side by side on the way are as bright as each other.
                let lights: [f32; STEPS] =
                    std::array::from_fn(|k| glows(slot, k as f32 / flock.steps as f32));
                for k in (0..pieces).filter(|_| has(id) & flock.needs != 0) {
                    let tone = &mut flock.tones[slot * pieces + k];
                    if fresh[slot] {
                        let one = (id as u32).wrapping_mul(977).wrapping_add(k as u32);
                        let one = (flock.shines == Shines::Glass).then_some(one);
                        *tone = colour(id, tint(id) + flock.hues[k], one);
                    }
                    let more = match flock.winds {
                        Some(_) if flock.large && id.abs() >= DAWNS => MORNING,
                        // Where there is nothing but light, the nearest lines are the hottest, and the others deep in colour.
                        Some(_) if has(id) == has::LIGHT => RIBBON * flock.hot,
                        Some(_) => RIBBON,
                        None => 1.0,
                    };
                    let glows = (0.06 + 0.94 * lights[k % flock.steps]) * more;
                    mesh.set_color_at(slot * each + k, tone.map(|c| c * glows));
                }
            }
        }
        self.lamps.draw(scene, door, (grown, faint * light));
    }
}

#[cfg(test)]
mod tests;
