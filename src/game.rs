//! The game: walking a zone, getting into its slide, riding the link and arriving in the next
//! zone, as one unbroken first-person movement.
//!
//! [`Game::step`] advances everything by one fixed tick from one [`Input`]; it reads no clock
//! and nothing random, so a scripted input track replays exactly. The window and the headless
//! captures both drive this same type.
//!
//! The picture never cuts and never fades. Zones and links are separate scenes, exchanged at
//! a moment when both show the same thing: inside a hidden bend of slide tube that is built
//! into both, or with the tram's door filling the view (see [`crate::links::seam`]).

use relic::prelude::*;

use crate::hud_state::{HudState, Phase};
use crate::input::Input;
use crate::interact::Play;
use crate::links::Rider;
use crate::links::door::{Leaf, SLIDE_SECONDS};
use crate::links::join::Placement;
use crate::links::seam::{DoorEnd, End, RUN_ON, SLEEVE, TubeEnd};
use crate::look;
use crate::player::{self, Player};
use crate::render::FrameView;
use crate::title::{self, Logo, Title};
use crate::world::World;
use crate::zone::yaw_forward;

/// Seconds a fade from black takes when the game starts.
const FADE_IN_SECONDS: f32 = 0.7;
/// Seconds a passenger takes from the tram's door to the seat, or back.
const AISLE_SECONDS: f32 = 3.4;
/// Seconds a passenger takes from the tram's door into the room.
const STEP_OUT_SECONDS: f32 = 2.2;
/// Walking pace through a tram door, metres per second. The passenger never stops at a
/// door: the scene is changed as the shut leaf fills the view, and the leaf slides open on
/// the new scene ahead of the passenger, fast enough to clear the eye.
const DOOR_PACE: f32 = 1.0;
/// How far into the room a passenger stepping out of the tram's door comes to a stand, in
/// metres from the door.
const STEP_OUT: f32 = 1.4;
/// Metres into a tube at which the rider can no longer see the room behind.
const ENCLOSED: f32 = 2.0;

/// A point of view: where the eye is and how the head is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Eye position.
    pub at: Vec3,
    /// Orientation of the head: it looks along its `-Z` with `+Y` up.
    pub turn: Quat,
    /// Vertical field of view in radians.
    pub fov: f32,
}

impl Eye {
    /// The eye at `at` looking along `forward` with `up` overhead.
    pub fn looking(at: Vec3, forward: Vec3, up: Vec3, fov: f32) -> Self {
        let forward = forward.normalize_or(Vec3::NEG_Z);
        let right = forward.cross(up).normalize_or(Vec3::X);
        let turn = Quat::from_mat4(&Mat4::from_cols(
            right.extend(0.0),
            right.cross(forward).extend(0.0),
            (-forward).extend(0.0),
            Mat4::IDENTITY.w_axis,
        ));
        Self {
            at,
            turn: turn.normalize(),
            fov,
        }
    }

    /// The point of view of `camera`.
    pub fn of(camera: &Camera) -> Self {
        let fov = match camera.projection {
            Projection::Perspective { fov_y_rad, .. } => fov_y_rad,
            Projection::Orthographic { .. } => player::FOV_Y,
        };
        Self::looking(camera.eye, camera.target - camera.eye, camera.up, fov)
    }

    /// The direction of view.
    pub fn forward(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }

    /// This point of view moved by `place`.
    fn placed(&self, place: &Placement) -> Self {
        Self {
            at: place.point(self.at),
            turn: (place.rotation * self.turn).normalize(),
            fov: self.fov,
        }
    }

    /// The head turned and the lens changed from `self` to `to` by `k`; the position is
    /// `at`.
    fn turned(&self, to: &Self, k: f32, at: Vec3) -> Self {
        Self {
            at,
            turn: self.turn.slerp(to.turn, k),
            fov: self.fov + (to.fov - self.fov) * k,
        }
    }

    fn camera(&self, aspect: f32) -> Camera {
        Camera::perspective(
            self.at,
            self.at + self.forward(),
            self.turn * Vec3::Y,
            self.fov,
            aspect,
            0.05,
            900.0,
        )
    }
}

/// `0..=1` eased at both ends.
fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The point at `k` of a path that leaves `p0` with velocity `v0` and reaches `p1` with
/// velocity `v1` after `seconds`.
fn hermite(p0: Vec3, v0: Vec3, p1: Vec3, v1: Vec3, seconds: f32, k: f32) -> Vec3 {
    let k = k.clamp(0.0, 1.0);
    let (k2, k3) = (k * k, k * k * k);
    p0 * (2.0 * k3 - 3.0 * k2 + 1.0)
        + v0 * (seconds * (k3 - 2.0 * k2 + k))
        + p1 * (3.0 * k2 - 2.0 * k3)
        + v1 * (seconds * (k3 - k2))
}

/// The point at `k` of a smooth path through `p`, from the first point to the last.
fn through(p: [Vec3; 4], k: f32) -> Vec3 {
    let x = k.clamp(0.0, 1.0) * 3.0;
    let i = (x.floor() as usize).min(2);
    let t = x - i as f32;
    let at = |j: isize| p[j.clamp(0, 3) as usize];
    let i = i as isize;
    let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    0.5 * ((2.0 * p1)
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
}

/// A value from `0.0` to `1.0` over `u` in `0..=1` that leaves `0.0` with slope `from` and
/// reaches `1.0` with slope `to`: a walk that starts or ends in motion.
fn paced(u: f32, from: f32, to: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    (3.0 * u2 - 2.0 * u3) + from * (u3 - 2.0 * u2 + u) + to * (u3 - u2)
}

/// `y`, kept above `floor`: unchanged well above it, levelling out smoothly over `soft`
/// metres as it nears it.
fn soft_floor(y: f32, floor: f32, soft: f32) -> f32 {
    let over = y - floor;
    if over >= soft {
        y
    } else {
        // A smooth curve from (−∞, floor) to (soft, floor + soft) with slope 1 at the end.
        floor + soft * (((over - soft) / soft).exp())
    }
}

/// How far a door stands open `t` seconds after it began to open, shutting again after
/// `shut_at`.
fn door_open(t: f32, shut_at: f32) -> f32 {
    (t / SLIDE_SECONDS)
        .min(1.0 - (t - shut_at) / SLIDE_SECONDS)
        .clamp(0.0, 1.0)
}

/// What the player is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Walking around a zone.
    Walk {
        /// Registry index of the zone.
        zone: usize,
    },
    /// Getting into the zone's slide, or stepping up to the tram's door: the camera is on
    /// rails, still in the zone.
    Enter {
        /// Registry index of the zone being left.
        zone: usize,
        /// Seconds since the entry began.
        t: f32,
        /// The player's point of view when the entry began.
        from: Eye,
        /// The player's velocity when the entry began.
        velocity: Vec3,
    },
    /// Walking from the tram's door to the seat, in the link.
    Settle {
        /// Registry index of the link.
        link: usize,
        /// Seconds since the door began to open.
        t: f32,
    },
    /// Riding a link. A slide's rail runs from the mouth in one room to the lip in the next,
    /// so the ride begins and ends in the zones' own scenes.
    Ride {
        /// Registry index of the link.
        link: usize,
        /// The ride's state.
        rider: Rider,
    },
    /// Walking from the tram's seat back to its door, in the link.
    Rise {
        /// Registry index of the link.
        link: usize,
        /// The ride's state, at the end of the rail.
        rider: Rider,
        /// Seconds since the passenger got up.
        t: f32,
    },
    /// Coming out of a slide and standing up, or stepping in through the tram's door: the
    /// camera is on rails, already in the zone.
    Alight {
        /// Registry index of the zone arrived in.
        zone: usize,
        /// Seconds since the ride ended.
        t: f32,
        /// The point of view when the ride ended.
        from: Eye,
        /// The rider's velocity when the ride ended.
        velocity: Vec3,
    },
}

