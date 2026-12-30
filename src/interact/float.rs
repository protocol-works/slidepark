//! What loose things do besides fall: float in water, hang in the air and give way to the player.
//!
//! The rigid bodies are the engine's; these functions only add the forces it does not know of.

use relic::physics::RigidBody;
use relic::prelude::*;

use super::current::{self, Current};
use super::fall::Fall;
use super::runtime::Walker;
use super::spec::{Item, Water};

/// Most bodies of water in one zone.
pub const MOST_WATERS: usize = 4;
/// Seconds after which a thing that was put down bobs as if it had always been there.
pub const SETTLED: f32 = 4.0;
/// The pull of the earth, metres per second squared, as the physics has it.
pub const GRAVITY: f32 = 9.81;
/// How fast water takes the speed out of what it carries, per second: along, and turning.
const DRAG: f32 = 2.2;
const TURN_DRAG: f32 = 3.2;
/// How hard water lays a flat thing flat, as an angular acceleration: it rocks about twice a
/// second and comes to rest in two.
const RIGHTING: f32 = 16.0;
/// How far from upright (as a sine) a thing afloat may be and still go to sleep.
const LEVEL: f32 = 0.12;
/// Radius and height of the player, as loose things feel them.
const BODY_RADIUS: f32 = 0.3;
const BODY_HEIGHT: f32 = 1.75;

/// The slow rise and fall of a thing afloat, `still` seconds after it was let go: in the air or,
/// less of it, on water. Every item has its own time.
pub fn bob(time: f32, index: usize, still: f32, on_water: bool) -> Vec3 {
    let phase = index as f32 * 2.399;
    let settled = (still / SETTLED).clamp(0.0, 1.0);
    let (rise, rate) = if on_water { (0.012, 1.7) } else { (0.045, 0.8) };
    let swell = (time * rate + phase).sin() + 0.35 * (time * rate * 1.7 + phase * 2.0).sin();
    Vec3::Y * (rise * swell * settled * settled)
}

/// Pushes `item`, whose body is `body`, out of the way of the walking player, at their pace and
/// a little more. `up` is where their head is.
pub fn push(body: &mut RigidBody, item: &Item, walker: &Walker, up: Vec3) {
    let half = item.half.abs();
    let (tall, round) = (half.dot(up.abs()), Vec3::ONE - up.abs());
    let reach = BODY_RADIUS
        + if item.nature.ball {
            half.x
        } else {
            (half * round).max_element()
        };
    let to = body.position - walker.feet;
    let high = to.dot(up);
    if high < -tall || high > BODY_HEIGHT + tall {
        return;
    }
    let flat = to * round;
    let distance = flat.length();
    if distance > reach {
        return;
    }
    let pace = walker.velocity * round;
    let away = flat.normalize_or(pace.normalize_or(up.any_orthonormal_vector()));
    let wanted = pace.dot(away) * 1.35;
    // Standing beside a thing does not move it.
    if wanted < 0.25 {
        return;
    }
    let has = body.linear_velocity.dot(away);
    if has < wanted {
        body.wake_up();
        body.linear_velocity += away * (wanted - has);
        if item.nature.gravity > 0.0 && item.nature.ball {
            // The toe gets a little under a ball.
            body.linear_velocity += up * (0.12 * wanted);
        }
    }
}

