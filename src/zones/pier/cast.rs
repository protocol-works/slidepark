//! Draws the Pier as [`Pier`] has it: everything that moves, and the light of either year.

use relic::prelude::*;

use super::behind::BULB;
use super::flotsam::Flotsam;
use super::paint::Red;
use super::plan::{BOARDS, BOAT, LAMP, MOON, MOORINGS, REEL, STAIR, TOWER, ease};
use super::props::{GLITTER, Props};
use super::rain::{bursts, drop};
use super::rig::KEY;
use super::side::{Hat, Reel};
use super::sky::Heavens;
use super::state::{Pier, Sea, Sky};
use super::water;
use super::waves::Waves;
use crate::interact::film::Year;
use crate::zones::guests::Figure;

/// Everything that moves.
pub struct Cast {
    pub sky: Heavens,
    pub waves: Waves,
    pub props: Props,
    pub flotsam: Flotsam,
    pub red: Red,
    pub sea: NodeId,
    /// The glass of the lamp the hard light comes from and the bulb behind the sky, and how they glow.
    pub burning: [(NodeId, f32); 2],
    pub guests: Vec<Figure>,
    /// The baked meshes and how bright their light is today.
    pub baked: Vec<(NodeId, f32)>,
    /// How bright the probes are today.
    pub probes: f32,
    /// What there is only today and what only in 1936: for a picture taken before anybody plays.
    pub today: Vec<NodeId>,
    pub filmed: Vec<NodeId>,
    /// The year the light was last set for.
    pub lit: Option<Year>,
}

/// How much of today's light there is in the film.
const DUSK: f32 = 0.05;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn put(scene: &mut Scene, node: NodeId, shown: bool, at: Vec3, turn: Quat, scale: Vec3) {
    if let Some(mut node) = scene.node_mut_by_id(node) {
        node.set_visible(shown);
        node.set_position(at);
        node.set_rotation(turn);
        node.set_scale(scale);
    }
}

/// How high over the lighthouse's foot the rope of its top landing is hooked in.
const LANDING_TOP: f32 = super::plan::LANDINGS[3] + 0.93;

/// Seconds a splash is in the air.
const SPRAYS: f32 = 0.95;

/// Drop `index` of a splash at `hit`, `t` seconds after it: a crown of them, up and out. `big` is how
/// much more than a fish it was.
fn spray(index: usize, hit: Vec3, t: f32, big: f32) -> Mat4 {
    if index >= 70 {
        return Mat4::from_scale(Vec3::ZERO);
    }
    let n = index as f32;
    let chance = |k: f32| ((n * k + 1.3).sin() * 4_375.5).rem_euclid(1.0);
    let (a, b, c) = (chance(12.99), chance(78.23), chance(37.72));
    let round = a * std::f32::consts::TAU;
    let speed = v(round.cos(), 0.0, round.sin()) * (0.25 + 0.9 * b * c) * big
        + Vec3::Y * (1.2 + 2.5 * c) * big.sqrt();
    let at = hit + speed * t + Vec3::NEG_Y * (4.9 * t * t);
    let there = if at.y > hit.y - 0.05 { 1.0 } else { 0.0 };
    // A drop, not a streak.
    let size = v(0.8, 0.018 + 0.03 * a, 0.8) * (0.45 + 0.75 * b * b) * there * big;
    Mat4::from_scale_rotation_translation(size, Quat::IDENTITY, at)
}

/// Sliver `index` of the moon's path: far out a flicker of light, near the jetty as broad as a board.
fn sliver(index: usize, pier: &Pier) -> Mat4 {
    let n = index as f32;
    let k = n / f32::from(GLITTER);
    let last = BOARDS[BOARDS.len() - 1].y - 1.15;
    // Closer together near the boards, and none of them of a size to step on.
    let z = last - 4.0 * k.powf(1.25);
    let t = pier.time;
    let near = 1.0 - ease(0.0, 0.5, k);
    // The path goes with the moon; without one these would be nothing but sticks.
    let shines = f32::from(u8::from(!pier.swapped && !pier.through()));
    let out = pier.boards[BOARDS.len() - 1]
        * shines
        * (1.0 - ease(0.75, 1.0, k) * 0.4)
        * (1.0 - ease(0.7, 1.0, k));
    let blink = 0.35 + 0.65 * ((t * (0.9 + 0.13 * n % 0.7) + n * 2.4).sin() * 0.5 + 0.5);
    let wide = (0.50 * near + 0.42 * (1.0 - near)) * (0.65 + 0.35 * (n * 2.7).sin().abs());
    let deep = 0.032;
    let bend = 0.35 * k * (n * 1.9).sin() + 0.1 * (t * 0.5 + n).sin() * k;
    let y = pier.tide.level + 0.035 + 0.02 * (t * 1.2 + z * 1.4).sin();
    let gone = if out < 0.05 { 0.0 } else { 1.0 };
    let size = v(wide * out, 0.3, deep * out * blink) * gone;
    let turn = Quat::from_rotation_y(0.05 * (n * 3.3).sin());
    Mat4::from_scale_rotation_translation(size, turn, v(BOARDS[0].x + bend, y, z))
}

