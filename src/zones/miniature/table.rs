//! The table's side of the machine: what is loose over the model goes by the model's own rules, and
//! whatever it does there happens outside as well.

use relic::prelude::*;

use super::ground;
use super::lessons::over_table;
use super::loose::{COUNT, SIZES};
use super::roll::{self, Block, Body};
use super::scale::{HINGE, LOFT_BACK, LOFT_FRONT, LOFT_X, RIDGE, TIMES, has_twin, outside};
use super::state::{STEP_BALL, STEP_TREE, Stage, TREE, Tree};
use crate::interact::film::{Acts, Drive, Facts, Leak};
use crate::interact::runtime::Place;

/// How fast something has to hit the fallen tree to knock it off the track, metres per second.
const KNOCK: f32 = 0.16;
/// Seconds of leaning on it that do as well.
const LEANS: f32 = 1.6;
/// How near to it something has to come down to do it.
const BESIDE: f32 = 0.27;
/// Seconds something lies about on the set before it is back in the loft.
const ASTRAY: f32 = 2.5;
/// The size of a beach ball, to which weights are compared.
const BALL_R: f32 = 0.13;

/// Something that is nowhere.
pub const NOTHING: Block = Block::Box {
    at: Vec3::new(0.0, -9.0, 0.0),
    half: Vec3::ZERO,
};

/// Half of what the little tree measures, from the roots to the top of its crown.
const TREE_LONG: f32 = 0.15;
/// How thick the tram is to what runs into it.
const CAR_R: f32 = 0.045;

impl Stage {
    /// Notes where everything is, and which of it is loose over the table.
    fn gather(&mut self, dt: f32, facts: &Facts<'_>) {
        for (index, item) in facts.items.iter().enumerate().take(COUNT) {
            let own = facts.tints.get(index).is_none_or(|t| t.year == facts.year);
            self.items[index] = (item.pose, own && !item.gone());
            let speed = (item.pose.position - self.was[index]) / dt.max(1e-4);
            self.was[index] = item.pose.position;
            self.hangs[index] = speed.length() < 0.4;
            let at = self.rocked.back(item.pose.position);
            let loose = matches!(item.place, Place::Loose(_)) && self.items[index].1;
            if !loose || !over_table(at) {
                self.bodies[index] = None;
                continue;
            }
            let spin = self.spins[index];
            let body = self.bodies[index].get_or_insert_with(|| {
                let size = SIZES[index];
                let mut body = Body::new(at, speed.clamp_length_max(3.0), size.radius);
                body.round = size.round;
                body.turn = item.pose.rotation * spin;
                body
            });
            if body.at.distance(at) > 0.12 {
                body.at = at;
            }
        }
    }

    /// Brings back what flew out of the loft: nobody can go and get it from the set.
    fn fetch(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for index in 0..COUNT {
            let at = self.items[index].0.position;
            let loose = (facts.items.get(index))
                .is_some_and(|item| matches!(item.place, Place::Loose(_)))
                && self.items[index].1;
            let inside = at.x.abs() < LOFT_X + 0.1
                && at.z > LOFT_FRONT - 0.15
                && at.z < LOFT_BACK + 0.1
                && at.y < RIDGE;
            if !loose || inside {
                self.astray[index] = 0.0;
                // What has no weight and hangs under the roof sinks back to where a hand is.
                if loose && self.hangs[index] && at.y > 2.0 && !self.real(index, facts, acts) {
                    acts.drives.push((index, Drive::Free(Vec3::NEG_Y * 0.3)));
                }
                continue;
            }
            self.astray[index] += dt;
            if self.astray[index] > ASTRAY {
                self.astray[index] = 0.0;
                acts.drives.push((index, Drive::Home));
                if facts.coloured(index) {
                    // What came along from today goes back to today, and somebody has to say so.
                    acts.toast = Some("Too far out to fetch. It lies in the loft of today again");
                }
            }
        }
    }

