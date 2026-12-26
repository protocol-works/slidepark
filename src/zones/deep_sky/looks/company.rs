//! Who is here. Nobody says anything and nobody needs anything; but whoever watches them knows more:
//!
//! - One on the lawn points up at the star on the lamp post for as long as it is there. After that they let go
//!   of a pebble and take it again, over and over. In whichever world it was taken last, that is how it falls.
//! - One on the rock catches the falling star in a net, over and over; it slips through every time.
//! - Six swim in a ring and do what the player did a moment ago, one after the other.
//! - One hangs on a parasol and drifts past her, down through the night and up through the sea.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::plan::{self, CAUGHT, GLOWS, ISLANDS, LAWN, NET, STAND, STREAK, TOWER};
use super::super::state::thing::At;
use super::super::state::{FALLING, Sky};
use super::parasol;
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::Act;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};

const PEBBLE: usize = 0;
const CATCHER: usize = 1;
const FLOATS: usize = 2;
const SWIMMERS: usize = 3;
const RING: usize = 6;
const ALL: usize = SWIMMERS + RING;

const CAST: [Outfit; ALL] = [
    Outfit::new(Top::Print(0xffd9b0), Bottom::Shorts(0xe9e2d0)).socks(),
    Outfit::new(
        Top::Shirt {
            cloth: 0x2f7f74,
            trim: Some(0xf0e8d8),
        },
        Bottom::Shorts(0x3a4a78),
    )
    .socks(),
    Outfit::new(Top::Dress(0xffc9c0), Bottom::Nothing).bands(0xf2e6c8),
    swims(0xe8543a),
    swims(0xf2c23a),
    swims(0x2f9fb8),
    swims(0xe8543a),
    swims(0xf2c23a),
    swims(0x2f9fb8),
];

const fn swims(ring: u32) -> Outfit {
    Outfit::new(
        Top::Shirt {
            cloth: 0xf2ece0,
            trim: None,
        },
        Bottom::Shorts(ring),
    )
    .bands(ring)
    .ring(ring)
}

/// Where the one with the pebble stands, and which way they look: at whoever arrives.
const SHOWS: Vec3 = Vec3::new(3.3, 0.0, 16.2);
/// Where the one with the net stands on their rock.
const CATCHES: Vec3 = Vec3::new(-1.45, 0.0, -1.55);
/// How long the cane is from the lower hand to the hoop, and how wide the hoop and how deep the bag is.
const CANE: f32 = 1.85;
const BAG: (f32, f32) = (0.34, 0.52);
/// How fast a pebble rises or falls, metres per second, and how far before they take it again.
const PACE: f32 = 0.55;
const FAR: (f32, f32) = (0.95, 0.80);

/// The pebble of the one on the lawn.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pebble {
    /// In their hand, for so many seconds; they took it in the sea or in the air.
    Held { wet: bool, left: f32 },
    /// On its way, so many metres over their hand.
    Falls { wet: bool, off: f32 },
    /// They reach for it.
    Taken { off: f32, k: f32 },
}

impl Pebble {
    fn step(self, wet: bool, dt: f32) -> Self {
        match self {
            Self::Held { wet: own, left } if left > dt => Self::Held {
                wet: own,
                left: left - dt,
            },
            Self::Held { wet: own, .. } => Self::Falls { wet: own, off: 0.0 },
            Self::Falls { wet: own, off } => {
                let off = off + if own { PACE } else { -PACE } * dt;
                if off > FAR.0 || off < -FAR.1 {
                    Self::Taken { off, k: 0.0 }
                } else {
                    Self::Falls { wet: own, off }
                }
            }
            Self::Taken { off, k } if k < 1.0 => Self::Taken {
                off,
                k: (k + dt / 0.9).min(1.0),
            },
            Self::Taken { .. } => Self::Held { wet, left: 1.5 },
        }
    }

    /// How far over the hand it is.
    fn off(self) -> f32 {
        match self {
            Self::Held { .. } => 0.0,
            Self::Falls { off, .. } => off,
            Self::Taken { off, k } => off * (1.0 - k * k * (3.0 - 2.0 * k)),
        }
    }
}

/// What the player did in one tenth of a second.
#[derive(Clone, Copy, Debug)]
struct Did {
    up: f32,
    way: f32,
    /// Whether they looked or swam down.
    dives: bool,
    /// Whether they did anything much.
    moved: bool,
}

