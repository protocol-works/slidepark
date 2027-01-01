//! Per-frame scene preparation: hiding tube screens, opening doors, running zone/link animation
//! hooks, updating the flashlight and puzzle props, and GPU warming.

use relic::prelude::*;

use crate::links::seam::{End, Opening, SLEEVE};
use crate::links::{LINKS, Rider};
use crate::look;
use crate::player;
use crate::render::FrameView;
use crate::world::World;
use crate::zone::yaw_forward;
use crate::zones::GREENHOUSE;

use super::eye::{Eye, door_open, ease};
use super::view::slot;
use super::{AISLE_SECONDS, ENCLOSED, Game, Mode, STEP_OUT_SECONDS, Stage};

impl Game {
    /// Shows and hides what depends on where the player is: the doors, and whatever stands in
    /// a tube the rider is inside.
    fn dress(&mut self) {
        let mode = self.mode;
        // What stands in a tube may stand in two (a zone's way in and way out cross): it is
        // hidden if either end wants it hidden, so wishes are gathered first.
        let mut screens = std::mem::take(&mut self.screens);
        screens.clear();
        let mut pools = std::mem::take(&mut self.pools);
        pools.clear();
        let World {
            zones,
            links,
            linings,
        } = &mut self.world;
        let show = |scene: &mut Scene, node: NodeId, visible: bool| {
            if scene.graph().world_visible(node) != visible {
                scene.set_visible(node, visible);
            }
        };
        // The ride in progress, with the way out it was taken from.
        let (current, taken) = match mode {
            Mode::Enter { link, exit, .. } | Mode::Ride { link, exit, .. } => (Some(link), exit),
            Mode::Settle { link, .. } | Mode::Rise { link, .. } | Mode::Alight { link, .. } => {
                (Some(link), 0)
            }
            Mode::Walk { .. } => (None, 0),
        };
        // Rides that look different behind the same opening each have a lining there: the one
        // shown is that of the ride being taken, else of the ride the way out leads to, or the
        // ride that arrived last.
        for lining in linings.iter() {
            let here = |link: &usize| match lining.opening {
                Opening::Out(_) => LINKS[*link].from == lining.zone,
                Opening::In => LINKS[*link].to == lining.zone,
            };
            let ride = current.filter(here).or_else(|| match lining.opening {
                Opening::Out(exit) => self.route.leads(lining.zone, exit),
                Opening::In => self.came_by.get(lining.zone).copied().flatten(),
            });
            // Until a ride has arrived, the first lining built is the one shown.
            let first = lining.links.first()
                == LINKS
                    .iter()
                    .position(|l| match lining.opening {
                        Opening::Out(_) => l.from == lining.zone,
                        Opening::In => l.to == lining.zone,
                    })
                    .as_ref();
            let visible = ride.map_or(first, |link| lining.links.contains(&link));
            if let Some(zone) = zones.get_mut(lining.zone).and_then(Option::as_mut) {
                for node in &lining.walls {
                    show(&mut zone.zone.scene, *node, visible);
                }
            }
        }
        for (index, loaded) in links.iter_mut().enumerate() {
            let Some(loaded) = loaded else { continue };
            let (from, next) = (LINKS[index].from, LINKS[index].to);
            let riding = match mode {
                Mode::Ride { link, rider, .. } if link == index => Some(rider.s),
                _ => None,
            };
            let entering = matches!(mode, Mode::Enter { link, .. } if link == index);
            let alighting = matches!(mode, Mode::Alight { link, .. } if link == index);
            match &loaded.ends.out {
                End::Tube(end) => {
                    if zones.get(from).is_some_and(Option::is_some) {
                        let inside = riding.is_some_and(|s| s >= ENCLOSED && s < end.swap + 1.0);
                        let wet = entering || riding.is_some_and(|s| s < end.swap + 1.0);
                        for (exit, mouth) in end.mouths.iter().enumerate() {
                            for (node, _) in &mouth.screens {
                                screens.push((Stage::Zone(from), *node, inside && exit == taken));
                            }
                            for node in &mouth.water {
                                pools.push((from, *node, wet && exit == taken));
                            }
                        }
                    }
                    // Each comes back once it is behind the rider.
                    for (node, last) in &end.link_screens {
                        let inside = riding.is_some_and(|s| s > end.swap - 1.0 && s < last + 1.2);
                        screens.push((Stage::Link(index), *node, inside));
                    }
                    let (lining, (first, last)) = &end.link_lining;
                    let unseen = riding.is_some_and(|s| s < *first || s > *last);
                    for node in lining {
                        screens.push((Stage::Link(index), *node, unseen));
                    }
                }
                End::Door(door) => {
                    if let Some(zone) = zones.get_mut(from).and_then(Option::as_mut) {
                        door.zone_leaf.set(&mut zone.zone.scene, 0.0);
                    }
                    let open = match mode {
                        Mode::Settle { link, t } if link == index => {
                            door_open(t, AISLE_SECONDS * 0.6)
                        }
                        // Somebody who was in the car already never saw it shut.
                        Mode::Ride { link, rider, .. } if link == index => {
                            rider.own().map_or(0.0, |own| 1.0 - ease((own.since() - 2.0) / 3.0))
                        }
                        _ => 0.0,
                    };
                    door.car_leaf.set(&mut loaded.link.scene, open);
                }
                End::Open | End::Gap(_) => {}
            }
            match &loaded.ends.into {
                End::Tube(end) => {
                    if zones.get(next).is_some_and(Option::is_some) {
                        let wet = alighting || riding.is_some_and(|s| s > end.swap - 1.0);
                        for mouth in &end.mouths {
                            for (node, at) in &mouth.screens {
                                let inside =
                                    riding.is_some_and(|s| s > end.swap - 1.0 && s < at + 1.2);
                                screens.push((Stage::Zone(next), *node, inside));
                            }
                            for node in &mouth.water {
                                pools.push((next, *node, wet));
                            }
                        }
                    }
                    // From where the tube closes over the rider, a little before the sleeve.
                    let inside =
                        riding.is_some_and(|s| s > end.span.0 - SLEEVE - 1.5 && s < end.swap + 1.0);
                    for (node, _) in &end.link_screens {
                        screens.push((Stage::Link(index), *node, inside));
                    }
                    let (lining, (first, last)) = &end.link_lining;
                    let unseen = riding.is_some_and(|s| s < *first || s > *last);
                    for node in lining {
                        screens.push((Stage::Link(index), *node, unseen));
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
                End::Open | End::Gap(_) => {}
            }
        }
        // Every ride from the hall brings the parts of all its mouths: look each up among the few
        // that are hidden, not among all the others.
        self.hiding.clear();
        self.hiding.extend(
            (screens.iter().filter(|(.., hide)| *hide)).map(|&(stage, node, _)| (stage, node)),
        );
        for &(stage, node, _) in &screens {
            let hidden = self.hiding.contains(&(stage, node));
            match stage {
                Stage::Zone(zone) => {
                    if let Some(loaded) = zones.get_mut(zone).and_then(Option::as_mut)
                        // Whether one the goggles change comes back is for its effect to say.
                        && (hidden || !loaded.zone.gameplay.shows(node))
                    {
                        show(&mut loaded.zone.scene, node, !hidden);
                    }
                }
                Stage::Link(link) => {
                    if let Some(loaded) = links.get_mut(link).and_then(Option::as_mut) {
                        show(&mut loaded.link.scene, node, !hidden);
                    }
                }
            }
        }
        // Rides that share a lining share its water: it is shown if any of them wants it.
        for &(zone, node, _) in &pools {
            let wet = pools
                .iter()
                .any(|&(other, same, wet)| wet && other == zone && same == node);
            if let Some(loaded) = zones.get_mut(zone).and_then(Option::as_mut) {
                show(&mut loaded.zone.scene, node, wet);
            }
        }
        self.screens = screens;
        self.pools = pools;
    }

    /// Updates the scenes for drawing: animation hooks, the carriage, the doors, the
    /// flashlight. Call once per rendered frame, before [`Self::view`].
    pub fn prepare_frame(&mut self) {
        self.recall();
        self.frame = self.frame.wrapping_add(1);
        let time = self.time;
        let since = time - std::mem::replace(&mut self.wade.1, time);
        self.dress();
        // Both scenes of a change of scene keep the same clock, so that water which is in
        // both does not jump.
        let here = self.stage();
        for stage in [Some(here), self.other_side()]
            .into_iter()
            .flatten()
        {
            self.roll_film(stage);
            match stage {
                Stage::Zone(zone) => {
                    let (eye, dir) = (self.player.eye(), self.player.look_dir());
                    let up = self.player.up();
                    let walking = matches!(self.mode, Mode::Walk { .. }) && self.title.is_none();
                    let lit = self.flashlight_on && walking;
                    let Some(loaded) = self.world.zones.get_mut(zone).and_then(Option::as_mut)
                    else {
                        continue;
                    };
                    loaded.zone.scene.time = time;
                    if let (GREENHOUSE, Some(cue)) = (zone, self.cue) {
                        self.ending.write(&mut loaded.zone.scene, cue);
                    }
                    if let Some(animate) = &mut loaded.zone.animate {
                        animate(&mut loaded.zone.scene, time);
                    }
                    if walking && stage == here {
                        let feet = self.player.feet;
                        self.wade.0.step(&mut loaded.zone.scene, feet, since);
                    }
                    for portal in &loaded.zone.portals {
                        portal.look(&mut loaded.zone.scene, eye, dir);
                    }
                    let right = dir.cross(up).normalize_or(Vec3::X);
                    if let Some(light) = loaded
                        .zone
                        .scene
                        .spot_lights_mut()
                        .get_mut(loaded.flashlight)
                    {
                        if let Some(ov) = self.flashlight_override {
                            let active = ov.on && walking;
                            light.position = ov.position;
                            light.direction = ov.direction.normalize_or(Vec3::NEG_Z);
                            light.intensity = if active { 7.5 } else { 0.0 };
                            light.cast_shadow = active && ov.cast_shadow;
                        } else {
                            light.position = eye + right * 0.18 - up * 0.16 + dir * 0.1;
                            light.direction = dir;
                            light.intensity = if lit { 7.0 } else { 0.0 };
                            light.cast_shadow = lit;
                        }
                    }
                    if let Some((_, logo)) = self.logo.as_ref().filter(|(at, _)| *at == zone) {
                        logo.write(&mut loaded.zone.scene, self.title.as_ref(), time);
                    }
                    if let Some(screen) = self.tubes.get(zone).copied().flatten() {
                        let exposure = loaded.zone.post.exposure;
                        let scene = &mut loaded.zone.scene;
                        self.goggles.draw(scene, screen, (eye, dir), exposure);
                    }
                    // After the zone's own animation: items in hand, puzzle effects, the
                    // highlight.
                    let hiding = &self.hiding;
                    let hidden = |node| hiding.contains(&(Stage::Zone(zone), node));
                    self.play.write(zone, &mut self.world, walking, hidden);
                }
                Stage::Link(index) => self.move_on(index),
            }
        }
        self.lend();
        self.peek();
    }

    /// Brings the ride `index` to where it is now: at its beginning, as long as nobody is on it.
    pub(super) fn move_on(&mut self, index: usize) {
        let rider = match self.mode {
            Mode::Ride { rider, .. } | Mode::Rise { rider, .. } => Some(rider),
            _ => None,
        };
        let time = self.time;
        let Some(loaded) = self.world.links.get_mut(index).and_then(Option::as_mut) else {
            return;
        };
        let link = &mut loaded.link;
        link.scene.time = time;
        if let (None, true, Some(cord)) = (rider, loaded.ends.out.is_gap(), &link.cord) {
            // What is seen through the opening is the ride as it will begin, and not as the last one ended.
            cord.ride(0.0, false);
        }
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
            let before_mouths = zone.exits.iter().map(|exit| {
                let mouth = exit.mouth - exit.direction * 2.0;
                Vec3::new(mouth.x, exit.trigger_center.y + 1.0, mouth.z)
            });
            let places = [
                zone.spawn.position + Vec3::Y * player::EYE_HEIGHT,
                zone.arrival.position + Vec3::Y * player::EYE_HEIGHT,
            ]
            .into_iter()
            .chain(before_mouths);
            for (at, turn) in places.flat_map(|at| turns.map(|turn| (at, turn))) {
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
