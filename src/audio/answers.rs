//! What is heard when something in a room is hit, used or jumped on, and what goes on after it:
//! plain tables like those of [`super::zones`]. The times are those of the rooms' own animations.

use relic::prelude::Vec3;

use super::cue::Sound;
use super::zones::{Anchor, Surface, Timed, speaks, t};
use crate::interact::bearer::Bearing;
use Anchor::{At, Head, Used};

/// What plays when the mark called `mark` is hit in `zone`, or `None` if it just sounds like what
/// it is made of.
pub fn struck(zone: &str, mark: &str) -> Option<&'static [Timed]> {
    // The sign rings on its chains, and shakes a tile out of the ceiling, which falls as far as
    // the surface of the air.
    const SIGN: &[Timed] = &[
        t(0.0, Sound::ImpactMetal, Used, 0.9),
        t(0.25, Sound::ChainSwing, Used, 0.3).at_rate(1.6),
        t(1.5, Sound::WetSlap, Used, 0.9),
        t(2.3, Sound::Drip, Used, 0.5),
        t(3.1, Sound::Drip, Used, 0.35).at_rate(1.1),
    ];
    // The curl swings to and fro on its cables and ploughs through the same surface.
    const TENTH: &[Timed] = &[
        t(0.0, Sound::ImpactPlastic, Used, 0.9).at_rate(0.8),
        t(0.35, Sound::Slosh, Used, 0.8),
        t(1.9, Sound::Drip, Used, 0.5),
        t(2.7, Sound::Slosh, Used, 0.45).at_rate(0.9),
        t(4.2, Sound::Drip, Used, 0.4).at_rate(0.9),
        t(5.6, Sound::Drip, Used, 0.3),
    ];
    const HOOTER: &[Timed] = &[
        t(0.0, Sound::SiteHooter, Used, 0.9),
        t(1.5, Sound::WhaleAnswer, Head, 0.8),
    ];
    // Three strokes, 0.85 s apart, and the water takes them up.
    const TOLL: &[Timed] = &[
        t(0.0, Sound::BellToll, Used, 1.0),
        t(0.85, Sound::BellToll, Used, 0.8),
        t(1.7, Sound::BellToll, Used, 0.65),
        t(2.3, Sound::Slosh, Head, 0.2).at_rate(0.8),
    ];
    const BELL: &[Timed] = &[t(0.0, Sound::BellRing, Used, 0.9)];
    const BOARD: &[Timed] = &[
        t(0.0, Sound::ImpactWood, Used, 0.8),
        t(0.03, Sound::BoardTwang, Used, 0.9),
        t(0.9, Sound::Flakes, Used, 0.7),
    ];
    // One after the other, from one end of the shelf to the other.
    const DUCKS: &[Timed] = &[
        t(0.10, Sound::DuckSqueak, Used, 0.7),
        t(0.23, Sound::DuckSqueak, Used, 0.7).at_rate(1.12),
        t(0.36, Sound::DuckSqueak, Used, 0.7).at_rate(0.94),
        t(0.49, Sound::DuckSqueak, Used, 0.7).at_rate(1.2),
        t(0.62, Sound::DuckSqueak, Used, 0.8).at_rate(0.86),
    ];
    const POOL: &[Timed] = &[t(0.0, Sound::SplashSmall, Used, 0.9)];
    // The ducks of little tiles dive, one after the other, and come up again after 3.4 s.
    const DIVES: &[Timed] = &[
        t(0.0, Sound::GlassClink, Used, 0.45).at_rate(1.5),
        t(0.10, Sound::SplashSmall, Used, 0.5).at_rate(1.2),
        t(0.45, Sound::SplashSmall, Used, 0.3).at_rate(1.5),
        t(3.7, Sound::SplashSmall, Used, 0.35).at_rate(1.35),
        t(4.1, Sound::DuckSqueak, Used, 0.3).at_rate(1.3),
    ];
    Some(match (zone, mark) {
        ("hall", "sign") => SIGN,
        ("hall", "tenth slide") => TENTH,
        ("deep-end", _) if mark.contains("bell") => TOLL,
        _ if mark.contains("bell") => BELL,
        (_, "hooter") => HOOTER,
        (_, "diving board") => BOARD,
        (_, "row of ducks") => DUCKS,
        (_, "pool") => POOL,
        (_, "mosaic") => DIVES,
        _ => return None,
    })
}

