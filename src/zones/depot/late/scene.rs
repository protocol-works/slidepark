//! The scene of the last evening: everything the [`Night`] moves is drawn from here.

use relic::prelude::*;

use super::apart::{self, Apart, cut::under_one};
use super::tunnel::{self, Leaving};
use super::board::{Gate, bracket, other_gates, papers, way};
use super::super::{TRACKS, TRAM_Z, WRECK_Z, tram};
use super::queue::{CONDUCTOR, DOOR_Z, LIFEGUARD, LISTENER, outfits};
use super::beam::Beam;
use super::blind::Blinds;
use super::bloom::{Blooms, dusk};
use super::bunting::Bunting;
use super::dust::Dust;
use super::lid::Lid;
use super::light::{Light, within};
use super::loose::Loose;
use super::fresh::{self, Fresh};
use super::rails::{self, Rails};
use super::state::{Head, LIFT, Late, Night, ease, flags, leave};
use super::saloon::Saloon;
use super::sparing::Sparing;
use super::steps::{self, Steps};
use super::office::{Clock, ledgers};
use super::{Kit, Today, booth, lost, planks, sky, stage, worn};
use crate::interact::film::Year;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::interact::things;
use crate::links::late::breath::Breath;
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
    walkman: [NodeId; 4],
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
    /// What the lifeguard has in the face.
    beam: Beam,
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
    breath: Shared<Option<Breath>>,
    /// The two lamps under the roof of the car.
    saloon: [usize; 2],
    /// The lamps that shine out of the car.
    aglow: [usize; 2],
    /// The one over the shelf and the one by the cap, which dip when nobody gets any further, and the bulb of the first.
    beckons: [usize; 2],
    bulb: NodeId,
    /// What the car leaves, and all of what goes with it.
    leaving: apart::Leaving,
    /// How far the car was from where it stood when it was last drawn, and whether there was anybody.
    moved: Shared<Vec3>,
    crowded: Shared<bool>,
    /// Whether there is a sun that would throw their shadows.
    shaded: Shared<bool>,
    sparing: Sparing,
}

/// Builds all of it, and says which of it is there when.
pub fn build(scene: &mut Scene, kit: &Kit, then: Today, (strip, radio): (NodeId, [NodeId; 3]), items: &[NodeId], effects: &mut Vec<Effect>) -> Show {
    // The chair, the canvas and what stands before it cast shadows; the rest is too small to be missed.
    let wreck = of_the_wreck(scene);
    let side = (scene.meshes().iter()).find(|mesh| then.lid[0].contains(&mesh.node)).map(|mesh| mesh.material);
    let saloon = Saloon::new(scene, kit, &then.car, &then.lid);
    let lid = Lid::new(scene, saloon, side.unwrap_or_default());
    let first = scene.meshes().len();
    let fresh = Fresh::new(scene, &kit.coats);
    let mut show = |flag: u32, nodes: &[NodeId]| {
        let shown = |node: &NodeId| Effect::new(Trigger::Flag(flag), 0.0, EffectKind::Show(*node));
        effects.extend(nodes.iter().map(shown));
    };
    let [shelf, dust, card] = lost::shelf(scene, kit);
    things::tiny(scene, card);
    show(flags::LATE, &[shelf]);
    let [sign, labels] = lost::sign(scene, kit);
    show(flags::SHED, &[sign]);
    show(flags::SUMMER, &[labels]);
    let shelf_lamp = lost::lamp(scene, kit);
    show(flags::LATE, &shelf_lamp);
    show(flags::TODAY, &[dust, card, lost::lit(scene, kit), lost::wreck_lamp(scene, kit, then.wreck)]);
    show(flags::LATE, &[ledgers(scene, kit), planks::planks(scene, kit)]);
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
    show(flags::SUMMER, &[way(scene, kit)]);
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
        index
    };
    let over_the_shelf = light(flags::LATE, 0.0, lost::bulb(), lost::GLOW);
    for bulb in kit.bulbs {
        light(flags::TODAY, 0.0, bulb - Vec3::Y * 0.1, lost::BURNS);
    }
    // The lamps of the car shine out of its windows, and down on the ground below it.
    let aglow = AGLOW.map(|(at, glow)| light(flags::RISEN, 6.0, at, glow));
    // The cap hangs over a lamp that has never quite gone out.
    let by_the_cap = light(flags::TODAY, 0.0, lost::homes()[2].position + lost::BY_THE_CAP, lost::SMOULDERS);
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
    let mut show = Show {
        wreck,
        floor: floor.into_iter().chain(apart.floor()).collect(),
        apart: Shared::new(apart),
        people: Holiday::new(scene, &outfits()),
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
        beam: Beam::new(scene),
        fresh,
        light: Shared::new(None),
        breath: Shared::new(None),
        saloon,
        aglow,
        beckons: [over_the_shelf, by_the_cap],
        bulb: shelf_lamp[1],
        leaving: groups.leaving,
        moved: Shared::new(Vec3::ZERO),
        crowded: Shared::new(false),
        shaded: Shared::new(true),
        sparing: Sparing::new(scene),
    };
    show.sort(scene, items);
    show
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
    (Vec3::new(0.66, 2.55, -7.35), (0xffb25c, 0.4, 1.55)),
];

