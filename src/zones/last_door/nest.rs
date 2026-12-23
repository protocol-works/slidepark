//! Frames within frames, all the way to the horizon: each is the next one again, only larger, and
//! stands that much farther out. Whoever goes towards the door sees the whole nest grow about the point it runs
//! to, and as every frame then stands where the last one was, that never ends.
//!
//! There are always as many of them. One that has grown past the player comes again as the smallest, too
//! small to be seen, and in the next colour.

use std::f32::consts::{PI, TAU};

use relic::core::sphere_mesh;
use relic::prelude::*;

use super::frames::{
    self, DEEP, FINE, GOLD, HOLE, IRON, KINDS, MEDAL, MEDALS, OUTER, RIM, ROSE, ring,
};
use super::state::{GROWS, LastDoor, smooth};
use super::{BEHIND, DOOR, FAR};
use crate::interact::kit::plain;
use crate::neon::hue;
use crate::vision::{Bloom, Stuff, pane_colour, petals};

/// Frames there are at a time, and how many of them the player has behind them.
const FRAMES: usize = 17;
const PAST: i64 = 3;
/// Seconds a frame takes to go round once, and a medallion.
const ROUND: f32 = 110.0;
const TURN: f32 = 26.0;
/// How bright the glass is, and the tubes, at first and in the end.
const GLASS: [f32; 2] = [0.5, 1.9];
const TUBES: [f32; 2] = [1.0, 3.2];
/// How bright the webs before the frames become and the drops on them, that are not there at first; and seconds a web
/// takes to go round.
const THREAD: f32 = 0.55;
const DROPS: f32 = 3.0;
const WEAVES: f32 = 46.0;
/// How near a web comes before it is no more to be seen, and from where on all of it is.
const FADES: [f32; 2] = [3.0, 13.0];
/// Lamps that go along with the frames.
const LAMPS: usize = 5;
/// The shares of the picture's height below which something large is made with fewer pieces, and the same for medallions
/// and wheels, which have more to them.
const SMALL: [f32; 2] = [0.8, 0.3];
const SMALL_ROSE: [f32; 2] = [0.3, 0.09];

/// One kind of thing that frames have: where on them, and how fast it turns by itself.
#[derive(Clone, Debug)]
struct Flock {
    node: NodeId,
    on: Vec<Mat4>,
    /// Colours round the wheel, if they go with the frame's.
    hues: Vec<f32>,
    spins: f32,
    /// The kind of frame that has it, if not all do.
    kind: Option<i64>,
    shines: Shines,
}

/// What light there is in one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shines {
    /// None of its own.
    Not,
    Glass,
    Tubes,
    Web,
    Dew,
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

