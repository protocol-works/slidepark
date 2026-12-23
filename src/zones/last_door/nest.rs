//! Frames within frames, all the way to the horizon: each is the next one again, only larger, and
//! stands that much farther out. Whoever goes towards the door sees the whole nest grow about the point it runs
//! to, and as every frame then stands where the last one was, that never ends.
//!
//! There are always as many of them. One that has grown past the player comes again as the smallest, too
//! small to be seen, and in the next colour.

use std::f32::consts::{PI, TAU};

use relic::core::torus_mesh;
use relic::prelude::*;

use super::state::{GROWS, LastDoor, smooth};
use super::{BEHIND, DOOR, FAR};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Pose3};
use crate::interact::things::{self, Stuff as Grain};
use crate::neon::hue;
use crate::vision::{Bloom, Stuff, petal, petals};

/// Frames there are at a time, and how many of them the player has behind them.
const FRAMES: usize = 34;
const PAST: i64 = 5;
/// Half the opening of a frame that stands one metre before the point they all run to.
const HOLE: f32 = 0.36;
/// Medallions on a frame, how far out they sit and how large they are.
const MEDALS: usize = 7;
const MEDAL: (f32, f32) = (0.58, 0.058);
/// Wheels behind a frame, how far out and how large.
const WHEELS: usize = 5;
const WHEEL: (f32, f32) = (0.80, 0.175);
/// Seconds a frame takes to go round once, and a medallion.
const ROUND: f32 = 110.0;
const TURN: f32 = 26.0;
/// How bright the glass is, and the tubes.
const GLASS: f32 = 1.1;
const TUBES: f32 = 3.0;
/// Lamps that go along with the frames.
const LAMPS: usize = 6;

/// One kind of thing that every frame has: where on it, and how fast it turns by itself.
#[derive(Clone, Debug)]
struct Flock {
    node: NodeId,
    on: Vec<Mat4>,
    /// Colours round the wheel, if they go with the frame's.
    hues: Vec<f32>,
    spins: f32,
}

/// The nest.
#[derive(Clone, Debug)]
pub(super) struct Nest {
    flocks: Vec<Flock>,
    /// Which frame of all there ever were stands in each place.
    ids: [i64; FRAMES],
    lamps: [usize; LAMPS],
}

/// The number of the frame in place `slot` once `passed` have gone by.
fn frame_in(slot: usize, passed: f32) -> i64 {
    let first = passed.floor() as i64 - PAST;
    first + (slot as i64 - first).rem_euclid(FRAMES as i64)
}

/// How far before the point they run to frame `id` stands, if they are all the way open.
fn stands(id: i64, passed: f32) -> f32 {
    (FAR + BEHIND) * GROWS.powf(passed - id as f32)
}

/// How large the nest is when it is `open` so far.
fn size(open: f32) -> f32 {
    (-(1.0 - smooth(open)) * 7.5).exp()
}

/// Which way round frame `id` has turned.
fn turned(id: i64, time: f32) -> f32 {
    let way = if id.rem_euclid(2) == 0 { 1.0 } else { -1.0 };
    way * time * TAU / ROUND + id as f32 * 0.41
}

/// The colour of frame `id`: each a step further round the wheel.
fn tint(id: i64) -> f32 {
    id as f32 * 0.085
}

/// `count` places in a ring, `out` from the middle, the first `from` of a step round.
fn ring(count: usize, out: f32, from: f32) -> impl Iterator<Item = (f32, Vec3)> {
    (0..count).map(move |i| {
        let angle = (i as f32 + from) / count as f32 * TAU;
        (angle, Vec3::new(angle.cos(), angle.sin(), 0.0) * out)
    })
}

/// How finely the parts of a frame are made: for one that fills the picture, for one that fills a third of it, and
/// for all that are smaller.
const FINE: [u32; 3] = [4, 2, 1];
/// The shares of the picture's height below which the second and the third do.
const SMALL: [f32; 2] = [0.8, 0.3];
/// The same for medallions and wheels, which have more to them.
const SMALL_ROSE: [f32; 2] = [0.3, 0.09];

