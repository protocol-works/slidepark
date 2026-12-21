//! What happens in the hotel, as pure state: the coconut in the pot, the three doors, the things
//! that fall through the house, the piano, the safe, and what everybody makes of it.

use relic::prelude::*;

use super::burst::Burst;
use super::cast::{self, Guest};
use super::fall::{End, Hit, JOIN, Path, caught, hermite, smooth};
use super::plan::{
    self, EDGE, GALLERY, HOLLOW, HOOK, LEVERS, PERCH, SAFE, TRAY, down_at, from_trunk,
};
use super::scenes::Scenes;
use crate::interact::bearer::{Bearer, Bearing};
use crate::interact::film::{Acts, Drive, Facts, Leak, Machine, Year};
use crate::interact::runtime::Place;
use crate::interact::spec::Pose3;

/// The items.
pub const BUCKET: usize = 0;
pub const BAR_NUTS: [usize; 2] = [1, 2];
pub const PALM_NUTS: [usize; 3] = [3, 4, 5];
pub const PIANO: usize = 6;
pub const DUCKS: [usize; 3] = [7, 8, 9];
/// Everything that can fall through the house and be caught.
const SMALL: usize = 6;
/// The cradles.
pub const CRADLE_POT: usize = 0;
pub const CRADLE_TRAY: usize = 1;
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
/// is open, the safe is open, the reel is still in it.
pub const FLAG_PALM: u32 = 0;
pub const FLAG_SPROUT: u32 = 1;
pub const FLAG_SAFE: u32 = 3;
pub const FLAG_REEL: u32 = 4;
/// The balustrade has no gap.
pub const FLAG_WHOLE: u32 = 5;
/// Barriers: the gap in the balustrade, the door of the safe.
pub const WALL_GAP: u32 = 0;
pub const WALL_SAFE: u32 = 1;
/// How far below the room the trunk's floor waits until the palm has grown.
pub const BURIED: f32 = 100.0;
/// Which doors stand open at the start: with these, everything leaves by the roof.
pub const START: [bool; 3] = [true, true, false];

/// Seconds a coconut takes to sprout, and how long somebody hangs on to what they caught before it
/// goes back to the bar.
const SPROUT: f32 = 0.9;
const KEEP: f32 = 7.0;
/// How much faster than a piano small things go, and how long they take to join its way.
const NIMBLE: f32 = 1.15;
const JOINING: f32 = 0.95;
/// The beat for which a piano that weighs half a ton again hangs where it is.
const BEAT: f32 = 0.85;
/// Seconds without progress until somebody points, and until they show how it is done.
const PATIENCE: f32 = 50.0;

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
}

