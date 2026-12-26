//! Who the guests of Terminus are: what each of them is there for, on which visits, where, and in what.

use std::sync::LazyLock;

use relic::prelude::*;

use super::plan::{self, MIDDLE, SHELTER, SHELTER_HALF, THROUGH, arch};
use super::shelter::MACHINE;
use super::stills;
use crate::zones::guests::Held;
use crate::zones::guests::summer::aboard::YELLOW;
use crate::zones::guests::summer::{Bottom, Outfit, Top};

/// Where the one in pink holds up a hand, on the third visit and on the last.
pub const PALMS: [Vec3; 2] = [
    Vec3::new(-15.40, 1.64, 11.83),
    Vec3::new(-11.58, 1.80, 10.26),
];
/// Where she stands on the last: between the middle and the shelter, with only the sky behind her from wherever one
/// comes.
pub const STANDS: Vec3 = Vec3::new(-11.8, 0.0, 10.4);

const WHITE: u32 = 0xf2eee4;
const DENIM: Bottom = Bottom::Trousers(0x55749a);

const fn blouson(cloth: u32, trim: u32, bottom: Bottom) -> Outfit {
    Outfit::new(Top::Blouson { cloth, trim }, bottom)
}

const fn shirt(cloth: u32, trim: Option<u32>, bottom: Bottom) -> Outfit {
    Outfit::new(Top::Shirt { cloth, trim }, bottom)
}

/// Where the child with the ball stands on the last visit.
pub const OFFERS: Vec3 = Vec3::new(-16.6, 0.0, 7.4);

/// The gardener on the wall of the tower.
pub const WALL: Outfit = blouson(0x8fd0bd, 0xe0683c, Bottom::Trousers(0x6c7c8c)).gloves(WHITE);

/// Whether there is an arm in the sleeve to point with.
pub fn long_sleeves(outfit: &Outfit) -> bool {
    matches!(outfit.top, Top::Blouson { .. } | Top::Uniform(_))
}

/// What the player wears, in the colours the lap before showed them in, and in the pink of the wash. Whoever has gloves
/// has long sleeves: a hand that has no arm to be on hangs in the air beside them.
pub const YOU: Outfit = blouson(0xf0dc86, 0xf0a83c, Bottom::Trousers(0x86a3bf))
    .gloves(YELLOW)
    .ring(0xf2c62e);
const PINK: Outfit = blouson(0xf2a8b4, 0xe58fa0, Bottom::Trousers(0xd89aa8))
    .gloves(YELLOW)
    .ring(0xf2c62e);

/// The conductor: the jacket closed over a waistcoat, or by lamplight the shirt under it looks like bare skin.
const CONDUCTOR: Outfit =
    Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)).waistcoat(0x47597f);
/// Whoever came in the print of that summer has bare arms, and shows nobody anything.
const PRINTED: Outfit = Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e));

/// How far to the front of a bench people sit.
const FORWARD: f32 = 0.05;

/// What somebody is there for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// The conductor, who would like to pull the rope and is a head too short.
    Conducts,
    /// The conductor once more, on the last visit, beside the rope of the bell.
    Rings,
    /// Under the first arch, showing where the slide is, and in the sea what might open it.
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
    /// The child, who has the ball and would like to see it thrown.
    Offers,
    /// Two who have a lot to tell each other, one of whom is there.
    Chats(Vec3),
    /// On the bench, tired of waiting.
    Rests,
    /// One of the two who throw a ball to each other.
    Throws(usize),
    /// The one with the oranges.
    Juggles,
    /// A child, up and down.
    Jumps,
    /// The one who will not have much of their ice cream.
    Licks,
}

/// Everybody on the setts: where, which way they look, the visit they are there from and the one they
/// have gone by, their clothes and their size.
#[derive(Debug)]
pub struct Role {
    pub part: Part,
    pub at: Vec3,
    pub to: Vec3,
    pub from: u8,
    pub until: u8,
    pub wears: Outfit,
    pub size: f32,
}

/// All of them, on whichever visit.
pub fn roles() -> &'static [Role] {
    static ROLES: LazyLock<Vec<Role>> = LazyLock::new(cast);
    &ROLES
}