    /// One tick of everything loose over the table.
    pub(super) fn roll(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.bring(facts, acts);
        self.gather(dt, facts);
        self.fetch(dt, facts, acts);
        self.block_movers();
        let came = self
            .bodies
            .map(|body| body.map_or(0.0, |b| b.velocity.length()));
        roll::step(&mut self.bodies, &self.blocks, self.rocked, dt);
        let mut fastest = 0.0_f32;
        self.lessons.lean -= dt * 0.5;
        for index in 0..COUNT {
            let Some(mut body) = self.bodies[index] else {
                continue;
            };
            let to = self.rocked.place(body.at);
            let from = self.items[index].0;
            // The world's own pull, which only colour feels, is taken out again. The table has its
            // own, and that pulls at everything: down there even what is grey has its weight.
            let lift = if self.real(index, facts, acts) {
                9.81 * dt * 0.75
            } else {
                0.0
            };
            let velocity = ((to - from.position) / dt.max(1e-4)).clamp_length_max(14.0);
            acts.drives
                .push((index, Drive::Free(velocity + Vec3::Y * lift)));
            self.spins[index] = (from.rotation.inverse() * body.turn).normalize();
            let weight = (body.radius / BALL_R).min(1.0);
            let thud = std::mem::take(&mut body.thud);
            if thud > 0.22 {
                let hard = (thud / 1.6).min(1.0) * weight;
                acts.cue("giant-thud", outside(to), 0.35 + 0.65 * hard);
                acts.cue("model-pat", to, 0.4 * hard);
                self.shake.y += 2.6 * hard;
                self.kick(body.at - Vec3::Y * body.radius, hard);
                // What comes down right beside the tree makes it jump off the track.
                let beside = Vec2::new(body.at.x, body.at.z).distance(TREE) < BESIDE;
                let large = SIZES[index].radius > 0.08;
                if self.film && beside && large && matches!(self.tree, Tree::Across(_)) {
                    self.free(acts);
                }
            }
            if body.rests {
                fastest = fastest.max(body.velocity.length() * weight);
                if self.earned(index, body.at) && self.film {
                    acts.step(STEP_BALL);
                }
            }
            self.bodies[index] = Some(body);
            self.knock(dt, index, &body, came[index], acts);
        }
        self.rumble -= dt * fastest;
        if self.rumble < 0.0 {
            self.rumble = 0.11;
            if fastest > 0.05 {
                acts.cue("giant-roll", outside(HINGE), (fastest * 1.6).min(1.0));
            }
        }
    }

    /// Puts the tree and the tram among what a ball runs up against.
    fn block_movers(&mut self) {
        let tree = match self.tree {
            Tree::Across(_) => {
                let at = ground::on(TREE) + Vec3::Y * 0.022;
                Block::Bar {
                    a: at - Vec3::Z * TREE_LONG,
                    b: at + Vec3::Z * TREE_LONG,
                    radius: 0.022,
                }
            }
            _ => NOTHING,
        };
        let (a, b) = self.length();
        let car = Block::Bar {
            a,
            b,
            radius: CAR_R,
        };
        let count = self.blocks.len();
        for (slot, block) in self.blocks[count - 2..].iter_mut().zip([tree, car]) {
            *slot = block;
        }
    }

    /// The two ends of the tram, as thick as [`CAR_R`].
    fn length(&self) -> (Vec3, Vec3) {
        let (at, turn) = self.car();
        let (mid, end) = (at + Vec3::Y * 0.06, turn * Vec3::Z * 0.085);
        (mid + end, mid - end)
    }

    /// Whether `body`, which came along at `came` metres per second, knocks the tree off the track:
    /// by itself, or by way of the tram, whose nose is against it. What only leans there does it as
    /// well, after a while.
    fn knock(&mut self, dt: f32, index: usize, body: &Body, came: f32, acts: &mut Acts) {
        let Tree::Across(shaken) = self.tree else {
            return;
        };
        let at = ground::on(TREE) + Vec3::Y * 0.022;
        let near = at + Vec3::Z * (body.at.z - at.z).clamp(-TREE_LONG, TREE_LONG);
        let (a, b) = self.length();
        let along = ((body.at - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        let touches = body.at.distance(near) < body.radius + 0.022 + 0.008
            || body.at.distance(a.lerp(b, along)) < body.radius + CAR_R + 0.008;
        if !touches || SIZES[index].radius < 0.08 {
            return;
        }
        self.lessons.lean = self.lessons.lean.max(0.0) + dt * 1.5;
        if self.film && (came > KNOCK || self.lessons.lean > LEANS) {
            self.free(acts);
        } else {
            self.tree = Tree::Across((shaken + 0.05).min(1.0));
        }
    }

    /// The tree goes off the track.
    fn free(&mut self, acts: &mut Acts) {
        let at = ground::on(TREE) + Vec3::Y * 0.022;
        self.tree = Tree::Rolls(0.0);
        self.shake.y += 1.8;
        self.kick(at, 0.8);
        acts.step(STEP_BALL);
        acts.step(STEP_TREE);
        acts.cue("tree-rolls", outside(self.rocked.place(at)), 1.0);
    }

    /// The giant twin of what is in colour is in colour as well.
    pub(super) fn twins(&self, facts: &Facts<'_>, acts: &mut Acts) {
        if !self.film || self.bloom >= 1.0 {
            return;
        }
        for (index, (&(pose, there), size)) in self.items.iter().zip(&SIZES).enumerate() {
            let radius = size.radius;
            let far = outside(pose.position);
            if there
                && facts.coloured(index)
                && has_twin(pose.position, radius)
                && far.length() < 160.0
            {
                acts.leaks.push(Leak::new(far, radius * TIMES * 2.0));
            }
        }
    }
}
