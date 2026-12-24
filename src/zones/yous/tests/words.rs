//! What the room says to somebody who has to find out for themselves: the objective, the hint key, and what a ball in
//! another's hand gets for an answer.

use super::*;
use crate::zones::yous::bath::LIES;

impl Plays {
    fn says(&self) -> &'static str {
        self.game.hud().objective
    }

    /// The three lines of the hint key.
    fn hints(&mut self) -> [&'static str; 3] {
        let film = self.game.play_mut().film(YOUS).expect("a film set");
        film.acts.hints.expect("there always are some")
    }

    /// The plainest of them.
    fn plainly(&mut self) -> &'static str {
        self.hints()[2]
    }

    /// Goes to `x`, `z` on their own floor.
    fn goes(&mut self, x: f32, z: f32) {
        let side = self.side();
        self.play(vec![Step::WalkTo(side.own(side.lies(x, 0.0, z)))]);
    }

    /// Onto their own plate of the two beside the cabins.
    fn goes_on_plate(&mut self) {
        let [x, _, z] = plan::PLATES[self.side() as usize];
        self.goes(x, z);
        self.wait(0.3);
    }

    /// Before the cage.
    fn goes_to_cage(&mut self) {
        self.goes((plan::DOOR.0 + plan::DOOR.1) * 0.5, plan::CAGE.4 + 1.2);
    }

    /// The ball by green's cabin into the bowl, as the hints say, and out of the cage again.
    fn fills(&mut self) {
        let me = |x, y, z| Side::Green.own(Side::Green.lies(x, y, z));
        let [x, y, z] = plan::BOWL;
        self.play(vec![
            Step::WalkTo(me(6.4, 0.0, 6.7)),
            Step::LookAtItem(LIES),
            Step::Interact,
            Step::Wait(0.3),
        ]);
        assert!(self.plainly().contains("look at the bowl and press E"));
        self.goes_to_cage();
        self.play(vec![
            Step::WalkTo(me(1.9, 0.0, plan::CAGE.4 - 1.0)),
            Step::LookAt(me(x, y, z)),
            Step::Interact,
            Step::Wait(1.2),
        ]);
        assert!(self.plainly().starts_with("Stand on the green plate"));
        self.play(vec![
            Step::WalkTo(me(2.1, 0.0, plan::CAGE.4 - 0.9)),
            Step::Wait(0.8),
        ]);
        self.goes_to_cage();
    }

    /// At the wheel, for so many seconds.
    fn winds(&mut self, seconds: f32) {
        let mut steps: Vec<Step> = pink()[8..].iter().take(2).cloned().collect();
        steps.push(Step::Hold(seconds));
        self.play(steps);
    }
}

/// Every wrong way there is says what is wrong with it, and what the hints say then gets it done.
#[test]
fn somebody_who_has_no_idea_is_told_and_gets_it_done() {
    let mut plays = Plays::new(60.0);
    plays.wait(0.5);
    assert_eq!(plays.says(), "Three plates, and only one of us.");
    assert!(plays.plainly().starts_with("Hold E at the wheel"));
    assert_eq!(plays.game.hud().leads_to, Some("GREEN"));

    // The plate is what one sees first.
    plays.goes_on_plate();
    assert_eq!(plays.says(), "One lamp. Our wheel has not been turned.");
    assert!(plays.plainly().starts_with("Hold E at the wheel"));
    plays.turn();
    assert!(plays.says().starts_with("Green now."));
    plays.wait(4.0);
    assert_eq!(plays.says(), "Green now. It begins when we step out.");
    assert_eq!(plays.game.hud().leads_to, Some("BLUE"));
    plays.goes_to_cage();
    assert_eq!(plays.says(), "Shut. The pink pipe goes back to a wheel.");
    assert!(plays.plainly().starts_with("Press V until we are pink."));
    plays.goes_on_plate();
    assert_eq!(plays.says(), "Our lamp burns. Our bowl is still empty.");
    plays.turn();
    assert_eq!(plays.game.hud().leads_to, Some("PINK"));
    plays.goes(0.0, 7.6);
    plays.wait(3.0);
    assert_eq!(plays.says(), "Whoever has the bowl has the bridge.");
    assert!(plays.plainly().starts_with("Press V until we are pink."));

    // So the wheel, but not for long, and no plate.
    plays.turn();
    plays.winds(1.6);
    assert!(
        plays.plainly().starts_with("Stand on the pink plate"),
        "{}",
        plays.plainly()
    );
    plays.turn();
    assert!(
        plays.plainly().starts_with("Pick up the ball"),
        "{}",
        plays.plainly()
    );
    plays.goes(inside(Side::Green), 6.4);
    plays.wait(20.0);
    plays.goes_to_cage();
    assert_eq!(
        plays.says(),
        "It was open. Pink let go of the wheel too soon."
    );
    assert!(plays.plainly().starts_with("Go back into our cabin"));
    plays.wait(5.5);
    assert_eq!(
        plays.says(),
        "Back into our cabin, and our turn begins again."
    );
    plays.goes(inside(Side::Green), 11.0);
    plays.wait(1.0);
    assert_eq!(plays.yous.borrow().time, Time::Waits, "and so it does");

    // Green does it now, while there is time, and pink has not gone to the plate.
    plays.turn();
    plays.turn();
    assert_eq!(plays.side(), Side::Pink);
    plays.winds(4.6);
    plays.turn();
    plays.fills();
    plays.goes_on_plate();
    assert_eq!(plays.says(), "Pink is not on their plate.");
    assert!(
        plays
            .plainly()
            .starts_with("Press V until we are pink. Turn the wheel once more")
    );
    plays.turn();
    assert!(
        plays
            .plainly()
            .starts_with("Press V until we are pink. Turn the wheel once more")
    );
    plays.play(blue());
    assert_eq!(plays.says(), "Pink is not on their plate.");
    assert!(
        plays
            .plainly()
            .starts_with("Press V until we are pink. Turn the wheel once more")
    );

    plays.turn();
    plays.play(pink());
    plays.wait(20.0);
    if !plays.open() {
        plays.turn();
        plays.turn();
        plays.play(blue());
        plays.wait(1.0);
    }
    assert!(plays.open());
    assert!(plays.says().starts_with("After them."));
    assert!(plays.plainly().contains("Walk "));
}

