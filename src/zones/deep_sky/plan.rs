//! Where everything in the Deep Sky is. `y = 0` is the lawn one arrives on; the cloud that catches
//! whoever falls lies nine metres below it, and the bed of the sea as far below that again.

use relic::prelude::*;

use crate::zone::Gap;
use crate::zones::whale::body;

/// A piece of the park that hangs in the night: its middle, on top, and how far it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Island {
    pub at: Vec3,
    pub radius: f32,
    /// Where whoever is thrown back to it comes down, from [`Self::at`]: with nobody and nothing close by.
    pub lands: Vec2,
    /// How thick it is in the middle.
    pub deep: f32,
}

const fn island(at: Vec3, radius: f32, lands: Vec2, deep: f32) -> Island {
    Island {
        at,
        radius,
        lands,
        deep,
    }
}

/// The lawn, with the lamp post; the balloon stand under her belly; the diving board; the one with the
/// telescope; the rock of whoever has the net; and the beach over her back.
pub const ISLANDS: [Island; 6] = [
    island(Vec3::new(0.0, 0.0, 17.0), 7.0, Vec2::new(-1.6, 0.4), 5.0),
    island(Vec3::new(0.0, 0.0, -14.0), 5.0, Vec2::new(-1.6, 1.8), 4.2),
    island(Vec3::new(12.9, 2.6, 3.6), 5.0, Vec2::new(-2.0, 1.6), 4.0),
    island(Vec3::new(-10.0, 1.2, 1.5), 4.2, Vec2::new(0.6, 1.4), 3.6),
    island(Vec3::new(15.6, 0.8, 18.6), 3.2, Vec2::new(-1.0, 1.9), 3.0),
    island(Vec3::new(-9.4, 28.6, -14.0), 5.4, Vec2::new(-2.0, 1.6), 3.4),
];
pub const LAWN: usize = 0;
pub const STAND: usize = 1;
pub const TOWER: usize = 2;
pub const VIEW: usize = 3;
pub const NET: usize = 4;
pub const BEACH: usize = 5;

/// A cloud to bounce on: the middle of its top, and how far it reaches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub at: Vec3,
    pub radius: f32,
}

const fn puff(x: f32, y: f32, z: f32, radius: f32) -> Puff {
    Puff {
        at: Vec3::new(x, y, z),
        radius,
    }
}

/// By the lamp post; two on the way to the stand; to the tower and under the end of its board; to the
/// rock; to the telescope; and two from there onto her tail, and in ever
/// higher leaps along her back to the beach.
pub const PUFFS: [Puff; 9] = [
    puff(-7.6, -0.5, 11.6, 2.2),
    puff(-0.8, -0.7, 5.6, 2.6),
    puff(0.9, -0.5, -3.4, 2.7),
    puff(7.6, 0.2, 10.6, 2.4),
    puff(12.9, -0.4, -5.4, 2.6),
    puff(10.3, -0.5, 19.4, 2.2),
    puff(-5.4, -0.2, 5.4, 2.1),
    puff(-17.6, 1.4, -6.6, 2.4),
    puff(-27.4, 5.6, -10.4, 2.8),
];

/// How wide the hoops to leap through are, from their middle.
pub const HOOP: f32 = 1.95;

/// Where they stand, between one thing to leap from and the next, and the way through them: where
/// somebody flies who ran across the first without stopping.
pub fn hoops() -> [(Vec3, Vec3); 5] {
    // To the edge of what is leapt to.
    let island = |k: usize| (ISLANDS[k].at, ISLANDS[k].radius);
    [
        (PUFFS[1].at, (PUFFS[2].at, 0.0)),
        (PUFFS[3].at, island(TOWER)),
        (PUFFS[2].at, island(STAND)),
        (PUFFS[0].at, (PUFFS[6].at, 0.0)),
        (PUFFS[7].at, (PUFFS[8].at, 0.0)),
    ]
    .map(|(from, (to, wide))| {
        let way = (to - from).with_y(0.0).normalize_or(Vec3::Z);
        (
            from.lerp(to - way * (wide + 0.4), 0.55) + Vec3::Y * 2.5,
            way,
        )
    })
}

/// The top of the cloud under everything, the bed of the sea, and its surface.
pub const CLOUD: f32 = -9.0;
pub const BED: f32 = -24.0;
pub const SURFACE: f32 = 41.0;
/// How far from the middle of it all somebody gets, on land and in water: from there on the air, or the
/// water, leads back.
pub const EDGE: f32 = 36.0;
pub const MIDDLE: Vec3 = Vec3::new(1.0, 0.0, 2.0);
/// The middle of the lawn, at the height of the eyes.
pub const LAWN_MIDDLE: Vec3 = Vec3::new(0.0, 1.6, 17.0);

/// The foot of the lamp post on the lawn, and how high the star sits on it.
pub const LAMP: Vec3 = Vec3::new(-5.4, 0.0, 13.6);
pub const LAMP_STAR: f32 = 6.78;
/// How high the post itself is, with the cradle that the star hovers over.
pub const LAMP_TOP: f32 = 6.06;
/// The flame of the storm lantern on the bench of the lawn.
pub const BENCH_LAMP: Vec3 = Vec3::new(3.78, 0.565, 18.98);
/// The sunken pedal boat, on the bed.
pub const PEDALO: Vec3 = Vec3::new(-6.0, BED, 4.5);

