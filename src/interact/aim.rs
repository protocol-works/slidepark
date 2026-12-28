//! What the reticle is on, and what the prompt says about it.

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::carry::{Handle, Hands, HoldView, REACH};
use super::film::state::{Taker, Unlike};
use super::film::{FilmSet, FilmState, Year};
use super::runtime::ZoneRuntime;
use super::spec::Gameplay;
use super::wheel::Wheel;
use crate::hud_state::{Prompt, Turning};
use crate::zone::Exit;

/// How far off a thing to throw at may be, in metres.
const THROW_REACH: f32 = 13.0;

/// What the reticle is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    /// Nothing in reach.
    #[default]
    None,
    /// A loose item.
    Item(usize),
    /// A place for an item.
    Socket(usize),
    /// A fixture.
    Fixture(usize),
    /// Something to play with.
    Toy(usize),
    /// Something to throw the carried thing at.
    Mark(usize),
    /// The goggles, where they wait to be found.
    Goggles,
    /// One of the zone's ways out.
    Exit(usize),
    /// A part of the film set that can be given colour.
    Spot(usize),
    /// A place on the film set that holds things.
    Cradle(usize),
    /// Something in the picture that looks like what is in the hand.
    Swap(usize),
    /// The place in 1936 where an item lies today.
    Trace(usize),
    /// Something that plays no part now, and says so.
    Remark(usize),
}

impl From<Handle> for Target {
    fn from(handle: Handle) -> Self {
        match handle {
            Handle::Fixture(index) => Self::Fixture(index),
            Handle::Toy(index) => Self::Toy(index),
        }
    }
}

/// How far the player reaches for things in this room now, and how far beside them they may look, both in metres.
pub(super) fn arm(gameplay: &Gameplay, runtime: &ZoneRuntime) -> (f32, f32) {
    let set = gameplay.film.as_ref();
    let now = (runtime.film.as_ref()).and_then(|film| film.acts.reach);
    now.unwrap_or_else(|| {
        let arm = set.and_then(|set| set.reach).unwrap_or(REACH);
        (arm, set.map_or(0.0, |set| set.grasp))
    })
}

/// Whether colour goes across between the held item `held` and item `index`, or would if this were 1936.
fn would_pass(set: &FilmSet, film: &FilmState, held: usize, index: usize) -> bool {
    let tomorrow = film.year() == Year::Today && !set.spots.is_empty() && film.present(index);
    tomorrow || film.passes(held, Taker::Item(index))
}

/// How large at least the place of a thing that lies there today is, and from how far off one may ask
/// about it.
const TRACE: (f32, f32) = (0.28, 3.4);

/// Whether the held item `held` could pass for what swap `index` shows, grey or not.
fn looks_like(set: &FilmSet, film: &FilmState, index: usize, held: usize) -> bool {
    film.unlike(set, index, held) != Some(Unlike::Shape)
}