/// Something that happened during a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The player entered the slide of this zone and the ride on this link began.
    RideStarted(usize),
    /// A ride ended and the player now stands in this zone.
    Arrived(usize),
    /// The player entered the slide mouth but the link is not loaded (`--zone`): the walk
    /// through the zone is complete.
    ZoneCompleted(usize),
}

/// Which scene is on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// A zone, by registry index.
    Zone(usize),
    /// A link, by registry index.
    Link(usize),
}

/// The whole game state.
pub struct Game {
    /// Everything that is loaded.
    pub world: World,
    mode: Mode,
    player: Player,
    /// Seconds of game time.
    time: f32,
    /// Exposure multiplier for the fade from black when the game starts.
    fade: f32,
    flashlight_on: bool,
    frame: u32,
    /// Carrying, puzzles and the HUD state.
    play: Play,
    /// The start moment, until it is over.
    title: Option<Title>,
    /// The title logo, with the zone whose scene it stands in.
    logo: Option<(usize, Logo)>,
    /// Scratch for [`Self::dress`]: each scene's things in a tube, and whether to hide them.
    screens: Vec<(Stage, NodeId, bool)>,
    /// Times the point of view has jumped ([`Self::cuts`]).
    cuts: u32,
}

impl Game {
    /// A game starting on foot at the spawn of `zone`, or `None` when that zone is not loaded.
    pub fn start_in_zone(mut world: World, zone: usize) -> Option<Self> {
        let spawn = world.zone(zone)?.zone.spawn;
        let play = Play::new(&mut world);
        Some(Self {
            play,
            title: None,
            logo: None,
            screens: Vec::new(),
            world,
            mode: Mode::Walk { zone },
            player: Player::at(spawn),
            time: 0.0,
            fade: 0.0,
            flashlight_on: false,
            frame: 0,
            cuts: 0,
        })
    }

    /// A game starting at the top of `link`, or `None` when that link is not loaded.
    pub fn start_on_link(mut world: World, link: usize) -> Option<Self> {
        let rider = Rider::new(&world.link(link)?.link.ride);
        let play = Play::new(&mut world);
        Some(Self {
            play,
            title: None,
            logo: None,
            screens: Vec::new(),
            world,
            mode: Mode::Ride { link, rider },
            player: Player::at(crate::zone::Pose::new(Vec3::ZERO, 0.0)),
            time: 0.0,
            fade: 0.0,
            flashlight_on: false,
            frame: 0,
            cuts: 0,
        })
    }

    /// A game starting two paces in front of the slide mouth of `zone` and already getting
    /// in: for looking at a ride without walking to it first.
    pub fn start_at_exit(world: World, zone: usize) -> Option<Self> {
        let exit = world.zone(zone)?.zone.exit;
        let mut game = Self::start_in_zone(world, zone)?;
        let floor = exit.trigger_center.y - exit.trigger_half.y;
        let feet = exit.mouth - exit.direction * 2.0;
        game.player = Player::at(crate::zone::Pose::new(
            Vec3::new(feet.x, floor, feet.z),
            crate::zone::yaw_towards(Vec3::ZERO, exit.direction),
        ));
        game.fade = 1.0;
        game.mode = Mode::Enter {
            zone,
            t: 0.0,
            from: Eye::looking(
                game.player.eye(),
                game.player.look_dir(),
                Vec3::Y,
                player::FOV_Y,
            ),
            velocity: exit.direction * 1.5,
        };
        Some(game)
    }

