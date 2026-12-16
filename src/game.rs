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

mod eye;
mod frame;
mod step;
mod view;

pub use eye::Eye;
pub use view::{shot_camera, slot};

use relic::prelude::*;

use crate::hud_state::{HudState, Phase};
use crate::interact::Play;
use crate::links::Rider;
use crate::links::seam::{DoorEnd, End, TubeEnd};
use crate::player::{self, Player};
use crate::title::{Logo, Title};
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
    /// Scratch for `dress`: each scene's things in a tube, and whether to hide them.
    screens: Vec<(Stage, NodeId, bool)>,
    /// Times the point of view has jumped ([`Self::cuts`]).
    cuts: u32,
    /// True while progressive web boot is still loading remaining zones/links in the background,
    /// so reaching a zone exit waits politely for its link instead of wrapping back to spawn.
    pub loading_more: bool,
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
            loading_more: false,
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
            loading_more: false,
        })
    }

    /// Initializes the puzzle runtime for a zone just installed into [`Self::world`] during
    /// progressive web boot.
    pub fn register_loaded_zone(&mut self, index: usize) {
        if let Some(Some(loaded)) = self.world.zones.get_mut(index) {
            self.play.install_zone(index, loaded);
        }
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
}