/// There is an answer in every tick of it, whoever plays and whatever they do.
#[test]
fn there_is_always_something_to_ask() {
    let mut plays = Plays::new(60.0);
    plays.wait(0.1);
    let mut before = plays.hints();
    let mut changes = 0;
    for side in Side::ALL {
        for step in script_of(side) {
            plays.play(vec![step]);
            let now = plays.hints();
            changes += u32::from(now != before);
            before = now;
            assert!(plays.game.ask(), "{side:?}");
        }
        if side != Side::Blue {
            plays.turn();
        }
    }
    plays.wait(1.0);
    assert!(plays.open());
    assert_eq!(plays.says(), "After them.");
    assert!(plays.plainly().contains("middle of the island"));
    // What is said goes with what is going on, and not with every step.
    assert!((5..14).contains(&changes), "{changes}");
}

/// Whoever ends beside the plate hears that this is why the old attempt stays, and otherwise that it got more done.
#[test]
fn the_reason_why_an_attempt_was_dropped() {
    let mut plays = Plays::new(60.0);
    let again = |plays: &mut Plays| {
        // A held switch is one's own turn once more.
        plays.play(vec![Step::HoldGoggles(1.2), Step::Wait(0.3)]);
        assert_eq!(plays.side(), Side::Pink);
        plays.says()
    };
    plays.winds(2.0);
    again(&mut plays);
    plays.goes_on_plate();
    assert!(
        again(&mut plays).starts_with("We did more of it"),
        "{}",
        plays.says()
    );
    plays.play(pink());
    again(&mut plays);
    plays.winds(2.0);
    assert!(
        again(&mut plays).starts_with("That one ended on the plate."),
        "{}",
        plays.says()
    );
}

/// A ball in the hand of a robe cannot be had, and that is what one is told.
#[test]
fn what_another_holds_is_theirs() {
    let mut plays = Plays::new(60.0);
    plays.play(pink()[..4].to_vec());
    plays.goes_on_plate();
    plays.turn();
    assert!(
        plays
            .game
            .play_mut()
            .film(YOUS)
            .is_some_and(|film| film.acts.remarks.is_empty())
    );
    plays.goes(inside(Side::Green), 7.4);
    plays.wait(14.0);
    let film = plays.game.play_mut().film(YOUS).expect("a film set");
    let remark = *film.acts.remarks.first().expect("they hold one");
    let at = Side::Green.way(Side::Green.room(remark.at));
    println!("it is at {at:.2}");
    plays.goes(at.x + 1.0, at.z - 1.2);
    let film = plays.game.play_mut().film(YOUS).expect("a film set");
    let remark = *film.acts.remarks.first().expect("they still hold it");
    plays.play(vec![Step::LookAt(remark.at), Step::Wait(0.2)]);
    let prompt = plays.game.hud().prompt.expect("an answer");
    assert_eq!(
        (prompt.object, prompt.reason),
        ("ball", "We are holding that one.")
    );
    assert!(!prompt.available);
}