/// A hoop round Z: `out` from the middle, `thick` through.
fn hoop(parts: &mut Parts, out: f32, thick: f32, z: f32, fine: u32) {
    let mesh = torus_mesh(out, thick, 2 + fine, 32 * fine);
    parts.add(&mesh, Mat4::from_translation(Vec3::Z * z));
}

/// The gilded moulding round the hole: rolls and hollows, and a string of beads; and the thin one outside.
fn moulding(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    // Turned about Y, it has to face Z.
    let lies = Quat::from_rotation_x(PI * 0.5);
    let inner: &[(f32, f32)] = &[
        (0.0, -0.014),
        (0.0, 0.008),
        (0.004, 0.017),
        (0.011, 0.019),
        (0.016, 0.013),
        (0.017, 0.004),
        (0.030, 0.003),
        (0.031, 0.013),
        (0.036, 0.017),
        (0.041, 0.013),
        (0.042, 0.0),
        (0.042, -0.014),
    ];
    let outer: &[(f32, f32)] = &[
        (0.146, -0.02),
        (0.146, 0.004),
        (0.151, 0.012),
        (0.158, 0.012),
        (0.163, 0.004),
        (0.163, -0.02),
    ];
    for profile in [inner, outer] {
        let line: Vec<(f32, f32)> = profile.iter().map(|(out, up)| (HOLE + out, *up)).collect();
        parts.turned(&line, 40 * fine, Vec3::ZERO, lies);
    }
    if fine > 1 {
        let bead = torus_mesh(0.0028, 0.0026, 3 + fine, 4 + 2 * fine);
        for (_, at) in ring(84, HOLE + 0.0235, 0.0) {
            parts.add(&bead, Mat4::from_translation(at + Vec3::Z * 0.006));
        }
    }
    parts.mesh()
}

/// The dark plate that the petals lie on, and what stands between the medallions: iron leaves in two rows.
fn plate(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let lies = Quat::from_rotation_x(PI * 0.5);
    let flat = [(HOLE + 0.04, -0.016), (HOLE + 0.146, -0.030)];
    // Both ways, as it is seen from behind when one looks back.
    parts.turned(&flat, 32 * fine, Vec3::ZERO, lies);
    parts.turned(&[flat[1], flat[0]], 32 * fine, Vec3::ZERO, lies);
    parts.mesh()
}

/// Wrought iron outside the petals: a hoop round every medallion, and scrolls between them.
fn scrolls(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let half = PI / MEDALS as f32;
    hoop(&mut parts, 0.645, 0.0045, 0.0, fine);
    for (angle, at) in ring(MEDALS, MEDAL.0, 0.0) {
        parts.add(
            &torus_mesh(MEDAL.1 + 0.005, 0.0065, 2 + fine, 14 * fine),
            Mat4::from_translation(at),
        );
        let on = |angle: f32, out: f32| Vec3::new(angle.cos(), angle.sin(), 0.0) * out;
        // Two pairs of scrolls that lean on each other half way to the next medallion, large and small.
        for (large, off, out) in [(1.0_f32, 0.062_f32, 0.572_f32), (0.62, 0.17, 0.617)] {
            for side in [-1.0_f32, 1.0] {
                let middle = angle + half + side * off;
                let eye = on(middle, out);
                let pieces = 10 * fine;
                let line: Vec<Vec3> = (0..=pieces)
                    .map(|k| {
                        let k = k as f32 / pieces as f32;
                        let wound = middle + side * (k * 3.3 * PI + 0.4);
                        let far = (0.004 + 0.036 * k.powf(1.5)) * large;
                        eye + Vec3::new(wound.cos(), wound.sin(), 0.0) * far
                    })
                    .collect();
                for (k, pair) in line.windows(2).enumerate() {
                    let thick = 0.0024 + 0.0022 * k as f32 / pieces as f32;
                    parts.rod(pair[0], pair[1], thick * large.sqrt(), 3 + fine);
                }
            }
        }
        parts.rod(
            on(angle + half, 0.51),
            on(angle + half, 0.665),
            0.0045,
            3 + fine,
        );
        parts.add(
            &torus_mesh(0.006, 0.006, 2 + fine, 4 + 2 * fine),
            Mat4::from_translation(on(angle + half, 0.668)),
        );
    }
    parts.mesh()
}