impl Cast {
    /// Puts everything where `pier` has it. `moon` is where the moon in somebody's hands is.
    pub fn draw(&mut self, scene: &mut Scene, pier: &Pier) {
        let film = pier.year == Year::Film;
        if self.lit.is_none() && !film {
            for (nodes, there) in [(&self.today, true), (&self.filmed, false)] {
                for node in nodes {
                    scene.set_visible(*node, there);
                }
            }
        }
        if self.lit != Some(pier.year) {
            self.lit = Some(pier.year);
            self.relight(scene, film);
        }
        self.sky.draw(scene, pier, film);
        self.waves.draw(scene, pier);
        self.things(scene, pier, film);
        self.red.draw(scene, pier, film);
        self.light(scene, pier, film);
        for (index, (figure, manner)) in self.guests.iter().zip(&pier.guests).enumerate() {
            let mut posture = manner.posture();
            if let (2, Hat::Away(t)) = (index, pier.wind.hat) {
                // Off with the wind, round the room and back onto where the head would be.
                let k = ease(0.0, 6.6, t);
                let away = (k * std::f32::consts::PI).sin();
                let round = k * std::f32::consts::TAU;
                posture.hat.0 += v(
                    1.6 * round.sin(),
                    1.3 * away + 0.2 * (t * 5.0).sin() * away,
                    -5.0 * away,
                );
                posture.hat.1 = Quat::from_rotation_y(round * 2.0)
                    * Quat::from_rotation_z(0.6 * away)
                    * posture.hat.1;
            } else {
                let lift =
                    0.06 * pier.wind.blows * (0.6 + 0.4 * (pier.time * 9.0 + index as f32).sin());
                posture.hat.0 += v(0.5 * lift, lift, 0.0);
                posture.hat.1 = Quat::from_rotation_z(-3.0 * lift) * posture.hat.1;
            }
            figure.pose(scene, &posture);
            if index == 1 {
                let up = v(0.0, 0.10, 0.0);
                put(
                    scene,
                    self.props.coin,
                    film && !pier.swapped && !pier.compares(),
                    posture.palm + up,
                    Quat::IDENTITY,
                    Vec3::ONE,
                );
            }
        }
        self.flotsam.draw(scene, pier, moonlight(pier), LAMP);
        water::draw(scene, self.sea, pier, film, moonlight(pier), v4(pier, film));
    }

    /// The set in the light of its year.
    fn relight(&self, scene: &mut Scene, film: bool) {
        let dim = if film { DUSK } else { 1.0 };
        for (node, full) in &self.baked {
            if let Some(mesh) = scene.mesh_mut(*node)
                && let Some(map) = &mut mesh.lightmap
            {
                map.intensity = full * dim;
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.probes * dim;
        }
        for (node, glow) in self.burning {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.material.emissive = if film { glow } else { 0.0 };
            }
        }
        scene.fog = Some(if film {
            Fog::new(0x0b0c0e, 10.0, 80.0)
        } else {
            Fog::new(0xb8b4a6, 14.0, 90.0).with_probe_light(true)
        });
    }

