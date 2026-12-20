//! What lifts a length into its gap and what holds it there. Over every gap an arm stands out from
//! the wall with a small hoist on it, and from its hook two slings hang in the gap, as they were
//! left. The length is laid in them and goes up, its bolts loose in their holes; as it is drawn home
//! ([`super::draw`]) they run in one after the other, crosswise as a fitter does it, each with a last
//! tug that squeezes the gasket out.
//!
//! All of it goes by one clock to a gap, which the game starts when the length is let go, and the
//! hand on the gap's wheel carries on.

use std::cell::RefCell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use relic::prelude::*;

use super::super::body::Skinned;
use super::super::kit::{self, eased, smooth, unsmooth};
use super::draw::{self, HANGS, Moment, Way};
use super::dust;
use super::fit::{self, THERE};
use super::length::Cell;
use super::{GAPS, HALF, PIPE, on, whole};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::zone::Animator;

/// How long the clock of a gap runs.
const LONG: f32 = 8.0;
/// The eye of the arm, over the axis of the run.
const ARM: f32 = 1.12;
/// The slings: how far to either side of the middle they hang, how far it is from the bar down to
/// the axis of what lies in them, and how wide their webbing is.
const APART: f32 = 0.335;
const SLING: f32 = 0.70;
const WEBBING: f32 = 0.046;
/// How much higher they hang with nothing in them.
const EMPTY: f32 = 0.06;
/// When the hook is let down a little, with the bolts in.
const SLACK: (f32, f32) = (2.81, 2.94);
/// When the first bolt runs in, how long after the one before it each comes, how long it spins and
/// when it gets its last tug.
const BOLTS: f32 = HANGS;
const EACH: f32 = 0.13;
const SPINS: f32 = 0.32;
const TUG: (f32, f32) = (0.355, 0.425);
/// How far out a bolt starts, how often it goes round, and how far the tug takes it. That far out
/// the end of its shank is just inside the flange it came in: it clears the one it goes into.
const OUT: f32 = 0.078;
const ROUNDS: f32 = 3.0;
const TUGGED: f32 = 0.75;
/// The circle they stand on, and the radius of their heads.
const CIRCLE: f32 = 0.1545;
const HEAD: f32 = 0.0275;
/// The order round a flange: always the one opposite.
const ORDER: [usize; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
/// How long the dust of the knock hangs about.
const DUST: f32 = 2.2;

/// Bones of a gap: the hook with its bar, then two slings of a cradle and two runs.
const HUNG: usize = 7;
/// And those of what holds it: sixteen bolts, two gaskets, and the nuts behind the fixed flanges.
const HOLDS: usize = 19;
const NUTS: usize = 18;
/// A bone's scale while what is on it is not there yet.
const GONE: Vec3 = Vec3::splat(1e-3);

/// What is moved.
pub struct Rig {
    clocks: [NodeId; 3],
    /// How far each gap's wheel has been turned.
    hands: [NodeId; 3],
    /// [`HUNG`] for every gap.
    hung: Vec<NodeId>,
    /// [`draw::BONES`] for every gap: the clamps.
    clamps: Vec<NodeId>,
    /// [`HOLDS`] for every gap, and the mesh they carry.
    holds: Vec<NodeId>,
    bolts: NodeId,
    dust: NodeId,
    drip: NodeId,
}

/// Made by the puzzle, after the animation that moves it.
pub type Shared = Rc<RefCell<Option<Rig>>>;

/// The eye of the arm over the gap at `x`.
fn eye(x: f32) -> Vec3 {
    on(x) + Vec3::Y * ARM
}

/// Where bone `bone` of the slings is when they are taut round a length in its place.
fn taut(x: f32, bone: usize) -> Vec3 {
    let bar = on(x) + Vec3::Y * SLING;
    let Some(bone) = bone.checked_sub(1) else {
        return bar;
    };
    let aside = Vec3::X * if bone < 3 { -APART } else { APART };
    let side = match bone % 3 {
        0 => return on(x) + aside,
        1 => -1.0,
        _ => 1.0,
    };
    on(x) + aside + Vec3::new(0.0, SLING * 0.5, side * (PIPE + 0.02) * 0.5)
}

/// A bolt of the sixteen: the side it is on, its angle round the flange and its turn.
fn bolt(b: usize) -> (f32, f32, f32) {
    let side = if b < 8 { -1.0 } else { 1.0 };
    let a = ((b % 8) as f32 + 0.5) / 8.0 * TAU;
    let turn = ORDER.iter().position(|o| *o == b % 8).unwrap_or_default() as f32;
    // The two flanges are not done in step.
    let late = if b < 8 { 0.0 } else { 0.5 };
    (side, a, BOLTS + (turn + late) * EACH)
}

/// Where what holds the gap at `x` has its bones: the bolts under their heads, then the gaskets,
/// then all the nuts.
fn seat(x: f32, bone: usize) -> Vec3 {
    if bone < 16 {
        let (side, a, _) = bolt(bone);
        on(x + side * (HALF - 0.0365)) + Vec3::new(0.0, a.cos() * CIRCLE, a.sin() * CIRCLE)
    } else if bone == NUTS {
        on(x)
    } else {
        let side = if bone == 16 { -1.0 } else { 1.0 };
        on(x + side * (HALF - 0.004))
    }
}

/// Builds it: arms and slings that are there from the start, and what holds the lengths, hidden.
/// Gap `k` is filled by the step `steps[k]` and drawn home with the fixture `k`. Runs after the bake.
pub fn build(
    scene: &mut Scene,
    effects: &mut Vec<Effect>,
    look: StandardMaterial,
    steps: [usize; 3],
) -> Rig {
    let mut clock = |trigger: Trigger, seconds: f32| {
        let node = scene.add_group("fit-clock", Transform::IDENTITY);
        let tick = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::Y,
        };
        effects.push(Effect::new(trigger, seconds, tick));
        node
    };
    let clocks = steps.map(|step| clock(Trigger::Step(step), LONG));
    let hands = [0, 1, 2].map(|k| clock(Trigger::Holding(k), 0.0));
    let bone = |scene: &mut Scene, at: Vec3| -> NodeId {
        scene.add_group("rig-bone", Transform::from_translation(at))
    };

    // The arms and the slings, in one mesh.
    let still = bone(scene, Vec3::ZERO);
    let (mut bones, mut binds) = (vec![still], vec![Mat4::IDENTITY]);
    let mut skin = Skinned::default();
    for (k, x) in GAPS.into_iter().enumerate() {
        tackle::tackle(&mut skin, k, x);
        for b in 0..HUNG {
            bones.push(bone(scene, taut(x, b)));
            binds.push(Mat4::from_translation(-taut(x, b)));
        }
    }
    let hung = bones[1..].to_vec();
    for x in GAPS {
        draw::clamp(&mut skin, bones.len() as u16, x);
        for b in 0..draw::BONES {
            bones.push(bone(scene, draw::seat(x, b)));
            binds.push(Mat4::from_translation(-draw::seat(x, b)));
        }
    }
    let clamps = bones[1 + hung.len()..].to_vec();
    if let Some(node) = skinned(scene, skin, Skeleton::new(bones, binds), look, "run-tackle") {
        scene.set_visible(node, false);
        effects.push(Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)));
    }

    // Bolts and gaskets. Those of a gap hang from a group, which is knocked about with the length.
    let (mut bones, mut binds) = (Vec::new(), Vec::new());
    let mut skin = Skinned::default();
    for (k, x) in GAPS.into_iter().enumerate() {
        let group: NodeId = scene.add_group("run-bolts", Transform::IDENTITY);
        for b in 0..HOLDS {
            let at = seat(x, b);
            let own = (k * HOLDS + b) as u16;
            let mesh = match b {
                0..16 => fastener(at, bolt(b).0),
                NUTS => nuts(x),
                _ => gasket(at, x),
            };
            skin.add(mesh, |_| ([own, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]));
            let node = bone(scene, at);
            scene.graph_mut().set_parent(node, Some(group));
            bones.push(node);
            binds.push(Mat4::from_translation(-at));
        }
    }
    let holds = bones.clone();
    let bolts =
        skinned(scene, skin, Skeleton::new(bones, binds), look, "run-holds").unwrap_or(still);
    scene.set_visible(bolts, false);

    let dust = scene.add(
        Mesh::from_shader(
            Geometry::custom(dust::puffs()),
            ShaderMaterial::from_fragment(dust::DUST_WGSL)
                .transparent()
                .with_double_sided(true),
        )
        .with_name("run-dust")
        .with_cast_shadow(false),
    );
    scene.set_visible(dust, false);
    let drip = draw::drops(scene);
    Rig {
        clocks,
        hands,
        hung,
        clamps,
        holds,
        bolts,
        dust,
        drip,
    }
}

