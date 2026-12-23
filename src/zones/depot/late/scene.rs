//! The scene of the last evening: everything the [`Night`] moves is drawn from here.

use relic::prelude::*;

use super::board::{Gate, bracket, papers};
use super::queue::{CONDUCTOR, LISTENER, OUTFITS};
use super::rails::{self, Rails};
use super::state::{Head, Late, Night, ease, flags};
use super::{Kit, booth, lost, stage};
use crate::interact::film::Year;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::interact::things;
use crate::neon::Neon;
use crate::shared::Shared;
use crate::zones::guests::Act;
use crate::zones::guests::summer::Holiday;

/// Everything that moves.
pub struct Show {
    people: Holiday,
    gate: Gate,
    rails: Rails,
    /// The car, whose meshes were all built in place, and its bracket.
    car: Vec<NodeId>,
    bracket: Vec<NodeId>,
    walkman: [NodeId; 3],
    watch: NodeId,
    lamp: NodeId,
    string: NodeId,
    /// What glows round the rails and far out in the sky, and its nodes.
    neon: (Shared<Neon>, [NodeId; 2]),
    /// The hole in the evening.
    night: NodeId,
    /// How high the car was when it was last drawn, and whether there was anybody.
    lifted: Shared<f32>,
    crowded: Shared<bool>,
}

/// Builds all of it, and says which of it is there when.
pub fn build(scene: &mut Scene, kit: &Kit, car: Vec<NodeId>, effects: &mut Vec<Effect>) -> Show {
    // The chair, the canvas and what stands before it cast shadows; the rest is too small to be missed.
    let first = scene.meshes().len();
    let mut show = |flag: u32, nodes: &[NodeId]| {
        let shown = |node: &NodeId| Effect::new(Trigger::Flag(flag), 0.0, EffectKind::Show(*node));
        effects.extend(nodes.iter().map(shown));
    };
    let [shelf, dust] = lost::shelf(scene, kit);
    show(flags::LATE, &[shelf]);
    show(flags::LATE, &lost::lamp(scene, kit));
    show(flags::TODAY, &[dust, lost::lit(scene, kit)]);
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
    show(flags::SUMMER, &booth::high_chair(scene, kit));
    show(flags::SUMMER, &[rails::shade(scene)]);
    let lamp = booth::lamp(scene);
    let walkman = booth::walkman(scene, kit);
    let watch = booth::watch(scene, kit);
    show(flags::SUMMER, &[lamp]);
    for node in walkman.into_iter().chain([watch]) {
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
    let (at, glow) = rails::FALLS_IN;
    light(flags::RISEN, 7.0, at, glow);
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
    let (neon, tubes) = rails::neon(scene);
    Show {
        people: Holiday::new(scene, &OUTFITS),
        gate,
        rails,
        car,
        bracket,
        walkman,
        watch,
        lamp,
        string,
        neon: (Shared::new(neon), tubes),
        night: rails::night(scene),
        lifted: Shared::new(0.0),
        crowded: Shared::new(false),
    }
}

impl Show {
    /// Draws the evening as it is now.
    pub fn draw(&self, scene: &mut Scene, late: &Late) {
        let night = late.night();
        let summer = night.filter(|(_, year)| *year == Year::Then);
        if let Some((night, _)) = summer {
            self.crowded.replace(true);
            self.people(scene, night);
            self.rails.draw(scene, night.bend(), night.risen());
            let (neon, tubes) = &self.neon;
            // The sky opens, and the neon grows out of it towards the shed.
            let since = |from: f32, takes: f32| ease((night.risen() - from) / takes);
            let opens = since(0.0, 7.0);
            scene.set_visible(self.night, opens > 0.0);
            rails::open(scene, self.night, opens, night.time);
            rails::grow(scene, *tubes, [since(2.6, 6.4), since(1.2, 6.0)]);
            neon.borrow_mut()
                .run(scene, night.time, 0.75 * since(0.2, 1.0));
            if let Some(material) = scene.material_mut(self.lamp) {
                material.emissive = 5.0 * night.booth.glow();
            }
        } else if self.crowded.replace(false) {
            self.people.draw(scene, |_| None);
            for node in self.neon.1.into_iter().chain([self.night]) {
                scene.set_visible(node, false);
            }
            for node in self.walkman.into_iter().chain([self.watch]) {
                scene.set_visible(node, false);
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
        if self.lifted.replace(lift) != lift {
            for node in &self.car {
                put(scene, *node, Vec3::Y * lift, Quat::IDENTITY);
            }
            let nose = super::state::NOSE - Vec3::Z * 0.018 + Vec3::Y * lift;
            for node in &self.bracket {
                put(scene, *node, nose, Quat::IDENTITY);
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
