//! Fixed-timestep simulation ([`Game::step`]) advancing the player, title, and ride state
//! machine.

use relic::prelude::*;

use crate::goggles::{Goggles, View};
use crate::hud_state::{Phase, Prompt};
use crate::input::Input;
use crate::interact::Deed;
use crate::interact::effects::Signals;
use crate::interact::film::Departs;
use crate::interact::film::state::Story;
use crate::links::seam::{End, RUN_ON};
use crate::links::{LATE_TRAM, LINKS, Own, Rider};
use crate::player::{self, Footing, Player};
use crate::title;
use crate::zones::{GREENHOUSE, OBSERVATORY};

use super::ending::{self, Looker, Whereabouts};
use super::eye::Eye;
use super::later::Behind;
use super::{
    AISLE_SECONDS, DOOR_PACE, ENCORE_SECONDS, Event, FADE_IN_SECONDS, Game, Mode, OnSwitch, Stage,
};

/// Seconds the switch of the goggles is held down for before that means something else than a press.
const HOLDS_SWITCH: f32 = 1.0;

impl Game {
    /// Advances the game by `dt` seconds.
    pub fn step(&mut self, dt: f32, input: &Input) -> Option<Event> {
        if !(dt.is_finite() && dt > 0.0) {
            return None;
        }
        self.recall();
        self.time += dt;
        self.goggles.step(dt);
        let before = self.stage();
        let event = self.advance(dt, input);
        let now = self.stage();
        if let (Stage::Zone(zone), Stage::Link(link)) = (before, now) {
            // Out of sight of the room behind: it may change now.
            self.play.left(zone, &self.world);
            self.route.ridden(link, (self.time * 60.0) as u32);
        }
        let watching = match now {
            Stage::Zone(zone) => zone,
            Stage::Link(_) => usize::MAX,
        };
        if !matches!(self.mode, Mode::Walk { .. }) {
            let runs_on = (self.mode.link()).is_some_and(|link| self.route.runs_on(link));
            if !runs_on && !self.leaves_late() {
                self.goggles.lose_picture();
            }
            self.play.coast(dt, watching, &self.world);
        }
        self.play.sense(dt, self.signals(), &self.world, watching);
        self.end(dt, now);
        self.tell(now);
        self.narrate(dt);
        event
    }

    /// Whether the player steps through the door of the late tram, which only leaves in 1988: the shed it leaves from
    /// is to be seen until it is out of sight.
    pub(super) fn leaves_late(&self) -> bool {
        matches!(self.mode, Mode::Enter { link: LATE_TRAM, .. }) || self.departs().is_some()
    }

    /// The car the player is in, if it is on its way out of the room they are in.
    pub(super) fn departs(&self) -> Option<Departs> {
        let Mode::Walk { zone } = self.mode else {
            return None;
        };
        self.play.film(zone)?.acts.departs
    }

    /// The ride takes over from the room `zone`: the player is in its car already, and stays where they are in it.
    fn set_out(&mut self, zone: usize, departs: &Departs) -> Option<Event> {
        let link = self.route.leads(zone, 0)?;
        let own = Own::new(self.player.eye(), self.player.look_dir(), player::FOV_Y, departs.car);
        let Some(loaded) = self.world.links.get_mut(link).and_then(Option::as_mut) else {
            // Only this zone is loaded: start it again from its spawn.
            let spawn = self.world.zone(zone)?.zone.spawn;
            self.player = Player::at(spawn);
            self.play.left(zone, &self.world);
            self.cut();
            return Some(Event::ZoneCompleted(zone));
        };
        let ride = &mut loaded.link;
        let rider = Rider::aboard(&ride.rail, &ride.ride, departs.ride, own);
        // Before the first picture of it is drawn the ride knows how far it is.
        if let Some(cord) = &ride.cord {
            cord.ride(rider.progress(&ride.rail), false);
        }
        let (at, turn) = rider.carriage_transform(&ride.rail);
        if let Some(place) = ride.carriage.and_then(|car| ride.scene.transform_mut(car)) {
            (place.position, place.rotation) = (at, turn);
        }
        self.mode = Mode::Ride { link, exit: 0, rider };
        Some(Event::RideStarted(link))
    }

