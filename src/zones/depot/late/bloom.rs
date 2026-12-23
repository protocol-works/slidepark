//! What grows round the way of the last tram: petals of iron and glass that open out of both doorways into
//! the shed, row upon row, a rose in the round window over them, a tunnel of them outside the door, and the
//! long funnel over the hill, with neon in its leading and a spiral at its end. All of it glows and turns,
//! and nothing of it is quick.

use std::f32::consts::{PI, TAU};

use relic::core::math::hash;
use relic::prelude::*;

use super::super::shell::OCULUS;
use super::super::{DOOR_HALF, DOOR_SPRING, HALF_L, TRACKS, TRAM_Z};
use super::path::{WALL, axis};
use super::state::ease;
use crate::neon::{Neon, Shape, Turns, hue};
use crate::vision::{Bloom, Stuff, pane_colour, petals};

/// How bright the petals are at the doors, and the others.
const GLOWS: f32 = 1.5;
/// The rows of petals round a doorway: how far out of its edge and how far along the shed each has its
/// middle, how far it leans out of the way through the door, in radians, and how wide its petals are.
const ROWS: [(f32, f32, f32, f32); 6] = [
    (-0.02, WALL + 0.10, 0.00, 0.34),
    (0.02, WALL + 0.52, 0.10, 0.38),
    (0.16, WALL + 0.98, 0.42, 0.44),
    (0.46, WALL + 1.38, 0.80, 0.52),
    (0.90, WALL + 1.68, 1.12, 0.60),
    (1.42, WALL + 1.86, 1.40, 0.66),
];
/// How much longer than wide they are.
const SLIM: f32 = 1.75;
/// The funnel: where it opens and where it ends, metres out along the axis, and how wide it is there.
const FUNNEL: [(f32, f32); 2] = [(27.0, 9.6), (134.0, 5.4)];
/// The lamps that wander through the shed: how many, and how bright.
const LAMPS: usize = 5;
const BRIGHT: f32 = 5.2;

/// A petal by a doorway: where it is hinged, and how.
#[derive(Clone, Copy, Debug)]
struct Petal {
    /// Its lower tip.
    root: Vec3,
    /// Which way is out of the doorway there.
    out: Vec3,
    /// Along the edge of the doorway.
    across: Vec3,
    lean: f32,
    wide: f32,
    row: usize,
    own: f32,
}

/// All of it.
pub struct Blooms {
    neon: Neon,
    /// The rose, the tunnel, the funnel and the spiral, and when each of them comes.
    grown: [(NodeId, f32, f32); 4],
    iron: NodeId,
    glass: NodeId,
    petals: Vec<Petal>,
    lamps: Vec<usize>,
}

/// A point of the outline of a doorway `far` out of its edge, `s` of the way round it from the floor on
/// the left to the floor on the right: where it is, and which way is out.
fn outline(far: f32, s: f32) -> (Vec2, Vec2) {
    let r = DOOR_HALF + far;
    let (jamb, arch) = (DOOR_SPRING, PI * r);
    let at = s * (jamb * 2.0 + arch);
    if at < jamb {
        (Vec2::new(-r, at), Vec2::NEG_X)
    } else if at < jamb + arch {
        let out = Vec2::from_angle(PI - (at - jamb) / r);
        (Vec2::Y * jamb + out * r, out)
    } else {
        (Vec2::new(r, jamb * 2.0 + arch - at), Vec2::X)
    }
}

