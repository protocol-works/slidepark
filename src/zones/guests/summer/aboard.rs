//! Those who take the late tram: what they came in, how they are built and where they sit. The depot,
//! where they queue, and the ride, where they sit, both have them from here, so that nobody has
//! changed when the scene does.

use super::super::Held;
use super::{Bottom, Build, Casual, Outfit, Top};

/// Everybody there is: the conductor, the lifeguard, and those who queue, from the gate back.
pub const CAST: usize = 14;

/// The denim of most of them.
const DENIM: Bottom = Bottom::Trousers(0x55749a);
const PALE: Bottom = Bottom::Trousers(0x86a3bf);
const WHITE: u32 = 0xf2eee4;
/// The gloves of the player's double, which go with the ring.
pub const YELLOW: u32 = 0xf7d447;

/// What each of them came in. Whoever has a thing in a hand, or a hand to be held, has gloves, and whoever has gloves has
/// sleeves down to them: nothing hangs in the air by itself. The others are clothes with nobody in them.
pub const OUTFITS: [Outfit; CAST] = [
    Outfit::new(Top::Uniform(0x222d4a), Bottom::Trousers(0x222d4a)),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0ead8,
            trim: Some(0xc8402f),
        },
        Bottom::Trousers(0xc8402f),
    )
    .sleeves(0xc8402f)
    .gloves(WHITE),
    Outfit::new(
        Top::Blouson {
            cloth: 0xeab0bc,
            trim: 0x8fd0bd,
        },
        DENIM,
    )
    .gloves(WHITE)
    .shoes(0xc8443a),
    Outfit::new(
        Top::Shirt {
            cloth: 0xe6dcc4,
            trim: Some(0xa8583c),
        },
        Bottom::Trousers(0xb09a72),
    )
    .sleeves(0xe6dcc4)
    .gloves(WHITE)
    .shoes(0x7a4a2c)
    .holds(Held::Cone, 0xf4ecd0),
    Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e))
        .shoes(0x5a4636)
        .holds(Held::Towel, 0xe4573f),
    Outfit::new(
        Top::Blouson {
            cloth: 0x2aa4ac,
            trim: 0xd24a92,
        },
        Bottom::Trousers(0x2aa4ac),
    )
    .gloves(WHITE),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0dc86,
            trim: None,
        },
        PALE,
    )
    .bands(0xf0a83c)
    .sleeves(0xf0dc86)
    .gloves(YELLOW)
    .ring(0xf2c62e),
    Outfit::new(
        Top::Blouson {
            cloth: 0xb79ad8,
            trim: 0xf0d060,
        },
        DENIM,
    )
    .gloves(WHITE)
    .shoes(0x2f4a86),
    Outfit::new(Top::Print(0xffd9b8), Bottom::Shorts(0xe8e23c))
        // They are seen from below while she stands on her hands.
        .stockings(0xd8382e)
        .shoes(0xd8382e)
        .bands(0xee5a8c)
        .sleeves(0x9fd8c8)
        .gloves(WHITE),
    Outfit::new(Top::Dress(0xfff6ee), Bottom::Nothing)
        // Nobody has legs to be seen: without stockings the shoes would walk by themselves.
        .stockings(0xd8a03c)
        .shoes(0xd8a03c)
        .holds(Held::Towel, 0x3f9fb4),
    Outfit::new(
        Top::Shirt {
            cloth: 0x6cbcd6,
            trim: Some(WHITE),
        },
        Bottom::Shorts(0x2f6fb4),
    )
    .socks()
    .sleeves(0x6cbcd6)
    .gloves(WHITE)
    .shoes(0xd8483c)
    .holds(Held::Cone, 0xf08aa4),
    Outfit::new(
        Top::Blouson {
            cloth: 0xf0ece2,
            trim: 0xe0683c,
        },
        PALE,
    )
    .gloves(WHITE)
    .holds(Held::Radio, 0x2c2e33),
    Outfit::new(Top::Dress(0xffe08c), Bottom::Nothing)
        .stockings(0xe86a94)
        .shoes(0xe86a94)
        // Somebody holds her hand.
        .sleeves(0xf2c878)
        .gloves(WHITE),
    Outfit::new(
        Top::Shirt {
            cloth: 0x9ad0a0,
            trim: Some(0x3c7a6a),
        },
        Bottom::Trousers(0x6c7c8c),
    )
    .bands(WHITE)
    .sleeves(0x9ad0a0)
    .gloves(WHITE)
    .shoes(0x4a3a30)
    .holds(Held::Ball, 0xe8588c),
];

/// How each of them is built and stands.
const BUILDS: [Build; CAST] = [
    Build::new(1.02, 1.0, 1.0, 0.0, 0.0),
    Build::new(1.0, 1.0, 1.0, 0.0, 0.0),
    // A lad who has shot up, a broad man, and an old one.
    Build::new(1.05, 0.91, 0.92, 0.9, 0.0),
    Build::new(0.98, 1.20, 1.30, -0.4, 0.0),
    Build::new(0.93, 1.05, 1.16, 0.2, 0.17),
    Build::new(1.0, 1.0, 1.0, -0.9, 0.0),
    Build::new(0.96, 0.92, 0.94, 0.7, 0.0),
    Build::new(0.95, 1.07, 1.10, -1.0, 0.0),
    Build::new(1.01, 0.95, 0.95, 0.8, 0.0),
    Build::new(0.95, 0.96, 0.98, -0.8, 0.0),
    Build::new(0.72, 1.06, 1.05, 0.6, 0.0),
    Build::new(1.04, 1.12, 1.06, 1.0, 0.0),
    Build::new(0.70, 1.02, 1.0, -0.5, 0.0),
    Build::new(1.03, 1.14, 1.20, -0.7, 0.0),
];

/// `guest` as `who` is: as tall, as broad, and with what they have with them.
pub fn like(guest: Casual, who: usize) -> Casual {
    guest
        .built(BUILDS[who])
        .holding(OUTFITS[who].holds.map(|(what, _)| what))
        .ringed(OUTFITS[who].ring.is_some())
}

/// How far from the middle of a car they have their backs.
pub const SIDE: f32 = 0.80;
/// Where each of them sits: to which side of the aisle, and how far behind the passenger's own
/// seat. The first two do not. The one with the ring has the passenger's, until that is wanted: they
/// are found in the same place further down the train.
pub const SEATS: [(f32, f32); CAST] = [
    (0.0, 0.0),
    (0.0, 0.0),
    (1.0, -2.95),
    (-1.0, -3.25),
    (1.0, -2.05),
    (-1.0, -2.45),
    (1.0, 0.0),
    (-1.0, -1.62),
    (-1.0, 3.45),
    (1.0, 2.35),
    (1.0, 1.55),
    (-1.0, 1.75),
    (1.0, 3.02),
    (-1.0, 2.75),
];
/// Where the one with the ring sits in the car the passenger is in, who has their seat: across the aisle and a little
/// behind.
const GIVES_WAY: (usize, (f32, f32)) = (6, (-1.0, 0.95));

/// Where `who` sits in the car the passenger is in.
pub fn seat(who: usize) -> (f32, f32) {
    if who == GIVES_WAY.0 { GIVES_WAY.1 } else { SEATS[who] }
}