fn cast() -> Vec<Role> {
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
            CONDUCTOR,
            1.02,
        ),
        role(
            Part::Points,
            arch(0) - THROUGH[0] * 2.7 + THROUGH[0].cross(Vec3::Y) * 1.7,
            arch(0),
            (0, 0),
            blouson(0x6cbcd6, WHITE, Bottom::Shorts(0x2f6fb4))
                .stockings(0x2f6fb4)
                .gloves(WHITE),
            0.98,
        ),
        role(
            Part::Sits,
            bench + Vec3::new(0.27, 0.0, -FORWARD),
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
            blouson(0xeab0bc, 0x8fd0bd, DENIM).gloves(WHITE),
            1.0,
        ),
        role(
            Part::Boards,
            v(-2.4, 6.6),
            v(0.0, 4.6),
            (1, 2),
            blouson(0x2aa4ac, 0xd24a92, Bottom::Trousers(0x2aa4ac)).gloves(WHITE),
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
            v(-12.0, 1.0),
            v(-14.0, 19.0),
            (2, 2),
            PRINTED,
            0.98,
        ),
    ];
    // What time stands still in the middle of.
    let [one, other] = stills::PAIR;
    let holds = |outfit: Outfit| outfit.holds(Held::Cone, 0xf3b9c2);
    for (part, at, to, wears, size) in [
        (
            Part::Throws(0),
            one,
            other,
            blouson(0xe0683c, WHITE, DENIM).gloves(WHITE),
            1.01,
        ),
        (
            Part::Throws(1),
            other,
            one,
            blouson(0xf0d060, 0x2f6fb4, Bottom::Trousers(0xb09a72)).gloves(WHITE),
            0.97,
        ),
        (
            Part::Juggles,
            stills::JUGGLES,
            v(-9.0, 6.0),
            blouson(0x9ad0a0, 0xf2a8b4, Bottom::Trousers(0x6c7c8c)).gloves(WHITE),
            1.0,
        ),
        (
            Part::Jumps,
            stills::JUMPS,
            v(-14.0, 7.0),
            blouson(0xf0c040, 0xd8483a, Bottom::Shorts(0x2f6fb4))
                .stockings(0x2f6fb4)
                .gloves(WHITE),
            0.70,
        ),
        (
            Part::Licks,
            stills::LICKS,
            v(-10.4, 5.2),
            holds(blouson(0x8fd0bd, WHITE, Bottom::Shorts(0xc4b48e)).stockings(0x3c7a6a))
                .gloves(WHITE),
            0.98,
        ),
    ] {
        all.push(role(part, at, to, (1, 1), wears, size));
    }
    all.push(role(Part::Again, STANDS, MIDDLE, (3, 3), PINK, 0.97));
    // On the last night everybody is there: some in a queue, some past it.
    let pairs = [
        (v(-18.5, 10.2), v(-17.75, 11.1)),
        (v(-20.9, 13.2), v(-20.3, 14.1)),
    ];
    let bench = |x: f32| {
        let at = bench + Vec3::X * x;
        (at - Vec3::Z * FORWARD, at - Vec3::Z * 9.0)
    };
    let chats = |k: usize| (Part::Chats(pairs[k].1), pairs[k].0, pairs[k].1);
    let back = |k: usize| (Part::Chats(pairs[k].0), pairs[k].1, pairs[k].0);
    let wonders = |x: f32, z: f32| (Part::Wonders, v(x, z), MIDDLE);
    let queues = |x: f32, z: f32| (Part::Queues, v(x, z), clock);
    let teal = blouson(0x2aa4ac, 0xd24a92, Bottom::Trousers(0x2aa4ac));
    let cream = blouson(0xd8c8b0, 0xb8603c, Bottom::Trousers(0x86a3bf)).gloves(WHITE);
    let tan = shirt(0xe6dcc4, Some(0xa8583c), Bottom::Trousers(0xb09a72));
    for ((part, at, to), wears, size) in [
        (
            queues(-13.6, 3.5),
            blouson(0xb79ad8, 0xf0d060, DENIM).gloves(WHITE),
            1.01,
        ),
        (
            queues(-16.5, 4.85),
            blouson(0x9ad0a0, 0x3c7a6a, Bottom::Trousers(0x6c7c8c)).gloves(WHITE),
            1.04,
        ),
        (queues(-17.6, 6.2), cream, 0.95),
        (
            (Part::Offers, OFFERS, super::shelter::BOARD),
            blouson(0x6cbcd6, WHITE, Bottom::Shorts(0x2f6fb4))
                .stockings(0x2f6fb4)
                .gloves(WHITE),
            0.72,
        ),
        (queues(-17.7, 8.5), PRINTED, 0.98),
        (chats(0), blouson(0xeab0bc, 0x8fd0bd, DENIM), 1.0),
        (back(0), teal, 1.03),
        (chats(1), shirt(0xf0c8a0, Some(WHITE), DENIM), 0.96),
        (back(1), blouson(0xe0683c, WHITE, DENIM), 1.02),
        ((Part::Rests, bench(0.34).0, bench(0.34).1), tan, 1.03),
        (
            (Part::Rests, bench(-0.48).0, bench(-0.48).1),
            blouson(0x8f9ad0, 0xf2eee4, Bottom::Trousers(0x6c7c8c)),
            0.97,
        ),
        (
            wonders(-21.4, 11.8),
            shirt(0xd8b0c8, Some(WHITE), Bottom::Shorts(0xc4b48e)).stockings(0x3c7a6a),
            1.0,
        ),
        ((Part::Rings, v(-2.75, 6.2), v(-9.0, 5.4)), CONDUCTOR, 1.0),
    ] {
        all.push(role(part, at, to, (3, 3), wears, size));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody holds out an open cuff with nothing in it: whoever has a sleeve to do something with has a glove as well.
    #[test]
    fn whoever_does_something_with_their_hands_has_some() {
        for role in roles().iter().filter(|role| long_sleeves(&role.wears)) {
            let still = matches!(role.part, Part::Chats(_) | Part::Rests);
            let staff = matches!(role.wears.top, Top::Uniform(_));
            assert!(
                still || staff || role.wears.gloves.is_some(),
                "{:?} at {}",
                role.part,
                role.at
            );
        }
        assert!(WALL.gloves.is_some());
    }
}
