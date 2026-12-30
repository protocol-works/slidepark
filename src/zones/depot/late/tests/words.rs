//! What the evening says at every turn: the objective, the hints, and what looking at something gets for an answer.

use super::*;
use crate::zones::guests::Act;

impl Room {
    pub(super) fn acts(&self) -> &crate::interact::film::Acts {
        &self.now.film.as_ref().expect("a film set").acts
    }

    fn objective(&self) -> &'static str {
        self.acts().objective.expect("there always is one")
    }

    /// The plainest hint.
    fn plainly(&self) -> &'static str {
        self.acts().hints.expect("there always are some")[2]
    }

    /// The first hint.
    pub(super) fn first(&self) -> &'static str {
        self.acts().hints.expect("there always are some")[0]
    }

    /// The remark on `of`, if there is one now.
    pub(super) fn remark(&self, of: &str) -> Option<&'static str> {
        self.acts().remarks.iter().find(|remark| remark.of == of).map(|remark| remark.says)
    }

    /// Lets go of `item` at the feet of somebody in the middle of the shed.
    fn let_go(&mut self, item: usize) {
        self.throw(item, Vec3::new(-0.3, 0.6, 4.0), Vec3::ZERO);
    }

    /// Whether `who` does it at some point in the next `seconds`.
    fn ever(&mut self, seconds: f32, who: usize, act: Act) -> bool {
        (0..(seconds * 4.0) as u32).any(|_| {
            self.run(0.25);
            self.doing(who) == act
        })
    }
}

#[test]
fn the_objective_follows_every_step_of_the_way() {
    let mut room = Room::new();
    assert_eq!(room.objective(), "Somebody is waiting for the late tram, in August 1988.");
    assert!(room.plainly().starts_with("Press V. That is August 1988"));
    room.show(Year::Then);
    assert!(room.objective().contains("Three are missing something"));
    assert!(room.plainly().starts_with("Press V until it is today. Take the headphones"));
    room.show(Year::Today);
    assert!(room.objective().contains("Three are missing something"));
    assert!(room.plainly().starts_with("Go to the shelf under the sign LOST PROPERTY and take the headphones"));
    room.take(PHONES);
    room.run(0.1);
    assert_eq!(room.objective(), "Somebody is missing these headphones.");
    assert!(room.plainly().starts_with("Press V until it is August 1988."));
    room.show(Year::Then);
    assert!(room.plainly().starts_with("Stand before the one in the pink and green tracksuit"));
    assert!(room.hand(PHONES, LISTENER));
    room.run(0.5);
    assert_eq!(room.objective(), "Two are still missing something.");
    assert!(room.plainly().contains("sunglasses"));
    room.show(Year::Today);
    room.take(SHADES);
    room.run(0.1);
    assert_eq!(room.objective(), "Somebody is missing these sunglasses.");
    room.let_go(SHADES);
    room.throw_up();
    assert_eq!(room.objective(), "One is still missing something.");
    assert!(room.plainly().contains("cap"));
    room.show(Year::Today);
    room.take(CAP);
    room.run(0.1);
    assert_eq!(room.objective(), "Somebody is missing this cap.");
    room.show(Year::Then);
    assert!(room.hand(CAP, CONDUCTOR));
    room.run(4.0);
    // The gate is open, and it takes a while until somebody remembers.
    assert_eq!(room.objective(), "The late tram has no board. It does not know where to go.");
    assert!(room.plainly().contains("1936") && room.plainly().contains("SKY"));
    room.run(41.0);
    assert_eq!(room.objective(), "The late tram has no board. It had one in 1936.");
    room.show(Year::Film);
    assert!(room.plainly().starts_with("Take the board SKY"));
    room.take(SKY);
    room.run(0.1);
    assert!(room.objective().contains("not the year"), "{}", room.objective());
    room.show(Year::Then);
    assert!(room.objective().contains("empty bracket"));
    assert!(room.now.cradle(&room.game, BRACKET, SKY));
    room.feet = Vec3::new(-2.0, 0.0, -4.0);
    room.run(0.1);
    // Most of them have long been in by now, and then it is ready at once.
    assert!(["They are getting in. Leave them room at the door.", "The late tram is ready. Get in."].contains(&room.objective()));
    room.show(Year::Today);
    assert_eq!(room.objective(), "The late tram is ready, in August 1988.");
    room.show(Year::Then);
    room.run(6.0);
    assert!(matches!(room.night().call, Call::Rises(_)), "{:?}", room.night().call);
    assert_eq!(room.objective(), "It is letting its steps down. Stand back a little.");
    room.run(16.0);
    assert!(room.night().ready());
    assert_eq!(room.objective(), "The late tram is ready. Up the steps, at either end.");
    assert!(room.plainly().starts_with("Walk up the step"));
    room.feet = Vec3::new(TRACKS[1], queue::FLOOR + room.night().lift(), DOOR_Z - 1.5);
    room.run(0.1);
    assert_eq!(room.objective(), "The late tram is leaving.");
}

