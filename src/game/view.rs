//! Active stage, camera computation, seam look blending, and [`FrameView`] construction.

use relic::prelude::*;

use crate::goggles::Viewer;
use crate::interact::film::Departs;
use crate::links::seam::DoorEnd;
use crate::links::{LINKS, Own, Rider};
use crate::look;
use crate::player;
use crate::render::FrameView;
use crate::title;
use crate::zones::{DEPOT, GREENHOUSE};

use super::eye::{Eye, ease, hermite, paced, soft_floor, through};
use super::{AISLE_SECONDS, DOOR_PACE, Game, Mode, Stage};

/// How much of the light goes while a ride takes over from a room in the middle of a drive, how far that has come when it
/// begins to go, and in how many seconds it is back.
const DARK: f32 = 0.62;
const DARKENS: f32 = 0.80;
const LIGHTENS: f32 = 0.9;

/// An end of a ride.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// In the room it leaves.
    Out,
    /// In the room it arrives in.
    Into,
}

impl Game {
    /// The room on screen while `rider` is on `link`: the one it leaves until the scenes are
    /// exchanged in the tube out of it, the one it arrives in once they are exchanged in the
    /// tube into it, and neither in between. A ride may join a room to itself, so this goes by
    /// where the rider is and not by which room it is.
    fn room_shown(&self, link: usize, rider: &Rider) -> Option<Side> {
        if self.change_out(link).is_some_and(|end| rider.s < end.swap) {
            Some(Side::Out)
        } else if self.change_in(link).is_some_and(|end| rider.s >= end.swap) {
            Some(Side::Into)
        } else {
            None
        }
    }

    /// Which scene is on screen now.
    pub fn stage(&self) -> Stage {
        match self.mode {
            Mode::Walk { zone } | Mode::Enter { zone, .. } | Mode::Alight { zone, .. } => {
                Stage::Zone(zone)
            }
            Mode::Settle { link, .. } | Mode::Rise { link, .. } => Stage::Link(link),
            Mode::Ride { link, rider, .. } => match self.room_shown(link, &rider) {
                Some(Side::Out) => Stage::Zone(LINKS[link].from),
                Some(Side::Into) => Stage::Zone(LINKS[link].to),
                None => Stage::Link(link),
            },
        }
    }

    /// The scene that will be on screen next, while a change of scene is coming.
    fn upcoming(&self) -> Option<Stage> {
        match self.mode {
            Mode::Walk { .. } => self.car_out().map(|(_, link, _)| Stage::Link(link)),
            Mode::Alight { .. } => None,
            Mode::Enter { link, .. } => self.world.link(link).map(|_| Stage::Link(link)),
            Mode::Settle { .. } => None,
            Mode::Rise { link, .. } => Some(Stage::Zone(LINKS[link].to)),
            Mode::Ride { link, rider, .. } => match self.room_shown(link, &rider) {
                Some(Side::Out) => Some(Stage::Link(link)),
                None => Some(Stage::Zone(LINKS[link].to)),
                Some(Side::Into) => None,
            },
        }
    }

