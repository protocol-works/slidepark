//! Reads what the director needs from the game into a plain [`Snapshot`], once per drawn
//! frame. Only public, read-only game state is used, so sound needs no hooks in game logic.

use relic::prelude::Vec3;

use crate::game::{EBB, Ending, Game, Mode};
use crate::goggles::Viewer;
use crate::hud_state::{Chapter, Phase};
use crate::interact::heard::Heard;
use crate::links::{EVENING, LATE_TRAM, MATINEE, TRAM};

use super::cue::Listener;

/// Most items of one zone the director follows for impacts.
pub const MAX_ITEMS: usize = 32;

/// What kind of thing the reticle is on, when it is a puzzle part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    /// A place for an item.
    Socket,
    /// Something to operate.
    Fixture,
}

/// The puzzle part under the reticle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aimed {
    /// Socket or fixture.
    pub kind: PartKind,
    /// The prompt's verb ("Fit handwheel on", "Pull").
    pub verb: &'static str,
    /// Where it is.
    pub focus: Vec3,
    /// Progress of holding it, `0.0..=1.0`.
    pub hold: f32,
}

/// A ride in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    /// Registry index of the link.
    pub link: usize,
    /// A tram (else a slide).
    pub tram: bool,
    /// Under the hill, where there is no outdoors to hear.
    pub under: bool,
    /// Metres per second.
    pub speed: f32,
    /// The ride's top speed.
    pub max_speed: f32,
    /// Metres travelled.
    pub s: f32,
    /// Metres left.
    pub remaining: f32,
    /// Length of the splash pool at the end (slides).
    pub splash: f32,
    /// How near a lit room behind the wall is, `0.0..=1.0`.
    pub office: f32,
    /// The sign in the last of them has changed its mind.
    pub called: bool,
    /// The place whose air is round the tube, under the hill.
    pub heard: &'static str,
}

/// Where the player is and what the game is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Where {
    /// Nothing loaded.
    #[default]
    Nowhere,
    /// The title is up (the camera orbits the logo), or the glide to the player.
    Title {
        /// Registry index of the zone.
        zone: usize,
        /// The glide has begun.
        starting: bool,
    },
    /// On foot in a zone.
    Walk {
        /// Registry index of the zone.
        zone: usize,
    },
    /// Climbing into the exit.
    Enter {
        /// Registry index of the zone.
        zone: usize,
    },
    /// On a ride.
    Ride(Ride),
}

/// One loose item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemPos {
    /// Its name ("handwheel").
    pub name: &'static str,
    /// Where it is drawn.
    pub at: Vec3,
}

/// The game, reduced to what sound needs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// Seconds of game time.
    pub time: f32,
    /// Times the cord was pulled on the ride in progress.
    pub pulls: u32,
    /// The broad state.
    pub place: Where,
    /// Registry name of the current zone ("observatory"), or `""`.
    pub zone_name: &'static str,
    /// The camera.
    pub listener: Listener,
    /// The player's feet.
    pub feet: Vec3,
    /// The player's velocity.
    pub velocity: Vec3,
    /// Whether the player stands on ground.
    pub grounded: bool,
    /// Which way is up for the player: on the last lap a wall can be the floor.
    pub up: Vec3,
    /// Whether what is round the player is water.
    pub swims: bool,
    /// How far the picture has gone over from the room to the car that takes the player out of it, `0.0..=1.0`.
    pub leaves: f32,
    /// What the player carries, an index into [`Self::items`].
    pub carrying: Option<usize>,
    /// Whether that has its colour, on a film set.
    pub coloured: bool,
    /// The goggles.
    pub viewer: Viewer,
    /// Whether the player is back from under the hill.
    pub home: bool,
    /// Which of its four choices the Landing Hall waits for, from `0`, on the second lap.
    pub pick: Option<usize>,
    /// How far the end of the second lap has come.
    pub ending: Ending,
    /// What the zone's loose things have been heard to do so far.
    pub heard: Heard,
    /// The vessel of the zone that tips over by itself: where it is, and whether it is over.
    pub pail: Option<(Vec3, bool)>,
    /// The puzzle part under the reticle.
    pub aimed: Option<Aimed>,
    /// Puzzle steps done in the current zone.
    pub done: u8,
    /// The current zone's puzzle is solved.
    pub solved: bool,
    /// The slide mouth (or tram door) of the current zone.
    pub exit: Vec3,
    /// Where the zone's main machine is: the fixture of its last step.
    pub machine: Vec3,
    /// Where the light the puzzle switches on is (the projector), else the machine.
    pub lamp: Vec3,
    /// The zone's loose items.
    pub items: [Option<ItemPos>; MAX_ITEMS],
}

impl Snapshot {
    /// Whether the sea is over the house the player is in.
    pub fn flooded(&self) -> bool {
        match self.ending {
            Ending::Sea { t } => t < EBB.0 + 4.0,
            Ending::Again { .. } => true,
            _ => false,
        }
    }
}

/// How near one of the offices beside the slide `link` is, `s` metres along it.
fn office(link: &str, s: f32) -> f32 {
    const FAR: f32 = 6.0;
    (crate::links::offices(link).iter())
        .map(|at| 1.0 - ((s - at).abs() / FAR).min(1.0))
        .fold(0.0, f32::max)
}

/// Where the listener is while on `link`, at `speed` and `s` metres along its rail.
fn ride(game: &Game, link: usize, speed: f32, s: f32) -> Where {
    let Some(loaded) = game.world.link(link) else {
        return Where::default();
    };
    let spec = &loaded.link.ride;
    let length = loaded.link.rail.length();
    Where::Ride(Ride {
        link,
        // The game names its rides the same way (`ride_name` in game.rs).
        tram: loaded.name.starts_with("tram"),
        under: link > TRAM && ![MATINEE, EVENING, LATE_TRAM].contains(&link),
        speed,
        max_speed: spec.max_speed.max(0.1),
        s,
        remaining: (length - s).max(0.0),
        splash: spec.splash,
        office: office(loaded.name, s),
        called: crate::links::called(loaded.name, s),
        heard: crate::links::heard(loaded.name, s / length.max(1.0)),
    })
}

