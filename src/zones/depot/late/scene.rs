//! The scene of the last evening: everything the [`Night`] moves is drawn from here.

use relic::prelude::*;

use super::apart::{Apart, cut::under_one};
use super::board::{Gate, bracket, other_gates, papers};
use super::super::{TRACKS, TRAM_Z, WRECK_Z, tram};
use super::queue::{CONDUCTOR, DOOR_Z, LISTENER, OUTFITS};
use super::blind::Blinds;
use super::bloom::{Blooms, dusk};
use super::bunting::Bunting;
use super::dust::Dust;
use super::lid::Lid;
use super::loose::Loose;
use super::fresh::{self, Fresh};
use super::rails::{self, Rails};
use super::state::{Head, LIFT, Late, Night, ease, flags};
use super::sparing::Sparing;
use super::steps::{self, Steps};
use super::office::{Clock, ledgers};
use super::play::Paper;
use super::{Kit, Today, booth, lost, sky, stage, worn};
use crate::interact::film::Year;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::interact::things;
use crate::shared::Shared;
use crate::zones::guests::Act;
use crate::zones::guests::summer::Holiday;

/// Everything that moves.
pub struct Show {
    people: Holiday,
    gate: Gate,
    rails: Rails,
    loose: Loose,
    /// The flags that turn into petals, and those that hang there until then.
    bunting: Bunting,
    strings: NodeId,
    steps: Steps,
    /// The car, whose meshes were all built in place, and its bracket.
    car: Vec<NodeId>,
    lid: Lid,
    blinds: Blinds,
    bracket: Vec<NodeId>,
    walkman: [NodeId; 3],
    watch: NodeId,
    lamp: NodeId,
    string: NodeId,
    /// The strip of pictures in the hand, and before the eye.
    strips: [NodeId; 2],
    clock: Clock,
    /// What glows round the rails and far out in the sky.
    blooms: Shared<Blooms>,
    /// The wall with the doorways and the roof, which go, and what hangs there instead.
    apart: Shared<Apart>,
    /// The hole in the evening, what stands in the windows, the shadow under the car, what the
    /// summer has left on the floor, and the stars that have come in.
    night: NodeId,
    /// The night over the valley.
    over: NodeId,
    windows: NodeId,
    under: NodeId,
    marks: NodeId,
    stars: NodeId,
    dust: Dust,
    /// What of the shed of today is not there in 1988, under one node.
    today: NodeId,
    valley: Vec<NodeId>,
    /// The hill with all that is on it, which sinks away in the night, and how far it had sunk when it was last drawn.
    land: Vec<NodeId>,
    sunk: Shared<f32>,
    /// What has a light of its own by day, and what the yard is paved with.
    pale: Vec<NodeId>,
    yard: Vec<NodeId>,
    /// What one stands on, which keeps less of the light than the walls do.
    floor: Vec<NodeId>,
    /// The car that is a wreck today.
    wreck: Vec<NodeId>,
    /// What the rest of it is made of then.
    fresh: Fresh,
    /// The light of the shed as it was built, which fades as the night comes in.
    light: Shared<Option<Light>>,
    /// The two lamps under the roof of the car.
    saloon: [usize; 2],
    /// How high the car was when it was last drawn, and whether there was anybody.
    lifted: Shared<f32>,
    crowded: Shared<bool>,
    /// Whether there is a sun that would throw their shadows.
    shaded: Shared<bool>,
    sparing: Sparing,
}

