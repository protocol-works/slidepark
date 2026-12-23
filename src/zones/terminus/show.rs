//! Puts everything where the machine says it is, once a frame.

use relic::prelude::*;

use super::board::Board;
use super::cast::Cast;
use super::clouds::Clouds;
use super::double::{Double, Hangs};
use super::niches::Niches;
use super::rig::{self, Rig};
use super::signs::Signs;
use super::state::{Leaf, Terminus, ease};
use super::vault::Vault;
use super::water::Water;
use super::{plan, shelter};
use crate::links::station;
use crate::zone::Animator;

/// How late it is on each visit: `1.0` is the night the tram came through, less is nearer to morning.
const NIGHTS: [f32; 4] = [1.0, 0.92, 0.80, 0.64];
/// How deep below its place what a visit brings starts from, and in how many seconds it comes up.
const DEEP: [f32; 4] = [0.0, 14.0, 21.0, 7.5];
const RISES: f32 = 6.5;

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
        lamps.push((PointLight::new(at, 0xffc083, 8.0, 14.0), from as u8));
    }
    lamps.push((
        PointLight::new(plan::CLOCK + Vec3::new(0.0, 3.0, 2.6), 0xffe2b4, 8.0, 14.0),
        3,
    ));
    // What the rooms behind the arches throw on the setts.
    for (k, (hex, bright)) in [(0x4cc8e8, 9.0), (0xff9a48, 6.0), (0xffe6cc, 8.0)]
        .into_iter()
        .enumerate()
    {
        let at = plan::arch(k) + plan::THROUGH[k] * 0.9 + Vec3::Y * 4.4;
        lamps.push((PointLight::new(at, hex, bright, 13.0), 0));
    }
    lamps
}

/// What the setts overhead are lit by besides, so that one sees what is up there.
pub fn glows() -> Vec<(PointLight, u8)> {
    [(-14.0, 8.0), (-19.0, 3.0), (-20.0, 13.0), (-8.0, 4.0)]
        .map(|(x, z)| {
            (
                PointLight::new(Vec3::new(x, 5.5, z), 0xffb468, 16.0, 17.0),
                1,
            )
        })
        .to_vec()
}

/// The light that comes down through the panes, in their colours, and that of the lamps between them,
/// which are too many to be lights: a few in their stead. How high they are, how far out and how far
/// round, how far up the hall has to be, how bright they are and what colour.
pub const GLEAMS: [(f32, f32, f32, u8, f32, u32); 12] = [
    (11.4, 6.6, 0.2, 1, 15.0, 0x2fd6b0),
    (11.4, 6.6, 1.8, 1, 15.0, 0x3f7cff),
    (11.4, 6.6, 3.3, 1, 13.0, 0xffb040),
    (11.4, 6.6, 4.9, 1, 15.0, 0x2fd6b0),
    (13.2, 4.6, 1.0, 2, 20.0, 0xff3a30),
    (13.2, 4.6, 3.1, 2, 17.0, 0xffa030),
    (13.2, 4.6, 5.2, 2, 20.0, 0xff3a58),
    (16.0, 3.4, 0.1, 2, 20.0, 0x3f7cff),
    (16.0, 3.4, 2.2, 2, 20.0, 0x4a9cff),
    (16.0, 3.4, 4.3, 2, 20.0, 0x7a50ff),
    (21.0, 0.6, 1.2, 3, 30.0, 0xffc890),
    (27.0, 2.0, 4.0, 3, 24.0, 0xffb468),
];

/// The place of gleam `k`.
pub fn gleam(k: usize) -> PointLight {
    let (high, out, turn, _, bright, colour) = GLEAMS[k % GLEAMS.len()];
    let at = plan::MIDDLE + Vec3::new(turn.cos() * out, high, turn.sin() * out);
    PointLight::new(at, colour, bright, 24.0)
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
    pub gleams: Vec<Lamp>,
    pub board: Board,
    pub niches: Niches,
    pub signs: Signs,
    pub vault: Vault,
    pub water: Water,
    pub other: Double,
    pub cast: Cast,
}

impl Show {
    pub fn show(
        &mut self,
        scene: &mut Scene,
        now: &Terminus,
        rig: &Rig,
        (ring, plant): (&[NodeId], Option<NodeId>),
        time: f32,
    ) {
        let visit = usize::from(now.lit).min(3);
        let hangs = Hangs::on(now.lit, now.here);
        for (k, group) in self.since.iter().chain(&self.over).enumerate() {
            let k = k % 4;
            scene.set_visible(*group, k <= visit);
            if let Some(place) = scene.transform_mut(*group) {
                let up = ease((now.here - 0.3) / RISES);
                let deep = if k == visit {
                    DEEP[k] * (1.0 - up)
                } else {
                    0.0
                };
                place.position = Vec3::NEG_Y * deep;
            }
        }
        for (light, bright, from) in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.intensity = if now.lit >= *from { *bright } else { 0.0 };
            }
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
        let lamps = 0.35 + 0.35 * visit as f32;
        (self.clouds).show(scene, self.sky.west(), NIGHTS[visit], lamps, time);
        self.quay.show(scene, now.eye);
        (self.tram)(scene, time);
        self.niches.show(scene, time);
        self.other.show(scene, now.lit, hangs);
        self.water.show(scene, now, time);
        self.vault.show(scene, now.lit, now.here);
        self.signs.show(scene, now.lit, now.here, time);
        self.board.show(scene, now.lit, now.struck, time);
        self.cast.show(scene, now, hangs, time);
        rig.show(scene, now);
        let hung = rig::hung(now);
        if let Some(plant) = plant {
            scene.set_visible(plant, now.lit == 2 && now.hatch == Leaf::Shut);
        }
        for node in ring {
            scene.set_visible(*node, hung.is_some());
            if let (Some(place), Some(at)) = (scene.transform_mut(*node), hung) {
                (place.position, place.rotation) = (at.position, at.rotation);
            }
        }
    }
}
