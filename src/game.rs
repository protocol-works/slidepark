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

mod ending;
mod eye;
mod film;
mod frame;
#[cfg(test)]
mod ground_tests;
mod narrate;
mod peek;
mod step;
#[cfg(test)]
mod story_tests;
mod view;
mod vr;

pub use ending::{CUE, EBB, Ending};
pub use eye::Eye;
pub use view::{shot_camera, slot};

use relic::prelude::*;

use crate::goggles::{self, Goggles};
use crate::hud_state::{HudState, Phase, STOP_COUNT};
use crate::interact::{Play, kit};
use crate::links::join::Placement;
use crate::links::seam::{DoorEnd, End, TubeEnd};
use crate::links::{LINKS, Rider};
use crate::narrator::Narrator;
use crate::player::{self, Player};
use crate::route::{Later, Route};
use crate::title::{Logo, Title};
use crate::world::World;
use crate::zone::yaw_forward;
use crate::zones::{GREENHOUSE, HOUSE, OBSERVATORY, SKY_BALL};

/// Seconds a fade from black takes when the game starts.
const FADE_IN_SECONDS: f32 = 0.7;
/// And when it starts over after the last picture.
const ENCORE_SECONDS: f32 = 3.2;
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
        /// Which of the zone's ways out.
        exit: usize,
        /// Registry index of the link it leads to.
        link: usize,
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
        /// Which of the ways out of the zone it leaves was taken.
        exit: usize,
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
        /// Registry index of the link that led here.
        link: usize,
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
    /// The last picture has closed, and the title is up again.
    Ended,
}

/// Which scene is on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// A zone, by registry index.
    Zone(usize),
    /// A link, by registry index.
    Link(usize),
}

/// External pose and state for the zone's flashlight spot light (used by VR hand/toolbelt torch).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlashlightOverride {
    /// World-space muzzle position.
    pub position: Vec3,
    /// Unit world-space beam direction.
    pub direction: Vec3,
    /// Whether the beam is switched on.
    pub on: bool,
    /// Whether the flashlight spot casts dynamic shadows (`false` on mobile VR to stay in budget).
    pub cast_shadow: bool,
}

/// The whole game state.
pub struct Game {
    /// Everything that is loaded.
    pub world: World,
    mode: Mode,
    /// Where the ways out lead now.
    route: Route,
    /// The then-and-now goggles.
    goggles: Goggles,
    player: Player,
    /// Seconds of game time.
    time: f32,
    /// Exposure multiplier for the fade from black when the game starts.
    fade: f32,
    flashlight_on: bool,
    flashlight_override: Option<FlashlightOverride>,
    frame: u32,
    /// Carrying, puzzles and the HUD state.
    play: Play,
    /// The start moment, until it is over.
    title: Option<Title>,
    /// The title logo, with the zone whose scene it stands in.
    logo: Option<(usize, Logo)>,
    /// Scratch for `dress`: each scene's things in a tube, and whether to hide them.
    screens: Vec<(Stage, NodeId, bool)>,
    /// Scratch for `dress`: those of `screens` that are to be hidden, usually none.
    hiding: Vec<(Stage, NodeId)>,
    /// Scratch for `dress`: the water in each zone's hidden bends, and whether to show it.
    pools: Vec<(usize, NodeId, bool)>,
    /// Whether the last reel has been shown: the ball is in the sky from then on.
    encore: bool,
    /// By zone, the ride that last arrived there.
    came_by: Vec<Option<usize>>,
    /// Times the point of view has jumped ([`Self::cuts`]).
    cuts: u32,
    /// How far the end of the second lap has come, and the node the greenhouse reads it from.
    ending: Ending,
    cue: Option<NodeId>,
    /// The inner voice.
    narrator: Narrator,
    /// By zone, what the switch of the goggles is drawn on.
    tubes: Vec<Option<NodeId>>,
    /// What riders on their way into a room see of it.
    peeks: Vec<peek::Peek>,
}