/// Builds all of it, and says which of it is there when.
pub fn build(scene: &mut Scene, kit: &Kit, then: Today, (strip, radio): (NodeId, [NodeId; 2]), effects: &mut Vec<Effect>) -> Show {
    // The chair, the canvas and what stands before it cast shadows; the rest is too small to be missed.
    let wreck = of_the_wreck(scene);
    let lid = Lid::new(scene, &then.lid);
    let first = scene.meshes().len();
    let fresh = Fresh::new(scene, &kit.coats);
    let mut show = |flag: u32, nodes: &[NodeId]| {
        let shown = |node: &NodeId| Effect::new(Trigger::Flag(flag), 0.0, EffectKind::Show(*node));
        effects.extend(nodes.iter().map(shown));
    };
    let [shelf, dust] = lost::shelf(scene, kit);
    show(flags::LATE, &[shelf]);
    show(flags::SUMMER, &[lid.eave]);
    show(flags::LATE, &lost::lamp(scene, kit));
    show(flags::TODAY, &[dust, lost::lit(scene, kit), lost::wreck_lamp(scene, kit, then.wreck)]);
    show(flags::LATE, &[ledgers(scene, kit)]);
    let clock = Clock::new(scene, kit);
    show(flags::SUMMER, &clock.nodes);
    let eyed = booth::before_the_eye(scene, kit);
    let bracket = bracket(scene, kit);
    show(flags::LATE, &bracket);
    let gate = Gate::new(scene, kit);
    let blinds = Blinds::new(scene, kit);
    show(flags::SUMMER, &[blinds.cases]);
    let others = other_gates(scene, kit);
    show(flags::RISEN, &others);
    show(flags::LATE, &[gate.lattice, gate.board]);
    show(flags::SHED, &[papers(scene, kit)]);
    let (studio, string) = stage::studio(scene, kit);
    show(flags::SET, &studio);
    show(flags::HANGS, &[string]);
    let rails = Rails::new(scene, kit);
    show(flags::RISEN, &rails.nodes());
    let loose = Loose::new(scene, kit, &then.drums.0, radio);
    show(flags::SUMMER, &loose.nodes());
    let bunting = Bunting::new(scene);
    show(flags::RISEN, &[bunting.node()]);
    // Those of the first lap hang there until then.
    let strings = (scene.graph().iter())
        .filter(|(_, node)| node.name == "bunting-flags")
        .map(|(id, _)| id)
        .collect();
    let groups = then.built.groups;
    under_one(scene, groups.strings, strings);
    let today = (then.panes.into_iter()).chain(then.leaves).chain(then.drums.1).collect();
    under_one(scene, groups.today, today);
    let below = steps::below(scene, kit);
    show(flags::SUMMER, &below);
    let steps = Steps::new(scene, kit);
    show(flags::RISEN, &steps.nodes());
    let half = Vec2::new(rails::OPEN - 0.12, tram::HALF_LEN + 0.7);
    let under = sky::under(scene, rails::UNDER, half);
    let stars = sky::stars(scene);
    let over = sky::over(scene);
    show(flags::RISEN, &[under, stars, over]);
    let windows = sky::windows(scene, &kit.windows);
    show(flags::SUMMER, &[windows]);
    show(flags::SUMMER, &fresh::whole(scene, kit, then.wreck));
    show(flags::SUMMER, &booth::high_chair(scene, kit));
    let shade = sky::shade(scene);
    let marks = sky::marks(scene);
    show(flags::SUMMER, &[shade, marks]);
    let lamp = booth::lamp(scene);
    let walkman = worn::walkman(scene, kit);
    let watch = worn::watch(scene, kit);
    show(flags::SUMMER, &[lamp]);
    for node in walkman.into_iter().chain([watch, eyed]) {
        scene.set_visible(node, false);
    }
    // Lights: the lamp on the shelf, those under the roof, and what of the neon falls in at the doors.
    let mut light = |flag: u32, seconds: f32, at: Vec3, (colour, bright, far): (u32, f32, f32)| {
        let index = scene.add_point_light(PointLight::new(at, colour, 0.0, far));
        let on = EffectKind::PointLight {
            index,
            from: 0.0,
            to: bright,
        };
        effects.push(Effect::new(Trigger::Flag(flag), seconds, on));
    };
    light(flags::LATE, 0.0, lost::BULB, lost::GLOW);
    for bulb in kit.bulbs {
        light(flags::TODAY, 0.0, bulb - Vec3::Y * 0.1, lost::BURNS);
    }
    // The lamps of the car shine out of its windows, and down on the ground below it.
    for (at, glow) in AGLOW {
        light(flags::RISEN, 6.0, at, glow);
    }
    // The cap hangs over a lamp that has never quite gone out.
    light(flags::TODAY, 0.0, lost::homes()[2].position + lost::BY_THE_CAP, lost::SMOULDERS);
    let saloon = SALOON.map(|(at, (colour, _, far))| scene.add_point_light(PointLight::new(at, colour, 0.0, far)));
    let big = ["high-chair", "film-sky", "film-camera"];
    let small: Vec<NodeId> = (scene.meshes().iter().skip(first))
        .map(|mesh| mesh.node)
        .filter(|node| {
            let named = scene.graph().node(*node).map(|node| node.name.to_string());
            named.is_none_or(|name| !big.contains(&name.as_str()))
        })
        .collect();
    for node in small {
        things::tiny(scene, node);
    }
    let floor = then.built.floor.clone();
    let apart = Apart::new(scene, then.built, &kit.coats.shed, &kit.vision);
    Show {
        wreck,
        floor: floor.into_iter().chain(apart.floor()).collect(),
        apart: Shared::new(apart),
        people: Holiday::new(scene, &OUTFITS),
        gate,
        rails,
        loose,
        bunting,
        strings: groups.strings,
        steps,
        car: then.car.into_iter().chain(below).chain(others).chain(lid.nodes()).chain([blinds.cases]).collect(),
        lid,
        blinds,
        bracket,
        walkman,
        watch,
        lamp,
        string,
        strips: [strip, eyed],
        clock,
        blooms: Shared::new(Blooms::new(scene, &kit.vision, &kit.windows)),
        night: sky::night(scene),
        windows,
        under,
        marks,
        stars,
        over,
        today: groups.today,
        valley: then.valley,
        land: then.land.into_iter().chain([shade]).collect(),
        sunk: Shared::new(0.0),
        pale: then.pale,
        yard: then.yard,
        dust: Dust::new(scene, kit),
        fresh,
        light: Shared::new(None),
        saloon,
        lifted: Shared::new(0.0),
        crowded: Shared::new(false),
        shaded: Shared::new(true),
        sparing: Sparing::new(scene),
    }
}

