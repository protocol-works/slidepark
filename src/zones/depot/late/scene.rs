//! The scene of the last evening: everything the [`Night`] moves is drawn from here.

use relic::prelude::*;

use super::board::{Gate, bracket, papers};
use super::super::{TRACKS, TRAM_Z, tram};
use super::queue::{CONDUCTOR, DOOR_Z, LISTENER, OUTFITS};
use super::bloom::{Blooms, dusk};
use super::dust::Dust;
use super::fresh::{self, Fresh};
use super::rails::{self, Rails};
use super::state::{Head, LIFT, Late, Night, STEPS, ease, flags};
use super::steps::Steps;
use super::office::{Clock, ledgers};
use super::play::Paper;
use super::{Kit, Today, booth, lost, sky, stage};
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
    steps: Steps,
    /// The car, whose meshes were all built in place, and its bracket.
    car: Vec<NodeId>,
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
    /// The hole in the evening, what stands in the windows, the shadow under the car, and the stars that
    /// have come in.
    night: NodeId,
    windows: NodeId,
    under: NodeId,
    stars: NodeId,
    dust: Dust,
    /// What of the shed of today is not there in 1988.
    today: Vec<NodeId>,
    valley: Vec<NodeId>,
    /// What the rest of it is made of then.
    fresh: Fresh,
    /// The light of the shed as it was built, which fades as the night comes in.
    light: Shared<Option<Light>>,
    /// How high the car was when it was last drawn, and whether there was anybody.
    lifted: Shared<f32>,
    crowded: Shared<bool>,
}

/// Builds all of it, and says which of it is there when.
pub fn build(scene: &mut Scene, kit: &Kit, then: Today, strip: NodeId, effects: &mut Vec<Effect>) -> Show {
    // The chair, the canvas and what stands before it cast shadows; the rest is too small to be missed.
    let first = scene.meshes().len();
    let fresh = Fresh::new(scene, &kit.coats);
    let mut show = |flag: u32, nodes: &[NodeId]| {
        let shown = |node: &NodeId| Effect::new(Trigger::Flag(flag), 0.0, EffectKind::Show(*node));
        effects.extend(nodes.iter().map(shown));
    };
    let [shelf, dust] = lost::shelf(scene, kit);
    show(flags::LATE, &[shelf]);
    show(flags::LATE, &lost::lamp(scene, kit));
    show(flags::TODAY, &[dust, lost::lit(scene, kit), lost::wreck_lamp(scene, kit, then.wreck)]);
    show(flags::LATE, &[ledgers(scene, kit)]);
    let clock = Clock::new(scene, kit);
    show(flags::SUMMER, &clock.nodes);
    let eyed = booth::before_the_eye(scene, kit);
    let bracket = bracket(scene, kit);
    show(flags::LATE, &bracket);
    let gate = Gate::new(scene, kit);
    show(flags::LATE, &[gate.lattice, gate.board]);
    show(flags::SHED, &[papers(scene, kit)]);
    let (studio, string) = stage::studio(scene, kit);
    show(flags::SET, &studio);
    show(flags::HANGS, &[string]);
    let rails = Rails::new(scene, kit);
    show(flags::RISEN, &rails.nodes());
    let steps = Steps::new(scene, kit);
    show(flags::RISEN, &steps.nodes());
    let half = Vec2::new(tram::HALF_WID + 0.55, tram::HALF_LEN + 0.7);
    let under = sky::under(scene, rails::UNDER, half);
    let stars = sky::stars(scene);
    show(flags::RISEN, &[under, stars]);
    let windows = sky::windows(scene, &kit.windows);
    show(flags::SUMMER, &[windows]);
    show(flags::SUMMER, &fresh::whole(scene, kit, then.wreck));
    show(flags::SUMMER, &booth::high_chair(scene, kit));
    show(flags::SUMMER, &[sky::shade(scene)]);
    let lamp = booth::lamp(scene);
    let walkman = booth::walkman(scene, kit);
    let watch = booth::watch(scene, kit);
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
    // The lamps of the car shine down through its windows and on the ground below it.
    for (at, glow) in AGLOW {
        light(flags::RISEN, 6.0, at, glow);
    }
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
    Show {
        people: Holiday::new(scene, &OUTFITS),
        gate,
        rails,
        steps,
        car: then.car,
        bracket,
        walkman,
        watch,
        lamp,
        string,
        strips: [strip, eyed],
        clock,
        blooms: Shared::new(Blooms::new(scene, &kit.vision)),
        night: sky::night(scene),
        windows,
        under,
        stars,
        today: (then.panes.into_iter()).chain(then.leaves).collect(),
        valley: then.valley,
        dust: Dust::new(scene, kit),
        fresh,
        light: Shared::new(None),
        lifted: Shared::new(0.0),
        crowded: Shared::new(false),
    }
}

