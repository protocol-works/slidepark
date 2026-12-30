//! Puts everything where the machine says it is, once a frame.

use relic::prelude::*;

use super::board::Board;
use super::cast::Cast;
use super::clock::Clock;
use super::clouds::Clouds;
use super::crane::{self, Crane};
use super::depths::Depths;
use super::double::{Double, Hangs};
use super::drips::Drips;
use super::ghosts::Ghosts;
use super::leans::Bunting;
use super::niches::Niches;
use super::props::Twins;
use super::rig::{self, Rig};
use super::shut::Shut;
use super::signs::Signs;
use super::state::{Leaf, Terminus, ease};
use super::stills::Stills;
use super::thrown::Thrown;
use super::tunnel::Tunnel;
use super::vault::{GROWS, Vault};
use super::water::Water;
use super::{plan, shelter};
use crate::links::station;
use crate::zone::Animator;

/// How late it is on each visit: `1.0` is the night the tram came through, less is nearer to morning.
const NIGHTS: [f32; 4] = [1.0, 0.92, 0.80, 0.64];
/// How much of the light from the sky is left on each.
const DARKER: [f32; 4] = [1.0, 0.72, 0.60, 0.52];
/// How much of the last light from over the cloud: beside so many lamps it would only be a hard white streak on the
/// setts, between two of the arches.
const PALER: [f32; 4] = [1.0, 0.55, 0.38, 0.28];
/// How deep below its place what a visit brings starts from, and in how many seconds it comes up.
const DEEP: [f32; 4] = [0.0, 14.0, 21.0, 7.5];
pub const RISES: f32 = 6.5;
/// How much more one sees of the first night, once one's eyes are used to it, and when they are.
const USED: f32 = 0.42;
const EYES: (f32, f32) = (1.0, 8.0);
/// Seconds into each visit when that begins: the great clock waits until the roof has closed.
const COMES: [f32; 4] = [0.0, 0.3, 0.3, 11.6];

/// When what visit `k` brings is all there.
pub fn up(k: usize) -> f32 {
    COMES[k.min(3)] + RISES
}

/// A lamp: which light it is, how bright, and the visit it is there from.
pub type Lamp = (usize, f32, u8);

/// The lamps of the station: what they are, and the visit each is there from.
pub fn lamps() -> Vec<(PointLight, u8)> {
    let mut lamps = vec![(
        PointLight::new(shelter::LAMP - Vec3::Y * 0.25, 0xffb870, 7.0, 10.0),
        0,
    )];
    for (k, (_, from)) in shelter::LAMPS.into_iter().enumerate() {
        let at = shelter::lamp(k) + Vec3::Y * (shelter::GLOBE + 0.05);
        lamps.push((PointLight::new(at, 0xffb672, 14.0, 14.0), from as u8));
    }
    lamps.push((super::room::light(), 2));
    // Somebody left a light on in the slide behind the lid, too.
    lamps.push((
        PointLight::new(
            plan::TOWER + Vec3::new(0.0, plan::HATCH + 0.45, 2.5),
            0xffb468,
            6.0,
            5.0,
        ),
        2,
    ));
    // The one that stands out from the wall of the tower.
    lamps.push((
        PointLight::new(super::tower::lamp(), 0xffbe80, 9.0, 11.0),
        2,
    ));
    lamps.push((
        PointLight::new(plan::CLOCK + Vec3::new(0.0, 3.0, 2.6), 0xffe2b4, 5.5, 14.0),
        3,
    ));
    // And one in the slide behind the clock, on whose brass it falls.
    lamps.push((
        PointLight::new(
            plan::CLOCK + Vec3::new(0.0, super::clock::HEART + 0.45, -1.5),
            0xffb468,
            9.0,
            5.0,
        ),
        3,
    ));
    // What the rooms behind the arches throw on the setts.
    lamps.extend((0..3).map(|k| (room(k), 0)));
    lamps
}

/// The light of the room behind arch `k`; that of the second is the film's.
fn room(k: usize) -> PointLight {
    let (hex, bright) = [(0x4cc8e8, 9.0), (0xff9a48, 6.0), (0xffe6cc, 8.0)][k % 3];
    let at = plan::arch(k) + plan::THROUGH[k] * 0.9 + Vec3::Y * 4.4;
    PointLight::new(at, hex, bright, 13.0)
}

/// How much of its light the film throws on the setts before it is its turn, and once it has run.
const FILM: (f32, f32) = (0.35, 0.0);
/// On the last night the same light hangs under the panes over the one who holds up her hand: where, in what colour, how
/// bright and how far it reaches.
fn over_her() -> PointLight {
    let at = super::people::STANDS + Vec3::new(-0.5, 3.5, -1.5);
    PointLight::new(at, 0xffd8a8, 26.0, 5.5)
}

