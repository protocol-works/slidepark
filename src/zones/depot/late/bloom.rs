//! What grows round the way of the last tram: petals of lead and glass all along the walls of the shed, a rose in
//! the round window over the doors, a tunnel of them some way out, and the long funnel over the hill, with neon in its leading and a spiral at its end. All of it glows and turns,
//! and nothing of it is quick.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::shell::OCULUS;
use super::super::{HALF_L, TRACKS, TRAM_Z};
use super::path::axis;
use super::petals::{self, Petal};
use super::state::ease;
use crate::interact::kit::plain;
use crate::neon::{Neon, Shape, Turns, hue};
use crate::vision::{Bloom, Stuff, pane_colour, petals as in_glass};

/// How bright what grows outside is, and how bright the petals in the shed.
const GLOWS: f32 = 1.5;
const WITHIN: f32 = 0.85;
/// The funnel: where it opens and where it ends, metres out along the axis, and how wide it is there.
const FUNNEL: [(f32, f32); 2] = [(27.0, 9.6), (134.0, 5.4)];
/// The lamps that wander through the shed: the colour of each, how bright it is, and its rounds. They come in by
/// the doors, but for the last two, which come from the far end.
const LAMPS: [(f32, f32, (Vec3, Vec3)); 6] = [
    // Above the pieces of the floor that hang there, which it would burn out.
    (0.82, 3.6, (Vec3::new(TRACKS[0], 5.5, -15.0), Vec3::new(2.2, 0.8, 3.4))),
    (0.36, 3.0, (Vec3::new(TRACKS[1] - 0.4, 3.9, TRAM_Z), Vec3::new(2.4, 1.2, 5.2))),
    (0.56, 2.4, (Vec3::new(TRACKS[0], 5.2, -8.5), Vec3::new(2.4, 0.9, 4.2))),
    (0.22, 2.6, (Vec3::new(4.9, 5.4, -4.0), Vec3::new(1.2, 0.9, 5.5))),
    (0.12, 3.8, (Vec3::new(-2.6, 5.6, 9.5), Vec3::new(3.0, 0.9, 6.0))),
    (0.88, 3.8, (Vec3::new(2.6, 5.6, 7.0), Vec3::new(3.0, 0.9, 6.5))),
];

/// All of it.
pub struct Blooms {
    neon: Neon,
    /// The rose, the tunnel, the funnel and the spiral, and when each of them comes.
    grown: [(NodeId, f32, f32); 4],
    iron: NodeId,
    glass: NodeId,
    petals: Vec<Petal>,
    /// The tubes round some of them, and which those are.
    tubes: NodeId,
    edged: Vec<Petal>,
    lamps: Vec<usize>,
}

/// A place along the axis, looking back at the shed.
fn along(w: f32) -> Transform {
    let back = (axis(0.0) - axis(w)).normalize_or(Vec3::Z);
    Transform {
        rotation: Quat::from_rotation_arc(Vec3::Z, back),
        ..Transform::from_translation(axis(w))
    }
}

/// The long funnel, seen from its far end, which is where the axis Z begins: a lace of petals, and neon.
fn funnel() -> (Vec<(Mat4, f32)>, Shape) {
    let [(near, mouth), (far, end)] = FUNNEL;
    let long = axis(near).distance(axis(far));
    let wide = |k: f32| mouth + (end - mouth) * k.powf(0.7);
    let line: Vec<Vec2> = (0..=24)
        .map(|i| {
            let k = i as f32 / 24.0;
            Vec2::new(wide(k), long * (1.0 - k))
        })
        .collect();
    const FOLDS: u32 = 22;
    // Two rows of every five, and between them the night.
    let lace = (Bloom::over(&line, FOLDS, 1.7, 0.0, (0.58, 1.04)).laced(FOLDS, (2, 5)).places()).collect();
    let mut shape = Shape::default();
    const STRANDS: u32 = 7;
    const STEPS: u32 = 110;
    for strand in 0..STRANDS {
        let points: Vec<Vec3> = (0..=STEPS)
            .map(|i| {
                let k = i as f32 / STEPS as f32;
                let turn = (strand as f32 / STRANDS as f32 + 1.9 * k) * TAU;
                (Vec2::from_angle(turn) * (wide(k) - 0.25)).extend(long * (1.0 - k))
            })
            .collect();
        let hue = 0.50 + 0.14 * (strand % 2) as f32;
        shape.tube(&points, hue, hue + 0.42);
    }
    const RINGS: u32 = 13;
    for ring in 0..=RINGS {
        let k = ring as f32 / RINGS as f32;
        let points: Vec<Vec3> = (0..=40_u32)
            .map(|i| {
                let turn = Vec2::from_angle(i as f32 / 40.0 * TAU);
                (turn * (wide(k) - 0.1)).extend(long * (1.0 - k))
            })
            .collect();
        shape.tube(&points, 0.62 + 0.34 * k, 0.72 + 0.34 * k);
    }
    (lace, shape)
}