/// What the tenth slide says when whoever the hall's counter has let in climbs into it: it takes
/// the weight, they go up and round, and there is nobody at the other end.
pub const CLIMBED: &[Timed] = &[
    t(0.0, Sound::ImpactPlastic, Used, 0.7).at_rate(0.62),
    t(0.1, Sound::ChainSwing, Used, 0.45).at_rate(0.7),
    t(0.9, Sound::ImpactPlastic, Used, 0.4).at_rate(0.55),
    t(1.9, Sound::ImpactPlastic, Used, 0.26).at_rate(0.6),
    t(2.4, Sound::BarrierCreak, Used, 0.22).at_rate(0.8),
    t(3.0, Sound::ImpactPlastic, Used, 0.14).at_rate(0.66),
    t(4.6, Sound::Drip, Used, 0.5),
    t(6.1, Sound::Drip, Used, 0.35).at_rate(0.9),
];

/// What plays when the toy called `toy` is used in `zone` and settles into `state`.
pub fn used(zone: &str, toy: &str, state: u8) -> &'static [Timed] {
    const SWITCH: Timed = t(0.0, Sound::KnifeSwitch, Used, 0.45).at_rate(1.5);
    const OFF: &[Timed] = &[SWITCH];
    // The tubes near the switch come on one after the other, from 0.55 s, for 2.6 s.
    const ON: &[Timed] = &[
        SWITCH,
        t(0.75, Sound::TubeCatch, At(Vec3::new(-8.4, 3.2, 6.45)), 0.8),
        t(1.35, Sound::TubeCatch, At(Vec3::new(-3.6, 3.2, 6.45)), 0.8).at_rate(1.08),
        t(1.95, Sound::TubeCatch, At(Vec3::new(4.2, 3.2, 6.45)), 0.8).at_rate(0.93),
    ];
    // The lamps down the hall catch one after the other, each further away.
    const THROWN: &[Timed] = &[
        t(0.0, Sound::KnifeSwitch, Used, 0.8),
        t(2.1, Sound::TubeCatch, Used, 0.6).at_rate(0.8),
        t(2.8, Sound::TubeCatch, Used, 0.5).at_rate(0.87),
        t(3.5, Sound::TubeCatch, Used, 0.42).at_rate(0.78),
        t(4.1, Sound::TubeCatch, Used, 0.35).at_rate(0.84),
        t(4.9, Sound::TubeCatch, Used, 0.28).at_rate(0.8),
    ];
    const TURN: Timed = t(0.0, Sound::BarrierCreak, Used, 0.2).at_rate(2.0);
    const SHUT: &[Timed] = &[TURN, t(0.5, Sound::Drip, Used, 0.5)];
    const OPEN: &[Timed] = &[TURN, t(0.15, Sound::WaterCough, Used, 0.7)];
    // The wheel of a pipe: what it lets through goes up as a lump and hits the ceiling.
    const WHEEL: &[Timed] = &[
        t(0.0, Sound::ToyClick, Used, 0.8),
        t(0.1, Sound::PipeKnock, Used, 0.6),
        t(0.85, Sound::SplashSmall, Used, 0.45).at_rate(0.8),
    ];
    const DOOR: &[Timed] = &[t(0.0, Sound::BarrierCreak, Used, 0.45).at_rate(1.6)];
    const POOL_IN_IT: &[Timed] = &[t(0.0, Sound::LockerSlosh, Used, 0.9)];
    // A lampshade pushed until it swings, and a cement mixer's drum spun by hand, which whirls up
    // what lies about.
    const LAMP: &[Timed] = &[t(0.0, Sound::ChainSwing, Used, 0.3).at_rate(1.7)];
    const MIXER: &[Timed] = &[
        t(0.0, Sound::HoistChain, Used, 0.45).at_rate(0.7),
        t(0.7, Sound::PaperWhirl, Used, 0.9),
    ];
    // It goes over in 0.85 s, against the hooter, which is answered.
    const FALLS: &[Timed] = &[
        t(0.0, Sound::BarrierCreak, Used, 0.3).at_rate(1.5),
        t(0.35, Sound::LadderOver, Used, 0.9),
        t(0.77, Sound::SiteHooter, Used, 0.9),
        t(2.27, Sound::WhaleAnswer, Head, 0.8),
    ];
    const STANDS: &[Timed] = &[
        t(0.0, Sound::BarrierCreak, Used, 0.25).at_rate(1.6),
        t(0.8, Sound::ImpactMetal, Used, 0.45),
    ];
    const CLICK: &[Timed] = &[t(0.0, Sound::ToyClick, Used, 0.8)];
    // Nothing hard is loud on the last lap.
    const TICK: &[Timed] = &[t(0.0, Sound::ToyClick, Used, 0.35)];
    // The nine lamps over the slides catch one after the other, 0.22 s apart (`called` in the
    // hall's `motion`); a few of them are heard.
    const BLOWN: &[Timed] = &[
        t(0.0, Sound::PoolWhistle, Used, 0.85),
        t(0.2, Sound::TubeCatch, At(Vec3::new(-12.0, 3.1, -5.35)), 0.5),
        t(1.1, Sound::TubeCatch, At(Vec3::new(0.0, 3.1, -5.35)), 0.5).at_rate(1.07),
        t(1.95, Sound::TubeCatch, At(Vec3::new(12.0, 3.1, -5.35)), 0.5).at_rate(0.94),
    ];
    match (zone, toy, state) {
        (_, "whistle", _) => BLOWN,
        (_, "lamp switch", _) => THROWN,
        (_, "light switch", 1) => ON,
        (_, "light switch", _) => OFF,
        (_, "tap", 1) => OPEN,
        (_, "tap", _) => SHUT,
        (_, "inlet wheel" | "outlet wheel", _) => WHEEL,
        (_, "locker 48", 1) => POOL_IN_IT,
        (_, "locker" | "locker 48", _) => DOOR,
        (_, "lamp", _) => LAMP,
        (_, "mixer", _) => MIXER,
        (_, "ladder", 1) => FALLS,
        (_, "ladder", _) => STANDS,
        // The room itself says what these sound like.
        ("depot", "play" | "photo booth", _) | ("terminus", "bell cord", _) => &[],
        _ if speaks(zone) => TICK,
        _ => CLICK,
    }
}