    /// The scene on the other side of the change of scene the player is nearest to, while one
    /// is coming or has just happened.
    pub fn other_side(&self) -> Option<Stage> {
        let Mode::Ride { link, rider, .. } = self.mode else {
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
        if self.change_out(link).is_some_and(|end| rider.s < end.span.1) {
            Some(other(LINKS[link].from))
        } else if self.change_in(link).is_some_and(|end| rider.s > end.span.0) {
            Some(other(LINKS[link].to))
        } else {
            None
        }
    }

    /// How far the look of the picture has moved from the zone's (`0.0`) to the link's
    /// (`1.0`) at the end of `link` in `zone`; `0.5` is the moment the scenes are exchanged.
    pub(super) fn crossing(&self) -> Option<(usize, usize, f32)> {
        let ramp = |a: f32, b: f32, x: f32| ((x - a) / (b - a).max(1e-3)).clamp(0.0, 1.0);
        match self.mode {
            Mode::Walk { .. } => {
                let (zone, link, departs) = self.car_out()?;
                Some((zone, link, 0.5 * departs.over))
            }
            Mode::Enter {
                zone,
                exit,
                link,
                t,
                from,
                ..
            } => {
                let seconds = self.entry(zone, exit, link, &from)?.2;
                // In the open there is no tube in which the look could go over unseen: it does on the way there.
                let door = self.door_out(link).is_some() || self.in_the_open(link).0;
                Some((zone, link, if door { 0.5 * ease(t / seconds) } else { 0.0 }))
            }
            Mode::Settle { link, t } => {
                Some((LINKS[link].from, link, 0.5 + 0.5 * ramp(0.0, 1.4, t)))
            }
            Mode::Rise { link, t, .. } => Some((
                LINKS[link].to,
                link,
                1.0 - 0.5 * ramp(AISLE_SECONDS - 1.4, AISLE_SECONDS, t),
            )),
            Mode::Alight { zone, link, t, .. } => {
                let door = self.door_in(link).is_some() || self.in_the_open(link).1;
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
            Mode::Ride { link, rider, .. } => {
                let s = rider.s;
                let (opens, ends) = self.in_the_open(link);
                if let Some(end) = self.change_out(link).filter(|end| s < end.span.1) {
                    let k = if s < end.swap && opens {
                        0.5
                    } else if s < end.swap {
                        0.5 * ramp(end.span.0, end.swap, s)
                    } else {
                        0.5 + 0.5 * ramp(end.swap, end.span.1, s)
                    };
                    return Some((LINKS[link].from, link, k));
                }
                if let Some(end) = self.change_in(link).filter(|end| s > end.span.0) {
                    let k = if s < end.swap {
                        1.0 - 0.5 * ramp(end.span.0, end.swap, s)
                    } else if ends {
                        0.5
                    } else {
                        0.5 - 0.5 * ramp(end.swap, end.span.1, s)
                    };
                    return Some((LINKS[link].to, link, k));
                }
                let own = rider.own().map_or(1.0, |own| 0.5 + 0.5 * ramp(0.0, LIGHTENS, own.since()));
                Some((LINKS[link].from, link, own))
            }
        }
    }

    /// The car on its way out of the room the player is in, with that room and the ride it goes over to, if that is
    /// loaded, once the picture goes over to it.
    fn car_out(&self) -> Option<(usize, usize, Departs)> {
        let (Mode::Walk { zone }, Some(departs)) = (self.mode, self.departs()) else {
            return None;
        };
        let link = self.route.leads(zone, 0).filter(|link| self.world.link(*link).is_some())?;
        (departs.over > 0.0).then_some((zone, link, departs))
    }

    /// How much of the light there is while the ride takes over from a room in the middle of a drive.
    fn light(&self) -> f32 {
        let dark = match self.mode {
            Mode::Walk { .. } => {
                (self.car_out()).map_or(0.0, |(.., departs)| ease((departs.over - DARKENS) / (1.0 - DARKENS)))
            }
            Mode::Ride { rider, .. } => {
                rider.own().map_or(0.0, |own| 1.0 - ease((own.since() - 0.1) / LIGHTENS))
            }
            _ => 0.0,
        };
        1.0 - DARK * dark
    }

    /// The point of view now, in the coordinates of the scene on screen.
    pub(super) fn eye(&self) -> Option<Eye> {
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
                Some(Eye::looking(shot.eye, shot.dir, self.player.up(), shot.fov))
            }
            Mode::Enter {
                zone,
                exit,
                link,
                t,
                from,
                velocity,
            } => {
                let (to, arriving, seconds) = self.entry(zone, exit, link, &from)?;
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
            Mode::Ride { link, exit, rider } => {
                let eye = self.rider_eye(link, &rider)?;
                Some(match self.room_shown(link, &rider) {
                    None => eye,
                    Some(Side::Out) => eye.placed(&self.place_out(link, exit)?),
                    Some(Side::Into) => eye.placed(&self.place_in(link)?),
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
                link,
                t,
                from,
                velocity,
                ..
            } => {
                let (to, seconds) = self.landing(link, &from, velocity)?;
                if self.door_in(link).is_some() {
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
                Some(from.turned_level(&to, ease(k), at))
            }
        }
    }

    /// The scene `stage`, if it is loaded, wherever it is now: that of a ride may be lent to an opening of
    /// the room it begins in.
    pub fn scene(&self, stage: Stage) -> Option<&Scene> {
        match stage {
            Stage::Zone(zone) => self.world.zone(zone).map(|z| &z.zone.scene),
            Stage::Link(link) => (self.lent_scene(link))
                .or_else(|| self.world.link(link).map(|l| &l.link.scene)),
        }
    }

    /// What is solid in the room the player is in. Nothing on a ride.
    pub fn walls(&self) -> Option<&relic::physics::PhysicsWorld> {
        match self.stage() {
            Stage::Zone(zone) => self.world.zone(zone).map(|z| &z.physics),
            Stage::Link(_) => None,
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
        // The lens of 1936 is before the camera on the rides as well, and goes over from a room's
        // to the ride's like the rest of the look.
        let of = |zone: usize| Some(self.world.zone(zone)?.zone.then_gain);
        let gain = match (self.goggles.viewer(), self.crossing(), stage) {
            (Viewer::Then | Viewer::Now, _, Stage::Zone(zone)) if !self.route.summer() => of(zone)?,
            (_, Some((zone, _, k)), _) => of(zone).map_or(1.0, |gain| gain + (1.0 - gain) * k),
            (_, None, Stage::Zone(zone)) => of(zone)?,
            (_, None, Stage::Link(_)) => 1.0,
        };
        let room = matches!(stage, Stage::Zone(_));
        let plain = post;
        post = self.goggles.look(post, room, self.time, gain);
        // Whoever steps through the door of the late tram sees 1988 to the last, and the night behind it bare.
        let rides_on = matches!(self.mode, Mode::Ride { rider, .. } if rider.own().is_some());
        if let (true, Some((_, _, k))) = (self.leaves_late() || rides_on, self.crossing()) {
            post = look::fading(&post, &plain, (1.0 - 2.0 * k).max(0.0));
        }
        if let Stage::Zone(zone) = stage {
            if matches!(self.mode, Mode::Walk { .. }) {
                eye.turn *= Quat::from_rotation_x(self.goggles.jump());
            }
            if zone == GREENHOUSE {
                post.light_shafts.intensity *= self.ending.haze();
            }
            // On the last lap the shed of 1988 is swept, and there is only so much dust in the sun.
            if zone == DEPOT && self.route.is_late() && self.goggles.viewer() == Viewer::Then {
                post.light_shafts.intensity *= 0.18;
                post.light_shafts.steps = 40;
            }
            // Where the sun has gone down there is nothing for its light to be seen in.
            if self.scene(stage).is_some_and(|scene| scene.directional_light.intensity <= 0.0) {
                post.light_shafts.intensity = 0.0;
            }
        }
        Some(FrameView {
            scene: self.scene(stage)?,
            camera: eye.camera(aspect),
            post: look::for_frame(post, self.fade * self.light(), self.frame),
            slot: slot(stage),
            next: self.upcoming().map(slot),
            cut: self.cuts(),
        })
    }

    /// `eye`, which is in the coordinates of scene `from`, in the coordinates of `to`: the
    /// two scenes of the ride in progress.
    fn carried(&self, eye: Eye, from: Stage, to: Stage) -> Option<Eye> {
        // Link space into the zone's, for the door or tube of `link` that the player is at.
        let door = match self.mode {
            Mode::Ride { link, rider, .. } if rider.own().is_some_and(|own| own.since() < LIGHTENS) => {
                return beside(eye, from, to, rider.own()?.room, self.car(link, &rider)?);
            }
            Mode::Ride { link, exit, rider } => {
                let tube = if self.change_out(link).is_some_and(|end| rider.s < end.span.1) {
                    Some(self.place_out(link, exit)?)
                } else {
                    self.place_in(link)
                };
                if let Some(place) = tube {
                    return match (from, to) {
                        (Stage::Zone(_), Stage::Link(_)) => Some(eye.placed(&place.inverse())),
                        (Stage::Link(_), Stage::Zone(_)) => Some(eye.placed(&place)),
                        _ => None,
                    };
                }
                self.doorway(link, &rider, &self.door_in(link)?)?
            }
            Mode::Enter { link, .. } | Mode::Settle { link, .. } => {
                let rider = Rider::new(&self.world.link(link)?.link.ride);
                self.doorway(link, &rider, &self.door_out(link)?)?
            }
            Mode::Rise { link, rider, .. } => {
                self.doorway(link, &rider, &self.door_in(link)?)?
            }
            Mode::Alight { link, .. } => {
                let loaded = self.world.link(link)?;
                let mut rider = Rider::new(&loaded.link.ride);
                rider.s = loaded.link.rail.length();
                self.doorway(link, &rider, &self.door_in(link)?)?
            }
            Mode::Walk { .. } => {
                let (_, link, departs) = self.car_out()?;
                let loaded = &self.world.link(link)?.link;
                let own = Own::new(eye.at, eye.forward(), eye.fov, departs.car);
                let rider = Rider::aboard(&loaded.rail, &loaded.ride, departs.ride, own);
                return beside(eye, from, to, departs.car, self.car(link, &rider)?);
            }
        };
        let (from, to, turn) = match (from, to) {
            (Stage::Zone(_), Stage::Link(_)) => (door.room, door.car, door.turn.inverse()),
            (Stage::Link(_), Stage::Zone(_)) => (door.car, door.room, door.turn),
            _ => return None,
        };
        Some(Eye {
            at: to + turn * (eye.at - from),
            turn: (turn * eye.turn).normalize(),
            fov: eye.fov,
        })
    }

    /// The door that the car of `link`, where `rider` puts it, and a zone have in common.
    fn doorway(&self, link: usize, rider: &Rider, door: &DoorEnd) -> Option<Doorway> {
        let (at, turn) = self.car(link, rider)?;
        let (car, zone) = (&door.car_leaf, &door.zone_leaf);
        Some(Doorway {
            car: at + turn * car.sill,
            room: zone.sill,
            turn: (zone.rotation * (turn * car.rotation).inverse()).normalize(),
        })
    }
}

/// `eye` in the car `ride` of a ride or in the one at `room` in the room it leaves, which heads along `-Z`, in the other.
fn beside(eye: Eye, from: Stage, to: Stage, room: Vec3, (ride, heads): (Vec3, Quat)) -> Option<Eye> {
    Some(match (from, to) {
        (Stage::Zone(_), Stage::Link(_)) => {
            Eye { at: ride + heads * (eye.at - room), turn: heads * eye.turn, ..eye }
        }
        (Stage::Link(_), Stage::Zone(_)) => {
            let back = heads.inverse();
            Eye { at: room + back * (eye.at - ride), turn: back * eye.turn, ..eye }
        }
        _ => return None,
    })
}

/// The rigid move from the coordinates of a link into those of a zone that carries the car's door leaf onto
/// the zone's: both leaves then stand in the same place before the eye. It is told by the two sills and not as
/// a turn and a shift: most of a kilometre from the origin the shift would lose a third of a millimetre, and
/// the leaf is half a metre before the eye.
struct Doorway {
    /// The sill in the link and in the zone.
    car: Vec3,
    room: Vec3,
    /// From the one to the other.
    turn: Quat,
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
