//! Active stage, camera computation, seam look blending, and [`FrameView`] construction.

use relic::prelude::*;

use crate::links::Rider;
use crate::links::door::Leaf;
use crate::links::join::Placement;
use crate::look;
use crate::player;
use crate::render::FrameView;
use crate::title;

use super::eye::{Eye, ease, hermite, paced, soft_floor, through};
use super::{AISLE_SECONDS, DOOR_PACE, Game, Mode, Stage};

impl Game {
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
