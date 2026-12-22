//! The second lap: under the hill, with the goggles, and home again. Still "you", still little.

use super::At::{Ride, Room, Visit};
use super::When::{Arrived, Did, Idle, Lingers, Rode, Shows, Since, Stuck};
use super::{Line, line};
use crate::goggles::Viewer;
use crate::hud_state::Chapter;

const OBSERVATORY: &str = "observatory";
const GREENHOUSE: &str = "greenhouse";
const DEPOT: &str = "depot";
const HALL: &str = "hall";
const WHALE: &str = "whale";
const CISTERN: &str = "cistern";
const DEEP_END: &str = "deep-end";

/// What there is to say.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    line("tram-all", Ride(DEPOT, OBSERVATORY), Rode(0.3),
        "Now you can say you've seen all of it."),

    line("dome-again", Room(OBSERVATORY), Arrived(8.0),
        "Something has been put back wrong."),
    line("dome-desk", Room(OBSERVATORY), Idle(60.0),
        "There was nothing on that desk before."),
    line("dome-august", Room(OBSERVATORY), Shows(Viewer::Then),
        "It's August again. It usually is."),
    line("dome-colour", Room(OBSERVATORY), Lingers(45.0),
        "You're fairly sure the slide used to be another colour."),
    line("ride-hill", Ride(OBSERVATORY, HALL), Rode(0.45),
        "There isn't this much hill."),

    line("hall-three", Visit(HALL, 1), Arrived(8.0),
        "It has been three in the morning for a while."),
    line("hall-used", Visit(HALL, 1), Idle(75.0),
        "Only one of these has been used lately."),
    line("hall-floor", Visit(HALL, 2), Arrived(8.0),
        "They've done the floor since you were here."),
    line("hall-rings", Visit(HALL, 2), Idle(75.0),
        "Rings don't swim anywhere without a reason."),
    line("hall-full", Visit(HALL, 3), Arrived(8.0),
        "Full to the ceiling. You're breathing, so that's settled."),
    line("hall-strict", Visit(HALL, 3), Idle(70.0),
        "They were stricter about slides in 1988."),
    line("hall-plug", Visit(HALL, 4), Arrived(8.0),
        "They seem to have pulled the plug."),
    line("hall-numbers", Visit(HALL, 4), Idle(75.0),
        "People wore the numbers off, a towel at a time."),
    line("ride-round", Ride(HALL, HALL), Rode(0.5),
        "That chair again. It's doing its best."),

    line("ride-lights", Ride(HALL, WHALE), Rode(0.4),
        "The lights are still on for the evening swimmers."),
    line("whale-spring", Room(WHALE), Arrived(8.0),
        "They were going to open this part in spring."),
    line("whale-finished", Room(WHALE), Stuck(0, 90.0),
        "It was finished once. You could look it up."),

    line("cistern-up", Room(CISTERN), Arrived(8.0),
        "Up is mostly a habit."),
    line("cistern-wait", Room(CISTERN), Stuck(0, 60.0),
        "Don't look for the way up. Wait until it's down."),
    line("cistern-notes", Room(CISTERN), Stuck(0, 120.0),
        "The boatman had all summer to take notes."),

    line("ride-lanes", Ride(HALL, DEEP_END), Rode(0.45),
        "The lanes were straight when you booked."),
    line("deep-shallow", Room(DEEP_END), Arrived(8.0),
        "There must be a shallow end somewhere."),
    line("deep-marks", Room(DEEP_END), Stuck(0, 90.0),
        "The depths are written down, depending on which year you ask."),
    line("deep-door", Room(DEEP_END), Stuck(1, 75.0),
        "That's a lot of tiles over one good door."),
    line("deep-plug", Room(DEEP_END), Did(2),
        "It has been meaning to go for years."),
    line("ride-ducks", Ride(DEEP_END, HALL), Rode(0.45),
        "The ducks have right of way."),

    line("home-whale", Room(GREENHOUSE), Since(Chapter::Farewell, 10.0),
        "That was a whale. No need to make a thing of it."),
    line("home-glint", Room(GREENHOUSE), Since(Chapter::Farewell, 60.0),
        "Something in the pool keeps winking."),
];
