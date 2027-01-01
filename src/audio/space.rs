//! Sounds that have a place: the engine's mixer gives each its direction for both ears (the far one
//! hears it later, softer and duller), the echo of the room, and the walls in between.
//!
//! [`Mixer`] runs on the audio thread, as an effect on the track of everything but the narrator.
//! [`Space`] is its end in the game and sends it orders through a bounded queue: the audio thread
//! never waits, locks or allocates, and a frame whose orders do not fit loses them. How loud a thing
//! is at a distance stays the game's own rule ([`placed`]).
//!
//! Only [`super::out::Output`] makes one, so nothing here runs without a window. The same orders give
//! the same samples.

use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

use kira::Frame;
use kira::effect::{Effect, EffectBuilder};
use kira::info::Info;
use relic::audio::{
    AttenuationModel, AudioClip, AudioListener, AudioSource, AudioSourceId, AudioWorld,
    PlaybackState,
};
use relic::physics::PhysicsWorld;
use relic::prelude::{Ray, Vec3};

use super::cue::{LOOPS, Listener, LoopLevel, Mix};
use super::mix::placed;
use super::zones::Room;

/// Most sounds that start and end by themselves heard at once; the one nearest its end makes room.
const SHOTS: usize = 24;
/// One voice for each of [`LOOPS`], then the [`SHOTS`].
const VOICES: usize = LOOPS.len() + SHOTS;
/// Orders that fit the queue: several frames' worth.
const QUEUE: usize = 512;

/// The engine plays what is straight ahead at 0.776 of its level in each ear; this makes it 1.
const AHEAD: f32 = 1.289;
/// Seconds over which a voice, the head and the echo follow a change.
const FOLLOW: f32 = 0.03;
/// Seconds over which the echo of one room goes over into that of the next.
const ROOMS: f32 = 0.4;
/// Seconds over which a wall comes between.
const WALLS: f32 = 0.12;
/// How much of a wall is heard. Less than all: what the player looks for must stay audible.
const WALL: f32 = 0.6;
/// A sound comes out of the thing that makes it, which is no wall: the last metres are not tested.
const SKIN: f32 = 0.8;
/// How far to either side of it a sound also gets round a corner.
const CORNER: f32 = 0.45;
/// Voices whose walls are looked for in one frame.
const LOOKS: usize = 2;
/// Whoever moves further than this in a frame has come into another scene.
const JUMP: f32 = 3.0;

/// What one voice should be like.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Level {
    /// Linear gain at the ear.
    gain: f32,
    /// Playback rate.
    rate: f32,
    /// Where it is; `None` for the player's own.
    at: Option<Vec3>,
    /// How much of a wall is in between, `0.0..=1.0`.
    wall: f32,
    /// How much more of it the room gives back than of something near.
    echo: f32,
}

impl Level {
    const SILENT: Self = Self {
        gain: 0.0,
        rate: 1.0,
        at: None,
        wall: 0.0,
        echo: 1.0,
    };

    /// A sound of `gain` at `at` as `ear` hears it.
    fn heard(ear: &Listener, at: Option<Vec3>, size: f32, gain: f32, rate: f32, wall: f32) -> Self {
        let near = at.map_or(1.0, |at| placed(ear, at, size).1);
        Self {
            gain: gain * near,
            rate: rate.clamp(0.25, 4.0),
            at,
            wall: wall / size.max(1.0),
            // The room carries further than the thing itself does.
            echo: near.max(0.16).sqrt().recip(),
        }
    }
}

/// What the game tells the mixer.
enum Order {
    /// Where the player's head is.
    Head(Listener),
    /// Which room it is in.
    Room(Room),
    /// Voice `0` plays `1` from its beginning.
    Start(usize, AudioClip, Level),
    /// Voice `0` is like this now.
    Set(usize, Level),
}

/// A sound that ends by itself.
#[derive(Clone, Copy, Debug)]
struct Shot {
    at: Option<Vec3>,
    size: f32,
    gain: f32,
    rate: f32,
    /// Seconds left of it.
    left: f32,
}

/// The game's end.
pub struct Space {
    orders: SyncSender<Order>,
    shots: [Shot; SHOTS],
    /// Which loops were heard in the last frame.
    heard: [bool; LOOPS.len()],
    walls: [f32; VOICES],
    /// The voice whose walls are looked for next.
    turn: usize,
    eye: Vec3,
}

impl Space {
    /// A mixer for `loops` (in the order of [`LOOPS`]; `None` for one that is played elsewhere), and
    /// the game's end of it.
    pub fn new(loops: &[Option<AudioClip>]) -> (Self, Mixer) {
        let (orders, inbox) = sync_channel(QUEUE);
        let space = Self {
            orders,
            shots: [Shot {
                at: None,
                size: 1.0,
                gain: 0.0,
                rate: 1.0,
                left: 0.0,
            }; SHOTS],
            heard: [false; LOOPS.len()],
            walls: [0.0; VOICES],
            turn: 0,
            eye: Vec3::ZERO,
        };
        (space, Mixer::new(loops, inbox))
    }