#[test]
fn they_are_let_in_before_the_player() {
    let mut room = Room::new();
    room.name_it();
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.bring(CAP, CONDUCTOR);
    room.run(3.0);
    assert!(matches!(room.night().call, Call::Boards(_)));
    assert_eq!(room.objective(), "They are getting in. Leave them room at the door.");
}

#[test]
fn before_the_last_lap_the_hint_key_shows_labels() {
    let mut room = Room::new();
    assert!(room.acts().hints.is_some());
    room.chapter = Chapter::Park;
    room.run(0.2);
    assert!(room.acts().hints.is_none() && room.acts().objective.is_none());
    assert!(room.acts().remarks.is_empty());
}

/// The plainest hint is true wherever the thing is by then.
#[test]
fn the_plainest_hint_knows_where_a_thing_was_left() {
    let mut room = Room::new();
    room.show(Year::Today);
    room.take(PHONES);
    room.show(Year::Then);
    assert!(room.hand(PHONES, queue::FIRST));
    room.run(5.0);
    assert!(room.plainly().contains("take the headphones back"), "{}", room.plainly());
    room.take(PHONES);
    room.let_go(PHONES);
    room.run(0.5);
    assert!(room.first().starts_with("The headphones lie"), "{}", room.first());
    assert!(room.first().ends_with("in August 1988."), "{}", room.first());
    // By the queue somebody keeps an eye on it, but not for ever.
    room.show(Year::Today);
    room.run(75.0);
    assert!(room.plainly().starts_with("Go to the shelf under the sign LOST PROPERTY and take the headphones"));
}

#[test]
fn whoever_looks_in_the_wrong_year_is_told_so() {
    let mut room = Room::new();
    assert!(room.remark("lost property").is_none(), "there they are");
    assert_eq!(room.remark("gate"), Some("Shut. The late tram ran in August 1988"));
    assert!(room.remark("bracket").is_none(), "nobody needs a board yet");
    room.show(Year::Then);
    assert_eq!(room.remark("lost property"), Some("Nothing here yet. It is only 1988"));
    assert_eq!(room.remark("lamp of No. 9"), Some("Nothing on it yet. It is only 1988"));
    assert_eq!(room.remark("gate"), Some("Shut until everybody is complete"));
    room.bring(PHONES, LISTENER);
    assert!(room.remark("lost property").is_some(), "the sunglasses are still to be found");
    room.throw_up();
    assert!(room.remark("lost property").is_none() && room.remark("lamp of No. 9").is_some());
    room.bring(CAP, CONDUCTOR);
    room.run(3.0);
    assert!(room.remark("lamp of No. 9").is_none());
    assert!(room.remark("gate").is_none(), "it is open, and one walks through there");
    assert_eq!(room.remark("bracket"), Some("Empty. It held a board once"));
    // The right place and the wrong year.
    room.show(Year::Film);
    room.take(SKY);
    room.show(Year::Today);
    assert_eq!(room.remark("bracket"), Some("Nobody is here to ride it. They wait in August 1988"));
    room.show(Year::Then);
    assert!(room.remark("bracket").is_none(), "there the bracket itself answers");
    // Let go of there, it falls, and the hints say so.
    room.let_go(SKY);
    room.run(1.5);
    assert!(room.now.items[SKY].pose.position.y < 0.3, "{:?}", room.now.items[SKY].pose);
    assert!(room.plainly().starts_with("Pick the board up"));
}