impl Game {
    /// A game starting on foot at the spawn of `zone`, or `None` when that zone is not loaded.
    pub fn start_in_zone(mut world: World, zone: usize) -> Option<Self> {
        let spawn = world.zone(zone)?.zone.spawn;
        let play = Play::new(&mut world);
        let mut game = Self {
            play,
            title: None,
            logo: None,
            screens: Vec::new(),
            hiding: Vec::new(),
            pools: Vec::new(),
            came_by: vec![None; world.zones.len()],
            cue: Self::cue_in(&world),
            tubes: Self::tubes_in(&mut world),
            peeks: peek::Peek::all(&world),
            world,
            mode: Mode::Walk { zone },
            route: Route::starting(zone),
            goggles: Self::goggles_at(zone),
            player: Player::at(spawn),
            time: 0.0,
            fade: 0.0,
            encore: false,
            flashlight_on: false,
            flashlight_override: None,
            frame: 0,
            cuts: 0,
            ending: Ending::default(),
            narrator: Narrator::default(),
        };
        game.settle();
        Some(game)
    }

    /// Where the greenhouse reads off how far the end has come.
    fn cue_in(world: &World) -> Option<NodeId> {
        let scene = &world.zone(GREENHOUSE)?.zone.scene;
        kit::find(scene, CUE).first().copied()
    }

    /// Puts what the switch of the goggles is drawn on into every zone, where it is not yet.
    fn tubes_in(world: &mut World) -> Vec<Option<NodeId>> {
        (world.zones.iter_mut())
            .map(|loaded| {
                let scene = &mut loaded.as_mut()?.zone.scene;
                let there = kit::find(scene, goggles::SCREEN).first().copied();
                Some(there.unwrap_or_else(|| scene.add(goggles::screen())))
            })
            .collect()
    }

    /// The goggles of a player who starts in `zone`: the rooms under the hill come after they
    /// are found.
    fn goggles_at(zone: usize) -> Goggles {
        if zone >= STOP_COUNT {
            Goggles::worn()
        } else {
            Goggles::Lost
        }
    }

    /// A game starting at the top of `link`, or `None` when that link is not loaded.
    pub fn start_on_link(mut world: World, link: usize) -> Option<Self> {
        let beneath = LINKS.get(link)?.from.max(LINKS.get(link)?.to);
        let rider = Rider::new(&world.link(link)?.link.ride);
        let play = Play::new(&mut world);
        let mut game = Self {
            play,
            title: None,
            logo: None,
            screens: Vec::new(),
            hiding: Vec::new(),
            pools: Vec::new(),
            came_by: vec![None; world.zones.len()],
            cue: Self::cue_in(&world),
            tubes: Self::tubes_in(&mut world),
            peeks: peek::Peek::all(&world),
            world,
            mode: Mode::Ride {
                link,
                exit: 0,
                rider,
            },
            route: Route::starting(beneath),
            goggles: Self::goggles_at(beneath),
            player: Player::at(crate::zone::Pose::new(Vec3::ZERO, 0.0)),
            time: 0.0,
            fade: 0.0,
            encore: false,
            flashlight_on: false,
            flashlight_override: None,
            frame: 0,
            cuts: 0,
            ending: Ending::default(),
            narrator: Narrator::default(),
        };
        game.settle();
        Some(game)
    }

    /// Puts the player into `zone`, on foot where one arrives, if it is loaded and they are on foot.
    fn stand_in(&mut self, zone: usize) {
        if !matches!(self.mode, Mode::Walk { .. }) {
            return;
        }
        let Some(loaded) = self.world.zone(zone) else {
            return;
        };
        self.player = Player::at(loaded.zone.arrival);
        self.mode = Mode::Walk { zone };
        if self.title.take().is_some() {
            // The title belongs to the room the game would have begun in.
            let hud = self.play.hud_mut();
            (hud.phase, hud.title_fade) = (Phase::Playing, 0.0);
        }
        self.cut();
    }

    /// Puts the game on its second lap with `found` of the hall's right mouths behind the player,
    /// for looking at it without playing the first.
    pub fn on_lap_two(mut self, found: u8) -> Self {
        self.route = Route::lap_two(found);
        if self.route.home() {
            // Out of the last slide, where there is nothing left to do but look round.
            self.goggles = Goggles::worn();
            self.stand_in(Later::LapTwo(found).starts_in());
        }
        for stop in 0..STOP_COUNT {
            self.play.finish(stop, &mut self.world);
        }
        self.settle();
        self
    }