/// What plays when what carries things about is about `bearing` from now on: the whale, with her
/// pallet in its straps.
pub fn borne(bearing: Bearing) -> &'static [Timed] {
    const COMES: &[Timed] = &[t(2.6, Sound::WashPast, Used, 0.5).at_rate(0.9)];
    // She lies still, and the pallet swings on until it hangs.
    const LIES: &[Timed] = &[
        t(0.0, Sound::ChainSwing, Used, 0.45).at_rate(0.7),
        t(0.9, Sound::BarrierCreak, Used, 0.3).at_rate(0.8),
        t(2.2, Sound::WhaleAnswer, Used, 0.4).at_rate(1.25),
    ];
    const GOES: &[Timed] = &[
        t(0.0, Sound::BarrierCreak, Used, 0.3).at_rate(0.9),
        t(0.5, Sound::ChainSwing, Used, 0.35).at_rate(0.75),
        t(1.0, Sound::WashPast, Used, 0.7),
    ];
    match bearing {
        Bearing::Coming => COMES,
        Bearing::Here => LIES,
        Bearing::Leaving => GOES,
        Bearing::Away => &[],
    }
}

/// What plays when the player lands on `floor`, besides the landing.
pub fn landed(floor: Surface) -> &'static [Timed] {
    // The string of lamps along the deck takes it up.
    const BOARDS: &[Timed] = &[
        t(0.0, Sound::ImpactWood, Used, 0.6).at_rate(0.8),
        t(0.12, Sound::GlassClink, Used, 0.8),
        t(0.2, Sound::BarrierCreak, Used, 0.22).at_rate(1.7),
        t(0.38, Sound::ImpactWood, Used, 0.25).at_rate(0.95),
    ];
    match floor {
        Surface::Boards => BOARDS,
        _ => &[],
    }
}

