//! The first lap: the park as on its map. The narrator says "you", little, and dryly.

use super::At::{Ride, Room};
use super::When::{Arrived, Did, Holds, Lingers, Rode, Stuck};
use super::{Line, line};

const OBSERVATORY: &str = "observatory";
const GREENHOUSE: &str = "greenhouse";
const CINEMA: &str = "cinema";
const DEPOT: &str = "depot";

/// What there is to say.
#[rustfmt::skip]
pub const LINES: &[Line] = &[
    line("dome-early", Room(OBSERVATORY), Arrived(7.0),
        "You're early. Or it's very late."),
    line("dome-wheel", Room(OBSERVATORY), Stuck(0, 70.0),
        "It was only put down for a moment, several winters ago."),
    line("dome-turn", Room(OBSERVATORY), Stuck(1, 25.0),
        "Somebody should turn that. Look who's here."),
    line("dome-atlas", Room(OBSERVATORY), Holds("star atlas"),
        "Half of these have moved since."),
    line("ride-one", Ride(OBSERVATORY, GREENHOUSE), Rode(0.35),
        "You kept the ticket for this one for years."),

    line("palms-taller", Room(GREENHOUSE), Arrived(8.0),
        "You've been here before. You were taller."),
    line("palms-blue", Room(GREENHOUSE), Stuck(0, 75.0),
        "Blue, longer than you'd think, and people walk round them."),
    line("palms-second", Room(GREENHOUSE), Stuck(1, 60.0),
        "You looked past the other one, politely."),
    line("palms-wet", Room(GREENHOUSE), Did(2),
        "Now it's wet in here on purpose."),
    line("ride-two", Ride(GREENHOUSE, CINEMA), Rode(0.4),
        "Nobody ever got a good photograph of this part."),

    line("seats-free", Room(CINEMA), Arrived(8.0),
        "You still look for your seat number."),
    line("seats-light", Room(CINEMA), Stuck(0, 70.0),
        "The light goes all that way for a reason."),
    line("seats-film", Room(CINEMA), Did(1),
        "You know this one. It ends well for the water."),
    line("seats-popcorn", Room(CINEMA), Holds("popcorn tub"),
        "You would have finished it."),
    line("seats-stay", Room(CINEMA), Lingers(60.0),
        "You could stay for the end. There isn't one."),
    line("ride-three", Ride(CINEMA, DEPOT), Rode(0.45),
        "Last slide before the tram. You always hated that sentence."),

    line("shed-asleep", Room(DEPOT), Arrived(8.0),
        "Trams sleep standing up."),
    line("shed-foreman", Room(DEPOT), Stuck(0, 70.0),
        "The foreman never put anything back where it belonged."),
    line("shed-hum", Room(DEPOT), Did(1),
        "You'd forgotten the hum."),
    line("shed-oil", Room(DEPOT), Holds("oil can"),
        "Nothing squeaks here that doesn't mean to."),
    line("shed-leaves", Room(DEPOT), Lingers(45.0),
        "It leaves when you do."),
];
