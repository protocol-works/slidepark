//! Opening night. The house is sold out and every hat is turned to the hoist: the last reel is put
//! on by the player. Then the picture is in colour, and the colour does not stay on the screen. It
//! comes down the rows one by one, poppies come up where it has been, and whoever it reaches gets
//! up and claps. They want to see somebody take a bow, and then the picture closes round a ball in
//! the sky.

mod bow;
mod ovation;
mod posy;
mod show;

use relic::prelude::*;

use super::cast;
use super::lost::looks_at;
use super::reel::Showing;
use super::relay::Relay;
use super::state::{FLOWER, REEL};
use crate::interact::film::{Acts, Facts, Leak};
use crate::zones::cinema::seats;
use crate::zones::guests::{Act, Bearing, Dress, Manner, Style};
pub use ovation::attend;
pub use posy::{Posy, bouquet};
pub use show::Show;

/// Where the colour comes from: the ball in the last scene of the picture.
pub const BALL_IN_FILM: Vec3 = Vec3::new(-1.12, 4.5, -10.25);
/// That scene.
pub const LAST_SCENE: u8 = 14;
/// Seconds of the last reel before its colour comes, those of each of its new scenes before that, how
/// many rows a second the colour takes, and how deep a row is.
const LATE: f32 = 8.6;
const EACH: f32 = 2.5;
const RATE: f32 = 2.2;
const ROW: f32 = 0.98;
/// How far it has to go, and the part of that which is in full colour.
const ALL: f32 = 27.0;
const FULL: f32 = 0.86;
/// Seconds the applause waits for somebody to bow.
const WAITS: f32 = 120.0;
/// Seconds somebody has to look down for that to be a bow.
const HELD: f32 = 0.3;
/// Seconds from the bow until the picture may close.
const THANKS: f32 = 4.6;
/// Seconds somebody has to look at the picture until it does, and after which it waits no longer.
const LOOKS: f32 = 0.6;
const ENDS: f32 = 70.0;
/// Seconds the flowers at their feet are what matters, to be found and thrown back.
const LIES: f32 = 32.0;
/// Seconds the picture stays round the ball at most for somebody who has looked away.
const STAYS: f32 = 15.0;
/// Seconds it waits for somebody who has a flower in the hand.
const PATIENCE: f32 = 45.0;
/// The picture closes round the ball, stays so, and closes: when, in seconds.
const IRIS: [f32; 3] = [2.0, 3.3, 4.3];
/// How large the ball is.
const BALL: f32 = 1.05;
/// When the lights begin to go down, and when they are out.
const LIGHTS: (f32, f32) = (3.4, 5.6);
/// Seconds the lamps of the house take to go down, and to come up again.
const DIMS: (f32, f32) = (3.2, 3.6);
/// The furthest corner of the screen from the ball.
const CORNER: f32 = 5.4;
/// Middle of the screen and half its size.
const SCREEN: (Vec3, Vec2) = (Vec3::new(0.0, 3.72, -10.297), Vec2::new(3.62, 2.05));

/// How far the evening has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Night {
    /// It is another evening.
    #[default]
    Ahead,
    /// They wait for the last reel.
    Waits,
    /// It runs, for so many seconds.
    Runs(f32),
    /// They clap, for so many seconds.
    Stands(f32),
    /// Somebody has bowed, there, so many seconds ago.
    Bowed(f32, Vec3),
    /// The picture closes, for so many seconds; and where the flowers lie.
    Closes(f32, Option<Vec3>),
}

/// The state of it.
#[derive(Clone, Debug)]
pub struct Gala {
    /// How far it has come.
    pub night: Night,
    /// Whoever has only come tonight.
    pub house: Vec<Manner>,
    /// The flowers that come down at the player's feet.
    pub posy: Posy,
    /// How far up the lamps of the house are, `0.0..=1.0`.
    lit: f32,
    /// Seconds the player has looked down from the stage, has looked at the picture, and has been up
    /// there in front of the house.
    bent: f32,
    looked: f32,
    up: f32,
    /// Seconds since everything but the picture was over, and those it has waited to be seen closing.
    over: f32,
    held: f32,
    /// Seconds the player has been up there since the house got on its feet: that is what the last
    /// few have waited for.
    pub climbed: f32,
    /// Whoever of the house is to lift the hat next.
    pub greets: Option<usize>,
    /// Whether the player is up there in front of the house.
    pub is_up: bool,
}