    /// Puts the game wherever in the story `later` is, and the player into the room it starts in if
    /// that is loaded.
    pub fn at_later(mut self, later: Later) -> Self {
        let reels = match later {
            Later::LapTwo(found) => return self.on_lap_two(found),
            Later::Summer(reels) => reels,
        };
        self.route = Route::later(later);
        self.goggles = Goggles::worn();
        self.stand_in(later.starts_in());
        // What was done on the visits before: two steps on each.
        let done = (0..usize::from(reels) * 2).fold(0, |mask, step| mask | 1 << step);
        self.settle();
        self.play.finish_steps(HOUSE, done, reels, &mut self.world);
        self.settle();
        self
    }

    /// A game starting two paces in front of the mouth `link` leaves by and already getting
    /// in: for looking at a ride without walking to it first.
    pub fn start_at_exit(world: World, link: usize) -> Option<Self> {
        let zone = LINKS.get(link)?.from;
        let exit = *world.zone(zone)?.zone.exits.first()?;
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
            exit: 0,
            link,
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

    /// Whether the world is seen through the goggles.
    pub fn goggles_on(&self) -> bool {
        self.goggles.on()
    }

    /// Whether the player has found the then-and-now goggles.
    pub fn goggles_found(&self) -> bool {
        self.goggles.found()
    }

    /// Starts the game with the then-and-now goggles worn and settled on `1988` (for captures or
    /// VR inspection).
    pub fn with_goggles_settled(mut self) -> Self {
        self.goggles = Goggles::settled();
        self.settle();
        self
    }

    /// What the HUD shows.
    pub fn hud(&self) -> &HudState {
        self.play.hud()
    }

    /// Carrying and puzzle state, for the HUD's labels in the scene.
    pub fn play(&self) -> &Play {
        &self.play
    }

    /// Mutable access to carrying and puzzle state (for VR hand interaction hooks).
    pub fn play_mut(&mut self) -> &mut Play {
        &mut self.play
    }

    /// Split mutable access to gameplay interaction state and the loaded world.
    pub fn split_mut(&mut self) -> (&mut Play, &mut World) {
        (&mut self.play, &mut self.world)
    }

    /// Tells the HUD state whether the window has captured the pointer.
    pub fn set_pointer_captured(&mut self, captured: bool) {
        self.play.hud_mut().pointer_captured = captured;
    }

    /// A new game: every puzzle open again, every item back home, the player at the spawn of
    /// the first loaded zone.
    pub fn restart(&mut self) {
        self.cut();
        self.came_by.fill(None);
        self.ending = Ending::default();
        self.narrator = Narrator::default();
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
            self.goggles = Self::goggles_at(zone);
            self.route = Route::starting(zone);
            self.fade = 0.0;
            // Back to the start moment, if this game has one.
            if let (Some(spot), true) = (loaded.zone.gameplay.title, self.logo.is_some()) {
                self.title = Some(Title::new(spot));
                self.fade = 1.0;
            }
        }
        self.settle();
    }

    /// The film is over, and the game is back where it began, but for the ball in the sky.
    pub(super) fn encore(&mut self) {
        self.encore = true;
        self.restart();
        // The picture opens again out of the dark it closed to.
        self.fade = 0.0;
        if let Some(scene) = (self.world.zones.get_mut(OBSERVATORY))
            .and_then(Option::as_mut)
            .map(|loaded| &mut loaded.zone.scene)
        {
            let ball: Vec<NodeId> = (scene.graph().iter())
                .filter(|(_, node)| node.name == SKY_BALL)
                .map(|(id, _)| id)
                .collect();
            for node in ball {
                scene.set_visible(node, true);
            }
        }
    }

    /// Whether the last reel has been shown.
    pub fn seen_it_all(&self) -> bool {
        self.encore
    }

