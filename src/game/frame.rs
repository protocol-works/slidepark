//! Per-frame scene preparation: hiding tube screens, opening doors, running zone/link animation
//! hooks, updating the flashlight and puzzle props, and GPU warming.

use relic::prelude::*;

use crate::links::Rider;
use crate::links::seam::{End, SLEEVE};
use crate::look;
use crate::player;
use crate::render::FrameView;
use crate::world::World;
use crate::zone::yaw_forward;

use super::eye::{Eye, door_open};
use super::view::slot;
use super::{AISLE_SECONDS, ENCLOSED, Game, Mode, STEP_OUT_SECONDS, Stage};

impl Game {
    /// Shows and hides what depends on where the player is: the doors, and whatever stands in
    /// a tube the rider is inside.
    fn dress(&mut self) {
        let mode = self.mode;
        let count = self.zone_count();
        // What stands in a tube may stand in two (a zone's way in and way out cross): it is
        // hidden if either end wants it hidden, so wishes are gathered first.
        let mut screens = std::mem::take(&mut self.screens);
        screens.clear();
        let World { zones, links } = &mut self.world;
        let show = |scene: &mut Scene, node: NodeId, visible: bool| {
            if scene.graph().world_visible(node) != visible {
                scene.set_visible(node, visible);
            }
        };
        for (index, loaded) in links.iter_mut().enumerate() {
            let Some(loaded) = loaded else { continue };
            let next = (index + 1) % count;
            let riding = match mode {
                Mode::Ride { link, rider } if link == index => Some(rider.s),
                _ => None,
            };
            let entering = matches!(mode, Mode::Enter { zone, .. } if zone == index);
            let alighting = matches!(mode, Mode::Alight { zone, .. } if zone == next);
            match &loaded.ends.out {
                End::Tube(end) => {
                    if let Some(zone) = zones.get_mut(index).and_then(Option::as_mut) {
                        let scene = &mut zone.zone.scene;
                        let inside = riding.is_some_and(|s| s >= ENCLOSED && s < end.swap + 1.0);
                        for (node, _) in &end.zone_screens {
                            screens.push((Stage::Zone(index), *node, inside));
                        }
                        let wet = entering || riding.is_some_and(|s| s < end.swap + 1.0);
                        for node in &end.zone_water {
                            show(scene, *node, wet);
                        }
                    }
                    // Each comes back once it is behind the rider.
                    for (node, last) in &end.link_screens {
                        let inside = riding.is_some_and(|s| s > end.swap - 1.0 && s < last + 1.2);
                        screens.push((Stage::Link(index), *node, inside));
                    }
                }
                End::Door(door) => {
                    if let Some(zone) = zones.get_mut(index).and_then(Option::as_mut) {
                        door.zone_leaf.set(&mut zone.zone.scene, 0.0);
                    }
                    let open = match mode {
                        Mode::Settle { link, t } if link == index => {
                            door_open(t, AISLE_SECONDS * 0.6)
                        }
                        _ => 0.0,
                    };
                    door.car_leaf.set(&mut loaded.link.scene, open);
                }
                End::Open => {}
            }
            match &loaded.ends.into {
                End::Tube(end) => {
                    if let Some(zone) = zones.get_mut(next).and_then(Option::as_mut) {
                        let scene = &mut zone.zone.scene;
                        for (node, at) in &end.zone_screens {
                            let inside = riding.is_some_and(|s| s > end.swap - 1.0 && s < at + 1.2);
                            screens.push((Stage::Zone(next), *node, inside));
                        }
                        let wet = alighting || riding.is_some_and(|s| s > end.swap - 1.0);
                        for node in &end.zone_water {
                            show(scene, *node, wet);
                        }
                    }
                    // From where the tube closes over the rider, a little before the sleeve.
                    let inside =
                        riding.is_some_and(|s| s > end.span.0 - SLEEVE - 1.5 && s < end.swap + 1.0);
                    for (node, _) in &end.link_screens {
                        screens.push((Stage::Link(index), *node, inside));
                    }
                }
                End::Door(door) => {
                    if let Some(zone) = zones.get_mut(next).and_then(Option::as_mut) {
                        let open = match mode {
                            Mode::Alight { t, .. } if alighting => {
                                door_open(t, STEP_OUT_SECONDS * 0.75)
                            }
                            _ => 0.0,
                        };
                        door.zone_leaf.set(&mut zone.zone.scene, open);
                    }
                }
                End::Open => {}
            }
        }
        for &(stage, node, _) in &screens {
            let hidden = screens
                .iter()
                .any(|&(other, same, hide)| hide && other == stage && same == node);
            let scene = match stage {
                Stage::Zone(zone) => zones
                    .get_mut(zone)
                    .and_then(Option::as_mut)
                    .map(|z| &mut z.zone.scene),
                Stage::Link(link) => links
                    .get_mut(link)
                    .and_then(Option::as_mut)
                    .map(|l| &mut l.link.scene),
            };
            if let Some(scene) = scene {
                show(scene, node, !hidden);
            }
        }
        self.screens = screens;
    }

