//! Reads what the director needs from the game into a plain [`Snapshot`], once per drawn
//! frame. Only public, read-only game state is used, so sound needs no hooks in game logic.

use relic::prelude::Vec3;

use crate::game::{Game, Mode};
use crate::hud_state::Phase;

use super::cue::Listener;

/// Most items of one zone the director follows for impacts.
pub const MAX_ITEMS: usize = 8;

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
    /// What the player carries.
    pub carrying: Option<&'static str>,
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
        speed,
        max_speed: spec.max_speed.max(0.1),
        s,
        remaining: (length - s).max(0.0),
        splash: spec.splash,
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
        Mode::Ride { link, rider } => {
            snap.place = ride(game, link, rider.speed, rider.s);
            None
        }
    };
    let player = game.player();
    snap.feet = player.feet;
    snap.velocity = player.velocity;
    snap.grounded = player.grounded;
    snap.carrying = hud.carrying;
    let Some(zone) = zone else {
        return snap;
    };
    if let Some(progress) = hud.puzzles.get(zone) {
        snap.done = progress.done;
        snap.solved = progress.solved;
    }
    let Some(loaded) = game.world.zone(zone) else {
        return snap;
    };
    snap.zone_name = loaded.name;
    let gameplay = &loaded.zone.gameplay;
    snap.exit = loaded.zone.exit.mouth;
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
    for (slot, item) in snap.items.iter_mut().zip(&gameplay.items) {
        *slot = item
            .parts
            .first()
            .and_then(|part| graph.node(*part))
            .map(|node| ItemPos {
                name: item.name,
                at: node.transform.position,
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
