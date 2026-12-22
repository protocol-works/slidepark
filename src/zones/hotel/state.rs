//! What happens in the hotel, as pure state: the coconut in the pot, the three doors, the things
//! that fall through the house, the piano, the safe, and what everybody makes of it.

mod descent;
mod drops;
mod minds;
mod waltz;

use relic::prelude::*;

use super::burst::Burst;
use super::cast::{self, Guest};
use super::fall::{End, Hit, Path, smooth};
use super::plan::{self, ADRIFT, GALLERY, LEVERS, SAFE, TROLLEY, from_trunk};
use super::scenes::Scenes;
use crate::interact::bearer::{Bearer, Bearing};
use crate::interact::film::{Acts, Facts, Leak, Machine, Year};
use crate::interact::spec::Pose3;

/// The items.
pub const BUCKET: usize = 0;
pub const BAR_NUTS: [usize; 2] = [1, 2];
pub const PALM_NUTS: [usize; 3] = [3, 4, 5];
pub const DUCKS: [usize; 3] = [6, 7, 8];
pub const PIANO: usize = 9;
/// Everything that can fall through the house and be caught: all that comes before the piano.
const SMALL: usize = 9;
/// The cradles.
pub const CRADLE_POT: usize = 0;
/// The spot that takes colour: a lump of sugar.
pub const SPOT_SUGAR: usize = 0;
/// The toys: the levers of the three doors come first.
pub const TOY_BELL: usize = 3;
pub const TOY_CORD: usize = 4;
/// The puzzle.
pub const STEP_PLANT: usize = 0;
pub const STEP_CLIMB: usize = 1;
pub const STEP_DROP: usize = 2;
pub const STEP_PATH: usize = 3;
pub const STEP_PIANO: usize = 4;
pub const STEP_REEL: usize = 5;
/// Flags: the palm is there today, there is a sprout in the pot in 1936, the gap in the balustrade
/// is open, the safe is open, the reel is still in it, what is left of a piano lies on it.
pub const FLAG_PALM: u32 = 0;
pub const FLAG_SPROUT: u32 = 1;
pub const FLAG_SAFE: u32 = 3;
pub const FLAG_REEL: u32 = 4;
/// The balustrade has no gap.
pub const FLAG_WHOLE: u32 = 5;
pub const FLAG_WRECK: u32 = 6;
/// Barriers: the gap in the balustrade, the door of the safe, and its mattresses while they are
/// still fat.
pub const WALL_GAP: u32 = 0;
pub const WALL_SAFE: u32 = 1;
pub const WALL_PILE: u32 = 2;
/// How far below the room the trunk's floor waits until the palm has grown.
pub const BURIED: f32 = 100.0;
/// Which doors stand open at the start: with these, everything lands in the bed. One lever later it
/// leaves by the roof, and one more later the band has it.
pub const START: [bool; 3] = [false, true, false];
/// The door the band plays on.
pub const STAGE: usize = 2;

/// Seconds a coconut takes to sprout, and how long somebody hangs on to what they caught before it
/// throws it back up to the gallery or, if nobody is there, puts it back where it was.
const SPROUT: f32 = 0.9;
const SHOWS: f32 = 2.6;
const KEEP: f32 = 7.0;
/// How long that throw takes.
const TOSS: f32 = 1.7;
/// How much higher the safe stands on its mattresses until something drives it down into them, and
/// how much further than that they give at most.
pub const PROUD: f32 = 0.34;
const GIVE: f32 = 0.17;
/// Seconds a door takes, and how long after the last lever the rope lets go.
const DOOR: f32 = 1.4;
const SLIPS: f32 = DOOR + 0.5;
/// How long after the hit the door of the safe gives.
const OPENS: f32 = 0.12;
/// How much faster than a piano small things go, and how long they take to join its way.
const NIMBLE: f32 = 0.95;
const JOINING: f32 = 0.95;
/// Seconds the stage takes to open under a piano.
const GIVES: f32 = 0.3;
/// The piano on the stage: seconds until it plays, how long it does, and how long a beat is.
const TUNES: f32 = 0.9;
const WALTZ: f32 = 11.0;
const BAR: f32 = 0.62;
/// Seconds without progress until everybody points at what is wrong, until the follow spot goes
/// there too, and until it is said in words, one door at a time.
const POINTS: f32 = 16.0;
const LIGHTS: f32 = 24.0;
const TELLS: f32 = 42.0;