    fn things(&self, scene: &mut Scene, pier: &Pier, film: bool) {
        let t = pier.time;
        let props = &self.props;
        let deck = pier.ferry.deck(pier.tide.level);
        let afloat = film && pier.ferry.afloat();
        for node in props.boat {
            put(scene, node, afloat, deck, Quat::IDENTITY, Vec3::ONE);
        }
        // Made fast to a post of the landing it lies at, by a rope with some slack in it.
        let rope = MOORINGS.into_iter().find_map(|post| {
            let from = deck + v(BOAT.x - 0.06, 0.24, if post.y < 1.0 { -0.95 } else { 0.95 });
            let long = (post - from).length();
            (afloat && long < 1.15 && (post.y - from.y).abs() < 0.75).then_some((from, post, long))
        });
        put(
            scene,
            props.rope,
            rope.is_some(),
            deck,
            Quat::IDENTITY,
            Vec3::ONE,
        );
        if let Some((from, post, long)) = rope {
            // The less of it is stretched the more hangs down; and it hangs down, however it runs.
            let along = (post - from) / long;
            let turn = Quat::from_rotation_y((-along.z).atan2(along.x))
                * Quat::from_rotation_z(along.y.clamp(-1.0, 1.0).asin());
            let slack = ((1.3 - long) * 0.42).clamp(0.05, 0.4);
            put(scene, props.rope, true, from, turn, v(long, slack, 1.0));
        }
        // The rope at the top landing is hooked in, or hangs from its post.
        let post = TOWER + v(-STAIR.1 + 0.05, LANDING_TOP, -STAIR.1 + 0.05);
        let drops = Quat::from_rotation_x(1.35 * ease(0.0, 1.0, pier.gate));
        for (node, down) in props.gate.into_iter().zip([0.0, 0.43]) {
            put(scene, node, true, post - Vec3::Y * down, drops, Vec3::ONE);
        }
        let (reel, turn, aside) = match pier.reel {
            Reel::Lying => (REEL, 0.0, 1.0),
            Reel::Rolling(t) => {
                // It turns to the slide, and goes.
                let on = (t - 0.45).max(0.0);
                let run = 0.35 * on + 0.9 * on * on;
                let hop = 0.22 * ease(1.55, 1.95, run) - 0.5 * (run - 2.6).max(0.0);
                (
                    REEL + v(0.0, hop, -run),
                    -run / 0.2,
                    1.0 - ease(0.0, 0.6, t),
                )
            }
        };
        put(
            scene,
            props.reel,
            film && reel.z > -24.0,
            reel,
            Quat::from_rotation_y(1.25 * aside) * Quat::from_rotation_x(turn),
            Vec3::ONE,
        );
        for (index, node) in props.boards.into_iter().enumerate() {
            put(
                scene,
                node,
                film && pier.boards[index] > 0.0,
                pier.board(index),
                Quat::IDENTITY,
                Vec3::ONE,
            );
        }
        if let Some(mut node) = scene.node_mut_by_id(props.glitter) {
            node.set_visible(film && pier.boards[2] > 0.05);
        }
        if let Some(mesh) = scene.instanced_mesh_mut(props.glitter) {
            mesh.update_matrices(|index, matrix| *matrix = sliver(index, pier));
        }
        let rain = pier.thunder.rain();
        let (hit, since) = pier.splash;
        if let Some(mut node) = scene.node_mut_by_id(props.rings) {
            node.set_visible(film && rain > 0.01);
        }
        if rain > 0.01
            && let Some(mesh) = scene.instanced_mesh_mut(props.rings)
        {
            mesh.update_matrices(|index, matrix| *matrix = bursts(index, pier));
        }
        if let Some(mut node) = scene.node_mut_by_id(props.rain) {
            node.set_visible(film && (rain > 0.01 || since < SPRAYS));
        }
        if rain > 0.01
            && let Some(mesh) = scene.instanced_mesh_mut(props.rain)
        {
            mesh.update_matrices(|index, matrix| *matrix = drop(index, pier));
        } else if since < SPRAYS
            && let Some(mesh) = scene.instanced_mesh_mut(props.rain)
        {
            let big = if matches!(pier.sea, Sea::Flood(..)) {
                2.1
            } else {
                1.0
            };
            mesh.update_matrices(|index, matrix| *matrix = spray(index, hit, since, big));
        }
        if let Some(mut node) = scene.node_mut_by_id(props.drum) {
            node.set_rotation(Quat::from_rotation_x(-pier.wind.angle));
        }
        for part in props.sheet {
            if let Some(mut node) = scene.node_mut_by_id(part) {
                node.set_rotation(Quat::from_rotation_x(pier.thunder.sway()));
            }
        }
        for (node, home, draught) in &props.floats {
            let at = if film {
                pier.lifted(*home, *draught)
            } else {
                *home
            };
            let up = ease(0.0, 0.4, at.y - home.y);
            let rock = Quat::from_rotation_z(0.05 * up * (t * 0.9 + home.x).sin());
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_position(at);
                node.set_rotation(rock);
            }
        }
    }

    /// The lamps that burn while one plays.
    fn light(&self, scene: &mut Scene, pier: &Pier, film: bool) {
        let bright = pier.light();
        let flash = pier.thunder.glow();
        let (at, glow) = moonlight(pier);
        let deck = pier.ferry.deck(pier.tide.level);
        if let [key, rim, beam, canvas, house, ..] = scene.spot_lights_mut() {
            if film {
                let way = (KEY.1 - KEY.0).normalize_or(Vec3::NEG_Y);
                key.position = KEY.0 + way * 0.62;
                key.direction = way;
                key.color = [1.0, 0.95, 0.86];
                key.intensity = 380.0;
                key.outer_angle = 0.74;
                key.inner_angle = 0.40;
                rim.intensity = 170.0 + 500.0 * flash;
                let near = match pier.sky {
                    Sky::Struck(..) => 0.12,
                    // The seam is all it looks at once the moon is off its wire.
                    _ if pier.swapped => 1.15,
                    _ => 1.0,
                };
                beam.intensity = 190.0 * bright * near;
                beam.direction = (pier.aim - LAMP).normalize_or(Vec3::NEG_Z);
                canvas.intensity = 170.0 + 1100.0 * flash;
                // The light comes back off the first water, all over the hall.
                let t = pier.time;
                let ripple =
                    pier.knocks() * (0.5 + 0.28 * (t * 9.0).sin() + 0.22 * (t * 14.3 + 1.0).sin());
                canvas.intensity += 420.0 * ripple;
                house.intensity = 190.0 + 420.0 * flash + 330.0 * ripple;
            } else {
                key.position = v(9.4, 16.5, -6.2);
                key.direction = (v(-1.6, -1.0, -0.4) - key.position).normalize_or(Vec3::NEG_Y);
                key.color = [1.0, 0.83, 0.60];
                key.intensity = 2100.0;
                key.outer_angle = 0.34;
                key.inner_angle = 0.30;
                rim.intensity = 0.0;
                beam.intensity = 0.0;
                canvas.intensity = 0.0;
                house.intensity = 0.0;
            }
        }
        if let [moon, lamp, boat, ..] = scene.point_lights_mut() {
            let on = f32::from(u8::from(film));
            // In flight it grows towards its lamp.
            let (ahead, strong) = if matches!(pier.sky, Sky::Struck(..)) {
                (2.4, 5.0)
            } else {
                (0.9, 9.0)
            };
            // In a hand it is never far from a rail, and right over the moon it would burn its top: up
            // here it is far enough from all of them.
            let held = pier.swapped && pier.sky == Sky::Whole;
            (moon.position, moon.intensity) = if held {
                (at + v(0.0, 1.15, 0.0), on * 2.4 * pier.moon_there)
            } else {
                (at + v(0.0, 0.0, ahead), on * strong * glow)
            };
            lamp.position = LAMP;
            lamp.intensity = on * 14.0 * bright;
            if let Sky::Torn(t) = pier.sky {
                boat.position = BULB - Vec3::Y * 0.14;
                boat.intensity = on * 7.0 * ease(0.0, 0.8, t);
            } else {
                boat.position = deck + v(0.3, 1.35, -BOAT.y + 0.1);
                boat.intensity = on
                    * match (pier.sea, pier.sky) {
                        (Sea::Painted, _) => 0.0,
                        (_, Sky::Struck(..)) => 0.3,
                        _ => 1.6,
                    };
            }
        }
    }
}

/// Where the moon shines from and how brightly.
fn moonlight(pier: &Pier) -> (Vec3, f32) {
    match pier.sky {
        Sky::Struck(from, t) => (super::state::flight(from, t / super::state::FLIGHT), 0.1),
        Sky::Torn(_) => (MOON, 0.0),
        Sky::Whole if pier.swapped => (pier.moon, pier.moon_there * 0.42),
        Sky::Whole => (MOON, 1.0),
    }
}

/// How bright the canvas, the hall and the lighthouse are to the water, and the hard lamp.
fn v4(pier: &Pier, film: bool) -> [f32; 4] {
    let on = f32::from(u8::from(film));
    [
        0.42 + 2.2 * pier.thunder.glow(),
        1.0,
        0.55 + 0.25 * pier.light(),
        on,
    ]
}
