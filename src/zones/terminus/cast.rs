//! Who else waits at Terminus: clothes of August 1988 with nobody in them. There are more of them on
//! every visit. One of them only ever walks upside down, in the other Terminus, where the player walks
//! in this one.

mod gardener;

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::double::Hangs;
use super::people::{Part, Role, WALL, YOU, long_sleeves, roles};
use super::plan::{self, MIDDLE, arch};
use super::shelter::MACHINE;
use super::state::{BALL, Leaf, Pole, RING, Terminus};
use super::stills;
use crate::zones::guests::summer::{Casual, Holiday, Outfit};
use crate::zones::guests::{Act, Bearing};

/// The name of the group of those who stand on the front of the tower, and where that is.
pub const ON_THE_WALL: &str = "terminus-on-the-wall";
pub fn on_the_wall() -> Transform {
    Transform::from_translation(plan::TOWER).with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
}

/// Everybody.
pub struct Cast {
    crowd: Holiday,
    roles: &'static [Role],
    here: Vec<Casual>,
    /// Those on the wall of the tower: up is out of it for them.
    lies: NodeId,
    wall: Holiday,
    gardener: Casual,
    /// Whether they have stepped aside for somebody.
    room: bool,
    /// Those overhead.
    over: Holiday,
    double: Casual,
    others: Vec<Casual>,
    /// Whom of the others one would miss up there: the number of their role.
    aloft: Vec<usize>,
    /// Whether everybody has been caught in the best moment of what they do.
    caught: bool,
    still: f32,
    was: Vec3,
    then: f32,
}

impl Cast {
    /// Lets everybody in. `overhead` is the group of the other Terminus.
    pub fn new(scene: &mut Scene, overhead: NodeId) -> Self {
        let roles = roles();
        let here: Vec<Casual> = roles
            .iter()
            .map(|role| {
                let yaw = crate::zone::yaw_towards(role.at, role.to);
                let bearing = if matches!(role.part, Part::Sits | Part::Rests) {
                    Bearing::Seated
                } else {
                    Bearing::Standing
                };
                Casual::new(role.at, yaw, bearing)
                    .sized(role.size)
                    .ringed(role.wears.ring.is_some())
                    .holding(role.wears.holds.map(|(what, _)| what))
            })
            .collect();
        let wears: Vec<Outfit> = roles.iter().map(|role| role.wears).collect();
        let crowd = Holiday::new(scene, &wears);

        // The group comes before those it holds.
        let lies = scene.add_group(ON_THE_WALL, on_the_wall());
        let wall = Holiday::new(scene, &[WALL]);
        for node in wall.nodes().collect::<Vec<_>>() {
            scene.graph_mut().set_parent(node, Some(lies));
        }

        let double = std::iter::once(YOU);
        // In a crowd nobody counts them, and what is thrown about down here nobody throws up there.
        let aloft: Vec<usize> = (roles.iter().enumerate())
            .filter(|(k, role)| {
                let busy = role.at.distance(stills::JUGGLES) < 6.0 && role.from == 1;
                if role.from > 2 {
                    k % 8 == 0
                } else {
                    role.until > 0 && !busy
                }
            })
            .map(|(k, _)| k)
            .collect();
        let there = aloft.iter().map(|k| wears[*k]);
        let over = Holiday::new(scene, &double.chain(there).collect::<Vec<_>>());
        over.throws_no_shadow(scene);
        for node in over.nodes().collect::<Vec<_>>() {
            scene.graph_mut().set_parent(node, Some(overhead));
        }
        Self {
            crowd,
            others: here.clone(),
            aloft,
            caught: false,
            here,
            roles,
            lies,
            wall,
            gardener: Casual::on_foot(Vec3::new(-0.75, 0.0, plan::HATCH - 1.35), 0.0),
            room: false,
            over,
            double: Casual::on_foot(plan::arrival().position, 0.0).ringed(true),
            still: 0.0,
            was: Vec3::ZERO,
            then: 0.0,
        }
    }