/// What the reticle of `view` is on: the candidate whose pick sphere the view ray passes
/// closest to the middle of, among those in reach and not behind a wall.
#[allow(
    clippy::too_many_arguments,
    reason = "one caller; a struct would only rename them"
)]
pub fn aim(
    view: &HoldView,
    gameplay: &Gameplay,
    runtime: &ZoneRuntime,
    hands: &Hands,
    walkers: &PhysicsWorld,
    exits: &[Exit],
    leads: impl Fn(usize) -> bool,
    goggles: bool,
    open: bool,
    done: impl Fn(usize) -> bool,
    ready: impl Fn(usize) -> bool,
) -> Target {
    let carried = hands.item();
    let set = gameplay.film.as_ref();
    let (arm, grasp) = arm(gameplay, runtime);
    let mut best = (f32::INFINITY, Target::None);
    let mut consider = |target: Target, centre: Vec3, radius: f32, reach: f32| {
        let to = centre - view.eye;
        let distance = to.length();
        let along = to.dot(view.dir);
        if along <= 0.0 || distance - radius > reach {
            return;
        }
        let off = (to - view.dir * along).length();
        if off > radius {
            return;
        }
        // Something solid between the eye and the thing?
        let clear = distance - radius - 0.05;
        if clear > 0.0
            && walkers
                .raycast(&Ray::new(view.eye, to), clear, None)
                .is_some()
        {
            return;
        }
        let score = off / radius.max(1e-3) + along * 0.05;
        if score < best.0 {
            best = (score, target);
        }
    };
    if carried.is_none() {
        for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
            if state.lies() && !runtime.flies(index) {
                let radius = (item.half.length() * 0.9).max(0.2) + grasp;
                consider(Target::Item(index), state.pose.position, radius, arm);
            }
        }
    }
    for (index, socket) in gameplay.sockets.iter().enumerate() {
        let wanted = carried.is_none_or(|item| socket.accepts.contains(&item));
        if wanted && !done(socket.step) {
            consider(Target::Socket(index), socket.focus, socket.radius, REACH);
        }
    }
    for (index, fixture) in gameplay.fixtures.iter().enumerate() {
        if runtime.has_fixture(index) && !done(fixture.step) {
            consider(Target::Fixture(index), fixture.focus, fixture.radius, REACH);
        }
    }
    for (index, toy) in gameplay.toys.iter().enumerate() {
        if runtime.has_toy(index) {
            consider(Target::Toy(index), toy.focus, toy.radius, REACH);
        }
    }
    if let Some(found) = gameplay.goggles.as_ref().filter(|_| goggles) {
        consider(Target::Goggles, found.focus, found.radius, REACH);
    }
    if let (Some(film), Some(set)) = (&runtime.film, &gameplay.film) {
        for (index, cradle) in set.cradles.iter().enumerate() {
            let takes = carried.is_some_and(|held| cradle.takes(held));
            let ready = takes && cradle.year == film.year();
            if (ready || !cradle.wrong.is_empty()) && film.cradled(index).is_none() {
                let focus = film.acts.hand(index).map_or(cradle.focus, |hand| hand.at);
                consider(Target::Cradle(index), focus, cradle.radius, arm);
            }
        }
        if let Some(held) = carried {
            for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
                if index != held && state.lies() && would_pass(set, film, held, index) {
                    let radius = (item.half.length() * 0.9).max(0.2);
                    consider(Target::Item(index), state.pose.position, radius, REACH);
                }
            }
        }
        if film.year() == Year::Film {
            for (index, spot) in set.spots.iter().enumerate() {
                // What it did stays done, but it takes another colour from whoever has one too many.
                let spare = carried.is_some_and(|held| film.has_colour(held));
                if film.acts.absent & 1_u32.checked_shl(index as u32).unwrap_or(0) != 0 {
                    continue;
                }
                // Empty hands have nothing to hear from what is no longer grey.
                let plain = carried.is_some() || !film.given(index);
                if spare || (plain && !spot.step.is_some_and(&done)) {
                    consider(Target::Spot(index), spot.focus, spot.radius, REACH);
                }
            }
            for (index, swap) in set.swaps.iter().enumerate() {
                let near = swap.centre.distance(view.eye) < swap.reach;
                let alike = carried.is_some_and(|held| looks_like(set, film, index, held));
                let asks = !swap.wants.is_empty() && !film.swapped(index);
                if near && (alike || asks) {
                    // A little beside it is near enough.
                    let easier = swap.radius + 0.03 * swap.centre.distance(view.eye);
                    consider(Target::Swap(index), swap.centre, easier, swap.reach);
                }
            }
        }
    }
    if carried.is_some() {
        let film = gameplay.film.is_some();
        let early = runtime.film.as_ref().map_or(0, |film| film.acts.early);
        for (index, mark) in gameplay.marks.iter().enumerate() {
            // On the film set nothing is pointed out before its time.
            let bit = 1_u32.checked_shl(index as u32).unwrap_or(0);
            if early & bit != 0 || (film && mark.step.is_some_and(|step| !ready(step))) {
                continue;
            }
            // From across a room a small thing is hard to keep in the reticle: it helps a little.
            let easier = mark.radius + 0.02 * (mark.centre - view.eye).length();
            consider(Target::Mark(index), mark.centre, easier, THROW_REACH);
        }
    }
    if let Some(film) = runtime.film.as_ref()
        && carried.is_none()
        && best.1 == Target::None
    {
        for (index, at) in film.traces.places() {
            let to = at - view.eye;
            let along = to.dot(view.dir);
            let half = gameplay.items.get(index).map_or(0.0, |i| i.half.length());
            let off = (to - view.dir * along).length() / TRACE.0.max(half);
            if along > 0.0 && along < TRACE.1 && off < best.0.min(1.0) {
                best = (off, Target::Trace(index));
            }
        }
    }
    if let Some(film) = runtime.film.as_ref()
        && best.1 == Target::None
    {
        for (index, remark) in film.acts.remarks.iter().enumerate() {
            let to = remark.at - view.eye;
            let along = to.dot(view.dir);
            let off = (to - view.dir * along).length() / remark.radius.max(1e-3);
            if along > 0.0 && along < remark.reach + remark.radius && off < best.0.min(1.0) {
                best = (off, Target::Remark(index));
            }
        }
    }
    if best.1 == Target::None {
        // Of several mouths in reach, the one looked at most directly.
        // It has nothing to say to somebody who looks past it.
        let mut straightest = if open { 0.72 } else { 0.75 };
        for (index, exit) in exits.iter().enumerate() {
            let to = exit.mouth - view.eye;
            let straight = to.normalize_or_zero().dot(view.dir);
            if to.length() <= exit.interact_radius && straight > straightest && leads(index) {
                (straightest, best.1) = (straight, Target::Exit(index));
            }
        }
    }
    best.1
}

/// What the thing in hand does with one of the other kind: it gives its colour, or takes theirs.
const fn colouring(gives: bool) -> &'static str {
    if gives {
        "Give colour to"
    } else {
        "Take colour from"
    }
}

