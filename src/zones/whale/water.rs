//! The water once the valve is open: a white front that runs from length to length, joints that
//! spit as it reaches them, a pipe that shakes on its brackets, and at last the jets over the slide.
//!
//! It all goes by one clock, so it looks the same in every run, and nothing is made as it goes.

mod leaks;
mod mouth;
mod shaders;
mod shudder;

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use relic::prelude::*;

use shaders::{COMMON_WGSL, INSIDE_WGSL, WET_WGSL};

use super::kit::{Batch, Rng, sheet, unsmooth};
use super::pipes::{self, GAPS, HALF, RUN};
use super::shell::towards;
use super::{TUBE, WALL_Z, lamps, passage};
use crate::interact::kit::find;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::zone::Animator;

/// When the water reaches each length and how long it takes to fill it, after the valve.
const FILLS: [(f32, f32); 3] = [(0.9, 1.4), (3.3, 1.4), (5.7, 1.4)];
/// When it comes out of the jets over the slide.
pub const ARRIVES: f32 = 7.9;
/// How long the clock runs: by then what ran out on the floor has dried as far as it will.
const LONG: f32 = 90.0;
/// The joints that let some by: both ends of every length, the couplings between, the last bend.
const JOINTS: [f32; 10] = [
    GAPS[0] + HALF,
    GAPS[0] - HALF,
    5.3,
    GAPS[1] + HALF,
    GAPS[1] - HALF,
    0.2,
    GAPS[2] + HALF,
    GAPS[2] - HALF,
    -3.4,
    -4.45,
];
/// Drops that hang from every joint and fall, how many each makes where it comes down, and those
/// of every jet.
const DRIPS: usize = 4;
const BREAKS: usize = 3;
const SPLASH: usize = 9;
/// The light of the hall at the run, without the flood: for what cannot ask the probes.
const ROOM: Vec3 = Vec3::new(0.30, 0.33, 0.34);

/// One drop, over and over: thrown from `from` every so often.
struct Drop {
    from: Vec3,
    speed: Vec3,
    size: f32,
    start: f32,
    every: f32,
    /// Hangs on before it falls, and swells.
    hangs: f32,
}

/// What the animation moves.
pub struct Flow {
    clock: NodeId,
    /// Everything drawn by a shader that has to be told the time since the valve.
    told: Vec<NodeId>,
    /// The pieces of the run, and the bolts of the lengths between them.
    pipe: Vec<NodeId>,
    bolts: Vec<NodeId>,
    /// The sign on the gate and its board.
    sign: Vec<NodeId>,
    drops: NodeId,
    thrown: Vec<Drop>,
}

/// Made by the puzzle, after the animation that moves it.
pub type Shared = Rc<RefCell<Option<Flow>>>;

/// When the water gets to `x` along the run.
pub fn reaches(x: f32) -> f32 {
    let mut knots = [(0.0, 0.0); 8];
    knots[0] = (11.6, 0.15);
    for (k, (gap, (from, takes))) in GAPS.into_iter().zip(FILLS).enumerate() {
        knots[1 + 2 * k] = (gap + HALF, from);
        knots[2 + 2 * k] = (gap - HALF, from + takes);
    }
    knots[7] = (-4.75, ARRIVES - 0.35);
    for pair in knots.windows(2) {
        let [(a, from), (b, to)] = [pair[0], pair[1]];
        if x >= b {
            return from + (to - from) * ((a - x) / (a - b)).clamp(0.0, 1.0);
        }
    }
    knots[7].1
}

/// Where a jet is `t` seconds after it left its nozzle.
fn fly(at: Vec3, way: Vec3, t: f32) -> Vec3 {
    at + way * (mouth::JET * t) - Vec3::Y * (4.9 * t * t)
}

/// Hides `node` until the valve is open, and again through the goggles if it belongs to today.
fn later(scene: &mut Scene, effects: &mut Vec<Effect>, node: NodeId, delay: f32, today: bool) {
    scene.set_visible(node, false);
    let show = Effect::new(Trigger::Solved, 0.0, EffectKind::Show(node)).after(delay);
    effects.push(if today { show.and(Trigger::Now) } else { show });
}