/// When the last of the sun is gone, in seconds after the car let go.
const SUNSET: f32 = 1.9;
/// When the hill begins to sink, in seconds after the car let go, how long it takes, and how deep it goes.
const SINKS: (f32, f32, f32) = (4.8, 11.0, 95.0);
/// How bright the painted valley is in the evening.
const VALLEY: f32 = 1.05;

impl Show {
    /// Hangs everything under what it leaves with, or under what it is left with; the things one can carry, `items`, stay
    /// where they are.
    fn sort(&mut self, scene: &mut Scene, items: &[NodeId]) {
        let blooms = self.blooms.borrow();
        let stays: Vec<NodeId> = (items.iter().copied())
            .chain([self.night, self.over, self.stars, self.dust.node()])
            .chain(self.land.iter().chain(&self.valley).copied())
            .chain(blooms.stays())
            .collect();
        let car: Vec<NodeId> = (self.car.iter().chain(&self.bracket).chain(&self.walkman).copied())
            .chain([self.gate.lattice, self.gate.board, self.watch])
            .chain(self.steps.nodes())
            .chain(self.blinds.words())
            .chain(self.people.nodes())
            .collect();
        let apart = self.apart.borrow();
        let high: Vec<NodeId> = apart.high().chain([self.bunting.node(), blooms.rose()]).collect();
        self.leaving.sort(scene, &stays, [&car, &self.rails.tracks(), &high]);
    }

    /// The leaves of the door on the platform that lead to the rides, once there are any.
    fn doors(&self, scene: &Scene) -> [Option<NodeId>; 2] {
        let near = |at: Vec3| (at - Vec3::new(TRACKS[1], at.y, TRAM_Z)).abs().max_element() < 6.0;
        let mut all = (scene.graph().iter())
            .filter(|(_, node)| node.parent.is_none() && node.name == "door-leaf" && near(node.transform.position))
            .map(|(id, _)| id);
        [all.next(), all.next()]
    }