/// What the piano is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piano {
    /// It hangs in the air over the edge.
    Hangs,
    /// It has colour, and it has not noticed yet.
    Beat(f32),
    /// Down it goes.
    Falls { t: f32, end: End },
    /// It is where it should not be.
    Rests { t: f32, end: End },
    /// It has lost its colour and floats back, from there.
    Returns { t: f32, from: Pose3 },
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
    /// How far open the doors are.
    pub doors: [f32; 3],
    /// What falls and what was caught, by item.
    pub small: [Option<Small>; SMALL],
    was: [Vec3; SMALL],
    /// Seconds something with a weight has lain in the tray, and how far that is tipped.
    tray: f32,
    pub tipped: f32,
    /// The piano, and where it is.
    pub piano: Piano,
    pub piano_at: Pose3,
    /// How far down it is drawn by the colour near it, and by the key that goes down by itself.
    pub sinks: f32,
    /// How much of its colour is left, for the patch around it while it drains.
    drains: f32,
    /// Whether the safe has been hit, and how far open it is.
    sprung: bool,
    pub safe: f32,
    /// By room: how its lamp swings.
    pub swings: [Swing; 9],
    /// The last thing that hit something.
    pub bang: Option<Bang>,
    bangs: u32,
    paths: [Path; 4],
    /// Whether anything has come through the house yet, and whether to the safe.
    dropped: bool,
    found: bool,
    pub guests: [Guest; cast::MANY],
    manners: f32,
    /// The bell and the hats, the tea party, the bath.
    pub scenes: Scenes,
    /// Dust and keys.
    pub burst: Burst,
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
            small: [None; SMALL],
            was: [Vec3::ZERO; SMALL],
            tray: 0.0,
            tipped: 0.0,
            piano: Piano::Hangs,
            piano_at: Pose3::new(PERCH, Quat::IDENTITY),
            sinks: 0.0,
            drains: 0.0,
            sprung: false,
            safe: 0.0,
            swings: [Swing::default(); 9],
            bang: None,
            bangs: 0,
            paths: End::ALL.map(Path::new),
            dropped: false,
            found: false,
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

    /// Whether anything is on its way through the house: the doors wait for it.
    pub fn busy(&self) -> bool {
        matches!(self.piano, Piano::Beat(_) | Piano::Falls { .. })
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
            let near = (1.0 - lamp.distance(at) / 5.5).max(0.0) * strength;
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

    /// The pot: what lies in it sprouts once it has colour.
    fn garden(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        if !self.planted {
            let nut = facts.cradled.get(CRADLE_POT).copied().flatten();
            let coloured = |index: usize| {
                facts.coloured(index)
                    && (facts.items.get(index))
                        .is_some_and(|item| item.pose.position.distance(HOLLOW) < 1.1)
            };
            let warm = film && (0..SMALL).any(coloured);
            let Some(nut) = nut.filter(|_| warm) else {
                self.warm = (self.warm - dt).max(0.0);
                return;
            };
            self.warm += dt;
            if self.warm > SPROUT {
                self.planted = true;
                acts.drives.push((nut, Drive::Away));
                acts.step(STEP_PLANT);
                acts.cue("hotel-sprout", HOLLOW, 0.9);
                acts.toast = Some("It has taken root. Give it ninety years");
            }
            return;
        }
        if film {
            self.sprout = (self.sprout + dt / 2.2).min(1.0);
        } else {
            if self.grown == 0.0 {
                acts.cue("hotel-palm-creak", Vec3::new(-3.0, 2.5, -1.0), 1.0);
            }
            self.grown += dt;
            // The nuts of ninety summers: whatever is not lying about somewhere hangs here again.
            for index in PALM_NUTS {
                if facts
                    .items
                    .get(index)
                    .is_some_and(|item| matches!(item.place, Place::Away))
                {
                    acts.drives.push((index, Drive::Home));
                }
            }
        }
    }

    /// Lets everything small with a weight fall through the house once it is over the edge.
    fn drop_small(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let laid = facts.cradled.get(CRADLE_TRAY).copied().flatten();
        let weighs = laid.filter(|index| film && facts.coloured(*index));
        self.tray = if weighs.is_some() {
            self.tray + dt
        } else {
            0.0
        };
        let tips = weighs.is_some() && self.tray > 0.45;
        let to = f32::from(u8::from(tips));
        self.tipped += (to - self.tipped) * (1.0 - (-7.0 * dt).exp());
        for index in 0..SMALL {
            let Some(item) = facts.items.get(index) else {
                continue;
            };
            let at = item.pose.position;
            let speed = (at - self.was[index]) / dt.max(1e-4);
            self.was[index] = at;
            let end = self.way();
            match self.small[index] {
                None => {
                    let over = at.z < EDGE - 0.12 && at.y > 3.0 && at.z > plan::FRONT;
                    let loose = matches!(item.place, Place::Loose(_));
                    let tipped = laid == Some(index) && self.tray > 0.62;
                    if film && facts.coloured(index) && (over && loose || tipped) {
                        let speed = if tipped {
                            Vec3::new(0.0, 0.6, -1.6)
                        } else {
                            speed.clamp_length_max(6.0)
                        };
                        self.small[index] = Some(Small::Falls {
                            from: at,
                            speed,
                            t: 0.0,
                            end,
                        });
                        acts.drives.push((index, Drive::To(item.pose)));
                        acts.cue("hotel-nut-falls", at, 0.7);
                    }
                }
                Some(Small::Falls {
                    from,
                    speed,
                    t,
                    end,
                }) => {
                    let now = t + dt;
                    let pose = self.small_at(from, speed, now, end);
                    acts.drives.push((index, Drive::To(pose)));
                    let clock = |t: f32| JOIN + (t - JOINING) * NIMBLE;
                    let struck: Vec<(Hit, Vec3, Vec3)> = self
                        .path(end)
                        .hits(clock(t).max(JOIN), clock(now))
                        .map(|(hit, there)| (hit, there.small(0.12), there.lean))
                        .collect();
                    for (hit, at, into) in struck {
                        self.strike(at, into, 0.22, false);
                        let gain = if hit == Hit::Soft { 0.4 } else { 0.8 };
                        acts.cue("hotel-nut-knock", at, gain);
                    }
                    let over = JOINING + (self.path(end).seconds() - JOIN) / NIMBLE + 0.6;
                    self.small[index] = if now > over {
                        self.dropped = true;
                        self.found |= end == End::Safe;
                        acts.cue("hotel-nut-caught", caught(end), 0.8);
                        acts.toast = Some(match end {
                            End::Bed => "Door 1 is somebody's bed. Caught in it",
                            End::Cloud => "Out through door 2, into the clouds",
                            End::Band => "Door 3 is shut. The band has it",
                            End::Safe => "All the way down, onto the safe",
                        });
                        Some(Small::Caught { end, t: 0.0 })
                    } else {
                        Some(Small::Falls {
                            from,
                            speed,
                            t: now,
                            end,
                        })
                    };
                }
                Some(Small::Caught { end, t }) => {
                    let palm = self.guests[Self::catcher(end)].posture().palm;
                    let up = -down_at(caught(end));
                    let pose = Pose3::new(palm + up * 0.13, item.pose.rotation);
                    self.small[index] = Some(Small::Caught { end, t: t + dt });
                    let home = if film {
                        t > KEEP && BAR_NUTS.contains(&index)
                    } else {
                        !BAR_NUTS.contains(&index)
                    };
                    if home {
                        acts.drives.push((index, Drive::Away));
                        if !PALM_NUTS.contains(&index) || self.planted {
                            acts.drives.push((index, Drive::Home));
                        }
                        self.small[index] = None;
                    } else if film {
                        acts.drives.push((index, Drive::To(pose)));
                    }
                }
            }
        }
    }

    /// Who catches what comes out at `end`.
    pub const fn catcher(end: End) -> usize {
        match end {
            End::Bed => cast::SLEEPLESS,
            End::Cloud => cast::HARPIST,
            End::Band => cast::CONDUCTOR,
            End::Safe => cast::GUARD,
        }
    }

    /// Where something small is `t` seconds after it went over the edge.
    fn small_at(&self, from: Vec3, speed: Vec3, t: f32, end: End) -> Pose3 {
        let path = self.path(end);
        let spin = Quat::from_axis_angle(Vec3::new(0.6, 0.64, 0.48).normalize(), t * 7.0);
        if t < JOINING {
            let there = path.at(JOIN);
            let to = (there.small(0.12), there.speed * (NIMBLE * JOINING));
            let at = hermite((from, speed * JOINING), to, t / JOINING).0;
            return Pose3::new(at, spin);
        }
        let clock = JOIN + (t - JOINING) * NIMBLE;
        let there = path.at(clock.min(path.seconds()));
        let on = there.small(0.12);
        let late = (clock - path.seconds()) / (0.6 * NIMBLE);
        if late <= 0.0 {
            return Pose3::new(on, spin);
        }
        // A last hop, into a white glove.
        let k = smooth(late);
        let up = -down_at(on) * (0.55 * (late.min(1.0) * std::f32::consts::PI).sin());
        Pose3::new(on.lerp(caught(end), k) + up, spin)
    }

    /// The piano.
    fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        let own = facts.tints.get(PIANO).is_some_and(|tint| tint.colour);
        // Colour near it gives it a little of its weight: it sags, and it groans.
        let near = (0..SMALL).fold(0.0_f32, |most, index| {
            let at = facts.items.get(index).map(|item| item.pose.position);
            let near = at.filter(|_| facts.coloured(index)).map_or(0.0, |at| {
                1.0 - ((at.distance(PERCH) - 1.0) / 1.6).clamp(0.0, 1.0)
            });
            most.max(near)
        });
        let was = self.sinks;
        self.sinks += (near - self.sinks) * (1.0 - (-3.0 * dt).exp());
        if film && was < 0.5 && self.sinks >= 0.5 && self.piano == Piano::Hangs {
            acts.cue("hotel-piano-groan", PERCH, 0.7);
        }
        let key = lone_key(self.time);
        if film && self.piano == Piano::Hangs && key > 0.5 && lone_key(self.time - dt) <= 0.5 {
            acts.cue("hotel-piano-note", PERCH, 0.6);
        }
        let bob = (self.time * 0.8).sin() * 0.035;
        let sway = Vec3::new(
            (self.time * 0.31).sin() * 3.0,
            (self.time * 0.23 + 1.0).sin() * 4.0,
            (self.time * 0.41).sin() * 2.0,
        );
        let hover = Pose3::new(
            PERCH + Vec3::Y * (bob - 0.09 * key - 0.22 * self.sinks),
            super::fall::turned(sway * (1.0 - self.sinks * 0.6)),
        );
        self.drains = (self.drains - dt / 1.1).max(0.0);
        if self.drains > 0.0 {
            let leak = Leak::new(self.piano_at.position, 2.4).with_strength(self.drains);
            acts.leaks.push(leak);
        }
        match self.piano {
            Piano::Hangs => {
                self.piano_at = hover;
                if film && own {
                    self.piano = Piano::Beat(0.0);
                    acts.cue("hotel-piano-colour", PERCH, 1.0);
                }
            }
            Piano::Beat(t) => {
                // One corner goes first.
                let k = (t / BEAT).clamp(0.0, 1.0);
                let lurch = 0.16 * smooth(k * 2.4) + 0.05 * (k * 30.0).sin() * k;
                let to = Pose3::new(PERCH - Vec3::Y * lurch, super::fall::turned(Vec3::ZERO));
                self.piano_at = Pose3::new(
                    self.piano_at
                        .position
                        .lerp(to.position, (dt * 9.0).min(1.0)),
                    self.piano_at
                        .rotation
                        .slerp(to.rotation, (dt * 9.0).min(1.0)),
                );
                self.piano = if t >= BEAT {
                    acts.cue("hotel-piano-falls", PERCH, 1.0);
                    let end = self.way();
                    Piano::Falls { t: 0.0, end }
                } else {
                    Piano::Beat(t + dt)
                };
            }
            Piano::Falls { t, end } => self.tumble(dt, t, end, acts),
            Piano::Rests { t, end } => {
                let there = self.path(end).at(f32::MAX);
                let mut pose = Pose3::new(there.at, there.turn);
                if end == End::Band && t > 0.9 && t < 5.2 {
                    // Two bars of a waltz, on its feet: one, two, three.
                    let beat = (t - 0.9) / 0.62;
                    let bounce = (beat.fract() * std::f32::consts::PI).sin();
                    let first = (beat as u32).is_multiple_of(3);
                    pose.position.y += bounce * if first { 0.055 } else { 0.022 };
                    let was = ((t - dt - 0.9) / 0.62).floor();
                    if beat.floor() > was {
                        acts.cue("hotel-waltz", pose.position, 0.8);
                    }
                }
                self.piano_at = pose;
                let most = match end {
                    End::Bed => 3.0,
                    End::Cloud => 3.6,
                    _ => 6.4,
                };
                self.piano = if t > most {
                    // It turns grey, which is to say light.
                    self.drains = 1.0;
                    acts.drives.push((PIANO, Drive::Away));
                    let away = Pose3::new(Vec3::Y * -1000.0, Quat::IDENTITY);
                    acts.drives.push((PIANO, Drive::To(away)));
                    acts.drives.push((PIANO, Drive::Free(Vec3::ZERO)));
                    acts.cue("hotel-piano-sigh", pose.position, 0.8);
                    Piano::Returns { t: 0.0, from: pose }
                } else {
                    Piano::Rests { t: t + dt, end }
                };
            }
            Piano::Returns { t, from } => {
                let long = 5.0;
                let k = smooth(t / long);
                // Out through the open front first, then up over the well.
                let front = from.position.with_z(-2.6);
                let out = from.position.lerp(front, smooth(k * 2.6));
                let at = out.lerp(hover.position, smooth((k - 0.22) / 0.78));
                let turn = from.rotation.slerp(hover.rotation, k);
                self.piano_at = Pose3::new(at, turn);
                self.piano = if t >= long {
                    Piano::Hangs
                } else {
                    Piano::Returns { t: t + dt, from }
                };
            }
            Piano::Landed => {
                let there = self.path(End::Safe).at(f32::MAX);
                self.piano_at = Pose3::new(there.at, there.turn);
                acts.drives.push((PIANO, Drive::To(self.piano_at)));
            }
        }
    }

    fn tumble(&mut self, dt: f32, t: f32, end: End, acts: &mut Acts) {
        let now = t + dt;
        let there = self.path(end).at(now);
        self.piano_at = Pose3::new(there.at, there.turn);
        self.draught(dt, there.at, there.speed);
        let struck: Vec<_> = self.path(end).hits(t, now).collect();
        for (hit, at) in struck {
            let (name, strength) = match hit {
                Hit::Crash => ("hotel-piano-crash", 1.0),
                Hit::Knock => ("hotel-piano-knock", 0.6),
                Hit::Soft => ("hotel-piano-springs", 0.35),
                Hit::No => continue,
            };
            self.strike(at.at + at.lean * 0.5, at.lean, strength, true);
            acts.cue(name, at.at, 1.0);
            if end == End::Safe && at.at.y < 4.0 {
                acts.step(STEP_PIANO);
                self.sprung = true;
            }
        }
        self.piano = if now < self.path(end).seconds() {
            Piano::Falls { t: now, end }
        } else if end == End::Safe {
            Piano::Landed
        } else {
            acts.toast = Some(match end {
                End::Bed => "Door 1 is a bed, and it was taken",
                End::Cloud => "Door 2 leads out. The harp was in tune until now",
                _ => "Door 3 is a stage. It plays a waltz",
            });
            Piano::Rests { t: 0.0, end }
        };
    }

    /// What everybody looks at: what matters next.
    fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        if !matches!(self.piano, Piano::Hangs) {
            return self.piano_at.position;
        }
        let position = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        let falling = self.small.iter().position(Option::is_some);
        if let Some(at) = falling.and_then(position) {
            return at;
        }
        if !self.planted {
            let holds = |index: usize| facts.holds(index);
            let nut = BAR_NUTS.into_iter().any(holds);
            let bucket = facts.holds(BUCKET);
            return match (bucket, nut) {
                // The hook where today's bucket hangs is empty in 1936. They are puzzled by it.
                (false, false) => HOOK,
                (false, true) if self.warm == 0.0 && !facts.coloured(1) && !facts.coloured(2) => {
                    HOOK
                }
                (true, false) => position(BAR_NUTS[0]).unwrap_or(HOLLOW),
                _ => HOLLOW,
            };
        }
        if facts.is_done(STEP_PIANO) {
            return SAFE;
        }
        if !facts.is_done(STEP_CLIMB) {
            return HOLLOW + Vec3::Y;
        }
        if !self.found && self.way() != End::Safe {
            // The first door that sends things the wrong way.
            return match self.way() {
                End::Bed => LEVERS[0],
                End::Cloud => LEVERS[1],
                _ => LEVERS[2],
            };
        }
        if self.found { PERCH } else { TRAY }
    }

    fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = self.matter(facts);
        self.manners -= dt;
        let colour = (0..SMALL)
            .find(|index| facts.holds(*index) && facts.coloured(*index))
            .and_then(|index| facts.items.get(index))
            .map(|item| item.pose.position);
        let small = self.small;
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(matter);
            let catches = small.iter().flatten().any(|s| match s {
                Small::Caught { end, .. } => Self::catcher(*end) == index,
                Small::Falls { end, t, .. } => Self::catcher(*end) == index && *t > 2.0,
            });
            let near = colour.is_some_and(|at| at.distance(guest.head()) < 2.6);
            let ducks = matches!(self.piano, Piano::Falls { .. })
                && guest.head().distance(self.piano_at.position) < 2.8;
            if catches {
                let end = End::ALL
                    .into_iter()
                    .find(|end| Self::catcher(*end) == index)
                    .unwrap_or(End::Safe);
                guest.offer(caught(end));
            } else if self.manners <= 0.0 && (near || ducks) {
                guest.manner.tip();
                self.manners = if ducks { 0.0 } else { 6.0 };
            } else if facts.stuck > PATIENCE && matches!(index, 0 | 1 | 4 | 7) {
                guest.point(matter);
            } else {
                guest.manner.act(crate::zones::guests::Act::Rest);
            }
            guest.manner.step(dt);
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
        (self.dropped, self.found) = (is_done(STEP_DROP), is_done(STEP_PATH));
        if is_done(STEP_PIANO) {
            self.piano = Piano::Landed;
            self.safe = 1.0;
        }
    }

    fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.time += dt;
        self.year = facts.year;
        self.garden(dt, facts, acts);
        self.drop_small(dt, facts, acts);
        if facts.year == Year::Film || !matches!(self.piano, Piano::Hangs) {
            self.play(dt, facts, acts);
        }
        // The doors wait for whatever is on its way.
        if !self.busy() {
            for (index, door) in self.doors.iter_mut().enumerate() {
                let open = facts.toys.get(index).map_or(START[index], |t| t.state == 1);
                let to = f32::from(u8::from(open));
                let was = *door;
                *door += (to - *door).clamp(-dt / 0.7, dt / 0.7);
                if was != to && *door == to {
                    acts.cue("hotel-door", LEVERS[index], 0.8);
                }
            }
        }
        for swing in &mut self.swings {
            swing.rate += (swing.angle * -13.0 - swing.rate * 0.55) * dt;
            swing.angle = (swing.angle + swing.rate * dt).clamp_length_max(1.0);
        }
        if facts.year == Year::Film {
            self.receive(dt, facts);
        }
        self.scenes.step(dt, facts, acts);
        self.burst.step(dt, self.bang);

        let feet = facts.feet.unwrap_or(Vec3::new(0.0, 0.0, plan::SOUTH));
        let landed = self.piano == Piano::Landed;
        if landed || self.sprung {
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
        if self.found || landed {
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
        acts.flag(FLAG_PALM, palm);
        acts.flag(FLAG_WHOLE, !palm);
        acts.flag(FLAG_SPROUT, self.planted && !today);
        acts.flag(FLAG_SAFE, self.safe > 0.0);
        let taken = facts.is_done(STEP_REEL);
        acts.flag(FLAG_REEL, !taken);
        acts.way = Some(taken);
        if self.safe > 0.3 && !taken {
            acts.leaks
                .push(Leak::new(SAFE + Vec3::Z * 0.3, 1.5).with_strength(self.safe));
        }
        let (aside, over) = from_trunk(feet);
        acts.refuses = if self.busy() && matches!(self.piano, Piano::Beat(_) | Piano::Falls { .. })
        {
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