impl Default for Gala {
    fn default() -> Self {
        let seated = |(who, (row, side, index))| {
            Manner::new(seats::place(row, side, index), 0.0, Bearing::Seated)
                .sized(visitor(who).1.size())
        };
        Self {
            night: Night::Ahead,
            house: others().enumerate().map(seated).collect(),
            posy: Posy::None,
            lit: 1.0,
            bent: 0.0,
            looked: 0.0,
            up: 0.0,
            over: 0.0,
            held: 0.0,
            climbed: 0.0,
            greets: None,
            is_up: false,
        }
    }
}

/// The seat in the front row that nobody has taken.
const FREE: (u32, f32, u32) = (0, 1.0, 0);

/// The floor under that seat.
pub fn free_seat() -> Vec3 {
    let (row, side, index) = FREE;
    seats::place(row, side, index)
}

/// The seats of those who have only come tonight. One in the front row is free.
fn others() -> impl Iterator<Item = (u32, f32, u32)> {
    seats::all().filter(|seat| !cast::TAKEN.contains(seat) && *seat != FREE)
}

/// What number `who` of those came in.
pub fn visitor(who: usize) -> (Dress, Style) {
    cast::person(who * 5 + who / 9 + 3)
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Something of its own for whoever is at `at`, `0.0..1.0`.
fn own(at: Vec3) -> f32 {
    (at.x * 7.31 + at.z * 3.17).sin().abs()
}

impl Night {
    /// Seconds since the last reel started to run.
    fn clock(self) -> f32 {
        match self {
            Self::Ahead | Self::Waits => 0.0,
            Self::Runs(t) => t,
            _ => 1e3,
        }
    }

    /// How far the colour has come from the screen: from row to row, with a breath at each.
    fn reach(self) -> f32 {
        let rows = ((self.clock() - LATE) * RATE).max(0.0);
        ((rows.floor() + smooth(rows.fract())) * ROW).min(ALL)
    }

    /// Seconds since the colour came to `at`; negative before.
    pub fn since(self, at: Vec3) -> f32 {
        let rows = at.distance(BALL_IN_FILM) / FULL / ROW;
        self.clock() - LATE - rows / RATE
    }

    /// How far down the cushion of the seat at `place` is: they fold up when somebody has got up, but
    /// for the `free` one. The player has been on the stage for `climbed` seconds.
    fn seated(self, place: Vec3, free: bool, climbed: f32) -> f32 {
        let up = ovation::risen(self, place, climbed) - 0.35;
        if free { 1.0 } else { 1.0 - smooth(up / 0.5) }
    }

    /// How far something at `at` has come up where the colour has been, a little over `1.0` for a
    /// moment.
    pub fn bloom(self, at: Vec3) -> f32 {
        let k = ((self.since(at) - 0.8 * own(at)) / 1.1).clamp(0.0, 1.0);
        let back = k - 1.0;
        1.0 + 2.7 * back * back * back + 1.7 * back * back
    }

    /// How wide the picture still is round the ball, or `None` if it is all there.
    fn iris(self) -> Option<f32> {
        let Self::Closes(t, _) = self else {
            return None;
        };
        let [closes, holds, shuts] = IRIS;
        Some(if t < closes {
            CORNER + (BALL - CORNER) * smooth(t / closes)
        } else {
            BALL * (1.0 - smooth((t - holds) / (shuts - holds)))
        })
    }

    /// Seconds since flowers were thrown to somebody, and where they stood.
    fn thrown(self) -> Option<(f32, Vec3)> {
        match self {
            Self::Bowed(t, at) => Some((t, at)),
            Self::Closes(_, at) => at.map(|at| (1e3, at)),
            _ => None,
        }
    }

    /// What is on the screen once the last reel runs.
    pub fn picture(self) -> Option<Showing> {
        let last = Showing::Still(LAST_SCENE);
        match self {
            Self::Ahead | Self::Waits => None,
            Self::Runs(t) => Some(Showing::fresh(t, 3, EACH).unwrap_or(last)),
            _ => Some(last),
        }
    }

    /// Whether the last reel is on.
    pub fn runs(self) -> bool {
        !matches!(self, Self::Ahead | Self::Waits)
    }
}

impl Gala {
    /// The evening begins, or begins where the last reel is `up` already.
    pub fn arrive(&mut self, tonight: bool, up: bool) {
        *self = Self::default();
        self.night = match (tonight, up) {
            (false, _) => Night::Ahead,
            (true, false) => Night::Waits,
            (true, true) => Night::Runs(LATE),
        };
    }

    /// The last reel has got to the booth.
    pub fn start(&mut self) {
        if self.night == Night::Waits {
            self.night = Night::Runs(0.0);
        }
    }

    /// How far up the lamps of the house are, `0.0..=1.0`.
    pub fn lamps(&self) -> f32 {
        smooth(self.lit)
    }

    /// Where the booth's lamp is, if it has anything to show.
    pub fn light(&self) -> Option<Vec3> {
        bow::light(self.night, self.over)
    }

    /// How much of the light from the screen is that of a sunset.
    pub fn colour(&self) -> f32 {
        smooth(self.night.reach() / 6.0)
    }

    /// Moves on by `dt`. Everybody without anything better to do looks at `matter`, and reaches for
    /// it if the `relay` brings it to them.
    pub fn step(
        &mut self,
        dt: f32,
        facts: &Facts<'_>,
        acts: &mut Acts,
        matter: Vec3,
        relay: Option<Relay>,
    ) {
        let (down, up) = DIMS;
        let to = bow::lamps(self.night, self.over > 0.0);
        self.lit += (to - self.lit).clamp(-dt / down, dt / up);
        let count = |on: bool, t: f32| if on { t + dt } else { 0.0 };
        self.bent = count(bow::is_down(facts), self.bent);
        self.looked = count(bow::sees_picture(facts), self.looked);
        let looks = self.looked > LOOKS;
        self.night = match self.night {
            Night::Runs(_) if self.night.reach() >= ALL => {
                acts.cue("applause", SCREEN.0 + Vec3::Z * 12.0, 1.0);
                Night::Stands(0.0)
            }
            Night::Runs(t) => {
                if t < LATE && t + dt >= LATE {
                    acts.cue("colour-comes", BALL_IN_FILM, 1.0);
                }
                Night::Runs(t + dt)
            }
            Night::Stands(_) if self.bent > HELD => {
                acts.cue("flowers-fly", SCREEN.0 + Vec3::Z * 5.0, 0.8);
                Night::Bowed(0.0, facts.feet.unwrap_or(bow::MARK))
            }
            Night::Stands(t) if t > WAITS && (looks || t > WAITS + ENDS) => {
                acts.cue("iris", SCREEN.0, 0.8);
                Night::Closes(0.0, None)
            }
            Night::Stands(t) => Night::Stands(t + dt),
            // Whoever has a flower in the hand is given the time to throw it, and nobody has the end
            // happen behind their back.
            Night::Bowed(t, at)
                if t > THANKS
                    && !self.posy.busy()
                    && !(facts.holds(FLOWER) && t < PATIENCE)
                    && (looks || t > ENDS) =>
            {
                acts.cue("iris", SCREEN.0, 0.8);
                Night::Closes(0.0, Some(at))
            }
            Night::Bowed(t, at) => Night::Bowed(t + dt, at),
            Night::Closes(t, at)
                if (IRIS[0]..IRIS[1]).contains(&t) && self.looked <= 0.0 && self.held < STAYS =>
            {
                self.held += dt;
                Night::Closes(t, at)
            }
            Night::Closes(t, at) => Night::Closes(t + dt, at),
            same => same,
        };
        let up_there = bow::is_up(facts);
        self.is_up = up_there;
        if up_there && matches!(self.night, Night::Stands(_)) {
            self.up += dt;
        }
        let over = matches!(self.night, Night::Bowed(t, _) if t > THANKS
            && !facts.holds(FLOWER)
            && !self.posy.busy()
            && !bow::has_flowers(self.posy.lies(), t));
        if over {
            self.over += dt;
        }
        let stands = matches!(self.night, Night::Stands(t) if up_there || t > 26.0);
        if stands || matches!(self.night, Night::Bowed(..) | Night::Closes(..)) {
            self.climbed += dt;
        }
        if self.night.reach() > 0.0 {
            acts.leaks.push(Leak::new(BALL_IN_FILM, self.night.reach()));
        }
        if let Night::Closes(t, _) = self.night {
            acts.curtain = smooth((t - LIGHTS.0) / (LIGHTS.1 - LIGHTS.0));
            if t >= LIGHTS.1 {
                acts.curtain = 1.0;
            }
        }
        acts.objective = match self.night {
            Night::Runs(t) if t < LATE => Some("The last reel."),
            Night::Runs(_) => Some("It was in colour all along."),
            Night::Stands(t) => Some(bow::says(t, self.up)),
            Night::Bowed(..) if facts.holds(FLOWER) => Some("Somebody would like that back."),
            Night::Bowed(..) if self.posy.busy() => Some("Somebody has something for you."),
            Night::Bowed(t, _)
                if bow::has_flowers(self.posy.lies(), t)
                    || (self.posy.lies() && self.sees_posy(facts)) =>
            {
                Some("White flowers, among the poppies. Somebody would like them back.")
            }
            Night::Closes(t, _) if t > IRIS[2] => Some("The end."),
            Night::Bowed(..) | Night::Closes(..) if self.looked > 0.0 => {
                Some("The picture goes on.")
            }
            Night::Bowed(..) | Night::Closes(..) => Some("The picture goes on, behind you."),
            _ => acts.objective,
        };
        let night = self.night;
        self.posy.step(dt, night, &mut self.house, facts, acts);
        // Whoever sits in front of the stage sees where the reel lies that everybody waits for.
        let lies = facts.items.get(REEL).filter(|reel| reel.lies());
        let lies = lies.filter(|_| night == Night::Waits && relay.is_none());
        let shows = lies.map(|reel| reel.pose.position);
        let row = seats::place(0, 1.0, 0).z;
        let greets = self.greets.take();
        let brings = facts.feet.is_some() && facts.holds(REEL) && night == Night::Waits;
        for (who, guest) in self.house.iter_mut().enumerate() {
            attend(guest, night, matter, facts.eye, self.climbed);
            if self.posy.has(who) {
                self.posy.act(guest, facts.eye);
            } else if night == Night::Waits {
                let reaches = relay.and_then(|relay| relay.reaches(who + cast::GUESTS, guest));
                let front = (guest.feet().z - row).abs() < 0.1 && own(guest.feet()) > 0.4;
                guest.act(match shows.filter(|_| front && reaches.is_none()) {
                    Some(at) => Act::Point(at),
                    None => asks(guest, brings.then_some(facts.eye), reaches),
                });
                if greets == Some(who) {
                    guest.tip();
                }
            }
            guest.step(dt);
        }
    }
}

impl Gala {
    /// Whether the player looks at the flowers.
    fn sees_posy(&self, facts: &Facts<'_>) -> bool {
        (facts.items.get(FLOWER)).is_some_and(|flower| looks_at(facts, flower.pose.position, 0.88))
    }
}

/// What `guest` does with their hands while something is on its way to the hoist: they lift them to
/// what they are to pass along, wherever that `reaches` them, and hold one out to whoever `brings`
/// it.
pub fn asks(guest: &Manner, brings: Option<Vec3>, reaches: Option<Vec3>) -> Act {
    let head = guest.head();
    let near = |at: &Vec3| (*at - head).with_y(0.0).length() < 4.6;
    if let Some(at) = reaches {
        Act::Raise(at)
    } else if let Some(eye) = brings.filter(|at| near(at) && own(guest.feet()) > 0.45) {
        Act::Offer(eye - Vec3::Y * 0.4)
    } else {
        Act::Rest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_house_is_full_but_for_one_seat() {
        let gala = Gala::default();
        let all = seats::all().count();
        assert_eq!(gala.house.len() + cast::TAKEN.len() + 1, all);
    }

    #[test]
    fn the_colour_comes_to_every_row_and_never_goes_back() {
        let mut last = 0.0;
        for k in 0..2000 {
            let night = Night::Runs(k as f32 * 0.015);
            assert!(night.reach() >= last);
            last = night.reach();
        }
        assert_eq!(last, ALL);
        for guest in &Gala::default().house {
            assert!(guest.head().distance(BALL_IN_FILM) < ALL * FULL);
            assert!(Night::Runs(28.0).bloom(guest.head()) > 0.99);
            assert!(Night::Runs(0.0).bloom(guest.head()).abs() < 1e-3);
        }
    }

    #[test]
    fn the_iris_closes_all_the_way_before_the_lights_are_out() {
        assert_eq!(Night::Bowed(1.0, Vec3::ZERO).iris(), None);
        let wide = |t: f32| Night::Closes(t, None).iris().unwrap_or(f32::MAX);
        assert!((wide(0.0) - CORNER).abs() < 1e-4);
        assert!((wide(2.6) - BALL).abs() < 1e-4, "it stays round the ball");
        assert!(wide(LIGHTS.1) <= 0.0 && show::edge(show::RINGS - 1).abs() < 1e-4);
    }
}
