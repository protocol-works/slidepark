//! What grows round the way of the last tram: petals of lead and glass all along the walls of the shed, a rose in
//! the round window over the doors, the tunnel its windows become ([`super::tunnel`]), and the long funnel that goes on
//! from there over the hill, with neon wound round it and a spiral at its end. All of it glows and turns, and nothing of it is quick.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::shell::OCULUS;
use super::super::{HALF_L, TRACKS, TRAM_Z};
use super::path::axis;
use super::petals::{self, Petal};
use super::state::{ease, leave};
use super::tunnel::{self, Leaving, Tunnel};

use super::glass;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things;
use crate::neon::{Neon, Shape, Turns, hue};
use crate::vision::{Bloom, Stuff, pane_colour, petals as in_glass};

/// How bright what grows outside is, and how bright the petals in the shed.
const GLOWS: f32 = 1.5;
const WITHIN: f32 = 1.2;
/// How much the lead glows by itself, so that it is dark before the night, but no hole in it.
const LEAD: f32 = 0.011;
/// Every so many-th petal has a tube round it.
const EDGED: usize = 3;
/// How bright the lamps are that wander, for all of them.
const WANDERS: f32 = 0.6;
/// The funnel: where it opens and where it ends, metres out along the axis, and how wide it is there.
const FUNNEL: [(f32, f32); 2] = [(19.0, 10.6), (134.0, 5.4)];
/// Where the spiral hangs behind it, and the light in it.
const SPIRAL: f32 = 140.0;
const END: f32 = 72.0;
/// The lamps that wander through the shed: the colour of each, how bright it is, and its rounds. They come in by
/// the doors, but for the last two, which come from the far end.
const LAMPS: [(f32, f32, (Vec3, Vec3)); 6] = [
    // Above the pieces of the floor that hang there, which it would burn out.
    (0.82, 3.6, (Vec3::new(TRACKS[0], 5.5, -15.0), Vec3::new(2.2, 0.8, 3.4))),
    // Through the saloon of the car, up and down between the straps: see [`ABOARD`].
    (0.36, 1.5, (Vec3::new(TRACKS[1], 2.52, TRAM_Z), Vec3::new(0.34, 0.10, 3.3))),
    (0.56, 2.4, (Vec3::new(TRACKS[0], 5.2, -8.5), Vec3::new(2.4, 0.9, 4.2))),
    (0.22, 2.6, (Vec3::new(4.9, 5.4, -4.0), Vec3::new(1.2, 0.9, 5.5))),
    (0.12, 5.0, (Vec3::new(-2.6, 3.4, 9.5), Vec3::new(3.0, 0.9, 6.0))),
    (0.88, 5.0, (Vec3::new(2.6, 3.4, 7.0), Vec3::new(3.0, 0.9, 6.5))),
];

/// Which of them is in the car, how far its light goes, and in how many seconds its colour goes from
/// that of the leaves to that of the funnel and back: the ride has both, and no red.
const ABOARD: usize = 1;
const REACHES: f32 = 3.4;
/// And which is below it when the ride takes over.
const BELOW: usize = 2;
const CHANGES: f32 = 34.0;
/// The colour of the tubes nearest to the car when the ride takes over.
const NEAR: f32 = 0.70;

/// All of it.
pub struct Blooms {
    neon: Neon,
    /// The rose, the funnel, the spiral and the light before it, and when each of them comes.
    grown: [(NodeId, f32, f32); 4],
    iron: NodeId,
    glass: NodeId,
    petals: Vec<Petal>,
    tunnel: Tunnel,
    /// The leaves round its windows, which come after the petals in the same mesh.
    leaves: Vec<(usize, Mat4)>,
    /// The tubes round some of them, and which those are.
    tubes: NodeId,
    edged: Vec<Petal>,
    lamps: Vec<usize>,
    /// Whether the funnel is anywhere else than where it grew.
    swung: bool,
}

/// A place along the axis, looking back at the shed.
fn along(w: f32) -> Transform {
    let back = (axis(0.0) - axis(w)).normalize_or(Vec3::Z);
    Transform {
        rotation: Quat::from_rotation_arc(Vec3::Z, back),
        ..Transform::from_translation(axis(w))
    }
}

/// The colours of the glass of the funnel, ring after ring from the mouth on: amber, rose, green.
const BANDS: [f32; 9] = [0.60, 0.42, 0.41, 0.24, 0.42, 0.58, 0.62, 0.42, 0.30];

/// The colour of the light at its far end, on that wheel.
const WARM: f32 = 0.60;