    /// Moves everybody on to `time`. `hangs` is how the other Terminus does, and `below` how far the tower
    /// is from its place.
    pub fn show(
        &mut self,
        scene: &mut Scene,
        now: &Terminus,
        nobody: bool,
        hangs: Hangs,
        below: Vec3,
        time: f32,
    ) {
        if let Some(place) = scene.transform_mut(self.lies) {
            place.position = on_the_wall().position + below;
        }
        let mut left = (time - self.then).clamp(0.0, 0.25);
        self.then = time;
        while left > 1e-5 {
            let dt = left.min(1.0 / 60.0);
            left -= dt;
            self.step(dt, now, hangs);
        }
        if now.stopped() && !self.caught {
            self.catch(now, hangs);
        }
        self.caught = now.stopped();
        let there = |k: usize| {
            let role = &self.roles[k];
            !nobody && (role.from..=role.until).contains(&now.lit)
        };
        self.crowd.draw(scene, |k| there(k).then(|| self.here[k]));
        let waters = now.lit == 2;
        self.wall.draw(scene, |_| waters.then_some(self.gardener));
        // Too small to be seen on the first visit, and in a crowd nobody counts them.
        self.over.draw(scene, |k| match k.checked_sub(1) {
            None => (now.lit > 0).then_some(self.double),
            Some(slot) => {
                let k = self.aloft[slot];
                (now.lit > 0 && there(k)).then(|| self.others[k])
            }
        });
    }

    fn step(&mut self, dt: f32, now: &Terminus, hangs: Hangs) {
        let time = now.time;
        for (k, role) in self.roles.iter().enumerate() {
            if !(role.from..=role.until).contains(&now.lit) {
                continue;
            }
            for guest in [&mut self.here[k], &mut self.others[k]] {
                act(guest, role, now, time + k as f32 * 1.9, hangs);
                guest.step(dt, 0.0);
            }
        }
        self.gardens(dt, now);

        // Up there somebody goes where the player goes, and looks up when they stand still.
        let feet = now.feet.unwrap_or(plan::arrival().position).with_y(0.0);
        let moved = feet.distance(self.was);
        self.was = feet;
        self.still = if moved > 0.004 { 0.0 } else { self.still + dt };
        let way = now.eye.with_y(0.0) - self.double.stands().0.with_y(0.0);
        let yaw = if way.length() > 0.4 {
            crate::zone::yaw_towards(Vec3::ZERO, way)
        } else {
            self.double.facing()
        };
        self.double.go(feet, 3.4, yaw);
        self.double
            .watch((self.still > 1.2).then(|| hangs.back(now.eye)));
        // On the last visit there is one hand up, and that is not theirs.
        self.double
            .act(if self.still > 4.0 && self.still < 8.0 && now.lit < 3 {
                Act::Wave
            } else {
                Act::Rest
            });
        self.double.step(dt, 0.0);
    }
}

impl Cast {
    /// Lets those who have something in the air come to the best moment of it, before anybody sees them.
    fn catch(&mut self, now: &Terminus, hangs: Hangs) {
        const RUN_UP: usize = 90;
        let mut then = now.clone();
        then.beside = false;
        for (role, guest) in self.roles.iter().zip(&mut self.here) {
            let Some(best) = best(role.part) else {
                continue;
            };
            for k in (0..=RUN_UP).rev() {
                then.time = best - k as f32 / 60.0;
                act(guest, role, &then, then.time, hangs);
                guest.step(1.0 / 60.0, 0.0);
            }
        }
    }

    /// Where the one with the oranges stands, and which way.
    pub fn juggler(&self) -> (Vec3, f32) {
        (stills::JUGGLES, self.doing(Part::Juggles).facing())
    }

    /// Where the ice cream is.
    pub fn cone(&self) -> Vec3 {
        self.doing(Part::Licks).palm()
    }

    fn doing(&self, part: Part) -> &Casual {
        let k = self.roles.iter().position(|role| role.part == part);
        &self.here[k.unwrap_or(0)]
    }
}

/// How far whoever points at something is turned to the left of it, in radians.
const SIDEWAYS: f32 = 0.7;
/// How far to either side she reaches who waves, in metres, though her arm does not get there before it turns round, and
/// how fast, in radians a second.
const WAVES: (f32, f32) = (0.27, 5.6);

/// When what somebody has in the air is at its best, if they have.
fn best(part: Part) -> Option<f32> {
    match part {
        Part::Throws(_) => Some(stills::thrown()),
        Part::Jumps => Some(stills::jumped()),
        Part::Juggles | Part::Licks => Some(3.0),
        _ => None,
    }
}