impl Blooms {
    /// Builds all of it, folded and dark.
    pub fn new(scene: &mut Scene, stuff: &Stuff, windows: &[(f32, f32)]) -> Self {
        let mut neon = Neon::default();
        let round = |seconds: f32| Turns {
            round: Vec3::Z,
            seconds,
        };
        // The rose, in the round window.
        let place = Transform::from_translation(Vec3::new(0.0, OCULUS.0, -HALF_L - 0.12));
        let (rose, _) = Bloom::rose(OCULUS.1 * 0.97, 16, (0.44, 0.78)).raise(
            scene,
            &mut neon,
            stuff,
            (0.012, 2, GLOWS * 0.5),
            place,
            round(70.0),
        );
        // The tunnel: some way out, round the way of the empty track, wider and wider towards the funnel, and open
        // enough to see that behind it.
        const LONG: f32 = 17.0;
        let line: Vec<Vec2> = (0..=8)
            .map(|i| {
                let k = i as f32 / 8.0;
                Vec2::new(4.9 + 3.3 * k, -LONG * k)
            })
            .collect();
        let throat = Bloom::over(&line, 18, 1.75, 0.18, (0.84, 0.52)).laced(18, (1, 3));
        let (tunnel, _) = throat.raise(
            scene,
            &mut neon,
            stuff,
            (0.04, 2, GLOWS),
            along(6.0),
            round(-64.0),
        );
        // The funnel over the hill.
        let (lace, shape) = funnel();
        let long = neon.hang(scene, &shape, 0.17, along(FUNNEL[1].0), round(90.0));
        let on: Vec<Mat4> = lace.iter().map(|(at, _)| *at).collect();
        let (iron, mut glass) = in_glass(stuff, &on);
        for (i, (_, turn)) in lace.iter().enumerate() {
            glass.set_color_at(i, pane_colour(*turn, i as u32));
        }
        let iron = scene.add_instanced_mesh(iron.with_cast_shadow(false));
        neon.dress(scene, iron, 0.0);
        let glass = scene.add_instanced_mesh(glass);
        neon.dress(scene, glass, GLOWS * 1.6);
        let spiral = Shape::spiral(15.0, 5, 1.9, 16.0, 0.44);
        let spiral = neon.hang(scene, &spiral, 0.34, along(140.0), round(-52.0));

        let all = petals::all(windows, &super::bunting::flags());
        let folded: Vec<Mat4> = all.iter().map(|petal| petal.at(0.0)).collect();
        // Lead: grey, and never quite dark.
        let lead = stuff.with_frames(
            stuff.iron.with_color_hex(0xc6c4c0).with_metallic(0.35).with_roughness(0.42).with_clearcoat(0.0, 0.2),
        );
        let (iron, mut glass) = in_glass(&lead, &folded);
        for (i, petal) in all.iter().enumerate() {
            let pane = pane_colour(petal.hue, 7000 + i as u32);
            // Some have the lamp right behind them, and some have next to none.
            let own = relic::core::math::hash(i as i32, 611);
            glass.set_color_at(i, pane.map(|c| c * petal.clear * (0.35 + 1.15 * own * own)));
        }
        let ready = |mesh: InstancedMesh| {
            mesh.with_cast_shadow(false)
                .with_reflect_in_mirrors(true)
        };
        let iron = scene.add_instanced_mesh(ready(iron));
        let glass = scene.add_instanced_mesh(ready(glass));
        // Now and then one has a tube round it.
        let edged: Vec<Petal> = all.iter().enumerate().filter(|(i, _)| i % 6 == 2).map(|(_, petal)| *petal).collect();
        let mut tubes = InstancedMesh::from_matrices(
            Geometry::custom(petals::edge()),
            plain(0xffffff, 1.0, 0.0),
            edged.iter().map(|petal| petal.at(0.0)),
        );
        for (i, petal) in edged.iter().enumerate() {
            let [r, g, b, _] = hue(petal.hue + 0.12);
            tubes.set_color_at(i, [r, g, b]);
        }
        let tubes = scene.add_instanced_mesh(ready(tubes.with_name("late-edges")).with_reflect_in_mirrors(false));
        let lamps = (LAMPS.iter())
            .map(|(turn, ..)| {
                let [r, g, b, _] = hue(*turn);
                let mut lamp = PointLight::new(Vec3::ZERO, 0xffffff, 0.0, 11.0);
                lamp.color = [r, g, b];
                scene.add_point_light(lamp)
            })
            .collect();
        let blooms = Self {
            neon,
            grown: [
                (rose, 6.4, 3.0),
                (tunnel, 5.2, 7.0),
                (long, 3.4, 8.0),
                (spiral, 3.0, 7.0),
            ],
            iron,
            glass,
            petals: all,
            tubes,
            edged,
            lamps,
        };
        blooms.hide(scene);
        blooms
    }

