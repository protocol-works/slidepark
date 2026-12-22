//! Among all the poppies one thing comes down on the stage that does not grow here: white carnations
//! with a ribbon, thrown by somebody in the first row who keeps the glove out afterwards. They can be
//! thrown back, and somebody catches them and holds them to where a heart would be.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::state::FLOWER;
use super::{Night, smooth};
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::{STAGE_Y, seats};
use crate::zones::guests::{Act, Manner};

/// Seconds after the bow somebody holds them up, and seconds until they throw them.
const SHOWN: f32 = 1.3;
const SWINGS: f32 = 0.9;
/// Seconds they are in the air, how high they go, and the bounce when they come down.
const FLIGHT: f32 = 1.5;
const HIGH: f32 = 1.35;
const HOPS: (f32, f32) = (0.36, 0.11);
/// How long the thanks take.
const THANKS: f32 = 3.4;
/// How far from a hat they are still caught, and from that of whoever threw them.
const CATCH: (f32, f32) = (0.75, 1.1);
/// Seconds from the catch until they are where they are held.
const TAKEN: f32 = 0.7;
/// How far from them no poppy comes down.
pub const CLEAR: f32 = 0.55;

/// Where the bouquet is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Posy {
    /// Nobody has shown it.
    #[default]
    None,
    /// This one holds it up, for so many seconds.
    Shown(usize, f32),
    /// It is in the air, thrown by this one so many seconds ago, from one place to the other.
    Flies(usize, f32, Vec3, Vec3),
    /// It lies there, or the player has it, and this one would like it back.
    Theirs(usize),
    /// Somebody has caught it: who, where, and how many seconds ago.
    Caught(usize, Vec3, f32),
}

/// Where it comes down for whoever bowed at `at`: beside them on the bare boards, further back than
/// anything grows.
pub fn lands(at: Vec3) -> Vec3 {
    Vec3::new(
        if at.x > 1.4 { at.x - 0.75 } else { at.x + 0.75 },
        STAGE_Y + 0.075,
        (at.z + 0.1).clamp(-8.6, -7.05),
    )
}

/// Where `guest` holds something to their chest.
fn heart(guest: &Manner) -> Pose3 {
    let (body, turn) = guest.posture().body;
    let chest = guest.head().y - body.y - 0.42 * guest.size();
    Pose3::new(
        body + turn * Vec3::new(0.0, chest, -0.29),
        turn * Quat::from_rotation_z(-0.45) * Quat::from_rotation_x(-0.25),
    )
}

impl Posy {
    /// Whether the evening waits for it. What lies there nobody waits for.
    pub fn busy(self) -> bool {
        match self {
            Self::None | Self::Theirs(_) => false,
            Self::Shown(..) | Self::Flies(..) => true,
            Self::Caught(_, _, t) => t < THANKS,
        }
    }

    /// Whether it lies at the player's feet.
    pub fn lies(self) -> bool {
        matches!(self, Self::Theirs(_))
    }

    /// Whether guest `who` has something to do with it.
    pub fn has(self, who: usize) -> bool {
        match self {
            Self::None => false,
            Self::Shown(one, _)
            | Self::Flies(one, ..)
            | Self::Theirs(one)
            | Self::Caught(one, ..) => one == who,
        }
    }