#[test]
fn a_lost_thing_does_not_leave_its_colour_in_the_film() {
    let mut room = Room::new();
    room.show(Year::Today);
    room.take(SHADES);
    room.show(Year::Film);
    room.run(0.3);
    assert_eq!(room.remark("tram board"), Some("Our hands are full. That goes down first"));
    let film = room.now.film.as_ref().expect("a film set");
    assert!(!room.now.items[SKY].lies(), "it is not there for anybody whose hands are full");
    assert!(film.has_colour(SHADES) && !film.has_colour(SKY));
    // It hangs where it hung, and with empty hands it can be had.
    room.throw(SHADES, Vec3::new(1.0, 1.0, 6.0), Vec3::ZERO);
    room.run(0.3);
    assert!(room.remark("tram board").is_none() && room.now.items[SKY].lies());
    assert!(room.now.items[SKY].pose.position.distance(home(SKY)) < 0.2);
    room.take(SKY);
    // Out of there with full hands: it is back on its string for the next time.
    let mut room = Room::new();
    room.take(SHADES);
    room.show(Year::Film);
    room.run(0.3);
    room.show(Year::Then);
    room.run(0.3);
    assert!(!room.there(SKY));
    room.show(Year::Film);
    room.throw(SHADES, Vec3::new(1.0, 1.0, 6.0), Vec3::ZERO);
    room.run(0.3);
    assert!(room.there(SKY) && room.now.items[SKY].lies());
}

#[test]
fn whatever_went_grey_is_back_on_the_shelf_in_its_colours() {
    use crate::interact::film::state::Taker;
    let mut room = Room::new();
    room.take(SHADES);
    room.show(Year::Film);
    // However that has come about.
    let gave = room.now.film.as_mut().and_then(|film| film.pass(SHADES, Taker::Item(SKY)));
    assert_eq!(gave, Some(true));
    room.let_go(SHADES);
    room.run(0.2);
    room.show(Year::Today);
    room.run(0.2);
    assert!(room.there(SHADES));
    assert!(room.now.items[SHADES].pose.position.distance(home(SHADES)) < 0.1);
    let film = room.now.film.as_ref().expect("a film set");
    assert!(film.has_colour(SHADES) && !film.has_colour(SKY));
}

#[test]
fn those_nearby_show_whose_it_is() {
    let mut room = Room::new();
    room.take(PHONES);
    room.show(Year::Then);
    room.feet = Vec3::new(0.2, 0.0, 1.5);
    let near = |room: &Room| {
        let owner = room.night().queue.all[LISTENER].head();
        (queue::FIRST..CAST).filter(|who| room.doing(*who) == Act::Point(owner)).count()
    };
    room.run(8.0);
    assert_eq!(near(&room), 0, "nobody is helped who has only just come");
    room.run(6.0);
    assert_eq!(near(&room), 2);
    let shelf = (0..CAST).any(|who| room.doing(who) == Act::Point(state::SHELF));
    assert!(!shelf, "that is where they come from");
    assert!(!matches!(room.doing(LISTENER), Act::Point(_)));
    // Whose it is holds out their hands for it.
    room.feet = room.night().queue.all[LISTENER].manner.feet() - Vec3::X * 1.4;
    room.run(0.2);
    assert!(matches!(room.doing(LISTENER), Act::Want(_)), "{:?}", room.doing(LISTENER));
}

#[test]
fn playing_with_a_ball_is_no_progress() {
    let mut room = Room::new();
    room.show(Year::Then);
    let points = |room: &Room| (queue::FIRST..CAST).any(|who| room.doing(who) == Act::Point(state::SHELF));
    let mut pointed = false;
    for second in 0..50 {
        if second % 10 == 0 && room.night().ball.flies().is_none() {
            let from = room.night().queue.all[7].head() + Vec3::new(-1.8, -0.2, 0.0);
            room.take(BALL);
            room.throw(BALL, from, Vec3::new(5.0, 1.6, 0.0));
        }
        room.now.play(&room.game, BOOMBOX);
        room.run(1.0);
        assert!(second > 33 || !points(&room));
        pointed |= points(&room);
    }
    assert!(pointed, "nobody has shown them the shelf");
}