/// The long funnel, seen from its far end, which is where the axis Z begins: petals from the mouth on, laced where it
/// is far away, and neon wound round them.
fn funnel() -> (Vec<(Mat4, f32, f32)>, Shape) {
    let [(near, mouth), (far, end)] = FUNNEL;
    let long = axis(near).distance(axis(far));
    let wide = |k: f32| mouth + (end - mouth) * k.powf(0.7);
    let line: Vec<Vec2> = (0..=24)
        .map(|i| {
            let k = i as f32 / 24.0;
            Vec2::new(wide(k), long * (1.0 - k))
        })
        .collect();
    const FOLDS: usize = 26;
    let whole = Bloom::over(&line, FOLDS as u32, 1.5, 0.0, (0.0, 0.0));
    let lace = (whole.places().enumerate())
        .filter(|(nth, _)| {
            let ring = nth / FOLDS;
            // Whole at first, and then two rows of every four, and between them the night.
            ring < 18 || ring % 4 < 2
        })
        .map(|(nth, (at, _))| {
            // The light is at its far end: the nearer the glass is to that, the more of it comes through, and the
            // warmer that is.
            let far = (1.0 - at.w_axis.z / long).clamp(0.0, 1.0);
            let own = BANDS[(nth / FOLDS) % BANDS.len()];
            (at, own + (WARM - own) * 0.6 * far, 0.7 + 1.6 * far)
        })
        .collect();
    let mut shape = Shape::default();
    const STRANDS: u32 = 4;
    const STEPS: u32 = 110;
    for strand in 0..STRANDS {
        let points: Vec<Vec3> = (0..=STEPS)
            .map(|i| {
                let k = i as f32 / STEPS as f32;
                let turn = (strand as f32 / STRANDS as f32 + 1.9 * k) * TAU;
                (Vec2::from_angle(turn) * (wide(k) - 0.25)).extend(long * (1.0 - k))
            })
            .collect();
        let hue = 0.42 + 0.18 * (strand % 2) as f32;
        shape.tube(&points, hue, hue + 0.30);
    }
    const RINGS: u32 = 9;
    for ring in 0..=RINGS {
        let k = ring as f32 / RINGS as f32;
        let points: Vec<Vec3> = (0..=56_u32)
            .map(|i| {
                let turn = Vec2::from_angle(i as f32 / 56.0 * TAU);
                (turn * (wide(k) - 0.1)).extend(long * (1.0 - k))
            })
            .collect();
        shape.tube(&points, 0.44 + 0.3 * k, 0.48 + 0.3 * k);
    }
    (lace, shape)
}

/// The iron the mouth of the funnel is held in: a wheel of lattice, in the coordinates of [`funnel`].
fn mouth() -> Parts {
    let [(near, wide), (far, _)] = FUNNEL;
    let long = axis(near).distance(axis(far));
    const BAYS: u32 = 44;
    let on = |i: u32, r: f32, z: f32| (Vec2::from_angle(i as f32 / BAYS as f32 * TAU) * (wide + r)).extend(long + z);
    let mut iron = Parts::new();
    for i in 0..BAYS {
        let j = i + 1;
        for (r, z) in [(0.05, 0.35), (0.95, 0.35), (0.05, -0.75), (0.95, -0.75)] {
            iron.rod(on(i, r, z), on(j, r, z), 0.075, 6);
        }
        let (a, b) = if i % 2 == 0 { (0.05, 0.95) } else { (0.95, 0.05) };
        iron.rod(on(i, a, 0.35), on(j, b, 0.35), 0.045, 5)
            .rod(on(i, a, -0.75), on(j, b, -0.75), 0.045, 5)
            .rod(on(i, 0.05, -0.75), on(i, 0.05, 0.35), 0.05, 5)
            .rod(on(i, 0.95, -0.75), on(j, 0.95, 0.35), 0.045, 5);
    }
    iron
}

/// The light at the far end of the funnel: round, warm and without an edge. Uniform 0 = (how bright).
const LIGHT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let off = clamp(1.0 - length(in.uv * 2.0 - 1.0), 0.0, 1.0);
    let glow = 0.20 * off * off + 0.55 * pow(off, 7.0);
    return vec4<f32>(vec3<f32>(1.0, 0.50, 0.20) * glow * model.custom[0].x * (1.0 - model.custom[15].w), 1.0);
}
"#;