/// Every petal round the doorways.
fn doorways() -> Vec<Petal> {
    let mut all = Vec::new();
    for (door, centre) in TRACKS.into_iter().enumerate() {
        for (row, (far, z, lean, wide)) in ROWS.into_iter().enumerate() {
            let round = DOOR_SPRING * 2.0 + PI * (DOOR_HALF + far);
            let count = (round / (wide * 0.94)).round() as usize;
            // One more at either end grows up through the floor, which cuts it off.
            for k in 0..count + 2 {
                let half = if row % 2 == 0 { 0.5 } else { 0.0 };
                let s = (k as f32 - 1.0 + half) / count as f32;
                let (at, out) = outline(far, s);
                // The bricks between the doors stay in sight.
                let between = at.x * centre < 0.0 && row > 3 && at.y < DOOR_SPRING + 0.9;
                // On the far side of the car all one sees of them is the lowest, between its wheels.
                let hidden = centre > 0.0 && at.x > 0.0 && row > 1 && at.y < 1.5;
                if between || hidden {
                    continue;
                }
                let out = out.extend(0.0);
                let way = Vec3::Z * lean.cos() + out * lean.sin();
                let middle = Vec3::new(centre + at.x, at.y, z);
                all.push(Petal {
                    root: middle - way * wide * SLIM * 0.5,
                    out,
                    across: Vec3::Z.cross(out),
                    lean,
                    wide,
                    row,
                    own: hash((k + door * 200) as i32, row as i32 + 60),
                });
            }
        }
    }
    all
}

impl Petal {
    /// Where it is `t` seconds after the car let go: folded into the doorway, and then open. Open it goes on
    /// breathing.
    fn at(&self, t: f32) -> Mat4 {
        let since = t - 3.4 - 0.95 * self.row as f32 - 0.8 * self.own;
        let k = ease(since / 2.8);
        let breath = 0.07 * (t * 0.55 - self.row as f32 * 0.8 + self.root.y * 0.35).sin();
        let lean = self.lean * k - 0.9 * (1.0 - k) + breath * k;
        let up = Vec3::Z * lean.cos() + self.out * lean.sin();
        let size = self.wide * k.max(1e-3);
        let long = size * SLIM;
        // The glass bulges towards whoever is in the doorway or before it.
        let face = self.across.cross(up);
        let (face, across) = if face.dot(self.out) > 0.0 {
            (-face, -self.across)
        } else {
            (face, self.across)
        };
        Mat4::from_cols(
            (across * size).extend(0.0),
            (up * long).extend(0.0),
            (face * size).extend(0.0),
            (self.root + up * long * 0.5).extend(1.0),
        )
    }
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
    const FOLDS: usize = 22;
    let whole = Bloom::over(&line, FOLDS as u32, 1.7, 0.0, (0.58, 1.04));
    // Two rows of every five, and between them the night.
    let lace = (whole.places().enumerate())
        .filter(|(i, _)| matches!(i / FOLDS % 5, 0 | 1))
        .map(|(_, petal)| petal)
        .collect();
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
    pub fn new(scene: &mut Scene, stuff: &Stuff) -> Self {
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
        // The tunnel: from the wall out, round the way of the empty track.
        let line: Vec<Vec2> = (0..=8)
            .map(|i| {
                let k = i as f32 / 8.0;
                Vec2::new(4.3 - 1.75 * (1.0 - k * k), -11.0 + 11.0 * (1.0 - k))
            })
            .collect();
        let throat = Bloom::over(&line, 18, 1.75, 0.18, (0.84, 0.52));
        let (tunnel, _) = throat.raise(
            scene,
            &mut neon,
            stuff,
            (0.035, 3, GLOWS),
            along(0.35),
            round(-64.0),
        );
        // The funnel over the hill.
        let (lace, shape) = funnel();
        let long = neon.hang(scene, &shape, 0.17, along(FUNNEL[1].0), round(90.0));
        let on: Vec<Mat4> = lace.iter().map(|(at, _)| *at).collect();
        let (iron, mut glass) = petals(stuff, &on);
        for (i, (_, turn)) in lace.iter().enumerate() {
            glass.set_color_at(i, pane_colour(*turn, i as u32));
        }
        let iron = scene.add_instanced_mesh(iron.with_cast_shadow(false));
        neon.dress(scene, iron, 0.0);
        let glass = scene.add_instanced_mesh(glass);
        neon.dress(scene, glass, GLOWS * 1.6);
        let spiral = Shape::spiral(15.0, 5, 1.9, 16.0, 0.44);
        let spiral = neon.hang(scene, &spiral, 0.34, along(140.0), round(-52.0));

        let all = doorways();
        let folded: Vec<Mat4> = all.iter().map(|petal| petal.at(0.0)).collect();
        let (iron, mut glass) = petals(stuff, &folded);
        for (i, petal) in all.iter().enumerate() {
            // Violet in the doorway, and through rose to amber where they open into the shed.
            let turn = 0.82 - 0.076 * petal.row as f32 + 0.05 * (petal.own - 0.5);
            glass.set_color_at(i, pane_colour(turn, 7000 + i as u32));
        }
        let ready = |mesh: InstancedMesh| {
            mesh.with_cast_shadow(false)
                .with_frustum_culled(false)
                .with_reflect_in_mirrors(true)
        };
        let iron = scene.add_instanced_mesh(ready(iron));
        let glass = scene.add_instanced_mesh(ready(glass));
        let lamps = (0..LAMPS)
            .map(|i| {
                let [r, g, b, _] = hue([0.80, 0.62, 0.46, 0.72, 0.98][i]);
                let mut lamp = PointLight::new(Vec3::ZERO, 0xffffff, 0.0, 11.0);
                lamp.color = [r, g, b];
                scene.add_point_light(lamp)
            })
            .collect();
        let blooms = Self {
            neon,
            grown: [
                (rose, 6.4, 3.0),
                (tunnel, 2.4, 5.0),
                (long, 4.6, 8.0),
                (spiral, 3.0, 7.0),
            ],
            iron,
            glass,
            petals: all,
            lamps,
        };
        blooms.hide(scene);
        blooms
    }