    /// Sends the head and the room of `mix`, and follows what is still being heard, `dt` seconds
    /// after the last time. The walls are those of `walls`.
    pub fn follow(&mut self, mix: &Mix, walls: Option<&PhysicsWorld>, dt: f32) {
        let ear = &mix.listener;
        let moved = ear.eye - self.eye;
        self.eye = ear.eye;
        self.send(Order::Head(*ear));
        self.send(Order::Room(mix.room));
        for shot in &mut self.shots {
            shot.left -= dt;
            // What was heard in the room before stays on the side it was on.
            if moved.length() > JUMP {
                shot.at = shot.at.map(|at| at + moved);
            }
        }
        self.look(mix, walls);
        for (i, shot) in self.shots.iter().enumerate() {
            if shot.left > 0.0 && shot.at.is_some() {
                let voice = LOOPS.len() + i;
                let wall = self.walls[voice];
                let level = Level::heard(ear, shot.at, shot.size, shot.gain, shot.rate, wall);
                self.send(Order::Set(voice, level));
            }
        }
    }

    /// Plays `clip` once.
    pub fn play(
        &mut self,
        mix: &Mix,
        walls: Option<&PhysicsWorld>,
        clip: &AudioClip,
        shot: LoopLevel,
    ) {
        let free = (self.shots.iter().enumerate())
            .min_by(|a, b| a.1.left.total_cmp(&b.1.left))
            .map_or(0, |(i, _)| i);
        let voice = LOOPS.len() + free;
        let wall = wall(walls, mix.listener.eye, shot.at);
        let LoopLevel {
            gain,
            rate,
            at,
            size,
        } = shot;
        let level = Level::heard(&mix.listener, at, size, gain, rate, wall);
        if level.gain <= 0.001 {
            return;
        }
        self.walls[voice] = wall;
        self.shots[free] = Shot {
            at,
            size,
            gain,
            rate,
            left: clip.duration_secs() / level.rate,
        };
        self.send(Order::Start(voice, clip.clone(), level));
    }

    /// Sets loop `index` of [`LOOPS`] to `level`. `begins` says that `clip` starts over whenever it
    /// is heard again, as a tune does.
    pub fn set(
        &mut self,
        mix: &Mix,
        index: usize,
        level: &LoopLevel,
        clip: &AudioClip,
        begins: bool,
    ) {
        let ear = &mix.listener;
        let wall = self.walls[index];
        let now = Level::heard(ear, level.at, level.size, level.gain, level.rate, wall);
        let heard = now.gain > 0.001;
        let before = std::mem::replace(&mut self.heard[index], heard);
        if heard && !before && begins {
            self.send(Order::Start(index, clip.clone(), now));
        } else if heard {
            self.send(Order::Set(index, now));
        } else if before {
            self.send(Order::Set(index, Level::SILENT));
        }
    }

    /// Looks for the walls before the next few voices that have a place.
    fn look(&mut self, mix: &Mix, walls: Option<&PhysicsWorld>) {
        let mut looks = 0;
        for _ in 0..VOICES {
            let voice = self.turn;
            self.turn = (self.turn + 1) % VOICES;
            let at = match voice.checked_sub(LOOPS.len()) {
                None => mix.loops[voice]
                    .at
                    .filter(|_| mix.loops[voice].gain > 0.001),
                Some(i) => self.shots[i].at.filter(|_| self.shots[i].left > 0.0),
            };
            if at.is_some() {
                self.walls[voice] = wall(walls, mix.listener.eye, at);
                looks += 1;
                if looks == LOOKS {
                    break;
                }
            }
        }
    }

    fn send(&self, order: Order) {
        // A full queue means that nothing is being played: then nothing is missed.
        let _ = self.orders.try_send(order);
    }
}

/// How much is between `ear` and something at `at`: what stops the player stops a sound. That world
/// was made with the room, so that a look costs a few microseconds from the first one on.
fn wall(walls: Option<&PhysicsWorld>, ear: Vec3, at: Option<Vec3>) -> f32 {
    let (Some(walls), Some(at)) = (walls, at) else {
        return 0.0;
    };
    let far = ear.distance(at);
    if far <= 2.0 * SKIN {
        return 0.0;
    }
    let side = (at - ear).cross(Vec3::Y).normalize_or(Vec3::X) * CORNER;
    let shut = |to: Vec3| {
        let way = to - ear;
        let far = way.length();
        let ray = Ray::new(ear, way / far);
        walls.raycast(&ray, far - SKIN, None).is_some()
    };
    let hits = [at, at + side, at - side]
        .into_iter()
        .filter(|to| shut(*to));
    hits.count() as f32 / 3.0
}

/// The end on the audio thread.
pub struct Mixer {
    orders: Receiver<Order>,
    world: AudioWorld,
    ids: [AudioSourceId; VOICES],
    goals: [Level; VOICES],
    head: Listener,
    room: Room,
    /// How much of the room is heard now.
    wet: f32,
    rate: u32,
    /// Left and right of one block.
    block: Vec<f32>,
}