/// Hangs that light.
fn light_at_the_end(scene: &mut Scene) -> NodeId {
    let mut pane = Parts::new();
    pane.card(Vec3::ZERO, Vec3::X * 8.0, Vec3::Y * 8.0, [0.0, 0.0, 1.0, 1.0]);
    let shader = ShaderMaterial::from_fragment(LIGHT_WGSL).additive().with_double_sided(true);
    let at = along(END);
    scene.add(
        Mesh::from_shader(Geometry::custom(pane.mesh()), shader)
            .with_name("late-light")
            .with_position(at.position)
            .with_rotation(at.rotation)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    )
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
        // Lead: grey, and never quite dark.
        let lead = stuff.with_frames(
            stuff.iron.with_color_hex(0xc6c4c0).with_metallic(0.35).with_roughness(0.42).with_clearcoat(0.0, 0.2),
        );
        // The funnel over the hill.
        let (lace, shape) = funnel();
        let long = neon.hang(scene, &shape, 0.12, along(FUNNEL[1].0), round(tunnel::TURNS));
        let on: Vec<Mat4> = lace.iter().map(|(at, ..)| *at).collect();
        let (iron, mut glass) = in_glass(&lead, &on);
        for (i, (_, turn, clear)) in lace.iter().enumerate() {
            glass.set_color_at(i, pane_colour(*turn, i as u32).map(|c| c * clear));
        }
        let iron = scene.add_instanced_mesh(iron.with_cast_shadow(false));
        neon.dress(scene, iron, 0.0);
        let glass = scene.add_instanced_mesh(glass);
        neon.dress(scene, glass, GLOWS * 1.6);
        let held = mouth().spawn(scene, lead.iron, "late-mouth", Pose3::new(Vec3::ZERO, Quat::IDENTITY));
        things::tiny(scene, held);
        neon.dress(scene, held, 0.0);
        let spiral = Shape::spiral(15.0, 5, 1.9, 16.0, 0.44);
        let spiral = neon.hang(scene, &spiral, 0.34, along(SPIRAL), round(-52.0));

        let light = light_at_the_end(scene);

        let (tunnel, leaves) = Tunnel::new(scene, lead.iron.with_emissive(LEAD), windows);
        let all = petals::all(&super::bunting::flags());
        let folded: Vec<Mat4> = (all.iter().map(|petal| petal.at(0.0)))
            .chain(leaves.all.iter().map(|leaf| tunnel.leaf(leaf)))
            .collect();
        let lit = crate::assets::register(scene, &glass::lit());
        let lead = Stuff { iron: lead.iron.with_emissive(LEAD), glass: lead.glass.with_emissive_map(lit) };
        let (iron, mut glass) = in_glass(&lead, &folded);
        for (i, colour) in leaves.colours.iter().enumerate() {
            glass.set_color_at(all.len() + i, colour.map(|c| c * 0.8));
        }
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
        let edged: Vec<Petal> = all.iter().enumerate().filter(|(i, _)| i % EDGED == 1).map(|(_, petal)| *petal).collect();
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
            .enumerate()
            .map(|(i, (turn, ..))| {
                let [r, g, b, _] = hue(*turn);
                let far = if i == ABOARD { REACHES } else { 11.0 };
                let mut lamp = PointLight::new(Vec3::ZERO, 0xffffff, 0.0, far);
                lamp.color = [r, g, b];
                scene.add_point_light(lamp)
            })
            .collect();
        let blooms = Self {
            neon,
            grown: [
                (rose, 6.4, 3.0),
                (long, 3.4, 8.0),
                (spiral, 3.0, 7.0),
                (light, 5.0, 8.0),
            ],
            iron,
            glass,
            petals: all,
            tunnel,
            leaves: leaves.all,
            tubes,
            edged,
            lamps,
            swung: false,
        };
        blooms.hide(scene);
        blooms
    }

    /// Everything that has to be out of sight when it is another year.
    pub fn hide(&self, scene: &mut Scene) {
        self.tunnel.hide(scene);
        for node in (self.grown.iter().map(|(node, ..)| *node)).chain([self.iron, self.glass, self.tubes]) {
            scene.set_visible(node, false);
        }
        for lamp in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*lamp) {
                light.intensity = 0.0;
            }
        }
    }

    /// What goes on being there when the shed falls away: all of it but the rose in its wall.
    pub fn stays(&self) -> Vec<NodeId> {
        let [_, long, spiral, light] = self.grown.map(|(node, ..)| node);
        [long, spiral, light, self.iron, self.glass, self.tubes].into_iter().chain(self.tunnel.nodes()).collect()
    }

    /// The rose.
    pub fn rose(&self) -> NodeId {
        self.grown[0].0
    }

    /// Draws it `t` seconds after the car let go, which is so far from where it stood, at `time`, or on its way out.
    pub fn draw(&mut self, scene: &mut Scene, (t, time): (f32, f32), moved: Vec3, leaving: Option<Leaving>) {
        let drives = leaving.map_or(0.0, |leaving| leaving.drives);
        let fallen = leave::fallen(drives)[0];
        for (node, from, takes) in self.grown {
            let k = ease((t - from) / takes);
            // On the way out it draws away in front of the car, until it is a point.
            let k = k * (1.0 - ease((drives - 4.5) / 6.0));
            scene.set_visible(node, k > 0.0);
            if let Some(place) = scene.transform_mut(node) {
                place.scale = Vec3::splat(k.max(1e-3));
            }
        }
        // The night closes round the car, and what is far ahead goes out.
        let lit = 1.0 - ease((drives - 6.4) / 4.2);
        if let Some(shader) = scene.shader_mut(self.grown[3].0) {
            shader.uniforms[0][0] = ease((t - 5.0) / 8.0) * lit;
        }
        self.neon.run(scene, time, 0.8 * ease((t - 1.5) / 2.0) * lit);
        if leaving.is_some() {
            let k = ease(drives / 5.0);
            for ((node, ..), w) in self.grown.into_iter().skip(1).zip([FUNNEL[1].0, SPIRAL, END]) {
                if let Some(place) = scene.transform_mut(node) {
                    swung(place, w, k);
                }
            }
        } else if self.swung {
            for ((node, ..), w) in self.grown.into_iter().skip(1).zip([FUNNEL[1].0, SPIRAL, END]) {
                if let Some(place) = scene.transform_mut(node) {
                    place.position = along(w).position;
                }
            }
        }
        self.swung = leaving.is_some();
        let open = t > 3.4;
        self.tunnel.draw(scene, t, leaving);
        for (node, petals) in [(self.iron, &self.petals), (self.glass, &self.petals), (self.tubes, &self.edged)] {
            scene.set_visible(node, open);
            if let Some(mesh) = scene.instanced_mesh_mut(node).filter(|_| open) {
                mesh.refit_matrices(|index, matrix| {
                    if let Some(petal) = petals.get(index) {
                        *matrix = petal.at(t);
                        matrix.w_axis.y += fallen * petal.goes();
                    } else if let Some(leaf) = self.leaves.get(index - petals.len()) {
                        *matrix = self.tunnel.leaf(leaf);
                    }
                });
            }
        }
        for (node, bright) in [(self.glass, WITHIN), (self.tubes, 2.6)] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.material.emissive = bright * ease((t - 3.4) / 4.0);
            }
        }
        for (i, (lamp, (turn, bright, (middle, wide)))) in self.lamps.iter().zip(LAMPS).enumerate() {
            let own = i as f32 / LAMPS.len() as f32;
            let round = (own + time / 44.0) * TAU;
            let (sin, cos) = round.sin_cos();
            // Only once it is dark.
            let from = if i < 4 { 6.5 } else { 7.0 };
            if let Some(light) = scene.point_lights_mut().get_mut(*lamp) {
                let way = Vec3::new(cos, (round * 2.0).sin(), -sin * cos.abs().max(0.4));
                light.position = middle + wide * way;
                if i == ABOARD {
                    // It goes the length of the car and back in a quarter of a minute.
                    let along = (time / 17.0 * TAU).sin();
                    let aside = Vec3::new((time / 11.0 * TAU).sin(), (time / 7.0 * TAU).sin(), along);
                    light.position = middle + wide * aside + moved;
                    // While the lamps are out only the tubes outside light the car: as they do when the ride takes over.
                    let closes = ease((drives - 7.0) / 3.4);
                    light.position = light.position.lerp(middle + Vec3::new(0.0, -0.9, -1.0) + moved, closes);
                    light.range = REACHES + 1.0 * closes;
                    let own = 0.70 + 0.23 * (time / CHANGES * TAU).sin();
                    let [r, g, b, _] = hue(own + (NEAR - own) * closes);
                    light.color = [r, g, b];
                }
                let closes = ease((drives - 7.0) / 3.4);
                let stays = if i == ABOARD { 1.0 - 0.7 * closes } else { 1.0 - ease((drives - 1.0) / 4.0) };
                light.intensity = WANDERS * bright * ease((t - from) / 5.0) * stays;
                if i == BELOW {
                    // By then the tubes of the ride light the car from beside it and from below: so does this one.
                    let under = drives > 6.0;
                    let [r, g, b, _] = hue(if under { NEAR } else { turn });
                    light.color = [r, g, b];
                    light.range = if under { 6.5 } else { 11.0 };
                    if under {
                        light.position = LAMPS[ABOARD].2.0 + Vec3::new(0.0, -2.1, -1.0) + moved;
                        light.intensity = 0.7 * closes;
                    }
                }
            }
        }
    }
}

/// What is `at` its place along the axis, `far` out, on its way round to straight before the car, by `k`: the funnel is
/// not to be in its way.
fn swung(place: &mut Transform, w: f32, k: f32) {
    let own = along(w);
    let to = Vec3::new(TRACKS[1], 3.2, -HALF_L - 0.6 - w);
    place.position = own.position.lerp(to, k);
    place.rotation = own.rotation.slerp(Quat::IDENTITY, k) * own.rotation.inverse() * place.rotation;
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
