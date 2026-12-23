//! Who else waits at Terminus: clothes of August 1988 with nobody in them. There are more of them on
//! every visit. One of them only ever walks upside down, in the other Terminus, where the player walks
//! in this one.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::double::Hangs;
use super::plan::{self, MIDDLE, SHELTER, SHELTER_HALF, THROUGH, arch};
use super::shelter::MACHINE;
use super::state::{Leaf, Pole, Terminus};
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};
use crate::zones::guests::{Act, Bearing};

/// Where the one in pink holds up a hand.
pub const PALM: Vec3 = Vec3::new(-15.36, 1.50, 11.62);

const WHITE: u32 = 0xf2eee4;
const DENIM: Bottom = Bottom::Trousers(0x55749a);

const fn blouson(cloth: u32, trim: u32, bottom: Bottom) -> Outfit {
    Outfit::new(Top::Blouson { cloth, trim }, bottom)
}

const fn shirt(cloth: u32, trim: Option<u32>, bottom: Bottom) -> Outfit {
    Outfit::new(Top::Shirt { cloth, trim }, bottom)
}

/// What the player wears, as the lap before showed them, and in the pink of the wash.
const YOU: Outfit = shirt(0xf0dc86, None, Bottom::Trousers(0x86a3bf))
    .bands(0xf0a83c)
    .ring(0xf2c62e);
const PINK: Outfit = shirt(0xf2a8b4, None, Bottom::Trousers(0xd89aa8))
    .bands(0xf0a83c)
    .ring(0xf2c62e);

/// What somebody is there for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// The conductor, who would like to pull the rope and is a head too short.
    Conducts,
    /// Under the first arch, showing where the slide is.
    Points,
    /// On the bench in the waiting room, the feet against a step that belongs elsewhere.
    Sits,
    /// At the ticket machine.
    Pays,
    /// Beside the tram, waiting to be let on.
    Boards,
    /// Between the things on the setts, looking up.
    Wonders,
    /// The one from the last visit but one, who does what was done then.
    Again,
    /// At the clock, in a queue.
    Queues,
}

/// Everybody on the setts: where, which way they look, the visit they are there from and the one they
/// have gone by, their clothes and their size.
struct Role {
    part: Part,
    at: Vec3,
    to: Vec3,
    from: u8,
    until: u8,
    wears: Outfit,
    size: f32,
}