    /// Moves the end of the second lap on. `stage` is where the player is.
    fn end(&mut self, dt: f32, stage: Stage) {
        let at = match (self.route.home(), stage) {
            (false, _) if self.route.summer() || self.route.is_late() => return,
            (false, _) => Whereabouts::Elsewhere,
            (true, Stage::Zone(GREENHOUSE)) if matches!(self.mode, Mode::Walk { .. }) => {
                Whereabouts::Inside
            }
            _ => Whereabouts::Out,
        };
        let told = self.ending.step(
            dt,
            Looker {
                at,
                then: self.goggles.on(),
                just_on: self.goggles == Goggles::put_on(View::Then),
                calm: ending::calm(self.player.eye(), self.player.look_dir()),
            },
        );
        if told.fail {
            self.goggles.lose_picture();
        }
        if told.farewell {
            // More than the route asks for: what there was to see has been seen.
            self.route.look(GREENHOUSE, 60.0);
        }
    }

    /// Tells the HUD about the story and the goggles. `stage` is where the player is.
    fn tell(&mut self, stage: Stage) {
        // A room with something going on says so itself.
        let busy = match stage {
            Stage::Zone(zone) => {
                (self.play.film(zone)).is_some_and(|film| film.acts.objective.is_some())
            }
            Stage::Link(_) => false,
        };
        let turns_to = match stage {
            Stage::Zone(zone) => self.goggles.next(self.route.views(zone)),
            Stage::Link(_) => None,
        };
        let leads_to = match stage {
            Stage::Zone(zone) => (self.play.film(zone)).and_then(|film| film.acts.leads_to),
            Stage::Link(_) => None,
        };
        let fixed = match stage {
            Stage::Zone(zone) => (self.play.film(zone)).is_some_and(|film| film.acts.refuses.is_some()),
            Stage::Link(_) => false,
        };
        let hud = self.play.hud_mut();
        (hud.viewer, hud.turns_to) = (self.goggles.viewer(), turns_to);
        hud.leads_to = leads_to;
        hud.fixed = fixed;
        (hud.chapter, hud.depth) = self.route.chapter();
        if let Stage::Zone(zone) = stage
            && hud.phase == Phase::Playing
            && !busy
            && let Some(line) = self.route.objective(zone)
        {
            hud.objective = line;
        }
        hud.quiet = self.ending.hushed();
        hud.bare = matches!(self.ending, ending::Ending::Evening { .. });
        if hud.quiet {
            hud.objective = "";
            hud.hint = None;
        }
    }

    /// What the rooms have to know of the story and the goggles.
    fn signals(&self) -> Signals {
        let shows = self.goggles.shows();
        Signals {
            then: shows == Some(View::Then),
            film: shows == Some(View::Film),
            beside: shows == Some(View::Beside),
            story: Story {
                chapter: self.route.chapter().0,
                reels: self.route.reels(),
                lit: self.route.lit(),
            },
            route: self.route,
            goggles: self.goggles.found(),
            astray: self.route.astray(),
            home: self.route.home(),
            last_look: self.route.last_look(),
            clue: self.route.clue(),
        }
    }

    /// Brings every room to where the story stands, at once and before anything is drawn.
    pub(super) fn settle(&mut self) {
        self.play
            .sense(0.0, self.signals(), &self.world, usize::MAX);
    }

    /// Whether the goggles are to be switched in this tick. Where it means something to hold their switch down
    /// that is only known once it is let go of, and there no press is lost that comes while they still fade.
    fn switched(&mut self, zone: usize, dt: f32, input: &Input) -> bool {
        if !(self.play.film(zone)).is_some_and(|film| film.acts.holds) {
            self.on_switch = OnSwitch::Free;
            return input.goggles;
        }
        if input.goggles {
            self.on_switch = OnSwitch::Down(0.0);
        }
        if let OnSwitch::Down(t) = &mut self.on_switch {
            *t += dt;
            if !input.goggles_held {
                self.on_switch = OnSwitch::Pressed;
            } else if *t >= HOLDS_SWITCH {
                self.on_switch = OnSwitch::Free;
                self.play.hold(zone);
            }
        }
        let now = self.on_switch == OnSwitch::Pressed && self.goggles.landed();
        if now {
            self.on_switch = OnSwitch::Free;
        }
        now
    }