/// The deck of the diving board: how high it is, and its end.
pub const BOARD: Vec3 = Vec3::new(12.9, 7.8, -3.6);
/// Where the board is fixed, behind the ladder.
pub const BOARD_FROM: f32 = 2.6;
/// Half its width.
pub const BOARD_HALF: f32 = 0.3;

/// What the telescope turns about, on its post on the lookout.
pub const SCOPE: Vec3 = Vec3::new(-11.7, 2.5, 2.7);

/// Where the one with the pebble stands on the lawn, and the one with the net on their rock.
pub const SHOWS: Vec3 = Vec3::new(3.3, 0.0, 16.2);
pub const CATCHES: Vec3 = Vec3::new(14.15, 0.8, 17.05);
/// How many swim in a ring, the middle of it, and how wide it is.
pub const RING: usize = 6;
pub const RING_MIDDLE: Vec3 = Vec3::new(9.6, 5.2, 15.2);
pub const RING_WIDE: f32 = 2.3;

/// Where number `k` of those six waits for the diving board by night.
pub fn queue(k: usize) -> Vec3 {
    let k = k as f32;
    ISLANDS[TOWER].at + Vec3::new(1.5 + 0.35 * (k * 0.9).sin(), 0.0, 0.6 - 0.72 * k + 1.4)
}

/// Where the hand is of the one who hangs on a parasol, `k` of the way down: from behind her back, round her head
/// and down into the cloud.
pub fn floats(k: f32) -> Vec3 {
    let a = -2.5 + 1.9 * k;
    let stand = ISLANDS[STAND].at;
    Vec3::new(
        stand.x + 13.5 * (a + 0.6).cos(),
        33.0 - 45.0 * k,
        stand.z + 8.0 + 15.0 * a.sin().min(0.4),
    )
}

/// The hole in the beach that the sand runs into.
pub const FUNNEL: Vec3 = Vec3::new(-8.1, 28.6, -14.0);
/// Half its width.
pub const FUNNEL_RADIUS: f32 = 0.8;

/// The end of the jetty: where one goes over her lip, and the water in her takes one along.
pub const MOUTH: Vec3 = Vec3::new(-14.0, 1.12, 17.0);
/// Far back in her open mouth, where the ride through her begins.
pub fn gullet() -> Gap {
    const DEEP: f32 = 6.0;
    // The ride falls by a tenth. Wider than her throat is there, whose walls hide its rim.
    Gap::new(MOUTH - Vec3::new(DEEP, 0.1 * DEEP, 0.0), Vec3::NEG_X)
        .with_radius(2.4)
        .with_within(DEEP)
}

/// Where her breath sets down whoever came with her: on the lawn, before the jetty.
pub const SET_DOWN: Vec3 = Vec3::new(-2.6, 0.0, 19.4);
/// Half the width of the jetty.
pub const JETTY: f32 = 1.3;

/// Something built out over the edge of an island, that whoever is thrown up from below would hit with
/// their head: its corners, across and along, and how high it is from below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roof {
    pub from: Vec2,
    pub to: Vec2,
    pub under: f32,
}

/// The jetty and the diving board.
pub const ROOFS: [Roof; 2] = [
    Roof {
        from: Vec2::new(MOUTH.x, MOUTH.z - JETTY),
        to: Vec2::new(-5.6, MOUTH.z + JETTY),
        under: -0.14,
    },
    Roof {
        from: Vec2::new(BOARD.x - BOARD_HALF, BOARD.z),
        to: Vec2::new(BOARD.x + BOARD_HALF, BOARD_FROM),
        under: BOARD.y - 0.08,
    },
];

impl Roof {
    /// Whether the way from `a` to `b` leads under it, or within `spare` metres of that.
    pub fn over(&self, a: Vec2, b: Vec2, spare: f32) -> bool {
        let (from, to) = (self.from - spare, self.to + spare);
        let way = b - a;
        let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
        for (a, way, from, to) in [(a.x, way.x, from.x, to.x), (a.y, way.y, from.y, to.y)] {
            if way.abs() < 1e-5 {
                if a < from || a > to {
                    return false;
                }
                continue;
            }
            let (s, t) = ((from - a) / way, (to - a) / way);
            (enters, leaves) = (enters.max(s.min(t)), leaves.min(s.max(t)));
        }
        enters <= leaves
    }
}

/// Where on her back she has whoever she calls come down, on her own scale: well before the beach that
/// hangs over the rest of it.
pub const CALLS_TO: f32 = 0.40;

/// Where one arrives.
pub const ARRIVAL: Vec3 = Vec3::new(0.0, 0.0, 21.0);

/// How many times as large as in the sea of the second lap she is here: sixty-two metres.
pub const SIZE: f32 = 3.9;

/// Where she is, and which way she is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    /// Her middle.
    pub at: Vec3,
    pub turn: Quat,
}