/// The lamps of the car when it hangs in the air: under its roof by the doors, and under its floor.
const AGLOW: [(Vec3, (u32, f32, f32)); 4] = [
    (Vec3::new(TRACKS[1] - 0.2, 3.45, TRAM_Z + 3.6), (0xffb866, 5.0, 7.0)),
    (Vec3::new(TRACKS[1] - 0.2, 3.45, TRAM_Z - 2.6), (0xffb866, 4.0, 7.0)),
    (Vec3::new(TRACKS[1] - 1.7, 2.1, DOOR_Z), (0xffc27a, 3.2, 5.0)),
    // Out of its front window, on the shoulders and the cap of whoever stands before it.
    (Vec3::new(1.42, 2.55, -7.05), (0xffb25c, 3.0, 1.55)),
];

/// How bright the painted valley is in the evening.
const VALLEY: f32 = 1.05;

/// The light of the shed: what there is of it, and what lets it in.
struct Light {
    sun: f32,
    fill: f32,
    sky: f32,
    volume: f32,
    haze: [f32; 3],
    beyond: f32,
    baked: Vec<(NodeId, f32)>,
    /// How far it had faded when it was last set.
    faded: f32,
}

impl Light {
    fn of(scene: &Scene) -> Self {
        Self {
            sun: scene.directional_light.intensity,
            fill: scene.studio_fill_intensity,
            sky: scene.environment_intensity,
            volume: (scene.irradiance_volume.as_ref()).map_or(1.0, |volume| volume.intensity),
            haze: scene.fog.map_or([0.0; 3], |fog| fog.color),
            beyond: (scene.environment.as_ref()).map_or(1.0, |sky| sky.background_intensity),
            baked: (scene.meshes().iter())
                .filter_map(|mesh| Some((mesh.node, mesh.lightmap?.intensity)))
                .collect(),
            faded: 0.0,
        }
    }

    /// Lets the night in: what is left is the last of the sun through the roof, and the lamps.
    fn fade(&mut self, scene: &mut Scene, dark: f32) {
        if self.faded == dark {
            return;
        }
        self.faded = dark;
        let keeps = |share: f32| 1.0 - (1.0 - share) * dark;
        scene.directional_light.intensity = self.sun * keeps(0.07);
        scene.studio_fill_intensity = self.fill * keeps(0.45);
        scene.environment_intensity = self.sky * keeps(0.55);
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
            volume.intensity = self.volume * keeps(0.50);
        }
        for &(node, own) in &self.baked {
            if let Some(map) = scene.mesh_mut(node).and_then(|mesh| mesh.lightmap.as_mut()) {
                map.intensity = own * keeps(0.42);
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
        if let Some((night, _)) = summer {
            self.crowded.replace(true);
            self.people(scene, night);
            self.clock.draw(scene, night.time);
            let t = night.risen();
            self.rails.draw(scene, t);
            self.steps.draw(scene, t - STEPS);
            // The sky opens, and what glows grows out of it towards the shed.
            let opens = ease((t - 1.0) / 9.0);
            scene.set_visible(self.night, opens > 0.0);
            sky::set(scene, self.night, opens, night.time);
            sky::set(scene, self.windows, dusk(t), night.time);
            sky::set(scene, self.under, night.lift() / LIFT, night.time);
            sky::drift(scene, self.stars, t);
            self.dust.draw(scene, night.time, dusk(t));
            self.blooms.borrow_mut().draw(scene, t, night.time);
            if let Some(material) = scene.material_mut(self.lamp) {
                material.emissive = 0.9 + 4.6 * night.booth.glow();
            }
        } else if self.crowded.replace(false) {
            self.people.draw(scene, |_| None);
            self.blooms.borrow().hide(scene);
            self.dust.hide(scene);
            scene.set_visible(self.night, false);
            for node in self.walkman.into_iter().chain([self.watch]) {
                scene.set_visible(node, false);
            }
        }
        if let Some((night, _)) = night {
            self.strip(scene, night);
        }
        let dark = summer.map_or(0.0, |(night, _)| dusk(night.risen()));
        (self.light.borrow_mut().get_or_insert_with(|| Light::of(scene))).fade(scene, dark);
        for node in &self.valley {
            if let Some(paint) = scene.material_mut(*node) {
                paint.color = [1.0 - 0.97 * dark; 3];
                paint.emissive = VALLEY * (1.0 - 0.97 * dark);
            }
        }
        // Some of it comes and goes by the first lap's own rules, so it is made as small as nothing.
        let size = if summer.is_some() { Vec3::ZERO } else { Vec3::ONE };
        for node in &self.today {
            if let Some(place) = scene.transform_mut(*node).filter(|place| place.scale != size) {
                place.scale = size;
            }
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
                Quat::from_rotation_y(0.05 * (night.time * 0.8).sin())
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
fn put(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat) {
    if let Some(transform) = scene.transform_mut(node) {
        transform.position = at;
        transform.rotation = turn;
    }
}