    /// What the player does in `dt` seconds.
    fn advance(&mut self, dt: f32, input: &Input) -> Option<Event> {
        if input.restart {
            self.restart();
        }
        if let (Some(title), Mode::Walk { zone }) = (&mut self.title, self.mode) {
            // The start moment: the player stands at the spawn while the camera is elsewhere.
            title.step(dt, input.start);
            if self.encore {
                self.fade = (self.fade + dt / ENCORE_SECONDS).min(1.0);
            }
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
        self.fade = (self.fade + dt / self.fade_in).min(1.0);
        if self.fade >= 1.0 {
            self.fade_in = FADE_IN_SECONDS;
        }
        if input.flashlight {
            self.flashlight_on = !self.flashlight_on;
        }
        if let Mode::Walk { zone } = self.mode
            && self.switched(zone, dt, input)
        {
            if let Some(why) = self.play.no_switching(zone, self.player.feet) {
                self.play.hud_mut().push_toast(why);
            } else {
                self.goggles.toggle(self.route.views(zone));
            }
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
                let body = self.play.body(input, zone, &self.world);
                self.player.step(dt, &body, &loaded.physics);
                let out = match loaded.zone.gameplay.bounds {
                    Some((low, high)) => {
                        let feet = self.player.feet;
                        feet.cmplt(low).any() || feet.cmpgt(high).any()
                    }
                    None => self.player.feet.y < -40.0,
                };
                if out {
                    // Fell out of the world: back to the spawn.
                    self.player = Player::at(loaded.zone.spawn);
                    self.cut();
                }
                // Carrying, puzzles and the exit: the ride starts by walking into the open
                // exit or by using it, once the zone's puzzle is solved. Whatever is carried
                // is put down.
                let deed = self
                    .play
                    .walk(dt, input, zone, &self.player, &mut self.world);
                // A floor that moves takes along who stands on it.
                self.player.feet += self.play.take_drift();
                // The lights go down on the last picture, and up again on the first.
                let curtain = self.play.film(zone).map_or(0.0, |film| film.acts.curtain);
                match self.play.film(zone) {
                    Some(film) => {
                        self.player.stand(film.acts.footing);
                        if let Some((feet, yaw, pitch)) = film.acts.put {
                            self.player.put(feet, yaw, pitch);
                        }
                        if let Some(velocity) = film.acts.speed {
                            self.player.fling(velocity);
                        }
                        if let Some(height) = film.acts.stands {
                            self.player.rest(height);
                        }
                    }
                    None => self.player.stand(Footing::default()),
                }
                let blinks = self.play.film(zone).is_some_and(|film| film.acts.blinks);
                if blinks {
                    self.goggles.blinks();
                }
                if curtain >= 1.0 && self.route.summer() {
                    self.lights_up(zone);
                    return None;
                }
                if curtain >= 1.0 {
                    self.encore();
                    return Some(Event::Ended);
                }
                if curtain > 0.0 {
                    self.fade = 1.0 - curtain;
                }
                if let Some(film) = self.play.film(zone) {
                    let (onward, laid) = (film.acts.onward, film.acts.lays_goggles);
                    if laid {
                        self.goggles.lay_down();
                    }
                    if onward && self.go_through(zone) {
                        return Some(Event::Ended);
                    }
                }
                if let Some(departs) = self.departs().filter(|departs| departs.gone) {
                    return self.set_out(zone, &departs);
                }
                let found = self.play.film(zone).is_some_and(|film| film.acts.diamond);
                if found && self.route.fit_diamond() {
                    // It comes on by itself the first time, like the goggles and the lens.
                    self.goggles = Goggles::put_on(View::Beside);
                    self.play.hud_mut().push_toast("It fits the goggles");
                }
                match deed? {
                    Deed::Ride(exit) => {
                        self.mode = Mode::Enter {
                            zone,
                            exit,
                            link: self.route.leads(zone, exit)?,
                            t: 0.0,
                            from: Eye::looking(
                                self.player.eye(),
                                self.player.look_dir(),
                                self.player.up(),
                                player::FOV_Y,
                            ),
                            velocity: self.player.velocity,
                        };
                    }
                    Deed::Goggles => {
                        // They come on by themselves the first time.
                        self.goggles = Goggles::put_on(View::Then);
                        self.play.hud_mut().push_toast("They still work");
                    }
                    Deed::Lens => {
                        self.route.fit_lens();
                        self.goggles = Goggles::put_on(View::Film);
                        self.play.hud_mut().push_toast("It fits the goggles");
                    }
                }
                None
            }
            Mode::Enter {
                zone,
                exit,
                link,
                t,
                from,
                velocity,
            } => {
                let t = t + dt;
                let (_, _, seconds) = self.entry(zone, exit, link, &from)?;
                if t < seconds {
                    self.mode = Mode::Enter {
                        zone,
                        exit,
                        link,
                        t,
                        from,
                        velocity,
                    };
                    return None;
                }
                let Some(loaded) = self.world.link(link) else {
                    // Only this zone is loaded: start it again from its spawn.
                    let spawn = self.world.zone(zone)?.zone.spawn;
                    self.player = Player::at(spawn);
                    self.mode = Mode::Walk { zone };
                    self.cut();
                    return Some(Event::ZoneCompleted(zone));
                };
                self.mode = if self.door_out(link).is_some() {
                    Mode::Settle { link, t: 0.0 }
                } else {
                    Mode::Ride {
                        link,
                        exit,
                        rider: Rider::new(&loaded.link.ride),
                    }
                };
                Some(Event::RideStarted(link))
            }
            Mode::Settle { link, t } => {
                let t = t + dt;
                self.mode = if t < AISLE_SECONDS {
                    Mode::Settle { link, t }
                } else {
                    Mode::Ride {
                        link,
                        exit: 0,
                        rider: Rider::new(&self.world.link(link)?.link.ride),
                    }
                };
                None
            }
            Mode::Ride {
                link,
                exit,
                mut rider,
            } => {
                let loaded = self.world.link(link)?;
                let (rail, spec) = (&loaded.link.rail, &loaded.link.ride);
                rider.step(dt, input, rail, spec);
                if let Some(cord) = &loaded.link.cord
                    && cord.ride(rider.progress(rail), input.interact)
                {
                    let (verb, object) = cord.says();
                    let hud = self.play.hud_mut();
                    hud.reticle = true;
                    hud.prompt = Some(Prompt {
                        verb,
                        object,
                        available: true,
                        reason: "",
                        hold: 0.0,
                        wheel: None,
                    });
                }
                let next = LINKS[link].to;
                // A slide ends at the lip of its last tube, or where the rider gets off; the rail runs on a little.
                let arrived = match &loaded.ends.into {
                    End::Tube(_) | End::Gap(_) => rider.s >= rail.length() - RUN_ON,
                    _ => rider.finished(rail),
                };
                if !arrived {
                    self.mode = Mode::Ride { link, exit, rider };
                    return None;
                }
                if self.world.zone(next).is_none() {
                    // Only this link is loaded: ride it again.
                    self.mode = Mode::Ride {
                        link,
                        exit,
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
                    End::Tube(_) | End::Gap(_) => {
                        let place = self.place_in(link)?;
                        let from = self.rider_eye(link, &rider)?.placed(&place);
                        let velocity = place.direction(rail.tangent(rider.s)) * rider.speed;
                        self.mode = Mode::Alight {
                            zone: next,
                            link,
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
                let door = self.door_in(link)?;
                let (at, forward) = door.zone_leaf.stand(player::EYE_HEIGHT, -1.0);
                self.mode = Mode::Alight {
                    zone: LINKS[link].to,
                    link,
                    t: 0.0,
                    from: Eye::looking(at, forward, Vec3::Y, player::FOV_Y),
                    velocity: forward * DOOR_PACE,
                };
                if LINKS[link].to == OBSERVATORY {
                    self.hang_behind(Behind::Tram);
                }
                None
            }
            Mode::Alight {
                zone,
                link,
                t,
                from,
                velocity,
            } => {
                let t = t + dt;
                let (_, seconds) = self.landing(link, &from, velocity)?;
                if t < seconds {
                    self.mode = Mode::Alight {
                        zone,
                        link,
                        t,
                        from,
                        velocity,
                    };
                    return None;
                }
                self.player = Player::at(self.arrival(link)?);
                self.mode = Mode::Walk { zone };
                if let Some(last) = self.came_by.get_mut(zone) {
                    *last = Some(link);
                }
                Some(Event::Arrived(zone))
            }
        }
    }
}

/// What a ride is called on the HUD, from the link's registry name.
fn ride_name(link: &str) -> &'static str {
    if link.starts_with("tram") {
        "Tram"
    } else if link == "slide-deep-sky-terminus" {
        // There is no slide in her.
        "Whale"
    } else {
        "Slide"
    }
}