/// How bright the light is that is left on in the slide behind the basket, for as long as that is the way out.
const BORE: f32 = 16.0;

/// That light: the bars of the basket stand before it.
pub fn bore() -> PointLight {
    let mouth = plan::exits()[0].mouth;
    let at = mouth + plan::THROUGH[0] * 1.5 + Vec3::Y * 0.35;
    PointLight::new(at, 0xa8f0ff, 0.0, 4.5)
}

/// What the setts overhead are lit by besides, so that one sees what is up there.
pub fn glows() -> Vec<(PointLight, u8)> {
    [
        (-15.0, 9.0, 0x2fd6b0),
        (-19.0, 3.0, 0xff3a58),
        (-20.0, 13.0, 0x4a86ff),
        (-8.0, 4.0, 0x9a6cff),
    ]
    .map(|(x, z, colour)| (PointLight::new(Vec3::new(x, 5.5, z), colour, 18.0, 17.0), 1))
    .to_vec()
}

/// The light that comes down through the panes, in their colours, and that of the lamps between them,
/// which are too many to be lights: a few in their stead. How high they are, how far out and how far
/// round, how far up the hall has to be, how bright they are and what colour.
pub const GLEAMS: [(f32, f32, f32, u8, f32, u32); 8] = [
    (11.4, 6.6, 0.2, 1, 15.0, 0x2fd6b0),
    (11.4, 6.6, 1.8, 1, 15.0, 0x3f7cff),
    (11.4, 6.6, 3.3, 1, 13.0, 0xffb040),
    (11.4, 6.6, 4.9, 1, 15.0, 0x2fd6b0),
    (13.2, 4.6, 0.4, 2, 34.0, 0xff3a42),
    (13.2, 4.6, 3.1, 2, 23.0, 0xffa030),
    (16.0, 1.2, 5.2, 2, 58.0, 0x5080ff),
    (21.0, 0.6, 1.2, 3, 44.0, 0xffc284),
];

/// The place of gleam `k`.
pub fn gleam(k: usize) -> PointLight {
    let (high, out, turn, _, bright, colour) = GLEAMS[k % GLEAMS.len()];
    let at = plan::MIDDLE + Vec3::new(turn.cos() * out, high, turn.sin() * out);
    PointLight::new(at, colour, bright, 24.0)
}

/// How far below its place what is there from visit `k` on still is, `here` seconds into `visit`.
fn below(k: usize, visit: usize, here: f32) -> f32 {
    if k == visit {
        DEEP[k] * (1.0 - ease((here - COMES[k]) / RISES))
    } else {
        0.0
    }
}

/// All there is to move.
pub struct Show {
    pub sky: station::Heavens,
    pub clouds: Clouds,
    pub quay: station::Quay,
    pub tram: Animator,
    pub since: [NodeId; 4],
    pub over: [NodeId; 4],
    pub lamps: Vec<Lamp>,
    /// The light of the landing's lantern, and how bright it is.
    pub lantern: (usize, f32),
    /// What the film throws on the setts.
    pub film: usize,
    /// The light in the bore behind the basket.
    pub bore: usize,
    pub gleams: Vec<Lamp>,
    pub thrown: Thrown,
    pub board: Board,
    pub niches: Niches,
    pub signs: Signs,
    pub vault: Vault,
    pub water: Water,
    pub other: Double,
    pub cast: Cast,
    pub ghosts: Ghosts,
    pub crane: Crane,
    pub shut: Shut,
    pub clock: Clock,
    pub bunting: Bunting,
    pub tunnel: Tunnel,
    pub stills: Stills,
    pub drips: Drips,
    /// The time of the last picture, and how much of it has gone by while it stood still here.
    pub then: f32,
    pub lost: f32,
}