/// Something small on its way through the house, or caught.
#[derive(Clone, Copy, Debug)]
pub enum Small {
    /// Falling: from where, how fast it was let go, since when, and where to.
    Falls {
        from: Vec3,
        speed: Vec3,
        t: f32,
        end: End,
    },
    /// In somebody's glove, since when.
    Caught { end: End, t: f32 },
    /// On its way back up to the gallery, into which part of the dish there.
    Tossed { from: Vec3, t: f32, slot: usize },
    /// Under the bath on the ceiling things fall into it.
    Rises { from: Pose3, t: f32, slot: usize },
    /// It floats in the bath.
    Bathes { t: f32, slot: usize },
}

/// What the piano is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piano {
    /// It hangs in the air over the edge.
    Hangs,
    /// Down it goes, from where it was when it got its weight.
    Falls { t: f32, end: End, from: Pose3 },
    /// It is where it should not be.
    Rests { t: f32, end: End },
    /// It is pulled back up on a rope, from there.
    Returns { t: f32, from: Pose3 },
    /// It hangs on that rope with its colour and all its weight, until somebody moves a lever.
    Roped { t: f32 },
    /// On the safe, for good.
    Landed,
}

/// Something that shakes: which chandelier hangs how far out, and how fast it swings.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swing {
    pub angle: Vec2,
    rate: Vec2,
}

/// A thing that happened just now, for whoever draws dust and keys.
#[derive(Clone, Copy, Debug)]
pub struct Bang {
    pub at: Vec3,
    /// Towards what was hit.
    pub into: Vec3,
    pub strength: f32,
    /// It was the piano.
    pub keys: bool,
    /// Counts up with every one.
    pub number: u32,
}

/// The state of the room.
#[derive(Clone, Debug)]
pub struct Hotel {
    /// Seconds.
    pub time: f32,
    /// The year on show.
    pub year: Year,
    /// Seconds there has been colour in the pot, and whether something grows there.
    warm: f32,
    pub planted: bool,
    /// How far the sprout is out in 1936, `0.0..=1.0`.
    pub sprout: f32,
    /// Seconds the palm has been looked at, for its last leaves to settle.
    pub grown: f32,
    /// How far open the doors are, how the levers want them, and the seconds since a lever was pulled
    /// for nothing.
    pub doors: [f32; 3],
    wish: [bool; 3],
    jolts: [f32; 3],
    /// What falls and what was caught, by item.
    pub small: [Option<Small>; SMALL],
    was: [Vec3; SMALL],
    /// The last splash in the bath: where, and how long ago.
    pub splash: (Vec3, f32),
    /// The piano, and where it is.
    pub piano: Piano,
    pub piano_at: Pose3,
    /// How far down it is drawn by the colour near it, and by the key that goes down by itself.
    pub sinks: f32,
    /// How near it has come to the gallery from the middle of the well, `0.0..=1.0`.
    comes: f32,
    /// How far down the rope is, from where, and how much of it hangs loose.
    pub rope: f32,
    pub hoist: Vec3,
    pub slack: f32,
    /// Seconds since a lever was moved, if one was since the last fall.
    pulled: Option<f32>,
    /// Seconds since the safe was hit hard enough, how far open it is, and how far it is down in its
    /// mattresses and how fast.
    pub sprung: Option<f32>,
    pub safe: f32,
    pub sunk: Vec2,
    /// Seconds since something shook the whole house, and how high that threw everybody's hat.
    pub thrown: (f32, f32),
    /// By room: how its lamp swings.
    pub swings: [Swing; 9],
    /// The last thing that hit something.
    pub bang: Option<Bang>,
    bangs: u32,
    paths: [Path; 4],
    ways: [Path; 4],
    /// Whether anything has come through the house yet, and whether the band has had its waltz.
    dropped: bool,
    waltzed: bool,
    /// How far the conductor has stepped off his door, and to where from the middle of it.
    aside: f32,
    stands: Vec3,
    /// Seconds since something came down on whoever sleeps on the first door.
    pub alarm: Option<f32>,
    /// By nut of the palm: whether it was grey when it was last in a hand in 1936; and where one got
    /// its colour back today, and how long ago.
    greys: [bool; PALM_NUTS.len()],
    pub flush: (Vec3, f32),
    pub guests: [Guest; cast::MANY],
    manners: f32,
    /// The bell and the hats, the tea party, the bath.
    pub scenes: Scenes,
    /// Dust and keys.
    pub burst: Burst,
    /// What the man at the follow spot points it at, and how bright it is.
    pub lit: Vec3,
    pub beam: f32,
}