/// Gives `item`, which falls as `said` or by its nature, its weight, lifts and slows it by the water it
/// is in over `dt` seconds, and returns which that is.
/// `tides` shifts the surface of each, and `currents` say where one of them runs.
pub fn water(
    body: &mut RigidBody,
    item: &Item,
    said: Option<Fall>,
    waters: &[Water],
    tides: &[f32; MOST_WATERS],
    currents: &[Current],
    dt: f32,
) -> Option<usize> {
    let half = item.half.abs();
    // Its height as it lies.
    let tall = if item.nature.ball {
        half.x
    } else {
        let up = body.rotation.inverse() * Vec3::Y;
        (up.abs() * half).element_sum()
    }
    .max(0.01);
    body.gravity_scale = said.map_or(item.nature.gravity, Fall::upright);
    // Half a step ahead, so that a light thing on stiff water neither gains nor loses by it.
    let at = body.position + body.linear_velocity * (0.5 * dt);
    let (index, sunk, up, flow) = waters
        .iter()
        .zip(tides)
        .enumerate()
        .take(MOST_WATERS)
        .find_map(|(index, (water, tide))| {
            let within = at.x > water.min.x
                && at.x < water.max.x
                && at.z > water.min.z
                && at.z < water.max.z;
            let flow = current::at(currents, index, at, half.x.max(half.z), *tide);
            let level = tide + flow.lift;
            let (deep, up) = if water.flipped {
                (at.y + tall - (water.min.y + level), -1.0)
            } else {
                (water.max.y + level - (at.y - tall), 1.0)
            };
            let bottom = if water.flipped {
                at.y - tall < water.max.y
            } else {
                at.y + tall > water.min.y
            };
            (within && bottom && deep > 0.0)
                .then(|| (index, (deep / (2.0 * tall)).min(1.0), up, flow))
        })?;
    let density = item.nature.density.max(0.05);
    // How much of its weight the water carries. A thing that floats high is as firmly in the hands
    // of the water as one that floats deep: there is less of it to move.
    let carried = (sunk / density).min(1.0);
    let turn = if item.nature.ball || density >= 1.0 {
        Vec3::ZERO
    } else {
        righting(body.rotation, item, flow.normal() * up)
    };
    // The lift comes off its weight, which the engine applies as evenly as any other: as a push of
    // its own it would keep a thing at rest from ever falling asleep.
    body.gravity_scale -= up * sunk / density;
    // Asleep level at its own waterline it stays asleep, until the water moves.
    if body.sleeping {
        // The share of it that is under when the water carries all its weight.
        let draught = density * said.map_or(1.0, |fall| fall.upright() * up);
        if draught >= 1.0 || ((sunk - draught).abs() < 0.12 && turn.length() < LEVEL) {
            return Some(index);
        }
        body.wake_up();
    }
    let grip = sunk.max(carried);
    let keeps = ((-DRAG * grip * dt).exp(), (-TURN_DRAG * grip * dt).exp());
    flow.take(body, keeps, carried, dt);
    body.angular_velocity += turn * (RIGHTING * carried * dt);
    Some(index)
}

/// The axis about which water turns `item`, which floats, to lie as it wants to, as long as the
/// sine of the angle it has to go. What has a keel comes upright; a flat thing comes to lie on
/// its broad side. `up` is the way the water pushes, square to its surface.
fn righting(rotation: Quat, item: &Item, up: Vec3) -> Vec3 {
    let half = item.half.abs();
    let thin = if item.nature.keel {
        Vec3::Y
    } else if half.x <= half.y && half.x <= half.z {
        Vec3::X
    } else if half.y <= half.z {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let axis = rotation * thin;
    let side = if item.nature.keel {
        // On the ceiling's water that is head down.
        up
    } else if axis.dot(up) < 0.0 {
        -up
    } else {
        up
    };
    let turn = axis.cross(side);
    if axis.dot(side) < 0.0 {
        // Most of the way over, it turns as hard as it ever does; dead upside down it has to go
        // one way or the other.
        turn.normalize_or(rotation * Vec3::Z)
    } else {
        turn
    }
}

/// How a flat round thing spins when it is thrown: about its own axis, with a little wobble.
/// Nothing for anything else.
pub fn spin(item: &Item, rotation: Quat) -> Option<Vec3> {
    let half = item.half.abs();
    let flat = half.y < 0.4 * half.x.min(half.z) && (half.x - half.z).abs() < 0.1 * half.x;
    flat.then(|| rotation * Vec3::new(0.5, 7.5, 0.0))
}

/// The velocity that carries a thing that falls as `fall` from `from` to `to`.
pub fn lob(from: Vec3, to: Vec3, fall: Fall) -> Vec3 {
    let way = to - from;
    let seconds = (way.length() / 9.5).clamp(0.22, 1.5);
    way / seconds - fall.pull() * (0.5 * GRAVITY * seconds)
}
