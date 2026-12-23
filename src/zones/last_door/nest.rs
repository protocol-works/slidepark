//! Frames within frames, all the way to the horizon: each is the next one again, only larger, and
//! stands that much farther out. Whoever goes towards the door sees the whole nest grow about the point it runs
//! to, and as every frame then stands where the last one was, that never ends.
//!
//! There are always as many of them. One that has grown past the player comes again as the smallest, too
//! small to be seen, and in the next colour.

use std::f32::consts::TAU;

use relic::core::sphere_mesh;
use relic::prelude::*;

use super::frames::{
    self, DEEP, FINE, HOLE, MEDAL, MEDALS, OUTER, PANES, RIBBONS, RIM, Ribbon, ring,
};
use super::state::{GROWS, LastDoor, smooth};
use super::{BEHIND, DOOR};
use crate::interact::kit::plain;
use crate::neon::hue;
use crate::vision::{Bloom, Stuff, pane_colour, petals};

mod lamps;
mod order;

use lamps::Lamps;
use order::{FRAMES, ROUND, frame_in, has, leans, size, stands, tint, turned, winds, wound};

/// Seconds a medallion takes to go round once.
const TURN: f32 = 26.0;
/// How bright the glass is, and the tubes, at first and in the end.
const GLASS: [f32; 2] = [0.7, 1.9];
const TUBES: [f32; 2] = [0.9, 3.0];
/// Seconds a web takes to go round.
const WEAVES: f32 = 60.0;
/// Which frame is the first with any light of its own, and after how many more all of them have it: it comes towards
/// the player out of the depth.
const LIGHTS: [f32; 2] = [3.0, 4.0];
/// How many seconds later than the first metal each layer of ribbons begins to fade.
const LATER: [f32; RIBBONS.len()] = [1.5, 0.0, 0.75];
/// Seconds a wheel takes to go round once.
const WHEEL_TURNS: f32 = 48.0;
/// Wheels that stand round one frame, how far out as a share of its size, how large, and how far they face the way
/// through, in radians.
const WHEELS: usize = 3;
const WHEEL: (f32, f32, f32) = (1.42, 0.52, 0.8);
/// Things of which a frame has more than this are too small for it to matter whether they are in the shade.
const SHADED: usize = 80;
/// The shares of the picture's height below which something large is made with fewer pieces, and the same for medallions
/// and wheels, which have more to them.
const SMALL: [f32; 2] = [0.8, 0.3];
const SMALL_ROSE: [f32; 2] = [0.3, 0.09];
/// And for drops.
const SMALL_DROP: [f32; 2] = [0.03, 0.01];

/// One kind of thing that frames have: where on them, and how fast it turns by itself.
#[derive(Clone, Debug)]
struct Flock {
    node: NodeId,
    on: Vec<Mat4>,
    /// Colours round the wheel, if they go with the frame's.
    hues: Vec<f32>,
    /// And the colours they have in each place.
    tones: Vec<[f32; 3]>,
    spins: Spins,
    /// What a frame has to have for it to be there.
    needs: u16,
    /// Ribbons go on where those of the next frame end: how much farther round that is, and how many seconds they take to
    /// go round once.
    winds: Option<(f32, f32)>,
    /// How many seconds after the first of them it begins to fade: what is farther out goes first, while what is before
    /// it still hides it. So there is never much of it to be seen through at a time.
    later: f32,
    shines: Shines,
}

/// How it turns on its frame, and in how many seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spins {
    Not,
    /// Each about its own middle.
    Each(f32),
    /// All of them together about the middle of the frame.
    Together(f32),
}

/// What light there is in one of them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shines {
    /// None of its own.
    Not,
    Glass,
    Tubes,
}

/// The nest.
#[derive(Clone, Debug)]
pub(super) struct Nest {
    flocks: Vec<Flock>,
    /// Which frame of all there ever were stands in each place.
    ids: [i64; FRAMES],
    lamps: Lamps,
    /// How often it has still to be drawn as it fades, before anybody has seen any of it.
    warms: u8,
}