/// Why colour does not go across today.
pub const ONLY_THEN: &str = "Colour only comes off in 1936";

/// The prompt for `target`. `gives` says whether the thing in hand has a colour, `now` which
/// year is on show, `worked` says how far a fixture has been worked.
#[allow(
    clippy::too_many_arguments,
    reason = "one caller; a struct would only rename them"
)]
pub fn prompt(
    target: Target,
    gameplay: &Gameplay,
    hands: &Hands,
    gives: bool,
    now: Year,
    open: bool,
    locked: &'static str,
    blocked: impl Fn(usize) -> Option<&'static str>,
    withheld: impl Fn(usize) -> Option<&'static str>,
    worked: impl Fn(usize) -> f32,
    refused: impl Fn(Target, usize) -> Option<&'static str>,
) -> Option<Prompt> {
    let offer = |verb, object, reason: Option<&'static str>, hold| Prompt {
        verb,
        object,
        available: reason.is_none(),
        reason: reason.unwrap_or(""),
        hold,
        wheel: None,
    };
    // A wheel, and the hand that is on it.
    let turning = |what: Handle, wheel: Option<Wheel>| {
        wheel.map(|wheel| Turning {
            way: match what {
                Handle::Fixture(_) => wheel.travel.signum(),
                Handle::Toy(_) => 0.0,
            },
            hand: match hands {
                Hands::Using { what: on, rim, .. } if *on == what => Some(rim.at()),
                _ => None,
            },
        })
    };
    match target {
        // What is said there is up to the room's machine.
        Target::None | Target::Remark(_) => None,
        Target::Item(index) => {
            let item = gameplay.items.get(index)?;
            if hands.item().is_some() {
                let reason = (now != Year::Film).then_some(ONLY_THEN);
                return Some(offer(colouring(gives), item.name, reason, 0.0));
            }
            Some(offer("Pick up", item.name, withheld(index), 0.0))
        }
        Target::Socket(index) => {
            let socket = gameplay.sockets.get(index)?;
            let reason = if hands.item().is_some_and(|i| socket.accepts.contains(&i)) {
                blocked(socket.step)
            } else {
                Some(socket.missing)
            };
            Some(offer(socket.verb, socket.name, reason, 0.0))
        }
        Target::Fixture(index) => {
            let fixture = gameplay.fixtures.get(index)?;
            let reason = blocked(fixture.step).or_else(|| {
                (hands.item().is_some() && fixture.hold > 0.0).then_some("Your hands are full")
            });
            Some(Prompt {
                wheel: turning(Handle::Fixture(index), fixture.wheel),
                ..offer(fixture.verb, fixture.name, reason, worked(index))
            })
        }
        Target::Toy(index) => {
            let toy = gameplay.toys.get(index)?;
            Some(Prompt {
                wheel: turning(Handle::Toy(index), toy.wheel),
                ..offer(toy.verb, toy.name, None, 0.0)
            })
        }
        Target::Mark(index) => {
            let mark = gameplay.marks.get(index)?;
            Some(offer("Throw at", mark.name, None, 0.0))
        }
        Target::Spot(index) => {
            let spot = gameplay.film.as_ref()?.spots.get(index)?;
            // What it lacks is for the player to find out.
            Some(match hands.item() {
                Some(held) => offer(colouring(gives), spot.name, refused(target, held), 0.0),
                None => offer(
                    "Touch",
                    spot.name,
                    Some("It is grey, and so is all you have"),
                    0.0,
                ),
            })
        }
        Target::Cradle(index) => {
            let cradle = gameplay.film.as_ref()?.cradles.get(index)?;
            let takes = hands.item().is_some_and(|held| cradle.takes(held));
            let reason = cradle.refusal(takes, now);
            Some(offer(cradle.verb, cradle.name, reason, 0.0))
        }
        Target::Swap(index) => {
            let swap = gameplay.film.as_ref()?.swaps.get(index)?;
            let reason = match hands.item() {
                Some(held) => refused(target, held),
                None => Some(swap.wants),
            };
            // Whoever holds what was there sees what is there instead.
            let back = (hands.item() == Some(swap.gives)).then(|| swap.alike.first());
            let other = back.flatten().and_then(|&item| gameplay.items.get(item));
            let name = other.map_or(swap.name, |item| item.name);
            let verb = if other.is_some() {
                "Change back with"
            } else {
                "Hold up to"
            };
            Some(offer(verb, name, reason, 0.0))
        }
        Target::Trace(index) => {
            let item = gameplay.items.get(index)?;
            let reason = Some("It lies here today. Take the goggles off");
            Some(offer("Pick up", item.name, reason, 0.0))
        }
        Target::Goggles => Some(offer("Pick up", "goggles", None, 0.0)),
        Target::Exit(_) => {
            let name = if gameplay.exit_name.is_empty() {
                "slide"
            } else {
                gameplay.exit_name
            };
            let reason = (!open).then_some(locked);
            Some(offer("Ride", name, reason, 0.0))
        }
    }
}