fn skinned(
    scene: &mut Scene,
    skin: Skinned,
    skeleton: Skeleton,
    look: StandardMaterial,
    name: &str,
) -> Option<NodeId> {
    let mesh = skin.mesh?;
    Some(
        scene.add_skinned_mesh(
            SkinnedMesh::new(mesh, skin.bones, skin.weights, skeleton, look)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false),
        ),
    )
}

/// A bolt whose washer lies on the flange at `at`, on `side` of the gap: its head towards the
/// middle of the gap, with a stripe of paint on it as fitters make one.
fn fastener(at: Vec3, side: f32) -> MeshData {
    let mut skin = Skinned::default();
    let none = |_: Vec3| ([0; 4], [0.0; 4]);
    let x = Vec3::X * side;
    let mut bright = Parts::new();
    bright.rod(at - x * 0.0035, at, HEAD * 1.17, 14);
    skin.add(Cell::Bright.dye(bright.mesh()), none);
    let mut steel = Parts::new();
    steel.rod(at - x * 0.0205, at - x * 0.0035, HEAD, 6).rod(
        at - x * 0.004,
        at + x * 0.098,
        0.0098,
        8,
    );
    skin.add(Cell::Bolt.dye(steel.mesh()), none);
    let mut mark = Parts::new();
    mark.add(
        &eased(Vec3::new(0.0016, HEAD * 1.10, 0.0125), 0.0005),
        Mat4::from_rotation_translation(Quat::IDENTITY, at - x * 0.0212 + Vec3::Y * HEAD * 0.46),
    );
    skin.add(Cell::Mark.dye(mark.mesh()), none);
    skin.mesh
        .unwrap_or_else(|| MeshData::new(Vec::new(), Vec::new()))
}