/// What `role` does now.
fn act(guest: &mut Casual, role: &Role, now: &Terminus, time: f32, hangs: Hangs) {
    // Everybody looks at whoever is where they are, in the other one.
    let aloft = |at: Vec3| hangs.over(at);
    let looks = |k: f32| (time * k).sin() > 0.25;
    let whim = (role.at.x * 7.3 + role.at.z * 3.1).sin().abs();
    let (sees, does) = match role.part {
        // Something is growing up there.
        Part::Wonders
        | Part::Queues
        | Part::Boards
        | Part::Pays
        | Part::Sits
        | Part::Rests
        | Part::Chats(_)
            if now.lit > 0 && (0.8 + whim * 1.2..10.5 + whim * 2.0).contains(&now.here) =>
        {
            let up = MIDDLE + Vec3::Y * (9.0 + now.here);
            let shades = !matches!(role.part, Part::Sits | Part::Rests) && whim > 0.55;
            let up_there = shades && now.lit < 3;
            (Some(up), if up_there { Act::Shade } else { Act::Hang })
        }
        // And then something comes up over there, and everybody turns to it.
        Part::Wonders | Part::Queues | Part::Chats(_)
            if now.lit > 2 && (10.5..19.5).contains(&now.here) =>
        {
            let clock = plan::CLOCK + Vec3::Y * super::clock::HEART;
            guest.go(role.at, 0.6, crate::zone::yaw_towards(role.at, clock));
            (Some(clock), Act::Hang)
        }
        Part::Rests => (
            Some(if looks(0.17) {
                plan::CLOCK + Vec3::Y * 2.0
            } else {
                now.eye
            }),
            Act::Rest,
        ),
        // They keep their hands to themselves: tonight a hand that is up means something.
        Part::Chats(with) => {
            guest.go(role.at, 0.6, crate::zone::yaw_towards(role.at, with));
            let listens = (now.time * 0.13 + whim).fract() < 0.5;
            let does = if listens { Act::Hang } else { Act::Rest };
            (Some(with + Vec3::Y * 1.2), does)
        }
        // The ball lies on both hands, and somebody might like to throw it at that board.
        Part::Offers => {
            let ball = now.ball.unwrap_or(now.eye);
            if now.taken(BALL) {
                (Some(super::shelter::BOARD), Act::Hang)
            } else {
                // To whoever comes, and to where it is wanted.
                let sees = if looks(0.8) {
                    super::shelter::BOARD
                } else {
                    now.eye
                };
                (Some(sees), Act::Want(ball))
            }
        }
        Part::Points => {
            let mouth = arch(0) + Vec3::Y * plan::HIGH;
            if now.beside && now.basket == Leaf::Shut {
                // What wants to go up, and where it is wanted.
                let beat = (time * 0.11).fract();
                let ring = if now.taken(RING) {
                    now.carried.unwrap_or(plan::hook())
                } else {
                    super::props::buoy().position
                };
                let to = if beat < 0.5 { ring } else { mouth };
                guest.watch(Some(to));
                guest.act(if (beat * 2.0).fract() < 0.82 {
                    Act::Point(to)
                } else {
                    Act::Rest
                });
                return;
            }
            let shows = now.basket == Leaf::Shut && (time * 0.13).fract() < 0.55;
            let sees = if now.pole == Pole::Bare || shows {
                mouth
            } else {
                plan::CAUGHT
            };
            (
                Some(sees),
                if shows { Act::Point(mouth) } else { Act::Rest },
            )
        }
        // Somebody has taken the step the feet were on.
        Part::Sits if !now.stool => {
            let was = super::props::lent()[1].position;
            (
                Some(if looks(0.5) { was } else { now.eye }),
                if (time * 0.16).fract() < 0.4 {
                    Act::Want(was + Vec3::Y * 0.6)
                } else {
                    Act::Rest
                },
            )
        }
        Part::Sits => (
            Some(if looks(0.2) {
                super::shelter::CLOCK
            } else {
                plan::TOWER + Vec3::Y * 9.0
            }),
            if (time * 0.07).fract() < 0.18 {
                Act::Watch
            } else {
                Act::Rest
            },
        ),
        Part::Pays => (
            Some(MACHINE + Vec3::Y * 1.1),
            if looks(0.5) {
                Act::Offer(MACHINE + Vec3::Y * 1.0)
            } else {
                Act::Rest
            },
        ),
        Part::Boards => (
            Some(if looks(0.17) {
                Vec3::new(0.0, 1.5, 3.0)
            } else {
                plan::stair(8).0
            }),
            Act::Hang,
        ),
        Part::Again => {
            let palm = super::people::PALMS[usize::from(now.lit > 2)];
            let far = now.eye.distance(palm);
            let near = far < 4.6;
            // On the last visit it is up until somebody has clapped it.
            let shown = now.lit > 2;
            if now.clapped < 2.4 {
                (Some(now.eye), Act::Dance)
            } else if now.clapped < 90.0 && shown {
                // Hers has been clapped, and she looks where everybody points.
                let clock = plan::CLOCK + Vec3::Y * super::clock::HEART;
                (Some(now.shows().unwrap_or(clock)), Act::Rest)
            } else if now.clapped < 90.0 {
                let up = plan::TOWER + Vec3::Y * plan::HATCH;
                (Some(up), Act::Point(up))
            } else if near || shown {
                // An open hand, up and close to its sleeve. It moves, as one does that is waiting. On the last visit
                // she waves with the whole of her arm, until somebody is there to clap it.
                let (wide, fast) = if shown {
                    (
                        0.05 + WAVES.0 * super::state::ease((far - 2.0) / 2.0),
                        WAVES.1,
                    )
                } else {
                    (0.06, 2.5)
                };
                let across = (now.eye - palm)
                    .with_y(0.0)
                    .normalize_or(Vec3::Z)
                    .cross(Vec3::Y);
                let at = palm + across * wide * (time * fast).sin();
                (Some(now.eye), Act::Take { left: false, at })
            } else {
                // Still at it: that is how one did the stair.
                (Some(plan::stair(5).0), Act::Rest)
            }
        }
        Part::Rings => {
            // At the rope as long as that has not been pulled, and then at what is left.
            let next = if now.clock.knows()[0] {
                now.clock.next()
            } else {
                Some(plan::KNOT)
            };
            let to = next.unwrap_or(plan::CLOCK + Vec3::Y * 3.0);
            if now.clock.knows()[0] {
                guest.go(role.at, 0.6, crate::zone::yaw_towards(role.at, to));
            }
            let points = next.is_some() && (now.shows().is_some() || to == plan::KNOT);
            (Some(to), if points { Act::Point(to) } else { Act::Rest })
        }
        Part::Conducts => {
            let beat = (time * 0.12).fract();
            match now.pole {
                Pole::Up if beat < 0.5 => {
                    // As high as an arm goes, and once more, and it is not enough.
                    let up = 0.5 + 0.3 * (time * 2.4).sin();
                    (Some(plan::KNOT), Act::Point(plan::KNOT + Vec3::Y * up))
                }
                Pole::Up if beat < 0.62 => (Some(plan::KNOT), Act::Rest),
                // Nothing to be done. But there is somebody with a head.
                Pole::Up => (Some(now.eye), Act::Offer(plan::KNOT)),
                Pole::Falls(_) => (Some(now.tip()), Act::Clap),
                _ => (Some(now.eye), Act::Rest),
            }
        }
        // Somebody has walked off with their ball.
        Part::Throws(_) if now.taken(BALL) => {
            let ball = now.ball.unwrap_or(now.eye);
            let asks = (time * 0.21).fract() < 0.45;
            (Some(ball), if asks { Act::Want(ball) } else { Act::Hang })
        }
        Part::Throws(own) => {
            let (ball, to, flies) = now.throws();
            let mine = match flies {
                Some(k) if to == own => k > 0.35,
                Some(k) => k < 0.22,
                None => to == own,
            };
            (Some(ball), if mine { Act::Raise(ball) } else { Act::Hang })
        }
        Part::Juggles => {
            let turn = Quat::from_rotation_y(guest.facing());
            let beat = 0.03 * (now.time * 10.5).sin();
            let hands = turn * Vec3::new(0.0, 1.03 + beat, -0.42);
            (None, Act::Raise(role.at + hands))
        }
        Part::Jumps => {
            guest.slide(role.at + Vec3::Y * now.jumps());
            (Some(now.throws().0), Act::Dance)
        }
        Part::Licks => (
            Some(if now.scoop == stills::Scoop::Sits {
                now.throws().0
            } else {
                role.at + Vec3::new(0.3, 0.0, 0.2)
            }),
            Act::Hang,
        ),
        Part::Wonders | Part::Queues if now.shows().is_some() => {
            let at = now.shows().unwrap_or(role.at);
            // They turn one after the other, and not all of them have a finger for it.
            let turned = now.clock.count() == 0 || now.clock.since() > 2.2 + whim * 1.6;
            let to = crate::zone::yaw_towards(role.at, at);
            if turned && long_sleeves(&role.wears) {
                // Half turned away from it, or from behind one would not see the arm for the back.
                guest.go(role.at, 0.6, to + SIDEWAYS);
                (None, Act::Point(at))
            } else {
                if turned {
                    guest.go(role.at, 0.6, to);
                }
                (Some(if turned { at } else { now.eye }), Act::Rest)
            }
        }
        Part::Wonders => (
            Some(aloft(role.at)),
            if looks(0.23) && long_sleeves(&role.wears) {
                Act::Shade
            } else {
                Act::Rest
            },
        ),
        Part::Queues => (
            Some(if looks(0.31) {
                plan::CLOCK + Vec3::Y * 3.0
            } else {
                aloft(role.at)
            }),
            if now.clock.done() {
                Act::Dance
            } else if whim < 0.5 {
                Act::Hang
            } else {
                Act::Rest
            },
        ),
    };
    guest.watch(sees);
    guest.act(does);
}