/// What frame `id` is. The first ones are of gold and iron, and only what comes later is of glass.
fn kind_of(id: i64) -> i64 {
    match id {
        ..4 if id.rem_euclid(2) == 0 => GOLD,
        ..4 => IRON,
        _ => id.rem_euclid(KINDS),
    }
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
fn turned(id: i64, turns: f32) -> f32 {
    let way = if id.rem_euclid(2) == 0 { 1.0 } else { -1.0 };
    way * turns * TAU / ROUND + id as f32 * 0.41
}

/// The colour of frame `id`: each a step further round the wheel.
fn tint(id: i64) -> f32 {
    id as f32 * 0.115
}

impl Nest {
    /// Hangs it, small and dark until [`Self::draw`]. The frames are gilded with `gilt`.
    pub fn new(scene: &mut Scene, stuff: &Stuff, gilt: StandardMaterial) -> Self {
        let lead = plain(0x2a_28_2c, 0.45, 0.8);
        let leaded = Stuff {
            iron: lead,
            glass: stuff.glass,
        };
        let scales = Stuff {
            iron: lead,
            glass: gilt,
        };
        let mut flocks = Vec::new();
        let mut add = |scene: &mut Scene,
                       mesh: InstancedMesh,
                       on: &[Mat4],
                       hues: Vec<f32>,
                       spins: f32,
                       kind: Option<i64>,
                       shines: Shines| {
            let node = scene.add_instanced_mesh(mesh);
            flocks.push(Flock {
                node,
                on: on.to_vec(),
                hues,
                spins,
                kind,
                shines,
            });
        };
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
        let v = Vec2::new;
        // The reveal: two rows of panes that face the way through. On one kind of frame a rose of three rows, on
        // another scales of gold that lie over each other.
        for (line, folds, slim, hues, stuff, kind) in [
            (
                [v(HOLE, -0.012), v(HOLE, -DEEP + 0.010)],
                48,
                1.42,
                Some((0.0, 0.08)),
                &leaded,
                None,
            ),
            (
                [v(RIM + 0.002, -0.020), v(OUTER, -0.034)],
                46,
                1.12,
                Some((0.34, 0.50)),
                &leaded,
                Some(ROSE),
            ),
            (
                [v(RIM + 0.002, -0.018), v(OUTER, -0.030)],
                38,
                0.92,
                None,
                &scales,
                Some(GOLD),
            ),
        ] {
            let bloom = Bloom::over(&line, folds, slim, 0.0, hues.unwrap_or_default());
            let on: Vec<Mat4> = bloom.places().map(|(at, _)| at).collect();
            let colours: Vec<f32> = bloom.places().map(|(_, hue)| hue).collect();
            let (frame, pane) = petals(stuff, &on.repeat(FRAMES));
            let frame = frame.with_cast_shadow(false);
            add(scene, frame, &on, Vec::new(), 0.0, kind, Shines::Not);
            let (colours, shines) = if hues.is_some() {
                (colours, Shines::Glass)
            } else {
                (Vec::new(), Shines::Not)
            };
            add(scene, pane, &on, colours, 0.0, kind, shines);
        }
        let one = [Mat4::IDENTITY];
        let gold = made(&frames::moulding, gilt, &one, "nest-moulding");
        add(scene, gold, &one, Vec::new(), 0.0, None, Shines::Not);
        let dark = plain(0x14_10_1e, 0.34, 0.6);
        for (stuff, kind) in [(dark, ROSE), (gilt, GOLD)] {
            let back = made(&frames::plate, stuff, &one, "nest-plate");
            add(scene, back, &one, Vec::new(), 0.0, Some(kind), Shines::Not);
        }
        let iron = made(&frames::scrolls, stuff.iron, &one, "nest-scrolls");
        add(scene, iron, &one, Vec::new(), 0.0, Some(IRON), Shines::Not);
        let light = plain(0xff_ff_ff, 0.6, 0.0);
        let lit = made(&frames::tubes, light, &one, "nest-tubes");
        add(scene, lit, &one, vec![0.5], 0.0, None, Shines::Tubes);

        // Deep in the hollow it is always dark.
        let bronze = plain(0x2c_18_0a, 0.55, 0.9);
        let hollow = made(&frames::hollow, bronze, &one, "nest-hollow");
        add(scene, hollow, &one, Vec::new(), 0.0, None, Shines::Not);
        // A web from rim to rim with drops on it, that nobody sees until it gets wild.
        let threads = light
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let threads = made(&frames::web, threads, &one, "nest-web");
        add(scene, threads, &one, vec![0.25], WEAVES, None, Shines::Web);
        let (on, hues): (Vec<Mat4>, Vec<f32>) = frames::dew()
            .map(|(at, round)| (at, 0.2 + 0.16 * (round * TAU * 2.0).sin()))
            .unzip();
        let drop = |fine| sphere_mesh(1.0, 3 + fine * 2, 5 + fine * 3);
        let drops = made(&drop, light.with_clearcoat(1.0, 0.1), &on, "nest-dew");
        add(scene, drops, &on, hues, WEAVES, None, Shines::Dew);

        // Medallions: large ones in the iron, small ones on the gold.
        let places = |count: usize, (out, large): (f32, f32), from: f32, z: f32| -> Vec<Mat4> {
            ring(count, out, from)
                .map(|(_, at)| {
                    Mat4::from_translation(at + Vec3::Z * z) * Mat4::from_scale(Vec3::splat(large))
                })
                .collect()
        };
        let medals = places(MEDALS, MEDAL, 0.0, 0.0);
        let studs = places(12, ((RIM + OUTER) * 0.5, 0.040), 0.5, 0.004);
        for (shape, on, from, step, spins, kind) in [
            (
                frames::medallion as fn(bool, u32) -> MeshData,
                &medals,
                0.45,
                0.02,
                TURN,
                IRON,
            ),
            (frames::medallion, &studs, 0.30, 0.0, TURN, GOLD),
        ] {
            let metal = made(&|fine| shape(true, fine), gilt, on, "nest-metal");
            add(scene, metal, on, Vec::new(), spins, Some(kind), Shines::Not);
            let glass = made(&|fine| shape(false, fine), stuff.glass, on, "nest-glass");
            let hues = (0..on.len()).map(|k| from + k as f32 * step).collect();
            add(scene, glass, on, hues, spins, Some(kind), Shines::Glass);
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

    /// Draws it as `door` has it.
    pub fn draw(&mut self, scene: &mut Scene, door: &LastDoor) {
        let (open, passed) = (door.open, door.passed);
        let there = open > 0.002;
        let light = smooth(open * 1.6) * (1.0 - 0.72 * door.weary());
        let heat = door.heat();
        let of = |[calm, wild]: [f32; 2]| light * (calm + (wild - calm) * heat);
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
                Quat::from_rotation_z(turned(id, door.turns)),
                point + Vec3::Z * large,
            );
        }
        let ids = &self.ids;
        // A web is not to hang right before anybody's eyes.
        let seen: [f32; FRAMES] = std::array::from_fn(|slot| {
            let away = FAR + BEHIND - stands(ids[slot], passed) * grown;
            smooth((away - FADES[0]) / (FADES[1] - FADES[0])) * smooth(heat * 1.5)
        });
        for flock in &self.flocks {
            let hangs = matches!(flock.shines, Shines::Web | Shines::Dew);
            scene.set_visible(flock.node, there && (!hangs || heat > 0.01));
            let Some(mesh) = scene.instanced_mesh_mut(flock.node).filter(|_| there) else {
                continue;
            };
            let each = flock.on.len();
            let own = (flock.spins > 0.0)
                .then(|| Mat4::from_rotation_z(-door.turns * TAU / flock.spins.max(1.0)));
            mesh.refit_matrices(|i, matrix| {
                let (on, slot) = (flock.on[i % each], i / each);
                let has = (flock.kind).is_none_or(|kind| kind_of(ids[slot]) == kind);
                *matrix = match own {
                    _ if !has => Mat4::from_scale(Vec3::ZERO),
                    // The web turns as one, and its drops grow where they hang.
                    Some(own) if flock.shines == Shines::Dew => {
                        frames[slot] * own * on * Mat4::from_scale(Vec3::splat(seen[slot]))
                    }
                    Some(own) => frames[slot] * on * own,
                    None => frames[slot] * on,
                };
            });
            mesh.material.emissive = match flock.shines {
                Shines::Not => continue,
                Shines::Glass => of(GLASS),
                Shines::Tubes => of(TUBES),
                Shines::Web => light * THREAD,
                Shines::Dew => light * DROPS,
            };
            for slot in 0..FRAMES {
                let web = flock.shines == Shines::Web;
                if !fresh[slot] && !web {
                    continue;
                }
                for (k, own) in flock.hues.iter().enumerate() {
                    let id = ids[slot];
                    let around = tint(id) + own;
                    let colour = if flock.shines == Shines::Glass {
                        pane_colour(around, (id as u32).wrapping_mul(977).wrapping_add(k as u32))
                    } else {
                        let [r, g, b, _] = hue(around);
                        let faint = if web { seen[slot] } else { 1.0 };
                        [r, g, b].map(|c| c * faint)
                    };
                    mesh.set_color_at(slot * each + k, colour);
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
                light_at.color = [r, g * 0.85, b * 0.6].map(|c| 0.35 * c + 0.65);
                light_at.color[2] *= 0.62;
                light_at.position = point + Vec3::Z * far + at;
                light_at.intensity =
                    of([0.75, 1.35]) * (along * PI).sin() * (2.4 + far * far * 0.07);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::OPENING;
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
        // The smallest is born behind the door, where nobody sees it, and the largest goes well behind the player.
        let hides = OPENING.x * 0.5 * (FAR + BEHIND) / FAR;
        assert!(first[0] * OUTER < hides, "{}", first[0]);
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