/// Reads `game` into a snapshot. Allocates nothing.
pub fn snapshot(game: &Game) -> Snapshot {
    let mut snap = Snapshot {
        time: game.time(),
        ..Snapshot::default()
    };
    if let Some(view) = game.view(1.0) {
        let forward = (view.camera.target - view.camera.eye).normalize_or(Vec3::NEG_Z);
        snap.listener = Listener {
            eye: view.camera.eye,
            forward,
            up: view.camera.up,
        };
    }
    let hud = game.hud();
    let zone = match game.mode() {
        Mode::Walk { zone } => {
            snap.place = if game.in_title() {
                Where::Title {
                    zone,
                    starting: hud.phase == Phase::Starting,
                }
            } else {
                Where::Walk { zone }
            };
            Some(zone)
        }
        Mode::Enter { zone, .. } => {
            snap.place = Where::Enter { zone };
            Some(zone)
        }
        // Getting out of a slide or stepping in off the tram: already in the room.
        Mode::Alight { zone, .. } => {
            snap.place = Where::Walk { zone };
            Some(zone)
        }
        // Walking to the tram seat or back to its door: aboard, standing still.
        Mode::Settle { link, .. } => {
            snap.place = ride(game, link, 0.0, 0.0);
            None
        }
        Mode::Rise { link, rider, .. } => {
            snap.place = ride(game, link, 0.0, rider.s);
            None
        }
        Mode::Ride { link, rider, .. } => {
            snap.place = ride(game, link, rider.speed, rider.s);
            snap.pulls = (game.world.link(link))
                .and_then(|loaded| loaded.link.cord.as_ref())
                .map_or(0, |cord| cord.aboard.borrow().pulls);
            None
        }
    };
    let player = game.player();
    snap.feet = player.feet;
    snap.velocity = player.velocity;
    snap.grounded = player.grounded;
    (snap.up, snap.swims) = (player.up(), player.swims());
    snap.carrying = game.play().held();
    snap.viewer = hud.viewer;
    snap.home = matches!(hud.chapter, Chapter::Home | Chapter::Farewell);
    snap.pick = game.route().clue().map(|clue| clue.pick);
    snap.ending = game.ending();
    let Some(zone) = zone else {
        return snap;
    };
    let Some(loaded) = game.world.zone(zone) else {
        return snap;
    };
    let (done, solved) = game.play().progress(zone, &loaded.zone.gameplay);
    snap.done = done as u8;
    snap.solved = solved;
    snap.zone_name = loaded.name;
    snap.heard = game.play().heard(zone);
    let film = game.play().film(zone);
    snap.leaves = film
        .and_then(|film| film.acts.departs)
        .map_or(0.0, |departs| departs.over);
    let tints = film.map(|film| &film.tints);
    snap.coloured = tints
        .zip(snap.carrying)
        .and_then(|(tints, held)| tints.get(held))
        .is_some_and(|tint| tint.colour);
    let gameplay = &loaded.zone.gameplay;
    snap.exit = loaded.zone.exits.first().map_or(Vec3::ZERO, |e| e.mouth);
    snap.machine = gameplay.fixtures.last().map_or(snap.exit, |f| f.focus);
    snap.lamp = projector(loaded).unwrap_or(snap.machine);
    if let Some(prompt) = hud.prompt {
        let socket = gameplay
            .sockets
            .iter()
            .find(|s| s.verb == prompt.verb && s.name == prompt.object)
            .map(|s| (PartKind::Socket, s.focus));
        let fixture = || {
            gameplay
                .fixtures
                .iter()
                .find(|f| f.verb == prompt.verb && f.name == prompt.object)
                .map(|f| (PartKind::Fixture, f.focus))
        };
        snap.aimed = socket.or_else(fixture).map(|(kind, focus)| Aimed {
            kind,
            verb: prompt.verb,
            focus,
            hold: prompt.hold,
        });
    }
    let graph = loaded.zone.scene.graph();
    snap.pail = gameplay.pail.and_then(|node| {
        let pose = &graph.node(node)?.transform;
        let over = 2.0 * pose.rotation.w.abs().min(1.0).acos();
        Some((pose.position, over > 1.0))
    });
    // What is in the hand is drawn nearer to the eye than it is where there is no room for it. Heard from where it
    // is drawn, it would leap when it is let go.
    let held = (snap.carrying).and_then(|item| Some((item, game.play().item_at(zone, item)?)));
    for (index, (slot, item)) in snap.items.iter_mut().zip(&gameplay.items).enumerate() {
        *slot = item
            .parts
            .first()
            .and_then(|part| graph.node(*part))
            .map(|node| ItemPos {
                name: item.name,
                at: held
                    .filter(|(item, _)| *item == index)
                    .map_or(node.transform.position, |(_, at)| at),
            });
    }
    snap
}

/// The spot light the puzzle fades up when solved (the cinema's projector), if any.
fn projector(loaded: &crate::world::LoadedZone) -> Option<Vec3> {
    use crate::interact::spec::{EffectKind, Trigger};
    loaded
        .zone
        .gameplay
        .effects
        .iter()
        .find_map(|e| match (e.trigger, e.kind) {
            (Trigger::Solved, EffectKind::SpotScale { index, .. }) => Some(index),
            _ => None,
        })
        .and_then(|index| loaded.zone.scene.spot_lights().get(index))
        .map(|light| light.position)
}