/// What plays when the bucket of the cistern goes over: it pours, and what it throws hits the
/// water on the ceiling.
pub const POURED: &[Timed] = &[
    t(0.0, Sound::BucketTip, Used, 0.9),
    t(0.65, Sound::Slosh, Used, 0.9).at_rate(0.85),
    t(0.75, Sound::WetSlap, Used, 0.7).at_rate(0.75),
];

/// What plays after a water of `zone` has set off, besides its running out.
pub fn drained(zone: &str) -> &'static [Timed] {
    // The last of the Deep End's water goes down its drain in three gulps (`GULPS` in its `whirl`),
    // the second the largest; then what is left in the pipe.
    const DRAIN: Anchor = At(Vec3::new(0.0, -2.43, -7.5));
    const GULPS: &[Timed] = &[
        t(23.6, Sound::WaterCough, DRAIN, 0.6).at_rate(0.9),
        t(24.6, Sound::WaterCough, DRAIN, 1.0).at_rate(0.6),
        t(26.0, Sound::WaterCough, DRAIN, 0.7).at_rate(0.8),
        t(27.6, Sound::Drip, DRAIN, 0.7),
        t(28.9, Sound::Drip, DRAIN, 0.6).at_rate(0.9),
        t(30.7, Sound::Drip, DRAIN, 0.5),
    ];
    if zone == "deep-end" { GULPS } else { &[] }
}

/// What is heard at the very end, by how long the sea has been over the greenhouse (`course` in its
/// `home` has her middle over the house after 9.5 seconds and again after 37.2): the first time
/// she is far above and calls; the second the sea goes past, the iron takes the load, and while her
/// eye goes by there is only her hum, and the weed she trails along the panes. Then the water goes
/// down, for as long as [`EBB`](crate::game::EBB): it runs off the iron behind the line, and what is
/// left drips into the pool, ever more seldom, far into the evening.
pub const LAST_LOOK: &[Timed] = &[
    t(2.6, Sound::WashPast, Head, 0.6),
    t(5.2, Sound::WhaleAnswer, Head, 0.8),
    t(10.5, Sound::IronGroan, Head, 0.35).at_rate(1.1),
    t(24.0, Sound::WashPast, Head, 1.0).at_rate(0.75),
    t(25.6, Sound::WhaleAnswer, Head, 0.9).at_rate(0.8),
    t(29.2, Sound::IronGroan, Head, 0.8),
    t(32.0, Sound::WhaleLook, Head, 0.8),
    t(34.4, Sound::GlassBrush, Head, 0.6).at_rate(0.9),
    t(38.6, Sound::IronGroan, Head, 0.5).at_rate(0.85),
    t(40.6, Sound::WashPast, Head, 1.0).at_rate(0.8),
    t(46.0, Sound::WhaleAnswer, Head, 0.35).at_rate(1.1),
    t(48.8, Sound::PoolDrain, Head, 0.7).at_rate(0.7),
    t(54.6, Sound::WaterStart, Head, 0.28).at_rate(0.72),
    t(57.0, Sound::PoolDrain, Head, 0.5).at_rate(0.63),
    t(58.4, Sound::Drip, Head, 0.4),
    t(60.0, Sound::IronGroan, Head, 0.4).at_rate(0.9),
    t(60.1, Sound::Drip, Head, 0.4).at_rate(0.9),
    t(60.9, Sound::WaterStart, Head, 0.18).at_rate(0.6),
    t(61.6, Sound::Drip, Head, 0.5).at_rate(1.1),
    t(62.5, Sound::Drip, Head, 0.35).at_rate(0.8),
    t(63.2, Sound::Drip, Head, 0.55),
    t(64.4, Sound::Drip, Head, 0.4).at_rate(1.2),
    t(65.0, Sound::Drip, Head, 0.5).at_rate(0.85),
    t(66.3, Sound::Drip, Head, 0.6),
    t(67.1, Sound::Drip, Head, 0.35).at_rate(1.1),
    t(68.6, Sound::Drip, Head, 0.5).at_rate(0.9),
    t(70.3, Sound::Drip, Head, 0.4),
    t(71.2, Sound::Drip, Head, 0.3).at_rate(1.2),
    t(73.5, Sound::Drip, Head, 0.45).at_rate(0.85),
    t(76.1, Sound::Drip, Head, 0.35),
    t(79.8, Sound::Drip, Head, 0.4).at_rate(0.9),
    t(84.2, Sound::Drip, Head, 0.3).at_rate(1.1),
    t(90.5, Sound::Drip, Head, 0.3).at_rate(0.85),
];