impl Show {
    pub fn show(&mut self, scene: &mut Scene, now: &Terminus, rig: &Rig, twins: &Twins, time: f32) {
        let nobody = now.alone();
        let now = &now.seen();
        // One clock for everything. While time stands still it does not go on.
        if time < self.then {
            self.lost = 0.0;
        } else if now.stopped() {
            self.lost += time - self.then;
        }
        self.then = time;
        let time = time - self.lost;
        let visit = usize::from(now.lit).min(3);
        let hangs = Hangs::on(now.lit, now.here);
        // The water, on the first visit with the diamond.
        let sea = self.water.flows(now, time);
        let burns = Depths::dims(sea);
        for (k, group) in self.since.iter().chain(&self.over).enumerate() {
            let k = k % 4;
            scene.set_visible(*group, k <= visit);
            if let Some(place) = scene.transform_mut(*group) {
                place.position = Vec3::NEG_Y * below(k, visit, now.here);
            }
        }
        let used = match visit {
            0 => 1.0 + USED * ease((now.here - EYES.0) / EYES.1) * burns,
            _ => 1.0,
        };
        for (which, bright, from) in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*which) {
                // What stands in the clock comes on when that is there.
                let there = match now.lit.cmp(from) {
                    // Nothing is on behind a shut lid.
                    _ if now.lit == 0 && *which == self.film => FILM.0,
                    _ if now.lit > 1 && *which == self.film => FILM.1,
                    std::cmp::Ordering::Less => 0.0,
                    std::cmp::Ordering::Equal if *from > 2 => ease((now.here - up(3) + 2.5) / 2.5),
                    _ => 1.0,
                };
                light.intensity = bright * burns * there * used;
            }
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.film) {
            let (own, hers) = (room(1), over_her());
            let (bright, last) = (light.intensity, now.lit > 2);
            *light = if last { hers } else { own };
            light.intensity = if last {
                hers.intensity * ease((now.here - 5.0) / 5.0)
            } else {
                bright
            };
        }
        let (lantern, bright) = self.lantern;
        if let Some(light) = scene.point_lights_mut().get_mut(lantern) {
            light.intensity = bright * burns * used;
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.bore) {
            light.intensity = if now.lit == 0 { BORE } else { 0.0 };
        }
        for (light, bright, from) in &self.gleams {
            let k = match now.lit.cmp(from) {
                std::cmp::Ordering::Less => 0.0,
                std::cmp::Ordering::Equal => ease((now.here - 5.0) / 5.0),
                std::cmp::Ordering::Greater => 1.0,
            };
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.intensity = bright * k;
            }
        }
        self.sky
            .show(scene, NIGHTS[visit], 0.15 + 0.10 * visit as f32, time);
        // The more there is to light it, the less of the night's blue is left on the setts.
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.intensity *= DARKER[visit] * used;
        }
        scene.directional_light.intensity *= used * PALER[visit];
        scene.environment_intensity *= used;
        let lamps = 0.35 + 0.35 * visit as f32;
        (self.clouds).show(scene, self.sky.west(), NIGHTS[visit], lamps, time);
        self.quay.show(scene, burns, now.eye);
        (self.tram)(scene, time);
        self.bunting.show(scene, now);
        // The film is dark until it is its turn, and out once it has run.
        let rests = match now.lit {
            0 => 0.4,
            1 => 1.2,
            _ => 0.03,
        };
        self.niches.show(scene, now.runs().ok_or(rests), time);
        self.other.show(scene, now.lit, hangs);
        self.sky.cloud(scene, sea <= 0.0);
        self.clouds.there(scene, sea <= 0.0);
        self.water.show(scene, now, time);
        let glass = match now.lit {
            0 => 0.0,
            // As soon as there is a row of panes for it to come through.
            1 => 0.85 * ease((now.here - 6.8) / 3.0),
            _ => 1.0,
        };
        // Once the hall is closed the panes throw their picture up as well as down.
        let up = match now.lit {
            3 => ease((now.here - GROWS + 2.0) / 4.0),
            _ => 0.0,
        };
        self.thrown.show(scene, [glass, glass, up], sea, time);
        self.vault.show(scene, now.lit, now.here, time);
        self.tunnel.show(scene, now.lit, now.here, time);
        self.signs.show(scene, now.lit, now.here, time);
        let heard = (now.lit > 2).then(|| now.clock.count());
        self.board
            .show(scene, now.lit, heard, now.struck, now.stopped(), time);
        // Who is on the tower comes up with it, and so does the plant.
        let below = Vec3::NEG_Y * below(2, visit, now.here);
        self.cast.show(scene, now, nobody, hangs, below, time);
        (self.stills).show(scene, now, self.cast.juggler(), self.cast.cone());
        self.drips.show(scene, now);
        rig.show(scene, now);
        self.ghosts.show(scene, now);
        self.crane.show(scene, now);
        self.shut.show(scene, now);
        self.clock.show(scene, now);
        if let Some(plant) = twins.stands {
            scene.set_visible(plant, now.lit == 2 && now.hatch == Leaf::Shut && now.potted);
            if let Some(place) = scene.transform_mut(plant) {
                place.position = below;
            }
        }
        // What was hung up somewhere is part of what it hangs on, in whatever year is on show.
        let pot = (now.lit == 2 && now.hatch != Leaf::Shut).then(|| crane::pot(now));
        for (nodes, hung) in [
            (&twins.ring, rig::hung(now, false)),
            (&twins.ball, rig::hung(now, true)),
            (&twins.pot, pot),
        ] {
            for node in nodes {
                scene.set_visible(*node, hung.is_some());
                if let (Some(place), Some(at)) = (scene.transform_mut(*node), hung) {
                    (place.position, place.rotation) = (at.position, at.rotation);
                }
            }
        }
    }
}