impl Berth {
    /// A place on her, in the room.
    pub fn place(&self, own: Vec3) -> Vec3 {
        self.at + self.turn * (own * SIZE)
    }

    /// A place in the room, on her.
    pub fn own(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.at) / SIZE
    }
}

/// Over the islands, her right eye towards the lawn.
pub const ROOST: Berth = Berth {
    at: Vec3::new(-5.05, 15.8, -14.0),
    turn: Quat::from_xyzw(
        0.0,
        -std::f32::consts::FRAC_1_SQRT_2,
        0.0,
        std::f32::consts::FRAC_1_SQRT_2,
    ),
};

/// How far she lifts her head at the jetty, and how far her jaw drops from there.
pub const LIFT: f32 = 0.2;
pub const JAW: f32 = 0.62;

/// The corner of her mouth, on her middle: what the jaw turns about.
pub fn hinge() -> Vec3 {
    body::skin(body::CORNER, body::mouth(body::CORNER)).with_x(0.0)
}

/// At the jetty, the end of it in her open mouth.
pub fn moored() -> Berth {
    let turn = ROOST.turn * Quat::from_rotation_x(LIFT);
    let corner = MOUTH + Vec3::new(-6.4, 0.35, 0.0);
    Berth {
        at: corner - turn * (hinge() * SIZE),
        turn,
    }
}

/// The three places on her where a star is missing.
pub const BELLY: usize = 0;
pub const BACK: usize = 1;
pub const EYE: usize = 2;
pub const HOLES: usize = 3;

/// A hole, on her: where it is and the way out of it, the only side a star goes in from.
pub fn hole(index: usize) -> (Vec3, Vec3) {
    use std::f32::consts::PI;
    match index {
        BELLY => (body::skin(0.42, PI), Vec3::NEG_Y),
        BACK => (body::skin(0.55, 0.0), Vec3::Y),
        _ => body::eye(1.0),
    }
}

/// How near a star has to come, on the right side, to be drawn into a hole.
pub const DRAWS: f32 = 2.3;

/// How one star leaves her while whoever has just come looks on: the hole it was in, seconds until it
/// comes loose, and seconds it is on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaves {
    pub hole: usize,
    pub after: f32,
    pub takes: f32,
}

/// By star: out of her belly, straight ahead, down past the stand and through the cloud; out of her eye
/// in a wide bow onto the lamp post on the lawn; and off her back, up and away, to where it goes on
/// falling from.
pub const LEAVES: [Leaves; HOLES] = [
    leaves(BELLY, 3.2, 6.0),
    leaves(EYE, 8.4, 5.6),
    leaves(BACK, 14.6, 4.4),
];

const fn leaves(hole: usize, after: f32, takes: f32) -> Leaves {
    Leaves { hole, after, takes }
}

/// When the last of them has gone.
pub const LEFT: f32 = LEAVES[2].after + LEAVES[2].takes;

/// Where star `star` is `k` of the way from its hole to `to`. It comes loose slowly.
pub fn leaving(star: usize, to: Vec3, k: f32) -> Vec3 {
    let from = ROOST.place(hole(LEAVES[star].hole).0);
    let (a, b) = match star {
        0 => (
            from + Vec3::new(-1.5, -1.5, 5.0),
            Vec3::new(-4.4, 6.0, -1.5),
        ),
        1 => (from + Vec3::new(0.3, 0.6, 6.0), Vec3::new(3.0, 9.4, 5.0)),
        _ => (
            from + Vec3::new(5.0, 3.0, 2.0),
            Vec3::new(48.0, 36.0, -26.0),
        ),
    };
    let k = k.clamp(0.0, 1.0).powf(1.6);
    let j = 1.0 - k;
    from * (j * j * j) + (a * (j * j * k) + b * (j * k * k)) * 3.0 + to * (k * k * k)
}

/// Where the star that falls lies in the net of whoever watches for it: beyond the edge of their rock, so
/// that it falls on when it has slipped through.
pub const CAUGHT: Vec3 = Vec3::new(13.0, 3.2, 15.9);
/// Seconds it takes from the moment it can be seen until it is in the net, and how long that way is.
pub const STREAK: f32 = 2.4;
const LONG: f32 = 70.0;
/// Seconds it lies there, and seconds from there down into the cloud.
pub const GLOWS: f32 = 8.0;
pub const SLIPS: f32 = 1.5;
/// Seconds from the moment it can be seen until it is gone.
pub const FALLS: f32 = STREAK + GLOWS + SLIPS;

/// Where the falling star is `t` seconds after it can be seen first. It gets slower the nearer it is to the
/// net, and then falls through it.
pub fn streak(t: f32) -> Vec3 {
    let left = (1.0 - t / STREAK).clamp(0.0, 1.0);
    let slips = (t - STREAK - GLOWS).max(0.0);
    CAUGHT - streak_way() * (LONG * left * left) - Vec3::Y * (5.5 * slips * slips)
}

/// The way it flies.
pub fn streak_way() -> Vec3 {
    Vec3::new(-0.76, -0.36, 0.54).normalize()
}