    /// The world it is played in.
    pub fn world(&self) -> &World {
        &self.world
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

    /// Where item `index` of the zone is that the player is in.
    pub fn item_at(&self, index: usize) -> Option<Vec3> {
        match self.mode {
            Mode::Walk { zone } => self.play.item_at(zone, index),
            _ => None,
        }
    }

    /// Whether the player's torch is on.
    #[cfg(test)]
    pub fn flashlight_on(&self) -> bool {
        self.flashlight_on
    }

    /// How far the end of the second lap has come.
    pub fn ending(&self) -> Ending {
        self.ending
    }

    /// Where the ways out lead now.
    pub fn route(&self) -> Route {
        self.route
    }

    /// Seconds of game time.
    pub fn time(&self) -> f32 {
        self.time
    }

    /// Progress of the current ride, `0.0..=1.0`, or `None` when not riding.
    pub fn ride_progress(&self) -> Option<f32> {
        match &self.mode {
            Mode::Ride { link, rider, .. } => {
                self.world.link(*link).map(|l| rider.progress(&l.link.rail))
            }
            Mode::Settle { .. } => Some(0.0),
            Mode::Rise { .. } => Some(1.0),
            _ => None,
        }
    }

    /// The link that the first way out of `zone` leads to now.
    pub fn way_on(&self, zone: usize) -> Option<usize> {
        self.route.leads(zone, 0)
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

    /// Link space into the first zone of `link`, at its way out `exit`.
    fn place_out(&self, link: usize, exit: usize) -> Option<Placement> {
        Some(self.tube_out(link)?.mouths.get(exit)?.place)
    }

    /// Link space into the second zone of `link`.
    fn place_in(&self, link: usize) -> Option<Placement> {
        Some(self.tube_in(link)?.mouths.first()?.place)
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

    /// Where getting into `link` by the way out `exit` of `zone` ends: the point of view, the
    /// velocity there and the seconds it takes from `from`.
    fn entry(&self, zone: usize, exit: usize, link: usize, from: &Eye) -> Option<(Eye, Vec3, f32)> {
        if let (Some(place), Some(loaded)) = (self.place_out(link, exit), self.world.link(link)) {
            let rider = Rider::new(&loaded.link.ride);
            let eye = self.rider_eye(link, &rider)?.placed(&place);
            let velocity = place.direction(loaded.link.rail.tangent(0.0)) * rider.speed;
            let seconds = ((eye.at - from.at).length() / 2.2).clamp(0.9, 1.8);
            return Some((eye, velocity, seconds));
        }
        if let Some(door) = self.door_out(link) {
            let (at, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, 1.0);
            let eye = Eye::looking(at, forward, Vec3::Y, player::FOV_Y);
            let seconds = ((at - from.at).length() / 1.1).clamp(0.6, 1.6);
            return Some((eye, forward * DOOR_PACE, seconds));
        }
        let exit = self.world.zone(zone)?.zone.exits.get(exit)?;
        let eye = Eye::looking(
            exit.mouth + exit.direction * 0.4,
            exit.direction,
            Vec3::Y,
            player::FOV_Y,
        );
        Some((eye, exit.direction * 2.0, 1.2))
    }

    /// Where the player stands after arriving by `link`: its zone's place of arrival, or a few
    /// paces in from the door when the ride ends at one.
    fn arrival(&self, link: usize) -> Option<crate::zone::Pose> {
        let pose = self.world.zone(LINKS.get(link)?.to)?.zone.arrival;
        let Some(door) = self.door_in(link) else {
            return Some(pose);
        };
        let (eye, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, -1.0);
        let feet = eye - Vec3::Y * player::EYE_HEIGHT + forward * STEP_OUT;
        Some(crate::zone::Pose::new(
            feet,
            crate::zone::yaw_towards(Vec3::ZERO, forward),
        ))
    }

    /// Where an arrival by `link` ends and the seconds it takes: standing at its zone's place
    /// of arrival.
    fn landing(&self, link: usize, from: &Eye, velocity: Vec3) -> Option<(Eye, f32)> {
        let pose = self.arrival(link)?;
        let eye = Eye::looking(
            pose.position + Vec3::Y * player::EYE_HEIGHT,
            yaw_forward(pose.yaw),
            Vec3::Y,
            player::FOV_Y,
        );
        if self.door_in(link).is_some() {
            return Some((eye, STEP_OUT_SECONDS));
        }
        // Slowing steadily from the speed of the ride to a stand.
        let seconds = 2.0 * (eye.at - from.at).length() / velocity.length().max(0.5);
        Some((eye, seconds.clamp(1.1, 2.6)))
    }
}