/// Seconds from one pass to the next, for whoever puts the goggles on again after the end.
pub const ROUND: f32 = 64.0;

/// Seconds in the house until her shadow first goes over it, and from then to the next time.
pub const OMEN: (f32, f32) = (3.5, 41.0);

/// When the tube over the seventh mouth of the hall catches in its cycle of 13 s, and where it is.
pub const FLICKER: (f32, f32, Vec3) = (5.4, 13.0, Vec3::new(6.0, 3.2, -5.35));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_answer_comes_in_order_and_soon_enough_to_belong() {
        let lists = [
            struck("hall", "sign"),
            struck("hall", "tenth slide"),
            struck("whale", "hooter"),
            struck("deep-end", "bell"),
            struck("deep-end", "diving board"),
            struck("deep-end", "row of ducks"),
            Some(used("whale", "ladder", 1)),
            Some(used("whale", "mixer", 0)),
            Some(used("hall", "light switch", 1)),
            Some(used("deep-end", "locker 48", 1)),
            Some(landed(Surface::Boards)),
            Some(borne(Bearing::Coming)),
            Some(borne(Bearing::Here)),
            Some(borne(Bearing::Leaving)),
            Some(drained("deep-end")),
            Some(POURED),
            Some(LAST_LOOK),
        ];
        for list in lists {
            let list = list.expect("there is an answer");
            assert!(!list.is_empty());
            assert!(list.windows(2).all(|w| w[0].delay <= w[1].delay));
            assert!(list.iter().all(|t| t.delay < 92.0 && t.gain <= 1.0));
            assert!(list.iter().all(|t| (0.5..=2.0).contains(&t.rate)));
        }
    }

    #[test]
    fn the_big_bell_is_only_in_the_deep_end_and_other_things_sound_like_themselves() {
        let first = |zone, mark| struck(zone, mark).map(|list| list[0].sound);
        assert_eq!(first("deep-end", "bell"), Some(Sound::BellToll));
        assert_eq!(first("cistern", "bell"), Some(Sound::BellRing));
        assert_eq!(first("whale", "tin can"), None);
        assert_eq!(used("hall", "visitor counter", 3)[0].sound, Sound::ToyClick);
        assert!(used("depot", "play", 0).is_empty() && used("terminus", "bell cord", 0).is_empty());
    }
}