fn roles() -> Vec<Role> {
    let role = |part, at, to, (from, until), wears, size| Role {
        part,
        at,
        to,
        from,
        until,
        wears,
        size,
    };
    let v = |x, z| Vec3::new(x, 0.0, z);
    let bench = SHELTER + Vec3::new(0.0, 0.0, SHELTER_HALF.y - 0.42);
    let clock = plan::CLOCK + Vec3::Y * 3.0;
    let mut all = vec![
        role(
            Part::Conducts,
            v(-1.72, 5.95),
            plan::KNOT,
            (0, 0),
            Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)),
            1.02,
        ),
        role(
            Part::Points,
            arch(0) - THROUGH[0] * 2.7 + THROUGH[0].cross(Vec3::Y) * 1.7,
            arch(0),
            (0, 0),
            shirt(0x6cbcd6, Some(WHITE), Bottom::Shorts(0x2f6fb4)).socks(),
            0.98,
        ),
        role(
            Part::Sits,
            bench + Vec3::X * 0.27,
            bench + Vec3::new(0.27, 0.0, -9.0),
            (0, 2),
            shirt(0xe6dcc4, Some(0xa8583c), Bottom::Trousers(0xb09a72)),
            1.03,
        ),
        role(
            Part::Pays,
            MACHINE - Vec3::Z * 0.62,
            MACHINE,
            (1, 1),
            blouson(0xeab0bc, 0x8fd0bd, DENIM),
            1.0,
        ),
        role(
            Part::Boards,
            v(-2.4, 6.6),
            v(0.0, 4.6),
            (1, 2),
            blouson(0x2aa4ac, 0xd24a92, Bottom::Trousers(0x2aa4ac)),
            1.0,
        ),
        role(
            Part::Again,
            v(-15.6, 12.2),
            v(-15.2, 0.0),
            (2, 2),
            PINK,
            0.97,
        ),
        role(
            Part::Wonders,
            v(-16.8, 2.4),
            v(-14.0, 19.0),
            (2, 2),
            Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e)).bands(WHITE),
            0.98,
        ),
    ];
    // On the last night everybody is there.
    let queue = [
        (-14.75, 3.3, blouson(0xb79ad8, 0xf0d060, DENIM), 1.01),
        (
            -15.0,
            4.5,
            blouson(0xf0ece2, 0xe0683c, Bottom::Trousers(0x86a3bf)),
            0.98,
        ),
        (
            -15.45,
            5.8,
            shirt(0x9ad0a0, Some(0x3c7a6a), Bottom::Trousers(0x6c7c8c)).bands(WHITE),
            1.04,
        ),
        (
            -16.1,
            6.9,
            shirt(0xe6dcc4, Some(0xa8583c), Bottom::Trousers(0xb09a72)),
            1.03,
        ),
        (
            -17.0,
            7.9,
            shirt(0x6cbcd6, Some(WHITE), Bottom::Shorts(0x2f6fb4)).socks(),
            0.72,
        ),
        (
            -17.6,
            8.6,
            Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e)).bands(WHITE),
            0.98,
        ),
        (-18.3, 10.2, blouson(0xeab0bc, 0x8fd0bd, DENIM), 1.0),
        (
            -17.6,
            11.8,
            blouson(0x2aa4ac, 0xd24a92, Bottom::Trousers(0x2aa4ac)),
            1.0,
        ),
    ];
    for (x, z, wears, size) in queue {
        all.push(role(Part::Queues, v(x, z), clock, (3, 3), wears, size));
    }
    for (x, z, wears) in [
        (-10.2, 11.6, shirt(0xf0c8a0, Some(WHITE), DENIM)),
        (-9.6, 12.6, blouson(0xe0683c, WHITE, DENIM)),
        (-20.6, 14.2, PINK),
        (
            -8.6,
            2.6,
            Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)),
        ),
    ] {
        all.push(role(Part::Wonders, v(x, z), MIDDLE, (3, 3), wears, 1.0));
    }
    all
}