    /// Opens the game on its title: the camera drifts around the logo over the telescope
    /// until [`Input::start`], then glides to the player. Does nothing when the game does not
    /// start on foot in a zone that has a title spot.
    pub fn with_title(mut self) -> Self {
        if let Mode::Walk { zone } = self.mode
            && let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut)
            && let Some(spot) = loaded.zone.gameplay.title
        {
            self.title = Some(Title::new(spot));
            self.logo = Logo::install(&mut loaded.zone).map(|logo| (zone, logo));
            // The title has its own light on the scene: no fade from black.
            self.fade = 1.0;
            self.play.hud_mut().phase = Phase::Title;
            self.play.hud_mut().title_fade = 1.0;
        }
        self
    }

    /// Times the point of view has jumped from one place to another within a scene: a
    /// respawn, a restart, an arrival without a way in to glide through. The renderer drops
    /// the frames before when this moves on, as it does when the scene on screen changes,
    /// so nothing of the old view is blended into the new one.
    pub fn cuts(&self) -> u32 {
        self.cuts
    }

    /// The point of view jumps: see [`Self::cuts`].
    fn cut(&mut self) {
        self.cuts = self.cuts.wrapping_add(1);
    }

    /// Whether the title is still up (the player has no control yet).
    pub fn in_title(&self) -> bool {
        self.title.is_some()
    }

    /// What the HUD shows.
    pub fn hud(&self) -> &HudState {
        self.play.hud()
    }

    /// Carrying and puzzle state, for the HUD's labels in the scene.
    pub fn play(&self) -> &Play {
        &self.play
    }

    /// Tells the HUD state whether the window has captured the pointer.
    pub fn set_pointer_captured(&mut self, captured: bool) {
        self.play.hud_mut().pointer_captured = captured;
    }

    /// A new game: every puzzle open again, every item back home, the player at the spawn of
    /// the first loaded zone.
    pub fn restart(&mut self) {
        self.cut();
        self.play.reset(&mut self.world);
        if let Some((zone, loaded)) = self
            .world
            .zones
            .iter()
            .enumerate()
            .find_map(|(i, z)| z.as_ref().map(|z| (i, z)))
        {
            self.player = Player::at(loaded.zone.spawn);
            self.mode = Mode::Walk { zone };
            self.fade = 0.0;
            // Back to the start moment, if this game has one.
            if let (Some(spot), true) = (loaded.zone.gameplay.title, self.logo.is_some()) {
                self.title = Some(Title::new(spot));
                self.fade = 1.0;
            }
        }
    }

    /// Ends the game and gives its world back.
    pub fn into_world(self) -> World {
        self.world
    }

    /// What the player is doing.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The player (meaningful while walking).
    pub fn player(&self) -> &Player {
        &self.player
    }

    /// Whether the player's torch is on.
    #[cfg(test)]
    pub fn flashlight_on(&self) -> bool {
        self.flashlight_on
    }

    /// Seconds of game time.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Progress of the current ride, `0.0..=1.0`, or `None` when not riding.
    pub fn ride_progress(&self) -> Option<f32> {
        match &self.mode {
            Mode::Ride { link, rider } => {
                self.world.link(*link).map(|l| rider.progress(&l.link.rail))
            }
            Mode::Settle { .. } => Some(0.0),
            Mode::Rise { .. } => Some(1.0),
            _ => None,
        }
    }

    fn zone_count(&self) -> usize {
        self.world.zones.len().max(1)
    }

    /// The tube by which `link` leaves its first zone, if it is joined that way.
    fn tube_out(&self, link: usize) -> Option<&TubeEnd> {
        match &self.world.link(link)?.ends.out {
            End::Tube(end) => Some(end),
            _ => None,
        }
    }

    /// The tube by which `link` arrives in its second zone.
    fn tube_in(&self, link: usize) -> Option<&TubeEnd> {
        match &self.world.link(link)?.ends.into {
            End::Tube(end) => Some(end),
            _ => None,
        }
    }

    /// The door by which `link` leaves its first zone.
    fn door_out(&self, link: usize) -> Option<DoorEnd> {
        match &self.world.link(link)?.ends.out {
            End::Door(end) => Some(*end),
            _ => None,
        }
    }

    /// The door by which `link` arrives in its second zone.
    fn door_in(&self, link: usize) -> Option<DoorEnd> {
        match &self.world.link(link)?.ends.into {
            End::Door(end) => Some(*end),
            _ => None,
        }
    }

    /// The link that arrives in `zone`.
    fn link_into(&self, zone: usize) -> usize {
        (zone + self.zone_count() - 1) % self.zone_count()
    }

    /// The rider's point of view on the rail of `link`, in hill space.
    fn rider_eye(&self, link: usize, rider: &Rider) -> Option<Eye> {
        let link = &self.world.link(link)?.link;
        Some(Eye::of(&rider.camera(&link.rail, &link.ride, 1.0)))
    }

    /// Where the car of `link` stands with `rider` aboard.
    fn car(&self, link: usize, rider: &Rider) -> Option<(Vec3, Quat)> {
        let link = &self.world.link(link)?.link;
        Some(rider.carriage_transform(&link.rail))
    }

    /// The point of view of someone standing at the door of the car of `link`, in hill space:
    /// outside it and about to board (`side` `1.0`), or inside and about to leave (`-1.0`).
    fn at_car_door(&self, link: usize, rider: &Rider, door: &DoorEnd, side: f32) -> Option<Eye> {
        let (at, turn) = self.car(link, rider)?;
        let (eye, forward) = door.car_leaf.stand(player::EYE_HEIGHT, side);
        Some(Eye::looking(
            at + turn * eye,
            turn * forward,
            turn * Vec3::Y,
            player::FOV_Y,
        ))
    }

    /// Where an entry into the slide of `zone` ends: the point of view, the velocity there
    /// and the seconds it takes from `from`.
    fn entry(&self, zone: usize, from: &Eye) -> Option<(Eye, Vec3, f32)> {
        let loaded = self.world.zone(zone)?;
        let exit = &loaded.zone.exit;
        if let (Some(end), Some(link)) = (self.tube_out(zone), self.world.link(zone)) {
            let rider = Rider::new(&link.link.ride);
            let eye = self.rider_eye(zone, &rider)?.placed(&end.place);
            let velocity = end.place.direction(link.link.rail.tangent(0.0)) * rider.speed;
            let seconds = ((eye.at - from.at).length() / 2.2).clamp(0.9, 1.8);
            return Some((eye, velocity, seconds));
        }
        if let Some(door) = self.door_out(zone) {
            let (at, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, 1.0);
            let eye = Eye::looking(at, forward, Vec3::Y, player::FOV_Y);
            let seconds = ((at - from.at).length() / 1.1).clamp(0.6, 1.6);
            return Some((eye, forward * DOOR_PACE, seconds));
        }
        let eye = Eye::looking(
            exit.mouth + exit.direction * 0.4,
            exit.direction,
            Vec3::Y,
            player::FOV_Y,
        );
        Some((eye, exit.direction * 2.0, 1.2))
    }

    /// Where the player stands after arriving in `zone`: the zone's place of arrival, or a
    /// few paces in from the door when the ride ends at one.
    fn arrival(&self, zone: usize) -> Option<crate::zone::Pose> {
        let pose = self.world.zone(zone)?.zone.arrival;
        let Some(door) = self.door_in(self.link_into(zone)) else {
            return Some(pose);
        };
        let (eye, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, -1.0);
        let feet = eye - Vec3::Y * player::EYE_HEIGHT + forward * STEP_OUT;
        Some(crate::zone::Pose::new(
            feet,
            crate::zone::yaw_towards(Vec3::ZERO, forward),
        ))
    }

    /// Where an arrival in `zone` ends and the seconds it takes: standing at the zone's place
    /// of arrival.
    fn landing(&self, zone: usize, from: &Eye, velocity: Vec3) -> Option<(Eye, f32)> {
        let pose = self.arrival(zone)?;
        let eye = Eye::looking(
            pose.position + Vec3::Y * player::EYE_HEIGHT,
            yaw_forward(pose.yaw),
            Vec3::Y,
            player::FOV_Y,
        );
        if self.door_in(self.link_into(zone)).is_some() {
            return Some((eye, STEP_OUT_SECONDS));
        }
        // Slowing steadily from the speed of the ride to a stand.
        let seconds = 2.0 * (eye.at - from.at).length() / velocity.length().max(0.5);
        Some((eye, seconds.clamp(1.1, 2.6)))
    }

    /// Advances the game by `dt` seconds.
    pub fn step(&mut self, dt: f32, input: &Input) -> Option<Event> {
        if !(dt.is_finite() && dt > 0.0) {
            return None;
        }
        self.time += dt;
        if input.restart {
            self.restart();
        }
        if let (Some(title), Mode::Walk { zone }) = (&mut self.title, self.mode) {
            // The start moment: the player stands at the spawn while the camera is elsewhere.
            title.step(dt, input.start);
            let loaded = self.world.zone(zone)?;
            self.player.step(dt, &Input::default(), &loaded.physics);
            let hud = self.play.hud_mut();
            hud.phase = match title.stage() {
                title::Stage::Showing { .. } => Phase::Title,
                _ => Phase::Starting,
            };
            hud.title_fade = title.prompt_fade();
            if title.done() {
                self.title = None;
                self.fade = 1.0;
            }
            return None;
        }
        self.fade = (self.fade + dt / FADE_IN_SECONDS).min(1.0);
        if input.flashlight {
            self.flashlight_on = !self.flashlight_on;
        }
        if !matches!(self.mode, Mode::Walk { .. }) {
            // Riding, or getting in or out: the HUD shows no prompt.
            let place = match self.mode {
                Mode::Settle { link, .. } | Mode::Ride { link, .. } | Mode::Rise { link, .. } => {
                    self.world.link(link).map_or("", |l| ride_name(l.name))
                }
                _ => "",
            };
            self.play.away(dt, Phase::Riding, place);
        }
        match self.mode {
            Mode::Walk { zone } => {
                let loaded = self.world.zone(zone)?;
                self.player.step(dt, input, &loaded.physics);
                if self.player.feet.y < -40.0 {
                    // Fell out of the world: back to the spawn.
                    self.player = Player::at(loaded.zone.spawn);
                    self.cut();
                }
                // Carrying, puzzles and the exit: the ride starts by walking into the open
                // exit or by using it, once the zone's puzzle is solved. Whatever is carried
                // is put down.
                if self
                    .play
                    .walk(dt, input, zone, &self.player, &mut self.world)
                {
                    self.mode = Mode::Enter {
                        zone,
                        t: 0.0,
                        from: Eye::looking(
                            self.player.eye(),
                            self.player.look_dir(),
                            Vec3::Y,
                            player::FOV_Y,
                        ),
                        velocity: self.player.velocity,
                    };
                }
                None
            }
            Mode::Enter {
                zone,
                t,
                from,
                velocity,
            } => {
                let t = t + dt;
                let (_, _, seconds) = self.entry(zone, &from)?;
                if t < seconds {
                    self.mode = Mode::Enter {
                        zone,
                        t,
                        from,
                        velocity,
                    };
                    return None;
                }
                let Some(link) = self.world.link(zone) else {
                    // Only this zone is loaded: start it again from its spawn.
                    let spawn = self.world.zone(zone)?.zone.spawn;
                    self.player = Player::at(spawn);
                    self.mode = Mode::Walk { zone };
                    self.cut();
                    return Some(Event::ZoneCompleted(zone));
                };
                self.mode = if self.door_out(zone).is_some() {
                    Mode::Settle { link: zone, t: 0.0 }
                } else {
                    Mode::Ride {
                        link: zone,
                        rider: Rider::new(&link.link.ride),
                    }
                };
                Some(Event::RideStarted(zone))
            }
            Mode::Settle { link, t } => {
                let t = t + dt;
                self.mode = if t < AISLE_SECONDS {
                    Mode::Settle { link, t }
                } else {
                    Mode::Ride {
                        link,
                        rider: Rider::new(&self.world.link(link)?.link.ride),
                    }
                };
                None
            }
            Mode::Ride { link, mut rider } => {
                let loaded = self.world.link(link)?;
                let (rail, spec) = (&loaded.link.rail, &loaded.link.ride);
                rider.step(dt, input, rail, spec);
                let next = (link + 1) % self.zone_count();
                // A slide ends at the lip of its last tube; the rail runs on a little.
                let arrived = match &loaded.ends.into {
                    End::Tube(_) => rider.s >= rail.length() - RUN_ON,
                    _ => rider.finished(rail),
                };
                if !arrived {
                    self.mode = Mode::Ride { link, rider };
                    return None;
                }
                if self.world.zone(next).is_none() {
                    // Only this link is loaded: ride it again.
                    self.mode = Mode::Ride {
                        link,
                        rider: Rider::new(spec),
                    };
                    self.cut();
                    return Some(Event::Arrived(next));
                }
                match &loaded.ends.into {
                    End::Door(_) => {
                        self.mode = Mode::Rise {
                            link,
                            rider,
                            t: 0.0,
                        };
                        None
                    }
                    End::Tube(end) => {
                        let from = self.rider_eye(link, &rider)?.placed(&end.place);
                        let velocity = end.place.direction(rail.tangent(rider.s)) * rider.speed;
                        self.mode = Mode::Alight {
                            zone: next,
                            t: 0.0,
                            from,
                            velocity,
                        };
                        None
                    }
                    End::Open => {
                        self.player = Player::at(self.world.zone(next)?.zone.arrival);
                        self.mode = Mode::Walk { zone: next };
                        self.cut();
                        Some(Event::Arrived(next))
                    }
                }
            }
            Mode::Rise { link, rider, t } => {
                let t = t + dt;
                if t < AISLE_SECONDS {
                    self.mode = Mode::Rise { link, rider, t };
                    return None;
                }
                let zone = (link + 1) % self.zone_count();
                let door = self.door_in(link)?;
                let (at, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, -1.0);
                self.mode = Mode::Alight {
                    zone,
                    t: 0.0,
                    from: Eye::looking(at, forward, Vec3::Y, player::FOV_Y),
                    velocity: forward * DOOR_PACE,
                };
                None
            }
            Mode::Alight {
                zone,
                t,
                from,
                velocity,
            } => {
                let t = t + dt;
                let (_, seconds) = self.landing(zone, &from, velocity)?;
                if t < seconds {
                    self.mode = Mode::Alight {
                        zone,
                        t,
                        from,
                        velocity,
                    };
                    return None;
                }
                self.player = Player::at(self.arrival(zone)?);
                self.mode = Mode::Walk { zone };
                Some(Event::Arrived(zone))
            }
        }
    }

    /// Which scene is on screen now.
    pub fn stage(&self) -> Stage {
        match self.mode {
            Mode::Walk { zone } | Mode::Enter { zone, .. } | Mode::Alight { zone, .. } => {
                Stage::Zone(zone)
            }
            Mode::Settle { link, .. } | Mode::Rise { link, .. } => Stage::Link(link),
            Mode::Ride { link, rider } => {
                if self.tube_out(link).is_some_and(|end| rider.s < end.swap) {
                    Stage::Zone(link)
                } else if self.tube_in(link).is_some_and(|end| rider.s >= end.swap) {
                    Stage::Zone((link + 1) % self.zone_count())
                } else {
                    Stage::Link(link)
                }
            }
        }
    }

    /// The scene that will be on screen next, while a change of scene is coming.
    fn upcoming(&self) -> Option<Stage> {
        match self.mode {
            Mode::Walk { .. } | Mode::Alight { .. } => None,
            Mode::Enter { zone, .. } => self.world.link(zone).map(|_| Stage::Link(zone)),
            Mode::Settle { .. } => None,
            Mode::Rise { link, .. } => Some(Stage::Zone((link + 1) % self.zone_count())),
            Mode::Ride { link, .. } => match self.stage() {
                Stage::Zone(zone) if zone == link => Some(Stage::Link(link)),
                Stage::Link(_) => Some(Stage::Zone((link + 1) % self.zone_count())),
                Stage::Zone(_) => None,
            },
        }
    }

    /// The scene on the other side of the change of scene the player is nearest to, while one
    /// is coming or has just happened.
    pub fn other_side(&self) -> Option<Stage> {
        let Mode::Ride { link, rider } = self.mode else {
            return self.upcoming();
        };
        let on_screen = self.stage();
        let other = |zone: usize| {
            if on_screen == Stage::Link(link) {
                Stage::Zone(zone)
            } else {
                Stage::Link(link)
            }
        };
        if self.tube_out(link).is_some_and(|end| rider.s < end.span.1) {
            Some(other(link))
        } else if self.tube_in(link).is_some_and(|end| rider.s > end.span.0) {
            Some(other((link + 1) % self.zone_count()))
        } else {
            None
        }
    }

    /// How far the look of the picture has moved from the zone's (`0.0`) to the link's
    /// (`1.0`) at the end of `link` in `zone`; `0.5` is the moment the scenes are exchanged.
    fn crossing(&self) -> Option<(usize, usize, f32)> {
        let ramp = |a: f32, b: f32, x: f32| ((x - a) / (b - a).max(1e-3)).clamp(0.0, 1.0);
        let count = self.zone_count();
        match self.mode {
            Mode::Walk { .. } => None,
            Mode::Enter { zone, t, from, .. } => {
                let seconds = self.entry(zone, &from)?.2;
                let door = self.door_out(zone).is_some();
                Some((zone, zone, if door { 0.5 * ease(t / seconds) } else { 0.0 }))
            }
            Mode::Settle { link, t } => Some((link, link, 0.5 + 0.5 * ramp(0.0, 1.4, t))),
            Mode::Rise { link, t, .. } => Some((
                (link + 1) % count,
                link,
                1.0 - 0.5 * ramp(AISLE_SECONDS - 1.4, AISLE_SECONDS, t),
            )),
            Mode::Alight { zone, t, .. } => {
                let link = self.link_into(zone);
                let door = self.door_in(link).is_some();
                Some((
                    zone,
                    link,
                    if door {
                        0.5 - 0.5 * ramp(0.0, 1.2, t)
                    } else {
                        0.0
                    },
                ))
            }
            Mode::Ride { link, rider } => {
                let s = rider.s;
                if let Some(end) = self.tube_out(link).filter(|end| s < end.span.1) {
                    let k = if s < end.swap {
                        0.5 * ramp(end.span.0, end.swap, s)
                    } else {
                        0.5 + 0.5 * ramp(end.swap, end.span.1, s)
                    };
                    return Some((link, link, k));
                }
                if let Some(end) = self.tube_in(link).filter(|end| s > end.span.0) {
                    let k = if s < end.swap {
                        1.0 - 0.5 * ramp(end.span.0, end.swap, s)
                    } else {
                        0.5 - 0.5 * ramp(end.swap, end.span.1, s)
                    };
                    return Some(((link + 1) % count, link, k));
                }
                Some((link, link, 1.0))
            }
        }
    }

    /// The point of view now, in the coordinates of the scene on screen.
    fn eye(&self) -> Option<Eye> {
        match self.mode {
            Mode::Walk { .. } => {
                let mut shot = title::Shot {
                    eye: self.player.eye(),
                    dir: self.player.look_dir(),
                    fov: player::FOV_Y,
                };
                if let Some(title) = &self.title {
                    shot = title.camera(shot);
                }
                Some(Eye::looking(shot.eye, shot.dir, Vec3::Y, shot.fov))
            }
            Mode::Enter {
                zone,
                t,
                from,
                velocity,
            } => {
                let (to, arriving, seconds) = self.entry(zone, &from)?;
                let k = t / seconds;
                let at = hermite(from.at, velocity, to.at, arriving, seconds, k);
                Some(from.turned(&to, ease(k), at))
            }
            Mode::Settle { link, t } => {
                let door = self.door_out(link)?;
                let rider = Rider::new(&self.world.link(link)?.link.ride);
                let from = self.at_car_door(link, &rider, &door, 1.0)?;
                let to = self.rider_eye(link, &rider)?;
                let ahead = from.forward();
                // Walking on through the door at the pace the passenger reached it.
                let k = paced(
                    t / AISLE_SECONDS,
                    DOOR_PACE * AISLE_SECONDS / (1.5 * 1.7),
                    0.0,
                );
                let path = [
                    from.at,
                    from.at + ahead * 1.7,
                    (from.at + ahead * 3.2).lerp(to.at, 0.35),
                    to.at,
                ];
                Some(from.turned(&to, ease((k - 0.3) / 0.7), through(path, k)))
            }
            Mode::Ride { link, rider } => {
                let eye = self.rider_eye(link, &rider)?;
                Some(match self.stage() {
                    Stage::Link(_) => eye,
                    Stage::Zone(zone) if zone == link && self.tube_out(link).is_some() => {
                        eye.placed(&self.tube_out(link)?.place)
                    }
                    Stage::Zone(_) => eye.placed(&self.tube_in(link)?.place),
                })
            }
            Mode::Rise { link, rider, t } => {
                let door = self.door_in(link)?;
                let from = self.rider_eye(link, &rider)?;
                let to = self.at_car_door(link, &rider, &door, -1.0)?;
                // Reaching the door at walking pace: the scene changes as the shut leaf fills
                // the view, and the passenger walks on through it.
                let k = paced(
                    t / AISLE_SECONDS,
                    0.0,
                    DOOR_PACE * AISLE_SECONDS / (1.5 * 1.5),
                );
                let back = -to.forward();
                let path = [
                    from.at,
                    (to.at + back * 2.9).lerp(from.at, 0.35),
                    to.at + back * 1.5,
                    to.at,
                ];
                Some(from.turned(&to, ease(k / 0.7), through(path, k)))
            }
            Mode::Alight {
                zone,
                t,
                from,
                velocity,
            } => {
                let (to, seconds) = self.landing(zone, &from, velocity)?;
                if self.door_in(self.link_into(zone)).is_some() {
                    let k = t / seconds;
                    let at = hermite(from.at, velocity, to.at, Vec3::ZERO, seconds, k);
                    return Some(from.turned(&to, ease((k - 0.3) / 0.7), at));
                }
                let k = t / seconds;
                let mut at = hermite(from.at, velocity, to.at, Vec3::ZERO, seconds, k);
                // The speed of the ride carries on down into the splash; the eye stops short
                // of dipping under the water and the edge of the pool it lands in.
                let lowest = from.at.y.min(to.at.y) - 0.15;
                at.y = soft_floor(at.y, lowest, 0.2);
                Some(from.turned(&to, ease(k), at))
            }
        }
    }

    /// Shows and hides what depends on where the player is: the doors, and whatever stands in
    /// a tube the rider is inside.
    fn dress(&mut self) {
        let mode = self.mode;
        let count = self.zone_count();
        // What stands in a tube may stand in two (a zone's way in and way out cross): it is
        // hidden if either end wants it hidden, so wishes are gathered first.
        let mut screens = std::mem::take(&mut self.screens);
        screens.clear();
        let World { zones, links } = &mut self.world;
        let show = |scene: &mut Scene, node: NodeId, visible: bool| {
            if scene.graph().world_visible(node) != visible {
                scene.set_visible(node, visible);
            }
        };
        for (index, loaded) in links.iter_mut().enumerate() {
            let Some(loaded) = loaded else { continue };
            let next = (index + 1) % count;
            let riding = match mode {
                Mode::Ride { link, rider } if link == index => Some(rider.s),
                _ => None,
            };
            let entering = matches!(mode, Mode::Enter { zone, .. } if zone == index);
            let alighting = matches!(mode, Mode::Alight { zone, .. } if zone == next);
            match &loaded.ends.out {
                End::Tube(end) => {
                    if let Some(zone) = zones.get_mut(index).and_then(Option::as_mut) {
                        let scene = &mut zone.zone.scene;
                        let inside = riding.is_some_and(|s| s >= ENCLOSED && s < end.swap + 1.0);
                        for (node, _) in &end.zone_screens {
                            screens.push((Stage::Zone(index), *node, inside));
                        }
                        let wet = entering || riding.is_some_and(|s| s < end.swap + 1.0);
                        for node in &end.zone_water {
                            show(scene, *node, wet);
                        }
                    }
                    // Each comes back once it is behind the rider.
                    for (node, last) in &end.link_screens {
                        let inside = riding.is_some_and(|s| s > end.swap - 1.0 && s < last + 1.2);
                        screens.push((Stage::Link(index), *node, inside));
                    }
                }
                End::Door(door) => {
                    if let Some(zone) = zones.get_mut(index).and_then(Option::as_mut) {
                        door.zone_leaf.set(&mut zone.zone.scene, 0.0);
                    }
                    let open = match mode {
                        Mode::Settle { link, t } if link == index => {
                            door_open(t, AISLE_SECONDS * 0.6)
                        }
                        _ => 0.0,
                    };
                    door.car_leaf.set(&mut loaded.link.scene, open);
                }
                End::Open => {}
            }
            match &loaded.ends.into {
                End::Tube(end) => {
                    if let Some(zone) = zones.get_mut(next).and_then(Option::as_mut) {
                        let scene = &mut zone.zone.scene;
                        for (node, at) in &end.zone_screens {
                            let inside = riding.is_some_and(|s| s > end.swap - 1.0 && s < at + 1.2);
                            screens.push((Stage::Zone(next), *node, inside));
                        }
                        let wet = alighting || riding.is_some_and(|s| s > end.swap - 1.0);
                        for node in &end.zone_water {
                            show(scene, *node, wet);
                        }
                    }
                    // From where the tube closes over the rider, a little before the sleeve.
                    let inside =
                        riding.is_some_and(|s| s > end.span.0 - SLEEVE - 1.5 && s < end.swap + 1.0);
                    for (node, _) in &end.link_screens {
                        screens.push((Stage::Link(index), *node, inside));
                    }
                }
                End::Door(door) => {
                    if let Some(zone) = zones.get_mut(next).and_then(Option::as_mut) {
                        let open = match mode {
                            Mode::Alight { t, .. } if alighting => {
                                door_open(t, STEP_OUT_SECONDS * 0.75)
                            }
                            _ => 0.0,
                        };
                        door.zone_leaf.set(&mut zone.zone.scene, open);
                    }
                }
                End::Open => {}
            }
        }
        for &(stage, node, _) in &screens {
            let hidden = screens
                .iter()
                .any(|&(other, same, hide)| hide && other == stage && same == node);
            let scene = match stage {
                Stage::Zone(zone) => zones
                    .get_mut(zone)
                    .and_then(Option::as_mut)
                    .map(|z| &mut z.zone.scene),
                Stage::Link(link) => links
                    .get_mut(link)
                    .and_then(Option::as_mut)
                    .map(|l| &mut l.link.scene),
            };
            if let Some(scene) = scene {
                show(scene, node, !hidden);
            }
        }
        self.screens = screens;
    }

    /// Updates the scenes for drawing: animation hooks, the carriage, the doors, the
    /// flashlight. Call once per rendered frame, before [`Self::view`].
    pub fn prepare_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let time = self.time;
        self.dress();
        // Both scenes of a change of scene keep the same clock, so that water which is in
        // both does not jump.
        for stage in [Some(self.stage()), self.other_side()]
            .into_iter()
            .flatten()
        {
            match stage {
                Stage::Zone(zone) => {
                    let (eye, dir) = (self.player.eye(), self.player.look_dir());
                    let walking = matches!(self.mode, Mode::Walk { .. }) && self.title.is_none();
                    let lit = self.flashlight_on && walking;
                    let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut)
                    else {
                        continue;
                    };
                    loaded.zone.scene.time = time;
                    if let Some(animate) = &mut loaded.zone.animate {
                        animate(&mut loaded.zone.scene, time);
                    }
                    let right = dir.cross(Vec3::Y).normalize_or(Vec3::X);
                    if let Some(light) = loaded
                        .zone
                        .scene
                        .spot_lights_mut()
                        .get_mut(loaded.flashlight)
                    {
                        light.position = eye + right * 0.18 - Vec3::Y * 0.16 + dir * 0.1;
                        light.direction = dir;
                        light.intensity = if lit { 7.0 } else { 0.0 };
                        light.cast_shadow = lit;
                    }
                    if let Some((_, logo)) = self.logo.as_ref().filter(|(at, _)| *at == zone) {
                        logo.write(&mut loaded.zone.scene, self.title.as_ref(), time);
                    }
                    // After the zone's own animation: items in hand, puzzle effects, the
                    // highlight.
                    self.play.write(zone, &mut self.world, walking);
                }
                Stage::Link(index) => {
                    let rider = match self.mode {
                        Mode::Ride { rider, .. } | Mode::Rise { rider, .. } => Some(rider),
                        _ => None,
                    };
                    let Some(loaded) = self.world.links.get_mut(index).and_then(Option::as_mut)
                    else {
                        continue;
                    };
                    let link = &mut loaded.link;
                    link.scene.time = time;
                    if let Some(animate) = &mut link.animate {
                        animate(&mut link.scene, time);
                    }
                    if let Some(car) = link.carriage {
                        let rider = rider.unwrap_or_else(|| Rider::new(&link.ride));
                        let (position, rotation) = rider.carriage_transform(&link.rail);
                        if let Some(transform) = link.scene.transform_mut(car) {
                            transform.position = position;
                            transform.rotation = rotation;
                        }
                    }
                }
            }
        }
    }

    /// Shows `draw` every loaded scene from a spread of points of view: around the places a
    /// player stands in each zone and along each ride. Drawing them once at load time puts
    /// every texture, mesh and pipeline on the GPU, so that nothing is uploaded or compiled
    /// in the middle of the game, least of all at a change of scene.
    #[allow(
        dead_code,
        reason = "the Rune window does not warm scenes yet: it draws through the bridge's single viewport"
    )]
    pub fn warm(&mut self, aspect: f32, mut draw: impl FnMut(&FrameView<'_>)) {
        use std::f32::consts::{FRAC_PI_2, PI};
        let turns = [0.0_f32, FRAC_PI_2, PI, PI + FRAC_PI_2];
        for (index, loaded) in self.world.zones.iter().enumerate() {
            let Some(loaded) = loaded else { continue };
            let zone = &loaded.zone;
            let mouth = zone.exit.mouth - zone.exit.direction * 2.0;
            let places = [
                zone.spawn.position + Vec3::Y * player::EYE_HEIGHT,
                zone.arrival.position + Vec3::Y * player::EYE_HEIGHT,
                Vec3::new(mouth.x, zone.exit.trigger_center.y + 1.0, mouth.z),
            ];
            for (at, turn) in places.iter().flat_map(|at| turns.map(|turn| (*at, turn))) {
                let eye = Eye::looking(at, yaw_forward(turn), Vec3::Y, 1.5);
                draw(&FrameView {
                    scene: &zone.scene,
                    camera: eye.camera(aspect),
                    post: look::for_frame(zone.post, 1.0, 0),
                    slot: slot(Stage::Zone(index)),
                    next: None,
                    cut: 0,
                });
            }
        }
        for (index, loaded) in self.world.links.iter_mut().enumerate() {
            let Some(loaded) = loaded else { continue };
            let link = &mut loaded.link;
            const STATIONS: usize = 24;
            for station in 0..STATIONS {
                let mut rider = Rider::new(&link.ride);
                rider.s = link.rail.length() * station as f32 / (STATIONS - 1) as f32;
                if let Some(car) = link.carriage {
                    let (position, rotation) = rider.carriage_transform(&link.rail);
                    if let Some(transform) = link.scene.transform_mut(car) {
                        transform.position = position;
                        transform.rotation = rotation;
                    }
                }
                let mut eye = Eye::of(&rider.camera(&link.rail, &link.ride, aspect));
                eye.fov = 1.5;
                // Forwards along the ride, and back the way it came.
                for turn in [Quat::IDENTITY, Quat::from_rotation_y(PI)] {
                    let eye = Eye {
                        turn: turn * eye.turn,
                        ..eye
                    };
                    draw(&FrameView {
                        scene: &link.scene,
                        camera: eye.camera(aspect),
                        post: look::for_frame(link.post, 1.0, 0),
                        slot: slot(Stage::Link(index)),
                        next: None,
                        cut: 0,
                    });
                }
            }
        }
    }

    /// The scene `stage`, if it is loaded.
    fn scene(&self, stage: Stage) -> Option<&Scene> {
        match stage {
            Stage::Zone(zone) => self.world.zone(zone).map(|z| &z.zone.scene),
            Stage::Link(link) => self.world.link(link).map(|l| &l.link.scene),
        }
    }

    /// The scene, camera and post-processing to draw now.
    pub fn view(&self, aspect: f32) -> Option<FrameView<'_>> {
        self.view_of(self.stage(), aspect)
    }

    /// What [`Self::view`] would show if `stage` were on screen instead: the same point of
    /// view carried into that scene. Only meaningful for the scenes at either side of the
    /// change of scene the player is in the middle of; it is how a seam is measured.
    pub fn view_of(&self, stage: Stage, aspect: f32) -> Option<FrameView<'_>> {
        let on_screen = self.stage();
        let mut eye = self.eye()?;
        if stage != on_screen {
            eye = self.carried(eye, on_screen, stage)?;
        }
        let post = match self.crossing() {
            Some((zone, link, k)) => match (self.world.zone(zone), self.world.link(link)) {
                (Some(zone), Some(link)) => look::between(&zone.zone.post, &link.link.post, k),
                (Some(zone), None) => zone.zone.post,
                (None, Some(link)) => link.link.post,
                (None, None) => return None,
            },
            None => match stage {
                Stage::Zone(zone) => self.world.zone(zone)?.zone.post,
                Stage::Link(link) => self.world.link(link)?.link.post,
            },
        };
        let mut post = post;
        if matches!(self.mode, Mode::Walk { .. }) && self.title.is_none() && self.play.highlights()
        {
            post = post.with_outline(OutlineConfig::gold(2.0));
        }
        Some(FrameView {
            scene: self.scene(stage)?,
            camera: eye.camera(aspect),
            post: look::for_frame(post, self.fade, self.frame),
            slot: slot(stage),
            next: self.upcoming().map(slot),
            cut: self.cuts(),
        })
    }

    /// `eye`, which is in the coordinates of scene `from`, in the coordinates of `to`: the
    /// two scenes of the ride in progress.
    fn carried(&self, eye: Eye, from: Stage, to: Stage) -> Option<Eye> {
        let count = self.zone_count();
        // Link space into the zone's, for the door or tube of `link` that the player is at.
        let place = match self.mode {
            Mode::Ride { link, rider } => {
                let zone = match (from, to) {
                    (Stage::Zone(zone), _) | (_, Stage::Zone(zone)) => zone,
                    _ => return None,
                };
                if zone == link && self.tube_out(link).is_some() {
                    self.tube_out(link)?.place
                } else if let Some(end) = self.tube_in(link) {
                    end.place
                } else {
                    let door = self.door_in(link)?;
                    self.door_place(link, &rider, &door.car_leaf, &door.zone_leaf)?
                }
            }
            Mode::Enter { zone, .. } | Mode::Settle { link: zone, .. } => {
                let door = self.door_out(zone)?;
                let rider = Rider::new(&self.world.link(zone)?.link.ride);
                self.door_place(zone, &rider, &door.car_leaf, &door.zone_leaf)?
            }
            Mode::Rise { link, rider, .. } => {
                let door = self.door_in(link)?;
                self.door_place(link, &rider, &door.car_leaf, &door.zone_leaf)?
            }
            Mode::Alight { zone, .. } => {
                let link = (zone + count - 1) % count;
                let door = self.door_in(link)?;
                let loaded = self.world.link(link)?;
                let mut rider = Rider::new(&loaded.link.ride);
                rider.s = loaded.link.rail.length();
                self.door_place(link, &rider, &door.car_leaf, &door.zone_leaf)?
            }
            Mode::Walk { .. } => return None,
        };
        match (from, to) {
            (Stage::Zone(_), Stage::Link(_)) => Some(eye.placed(&place.inverse())),
            (Stage::Link(_), Stage::Zone(_)) => Some(eye.placed(&place)),
            _ => None,
        }
    }

    /// The rigid move from the coordinates of `link`, with its car where `rider` puts it, into
    /// those of the zone, that carries the car's door leaf onto the zone's: both leaves then
    /// stand in the same place before the eye.
    fn door_place(&self, link: usize, rider: &Rider, car: &Leaf, zone: &Leaf) -> Option<Placement> {
        let (at, turn) = self.car(link, rider)?;
        let car_turn = turn * car.rotation;
        let car_sill = at + turn * car.sill;
        let rotation = (zone.rotation * car_turn.inverse()).normalize();
        Some(Placement {
            rotation,
            shift: zone.sill - rotation * car_sill,
        })
    }
}

