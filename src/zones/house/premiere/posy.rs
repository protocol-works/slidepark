//! One of the flowers comes down where the player can take it. It can be thrown back, and somebody
//! catches it and wears it.

use relic::prelude::*;

use super::super::state::FLOWER;
use super::Night;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::STAGE_Y;
use crate::zones::guests::{Act, Manner};

/// Seconds after the bow it is thrown, the seat it comes from, and how long it takes.
const THROWN: f32 = 1.5;
const FROM: usize = 3;
const FLIGHT: f32 = 1.3;
/// How long the thanks take.
const THANKS: f32 = 3.0;
/// How far from a hat it is still caught.
const CATCH: f32 = 0.75;
/// Seconds from the catch until it is in the ribbon.
const INTO_HAT: f32 = 0.7;

/// Where that flower is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Posy {
    /// Nobody has thrown it.
    #[default]
    None,
    /// It is in the air, for so many seconds, on its way from one place to the other.
    Flies(f32, Vec3, Vec3),
    /// It lies there, or the player has it.
    Theirs,
    /// Somebody has caught it: who, where, and how many seconds ago.
    Caught(usize, Vec3, f32),
}

impl Posy {
    /// Whether the evening waits for it. What lies there nobody waits for.
    pub fn busy(self) -> bool {
        match self {
            Self::None | Self::Theirs => false,
            Self::Flies(..) => true,
            Self::Caught(_, _, t) => t < THANKS,
        }
    }

    /// Whether guest `who` has it.
    pub fn has(self, who: usize) -> bool {
        matches!(self, Self::Caught(owner, ..) if owner == who)
    }

    /// What whoever has it does about that, with `eye` looking on.
    pub fn thank(self, guest: &mut Manner, eye: Vec3) {
        let Self::Caught(_, at, t) = self else {
            return;
        };
        guest.watch(Some(eye));
        guest.act(if t < 0.35 {
            Act::Point(at)
        } else if t < INTO_HAT + 0.15 {
            // The glove goes to the hat with it.
            Act::Point(guest.head() + Vec3::Y * 0.12)
        } else {
            Act::Rest
        });
        guest.bow(if t > 1.9 { 0.35 } else { 0.0 });
    }

    /// Moves on by `dt`.
    pub fn step(
        &mut self,
        dt: f32,
        night: Night,
        house: &mut [Manner],
        facts: &Facts<'_>,
        acts: &mut Acts,
    ) {
        *self = match *self {
            Self::None => match night {
                Night::Bowed(t, at) if t > THROWN => {
                    let from = house.get(FROM).map_or(at, |guest| guest.head());
                    // On the boards just in front of whoever bowed.
                    let to = Vec3::new(
                        (at.x + 0.25).clamp(-4.0, 2.6),
                        STAGE_Y + 0.03,
                        (at.z + 0.62).clamp(-9.0, -6.45),
                    );
                    Self::Flies(0.0, from, to)
                }
                _ => Self::None,
            },
            Self::Flies(t, from, to) if t < FLIGHT => {
                let k = t / FLIGHT;
                let at = from.lerp(to, k) + Vec3::Y * (1.5 * 4.0 * k * (1.0 - k));
                let spin = Quat::from_rotation_y(0.7)
                    * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - (1.0 - k) * 9.0);
                acts.drives.push((FLOWER, Drive::To(Pose3::new(at, spin))));
                Self::Flies(t + dt, from, to)
            }
            Self::Flies(..) => {
                acts.drives.push((FLOWER, Drive::Free(Vec3::ZERO)));
                Self::Theirs
            }
            Self::Theirs => {
                let at = (facts.items.get(FLOWER))
                    .filter(|flower| flower.lies())
                    .map(|flower| flower.pose.position);
                match at.and_then(|at| Some((catcher(house, at)?, at))) {
                    Some((who, at)) => {
                        acts.cue("flower-caught", at, 0.8);
                        Self::Caught(who, at, 0.0)
                    }
                    None => Self::Theirs,
                }
            }
            Self::Caught(who, from, t) => {
                if let Some(guest) = house.get_mut(who) {
                    let (at, hat) = guest.posture().hat;
                    let there = at + hat * Vec3::new(0.085, 0.03, -0.02);
                    let k = ((t - 0.2) / (INTO_HAT - 0.2)).clamp(0.0, 1.0);
                    let ease = k * k * (3.0 - 2.0 * k);
                    let turn = hat * Quat::from_rotation_z(-0.5);
                    let to = Pose3::new(from.lerp(there, ease), turn);
                    acts.drives.push((FLOWER, Drive::To(to)));
                    if t < 1.0 && t + dt >= 1.0 {
                        guest.tip();
                    }
                }
                Self::Caught(who, from, t + dt)
            }
        };
    }
}

