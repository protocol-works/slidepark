//! The third lap: 1936, which was only ever filmed. The narrator says more here, and is wrong once.

use super::At::{Ride, Room, Visit};
use super::When::{Arrived, Did, Rode, Since, Stuck};
use super::{Line, line};
use crate::hud_state::Chapter;

const GREENHOUSE: &str = "greenhouse";
const HOUSE: &str = "house";
const PIER: &str = "pier";
const HOTEL: &str = "hotel";
const MINIATURE: &str = "miniature";

/// What there is to say. Nothing is said once the last reel runs.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    line("lens-fits", Room(GREENHOUSE), Since(Chapter::Summer, 8.0),
        "You weren't there in 1936, and you remember it anyway."),

    line("house-waiting", Visit(HOUSE, 1), Arrived(8.0),
        "They're very good at waiting."),
    line("house-painting", Visit(HOUSE, 1), Stuck(1, 60.0),
        "As a painting of a door it lacks conviction."),
    line("house-insist", Visit(HOUSE, 1), Did(1),
        "A door, then, since you insist."),
    line("house-missed", Visit(HOUSE, 2), Arrived(8.0),
        "The hats have missed you."),
    line("house-twice", Visit(HOUSE, 2), Stuck(3, 70.0),
        "You've seen that door twice now. Once on paper."),
    line("house-gloves", Visit(HOUSE, 3), Stuck(5, 60.0),
        "All those gloves, and nothing to hold."),
    line("house-last", Visit(HOUSE, 4), Arrived(8.0),
        "One reel left, and everybody has put on a clean collar."),

    line("ride-film", Ride(HOUSE, PIER), Rode(0.45),
        "It's only film, but it gets everywhere."),
    line("pier-lean", Room(PIER), Arrived(8.0),
        "You could lean a bicycle against that sea."),
    line("pier-floats", Room(PIER), Stuck(0, 60.0),
        "Nobody believes in a sea until something floats on it."),
    line("pier-tower", Room(PIER), Stuck(1, 60.0),
        "That tower was built to be looked at and would rather look."),
    line("pier-round", Room(PIER), Stuck(2, 75.0),
        "Two round things, and only one of them is paid to hang there."),
    line("pier-follows", Room(PIER), Stuck(3, 60.0),
        "The sea goes where she goes. You've known people like that."),
    line("pier-sky", Room(PIER), Did(4),
        "Mind the sky."),

    line("ride-waiter", Ride(HOUSE, HOTEL), Rode(0.5),
        "Room service has gone up in the world."),
    line("hotel-booked", Room(HOTEL), Arrived(8.0),
        "Your reservation doesn't say which way up."),
    line("hotel-pot", Room(HOTEL), Stuck(0, 60.0),
        "They water that pot every morning, out of optimism."),
    line("hotel-light", Room(HOTEL), Stuck(1, 45.0),
        "Ninety years in that light would do anyone good."),
    line("hotel-piano", Room(HOTEL), Stuck(2, 75.0),
        "The piano only floats because nobody has told it."),
    line("hotel-tuned", Room(HOTEL), Did(4),
        "That will want tuning."),

    // The one time it is wrong, and it knows soon enough.
    line("ride-wrong", Ride(HOUSE, MINIATURE), Rode(0.35),
        "You know this hill. The greenhouse comes next."),
    line("table-sorry", Room(MINIATURE), Arrived(8.0),
        "That wasn't the greenhouse. These things happen."),
    line("table-drop", Room(MINIATURE), Stuck(0, 60.0),
        "Everybody has wanted to drop something on it."),
    line("table-landed", Room(MINIATURE), Did(0),
        "It landed twice. You only let go once."),
    line("table-tree", Room(MINIATURE), Stuck(1, 60.0),
        "The tram has been ringing at that tree since lunch."),
    line("table-roof", Room(MINIATURE), Stuck(2, 70.0),
        "Nobody ever looks at a cinema from above."),
    line("table-coat", Room(MINIATURE), Did(4),
        "Too much. No, that's about right."),
    line("ride-burnt", Ride(MINIATURE, HOUSE), Rode(0.5),
        "It's only the middle that's missing."),
];
