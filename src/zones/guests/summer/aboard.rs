//! Those who take the late tram: what they came in, how tall they are and where they sit. The depot,
//! where they queue, and the ride, where they sit, both have them from here, so that nobody has
//! changed when the scene does.

use super::{Bottom, Outfit, Top};

/// Everybody there is: the conductor, the lifeguard, and those who queue, from the gate back.
pub const CAST: usize = 14;

/// The denim of most of them.
const DENIM: Bottom = Bottom::Trousers(0x55749a);
const PALE: Bottom = Bottom::Trousers(0x86a3bf);
const WHITE: u32 = 0xf2eee4;

/// What each of them came in.
pub const OUTFITS: [Outfit; CAST] = [
    Outfit::new(Top::Uniform(0x2c3a5c), Bottom::Trousers(0x2c3a5c)),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0ead8,
            trim: Some(0xc8402f),
        },
        Bottom::Trousers(0xc8402f),
    )
    .bands(0xc8402f),
    Outfit::new(
        Top::Blouson {
            cloth: 0xeab0bc,
            trim: 0x8fd0bd,
        },
        DENIM,
    ),
    Outfit::new(
        Top::Shirt {
            cloth: 0xe6dcc4,
            trim: Some(0xa8583c),
        },
        Bottom::Trousers(0xb09a72),
    ),
    Outfit::new(Top::Print(0xb9dcea), Bottom::Trousers(0xc4b48e)).bands(WHITE),
    Outfit::new(
        Top::Blouson {
            cloth: 0x2aa4ac,
            trim: 0xd24a92,
        },
        Bottom::Trousers(0x2aa4ac),
    ),
    Outfit::new(
        Top::Shirt {
            cloth: 0xf0dc86,
            trim: None,
        },
        PALE,
    )
    .bands(0xf0a83c)
    .ring(0xf2c62e),
    Outfit::new(
        Top::Blouson {
            cloth: 0xb79ad8,
            trim: 0xf0d060,
        },
        DENIM,
    ),
    Outfit::new(Top::Print(0xffd9b8), Bottom::Shorts(0xe8e23c))
        .socks()
        .bands(0xee5a8c),
    Outfit::new(Top::Dress(0xfff6ee), Bottom::Nothing),
    Outfit::new(
        Top::Shirt {
            cloth: 0x6cbcd6,
            trim: Some(WHITE),
        },
        Bottom::Shorts(0x2f6fb4),
    )
    .socks(),
    Outfit::new(
        Top::Blouson {
            cloth: 0xf0ece2,
            trim: 0xe0683c,
        },
        PALE,
    ),
    Outfit::new(Top::Dress(0xffe08c), Bottom::Nothing),
    Outfit::new(
        Top::Shirt {
            cloth: 0x9ad0a0,
            trim: Some(0x3c7a6a),
        },
        Bottom::Trousers(0x6c7c8c),
    )
    .bands(WHITE),
];

/// How tall each of them is.
pub const SIZES: [f32; CAST] = [
    1.02, 1.0, 1.0, 1.03, 0.98, 1.0, 0.97, 1.01, 0.99, 0.95, 0.72, 0.98, 0.70, 1.04,
];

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