/// The meshes the wreck is of.
fn of_the_wreck(scene: &Scene) -> Vec<NodeId> {
    let half = Vec3::new(1.6, 4.5, tram::HALF_LEN + 0.6);
    let inside = |at: [f32; 3]| {
        let off = Vec3::from(at) - Vec3::new(TRACKS[0], 0.0, WRECK_Z);
        off.abs().cmple(half).all()
    };
    (scene.meshes().iter())
        .filter(|mesh| mesh.lightmap.is_some())
        .filter(|mesh| {
            let shape = mesh.geometry.to_mesh_data();
            // It has settled on one side, and a few splinters of it lie about.
            let there = shape.vertices.iter().filter(|vertex| inside(vertex.pos)).count();
            there > 0 && there * 10 >= shape.vertices.len() * 9
        })
        .map(|mesh| mesh.node)
        .collect()
}

/// The lamps under the roof of the car when it hangs in the air.
const SALOON: [(Vec3, (u32, f32, f32)); 2] = [
    (Vec3::new(TRACKS[1] - 0.2, 3.45, TRAM_Z + 3.6), (0xffb866, 0.95, 7.0)),
    (Vec3::new(TRACKS[1] - 0.2, 3.45, TRAM_Z - 2.6), (0xffb866, 0.85, 7.0)),
];

/// What of their light falls out at the door and through the window at the front.
const AGLOW: [(Vec3, (u32, f32, f32)); 2] = [
    (Vec3::new(TRACKS[1] - 1.7, 2.1, DOOR_Z), (0xffc27a, 0.9, 5.0)),
    // Out of its front window, on the shoulders and the cap of whoever stands before it.
    (Vec3::new(1.42, 2.55, -7.05), (0xffb25c, 0.4, 1.55)),
];

/// When the last of the sun is gone, in seconds after the car let go.
const SUNSET: f32 = 1.9;
/// When the hill begins to sink, in seconds after the car let go, how long it takes, and how deep it goes.
const SINKS: (f32, f32, f32) = (4.8, 11.0, 95.0);
/// How bright the painted valley is in the evening.
const VALLEY: f32 = 1.05;

/// The light of the shed: what there is of it, and what lets it in.
struct Light {
    sun: f32,
    /// Its colour.
    gold: [f32; 3],
    fill: f32,
    sky: f32,
    volume: f32,
    haze: [f32; 3],
    beyond: f32,
    /// How bright the light is that was baked for each mesh, how much of it stays, and whether it is of the car.
    baked: Vec<(NodeId, f32, f32, bool)>,
    /// What glows by itself.
    pale: Vec<(NodeId, f32)>,
    /// The glass of its lamps, and how bright that is.
    globes: Vec<(NodeId, f32)>,
    /// The lamps the first lap lights in the car, where they are, and their colour.
    lamps: Vec<(usize, Vec3, [f32; 3])>,
    /// How much of the sun there was when it was last set, how far the rest had faded, and how far somebody was in the car.
    faded: [f32; 3],
}