    /// Updates the scenes for drawing: animation hooks, the carriage, the doors, the
    /// flashlight. Call once per rendered frame, before [`Self::view`].
    pub fn prepare_frame(&mut self) {
        self.frame = self.frame.wrapping_add(1);
        let time = self.time;
        self.dress();
        // Both scenes of a change of scene keep the same clock, so that water which is in
        // both does not jump.
        for stage in [Some(self.stage()), self.other_side()]
            .into_iter()
            .flatten()
        {
            match stage {
                Stage::Zone(zone) => {
                    let (eye, dir) = (self.player.eye(), self.player.look_dir());
                    let walking = matches!(self.mode, Mode::Walk { .. }) && self.title.is_none();
                    let lit = self.flashlight_on && walking;
                    let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut)
                    else {
                        continue;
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
                    if let Some((_, logo)) = self.logo.as_ref().filter(|(at, _)| *at == zone) {
                        logo.write(&mut loaded.zone.scene, self.title.as_ref(), time);
                    }
                    // After the zone's own animation: items in hand, puzzle effects, the
                    // highlight.
                    self.play.write(zone, &mut self.world, walking);
                }
                Stage::Link(index) => {
                    let rider = match self.mode {
                        Mode::Ride { rider, .. } | Mode::Rise { rider, .. } => Some(rider),
                        _ => None,
                    };
                    let Some(loaded) = self.world.links.get_mut(index).and_then(Option::as_mut)
                    else {
                        continue;
                    };
                    let link = &mut loaded.link;
                    link.scene.time = time;
                    if let Some(animate) = &mut link.animate {
                        animate(&mut link.scene, time);
                    }
                    if let Some(car) = link.carriage {
                        let rider = rider.unwrap_or_else(|| Rider::new(&link.ride));
                        let (position, rotation) = rider.carriage_transform(&link.rail);
                        if let Some(transform) = link.scene.transform_mut(car) {
                            transform.position = position;
                            transform.rotation = rotation;
                        }
                    }
                }
            }
        }
    }

    /// Shows `draw` every loaded scene from a spread of points of view: around the places a
    /// player stands in each zone and along each ride. Drawing them once at load time puts
    /// every texture, mesh and pipeline on the GPU, so that nothing is uploaded or compiled
    /// in the middle of the game, least of all at a change of scene.
    #[allow(
        dead_code,
        reason = "the Rune window does not warm scenes yet: it draws through the bridge's single viewport"
    )]
    pub fn warm(&mut self, aspect: f32, mut draw: impl FnMut(&FrameView<'_>)) {
        use std::f32::consts::{FRAC_PI_2, PI};
        let turns = [0.0_f32, FRAC_PI_2, PI, PI + FRAC_PI_2];
        for (index, loaded) in self.world.zones.iter().enumerate() {
            let Some(loaded) = loaded else { continue };
            let zone = &loaded.zone;
            let mouth = zone.exit.mouth - zone.exit.direction * 2.0;
            let places = [
                zone.spawn.position + Vec3::Y * player::EYE_HEIGHT,
                zone.arrival.position + Vec3::Y * player::EYE_HEIGHT,
                Vec3::new(mouth.x, zone.exit.trigger_center.y + 1.0, mouth.z),
            ];
            for (at, turn) in places.iter().flat_map(|at| turns.map(|turn| (*at, turn))) {
                let eye = Eye::looking(at, yaw_forward(turn), Vec3::Y, 1.5);
                draw(&FrameView {
                    scene: &zone.scene,
                    camera: eye.camera(aspect),
                    post: look::for_frame(zone.post, 1.0, 0),
                    slot: slot(Stage::Zone(index)),
                    next: None,
                    cut: 0,
                });
            }
        }
        for (index, loaded) in self.world.links.iter_mut().enumerate() {
            let Some(loaded) = loaded else { continue };
            let link = &mut loaded.link;
            const STATIONS: usize = 24;
            for station in 0..STATIONS {
                let mut rider = Rider::new(&link.ride);
                rider.s = link.rail.length() * station as f32 / (STATIONS - 1) as f32;
                if let Some(car) = link.carriage {
                    let (position, rotation) = rider.carriage_transform(&link.rail);
                    if let Some(transform) = link.scene.transform_mut(car) {
                        transform.position = position;
                        transform.rotation = rotation;
                    }
                }
                let mut eye = Eye::of(&rider.camera(&link.rail, &link.ride, aspect));
                eye.fov = 1.5;
                // Forwards along the ride, and back the way it came.
                for turn in [Quat::IDENTITY, Quat::from_rotation_y(PI)] {
                    let eye = Eye {
                        turn: turn * eye.turn,
                        ..eye
                    };
                    draw(&FrameView {
                        scene: &link.scene,
                        camera: eye.camera(aspect),
                        post: look::for_frame(link.post, 1.0, 0),
                        slot: slot(Stage::Link(index)),
                        next: None,
                        cut: 0,
                    });
                }
            }
        }
    }
}