    /// Everything that has to be out of sight when it is another year.
    pub fn hide(&self, scene: &mut Scene) {
        for node in (self.grown.iter().map(|(node, ..)| *node)).chain([self.iron, self.glass, self.tubes]) {
            scene.set_visible(node, false);
        }
        for lamp in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*lamp) {
                light.intensity = 0.0;
            }
        }
    }

    /// Draws it `t` seconds after the car let go, at `time`.
    pub fn draw(&mut self, scene: &mut Scene, t: f32, time: f32) {
        for (node, from, takes) in self.grown {
            let k = ease((t - from) / takes);
            scene.set_visible(node, k > 0.0);
            if let Some(place) = scene.transform_mut(node) {
                place.scale = Vec3::splat(k.max(1e-3));
            }
        }
        self.neon.run(scene, time, 0.8 * ease((t - 1.5) / 2.0));
        let open = t > 3.4;
        for (node, petals) in [(self.iron, &self.petals), (self.glass, &self.petals), (self.tubes, &self.edged)] {
            scene.set_visible(node, open);
            if let Some(mesh) = scene.instanced_mesh_mut(node).filter(|_| open) {
                mesh.refit_matrices(|index, matrix| {
                    if let Some(petal) = petals.get(index) {
                        *matrix = petal.at(t);
                    }
                });
            }
        }
        for (node, bright) in [(self.glass, WITHIN), (self.tubes, 2.6)] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.material.emissive = bright * ease((t - 3.4) / 4.0);
            }
        }
        for (i, (lamp, (_, bright, (middle, wide)))) in self.lamps.iter().zip(LAMPS).enumerate() {
            let own = i as f32 / LAMPS.len() as f32;
            let round = (own + time / 44.0) * TAU;
            let (sin, cos) = round.sin_cos();
            // Only once it is dark.
            let from = if i < 4 { 6.5 } else { 8.5 };
            if let Some(light) = scene.point_lights_mut().get_mut(*lamp) {
                let way = Vec3::new(cos, (round * 2.0).sin(), -sin * cos.abs().max(0.4));
                light.position = middle + wide * way;
                light.intensity = bright * ease((t - from) / 5.0);
            }
        }
    }
}

/// How the light of the evening goes as the night comes in, `0.0..=1.0`. It is gone before the roof goes.
pub fn dusk(t: f32) -> f32 {
    ease((t - 0.8) / 6.4)
}

#[cfg(test)]
mod tests {
    use super::super::path;
    use super::super::path::WALL;
    use super::*;

    #[test]
    fn the_rails_run_inside_the_funnel() {
        let [(near, mouth), (far, end)] = FUNNEL;
        let done = path::Tear::DONE;
        for track in 0..2 {
            for step in 0..200 {
                let d = step as f32;
                let (at, _) = path::at(track, d.min(path::LONG), done);
                let w = WALL - at.z;
                if !(near..far).contains(&w) {
                    continue;
                }
                let k = (w - near) / (far - near);
                let wide = mouth + (end - mouth) * k.powf(0.7);
                let off = (at - axis(w)).length();
                assert!(off + 1.1 < wide, "{off} of {wide} at {w}");
            }
        }
    }
}