/// How many tenths of a second the ring remembers, and how many each is behind the one before.
const KEEPS: usize = 48;
const LATE: usize = 6;
/// The middle of their ring, and how wide it is.
const MIDDLE: Vec3 = Vec3::new(9.6, 5.2, 15.2);
const WIDE: f32 = 2.3;

/// All of them.
pub struct Company {
    who: Holiday,
    guests: [Casual; ALL],
    pebble: Pebble,
    stone: NodeId,
    net: NodeId,
    parasol: parasol::Parasol,
    did: [Did; KEEPS],
    at: usize,
    tenth: f32,
    ring: f32,
    drifts: f32,
    then: f32,
}

impl Company {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let who = Holiday::new(scene, &CAST);
        let rock = ISLANDS[NET].at;
        let board = ISLANDS[TOWER].at;
        let guests = std::array::from_fn(|k| match k {
            PEBBLE => Casual::on_foot(SHOWS, PI + 0.62),
            CATCHER => Casual::on_foot(rock + CATCHES, 0.75),
            FLOATS => Casual::on_foot(floats(0.3), 0.0),
            // By night they queue on the grass for the diving board.
            _ => Casual::on_foot(queue(board, k - SWIMMERS), 0.0),
        });
        let mut ball = Parts::new();
        ball.egg(Vec3::new(0.050, 0.038, 0.044), Vec3::ZERO, Quat::IDENTITY);
        let grey = plain(0x8c8880, 0.75, 0.0);
        let stone = scene.add(Mesh::new(Geometry::custom(ball.mesh()), grey).with_name("pebble"));
        let net = net(scene, ctx)?;
        let parasol = parasol::add(scene, ctx, Transform::from_translation(floats(0.3)))?;
        let still = Did {
            up: 0.0,
            way: 0.0,
            dives: false,
            moved: false,
        };
        Ok(Self {
            who,
            guests,
            pebble: Pebble::Held {
                wet: false,
                left: 2.5,
            },
            stone,
            net,
            parasol,
            did: [still; KEEPS],
            at: 0,
            tenth: 0.0,
            ring: 0.0,
            drifts: 0.30,
            then: 0.0,
        })
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        self.pebbles(scene, dt, sky);
        self.catches(scene, dt, sky);
        self.drifts(scene, time, dt, sky);
        self.swims(dt, sky);
        for guest in &mut self.guests {
            guest.step(dt, time * 0.9);
        }
        let guests = &self.guests;
        self.who.draw(scene, |k| guests.get(k).copied());
    }

    /// The pebble, and whoever it belongs to.
    fn pebbles(&mut self, scene: &mut Scene, dt: f32, sky: &Sky) {
        // Up there, where nobody looks who has just come.
        let star = &sky.things[1];
        let shows = star.untouched();
        scene.set_visible(self.stone, !shows);
        self.guests[PEBBLE].watch(shows.then_some(star.pose.position));
        if shows {
            self.guests[PEBBLE].act(Act::Point(star.pose.position));
            return;
        }
        self.pebble = self.pebble.step(sky.wet, dt);
        let guest = &mut self.guests[PEBBLE];
        let front = SHOWS + Quat::from_rotation_y(guest.facing()) * Vec3::new(0.05, 1.12, -0.52);
        let off = self.pebble.off();
        // The hand goes after it, and brings it back.
        let reach = if matches!(self.pebble, Pebble::Taken { .. }) {
            front + Vec3::Y * off
        } else {
            front
        };
        guest.act(Act::Offer(reach));
        let at = match self.pebble {
            Pebble::Falls { off, .. } => front + Vec3::Y * (0.05 + off),
            _ => guest.palm() + Vec3::Y * 0.05,
        };
        if let Some(place) = scene.transform_mut(self.stone) {
            place.position = at;
            place.rotation = Quat::from_rotation_y(off * 2.0);
        }
    }

    /// The net goes out to the star as it comes, holds it for a while, and has a hole in it; then they feel for
    /// what is missing over their collar.
    fn catches(&mut self, scene: &mut Scene, dt: f32, sky: &Sky) {
        let star = &sky.things[FALLING];
        let guest = &mut self.guests[CATCHER];
        // In the sea it is slow, and they show whoever is with them where it is.
        let sinks = matches!(star.at, At::Sinks(_)).then_some(star.pose.position);
        let passed = star.passed().filter(|_| !sky.wet);
        // From where it can be seen first to where it is held.
        let k = passed.map_or(0.0, |t| ((t - 0.3) / (STREAK - 0.7)).clamp(0.0, 1.0));
        let out = k * k * (3.0 - 2.0 * k);
        let holds = passed.is_some_and(|t| t < STREAK + GLOWS + 0.3);
        guest.watch(Some(match sinks {
            Some(star) => star,
            None if sky.wet => sky.eye,
            None => CAUGHT,
        }));
        guest.act(match (sinks, passed) {
            (Some(star), _) => Act::Point(star),
            _ if sky.wet => Act::Hang,
            (_, Some(_)) if holds => Act::Raise(CAUGHT),
            (_, Some(_)) => Act::Pat,
            _ => Act::Shade,
        });
        let hand = guest.palm();
        let rests = Quat::from_rotation_y(guest.facing()) * Quat::from_rotation_x(-0.30);
        // Along the cane from the hands to the star, its bag hanging down.
        let way = (CAUGHT - hand).normalize_or(Vec3::Y);
        let down = (Vec3::NEG_Y - way * way.dot(Vec3::NEG_Y)).normalize_or(Vec3::Z);
        let holding = Quat::from_mat3(&relic::glam::Mat3::from_cols(way.cross(down), way, down));
        let out = if holds { out } else { 0.0 };
        let turn = rests.slerp(holding, out);
        // The hoop is under the star, wherever along the cane the hands are.
        let at = hand.lerp(CAUGHT - down * 0.16 - way * CANE, out);
        if let Some(place) = scene.transform_mut(self.net) {
            let slow = if holds { 14.0 } else { 5.0 };
            place.position += (at - place.position) * (1.0 - (-dt * 14.0).exp());
            place.rotation = place.rotation.slerp(turn, 1.0 - (-dt * slow).exp());
        }
    }

    /// Down in the air, up in the water, round behind her.
    fn drifts(&mut self, scene: &mut Scene, time: f32, dt: f32, sky: &Sky) {
        let pace = if sky.wet { -1.0 / 62.0 } else { 1.0 / 54.0 };
        self.drifts = (self.drifts + dt * pace).rem_euclid(1.0);
        let sway = Vec3::new((time * 0.6).sin() * 0.25, 0.0, (time * 0.47).cos() * 0.2);
        let hand = floats(self.drifts) + sway;
        let guest = &mut self.guests[FLOATS];
        guest.slide(hand - Vec3::Y * 1.86);
        guest.act(Act::Raise(hand + Vec3::Y * 0.4));
        guest.watch(Some(sky.eye));
        let lean = Quat::from_rotation_z(0.07 * (time * 0.6).cos());
        let beat = if sky.wet {
            0.72 + 0.28 * (time * 1.9).sin()
        } else {
            1.0
        };
        parasol::show(scene, self.parasol, hand, lean, beat, sky.wet);
    }

    /// The six.
    fn swims(&mut self, dt: f32, sky: &Sky) {
        self.tenth += dt;
        if self.tenth >= 0.1 {
            self.tenth -= 0.1;
            let last = self.did[self.at];
            self.at = (self.at + 1) % KEEPS;
            let moved =
                sky.flight != super::super::state::air::Flight::Own || sky.pace.length() > 0.6;
            let up = (last.up * 0.93 + sky.pace.y * 0.13).clamp(-1.6, 1.9);
            self.did[self.at] = Did {
                up,
                way: (-sky.look.x).atan2(-sky.look.z),
                dives: sky.look.y < -0.62 || sky.pace.y < -1.6,
                moved,
            };
        }
        self.ring = (self.ring + dt * TAU / 40.0) % TAU;
        let foot = ISLANDS[TOWER].at;
        for k in 0..RING {
            let guest = &mut self.guests[SWIMMERS + k];
            if !sky.wet {
                guest.slide(queue(foot, k));
                guest.topple(false);
                guest.act(Act::Hang);
                guest.watch(Some(plan::BOARD + Vec3::Y));
                guest.tap(k % 2 == 0);
                continue;
            }
            let did = self.did[(self.at + KEEPS - (k + 1) * LATE) % KEEPS];
            let a = self.ring + did.way * 0.5 + k as f32 / RING as f32 * TAU;
            let at = MIDDLE + Vec3::new(a.cos() * WIDE, did.up - 0.9, a.sin() * WIDE);
            let was = guest.stands().0;
            // From one tenth of a second to the next they glide.
            let near = was.distance(at) < 6.0;
            guest.slide(if near {
                was + (at - was) * (1.0 - (-dt * 5.0).exp())
            } else {
                at
            });
            guest.watch(Some(MIDDLE));
            guest.tap(false);
            guest.topple(did.dives);
            guest.act(if did.moved { Act::Dance } else { Act::ClapHigh });
        }
    }
}