/// Everybody.
pub struct Cast {
    crowd: Holiday,
    roles: Vec<Role>,
    here: Vec<Casual>,
    /// Those on the wall of the tower: up is out of it for them.
    wall: Holiday,
    gardener: Casual,
    /// Those overhead.
    over: Holiday,
    double: Casual,
    others: Vec<Casual>,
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
                let bearing = if role.part == Part::Sits {
                    Bearing::Seated
                } else {
                    Bearing::Standing
                };
                Casual::new(role.at, yaw, bearing).sized(role.size)
            })
            .collect();
        let wears: Vec<Outfit> = roles.iter().map(|role| role.wears).collect();
        let crowd = Holiday::new(scene, &wears);

        let wall = Holiday::new(
            scene,
            &[blouson(0x8fd0bd, 0xe0683c, Bottom::Trousers(0x6c7c8c))],
        );
        let lies = scene.add_group(
            "terminus-on-the-wall",
            Transform::from_translation(plan::TOWER)
                .with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        );
        for node in wall.nodes().collect::<Vec<_>>() {
            scene.graph_mut().set_parent(node, Some(lies));
        }

        let double = std::iter::once(YOU);
        let over = Holiday::new(scene, &double.chain(wears).collect::<Vec<_>>());
        for node in over.nodes().collect::<Vec<_>>() {
            scene.graph_mut().set_parent(node, Some(overhead));
        }
        Self {
            crowd,
            others: here.clone(),
            here,
            roles,
            wall,
            gardener: Casual::on_foot(Vec3::new(-0.75, 0.0, plan::HATCH - 1.0), 0.0),
            over,
            double: Casual::on_foot(plan::arrival().position, 0.0),
            still: 0.0,
            was: Vec3::ZERO,
            then: 0.0,
        }
    }

    /// Moves everybody on to `time`. `hangs` is how the other Terminus does.
    pub fn show(&mut self, scene: &mut Scene, now: &Terminus, hangs: Hangs, time: f32) {
        let mut left = (time - self.then).clamp(0.0, 0.25);
        self.then = time;
        while left > 1e-5 {
            let dt = left.min(1.0 / 60.0);
            left -= dt;
            self.step(dt, now, hangs);
        }
        let there = |k: usize| {
            let role = &self.roles[k];
            (role.from..=role.until).contains(&now.lit)
        };
        self.crowd.draw(scene, |k| there(k).then(|| self.here[k]));
        let waters = now.lit == 2;
        self.wall.draw(scene, |_| waters.then_some(self.gardener));
        // Too small to be seen on the first visit, and in a crowd nobody counts them.
        self.over.draw(scene, |k| match k.checked_sub(1) {
            None => (now.lit > 0).then_some(self.double),
            Some(k) => {
                (now.lit > 0 && there(k) && (now.lit < 3 || k % 2 == 0)).then(|| self.others[k])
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
        // They pour, look, and step back to see whether it has grown.
        let pot = Vec3::new(0.12, 0.2, plan::HATCH + 0.1);
        let beat = (time * 0.11).fract();
        self.gardener.go(
            Vec3::new(
                -0.72,
                0.0,
                plan::HATCH - if beat < 0.7 { 0.55 } else { 1.25 },
            ),
            0.8,
            crate::zone::yaw_towards(Vec3::new(-0.72, 0.0, plan::HATCH - 0.8), pot),
        );
        self.gardener.watch(Some(pot));
        self.gardener.act(if beat < 0.62 {
            Act::Offer(pot + Vec3::Y * 0.5)
        } else {
            Act::Rest
        });
        self.gardener.step(dt, 0.0);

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
        self.double.act(if self.still > 4.0 && self.still < 8.0 {
            Act::Wave
        } else {
            Act::Rest
        });
        self.double.step(dt, 0.0);
    }
}

/// What `role` does now.
fn act(guest: &mut Casual, role: &Role, now: &Terminus, time: f32, hangs: Hangs) {
    // Everybody looks at whoever is where they are, in the other one.
    let aloft = |at: Vec3| hangs.over(at);
    let looks = |k: f32| (time * k).sin() > 0.25;
    let (sees, does) = match role.part {
        Part::Points => {
            let mouth = arch(0) + Vec3::Y * plan::HIGH;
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
            let near = now.eye.distance(PALM) < 4.2;
            if now.clapped < 2.4 {
                (Some(now.eye), Act::Dance)
            } else if now.clapped < 90.0 {
                let up = plan::TOWER + Vec3::Y * plan::HATCH;
                (Some(up), Act::Point(up))
            } else if near {
                (Some(now.eye), Act::Offer(PALM + Vec3::Y * 0.25))
            } else {
                // Still at it: that is how one did the stair.
                (Some(plan::stair(5).0), Act::Rest)
            }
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
        Part::Wonders => (
            Some(aloft(role.at)),
            if looks(0.23) { Act::Shade } else { Act::Rest },
        ),
        Part::Queues => (
            Some(if looks(0.31) {
                plan::CLOCK + Vec3::Y * 3.0
            } else {
                aloft(role.at)
            }),
            if now.iris > 0.9 {
                Act::Dance
            } else if (time * 0.09).fract() < 0.2 {
                Act::Watch
            } else {
                Act::Rest
            },
        ),
    };
    guest.watch(sees);
    guest.act(does);
}
