//! The third visit: the front of the tower is a floor for whoever has the diamond on, and somebody
//! waters a plant on it. What the plant stands on is a lid, and what opens it is the weight of the pot,
//! hung in a holder on a rope that runs over a crane: down is the wall for all of them.

use relic::prelude::*;

use super::plan::{self, HATCH, TOWER};
use super::state::{HOLDER, Leaf, POT, SWINGS, Terminus, ease};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::player::{EYE_HEIGHT, Footing};

/// How long one has to push against the foot of the tower to be on its wall.
const PUSHES: f32 = 0.4;
/// How near the front that is, and how fast whoever pushes comes to face it, in radians a second.
const TOUCHES: f32 = 0.62;
const FACES: f32 = 0.55;

/// The crane: the foot of its post on the wall, how far it stands out and where its two blocks are.
pub const POST: Vec2 = Vec2::new(1.94, 10.50);
pub const ARM: f32 = 2.34;
pub const BLOCKS: [f32; 2] = [0.0, 1.32];
/// Where the rope is made fast to the lid, from its hinge.
pub const FAST: f32 = 0.70;
/// How far the holder hangs out from the wall before anything is in it.
const HANGS: f32 = 1.28;
/// How far the lid opens.
const OPENS: f32 = 1.5;
/// The hinge of the lid.
pub fn hinge() -> Vec3 {
    TOWER + Vec3::new(0.0, HATCH + 1.0, -0.07)
}

/// Block `k` of the crane.
pub fn block(k: usize) -> Vec3 {
    TOWER + Vec3::new(BLOCKS[k % 2], POST.y, -ARM)
}

/// Where the rope is made fast when the lid is turned by `open`.
pub fn fast(open: f32) -> Vec3 {
    hinge() + Quat::from_rotation_x(open) * Vec3::new(0.0, -FAST, -0.05)
}

/// The middle of the holder when the lid is turned by `open`: the rope is as long as it was.
pub fn holder(open: f32) -> Vec3 {
    let taken = fast(0.0).distance(block(0)) - fast(open).distance(block(0));
    (block(1)).with_z(TOWER.z - HANGS + taken)
}

impl Terminus {
    /// The turn of the lid.
    pub fn lid(&self) -> f32 {
        self.hatch.open(SWINGS) * OPENS
    }

    /// Whoever puts the diamond on at the foot of the tower stands on its wall, and so does whoever has
    /// it on and pushes against it.
    pub fn third(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.climbs(dt, facts, acts);
        if self.hatch == Leaf::Shut {
            // It has always stood up there, and what is down for it is the wall.
            acts.fall(POT, Fall::new(Vec3::Z, 1.0));
            if facts.cradled.get(HOLDER).copied().flatten() == Some(POT) {
                self.hatch = Leaf::Opens(0.0);
                acts.drives.push((POT, Drive::Away));
                acts.cue("terminus-hatch", TOWER + Vec3::Y * HATCH, 0.8);
            } else if facts.holds(POT) {
                acts.objective = Some("Nothing stands on the lid any more. It is heavy, though");
            }
        }
        if self.arrives(dt) {
            acts.drives.push((POT, Drive::Home));
        }
        if self.hatch.step(dt, SWINGS) {
            acts.cue("terminus-lid", hinge(), 0.7);
        }
    }

    /// On to the wall, and off it.
    fn climbs(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(feet) = facts.feet else {
            return;
        };
        if self.wall {
            if !self.beside {
                self.wall = false;
                acts.footing = Footing::default();
                let down = facts.eye - Vec3::Y * EYE_HEIGHT;
                let (yaw, pitch) = heading(facts.look, Vec3::Y, Vec3::Z);
                acts.put = Some((down.with_y(down.y.max(0.0)), yaw, pitch));
            }
            return;
        }
        let off = feet - TOWER;
        let aside = off.x.abs() < plan::TOWER_HALF + 0.3;
        if !self.stands[0] || !self.beside || feet.y > 1.0 || !aside {
            self.pushed = 0.0;
            return;
        }
        if self.since == 0.0 && off.z < 0.2 && off.z > -4.2 {
            self.steps_on(facts, acts);
            return;
        }
        let pushes = off.z > -TOUCHES && facts.look.z > 0.35;
        self.pushed = if pushes { self.pushed + dt } else { 0.0 };
        if !pushes {
            return;
        }
        // One comes to face the wall squarely: then both floors show the same picture.
        let aside = facts.look.x.atan2(facts.look.z);
        let turned = aside.abs().min(FACES * dt).copysign(aside);
        if turned.abs() > 1e-5 {
            let look = Quat::from_rotation_y(-turned) * facts.look;
            let (yaw, pitch) = heading(look, Vec3::Y, Vec3::Z);
            acts.put = Some((feet, yaw, pitch));
        }
        if self.pushed > PUSHES && aside.abs() < 0.012 {
            self.steps_on(facts, acts);
        }
    }

    fn steps_on(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        self.wall = true;
        self.pushed = 0.0;
        // The eyes stay where they are and see what they saw: only down is elsewhere now.
        let x = (facts.eye.x - TOWER.x).clamp(-1.2, 1.2);
        let up = Vec3::NEG_Z;
        acts.footing = Footing::air(1.0).on(up);
        let (yaw, pitch) = heading(facts.look, up, Vec3::Y);
        acts.put = Some((TOWER + Vec3::new(x, facts.eye.y, 0.0), yaw, pitch));
    }
}

/// How far the plant's holder has sunk is felt by whoever looks at it: it dips a little and swings.
pub fn swings(since: f32) -> f32 {
    0.10 * (-since * 1.1).exp() * (since * 4.0).sin() * ease(since * 3.0)
}

/// The heading and the pitch of somebody for whom `up` is up and who looks along `look`; whoever looks
/// straight up or down faces `ahead`.
fn heading(look: Vec3, up: Vec3, ahead: Vec3) -> (f32, f32) {
    let own = crate::player::stance(up).inverse();
    let look = own * look;
    let level = if look.with_y(0.0).length() > 0.08 {
        look
    } else {
        own * ahead
    };
    let yaw = crate::zone::yaw_towards(Vec3::ZERO, level.with_y(0.0));
    (yaw, look.y.clamp(-1.0, 1.0).asin())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The weight of the pot is enough: the holder sinks towards the wall as the lid opens, never
    /// through it, and the lid passes under the crane.
    #[test]
    fn the_rope_pulls_the_lid_open() {
        let mut was = holder(0.0).z;
        for k in 1..=40 {
            let open = OPENS * k as f32 / 40.0;
            let z = holder(open).z;
            assert!(z >= was - 1e-3, "it rises again at {open}");
            assert!(z < TOWER.z - 0.35, "it is in the wall at {open}");
            was = z;
            let edge = hinge() + Quat::from_rotation_x(open) * Vec3::NEG_Y * 2.0;
            assert!(TOWER.z - edge.z < ARM - 0.12, "the lid strikes the crane");
        }
        assert!(was - holder(0.0).z > 0.4, "{}", was - holder(0.0).z);
    }
}