/// What a ride is called on the HUD, from the link's registry name.
fn ride_name(link: &str) -> &'static str {
    if link.starts_with("tram") {
        "Tram"
    } else {
        "Slide"
    }
}

/// The renderer's slot for `stage`: every scene keeps its own, so nothing is loaded when the
/// scene changes.
pub fn slot(stage: Stage) -> usize {
    match stage {
        Stage::Zone(zone) => zone * 2,
        Stage::Link(link) => link * 2 + 1,
    }
}

/// A still camera for a named shot.
pub fn shot_camera(shot: &crate::zone::Shot, aspect: f32) -> Camera {
    Camera::perspective(
        shot.eye,
        shot.target,
        Vec3::Y,
        shot.fov_y_deg.to_radians(),
        aspect,
        0.05,
        900.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hermite_path_keeps_its_ends_and_its_speeds() {
        let (p0, v0) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, -2.0));
        let (p1, v1) = (Vec3::new(4.0, 1.0, -2.0), Vec3::new(3.0, 0.0, 0.0));
        let at = |k: f32| hermite(p0, v0, p1, v1, 2.0, k);
        assert!((at(0.0) - p0).length() < 1e-5 && (at(1.0) - p1).length() < 1e-5);
        let h = 1e-3;
        assert!(((at(h) - at(0.0)) / (h * 2.0) - v0).length() < 0.02);
        assert!(((at(1.0) - at(1.0 - h)) / (h * 2.0) - v1).length() < 0.02);
    }

    #[test]
    fn a_path_through_points_starts_and_ends_on_them() {
        let p = [
            Vec3::ZERO,
            Vec3::X,
            Vec3::new(2.0, 1.0, 0.0),
            Vec3::new(3.0, 1.0, 1.0),
        ];
        assert!((through(p, 0.0) - p[0]).length() < 1e-5);
        assert!((through(p, 1.0 / 3.0) - p[1]).length() < 1e-4);
        assert!((through(p, 1.0) - p[3]).length() < 1e-5);
    }

    #[test]
    fn an_eye_keeps_its_view_through_a_camera() {
        let eye = Eye::looking(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(0.3, -0.2, -0.9),
            Vec3::Y,
            1.0,
        );
        let back = Eye::of(&eye.camera(1.6));
        assert!((back.forward() - eye.forward()).length() < 1e-4);
        assert!((back.at - eye.at).length() < 1e-6 && (back.fov - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_soft_floor_keeps_above_and_joins_smoothly() {
        assert_eq!(soft_floor(3.0, 1.0, 0.2), 3.0);
        assert!((soft_floor(1.2, 1.0, 0.2) - 1.2).abs() < 1e-6);
        assert!(soft_floor(-5.0, 1.0, 0.2) >= 1.0);
        let h = 1e-3;
        let slope = (soft_floor(1.2, 1.0, 0.2) - soft_floor(1.2 - h, 1.0, 0.2)) / h;
        assert!((slope - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_door_opens_then_shuts() {
        assert_eq!(door_open(0.0, 2.0), 0.0);
        assert_eq!(door_open(1.0, 2.0), 1.0);
        assert!(door_open(2.0 + SLIDE_SECONDS * 0.5, 2.0) < 0.6);
        assert_eq!(door_open(4.0, 2.0), 0.0);
    }
}