/// Times it is drawn like that, a point behind the door: what fades is drawn in another way than what does not, and
/// the first time is a slow one.
const WARMS: u8 = 3;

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
                       spins: Spins,
                       needs: u16,
                       shines: Shines| {
            let node = scene.add_instanced_mesh(mesh);
            flocks.push(Flock {
                node,
                on: on.to_vec(),
                tones: vec![[1.0; 3]; hues.len() * FRAMES],
                hues,
                spins,
                needs,
                winds: None,
                later: 0.0,
                shines,
            });
        };
        let shaped = |mesh: &dyn Fn(u32) -> MeshData,
                      small: [f32; 2],
                      stuff: StandardMaterial,
                      on: &[Mat4],
                      name: &str| {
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
        let made =
            |mesh: &dyn Fn(u32) -> MeshData, stuff: StandardMaterial, on: &[Mat4], name: &str| {
                let small = if on.len() > 1 { SMALL_ROSE } else { SMALL };
                shaped(mesh, small, stuff, on, name)
            };
        let v = Vec2::new;
        // The reveal: two rows of panes that face the way through. On one kind of frame a rose of three rows, on
        // another scales of gold that lie over each other.
        for (line, folds, slim, hues, stuff, needs) in [
            (
                [v(HOLE, -0.012), v(HOLE, -DEEP + 0.010)],
                48,
                1.42,
                Some((0.0, 0.08)),
                &leaded,
                has::GOLD,
            ),
            (
                [v(RIM + 0.002, -0.020), v(OUTER, -0.034)],
                46,
                1.12,
                Some((0.34, 0.50)),
                &leaded,
                has::ROSE,
            ),
            (
                [v(RIM + 0.002, -0.018), v(OUTER, -0.030)],
                38,
                0.92,
                None,
                &scales,
                has::SCALES,
            ),
        ] {
            let bloom = Bloom::over(&line, folds, slim, 0.0, hues.unwrap_or_default());
            let on: Vec<Mat4> = bloom.places().map(|(at, _)| at).collect();
            let colours: Vec<f32> = bloom.places().map(|(_, hue)| hue).collect();
            let (frame, pane) = petals(stuff, &on.repeat(FRAMES));
            let frame = frame.with_cast_shadow(false);
            add(
                scene,
                frame,
                &on,
                Vec::new(),
                Spins::Not,
                needs,
                Shines::Not,
            );
            let (colours, shines) = if hues.is_some() {
                (colours, Shines::Glass)
            } else {
                (Vec::new(), Shines::Not)
            };
            add(scene, pane, &on, colours, Spins::Not, needs, shines);
        }
        let one = [Mat4::IDENTITY];
        let gold = made(&frames::moulding, gilt, &one, "nest-moulding");
        add(
            scene,
            gold,
            &one,
            Vec::new(),
            Spins::Not,
            has::GOLD,
            Shines::Not,
        );
        let dark = plain(0x14_10_1e, 0.34, 0.6);
        let bronze = plain(0x2c_18_0a, 0.55, 0.9);
        for (stuff, needs) in [(dark, has::ROSE), (bronze, has::SCALES)] {
            let back = made(&frames::plate, stuff, &one, "nest-plate");
            add(
                scene,
                back,
                &one,
                Vec::new(),
                Spins::Not,
                needs,
                Shines::Not,
            );
        }
        let iron = made(&frames::scrolls, stuff.iron, &one, "nest-scrolls");
        add(
            scene,
            iron,
            &one,
            Vec::new(),
            Spins::Not,
            has::IRON,
            Shines::Not,
        );
        let light = plain(0xff_ff_ff, 0.6, 0.0);
        let lit = made(&frames::tubes, light, &one, "nest-tubes");
        add(
            scene,
            lit,
            &one,
            // Near the colour of the glass it lies against.
            vec![0.06],
            Spins::Not,
            has::GOLD,
            Shines::Tubes,
        );

        // Deep in the hollow it is always dark.
        let hollow = made(&frames::hollow, bronze, &one, "nest-hollow");
        add(
            scene,
            hollow,
            &one,
            Vec::new(),
            Spins::Not,
            has::GOLD,
            Shines::Not,
        );
        // A web of gold wire from rim to rim before iron and bare hoops, with drops of glass on it.
        let wire = made(&frames::web, gilt, &one, "nest-web");
        let together = Spins::Together(WEAVES);
        add(
            scene,
            wire,
            &one,
            Vec::new(),
            together,
            has::WEB,
            Shines::Not,
        );
        let (on, hues): (Vec<Mat4>, Vec<f32>) = frames::dew()
            .map(|(at, round)| (at, 0.2 + 0.16 * (round * TAU * 2.0).sin()))
            .unzip();
        let drop = |fine| sphere_mesh(1.0, 4 + fine * 2, 7 + fine * 3);
        let drops = shaped(&drop, SMALL_DROP, stuff.glass, &on, "nest-dew");
        add(scene, drops, &on, hues, together, has::WEB, Shines::Glass);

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
        for (shape, on, from, step, needs) in [
            (
                frames::medallion as fn(bool, u32) -> MeshData,
                &medals,
                0.45,
                0.02,
                has::IRON,
            ),
            (frames::medallion, &studs, 0.30, 0.0, has::SCALES),
        ] {
            let metal = made(&|fine| shape(true, fine), gilt, on, "nest-metal");
            add(
                scene,
                metal,
                on,
                Vec::new(),
                Spins::Each(TURN),
                needs,
                Shines::Not,
            );
            let glass = made(&|fine| shape(false, fine), stuff.glass, on, "nest-glass");
            let hues = (0..on.len()).map(|k| from + k as f32 * step).collect();
            add(
                scene,
                glass,
                on,
                hues,
                Spins::Each(TURN),
                needs,
                Shines::Glass,
            );
        }
        // The first ones are of wire.
        let wire = |all: [(f32, f32); 2]| {
            made(&|fine| frames::hoops(&all, fine), gilt, &one, "nest-hoops")
        };
        add(
            scene,
            wire(frames::BARE),
            &one,
            Vec::new(),
            Spins::Not,
            has::HOOPS,
            Shines::Not,
        );
        // And beside them wheels that turn in planes of their own.
        let (out, large, faces) = WHEEL;
        let on: Vec<Mat4> = ring(WHEELS, out, 0.0)
            .map(|(angle, at)| {
                Mat4::from_translation(at + Vec3::Z * 0.2)
                    * Mat4::from_rotation_z(angle)
                    * Mat4::from_rotation_y(-faces)
                    * Mat4::from_scale(Vec3::splat(large))
            })
            .collect();
        let gold = made(&frames::wheel, gilt, &on, "nest-wheels");
        let spins = |row: usize| {
            // The rows of its glass turn against each other.
            let way = if row.is_multiple_of(2) { 1.0 } else { -1.0 };
            Spins::Each(WHEEL_TURNS * way * (1.0 + 0.25 * row as f32))
        };
        add(
            scene,
            gold,
            &on,
            Vec::new(),
            spins(0),
            has::WHEELS,
            Shines::Not,
        );
        for row in 0..frames::ROWS.len() {
            let mesh = |lead: bool| move |fine: u32| frames::row(row, lead, fine);
            let leads = made(&mesh(true), lead, &on, "nest-wheel-lead");
            add(
                scene,
                leads,
                &on,
                Vec::new(),
                spins(row),
                has::WHEELS,
                Shines::Not,
            );
            let glass = made(&mesh(false), stuff.glass, &on, "nest-wheel-glass");
            let hues = (0..WHEELS)
                .map(|k| 0.2 * row as f32 + k as f32 / 3.0)
                .collect();
            add(
                scene,
                glass,
                &on,
                hues,
                spins(row),
                has::WHEELS,
                Shines::Glass,
            );
        }
        // What winds round the way in the end, in all colours.
        let first = flocks.len();
        let mut winds = Vec::new();
        let mut add = |scene: &mut Scene, mesh, on: &[Mat4], hues: Vec<f32>, needs, shines| {
            let node = scene.add_instanced_mesh(mesh);
            flocks.push(Flock {
                node,
                on: on.to_vec(),
                tones: vec![[1.0; 3]; hues.len() * FRAMES],
                hues,
                spins: Spins::Not,
                needs,
                winds: None,
                later: 0.0,
                shines,
            });
        };
        add(
            scene,
            wire(frames::LEFT),
            &one,
            Vec::new(),
            has::RIBBONS,
            Shines::Not,
        );
        winds.push(((0.41, ROUND), 0.0));
        // Large panes only have the colour of their own light, or they look painted.
        let mut clear = stuff.glass;
        clear.color = [0.12; 3];
        for (n, ribbons) in RIBBONS.iter().enumerate() {
            let on: Vec<Mat4> = ribbons.places().collect();
            let hues: Vec<f32> = (0..on.len())
                .map(|i| {
                    let (ribbon, pane) = (i / PANES, i % PANES);
                    // From one frame to the next the colours go on as those of the frames do.
                    0.5 * n as f32 + ribbon as f32 / ribbons.count as f32
                        - 0.115 * pane as f32 / PANES as f32
                })
                .collect();
            for (of, stuff, shines) in [
                (Ribbon::Lead, gilt, Shines::Not),
                (Ribbon::Glass, clear, Shines::Glass),
                (Ribbon::Tube, light, Shines::Tubes),
            ] {
                if of == Ribbon::Tube && n == 1 {
                    continue;
                }
                let hues = if shines == Shines::Not {
                    Vec::new()
                } else {
                    hues.clone()
                };
                let mesh = made(&|fine| ribbons.mesh(of, fine), stuff, &on, "nest-ribbons");
                let needs = if n < 2 { has::RIBBONS } else { has::FINE };
                add(scene, mesh, &on, hues, needs, shines);
                winds.push(((ribbons.twist, ribbons.round), LATER[n]));
            }
        }
        for (flock, (winds, later)) in flocks[first..].iter_mut().zip(winds) {
            (flock.winds, flock.later) = (Some(winds), later);
        }
        Self {
            flocks,
            ids: [i64::MIN; FRAMES],
            lamps: Lamps::new(scene),
            warms: WARMS,
        }
    }

    /// Draws it as `door` has it.
    pub fn draw(&mut self, scene: &mut Scene, door: &LastDoor) {
        let warms = self.warms > 0;
        self.warms = self.warms.saturating_sub(1);
        let (open, passed) = (door.open.max(if warms { 0.003 } else { 0.0 }), door.passed);
        let faint = if warms { 0.999 } else { door.there() };
        let there = open > 0.002 && faint > 0.002;
        let light = smooth(open * 1.6);
        let heat = door.heat();
        let of = |[calm, wild]: [f32; 2]| light * (calm + (wild - calm) * heat);
        let point = DOOR - Vec3::Z * BEHIND;
        let grown = size(open);
        let mut fresh = [false; FRAMES];
        let mut frames = [Mat4::IDENTITY; FRAMES];
        let mut straight = [Mat4::IDENTITY; FRAMES];
        let mut order: [i64; FRAMES] = std::array::from_fn(|slot| frame_in(slot, passed));
        if faint < 1.0 || door.metal(0.0) < 1.0 {
            // What is near is drawn first and hides what is behind it, though one sees through both.
            let from = |id: &i64| (stands(*id, passed) * grown - door.before() - BEHIND).abs();
            order.sort_unstable_by(|a, b| from(a).total_cmp(&from(b)));
        }
        for (slot, id) in order.into_iter().enumerate() {
            // Nobody who looks at the door sees what is behind them.
            if there {
                fresh[slot] = id != self.ids[slot];
                self.ids[slot] = id;
            }
            let far = stands(id, passed) * grown;
            let behind = door.ahead && far > (door.before() + BEHIND) * GROWS;
            let large = far * f32::from(u8::from(!behind));
            frames[slot] = Mat4::from_scale_rotation_translation(
                Vec3::splat(large),
                leans(id, door.turns) * Quat::from_rotation_z(turned(id, door.turns)),
                point + winds(id, door.turns, heat) * large + Vec3::Z * large,
            );
            // Ribbons neither lean nor stray, or they would not meet.
            straight[slot] = Mat4::from_scale_rotation_translation(
                Vec3::splat(large),
                Quat::IDENTITY,
                point + Vec3::Z * large,
            );
        }
        let ids = &self.ids;
        // What is behind the door is dark, so that nothing is as bright as the door.
        let shade: [f32; FRAMES] = std::array::from_fn(|slot| {
            0.25 + 0.75 * smooth((stands(ids[slot], passed) * grown - BEHIND * 0.9) / 7.0)
        });
        // Colour comes out of the depth, and goes through it in long waves.
        let glows: [f32; FRAMES] = std::array::from_fn(|slot| {
            let id = ids[slot] as f32;
            let wave = (TAU * (id * 0.2 + door.turns / 11.0)).sin();
            shade[slot] * smooth((id.abs() - LIGHTS[0]) / LIGHTS[1]) * (1.0 + 0.5 * heat * wave)
        });
        for flock in &mut self.flocks {
            // Large panes are dark but for their light, and would be smoke before the morning: they go with the metal.
            let large = flock.winds.is_some() && flock.shines == Shines::Glass;
            let faint = if flock.shines == Shines::Not || large {
                faint.min(door.metal(flock.later))
            } else {
                faint
            };
            let there = there && faint > 0.025;
            scene.set_visible(flock.node, there);
            let Some(mesh) = scene.instanced_mesh_mut(flock.node).filter(|_| there) else {
                continue;
            };
            mesh.material.opacity = faint;
            mesh.material.blend_mode = if faint < 1.0 {
                BlendMode::Alpha
            } else {
                BlendMode::Opaque
            };
            let each = flock.on.len();
            let round = |seconds: f32| Mat4::from_rotation_z(-door.turns * TAU / seconds);
            let (before, after) = match flock.spins {
                Spins::Not => (Mat4::IDENTITY, Mat4::IDENTITY),
                Spins::Each(seconds) => (Mat4::IDENTITY, round(seconds)),
                Spins::Together(seconds) => (round(seconds), Mat4::IDENTITY),
            };
            let wound: [Mat4; FRAMES] = match flock.winds {
                Some(winds) => std::array::from_fn(|slot| {
                    straight[slot] * Mat4::from_rotation_z(wound(ids[slot], winds, door.turns))
                }),
                None => frames,
            };
            mesh.refit_matrices(|i, matrix| {
                let (on, slot) = (flock.on[i % each], i / each);
                *matrix = if has(ids[slot]) & flock.needs != 0 {
                    wound[slot] * before * on * after
                } else {
                    Mat4::from_scale(Vec3::ZERO)
                };
            });
            mesh.material.emissive = match flock.shines {
                Shines::Not => {
                    // Of the small things on them nobody sees that.
                    for (slot, shade) in shade.iter().enumerate().filter(|_| each <= SHADED) {
                        for k in 0..each {
                            mesh.set_color_at(slot * each + k, [*shade; 3]);
                        }
                    }
                    continue;
                }
                Shines::Glass => of(GLASS),
                Shines::Tubes => of(TUBES),
            };
            let pieces = flock.hues.len();
            for slot in 0..FRAMES {
                let id = ids[slot];
                for k in (0..pieces).filter(|_| has(id) & flock.needs != 0) {
                    let tone = &mut flock.tones[slot * pieces + k];
                    if fresh[slot] {
                        let around = tint(id) + flock.hues[k];
                        *tone = if flock.shines == Shines::Glass {
                            let one = (id as u32).wrapping_mul(977).wrapping_add(k as u32);
                            pane_colour(around, one)
                        } else {
                            let [r, g, b, _] = hue(around);
                            [r, g, b]
                        };
                    }
                    // Ribbons have no colour but their light.
                    let more = if flock.winds.is_some() { 1.4 } else { 1.0 };
                    let glows = (0.06 + 0.94 * glows[slot]) * more;
                    mesh.set_color_at(slot * each + k, tone.map(|c| c * glows));
                }
            }
        }
        self.lamps.draw(scene, door, (grown, faint * light));
    }
}

#[cfg(test)]
mod tests;