/// The tubes: one in the hollow of the moulding, and one that runs in waves along the petals' tips.
fn tubes(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    hoop(&mut parts, HOLE - 0.004, 0.0021, 0.004, fine);
    let count = 72 * fine;
    let line = |k: u32| {
        let angle = k as f32 / count as f32 * TAU;
        let out = 0.655 + 0.014 * (angle * 21.0).cos();
        Vec3::new(angle.cos() * out, angle.sin() * out, 0.012)
    };
    for k in 0..count {
        parts.rod(line(k), line(k + 1), 0.0019, 2 + fine);
    }
    parts.mesh()
}

/// A medallion one metre in radius: a small rose with a boss in its middle, as iron or as glass.
fn medallion(iron: bool, fine: u32) -> MeshData {
    let inner = if fine > 1 { 0.2 } else { 0.42 };
    let rose = Bloom::over(
        &[Vec2::new(inner, 0.0), Vec2::new(1.0, 0.0)],
        12,
        1.9,
        0.0,
        (0.0, 0.0),
    );
    let mut parts = Parts::new();
    let mesh = petal(iron, 2 * fine.max(2));
    for (at, _) in rose.places() {
        parts.add(&mesh, at);
    }
    if iron {
        parts.add(&torus_mesh(inner, 0.04, 2 + fine, 8 * fine), Mat4::IDENTITY);
        let boss = [(0.17, 0.0), (0.15, 0.06), (0.09, 0.1), (0.0, 0.115)];
        parts.turned(&boss, 6 * fine, Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
    }
    parts.mesh()
}

/// A wheel one metre in radius with teeth, spokes, and a rose between them.
fn wheel(iron: bool, fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let rows = [
        (Vec2::new(0.17, 0.0), Vec2::new(0.5, 0.0), 12, 2.0),
        (Vec2::new(0.6, 0.0), Vec2::new(0.88, 0.0), 26, 1.7),
    ];
    let mesh = petal(iron, 2 * fine.max(1));
    for (from, to, folds, slim) in rows {
        for (at, _) in Bloom::over(&[from, to], folds, slim, 0.0, (0.0, 0.0)).places() {
            parts.add(&mesh, at);
        }
    }
    if iron {
        for (out, thick) in [(0.15, 0.04), (0.55, 0.035), (0.92, 0.045)] {
            hoop(&mut parts, out, thick, 0.0, fine);
        }
        let teeth = 28;
        for (angle, at) in ring(teeth, 0.985, 0.0) {
            let size = Vec3::new(0.085, 0.085, 0.05);
            parts.cuboid(size, at, Quat::from_rotation_z(angle));
        }
    }
    parts.mesh()
}

impl Nest {
    /// Hangs it, small and dark until [`Self::draw`]. The frames are gilded with `gilt`; `grain` is for the
    /// things from the park that have got caught in them.
    pub fn new(scene: &mut Scene, stuff: &Stuff, gilt: StandardMaterial, grain: &Grain) -> Self {
        let mut flocks = Vec::new();
        let mut add = |scene: &mut Scene, mesh: InstancedMesh, on: Vec<Mat4>, hues, spins| {
            let node = scene.add_instanced_mesh(mesh);
            flocks.push(Flock {
                node,
                on,
                hues,
                spins,
            });
        };
        let every = |on: &[Mat4]| -> Vec<Mat4> { on.repeat(FRAMES) };
        let made =
            |mesh: &dyn Fn(u32) -> MeshData, stuff: StandardMaterial, on: &[Mat4], name: &str| {
                let small = if on.len() > 1 { SMALL_ROSE } else { SMALL };
                let [fine, rest @ ..] = FINE.map(|fine| Geometry::custom(mesh(fine)));
                let all = InstancedMesh::from_matrices(fine, stuff, on.repeat(FRAMES));
                (small.into_iter().zip(rest))
                    .fold(all, |all, (share, coarser)| {
                        all.with_screen_height_lod(share, coarser)
                    })
                    .with_name(name)
                    .with_pickable(false)
                    .with_cast_shadow(false)
            };
        // Two rows of petals on the plate, that lean back a little from the hole; and long ones that stand
        // out all round behind the medallions.
        let leans = [
            Vec2::new(HOLE + 0.044, 0.004),
            Vec2::new(HOLE + 0.147, -0.008),
        ];
        let rays = [Vec2::new(0.655, -0.03), Vec2::new(0.80, -0.055)];
        for (line, folds, slim, hues) in [
            (leans, 64, 1.62, (0.0, 0.16)),
            (rays, 42, 1.55, (0.52, 0.52)),
        ] {
            let bloom = Bloom::over(&line, folds, slim, 0.0, hues);
            let on: Vec<Mat4> = bloom.places().map(|(at, _)| at).collect();
            let hues: Vec<f32> = bloom.places().map(|(_, hue)| hue).collect();
            let (iron, glass) = petals(stuff, &every(&on));
            add(
                scene,
                iron.with_cast_shadow(false),
                on.clone(),
                Vec::new(),
                0.0,
            );
            add(scene, glass, on, hues, 0.0);
        }
        let one = [Mat4::IDENTITY];
        let gold = made(&moulding, gilt, &one, "nest-moulding");
        add(scene, gold, one.to_vec(), Vec::new(), 0.0);
        let iron = made(&scrolls, stuff.iron, &one, "nest-scrolls");
        add(scene, iron, one.to_vec(), Vec::new(), 0.0);
        let dark = plain(0x14_10_1e, 0.34, 0.6);
        let back = made(&plate, dark, &one, "nest-plate");
        add(scene, back, one.to_vec(), Vec::new(), 0.0);
        let light = plain(0xff_ff_ff, 0.6, 0.0);
        let lit = made(&tubes, light, &one, "nest-tubes");
        add(scene, lit, one.to_vec(), vec![0.5], 0.0);
        let medals: Vec<Mat4> = ring(MEDALS, MEDAL.0, 0.0)
            .map(|(_, at)| Mat4::from_translation(at) * Mat4::from_scale(Vec3::splat(MEDAL.1)))
            .collect();
        let iron = made(&|fine| medallion(true, fine), gilt, &medals, "nest-medals");
        add(scene, iron, medals.clone(), Vec::new(), TURN);
        let glass = made(
            &|fine| medallion(false, fine),
            stuff.glass,
            &medals,
            "nest-medal-glass",
        );
        let hues = (0..MEDALS).map(|k| 0.45 + k as f32 * 0.02).collect();
        add(scene, glass, medals, hues, TURN);

        // Wheels as large as a house, that turn the slowest, half behind the frame.
        let wheels: Vec<Mat4> = ring(WHEELS, WHEEL.0, 0.25)
            .map(|(_, at)| {
                Mat4::from_translation(at - Vec3::Z * 0.075)
                    * Mat4::from_scale(Vec3::splat(WHEEL.1))
            })
            .collect();
        let iron = made(&|fine| wheel(true, fine), gilt, &wheels, "nest-wheels");
        add(scene, iron, wheels.clone(), Vec::new(), TURN * 1.7);
        let glass = made(
            &|fine| wheel(false, fine),
            stuff.glass,
            &wheels,
            "nest-wheel-glass",
        );
        let hues = (0..WHEELS).map(|k| 0.72 + k as f32 * 0.06).collect();
        add(scene, glass, wheels, hues, TURN * 1.7);

        // What has got caught between the scrolls: the same in every frame, and that is the joke.
        let caught = |k: f32, out: f32, large: f32, stands: Quat| {
            let angle = (k + 0.5) / MEDALS as f32 * TAU;
            let at = Vec3::new(angle.cos(), angle.sin(), 0.0) * out + Vec3::Z * 0.03;
            let upright = Quat::from_rotation_z(angle - PI * 0.5);
            Mat4::from_scale_rotation_translation(Vec3::splat(large), upright * stands, at)
        };
        let flat = Quat::from_rotation_x(PI * 0.5);
        let home = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
        let ball = things::beach_ball(scene, grain, [0xc4_34_1f, 0x2f_6c_88], home);
        let duck = things::duck(scene, grain, 1.5, home);
        let buoy = things::lifebuoy(scene, grain, home);
        let ring = things::swim_ring(scene, grain, 0xe8_b0_2c, home);
        for (item, at) in [
            (ball, caught(1.0, 0.66, 0.36, Quat::from_rotation_x(0.6))),
            (duck, caught(3.0, 0.66, 0.5, Quat::from_rotation_y(0.7))),
            (buoy, caught(4.0, 0.67, 0.2, flat)),
            (ring, caught(6.0, 0.67, 0.16, flat)),
        ] {
            for (mesh, material, own) in taken(scene, &item) {
                let on = [at * own];
                // Of a small one there is nothing to be seen but a speck.
                let speck = Geometry::custom(torus_mesh(0.1, 0.09, 3, 5));
                let many = InstancedMesh::from_matrices(mesh, material, on.repeat(FRAMES))
                    .with_screen_height_lod(0.03, speck)
                    .with_name("nest-caught")
                    .with_pickable(false)
                    .with_cast_shadow(false);
                add(scene, many, on.to_vec(), Vec::new(), 0.0);
            }
        }
        let lamps = std::array::from_fn(|_| {
            scene.add_point_light(PointLight::new(Vec3::ZERO, 0xff_ff_ff, 0.0, 26.0))
        });
        Self {
            flocks,
            ids: [i64::MIN; FRAMES],
            lamps,
        }
    }

    /// Draws it as `door` has it at `time`.
    pub fn draw(&mut self, scene: &mut Scene, door: &LastDoor, time: f32) {
        let (open, passed) = (door.open, door.passed);
        let there = open > 0.002;
        let light = smooth(open * 1.6);
        let point = DOOR - Vec3::Z * BEHIND;
        let grown = size(open);
        let mut fresh = [false; FRAMES];
        let mut frames = [Mat4::IDENTITY; FRAMES];
        for slot in 0..FRAMES {
            let id = frame_in(slot, passed);
            // Nobody who looks at the door sees what is behind them.
            let behind = door.ahead && stands(id, passed) > (FAR + BEHIND) * GROWS;
            if there {
                fresh[slot] = id != self.ids[slot];
                self.ids[slot] = id;
            }
            let large = stands(id, passed) * grown * f32::from(u8::from(!behind));
            frames[slot] = Mat4::from_scale_rotation_translation(
                Vec3::splat(large),
                Quat::from_rotation_z(turned(id, time)),
                point + Vec3::Z * large,
            );
        }
        let ids = &self.ids;
        for flock in &self.flocks {
            scene.set_visible(flock.node, there);
            let Some(mesh) = scene.instanced_mesh_mut(flock.node).filter(|_| there) else {
                continue;
            };
            let each = flock.on.len();
            let own = (flock.spins > 0.0)
                .then(|| Mat4::from_rotation_z(-time * TAU / flock.spins.max(1.0)));
            mesh.refit_matrices(|i, matrix| {
                let on = flock.on[i % each];
                *matrix = frames[i / each] * own.map_or(on, |own| on * own);
            });
            if flock.hues.is_empty() {
                continue;
            }
            let tubes = flock.hues.len() == 1;
            mesh.material.emissive = light * if tubes { TUBES } else { GLASS };
            for slot in (0..FRAMES).filter(|slot| fresh[*slot]) {
                for (k, own) in flock.hues.iter().enumerate() {
                    let [r, g, b, _] = hue(tint(ids[slot]) + own);
                    mesh.set_color_at(slot * each + k, [r, g, b]);
                }
            }
        }
        // The lamps are in the frames between the player and the door, and come and go gently.
        for (n, lamp) in self.lamps.into_iter().enumerate() {
            let first = passed.floor() as i64;
            let id = first + (n as i64 - first).rem_euclid(LAMPS as i64);
            let along = ((id as f32 - passed + 1.0) / LAMPS as f32).clamp(0.0, 1.0);
            let far = stands(id, passed) * grown;
            let angle = 0.7 + n as f32 * 2.2 % 1.8;
            let at = Vec3::new(angle.cos(), angle.sin(), 0.0) * far * HOLE * 0.85;
            if let Some(light_at) = scene.point_lights_mut().get_mut(lamp) {
                let [r, g, b, _] = hue(tint(id) + 0.1);
                // Gold is to stay gold.
                light_at.color = [r, g, b].map(|c| 0.35 * c + 0.65);
                light_at.color[2] *= 0.8;
                light_at.position = point + Vec3::Z * far + at;
                light_at.intensity = light * (along * PI).sin() * (4.0 + far * far * 0.12);
            }
        }
    }
}

/// What the parts of `item` are made of and how they lie, taken out of the scene again.
fn taken(scene: &mut Scene, item: &Item) -> Vec<(Geometry, StandardMaterial, Mat4)> {
    let from = Mat4::from_rotation_translation(item.home.rotation, item.home.position).inverse();
    let mut found = Vec::new();
    for &node in &item.parts {
        let own = from * scene.world_matrix(node);
        let Some(stuff) = scene.material_mut(node).copied() else {
            continue;
        };
        if let Some(entry) = scene.meshes().iter().find(|mesh| mesh.node == node) {
            found.push((entry.geometry.clone(), stuff, own));
        }
        scene.set_visible(node, false);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the player walks, there is a frame wherever there was one, and none is missing.
    #[test]
    fn the_nest_looks_the_same_however_far_one_goes() {
        let spots = |passed: f32| {
            let mut all: Vec<f32> = (0..FRAMES)
                .map(|slot| stands(frame_in(slot, passed), passed))
                .collect();
            all.sort_by(f32::total_cmp);
            all
        };
        let first = spots(0.0);
        for pair in first.windows(2) {
            assert!((pair[1] / pair[0] - GROWS).abs() < 1e-3);
        }
        for passed in [-17.0, 1.0, 64.0, 500.0] {
            for (a, b) in first.iter().zip(spots(passed)) {
                assert!((a / b - 1.0).abs() < 1e-3, "{passed}: {a} and {b}");
            }
        }
        // The smallest is born where nobody sees it, and the largest goes well behind the player.
        assert!(first[0] * HOLE < 0.03, "{}", first[0]);
        assert!(first[FRAMES - 1] > 2.0 * (FAR + BEHIND));
    }

    #[test]
    fn no_frame_jumps_while_one_walks() {
        let mut was: Vec<(i64, f32)> = Vec::new();
        for step in 0..400 {
            let passed = step as f32 * 0.02;
            let now: Vec<(i64, f32)> = (0..FRAMES)
                .map(|slot| frame_in(slot, passed))
                .map(|id| (id, stands(id, passed)))
                .collect();
            for (a, b) in was.iter().zip(&now).filter(|(a, b)| a.0 == b.0) {
                assert!((b.1 / a.1 - 1.0).abs() < 0.01);
            }
            was = now;
        }
    }
}