impl Default for Hotel {
    fn default() -> Self {
        Self {
            time: 0.0,
            year: Year::Today,
            warm: 0.0,
            planted: false,
            sprout: 0.0,
            grown: 0.0,
            doors: START.map(|open| f32::from(u8::from(open))),
            wish: START,
            jolts: [9.0; 3],
            small: [None; SMALL],
            was: [Vec3::ZERO; SMALL],
            splash: (Vec3::ZERO, 60.0),
            piano: Piano::Hangs,
            piano_at: Pose3::new(ADRIFT, Quat::IDENTITY),
            lit: ADRIFT,
            beam: 0.0,
            sinks: 0.0,
            comes: 0.0,
            rope: 1.0,
            hoist: TROLLEY,
            slack: 1.0,
            pulled: None,
            sprung: None,
            safe: 0.0,
            sunk: Vec2::ZERO,
            thrown: (60.0, 0.0),
            swings: [Swing::default(); 9],
            bang: None,
            bangs: 0,
            paths: End::ALL.map(Path::new),
            ways: End::ALL.map(Path::small),
            dropped: false,
            waltzed: false,
            aside: 0.0,
            stands: waltz::aside(),
            alarm: None,
            greys: [false; PALM_NUTS.len()],
            flush: (Vec3::ZERO, 60.0),
            guests: cast::guests(),
            manners: 3.0,
            scenes: Scenes::default(),
            burst: Burst::default(),
        }
    }
}

/// Whether the key that plays by itself is down, and how far.
pub fn lone_key(time: f32) -> f32 {
    let t = time.rem_euclid(6.5);
    if t < 1.1 {
        smooth(t / 0.07) * (1.0 - smooth((t - 0.5) / 0.6))
    } else {
        0.0
    }
}

impl Hotel {
    fn path(&self, end: End) -> &Path {
        &self.paths[end as usize]
    }

    /// The way of something small.
    fn small_path(&self, end: End) -> &Path {
        &self.ways[end as usize]
    }

    /// How far lever `index` is over: with its door, but for a jolt where that does not give.
    pub fn lever(&self, index: usize) -> f32 {
        let t = self.jolts[index];
        let jolt = 0.3 * (-t * 6.0).exp() * (t * 26.0).sin().abs();
        let shut = self.doors[index] < 0.5;
        (self.doors[index] + if shut { jolt } else { -jolt }).clamp(0.0, 1.0)
    }

    /// How much higher than in the end the safe stands.
    pub fn proud(&self) -> f32 {
        PROUD - self.sunk.x
    }

    /// Seconds the piano has been playing on the stage, if it does.
    pub fn waltz(&self) -> Option<f32> {
        match self.piano {
            Piano::Rests { t, end: End::Band } => {
                Some(t - TUNES).filter(|t| (0.0..WALTZ).contains(t))
            }
            _ => None,
        }
    }

    /// Whether the rope has the piano, `t` seconds into its last fall.
    pub fn swings_at(&self, t: f32) -> bool {
        let last = self.path(End::Safe);
        let safe = matches!(self.piano, Piano::Falls { end: End::Safe, .. });
        let [caught, torn] = [Hit::Caught, Hit::Torn].map(|hit| last.when(hit).unwrap_or_default());
        safe && t >= caught && t < torn
    }