/// Builds the water, dry and hidden, with what brings it on. Runs after the bake.
pub fn build(scene: &mut Scene, effects: &mut Vec<Effect>, drop: StandardMaterial) -> Flow {
    let clock: NodeId = scene.add_group("flow", Transform::IDENTITY);
    effects.push(Effect::new(
        Trigger::Solved,
        LONG,
        EffectKind::Move {
            node: clock,
            from: Vec3::ZERO,
            to: Vec3::Y,
        },
    ));

    let lamp = lamps::BY_THE_RUN.extend(lamps::BY_THE_RUN_POWER);
    let shader = |body: &str| {
        ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{body}"))
            .with_uniform(0, [0.0, 0.0, 0.0, -WALL_Z])
            .with_uniform(1, lamp.to_array())
            .with_uniform(2, [ARRIVES, 0.0, 0.0, 0.0])
            .with_double_sided(true)
    };
    let add =
        |scene: &mut Scene, mesh: MeshData, look: ShaderMaterial, name: &str, at: Vec3| -> NodeId {
            let mesh = Mesh::from_shader(Geometry::custom(mesh), look);
            scene.add(
                mesh.with_name(name)
                    .with_position(at)
                    .with_cast_shadow(false),
            )
        };
    let mut told = Vec::new();

    // In the lengths.
    for (x, (from, takes)) in GAPS.into_iter().zip(FILLS) {
        let look = shader(INSIDE_WGSL)
            .transparent()
            .with_double_sided(false)
            .with_uniform(2, [x + HALF, takes, pipes::SEEN, RUN.0])
            .with_uniform(3, [RUN.1, 0.0, 0.0, 0.0]);
        let look = look.with_uniform(0, [0.0, 0.0, from, -WALL_Z]);
        let node = add(scene, pipes::water(), look, "run-water", pipes::on(x));
        later(scene, effects, node, from, false);
        told.push(node);
    }

    // At the joints.
    let mut wet = shader(WET_WGSL)
        .transparent()
        .with_uniform(2, [RUN.0, RUN.1, pipes::PIPE, 0.0]);
    for (k, x) in JOINTS.into_iter().enumerate() {
        let down = leaks::lands(k);
        wet.uniforms[4 + k] = [reaches(x), x, down.x, down.z];
    }
    let sweat = shader(shudder::SWEAT_WGSL)
        .transparent()
        .with_double_sided(false);
    shudder::knocks(effects);
    for (mesh, look, name) in [
        (damp(), wet, "run-wet"),
        (shudder::skin(), sweat, "run-sweat"),
        (leaks::mesh(), leaks::look(ROOM), "run-spray"),
    ] {
        let node = add(scene, mesh, look, name, Vec3::ZERO);
        later(scene, effects, node, 0.0, true);
        told.push(node);
    }

    // Over the slide, from its first cough on.
    let sheet = shader(mouth::wgsl::SHEET_WGSL)
        .transparent()
        .with_uniform(3, lamps::WAY.extend(0.0).to_array());
    let pool = shader(mouth::wgsl::POOL_WGSL)
        .transparent()
        .with_uniform(3, lamps::WAY.extend(0.0).to_array())
        .with_uniform(4, pipes::lip().extend(TUBE).to_array());
    let early = ARRIVES - mouth::EARLY;
    for (mesh, look, from) in [
        (mouth::ground(), pool, early),
        (mouth::floor(), sheet, ARRIVES),
        (mouth::fans(), mouth::fans_look(), early),
        (mouth::breath(), mouth::breath_look(), early),
    ] {
        let node = add(scene, mesh, look, "run-water", Vec3::ZERO);
        later(scene, effects, node, from, false);
        told.push(node);
    }
    for node in find(scene, "slide-water") {
        later(scene, effects, node, ARRIVES + 0.3, false);
    }

    let thrown = drops();
    let nowhere =
        Mat4::from_scale_rotation_translation(Vec3::splat(1e-4), Quat::IDENTITY, pipes::on(2.0));
    let mesh = InstancedMesh::from_matrices(
        Geometry::custom(sphere_mesh(1.0, 4, 6)),
        drop,
        thrown.iter().map(|_| nowhere),
    );
    let drops = scene.add_instanced_mesh(mesh.with_name("run-drops").with_cast_shadow(false));
    later(scene, effects, drops, 0.0, true);
    Flow {
        clock,
        told,
        pipe: find(scene, "pipe-run"),
        bolts: find(scene, "run-bolts"),
        sign: ["gate-sign", "gate-board"]
            .into_iter()
            .flat_map(|name| find(scene, name))
            .collect(),
        drops,
        thrown,
    }
}