/// The nuts of the gap at `x`. They wait behind the fixed flanges: a bolt that is not in yet would
/// otherwise carry its own through both.
fn nuts(x: f32) -> MeshData {
    let mut steel = Parts::new();
    for b in 0..16 {
        let (at, way) = (seat(x, b), Vec3::X * bolt(b).0);
        steel.rod(at + way * 0.0615, at + way * 0.0790, HEAD, 6);
    }
    Cell::Bolt.dye(steel.mesh())
}

/// The rubber between two flanges, whose middle is at `at`, for the gap at `x`.
fn gasket(at: Vec3, x: f32) -> MeshData {
    let ring = kit::lathe(
        &[
            (0.150, -0.0055),
            (0.1835, -0.0055),
            (0.1865, -0.0028),
            (0.1872, 0.0),
            (0.1865, 0.0028),
            (0.1835, 0.0055),
            (0.150, 0.0055),
        ],
        40,
    );
    let turn = Quat::from_rotation_z(if at.x > x { -FRAC_PI_2 } else { FRAC_PI_2 });
    let mut batch = kit::Batch::new();
    batch.at(&ring, at, turn);
    Cell::Rubber.dye(whole(batch))
}

/// Seconds since the length was let go into the gap whose clock this is.
fn since(scene: &Scene, clock: NodeId) -> f32 {
    let eased = scene
        .graph()
        .node(clock)
        .map_or(0.0, |n| n.transform.position.y);
    LONG * unsmooth(eased)
}

/// How a bolt that starts at `from` stands at `t`: how far out, and how far it has turned.
fn driven(t: f32, from: f32) -> (f32, f32) {
    let u = ((t - from) / SPINS).clamp(0.0, 1.0);
    let ran = 1.0 - (1.0 - u) * (1.0 - u);
    let tug = smooth(from + TUG.0, from + TUG.1, t);
    (OUT * (1.0 - ran), ROUNDS * TAU * ran + TUGGED * tug)
}

/// How far in the bolts of one flange are with their tugs, of `1.0`.
fn squeezed(t: f32, side: f32) -> f32 {
    let own = (0..16).map(bolt).filter(|b| b.0 == side);
    own.map(|(_, _, from)| smooth(from + TUG.0, from + TUG.1, t))
        .sum::<f32>()
        / 8.0
}

/// Moves it.
pub fn animate(rig: Shared) -> Animator {
    let mut last = 0.0_f32;
    let mut drawn = [None; 3];
    let mut moments = [Moment::default(); 3];
    Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - last).clamp(0.0, 0.1);
        last = time;
        let rig = rig.borrow();
        let Some(rig) = rig.as_ref() else { return };
        let (mut puff, mut leak) = (None, None);
        let mut any = false;
        for (k, x) in GAPS.into_iter().enumerate() {
            let mut clock = since(scene, rig.clocks[k]);
            // The clock stood still for this picture: it goes on with the length.
            if clock > 0.0 {
                clock = (clock + dt).min(LONG);
            }
            let way = Way::new(k, clock, scene.world_position(rig.hands[k]).y);
            let moment = &mut moments[k];
            let shook = moment.moves();
            moment.step(k, way.hand, dt);
            any |= clock >= THERE;
            if moment.puff.0 < DUST && puff.is_none_or(|(_, age)| moment.puff.0 < age) {
                puff = Some((x, moment.puff.0));
            }
            if !moment.leak.dry() {
                leak = Some((x, moment.leak));
            }
            if drawn[k] == Some(way) && !shook {
                continue;
            }
            drawn[k] = Some(way);
            let jolt = moment.thrown();
            hang(scene, &rig.hung[k * HUNG..(k + 1) * HUNG], x, way, jolt);
            hold(scene, &rig.holds[k * HOLDS..(k + 1) * HOLDS], x, way);
            let clamp = k * draw::BONES..(k + 1) * draw::BONES;
            draw::work(scene, &rig.clamps[clamp], x, way, jolt * 0.5);
        }
        scene.set_visible(rig.bolts, any);
        scene.set_visible(rig.dust, puff.is_some());
        if let Some((x, age)) = puff {
            if let Some(t) = scene.transform_mut(rig.dust) {
                t.position = on(x);
            }
            if let Some(look) = scene.shader_mut(rig.dust) {
                look.uniforms[0] = [age, x, 0.0, 0.0];
            }
        }
        let (x, leak): (f32, draw::Leak) = leak.unwrap_or_default();
        leak.show(scene, rig.drip, x);
    })
}