/// How far an eye at `eye` is in the car, `0.0..=1.0`, when that hangs `lift` high: in there one looks out of the
/// light of seven lamps, and sees them as one does who has got used to them.
fn within(eye: Vec3, lift: f32) -> f32 {
    let half = Vec3::new(tram::HALF_WID, 1.3, tram::HALF_LEN);
    let off = (eye - Vec3::new(TRACKS[1], lift + 2.1, TRAM_Z)).abs() - half;
    1.0 - ease((off.max_element() + 0.25) / 0.7)
}

impl Light {
    /// The lamps in the car hang in it, however high that is.
    fn carry(&self, scene: &mut Scene, lift: f32, aboard: f32) {
        for &(i, at, colour) in &self.lamps {
            if let Some(lamp) = scene.point_lights_mut().get_mut(i) {
                lamp.position = at + Vec3::Y * lift;
                // How bright they are is the first lap's to say.
                lamp.color = colour.map(|c| c * (1.0 - 0.87 * aboard));
            }
        }
    }

    fn of(scene: &Scene, pale: &[NodeId], [yard, floor, wreck]: [&[NodeId]; 3], car: &[NodeId]) -> Self {
        let stays = |node: &NodeId| match node {
            node if yard.contains(node) => 0.03,
            node if floor.contains(node) => 0.045,
            // Its long side is all there is on the left, and it is far from any lamp.
            node if wreck.contains(node) => 0.38,
            _ => 0.20,
        };
        Self {
            sun: scene.directional_light.intensity,
            gold: scene.directional_light.color,
            fill: scene.studio_fill_intensity,
            sky: scene.environment_intensity,
            volume: (scene.irradiance_volume.as_ref()).map_or(1.0, |volume| volume.intensity),
            haze: scene.fog.map_or([0.0; 3], |fog| fog.color),
            beyond: (scene.environment.as_ref()).map_or(1.0, |sky| sky.background_intensity),
            baked: (scene.meshes().iter())
                .filter_map(|mesh| Some((mesh.node, mesh.lightmap?.intensity, stays(&mesh.node), car.contains(&mesh.node))))
                .collect(),
            pale: (scene.meshes().iter())
                .filter(|mesh| pale.contains(&mesh.node))
                .map(|mesh| (mesh.node, mesh.material.emissive))
                .collect(),
            globes: (scene.meshes().iter())
                .filter(|mesh| car.contains(&mesh.node) && mesh.material.emissive > 2.0)
                .map(|mesh| (mesh.node, mesh.material.emissive))
                .collect(),
            lamps: (scene.point_lights().iter().enumerate())
                .filter(|(_, lamp)| {
                    let off = (lamp.position - Vec3::new(TRACKS[1], 2.45, TRAM_Z)).abs();
                    off.x < 0.01 && off.y < 0.01 && off.z < tram::HALF_LEN
                })
                .map(|(i, lamp)| (i, lamp.position, lamp.color))
                .collect(),
            faded: [1.0, 0.0, 0.0],
        }
    }

    /// Lets the night in: what is left is a little of what the walls remember, and the lamps.
    /// Whoever is `aboard` looks out of the bright car, `0.0..=1.0`.
    /// On `film` the beams of the sun are as white as everything else.
    fn fade(&mut self, scene: &mut Scene, [sun, dark, aboard]: [f32; 3], film: bool) {
        scene.directional_light.color = if film { [self.gold.iter().sum::<f32>() / 3.0; 3] } else { self.gold };
        if self.faded == [sun, dark, aboard] {
            return;
        }
        self.faded = [sun, dark, aboard];
        let keeps = |share: f32| 1.0 - (1.0 - share) * dark;
        scene.directional_light.intensity = self.sun * sun;
        // What is in the dark round somebody in the car is dark for them: only the lamps and the glass light it.
        let within = 1.0 - 0.62 * aboard * dark;
        scene.studio_fill_intensity = self.fill * keeps(0.20) * within;
        scene.environment_intensity = self.sky * keeps(0.22) * within;
        if let Some(sky) = &mut scene.environment {
            sky.background_intensity = self.beyond * keeps(0.015);
        }
        if let Some(fog) = &mut scene.fog {
            // The haze over the hill turns to night too.
            let night = [0.020, 0.012, 0.048];
            for ((now, own), night) in fog.color.iter_mut().zip(self.haze).zip(night) {
                *now = own + (night - own) * dark;
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.volume * keeps(0.20) * (1.0 - 0.55 * aboard);
        }
        for &(node, own) in &self.pale {
            if let Some(material) = scene.material_mut(node) {
                material.emissive = own * keeps(0.02);
            }
        }
        for &(node, own) in &self.globes {
            if let Some(material) = scene.material_mut(node) {
                material.emissive = own * (1.0 - 0.80 * aboard * dark);
            }
        }
        for &(node, own, stays, car) in &self.baked {
            let used = if car { 1.0 - 0.84 * aboard } else { 1.0 };
            if let Some(map) = scene.mesh_mut(node).and_then(|mesh| mesh.lightmap.as_mut()) {
                map.intensity = own * keeps(stays) * used;
            }
        }
    }
}

impl Show {
    /// The leaf of the door on the platform that leads to the ride, once there is one.
    fn door(&self, scene: &Scene) -> Option<NodeId> {
        let near = |at: Vec3| (at - Vec3::new(TRACKS[1], at.y, TRAM_Z)).abs().max_element() < 6.0;
        scene
            .graph()
            .iter()
            .find(|(_, node)| {
                node.parent.is_none() && node.name == "door-leaf" && near(node.transform.position)
            })
            .map(|(id, _)| id)
    }

