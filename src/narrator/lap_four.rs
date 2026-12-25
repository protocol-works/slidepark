//! The fourth lap: the late tram. "You" to begin with, "we" from the third visit to Terminus on,
//! and "I" once, in the last line there is.
//!
//! Its rooms go by the names they are to have in the zone registry. What is not there yet is not
//! said yet.

use super::At::{Ride, Room, Visit};
use super::When::{Arrived, Did, Holds, Idle, Lingers, Missing, Opened, Rode, Shows, Stuck, StuckAt};
use super::{Line, line};
use crate::goggles::Viewer;

const HOUSE: &str = "house";
const DEPOT: &str = "depot";
/// The stop on a cloud.
pub const TERMINUS: &str = "terminus";
/// The whale drawn in stars.
pub const DEEP_SKY: &str = "deep-sky";
/// One afternoon, cut into three.
pub const CUTTING: &str = "cutting";
/// The bathhouse with a robe on every wall.
pub const YOUS: &str = "yous";
/// The white door, and nothing else.
pub const LAST_DOOR: &str = "last-door";

/// What there is to say.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    line("ride-tram", Ride(HOUSE, DEPOT), Rode(0.45),
        "You could have sworn there were no more trams."),

    line("late-board", Room(DEPOT), Arrived(8.0),
        "Nobody has written down how late."),
    line("late-all", Room(DEPOT), Shows(Viewer::Then),
        "They all came back for the last day. Nobody remembers leaving."),
    line("late-lost", Room(DEPOT), StuckAt(0, 50.0, Viewer::Then),
        "Three of them have lost something from above the collar."),
    line("late-bracket", Room(DEPOT), StuckAt(3, 60.0, Viewer::Then),
        "That bracket wasn't put on the nose for nothing."),
    line("late-glasses", Room(DEPOT), Holds("sunglasses"),
        "He has been squinting since August."),
    line("late-cap", Room(DEPOT), Holds("cap"),
        "The rest of a conductor is posture."),
    line("tram-stop", Ride(DEPOT, TERMINUS), Rode(0.3),
        "That was your stop."),
    line("tram-shoes", Ride(DEPOT, TERMINUS), Rode(0.6),
        "Feet up, if you mind about the shoes."),

    line("terminus-end", Visit(TERMINUS, 1), Arrived(9.0),
        "This is where the line was supposed to end."),
    line("terminus-knock", Visit(TERMINUS, 1), Stuck(0, 70.0),
        "Whatever is caught up there knocks very politely."),
    line("terminus-fish", Visit(TERMINUS, 1), Idle(140.0),
        "The fish don't seem to be looking for stairs."),
    line("ride-swim", Ride(TERMINUS, DEEP_SKY), Rode(0.5),
        "You're swimming, by the way. You started a while ago."),

    line("sky-bigger", Room(DEEP_SKY), Arrived(9.0),
        "She's bigger than you remember. You remember her quite big."),
    line("sky-star", Room(DEEP_SKY), Holds("star"),
        "Smaller than advertised."),
    line("sky-rises", Room(DEEP_SKY), Idle(110.0),
        "Some things rise, depending on where you picked them up."),
    line("sky-net", Room(DEEP_SKY), Missing(2, 60.0),
        "Under water nobody would call that fast."),
    line("sky-mouth", Room(DEEP_SKY), Opened,
        "The exit is the mouth, it turns out."),
    line("ride-ribs", Ride(DEEP_SKY, TERMINUS), Rode(0.35),
        "Mind the ribs."),

    line("terminus-steps", Visit(TERMINUS, 2), Idle(70.0),
        "Those steps haven't given up on being steps."),
    line("ride-frames", Ride(TERMINUS, CUTTING), Rode(0.45),
        "In one of those you were waving."),

    line("cutting-pool", Room(CUTTING), Arrived(9.0),
        "One afternoon. Somebody keeps going over it."),
    line("cutting-falls", Room(CUTTING), Idle(80.0),
        "Whatever falls in there can be talked out of it."),
    line("cutting-photograph", Room(CUTTING), Idle(160.0),
        "Nobody ever fell through a photograph."),
    line("cutting-throw", Room(CUTTING), Idle(220.0),
        "They threw it to somebody. You saw it leave the hand."),

    // From here on it is "we".
    line("terminus-we", Visit(TERMINUS, 3), Arrived(9.0),
        "We've been here before. One of us still is."),
    line("terminus-plant", Visit(TERMINUS, 3), Idle(70.0),
        "Whoever waters the plant on that wall isn't using a ladder."),
    line("ride-picture", Ride(TERMINUS, YOUS), Rode(0.45),
        "We're in the picture, admiring it."),

    line("yous-robes", Room(YOUS), Arrived(9.0),
        "Three robes ought to be enough for all of us."),
    line("yous-turns", Room(YOUS), Idle(80.0),
        "We can't be everywhere at once, but we can take turns."),
    line("yous-leave", Room(YOUS), Idle(160.0),
        "Whatever we leave lying about, one of us trips over it later."),
    line("yous-wave", Room(YOUS), Opened,
        "We wave. We wave back."),

    line("terminus-everybody", Visit(TERMINUS, 4), Arrived(9.0),
        "Everybody's here, and we're the last, as usual."),
    line("terminus-ask", Visit(TERMINUS, 4), Idle(60.0),
        "We do know how to make a tram go."),
    line("ride-rose", Ride(TERMINUS, LAST_DOOR), Rode(0.4),
        "Had this been the first slide, we'd still be on it."),

    // The last line of all goes before anything else there is to say here.
    line("door-last", Room(LAST_DOOR), Lingers(0.6),
        "I'm early. Or it's very late."),
    line("door-plain", Room(LAST_DOOR), Arrived(6.5),
        "A door. Just the one, this time."),
    line("door-distance", Room(LAST_DOOR), Stuck(0, 24.0),
        "It keeps its distance. Goggles on, then, and keep walking."),
    line("door-table", Room(LAST_DOOR), Did(2),
        "They were left on a table for us, too, once."),
];