/// Where everybody stands who stands on an island.
#[cfg(test)]
pub fn standing() -> Vec<Vec3> {
    let board = (0..RING).map(|k| queue(ISLANDS[TOWER].at, k));
    [SHOWS, ISLANDS[NET].at + CATCHES]
        .into_iter()
        .chain(board)
        .collect()
}

/// Number `k` of those who wait for the board.
fn queue(foot: Vec3, k: usize) -> Vec3 {
    let k = k as f32;
    foot + Vec3::new(1.5 + 0.35 * (k * 0.9).sin(), 0.0, 0.6 - 0.72 * k + 1.4)
}

/// Where the hand on the parasol is, `k` of the way down: from behind her back, round her head and down
/// into the cloud.
fn floats(k: f32) -> Vec3 {
    let a = -2.5 + 1.9 * k;
    let stand = ISLANDS[STAND].at;
    Vec3::new(
        stand.x + 13.5 * (a + 0.6).cos(),
        33.0 - 45.0 * k,
        stand.z + 8.0 + 15.0 * a.sin().min(0.4),
    )
}

/// A landing net: a cane, a hoop of brass and a bag of cord.
fn net(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let node = scene.add_group("net", Transform::from_translation(ISLANDS[LAWN].at));
    let mut cane = Parts::new();
    cane.rod(Vec3::Y * -0.35, Vec3::Y * 1.45, 0.013, 8);
    let mut brass = Parts::new();
    brass.cone(Vec3::Y * 1.38, Vec3::Y * 1.52, 0.021, 0.017, 10);
    let hoop = Vec3::Y * CANE;
    brass.ring(hoop, Vec3::Z, BAG.0, 0.009);
    let mut cord = Parts::new();
    let bag = |a: f32, k: f32| {
        let r = BAG.0 * (1.0 - k * k).max(0.0).sqrt();
        hoop + Vec3::new(a.cos() * r, a.sin() * r, BAG.1 * k)
    };
    for i in 0..18 {
        for side in [-1.0, 1.0] {
            let line: Vec<Vec3> = (0..=6)
                .map(|j| {
                    let k = j as f32 / 6.0;
                    bag(i as f32 / 18.0 * TAU + side * k * 1.1, k)
                })
                .collect();
            for pair in line.windows(2) {
                cord.rod(pair[0], pair[1], 0.0022, 4);
            }
        }
    }
    let wood = (ctx.assets.material(scene, "whale", "plank", 1.0)?).with_rim(0.0);
    for (parts, look, name) in [
        (cane, wood, "net-cane"),
        (brass, plain(0xc9a25a, 0.35, 1.0), "net-hoop"),
        (cord, plain(0xe8e4d8, 0.9, 0.0), "net-bag"),
    ] {
        scene.add_mesh_to(
            node,
            Mesh::new(Geometry::custom(parts.mesh()), look).with_name(name),
        );
    }
    Ok(node)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rule as the pebble shows it: the first time it is let go after the world has changed it
    /// still falls the old way, and from the second time on the new.
    #[test]
    fn a_pebble_falls_as_where_it_was_taken() {
        let mut pebble = Pebble::Held {
            wet: false,
            left: 0.5,
        };
        let mut ways = Vec::new();
        let mut was = pebble;
        for tick in 0..60 * 14 {
            pebble = pebble.step(tick > 10, 1.0 / 60.0);
            if let (Pebble::Held { .. }, Pebble::Falls { wet, .. }) = (was, pebble) {
                ways.push(wet);
            }
            was = pebble;
        }
        assert!(ways.len() > 2, "{ways:?}");
        assert!(!ways[0] && ways[1..].iter().all(|wet| *wet), "{ways:?}");
    }
}
