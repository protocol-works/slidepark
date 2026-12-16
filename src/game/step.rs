//! Fixed-timestep simulation ([`Game::step`]) advancing the player, title, and ride state
//! machine.

use relic::prelude::*;

use crate::hud_state::Phase;
use crate::input::Input;
use crate::links::Rider;
use crate::links::seam::{End, RUN_ON};
use crate::player::{self, Player};
use crate::title;

use super::eye::Eye;
use super::{AISLE_SECONDS, DOOR_PACE, Event, FADE_IN_SECONDS, Game, Mode};

impl Game {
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
                    if self.loading_more {
                        // Progressive web boot is still building this ride in the background:
                        // hold gently at the slide mouth until it finishes.
                        self.mode = Mode::Enter {
                            zone,
                            t: seconds,
                            from,
                            velocity,
                        };
                        return None;
                    }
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
}

/// What a ride is called on the HUD, from the link's registry name.
fn ride_name(link: &str) -> &'static str {
    if link.starts_with("tram") {
        "Tram"
    } else {
        "Slide"
    }
}