#[test]
fn a_lamp_wants_to_be_looked_at_when_nobody_gets_any_further() {
    let mut room = Room::new();
    let dimmest = |room: &mut Room| {
        (0..80).fold([1.0_f32; 2], |least, _| {
            room.run(0.1);
            let now = room.night().lamps();
            [least[0].min(now[0]), least[1].min(now[1])]
        })
    };
    room.run(40.0);
    assert_eq!(dimmest(&mut room), [1.0; 2], "not before they know what for");
    room.show(Year::Then);
    room.run(36.0);
    assert_eq!(dimmest(&mut room), [1.0; 2], "in 1988 there is nothing there");
    room.show(Year::Today);
    let [shelf, cap] = dimmest(&mut room);
    assert!(shelf < 0.4 && cap == 1.0, "{shelf} {cap}");
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.run(36.0);
    room.show(Year::Today);
    let [shelf, cap] = dimmest(&mut room);
    assert!(shelf == 1.0 && cap < 0.4, "{shelf} {cap}");
    // Slowly: nothing in here flashes.
    let mut last = room.night().lamps()[1];
    for _ in 0..600 {
        room.tick();
        let now = room.night().lamps()[1];
        assert!((now - last).abs() < 0.03, "{last} and then {now}");
        last = now;
    }
}

#[test]
fn he_shows_where_the_board_goes_and_where_it_was() {
    let mut room = Room::new();
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.bring(CAP, CONDUCTOR);
    room.run(12.0);
    assert!(room.ever(8.5, CONDUCTOR, Act::Point(board::POSTER)), "the poster first");
    assert!(room.ever(30.0, CONDUCTOR, Act::Point(stage::BOARD)), "then where it still hangs");
    room.show(Year::Film);
    room.take(SKY);
    room.show(Year::Then);
    room.feet = Vec3::new(-0.8, 0.0, -5.5);
    room.run(0.2);
    assert_eq!(room.doing(CONDUCTOR), Act::Point(state::NOSE), "at once");
    // He does not stand in front of it himself, for whoever comes down the aisle.
    let him = room.night().queue.all[CONDUCTOR].manner.feet();
    for eye in [Vec3::new(-0.2, 0.0, -6.0), Vec3::new(-0.2, 0.0, -4.0), Vec3::new(1.9, 0.0, -5.3)] {
        let way = (state::NOSE - eye).with_y(0.0);
        let k = ((him - eye).dot(way) / way.length_squared()).clamp(0.0, 1.0);
        let off = (eye + way * k - him).with_y(0.0).length();
        assert!(off > 0.6, "he is {off} m from the line from {eye}");
    }
}

#[test]
fn a_good_ticket_does_not_make_him_complete() {
    use super::play::Paper;
    let mut room = Room::new();
    room.show(Year::Then);
    room.now.play(&room.game, BOOTH);
    room.run(12.0);
    room.take(STRIP);
    room.run(4.0);
    room.feet = room.night().queue.all[CONDUCTOR].manner.feet() + Vec3::new(-1.2, 0.0, 0.4);
    room.run(2.0);
    assert_eq!(room.night().strip.paper, Paper::Punched);
    assert!(matches!(room.doing(CONDUCTOR), Act::Raise(_) | Act::Watch | Act::Hang), "{:?}", room.doing(CONDUCTOR));
}

/// Wherever somebody waits at the gate: he gets to the bracket, or close enough to show it.
#[test]
fn nobody_keeps_him_from_the_bracket() {
    for feet in [Vec3::new(0.45, 0.0, -7.67), Vec3::new(0.3, 0.0, DOOR_Z), Vec3::new(0.25, 0.0, -7.05)] {
        let mut room = Room::new();
        room.feet = feet;
        room.bring(PHONES, LISTENER);
        room.throw_up();
        room.bring(CAP, CONDUCTOR);
        room.feet = feet;
        room.run(15.0);
        assert!(room.ever(9.0, CONDUCTOR, Act::Point(board::POSTER)), "{feet}: {:?}", room.doing(CONDUCTOR));
    }
}