    /// What that one does about it, with `eye` looking on.
    pub fn act(self, guest: &mut Manner, eye: Vec3) {
        let over = guest.head() + Vec3::new(0.12, 0.5, 0.0);
        let act = match self {
            Self::None => return,
            // Up with it, back, and off it goes; and the glove stays out.
            Self::Shown(_, t) if t < SWINGS * 0.7 => Act::Point(over),
            Self::Shown(..) => Act::Point(over + Vec3::Z * 0.4),
            Self::Flies(..) => Act::Point(eye),
            Self::Theirs(_) => Act::Offer(eye),
            Self::Caught(_, at, t) if t < 0.3 => Act::Raise(at),
            Self::Caught(..) => Act::Raise(heart(guest).position),
        };
        let thanks = matches!(self, Self::Caught(_, _, t) if t > TAKEN + 0.2);
        let bows = matches!(self, Self::Caught(_, _, t) if t > 2.1);
        guest.watch(Some(eye));
        guest.act(act);
        guest.hop(thanks && !bows);
        guest.bow(if bows { 0.35 } else { 0.0 });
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
        let bunch = Quat::from_rotation_z(-0.3);
        *self = match *self {
            Self::None => match night {
                Night::Bowed(t, at) if t > SHOWN => {
                    thrower(house, at).map_or(Self::None, |who| Self::Shown(who, 0.0))
                }
                _ => Self::None,
            },
            Self::Shown(who, t) => {
                let palm = house.get(who).map_or(Vec3::ZERO, |g| g.posture().palm);
                let to = palm + Vec3::Y * 0.09;
                acts.drives.push((FLOWER, Drive::To(Pose3::new(to, bunch))));
                match night {
                    Night::Bowed(_, at) if t > SWINGS => {
                        acts.cue("flower-thrown", to, 0.6);
                        Self::Flies(who, 0.0, to, lands(at))
                    }
                    _ => Self::Shown(who, t + dt),
                }
            }
            Self::Flies(who, t, from, to) if t < FLIGHT + HOPS.0 => {
                let k = (t / FLIGHT).min(1.0);
                let hop = ((t - FLIGHT) / HOPS.0).clamp(0.0, 1.0);
                let up = HIGH * 4.0 * k * (1.0 - k) + HOPS.1 * 4.0 * hop * (1.0 - hop);
                let on = Vec3::new(0.12, 0.0, -0.05) * hop;
                // Once over in the air, and it lies on its side with its heads to the player.
                let spin = Quat::from_rotation_y(2.2)
                    * Quat::from_rotation_x(FRAC_PI_2 - (1.0 - k) * (TAU + FRAC_PI_2));
                let at = from.lerp(to, k) + Vec3::Y * up + on;
                acts.drives.push((FLOWER, Drive::To(Pose3::new(at, spin))));
                Self::Flies(who, t + dt, from, to)
            }
            Self::Flies(who, ..) => {
                acts.drives.push((FLOWER, Drive::Free(Vec3::ZERO)));
                Self::Theirs(who)
            }
            Self::Theirs(who) => {
                let at = (facts.items.get(FLOWER))
                    .filter(|flower| flower.lies())
                    .map(|flower| flower.pose.position);
                match at.and_then(|at| Some((catcher(house, who, at)?, at))) {
                    Some((who, at)) => {
                        acts.cue("flower-caught", at, 0.8);
                        Self::Caught(who, at, 0.0)
                    }
                    None => Self::Theirs(who),
                }
            }
            Self::Caught(who, from, t) => {
                if let Some(guest) = house.get(who) {
                    let to = heart(guest);
                    let ease = smooth((t - 0.15) / (TAKEN - 0.15));
                    let at = from.lerp(to.position, ease);
                    acts.drives
                        .push((FLOWER, Drive::To(Pose3::new(at, to.rotation))));
                }
                Self::Caught(who, from, t + dt)
            }
        };
    }
}