/// The flower: a poppy, with its middle on the origin.
pub fn poppy(scene: &mut Scene, stuff: &Stuff) -> Item {
    let home = Pose3::new(Vec3::new(-0.4, STAGE_Y + 0.2, -7.6), Quat::IDENTITY);
    let stalk: Vec<Vec3> = (0..=10_u8)
        .map(|k| {
            let k = f32::from(k) / 10.0;
            Vec3::new(
                0.022 * (k * 3.0).sin(),
                -0.2 + 0.35 * k,
                0.012 * (k * 4.4).cos(),
            )
        })
        .collect();
    let mut green = Parts::new();
    green.bent(&stalk, 0.0032, 7);
    let top = stalk.last().copied().unwrap_or_default();
    // Two leaves with teeth.
    for (y, yaw, long) in [(3_usize, 0.4_f32, 0.12_f32), (5, 3.3, 0.09)] {
        let foot = stalk.get(y).copied().unwrap_or_default();
        let turn = Quat::from_rotation_y(yaw);
        green.sheet(12, 2, |u, v| {
            let teeth = 0.72 + 0.28 * (u * 44.0).sin();
            let wide = 0.021 * (u * std::f32::consts::PI).sin().powf(0.7) * teeth;
            let own = Vec3::new(
                long * u,
                0.55 * long * u * (1.0 - u * 0.8) + 0.3 * wide * (2.0 * v - 1.0).abs(),
                wide * (2.0 * v - 1.0),
            );
            (foot + turn * own, [u, v])
        });
    }
    let mut petals = Parts::new();
    for petal in 0..6_u8 {
        let outer = petal >= 3;
        let yaw = f32::from(petal) * 2.0944 + if outer { 1.05 } else { 0.0 };
        let turn =
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(if outer { 0.38 } else { 0.72 });
        petals.sheet(9, 7, |u, v| {
            let a = (u - 0.5) * 1.75;
            let edge = 1.0 + 0.07 * (u * 19.0 + f32::from(petal)).sin();
            let r = 0.058 * v * edge;
            // A shallow bowl with a crumpled rim.
            let up = 0.024 * v * v + 0.005 * v * (a * 7.0 + f32::from(petal) * 2.0).sin();
            (top + turn * Vec3::new(r * a.cos(), up, r * a.sin()), [u, v])
        });
    }
    let mut middle = Parts::new();
    middle.egg(
        Vec3::new(0.0095, 0.011, 0.0095),
        top + Vec3::Y * 0.008,
        Quat::IDENTITY,
    );
    for k in 0..16_u8 {
        let a = f32::from(k) * 2.399;
        let far = 0.012 + 0.006 * f32::from(k % 3);
        middle.egg(
            Vec3::new(0.0019, 0.0026, 0.0019),
            top + Vec3::new(a.cos() * far, 0.013, a.sin() * far),
            Quat::IDENTITY,
        );
    }
    let red = stuff
        .matt(0xd2281c)
        .with_translucency(0.55, 0xff5a38)
        .with_double_sided(true);
    let parts = vec![
        petals.spawn(scene, red, "poppy-petals", home),
        green.spawn(
            scene,
            stuff.matt(0x4f7034).with_double_sided(true),
            "poppy-stalk",
            home,
        ),
        middle.spawn(scene, stuff.matt(0x1c1622), "poppy-heart", home),
    ];
    Item {
        name: "poppy",
        parts,
        half: Vec3::new(0.05, 0.19, 0.05),
        home,
        mass: 0.12,
        hold: Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(0.25),
        nature: Nature::PLAIN,
    }
}

/// Who of the `house` catches a flower at `at`.
fn catcher(house: &[Manner], at: Vec3) -> Option<usize> {
    (house.iter().enumerate())
        .map(|(who, guest)| (who, guest.head().distance(at)))
        .filter(|(_, far)| *far < CATCH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(who, _)| who)
}

#[cfg(test)]
mod tests {
    use super::super::super::visits::thrown;
    use super::super::Gala;
    use super::*;

    #[test]
    fn a_flower_thrown_anywhere_into_the_first_rows_is_caught() {
        let house = Gala::default().house;
        for x in [-4.0, -2.0, 1.6, 3.5] {
            let from = Vec3::new(-0.6, 2.7, -6.8);
            let mut way = thrown(from, Vec3::new(x, 1.3, -2.4));
            let mut at = from;
            let mut caught = false;
            while at.y > 0.2 && !caught {
                way.y -= 9.81 / 240.0;
                at += way / 240.0;
                caught = catcher(&house, at).is_some();
            }
            assert!(caught, "nobody catches it at {at}");
        }
    }
}