/// Whoever looks at one of the three with nothing in hand hears what is wrong with them, and something else at the others.
#[test]
fn a_look_at_one_of_the_three_says_what_is_missing() {
    let mut room = Room::new();
    let three = ["the one with the Walkman", "lifeguard", "conductor"];
    assert!(three.iter().all(|of| room.remark(of).is_none()), "nobody is there today");
    room.show(Year::Then);
    assert!(three.iter().all(|of| room.remark(of).is_some()));
    // And everybody else has something to be said about them, each their own.
    let said: Vec<_> = room.acts().remarks.iter().filter(|remark| remark.of == "guest").map(|remark| remark.says).collect();
    let differ: std::collections::HashSet<_> = said.iter().collect();
    assert!(said.len() == CAST - 3 && differ.len() == said.len(), "{said:?}");
    room.show(Year::Today);
    room.take(SHADES);
    room.show(Year::Then);
    assert!(three.iter().all(|of| room.remark(of).is_none()), "the hands are full");
    // The wrong one says so, for as long as they have them.
    assert!(room.hand(SHADES, queue::DANCER));
    room.run(0.3);
    let wrong = |room: &Room| room.acts().remarks.iter().filter(|remark| remark.says.starts_with("Wrong collar")).count();
    assert_eq!(wrong(&room), 1);
    room.run(6.0);
    assert_eq!(wrong(&room), 1);
    room.take(SHADES);
    let seat = room.night().queue.all[LIFEGUARD].head();
    room.throw(SHADES, seat - Vec3::X * 0.5, Vec3::X);
    room.run(0.5);
    assert_eq!(wrong(&room), 0);
    assert_eq!(room.remark("lifeguard"), Some("Sees everything now, and stays up there"));
    assert!(room.remark("conductor").is_some());
}

/// The cap is not where the other two are: the hint says so, and so does its empty place, for whoever looks there.
#[test]
fn the_cap_is_said_to_be_gone_from_the_shelf() {
    let mut room = Room::new();
    assert!(room.remark("mark of a cap").is_some_and(|says| says.contains("No. 9")));
    room.show(Year::Then);
    assert!(room.remark("mark of a cap").is_none(), "nothing is lost yet");
    room.bring(PHONES, LISTENER);
    room.throw_up();
    room.show(Year::Today);
    room.run(0.2);
    let hints = room.acts().hints.expect("there always are some");
    assert!(hints[0].contains("no longer on the lost-property shelf"), "{hints:?}");
    assert!(hints[1].contains("green tram") && hints[2].contains("No. 9"), "{hints:?}");
    room.take(CAP);
    room.run(0.1);
    assert!(room.remark("mark of a cap").is_none());
}

/// Once the ball is in the air it is said that it is only play.
#[test]
fn the_queue_only_plays() {
    let mut room = Room::new();
    room.show(Year::Then);
    let from = room.night().queue.all[7].head() + Vec3::new(-1.8, -0.2, 0.0);
    // Past everybody it is said as well.
    for speed in [Vec3::new(-5.0, 1.6, 0.0), Vec3::new(5.0, 1.6, 0.0)] {
        room.feet = Vec3::new(-0.4, 0.0, -2.0);
        room.take(BALL);
        room.run(0.1);
        room.throw(BALL, from, speed);
        let mut said = room.acts().toast;
        for _ in 0..(1.0 / room.dt) as u32 {
            room.tick();
            said = said.or(room.acts().toast);
        }
        assert!(said.is_some_and(|says| says.contains("Just for fun")), "{speed}: {said:?}");
    }
    assert!(room.night().ball.flies().is_some());
    let only = |room: &Room| room.acts().remarks.iter().filter(|remark| remark.says.starts_with("Only plays")).count();
    assert!(only(&room) > 6, "{}", only(&room));
    room.run(12.0);
    assert_eq!(only(&room), 0, "they have something of their own to say again");
}

/// Nothing else is where the one with the Walkman reaches, or it is taken for what is missing.
#[test]
fn she_reaches_for_the_plug_and_for_nothing_else() {
    use super::super::{booth, worn};
    let mut room = Room::new();
    room.show(Year::Then);
    room.feet = Vec3::new(-0.4, 0.0, 4.6);
    let mut holds = 0;
    for _ in 0..60 {
        room.run(0.1);
        let guest = room.night().queue.all[LISTENER];
        let off = (guest.head() - booth::BOX).with_y(0.0).length();
        assert!(off > 3.5, "the radio is {off} m from her");
        // She points at the shelf, too, and the radio is not behind that hand.
        let [shelf, radio] = [super::super::state::SHELF, booth::BOX].map(|at| (at - guest.head()).with_y(0.0));
        assert!(shelf.dot(radio) < 0.0, "{shelf} {radio}");
        if let Act::Take { at, .. } = guest.manner.doing() {
            holds += 1;
            let collar = guest.head() - Vec3::Y * 0.2;
            assert!(at.distance(collar) < 0.35, "{at} is not at her collar, {collar}");
        }
    }
    assert!(holds > 10 && worn::LOOSE.y < 1.48, "{holds}");
}