impl Mixer {
    fn new(loops: &[Option<AudioClip>], orders: Receiver<Order>) -> Self {
        let mut world = AudioWorld::new();
        world.set_occlusion_smoothing_tau(WALLS);
        let silence = AudioClip::new(Vec::new(), 1);
        let ids = std::array::from_fn(|voice| {
            let clip = loops.get(voice).cloned().flatten();
            let clip = clip.unwrap_or_else(|| silence.clone());
            let paused = source(clip, voice, &Level::SILENT).with_state(PlaybackState::Paused);
            world.add_source(paused)
        });
        Self {
            orders,
            world,
            ids,
            goals: [Level::SILENT; VOICES],
            head: Listener::default(),
            room: Room::OPEN,
            wet: 0.0,
            rate: 48_000,
            block: vec![0.0; 256],
        }
    }

    fn obey(&mut self, order: Order) {
        match order {
            Order::Head(head) => {
                if head.eye.distance(self.head.eye) > JUMP {
                    self.world.set_listener(listener(&head));
                }
                self.head = head;
            }
            Order::Room(room) => self.room = room,
            Order::Start(voice, clip, level) => {
                // The place that this empties is the one that is filled: the list never grows, and
                // the bank still holds the samples that are let go of.
                self.world.remove_source(self.ids[voice]);
                let mut source = source(clip, voice, &level);
                source.position = level.at.unwrap_or(self.world.listener().position);
                self.ids[voice] = self.world.add_source(source);
                let _ = (self.world).set_source_occlusion(self.ids[voice], level.wall, f32::MAX);
                self.goals[voice] = level;
            }
            Order::Set(voice, level) => self.goals[voice] = level,
        }
    }

    /// Moves everything towards where it should be, `seconds` after the last time.
    fn ease(&mut self, seconds: f32) {
        let part = |over: f32| 1.0 - (-seconds / over).exp();
        let k = part(FOLLOW);
        let goal = listener(&self.head);
        let ear = self.world.listener_mut();
        ear.position += (goal.position - ear.position) * k;
        ear.forward = (ear.forward.lerp(goal.forward, k)).normalize_or(goal.forward);
        ear.up = ear.up.lerp(goal.up, k).normalize_or(goal.up);
        let ear = ear.position;
        self.wet += (self.room.wet - self.wet) * part(ROOMS);
        (self.world).set_ambient_reverb(Some((self.room.preset, self.wet)));
        for (voice, (id, goal)) in self.ids.iter().zip(&self.goals).enumerate() {
            let Some(source) = self.world.source_mut(*id) else {
                continue;
            };
            if source.state == PlaybackState::Stopped {
                continue;
            }
            source.gain += (goal.gain * AHEAD - source.gain) * k;
            source.pitch += (goal.rate - source.pitch) * k;
            source.reverb_send = goal.echo;
            source.position = goal.at.unwrap_or(ear);
            if voice < LOOPS.len() {
                // A loop nobody hears stands still.
                source.state = if goal.gain <= 0.0 && source.gain < 1e-4 {
                    PlaybackState::Paused
                } else {
                    PlaybackState::Playing
                };
            }
            let _ = self.world.set_source_occlusion(*id, goal.wall, seconds);
        }
    }

    /// Adds the next samples to `out`.
    pub fn mix(&mut self, out: &mut [Frame]) {
        let mut block = std::mem::take(&mut self.block);
        for frames in out.chunks_mut((block.len() / 2).max(1)) {
            self.ease(frames.len() as f32 / self.rate.max(1) as f32);
            let samples = &mut block[..frames.len() * 2];
            self.world.mix_stereo(self.rate, samples);
            for (frame, ears) in frames.iter_mut().zip(samples.as_chunks::<2>().0) {
                frame.left += ears[0];
                frame.right += ears[1];
            }
        }
        self.block = block;
    }

    /// Takes the orders that have come in.
    pub fn listen(&mut self) {
        while let Ok(order) = self.orders.try_recv() {
            self.obey(order);
        }
    }
}

fn source(clip: AudioClip, voice: usize, level: &Level) -> AudioSource {
    AudioSource::new(clip)
        .with_looping(voice < LOOPS.len())
        .with_gain(level.gain * AHEAD)
        .with_pitch(level.rate)
        .with_attenuation(AttenuationModel::None)
        .with_doppler_factor(0.0)
        .with_occlusion_sensitivity(WALL)
        .with_reverb_send(level.echo)
}

fn listener(head: &Listener) -> AudioListener {
    AudioListener::new()
        .with_position(head.eye)
        .with_orientation(head.forward, head.up)
}

impl EffectBuilder for Mixer {
    type Handle = ();

    fn build(self) -> (Box<dyn Effect>, ()) {
        (Box::new(self), ())
    }
}

impl Effect for Mixer {
    fn init(&mut self, sample_rate: u32, internal_buffer_size: usize) {
        self.rate = sample_rate;
        self.block = vec![0.0; internal_buffer_size.max(1) * 2];
    }

    fn on_change_sample_rate(&mut self, sample_rate: u32) {
        self.rate = sample_rate;
    }

    fn on_start_processing(&mut self) {
        self.listen();
    }

    fn process(&mut self, input: &mut [Frame], _dt: f64, _info: &Info) {
        self.mix(input);
    }
}