    /// Draws the evening as it is now.
    pub fn draw(&self, scene: &mut Scene, late: &Late, time: f32) {
        let night = late.night();
        let summer = night.filter(|(_, year)| *year == Year::Then);
        let drives = summer.map_or(0.0, |(night, _)| night.drives());
        let moved = summer.map_or(Vec3::ZERO, |(night, _)| night.moved());
        let lift = Vec3::Y * moved.y;
        // Nobody has to go through a door that is shut.
        for leaf in self.doors(scene).into_iter().flatten() {
            scene.set_visible(leaf, night.is_none());
        }
        self.leaving.draw(scene, -moved.z, leave::fallen(drives));
        self.fresh.wear(scene, summer.is_some(), night.is_some());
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
            self.steps.draw(scene, night.steps());
            self.lid.draw(scene, Some(t));
            self.blinds.draw(scene, t, moved.y);
            // The sky opens, and what glows grows out of it towards the shed.
            let opens = ease((t - 1.0) / 9.0);
            scene.set_visible(self.night, opens > 0.0);
            sky::set(scene, self.night, opens, night.time);
            // It is dark in the sky no sooner than on the ground.
            let late = ease((dusk(t) - 0.35) / 0.65);
            sky::set(scene, self.windows, late, night.time);
            sky::fill(scene, self.windows, super::tunnel::filled(t));
            sky::set(scene, self.over, late, night.time);
            sky::nears(scene, self.over, leave::closes(drives));
            sky::set(scene, self.under, night.lift() / LIFT, night.time);
            sky::set(scene, self.marks, dusk(t), night.time);
            sky::drift(scene, self.stars, t, night.eye);
            self.dust.draw(scene, night.time, dusk(t));
            let leaving = (drives > 0.0).then(|| Leaving {
                car: leave::middle(moved),
                drives,
                turned: time * std::f32::consts::TAU / tunnel::TURNS,
            });
            self.blooms.borrow_mut().draw(scene, (t, night.time), moved, leaving);
            if let Some(material) = scene.material_mut(self.lamp) {
                material.emissive = 0.9 + 4.6 * night.booth.glow();
            }
        } else if self.crowded.replace(false) {
            self.people.draw(scene, |_| None);
            self.blooms.borrow().hide(scene);
            self.lid.draw(scene, None);
            self.blinds.draw(scene, 0.0, 0.0);
            self.dust.hide(scene);
            scene.set_visible(self.night, false);
            for node in self.walkman.into_iter().chain([self.watch]) {
                scene.set_visible(node, false);
            }
        }
        if let Some((night, _)) = night {
            self.strip(scene, night);
            self.beckon(scene, night.lamps());
        }
        let sun = summer.map_or(1.0, |(night, _)| 1.0 - ease(night.risen() / SUNSET));
        let dark = summer.map_or(0.0, |(night, _)| dusk(night.risen()));
        let aboard = summer.map_or(0.0, |(night, _)| within(night.eye, moved));
        let burns = leave::lamps(drives);
        let mut light = self.light.borrow_mut();
        let light = light.get_or_insert_with(|| Light::of(scene, &self.pale, [&self.yard, &self.floor, &self.wreck], &self.car));
        light.fade(scene, [sun, dark, aboard, burns], night.map(|(_, year)| year));
        light.carry(scene, moved, aboard, burns);
        let burn = summer.map_or(0.0, |(night, _)| ease(night.risen() / 6.0)) * (1.0 - 0.94 * aboard) * burns;
        for (lamp, (at, (_, bright, _))) in self.saloon.into_iter().zip(SALOON) {
            if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
                light.position = at + moved - lift;
                light.intensity = bright * burn;
            }
        }
        for (lamp, (at, _)) in self.aglow.into_iter().zip(AGLOW) {
            if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
                light.position = at + moved - lift;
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
        self.beam.draw(scene, summer.map_or(Vec3::ZERO, |(night, _)| night.eye), summer.map_or(0.0, |_| sun));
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
        let open = summer.map_or(0.0, |(night, _)| night.gate());
        if night.is_some() {
            self.gate.draw(scene, open, moved.y);
        }
        let was = self.moved.replace(moved);
        if was != moved {
            for node in self.car.iter().chain(&self.bracket) {
                put(scene, *node, lift, Quat::IDENTITY);
            }
        }
        // At the very end, once everything has said how bright it is.
        self.breath.borrow_mut().get_or_insert_with(|| Breath::of(scene)).hold(scene, leave::light(drives));
    }

    /// Turns the two lamps that want to be looked at down to `lamps`.
    fn beckon(&self, scene: &mut Scene, lamps: [f32; 2]) {
        for (lamp, k) in self.beckons.into_iter().zip(lamps) {
            if let Some(light) = scene.point_lights_mut().get_mut(lamp) {
                // Whether it is on at all is the effect's to say, just before this.
                light.intensity *= k;
            }
        }
        if let Some(bulb) = scene.material_mut(self.bulb) {
            bulb.emissive = lost::BRIGHT * lamps[0];
        }
    }

    /// Draws the strip of pictures: where it lies, or held up before the eye.
    fn strip(&self, scene: &mut Scene, night: &Night) {
        let [held, eyed] = self.strips;
        let [across, down] = night.strip.part();
        let at = night.strip.held;
        scene.set_visible(eyed, at.is_some());
        if let Some(pose) = at {
            put(scene, eyed, pose.position, pose.rotation);
        }
        // While it is held up there is nothing where a hand has it: that column of the sheet is empty.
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
        self.people.draw(scene, |who| {
            let mut guest = *all.get(who)?;
            if who == LIFEGUARD {
                // He stays, and goes down with the shed; the others go with the car, and so does what draws them.
                let left = night.carried(who) + Vec3::Z * night.gone();
                guest.manner.shift(left);
            }
            Some(guest)
        });
        let who = &all[LISTENER];
        let (at, turn) = who.stands();
        let plays = matches!(night.heads[0], Head::Worn(_));
        let [body, loose, plugged, pin] = self.walkman;
        for (node, there) in [(body, true), (loose, !plays), (pin, !plays), (plugged, plays)] {
            scene.set_visible(node, there);
            let nods = if [loose, pin].contains(&node) {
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