    /// Draws the evening as it is now.
    pub fn draw(&self, scene: &mut Scene, late: &Late) {
        let night = late.night();
        let summer = night.filter(|(_, year)| *year == Year::Then);
        self.fresh.wear(scene, summer.is_some());
        self.sparing.draw(scene, summer.is_some());
        let rose = summer.map(|(night, _)| (night.risen(), night.tear()));
        self.apart.borrow_mut().draw(scene, rose, night.map_or(0.0, |(night, _)| night.time));
        if let Some((night, _)) = summer {
            self.crowded.replace(true);
            self.people(scene, night);
            self.clock.draw(scene, night.time);
            let t = night.risen();
            self.rails.draw(scene, night.tear(), t);
            self.loose.draw(scene, t);
            if t > 0.0 {
                self.bunting.draw(scene, t);
            }
            self.steps.draw(scene, night.steps);
            self.lid.draw(scene, t);
            self.blinds.draw(scene, t, night.lift());
            // The sky opens, and what glows grows out of it towards the shed.
            let opens = ease((t - 1.0) / 9.0);
            scene.set_visible(self.night, opens > 0.0);
            sky::set(scene, self.night, opens, night.time);
            sky::set(scene, self.windows, dusk(t), night.time);
            sky::fill(scene, self.windows, super::tunnel::filled(t));
            sky::set(scene, self.over, dusk(t), night.time);
            sky::set(scene, self.under, night.lift() / LIFT, night.time);
            sky::set(scene, self.marks, dusk(t), night.time);
            sky::drift(scene, self.stars, t, night.eye);
            self.dust.draw(scene, night.time, dusk(t));
            self.blooms.borrow_mut().draw(scene, t, night.time, night.lift());
            if let Some(material) = scene.material_mut(self.lamp) {
                material.emissive = 0.9 + 4.6 * night.booth.glow();
            }
        } else if self.crowded.replace(false) {
            self.people.draw(scene, |_| None);
            self.blooms.borrow().hide(scene);
            self.lid.draw(scene, 0.0);
            self.blinds.draw(scene, 0.0, 0.0);
            self.dust.hide(scene);
            scene.set_visible(self.night, false);
            for node in self.walkman.into_iter().chain([self.watch]) {
                scene.set_visible(node, false);
            }
        }
        if let Some((night, _)) = night {
            self.strip(scene, night);
        }
        let sun = summer.map_or(1.0, |(night, _)| 1.0 - ease(night.risen() / SUNSET));
        let dark = summer.map_or(0.0, |(night, _)| dusk(night.risen()));
        let aboard = summer.map_or(0.0, |(night, _)| within(night.eye, night.lift()));
        let mut light = self.light.borrow_mut();
        let light = light.get_or_insert_with(|| Light::of(scene, &self.pale, [&self.yard, &self.floor, &self.wreck], &self.car));
        light.fade(scene, [sun, dark, aboard], night.is_some_and(|(_, year)| year == Year::Film));
        light.carry(scene, summer.map_or(0.0, |(night, _)| night.lift()), aboard);
        let burn = summer.map_or(0.0, |(night, _)| ease(night.risen() / 6.0)) * (1.0 - 0.94 * aboard);
        for (lamp, (_, (_, bright, _))) in self.saloon.into_iter().zip(SALOON) {
            if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
                light.intensity = bright * burn;
            }
        }
        for node in &self.valley {
            if let Some(paint) = scene.material_mut(*node) {
                paint.color = [1.0 - 0.996 * dark; 3];
                paint.emissive = VALLEY * (1.0 - 0.996 * dark);
            }
        }
        let sinks = summer.map_or(0.0, |(night, _)| ease((night.risen() - SINKS.0) / SINKS.1));
        if self.sunk.replace(sinks) != sinks {
            for node in &self.land {
                if let Some(place) = scene.transform_mut(*node) {
                    place.position.y = -SINKS.2 * sinks;
                    // At the very end it is far below, black before black.
                    place.scale = Vec3::splat(if sinks < 1.0 { 1.0 } else { 0.0 });
                }
            }
        }
        scene.set_visible(self.today, summer.is_none());
        scene.set_visible(self.strings, summer.is_none_or(|(night, _)| night.risen() <= 0.0));
        // No sun, no shadows.
        if self.shaded.replace(sun > 0.0) != (sun > 0.0) {
            self.people.shade(scene, sun > 0.0);
        }
        if let Some((night, Year::Film)) = night {
            let sway = 0.012 * (night.time * 0.9).sin();
            put(
                scene,
                self.string,
                night.strung.unwrap_or(stage::BOARD),
                Quat::from_rotation_z(sway),
            );
        }
        let (open, lift) = summer.map_or((0.0, 0.0), |(night, _)| (night.gate(), night.lift()));
        if night.is_some() {
            self.gate.draw(scene, open, lift);
        }
        let was = self.lifted.replace(lift);
        if was != lift {
            for node in &self.car {
                put(scene, *node, Vec3::Y * lift, Quat::IDENTITY);
            }
            let nose = super::state::NOSE - Vec3::Z * 0.018 + Vec3::Y * lift;
            for node in &self.bracket {
                put(scene, *node, nose, Quat::IDENTITY);
            }
            // The door one leaves by goes with it.
            if let Some(node) = self.door(scene)
                && let Some(place) = scene.transform_mut(node)
            {
                place.position.y += lift - was;
            }
        }
    }