/// Where the length in the gap at `x` is, its middle and how it is turned.
fn lies(x: f32, way: Way) -> (Vec3, Quat) {
    (
        on(x) + fit::off(way.t) + fit::sag(way.hand),
        fit::straightened(way.hand) * fit::turned(way.t),
    )
}

/// The slings over the gap at `x`, jolted by `jolt`.
fn hang(scene: &mut Scene, bones: &[NodeId], x: f32, way: Way, jolt: Vec3) {
    let now = way.t;
    let taken = smooth(0.03, THERE, now);
    let slack = smooth(SLACK.0, SLACK.1, now);
    // What lies in them, or where they hang with nothing.
    let off = fit::off(now) + fit::sag(way.hand);
    let lies =
        on(x) + off * taken + Vec3::Y * (EMPTY * (1.0 - taken) - 0.013 * slack) + jolt * slack;
    let from = eye(x);
    let up = (from - lies).normalize_or(Vec3::Y);
    let lean = Quat::from_rotation_arc(Vec3::Y, up);
    // The length is handed in askew: the cradles lie square round it, the runs take half of that.
    let yaw = fit::askew(now) * taken * (1.0 - way.hand);
    let round = Quat::from_rotation_y(yaw) * lean;
    let run = Quat::from_rotation_y(yaw * 0.5) * lean;
    // The bar tips as the weight comes on.
    let tips =
        0.035 * (way.clock * 13.0).sin() * smooth(0.10, 0.3, way.clock) * (-way.clock * 2.2).exp()
            + jolt.x * 3.0;
    let hook = lies + up * (SLING - 0.060 * slack) + jolt;
    let bulge = -0.040 * (1.0 - taken) + 0.050 * slack;
    for (b, node) in bones.iter().enumerate() {
        let own = taut(x, b);
        let (bar, axis) = (taut(x, 0), on(x));
        let (at, turn) = match b {
            0 => (hook, lean * Quat::from_rotation_z(tips)),
            1 | 4 => (lies + round * (own - axis), round),
            _ => {
                let side = (own.z - axis.z).signum();
                let (with_bar, with_load) =
                    (hook + lean * (own - bar), lies + round * (own - axis));
                let middle = (with_bar + with_load) * 0.5;
                (middle + run * Vec3::Z * (side * bulge), run)
            }
        };
        if let Some(t) = scene.transform_mut(*node) {
            (t.position, t.rotation) = (at, turn);
        }
    }
}

/// The bolts, nuts and gaskets of the gap at `x`. The bolts come with the length.
fn hold(scene: &mut Scene, bones: &[NodeId], x: f32, way: Way) {
    let now = way.t;
    let (lies, askew) = lies(x, way);
    let here = if now >= THERE { Vec3::ONE } else { GONE };
    for (b, node) in bones.iter().enumerate() {
        let at = seat(x, b);
        let Some(t) = scene.transform_mut(*node) else {
            continue;
        };
        if b < 16 {
            let (side, _, from) = bolt(b);
            let (out, turned) = driven(now, from);
            t.position = lies + askew * (at - Vec3::X * (side * out) - on(x));
            t.rotation = askew * Quat::from_rotation_x(side * turned);
            t.scale = here;
        } else if b == NUTS {
            t.scale = here;
        } else {
            let side = if b == 16 { -1.0 } else { 1.0 };
            let g = squeezed(now, side);
            let wide = 0.955 + 0.072 * g;
            // It hangs in the gap with the length's bolts through it, and is drawn up with them.
            t.position = at + (lies - on(x)) * 0.5;
            t.scale = if now >= fit::HOME {
                Vec3::new(1.0 - 0.35 * g, wide, wide)
            } else {
                GONE
            };
        }
    }
}

#[cfg(test)]
mod check;
mod tackle;