/// The wall under every joint, and the floor along the whole run as one sheet, for what comes down
/// at one joint meets what comes down at the next.
fn damp() -> MeshData {
    let mut batch = Batch::new();
    for (k, x) in JOINTS.into_iter().enumerate() {
        let id = k as f32 + 0.5;
        let wall = |u: f32, v: f32| {
            (
                Vec3::new(x + (u - 0.5) * 0.9, v * (RUN.0 + 0.05), -WALL_Z + 0.018),
                [id, v],
            )
        };
        batch.add(&towards(sheet(1, 1, wall), Vec3::Z), Mat4::IDENTITY);
    }
    let (from, to) = (JOINTS[JOINTS.len() - 1] - 1.7, JOINTS[0] + 1.7);
    let floor = |u: f32, v: f32| {
        (
            Vec3::new(from + (to - from) * u, 0.0125, -WALL_Z + 4.8 * v),
            [-1.0, v],
        )
    };
    batch.add(&towards(sheet(1, 1, floor), Vec3::Y), Mat4::IDENTITY);
    pipes::whole(batch)
}

/// Every drop there is: what hangs from the joints, what that makes on the floor, what jumps off
/// the bore. What the cords at the joints throw up is drawn with them.
fn drops() -> Vec<Drop> {
    let mut rng = Rng::new(31);
    let mut drops = Vec::new();
    for x in JOINTS {
        let start = reaches(x);
        for k in 0..DRIPS {
            let a = -FRAC_PI_2 + rng.jitter(0.4);
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let round = Vec3::new(side * 0.012, a.sin() * 0.188, a.cos() * 0.188);
            let drip = Drop {
                from: pipes::on(x) + round,
                speed: Vec3::ZERO,
                size: rng.range(0.0030, 0.0046),
                start: start + 0.5 + 0.45 * k as f32,
                every: rng.range(1.1, 2.6),
                hangs: 0.55,
            };
            let falls = ((drip.from.y - 0.015) / 4.9).sqrt();
            for _ in 0..BREAKS {
                let b = rng.range(0.0, TAU);
                let out = Vec3::new(b.cos(), 0.0, b.sin());
                drops.push(Drop {
                    from: drip.from.with_y(0.016),
                    speed: out * rng.range(0.15, 0.6) + Vec3::Y * rng.range(0.5, 1.3),
                    size: rng.range(0.0010, 0.0021),
                    start: drip.start + drip.hangs + falls,
                    every: drip.every,
                    hangs: 0.0,
                });
            }
            drops.push(drip);
        }
    }
    for (at, way) in pipes::jets() {
        let time = mouth::lands(at, way);
        for k in 0..SPLASH {
            let inwards = (pipes::lip() - fly(at, way, time))
                .with_z(0.0)
                .normalize_or(Vec3::Y);
            let hop = inwards * rng.range(0.7, 1.7)
                + Vec3::new(rng.jitter(0.6), rng.range(0.1, 0.8), rng.range(-1.5, 0.1));
            drops.push(Drop {
                from: fly(at, way, time) + inwards * 0.02,
                speed: hop,
                size: rng.range(0.0030, 0.0062),
                start: ARRIVES + time + 0.5 * k as f32 / SPLASH as f32,
                every: 0.5,
                hangs: 0.0,
            });
        }
    }
    drops
}

impl Drop {
    /// Where it is `since` the valve, how fast it goes and how much of it there is; nothing while
    /// it is not in the air.
    fn at(&self, since: f32) -> Option<(Vec3, Vec3, f32)> {
        let age = since - self.start;
        if age < 0.0 {
            return None;
        }
        let t = age % self.every - self.hangs;
        if t < 0.0 {
            let grown = 1.0 + t / self.hangs;
            return Some((self.from, Vec3::ZERO, 0.3 + 0.7 * grown));
        }
        let speed = self.speed - Vec3::Y * (9.8 * t);
        let p = self.from + self.speed * t - Vec3::Y * (4.9 * t * t);
        // Until it meets the bore, or else the floor or the wall.
        let bore = p - pipes::lip();
        let free = if bore.z < 0.0 && bore.x.abs() < 1.0 {
            bore.x.hypot(bore.y) < TUBE - 0.012
        } else {
            p.y > 0.015 && p.z > -WALL_Z + 0.02
        };
        free.then_some((p, speed, 1.0))
    }
}

