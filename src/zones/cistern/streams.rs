//! The water out of the two gauges' standpipes and the bucket's, as it is seen: [`super::fx`] has
//! what stands for it in the baked hall.

use relic::prelude::*;

use super::HIGH;
use super::life::Added;
use super::liquid::jet::Jet;
use super::liquid::{self, Clear, Film};
use super::pail;
use super::valves::{self, Valve};
use super::wet;

/// One stream.
pub(super) struct Stream {
    film: Film,
    /// What stood for it.
    stood: NodeId,
    /// How its film is turned, and how much further it has to lean for every part that it is
    /// thinner than full.
    turn: Quat,
    tilt: f32,
    /// How far on in its film it starts, so that no two are alike.
    ahead: f32,
}

impl Stream {
    /// Shows it at `time`, running as `full` as that.
    pub(super) fn show(&self, scene: &mut Scene, time: f32, full: f32, lamps: &[[f32; 4]]) {
        scene.set_visible(self.stood, false);
        scene.set_visible(self.film.node, full > 0.01);
        if full <= 0.01 {
            return;
        }
        let thick = 0.4 + 0.6 * full.sqrt();
        if let Some(t) = scene.transform_mut(self.film.node) {
            t.scale = Vec3::new(thick, 1.0, thick);
            t.rotation = self.turn * Quat::from_rotation_z(-self.tilt * (1.0 - thick));
        }
        let middle = scene.world_position(self.film.node) + Vec3::Y * 0.9;
        wet::light(scene, self.film.node, middle, lamps);
        self.film.run(scene, time + self.ahead);
    }
}

/// The two gauges' streams, then the bucket's.
pub(super) fn build(
    scene: &mut Scene,
    valves: &[Valve; 2],
    pail: NodeId,
    clear: &Clear,
    added: &mut Added,
) {
    let lip = valves[0].spout().y;
    let jet = Jet {
        speed: valves::SPEED,
        radius: 0.078,
        rise: HIGH - lip,
        leans: valves::LEANS,
        period: 0.8,
        seed: 3,
    };
    let (frames, gulp) = (jet.film(), jet.gulp());
    for (k, valve) in valves.iter().enumerate() {
        let at = valve.lands(HIGH) - Vec2::new(valve.spout().x, valve.spout().z);
        let turn = Quat::from_rotation_y((-at.y).atan2(at.x));
        let film = clear.film(scene, frames.clone(), "stream-film", 0.0);
        let gulp = clear.film(scene, gulp.clone(), "gulp", 0.3);
        for node in [film.node, gulp.node] {
            if let Some(t) = scene.transform_mut(node) {
                t.position = valve.spout();
                t.rotation = turn;
            }
        }
        scene.set_visible(gulp.node, false);
        added.gulps.push(gulp);
        added.streams.push(Stream {
            film,
            stood: valve.stream,
            turn,
            tilt: at.length() / jet.rise,
            ahead: k as f32 * 0.37,
        });
    }
    let jet = Jet {
        speed: 1.6,
        radius: 0.046,
        rise: pail::PIVOT.y + 0.2 - pail::SPOUT,
        leans: 0.0,
        period: 0.8,
        seed: 8,
    };
    let film = clear.film(scene, jet.film(), "stream-film", 0.0);
    if let Some(t) = scene.transform_mut(film.node) {
        t.position = pail::PIVOT.with_y(pail::SPOUT - 0.02);
    }
    let spatter = clear.film(scene, liquid::spatter::film(), "spatter", 1.6);
    if let Some(t) = scene.transform_mut(spatter.node) {
        t.position = pail::PIVOT - Vec3::Y * 0.2;
    }
    scene.set_visible(spatter.node, false);
    added.spatter = Some(spatter);
    added.streams.push(Stream {
        film,
        stood: pail,
        turn: Quat::IDENTITY,
        tilt: 0.0,
        ahead: 0.0,
    });
}