    /// The levers: whoever pulls one gets the other half of what its door can do, but there is a man
    /// on the third, and by today they have all rusted fast.
    fn levers(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for t in &mut self.jolts {
            *t += dt;
        }
        let Some(index) = facts.used.filter(|toy| *toy < 3) else {
            return;
        };
        let film = facts.year == Year::Film;
        let gives = film && (index != STAGE || self.wish[STAGE] || self.waltz().is_some());
        if gives {
            self.wish[index] = !self.wish[index];
            self.pulled = Some(0.0);
            return;
        }
        self.jolts[index] = 0.0;
        acts.cue("hotel-lever-stuck", LEVERS[index], 0.9);
        if film {
            // Somebody stands on that door, and stamps his foot. It shakes the house enough for a rope
            // to slip.
            self.pulled = Some(0.0);
            acts.cue(
                "hotel-conductor-stamps",
                plan::Cell::Band.at(0.0, 0.3, 1.25),
                0.9,
            );
        } else {
            acts.toast = Some("Rusted fast");
        }
    }

    /// Whether anything is on its way through the house, or lies on a door: the doors wait for it.
    pub fn busy(&self) -> bool {
        matches!(self.piano, Piano::Falls { .. } | Piano::Rests { .. })
            || (self.small.iter()).any(|s| matches!(s, Some(Small::Falls { .. })))
    }

    /// Where a fall that starts now ends.
    pub fn way(&self) -> End {
        End::with(self.doors.map(|open| open > 0.5))
    }

    fn strike(&mut self, at: Vec3, into: Vec3, strength: f32, keys: bool) {
        self.bangs = self.bangs.wrapping_add(1);
        self.bang = Some(Bang {
            at,
            into,
            strength,
            keys,
            number: self.bangs,
        });
        for (index, swing) in self.swings.iter_mut().enumerate() {
            let lamp = plan::Cell::ALL[index].at(0.0, 2.2, 1.6);
            let near = (1.0 - lamp.distance(at) / (4.5 + 3.5 * strength)).max(0.0) * strength;
            // The last crash goes through the whole house.
            let near = if strength > 1.5 { near.max(0.9) } else { near };
            let phase = index as f32 * 2.1 + at.x;
            swing.rate += Vec2::new(phase.cos(), phase.sin()) * (near * 3.4);
        }
    }

    /// The air something big drags along sets lamps swinging.
    fn draught(&mut self, dt: f32, at: Vec3, speed: Vec3) {
        for (index, swing) in self.swings.iter_mut().enumerate() {
            let cell = plan::Cell::ALL[index];
            let lamp = cell.at(0.0, 2.2, 1.6);
            let near = (1.0 - lamp.distance(at) / 2.6).max(0.0);
            let own = cell.turn().inverse() * speed;
            swing.rate += Vec2::new(own.x, -own.z) * (near * dt * 3.2);
        }
    }
}