/// Seconds since the valve was opened, `0.0` while it is shut. The clock is a node that the game
/// moves up by one with a soft start and end, which are taken out again.
fn since(scene: &Scene, clock: NodeId) -> f32 {
    let eased = scene
        .graph()
        .node(clock)
        .map_or(0.0, |n| n.transform.position.y);
    LONG * unsmooth(eased)
}

/// Moves the water.
pub fn animate(flow: Shared) -> Animator {
    Box::new(move |scene: &mut Scene, _: f32| {
        let flow = flow.borrow();
        let Some(flow) = flow.as_ref() else { return };
        let now = since(scene, flow.clock);
        if now <= 0.0 {
            return;
        }
        for node in &flow.told {
            if let Some(look) = scene.shader_mut(*node) {
                look.uniforms[0][0] = now;
            }
        }
        for (k, node) in flow.pipe.iter().enumerate() {
            if let Some(t) = scene.transform_mut(*node) {
                t.position = shudder::piece(k, now);
            }
        }
        for (k, node) in flow.bolts.iter().enumerate() {
            if let Some(t) = scene.transform_mut(*node) {
                t.position = shudder::bolted(k, now);
            }
        }
        // It hangs by its upper edge.
        let swing = Quat::from_rotation_x(mouth::sign(now));
        for node in &flow.sign {
            if let Some(t) = scene.transform_mut(*node) {
                t.rotation = swing;
                t.position = passage::HANGS - swing * passage::HANGS;
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(flow.drops) {
            for (k, drop) in flow.thrown.iter().enumerate() {
                let place = match drop.at(now) {
                    Some((at, speed, whole)) => {
                        let fast = speed.length();
                        let turn =
                            Quat::from_rotation_arc(Vec3::Y, speed.normalize_or(Vec3::NEG_Y));
                        // As a photograph shows them: drawn out along the way they go.
                        let long = Vec3::new(1.0, 1.0 + 1.1 * fast, 1.0)
                            * (drop.size * whole)
                            * Vec3::new(1.0 - 0.06 * fast, 1.0, 1.0 - 0.06 * fast);
                        Mat4::from_scale_rotation_translation(
                            long.max(Vec3::splat(0.001)),
                            turn,
                            at,
                        )
                    }
                    None => Mat4::from_scale_rotation_translation(
                        Vec3::splat(1e-4),
                        Quat::IDENTITY,
                        drop.from,
                    ),
                };
                mesh.set_matrix_at(k, place);
            }
        }
    })
}

#[cfg(test)]
mod check {
    use super::*;

    /// The water runs one way and is at the slide when the jets start; its clock is true.
    #[test]
    fn the_water_gets_there_in_order() {
        let mut last = 0.0;
        for k in 0..=160 {
            let now = reaches(11.6 - k as f32 * 0.1);
            assert!(now >= last, "it runs back at {k}");
            last = now;
        }
        assert!(last < ARRIVES && last > FILLS[2].0 + FILLS[2].1);
        for k in 0..=20 {
            let k = k as f32 / 20.0;
            let eased = k * k * (3.0 - 2.0 * k);
            let mut scene = Scene::new();
            let clock = scene.add_group(
                "flow",
                Transform {
                    position: Vec3::Y * eased,
                    ..Transform::IDENTITY
                },
            );
            assert!((since(&scene, clock) - k * LONG).abs() < 0.03, "{k}");
        }
    }

    /// Drops stay in the hall or in the bore, whenever one looks.
    #[test]
    fn no_drop_leaves_the_hall() {
        let drops = drops();
        assert!(drops.len() < 350, "{}", drops.len());
        let mut seen = 0;
        for step in 0..(LONG * 60.0) as usize {
            for (at, _, _) in drops.iter().filter_map(|d| d.at(step as f32 / 60.0)) {
                let bore = at - pipes::lip();
                let inside = bore.x.hypot(bore.y) < TUBE && bore.z < 0.2 && bore.z > -2.6;
                assert!(inside || (at.z > -WALL_Z && at.y > 0.0), "{at}");
                seen += 1;
            }
        }
        assert!(seen > 10_000, "{seen}");
    }
}
