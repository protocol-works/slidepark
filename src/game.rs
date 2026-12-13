//! The game: walking a zone, entering its slide, riding the link and arriving in the next zone.
//!
//! [`Game::step`] advances everything by one fixed tick from one [`Input`]; it reads no clock
//! and nothing random, so a scripted input track replays exactly. The window and the headless
//! captures both drive this same type.

use relic::prelude::*;

use crate::input::Input;
use crate::links::Rider;
use crate::look;
use crate::player::{self, Player};
use crate::render::FrameView;
use crate::world::World;
use crate::zone::yaw_forward;

/// Seconds the camera takes to glide from the player's eye into the slide mouth.
const ENTER_SECONDS: f32 = 1.2;
/// Seconds a fade from black takes.
const FADE_IN_SECONDS: f32 = 0.7;

/// What the player is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    /// Walking around a zone.
    Walk {
        /// Registry index of the zone.
        zone: usize,
    },
    /// Climbing into the zone's slide mouth; the camera is on rails.
    Enter {
        /// Registry index of the zone being left.
        zone: usize,
        /// Seconds since the entry began.
        t: f32,
        /// Eye position when the entry began.
        from_eye: Vec3,
        /// View direction when the entry began.
        from_dir: Vec3,
    },
    /// Riding a link.
    Ride {
        /// Registry index of the link.
        link: usize,
        /// The ride's state.
        rider: Rider,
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

/// The whole game state.
pub struct Game {
    /// Everything that is loaded.
    pub world: World,
    mode: Mode,
    player: Player,
    /// Seconds of game time.
    time: f32,
    /// Exposure multiplier for transitions: `0.0` is black.
    fade: f32,
    flashlight_on: bool,
    frame: u32,
}

impl Game {
    /// A game starting on foot at the spawn of `zone`, or `None` when that zone is not loaded.
    pub fn start_in_zone(world: World, zone: usize) -> Option<Self> {
        let spawn = world.zone(zone)?.zone.spawn;
        Some(Self {
            world,
            mode: Mode::Walk { zone },
            player: Player::at(spawn),
            time: 0.0,
            fade: 0.0,
            flashlight_on: false,
            frame: 0,
        })
    }

    /// A game starting at the top of `link`, or `None` when that link is not loaded.
    pub fn start_on_link(world: World, link: usize) -> Option<Self> {
        let rider = Rider::new(&world.link(link)?.link.ride);
        Some(Self {
            world,
            mode: Mode::Ride { link, rider },
            player: Player::at(crate::zone::Pose::new(Vec3::ZERO, 0.0)),
            time: 0.0,
            fade: 0.0,
            flashlight_on: false,
            frame: 0,
        })
    }

    /// What the player is doing.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// The player (meaningful while walking).
    pub fn player(&self) -> &Player {
        &self.player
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
            _ => None,
        }
    }

    /// Whether the player stands close enough to the slide mouth for E to start the ride.
    pub fn can_interact(&self) -> bool {
        let Mode::Walk { zone } = self.mode else {
            return false;
        };
        self.world.zone(zone).is_some_and(|z| {
            (self.player.eye() - z.zone.exit.mouth).length() <= z.zone.exit.interact_radius
        })
    }

    /// Advances the game by `dt` seconds.
    pub fn step(&mut self, dt: f32, input: &Input) -> Option<Event> {
        if !(dt.is_finite() && dt > 0.0) {
            return None;
        }
        self.time += dt;
        if input.flashlight {
            self.flashlight_on = !self.flashlight_on;
        }
        match self.mode {
            Mode::Walk { zone } => {
                self.fade = (self.fade + dt / FADE_IN_SECONDS).min(1.0);
                let loaded = self.world.zone(zone)?;
                self.player.step(dt, input, &loaded.physics);
                if self.player.feet.y < -40.0 {
                    // Fell out of the world: back to the spawn.
                    self.player = Player::at(loaded.zone.spawn);
                }
                let exit = &loaded.zone.exit;
                if exit.triggered_by(self.player.feet) || (input.interact && self.can_interact()) {
                    self.mode = Mode::Enter {
                        zone,
                        t: 0.0,
                        from_eye: self.player.eye(),
                        from_dir: self.player.look_dir(),
                    };
                }
                None
            }
            Mode::Enter {
                zone,
                t,
                from_eye,
                from_dir,
            } => {
                let t = t + dt;
                // Black by the time the camera is inside the mouth.
                self.fade = (1.0 - (t / ENTER_SECONDS - 0.55) / 0.4).clamp(0.0, 1.0);
                if t < ENTER_SECONDS {
                    self.mode = Mode::Enter {
                        zone,
                        t,
                        from_eye,
                        from_dir,
                    };
                    return None;
                }
                if let Some(link) = self.world.link(zone) {
                    self.mode = Mode::Ride {
                        link: zone,
                        rider: Rider::new(&link.link.ride),
                    };
                    self.fade = 0.0;
                    Some(Event::RideStarted(zone))
                } else {
                    // Only this zone is loaded: start it again from its spawn.
                    let spawn = self.world.zone(zone)?.zone.spawn;
                    self.player = Player::at(spawn);
                    self.mode = Mode::Walk { zone };
                    self.fade = 0.0;
                    Some(Event::ZoneCompleted(zone))
                }
            }
            Mode::Ride { link, mut rider } => {
                let loaded = self.world.link(link)?;
                let (rail, spec) = (&loaded.link.rail, &loaded.link.ride);
                rider.step(dt, input, rail, spec);
                // Fade in over the first metres and out over the last, inside the dark sleeves.
                let remaining = rail.length() - rider.s;
                self.fade = (rider.s / 4.0).min(remaining / 4.0).clamp(0.0, 1.0);
                if !rider.finished(rail) {
                    self.mode = Mode::Ride { link, rider };
                    return None;
                }
                let next = (link + 1) % self.world.zones.len().max(1);
                self.fade = 0.0;
                match self.world.zone(next) {
                    Some(zone) => {
                        let arrival = zone.zone.arrival;
                        self.player = Player::at(arrival);
                        // Carry a little of the ride's speed into the room.
                        self.player.velocity = yaw_forward(arrival.yaw) * 2.0;
                        self.mode = Mode::Walk { zone: next };
                        Some(Event::Arrived(next))
                    }
                    None => {
                        // Only this link is loaded: ride it again.
                        self.mode = Mode::Ride {
                            link,
                            rider: Rider::new(spec),
                        };
                        Some(Event::Arrived(next))
                    }
                }
            }
        }
    }

    /// Updates the active scene for drawing: animation hooks, the carriage, the flashlight.
    /// Call once per rendered frame, before [`Self::view`].
    pub fn prepare_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let time = self.time;
        match self.mode {
            Mode::Walk { zone } | Mode::Enter { zone, .. } => {
                let (eye, dir) = (self.player.eye(), self.player.look_dir());
                let lit = self.flashlight_on && matches!(self.mode, Mode::Walk { .. });
                let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut) else {
                    return;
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
            }
            Mode::Ride { link, rider } => {
                let Some(loaded) = self.world.links.get_mut(link).and_then(Option::as_mut) else {
                    return;
                };
                let link = &mut loaded.link;
                link.scene.time = time;
                if let Some(animate) = &mut link.animate {
                    animate(&mut link.scene, time);
                }
                if let Some(car) = link.carriage {
                    let (position, rotation) = rider.carriage_transform(&link.rail);
                    if let Some(transform) = link.scene.transform_mut(car) {
                        transform.position = position;
                        transform.rotation = rotation;
                    }
                }
            }
        }
    }

    /// The scene, camera and post-processing to draw now.
    pub fn view(&self, aspect: f32) -> Option<FrameView<'_>> {
        match &self.mode {
            Mode::Walk { zone } => {
                let loaded = self.world.zone(*zone)?;
                let eye = self.player.eye();
                Some(FrameView {
                    scene: &loaded.zone.scene,
                    camera: walk_camera(eye, self.player.look_dir(), aspect),
                    post: look::for_frame(loaded.zone.post, self.fade, self.frame),
                })
            }
            Mode::Enter {
                zone,
                t,
                from_eye,
                from_dir,
            } => {
                let loaded = self.world.zone(*zone)?;
                let exit = &loaded.zone.exit;
                let k = (t / ENTER_SECONDS).clamp(0.0, 1.0);
                let ease = k * k * (3.0 - 2.0 * k);
                // Glide to the mouth, then on into the tube.
                let into = exit.mouth + exit.direction * 1.2;
                let eye = from_eye
                    .lerp(exit.mouth, (ease * 1.35).min(1.0))
                    .lerp(into, (ease - 0.6).max(0.0) / 0.4);
                let dir = from_dir
                    .lerp(exit.direction, (ease * 1.6).min(1.0))
                    .normalize_or(exit.direction);
                Some(FrameView {
                    scene: &loaded.zone.scene,
                    camera: walk_camera(eye, dir, aspect),
                    post: look::for_frame(loaded.zone.post, self.fade, self.frame),
                })
            }
            Mode::Ride { link, rider } => {
                let loaded = self.world.link(*link)?;
                Some(FrameView {
                    scene: &loaded.link.scene,
                    camera: rider.camera(&loaded.link.rail, &loaded.link.ride, aspect),
                    post: look::for_frame(loaded.link.post, self.fade, self.frame),
                })
            }
        }
    }
}

/// The first-person camera at `eye` looking along `dir`.
fn walk_camera(eye: Vec3, dir: Vec3, aspect: f32) -> Camera {
    Camera::perspective(eye, eye + dir, Vec3::Y, player::FOV_Y, aspect, 0.05, 400.0)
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