/// The bouquet, the middle of its stalks on the origin and its heads up.
pub fn bouquet(scene: &mut Scene, stuff: &Stuff) -> Item {
    let home = Pose3::new(Vec3::new(-0.4, STAGE_Y + 0.2, -7.6), Quat::IDENTITY);
    let mut green = Parts::new();
    let mut petals = Parts::new();
    // One in the middle, and six round it that lean out.
    for flower in 0..7_u8 {
        let turn = Quat::from_rotation_y(f32::from(flower) * 1.047 + 0.3);
        let (lean, high) = if flower == 0 {
            (0.0, 0.135)
        } else {
            (0.44, 0.105 - 0.012 * f32::from(flower % 2))
        };
        let up = turn * Quat::from_rotation_z(-lean);
        let foot = turn * Vec3::new(-0.05 * lean, -0.17, 0.0);
        let waist = turn * Vec3::new(0.018 * lean, -0.03, 0.0);
        let top = waist + up * Vec3::Y * high;
        green.bent(&[foot, waist, waist.lerp(top, 0.6), top], 0.0032, 6);
        green.egg(Vec3::new(0.012, 0.02, 0.012), top, up);
        // Three frilled collars of petals, one in the other.
        for (ring, (wide, open)) in [(0.05_f32, 1.15_f32), (0.041, 0.75), (0.028, 0.32)]
            .into_iter()
            .enumerate()
        {
            let own = f32::from(flower) * 1.7 + ring as f32 * 2.1;
            petals.sheet(42, 4, |u, v| {
                let a = u * TAU;
                // The edge is cut like lace, and waves.
                let lace =
                    1.0 + v * v * (0.10 * (a * 21.0 + own).sin() + 0.09 * (a * 6.0 + own).sin());
                let r = 0.006 + wide * v * lace * open.sin().max(0.45);
                let rise = 0.012
                    + wide * v * (0.35 + 0.6 * open.cos())
                    + 0.007 * v * (a * 9.0 + own * 2.0).sin();
                (top + up * Vec3::new(r * a.cos(), rise, r * a.sin()), [u, v])
            });
        }
    }
    // Leaves between them, long and grey-green.
    for leaf in 0..8_u8 {
        let turn = Quat::from_rotation_y(f32::from(leaf) * 0.785);
        green.sheet(8, 2, |u, v| {
            let wide = 0.008 * (u * std::f32::consts::PI).sin().max(0.05);
            let out = 0.012 + 0.09 * u * u;
            let at = Vec3::new(out, -0.05 + 0.15 * u - 0.05 * u * u, wide * (2.0 * v - 1.0));
            (turn * at, [u, v])
        });
    }
    // A ribbon round the stalks with a bow and two long ends.
    let mut ribbon = Parts::new();
    ribbon.turned(
        &[
            (0.019, -0.052),
            (0.021, -0.046),
            (0.021, -0.022),
            (0.019, -0.016),
        ],
        18,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for side in [-1.0_f32, 1.0] {
        ribbon.sheet(16, 1, |u, v| {
            let a = u * TAU;
            let loop_ = Vec3::new(
                side * 0.036 * (1.0 - a.cos()),
                -0.034 + 0.020 * a.sin() + 0.02 * (v - 0.5),
                0.024 + 0.006 * a.sin(),
            );
            (loop_, [u, v])
        });
        ribbon.sheet(12, 1, |u, v| {
            let at = Vec3::new(
                side * (0.004 + 0.045 * u + 0.008 * (u * 7.0).sin()) + 0.018 * (v - 0.5),
                -0.036 - 0.15 * u,
                0.025 + 0.012 * (u * 8.0 + side).sin(),
            );
            (at, [u, v])
        });
    }
    let white = stuff
        .matt(0xf6f1e6)
        .with_translucency(0.5, 0xfff4dc)
        .with_double_sided(true);
    let silk = stuff
        .matt(0xc3222e)
        .with_roughness(0.35)
        .with_sheen(0.6, 0.3, 0xff9a9a)
        .with_double_sided(true);
    let leaf = stuff.matt(0x6d8a62).with_double_sided(true);
    let parts = vec![
        petals.spawn(scene, white, "bouquet-petals", home),
        green.spawn(scene, leaf, "bouquet-stalks", home),
        ribbon.spawn(scene, silk, "bouquet-ribbon", home),
    ];
    Item {
        name: "bouquet",
        parts,
        half: Vec3::new(0.075, 0.17, 0.075),
        home,
        mass: 0.2,
        hold: Quat::from_rotation_x(-0.35) * Quat::from_rotation_z(0.25),
        nature: Nature::PLAIN,
    }
}

/// Who of the `house` throws it to somebody at `at`: a grown-up in the first row, a little to the
/// side, so that one sees it come.
fn thrower(house: &[Manner], at: Vec3) -> Option<usize> {
    let row = seats::place(0, 1.0, 1).z;
    (house.iter().enumerate())
        .filter(|(_, guest)| guest.size() > 0.9 && (guest.feet().z - row).abs() < 0.1)
        .map(|(who, guest)| (who, ((guest.feet().x - at.x).abs() - 1.1).abs()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(who, _)| who)
}

/// Who of the `house` catches it at `at`, thrown by `who`.
fn catcher(house: &[Manner], who: usize, at: Vec3) -> Option<usize> {
    let reach = |one: usize| if one == who { CATCH.1 } else { CATCH.0 };
    (house.iter().enumerate())
        .map(|(one, guest)| (one, guest.head().distance(at) / reach(one)))
        .filter(|(_, far)| *far < 1.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(one, _)| one)
}

#[cfg(test)]
mod tests {
    use super::super::super::visits::thrown;
    use super::super::Gala;
    use super::*;

    #[test]
    fn a_bouquet_thrown_anywhere_into_the_first_rows_is_caught() {
        let house = Gala::default().house;
        for x in [-4.0, -2.0, 1.6, 3.5] {
            let from = Vec3::new(-0.6, 2.7, -6.8);
            let mut way = thrown(from, Vec3::new(x, 1.3, -2.4));
            let mut at = from;
            let mut caught = false;
            while at.y > 0.2 && !caught {
                way.y -= 9.81 / 240.0;
                at += way / 240.0;
                caught = catcher(&house, 0, at).is_some();
            }
            assert!(caught, "nobody catches it at {at}");
        }
    }

    #[test]
    fn it_comes_down_beside_the_player_and_clear_of_what_grows() {
        for x in [-4.0, -0.6, 2.5] {
            for z in [-9.3, -7.0, -6.35] {
                let at = Vec3::new(x, STAGE_Y, z);
                let to = lands(at);
                assert!((to - at).with_y(0.0).length() < 1.1, "{to} for {at}");
                assert!(to.z < -7.0, "poppies grow there");
                assert!(thrower(&Gala::default().house, at).is_some());
            }
        }
    }
}