    /// Draws the strip of pictures: in the hand, or before the eye.
    fn strip(&self, scene: &mut Scene, night: &Night) {
        let [held, eyed] = self.strips;
        let [across, down] = night.strip.part();
        let at = match night.strip.paper {
            Paper::Eyed(_, pose) => Some(pose),
            _ => None,
        };
        scene.set_visible(eyed, at.is_some());
        if let Some(pose) = at {
            put(scene, eyed, pose.position, pose.rotation);
        }
        // While it is before the eye there is nothing in the hand: that column of the sheet is empty.
        let hand = if at.is_some() { 7.0 / 8.0 } else { across };
        for (node, column) in [(held, hand), (eyed, across)] {
            if let Some(material) = scene.material_mut(node) {
                material.uv_offset = [column, down];
            }
        }
    }

    /// Draws everybody, and what they have on them.
    fn people(&self, scene: &mut Scene, night: &Night) {
        let all = &night.queue.all;
        self.people.draw(scene, |who| all.get(who).copied());
        let who = &all[LISTENER];
        let (at, turn) = who.stands();
        let plays = matches!(night.heads[0], Head::Worn(_));
        let [body, loose, plugged] = self.walkman;
        for (node, there) in [(body, true), (loose, !plays), (plugged, plays)] {
            scene.set_visible(node, there);
            let nods = if node == loose {
                // In time to what comes out of it.
                let beat = (night.music.beat() * std::f32::consts::TAU).cos();
                Quat::from_rotation_y(0.05 * (night.time * 0.8).sin())
                    * Quat::from_rotation_x(0.007 * beat)
            } else {
                Quat::IDENTITY
            };
            put(scene, node, at, turn * nods);
        }
        let staff = &all[CONDUCTOR];
        let looks = staff.manner.doing() == Act::Watch;
        scene.set_visible(self.watch, looks);
        if looks {
            let turn = Quat::from_rotation_y(staff.facing()) * Quat::from_rotation_x(0.35);
            put(scene, self.watch, staff.palm() + Vec3::Y * 0.022, turn);
        }
    }
}

/// Puts `node` there, turned like that.
pub fn put(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat) {
    if let Some(transform) = scene.transform_mut(node) {
        transform.position = at;
        transform.rotation = turn;
    }
}