impl Machine for Hotel {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn restore(&mut self, done: u8, _reels: u8) {
        let is_done = |step: usize| done & (1 << step) != 0;
        self.planted = is_done(STEP_PLANT);
        if self.planted {
            (self.sprout, self.grown) = (1.0, 20.0);
        }
        (self.dropped, self.waltzed) = (is_done(STEP_DROP), is_done(STEP_PATH));
        if is_done(STEP_PIANO) {
            self.wish = [true, false, true];
            self.doors = self.wish.map(|open| f32::from(u8::from(open)));
            self.piano = Piano::Landed;
            (self.sunk.x, self.sprung) = (PROUD, Some(60.0));
            (self.safe, self.comes) = (1.0, 1.0);
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.year = facts.year;
        self.levers(dt, facts, acts);
        self.garden(dt, facts, acts);
        self.drop_small(dt, facts, acts);
        if facts.year == Year::Film || !matches!(self.piano, Piano::Hangs) {
            self.play(dt, facts, acts);
        }
        self.light(dt, facts);
        // The doors wait for whatever is on its way, but the one it stands on does not.
        let busy = self.busy();
        let opens = matches!(self.piano, Piano::Falls { end: End::Safe, .. });
        for (index, door) in self.doors.iter_mut().enumerate() {
            let to = f32::from(u8::from(self.wish[index]));
            let long = match (index, opens) {
                (STAGE, true) => GIVES,
                _ if busy => continue,
                _ => DOOR,
            };
            let was = *door;
            *door += (to - *door).clamp(-dt / long, dt / long);
            if was != to && *door == to {
                acts.cue("hotel-door", LEVERS[index], 0.8);
            }
        }
        // The safe on its springs: under half a ton of piano it goes all the way down, comes up again
        // twice, and stays there.
        let rests = if self.sprung.is_some() { PROUD } else { 0.0 };
        self.sunk.y += ((rests - self.sunk.x) * 120.0 - self.sunk.y * 3.6) * dt;
        let to = self.sunk.x + self.sunk.y * dt;
        self.sunk.x = to.clamp(-0.08, PROUD + GIVE);
        if to != self.sunk.x {
            self.sunk.y = 0.0;
        }
        for swing in &mut self.swings {
            swing.rate += (swing.angle * -13.0 - swing.rate * 0.55) * dt;
            swing.angle = (swing.angle + swing.rate * dt).clamp_length_max(1.0);
        }
        if facts.year == Year::Film {
            self.receive(dt, facts);
        }
        let swims = DUCKS.map(|duck| self.small[duck].is_some());
        self.scenes.step(dt, facts, acts, swims);
        self.wake(dt, facts, acts);
        self.splash.1 += dt;
        self.thrown.0 += dt;
        self.burst.step(dt, self.bang);

        let feet = facts.feet.unwrap_or(Vec3::new(0.0, 0.0, plan::SOUTH));
        let landed = self.piano == Piano::Landed;
        self.sprung = self.sprung.map(|t| t + dt);
        if self.sprung.is_some_and(|t| t > OPENS) {
            self.safe = (self.safe + dt / 1.5).min(1.0);
        }
        if self.planted {
            acts.step(STEP_PLANT);
        }
        if feet.y > GALLERY - 0.25 {
            acts.step(STEP_CLIMB);
        }
        if self.dropped {
            acts.step(STEP_DROP);
        }
        if self.waltzed || landed {
            acts.step(STEP_DROP);
            acts.step(STEP_PATH);
        }
        if landed {
            acts.step(STEP_PIANO);
        }
        let today = facts.year == Year::Today;
        let palm = self.planted && today;
        acts.decks[0] = if palm { Vec3::Y * BURIED } else { Vec3::ZERO };
        acts.barrier(WALL_GAP, palm);
        acts.barrier(WALL_SAFE, self.safe > 0.6);
        acts.barrier(WALL_PILE, self.sprung.is_some_and(|t| t > 1.5));
        acts.flag(FLAG_PALM, palm);
        acts.flag(FLAG_WHOLE, !palm);
        acts.flag(FLAG_SPROUT, self.planted && !today);
        acts.flag(FLAG_SAFE, self.safe > 0.0);
        acts.flag(FLAG_WRECK, landed && today);
        acts.objective = self.says(facts);
        let taken = facts.is_done(STEP_REEL);
        acts.flag(FLAG_REEL, !taken);
        acts.way = Some(taken);
        if self.safe > 0.3 && !taken {
            acts.leaks
                .push(Leak::new(SAFE + Vec3::Z * 0.3, 1.5).with_strength(self.safe));
        }
        let (aside, over) = from_trunk(feet);
        acts.refuses = if matches!(self.piano, Piano::Falls { .. }) {
            Some("Not now. Look at that")
        } else if palm && aside < plan::TREAD + 0.35 && over > -0.6 && feet.y > 0.35 {
            Some("In 1936 there is nothing up here to stand on")
        } else if self.planted
            && !today
            && aside < plan::TREAD + 0.45
            && (-1.9..1.2).contains(&over)
        {
            Some("Something grows where you stand. Step aside")
        } else {
            None
        };
    }
}

impl Bearer for Hotel {
    fn reset(&mut self) {}

    fn step(&mut self, _dt: f32, _called: bool, _laden: bool) {}

    fn seat(&self) -> Pose3 {
        self.piano_at
    }

    fn bearing(&self) -> Bearing {
        Bearing::Away
    }
}