    /// Everything that has to be out of sight when it is another year.
    pub fn hide(&self, scene: &mut Scene) {
        for node in (self.grown.iter().map(|(node, ..)| *node)).chain([self.iron, self.glass]) {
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
        for node in [self.iron, self.glass] {
            scene.set_visible(node, open);
            if let Some(mesh) = scene.instanced_mesh_mut(node).filter(|_| open) {
                mesh.refit_matrices(|index, matrix| {
                    if let Some(petal) = self.petals.get(index) {
                        *matrix = petal.at(t);
                    }
                });
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.glass) {
            mesh.material.emissive = GLOWS * ease((t - 3.4) / 4.0);
        }
        // They come in by the door, go down the shed beside the rails and the car, and out again.
        let bright = BRIGHT * ease((t - 4.0) / 4.0);
        for (i, lamp) in self.lamps.iter().enumerate() {
            let own = i as f32 / LAMPS as f32;
            let round = (own + time / 44.0) * TAU;
            let (sin, cos) = round.sin_cos();
            let (middle, wide) = if i % 2 == 0 {
                // Above the pieces of the floor that hang there, which it would burn out.
                (Vec3::new(TRACKS[0], 5.3, -15.4), Vec3::new(2.4, 0.9, 3.6))
            } else {
                (Vec3::new(TRACKS[1] - 0.4, 3.4, TRAM_Z), Vec3::new(2.3, 2.0, 5.2))
            };
            if let Some(light) = scene.point_lights_mut().get_mut(*lamp) {
                let way = Vec3::new(cos, (round * 2.0).sin(), -sin * cos.abs().max(0.4));
                light.position = middle + wide * way;
                light.intensity = bright;
            }
        }
    }
}

/// How the light of the evening goes as the night comes in, `0.0..=1.0`.
pub fn dusk(t: f32) -> f32 {
    ease((t - 1.5) / 9.0)
}

#[cfg(test)]
mod tests {
    use super::super::path;
    use super::*;

    #[test]
    fn the_petals_leave_the_way_through_the_door_free() {
        for petal in doorways() {
            for t in [8.0, 14.0, 20.0, 77.0] {
                let at = petal.at(t);
                assert!(at.is_finite());
                for tip in [-0.5_f32, 0.0, 0.5] {
                    let p = at.transform_point3(Vec3::Y * tip);
                    let door = if p.x < 0.0 { TRACKS[0] } else { TRACKS[1] };
                    let in_way = (p.x - door).abs() < DOOR_HALF - 0.35 && p.y < DOOR_SPRING;
                    assert!(!in_way, "{p} at {t}");
                }
            }
        }
    }

    #[test]
    fn the_rails_run_inside_the_funnel() {
        let [(near, mouth), (far, end)] = FUNNEL;
        let done = path::front(60.0);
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
