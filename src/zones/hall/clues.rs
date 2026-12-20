//! What the hall says about its right mouth: one clue for each of the four choices, with a
//! variant for every mouth it can be, and the gentler hint after two misses. What only the
//! goggles show depends on [`Trigger::Then`]: today those rooms look alike, whichever is right.

use std::f32::consts::PI;

use relic::prelude::*;

use super::fittings::{self, BOARD, BOARD_SIZE};
use super::geo::{Cut, Sheets, facing, hash};
use super::junk::flip_flop;
use super::motion::Cues;
use super::paint::{Fresh, Paint};
use super::trough::{STEP_FRONT, STEP_TOP};
use super::{
    BACK, MOUTH_HEIGHT, bars, fixings, keep, level, mouth, play, pools, shade, shoes, sunday,
    thrift, wet,
};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::Stuff;
use crate::route::MOUTHS;

/// The number each mouth, from the left, carries through the goggles at the last choice: never
/// the one it would have counted from either end.
pub(super) const JUMBLE: [usize; MOUTHS] = [4, 7, 1, 9, 2, 8, 6, 3, 5];
/// Height of the chain across a closed slide's steps, at the grab rails.
const CHAIN_Y: f32 = 0.82;
/// Half the distance between the grab rails.
const RAILS: f32 = 0.82;

/// The right mouth at `pick`.
const fn right(pick: usize, mouth: usize) -> Trigger {
    Trigger::Right { pick, mouth }
}

/// What a clue is made of: nodes that share meshes, shown by one effect each.
struct Set<'a> {
    scene: &'a mut Scene,
    effects: &'a mut Vec<Effect>,
}

impl Set<'_> {
    /// Adds `mesh` at `at`, shown while `state` holds (and the goggles are on, if `then`).
    fn show(
        &mut self,
        name: &str,
        (mesh, material): (&Geometry, StandardMaterial),
        at: Vec3,
        (state, then): (Trigger, bool),
    ) {
        let node = self.scene.add(
            Mesh::new(mesh.clone(), material)
                .with_name(name)
                .with_position(at),
        );
        let effect = Effect::new(state, 0.0, EffectKind::Show(node));
        self.effects.push(if then {
            effect.and(Trigger::Then)
        } else {
            effect
        });
    }
}

/// One mesh out of `sheets`.
fn one(sheets: Sheets) -> Geometry {
    let mesh = sheets.finish().into_iter().next();
    Geometry::custom(mesh.unwrap_or(MeshData::new(Vec::new(), Vec::new())))
}

/// The first choice: only the right slide has water running.
fn water(set: &mut Set<'_>) {
    for index in 0..MOUTHS {
        for node in wet::stream(set.scene, index) {
            let show = EffectKind::Show(node);
            set.effects.push(Effect::new(right(0, index), 0.0, show));
        }
    }
}

/// What stands on the floor at the second visit, today, and the basin's water out of its way.
fn flood(set: &mut Set<'_>) {
    let awash = |kind: EffectKind| Effect::new(Trigger::Pick(1), 0.0, kind).and(Trigger::Now);
    let film = pools::flood(set.scene);
    set.effects.push(awash(EffectKind::Show(film)));
    for node in kit::find(set.scene, "hall-water") {
        let at = set
            .scene
            .graph()
            .node(node)
            .map(|node| node.transform.position);
        if let Some(from) = at {
            let to = from - Vec3::Y * 60.0;
            set.effects.push(awash(EffectKind::Move { node, from, to }));
        }
    }
}

/// At the last visit the ceiling still drips of what filled the hall.
fn drips(set: &mut Set<'_>) {
    let node = wet::drips(set.scene);
    let show = Effect::new(Trigger::Pick(level::LOW), 0.0, EffectKind::Show(node));
    set.effects.push(show.and(Trigger::Now));
}

/// The second: the rings have left their places and lie in a line to the right slide.
fn rings(set: &mut Set<'_>, cues: &Cues) {
    for index in 0..MOUTHS {
        set.effects.extend([
            Effect::new(right(1, index), 0.0, EffectKind::Show(cues.strung[index])),
            Effect::new(
                Trigger::Lit(index),
                0.0,
                EffectKind::Show(cues.right[index]),
            ),
        ]);
    }
    for (k, node) in cues.visit.into_iter().enumerate() {
        let show = EffectKind::Show(node);
        set.effects
            .push(Effect::new(Trigger::Pick(k + 1), 0.0, show));
    }
    set.effects.extend([
        Effect::new(Trigger::Mercy, 0.0, EffectKind::Show(cues.mercy)),
        Effect::new(Trigger::Then, 0.0, EffectKind::Show(cues.then)),
    ]);
}

/// The chain across the steps of a closed slide, with its board.
fn closed() -> (Geometry, Geometry) {
    const FACE: Cut = Cut::new(904.0, 1104.0, 560.0, 300.0);
    let z = STEP_FRONT + 0.05;
    let sag = |x: f32| CHAIN_Y - 0.2 * (1.0 - (x / RAILS).powi(2));
    let mut chain = Parts::new();
    let stops: Vec<Vec3> = (0..=16)
        .map(|k| {
            let x = -RAILS + 2.0 * RAILS * k as f32 / 16.0;
            Vec3::new(x, sag(x), z)
        })
        .collect();
    let link = relic::core::torus_mesh(0.017, 0.0042, 5, 10);
    for (k, pair) in stops.windows(2).enumerate() {
        for half in 0..2 {
            let at = pair[0].lerp(pair[1], 0.25 + 0.5 * half as f32);
            let along = (pair[1] - pair[0]).normalize_or(Vec3::X);
            let face = if (k * 2 + half) % 2 == 0 {
                Vec3::Z
            } else {
                Vec3::Y
            };
            let turn = facing(along, face);
            let stretch = Vec3::new(1.75, 1.0, 1.0);
            chain.add(
                &link,
                Mat4::from_scale_rotation_translation(stretch, turn, at),
            );
        }
    }
    let size = Vec2::new(0.62, 0.332);
    let middle = Vec3::new(0.0, sag(0.0) - 0.05 - size.y * 0.5, z);
    let mut board = Sheets::new();
    let mut plate = Parts::new();
    plate.block(
        Vec3::new(size.x + 0.014, size.y + 0.014, 0.012),
        0.005,
        middle,
        Quat::IDENTITY,
    );
    let mut plate = plate.mesh();
    for v in &mut plate.vertices {
        v.uv = FACE.uv(0.5, 0.012).to_array();
    }
    board
        .mesh(&plate, Mat4::IDENTITY)
        .picture(FACE, middle + Vec3::Z * 0.007, Vec3::Z, size)
        .picture(FACE, middle - Vec3::Z * 0.007, Vec3::NEG_Z, size);
    for s in [-0.24, 0.24] {
        chain.ring(Vec3::new(s, sag(s) - 0.03, z), Vec3::X, 0.02, 0.003);
    }
    (Geometry::custom(chain.mesh()), one(board))
}

/// The red board that shuts the mouth of a closed slide, and the white bar across it.
fn cover() -> (Geometry, Geometry) {
    let mut disc = Parts::new();
    let face = Quat::from_rotation_x(PI / 2.0);
    let at = Vec3::new(0.0, MOUTH_HEIGHT, -7.93);
    disc.turned(
        &[
            (0.0, -0.02),
            (0.93, -0.02),
            (0.955, -0.012),
            (0.955, 0.012),
            (0.93, 0.02),
            (0.0, 0.02),
        ],
        48,
        at,
        face,
    );
    let mut bar = Parts::new();
    bar.block(
        Vec3::new(1.36, 0.3, 0.02),
        0.006,
        at + Vec3::Z * 0.026,
        Quat::IDENTITY,
    );
    (Geometry::custom(disc.mesh()), Geometry::custom(bar.mesh()))
}

/// The attendant's lamp on the step of the open one: its case, and what shines in it.
fn lantern() -> (Geometry, Geometry) {
    let (mut case, mut flame) = (Parts::new(), Parts::new());
    let at = Vec3::new(0.46, STEP_TOP, STEP_FRONT - 0.14);
    case.turned(
        &[
            (0.0, 0.0),
            (0.078, 0.0),
            (0.08, 0.02),
            (0.062, 0.045),
            (0.0, 0.05),
        ],
        20,
        at,
        Quat::IDENTITY,
    )
    .turned(
        &[
            (0.0, 0.2),
            (0.066, 0.2),
            (0.05, 0.235),
            (0.02, 0.255),
            (0.0, 0.256),
        ],
        20,
        at,
        Quat::IDENTITY,
    );
    for k in 0..4 {
        let a = (k as f32 + 0.5) * PI * 0.5;
        let foot = at + Vec3::new(a.cos() * 0.06, 0.04, a.sin() * 0.06);
        case.rod(foot, foot + Vec3::Y * 0.165, 0.0035, 6);
    }
    let hoop: Vec<Vec3> = (0..=8)
        .map(|k| {
            let a = PI * k as f32 / 8.0;
            at + Vec3::new(0.07 * a.cos(), 0.215 + 0.12 * a.sin(), 0.0)
        })
        .collect();
    case.bent(&hoop, 0.003, 6);
    flame.turned(
        &[(0.0, 0.05), (0.047, 0.05), (0.047, 0.2), (0.0, 0.2)],
        20,
        at,
        Quat::IDENTITY,
    );
    (
        Geometry::custom(case.mesh()),
        Geometry::custom(flame.mesh()),
    )
}

/// The shoes of everybody who is waiting for it, pair after pair up to the mat.
fn waiting() -> [Geometry; 2] {
    let mut pairs = [Parts::new(), Parts::new()];
    for k in 0..5 {
        let h = |salt: u32| hash(k, 2, 980 + salt);
        let z = -0.15 + 0.52 * k as f32 + 0.1 * (h(0) - 0.5);
        let x = 0.1 * (h(1) - 0.5) + 0.05 * (k as f32 * 1.3).sin();
        let yaw = PI * 0.5 + 0.3 * (h(2) - 0.5);
        for side in [-1.0, 1.0] {
            let at = Vec3::new(x + side * 0.07, 0.004, z + 0.04 * (h(3) - 0.5) * side);
            flip_flop(&mut pairs[k as usize % 2], at, yaw, side);
        }
    }
    pairs.map(|pair| Geometry::custom(pair.mesh()))
}

/// The third: through the goggles eight slides are boarded up in red and chained off, and one is
/// open, with a lamp on its step and the shoes of those who wait for it before it. Today there is
/// nothing to see.
fn chains(set: &mut Set<'_>, paint: &Paint, stuff: &Stuff) {
    const OPEN: Cut = Cut::new(1468.0, 1104.0, 560.0, 300.0);
    let (chain, board) = closed();
    let red = stuff.plastic(0xd0cabb);
    // The way in to the open one: a blue mat, and the board on its own stand by the rail.
    let mut mat = Parts::new();
    mat.block(
        Vec3::new(1.5, 0.016, 1.7),
        0.006,
        Vec3::new(0.0, 0.009, -1.12),
        Quat::IDENTITY,
    );
    for k in 0..15 {
        let x = -0.7 + k as f32 * 0.1;
        mat.block(
            Vec3::new(0.05, 0.01, 1.62),
            0.004,
            Vec3::new(x, 0.018, -1.12),
            Quat::IDENTITY,
        );
    }
    let mat = Geometry::custom(mat.mesh());
    let size = Vec2::new(0.62, 0.332);
    let mut open = Sheets::new();
    let at = Vec3::new(RAILS, 1.16, STEP_FRONT + 0.06);
    open.picture(OPEN, at, Vec3::Z, size)
        .picture(OPEN, at - Vec3::Z * 0.014, Vec3::NEG_Z, size);
    let open = one(open);
    let mut lens = Parts::new();
    lens.egg(Vec3::new(0.052, 0.052, 0.03), LAMP, Quat::IDENTITY);
    let lens = Geometry::custom(lens.mesh());
    let glow =
        |hex: u32, strength: f32| StandardMaterial::emissive_hex(hex, strength).with_rim(0.0);
    let (cover, bar) = cover();
    let (case, flame) = lantern();
    let [reds, blues] = waiting();
    for index in 0..MOUTHS {
        let at = Vec3::new(mouth(index).x, 0.0, 0.0);
        let wrong = (
            Trigger::Wrong {
                pick: 2,
                mouth: index,
            },
            true,
        );
        let good = (right(2, index), true);
        set.show("closed-chain", (&chain, red), at, wrong);
        set.show("closed-board", (&board, paint.signs), at, wrong);
        set.show("closed-lamp", (&lens, glow(0xff2a1c, 2.2)), at, wrong);
        set.show("open-mat", (&mat, stuff.matt(0x27648f)), at, good);
        set.show("open-board", (&open, paint.signs), at, good);
        set.show("open-lamp", (&lens, glow(0x2bff7e, 4.5)), at, good);
        set.show("closed-cover", (&cover, stuff.paint(0xb8281c)), at, wrong);
        set.show("closed-bar", (&bar, stuff.paint(0xe9e4d6)), at, wrong);
        set.show("open-lantern", (&case, paint.steel), at, good);
        set.show("open-flame", (&flame, glow(0xffc873, 6.0)), at, good);
        set.show("open-queue", (&reds, stuff.plastic(0xc8402e)), at, good);
        set.show("open-queue", (&blues, stuff.plastic(0x2f6fae)), at, good);
    }
}

/// The signal lamp beside each number plate, from the foot of the wall under the mouth.
const LAMP: Vec3 = Vec3::new(0.62, 2.62, BACK + 0.075);

/// The housings of the signal lamps: always there, dead today.
fn lamps(scene: &mut Scene, stuff: &Stuff) {
    let (mut case, mut glass) = (Parts::new(), Parts::new());
    for index in 0..MOUTHS {
        let at = LAMP + Vec3::X * mouth(index).x;
        let turn = Quat::from_rotation_x(PI / 2.0);
        case.turned(
            &[
                (0.074, -0.075),
                (0.074, -0.03),
                (0.07, -0.016),
                (0.062, -0.01),
                (0.054, -0.012),
                (0.0, -0.02),
            ],
            24,
            at,
            turn,
        );
        case.rod(
            at + Vec3::new(0.0, 0.07, -0.06),
            at + Vec3::new(0.0, 0.6, -0.06),
            0.009,
            10,
        );
        glass.egg(Vec3::new(0.05, 0.05, 0.026), at, Quat::IDENTITY);
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    case.spawn(scene, stuff.paint(0x7f8884), "lamp-cases", still);
    glass.spawn(scene, stuff.plastic(0x57534a), "lamp-glass", still);
}

/// The last: the board on the near wall names a number, and only the goggles show which slide
/// carries it. At every other time the plates hang in order, one of them by its last screw today.
fn numbers(set: &mut Set<'_>, paint: &Paint) {
    let still = Vec3::ZERO;
    for (name, old, time) in [
        ("plates-in-order", true, Trigger::Now),
        ("plates-then", false, Trigger::Then),
    ] {
        let plates = Geometry::custom(fixings::plates(|index| index + 1, old));
        let plates = Mesh::new(plates, paint.signs).with_name(name);
        let node = set.scene.add(plates);
        // For the last choice they are gone, at whatever time.
        let away = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::NEG_Y * 60.0,
        };
        set.effects.extend([
            Effect::new(time, 0.0, EffectKind::Show(node)),
            Effect::new(Trigger::Pick(3), 0.0, away),
        ]);
    }
    let jumbled = Geometry::custom(fixings::plates(|index| JUMBLE[index], false));
    set.show(
        "plates-jumbled",
        (&jumbled, paint.signs),
        still,
        (Trigger::Pick(3), true),
    );
    let slot = BOARD + Vec3::new(-(0.822 - 0.5) * BOARD_SIZE.x, 0.0, -0.016);
    for (index, number) in JUMBLE.into_iter().enumerate() {
        let k = number - 1;
        let cut = Cut::new(k as f32 * 224.0, 800.0, 220.0, 300.0);
        let mut card = Sheets::new();
        let size = Vec2::new(0.44, 0.6);
        card.picture(cut, slot, Vec3::NEG_Z, size);
        // Its thickness, in the card's own yellow.
        let mut edge = Parts::new();
        edge.cuboid(
            Vec3::new(size.x, size.y, 0.006),
            slot + Vec3::Z * 0.004,
            Quat::IDENTITY,
        );
        let mut edge = edge.mesh();
        for v in &mut edge.vertices {
            v.uv = cut.uv(0.5, 0.97).to_array();
        }
        card.mesh(&edge, Mat4::IDENTITY);
        set.show(
            "board-number",
            (&one(card), paint.signs),
            still,
            (right(3, index), false),
        );
    }
}

/// Chalk strokes by the board: somebody has been counting the slides they got right.
fn tally(set: &mut Set<'_>, paint: &Paint) {
    for pick in 0..4 {
        let mut chalk = Sheets::new();
        let (x, y) = ((pick % 2) as f32 * 256.0, (pick / 2) as f32 * 256.0);
        let cut = Cut::new(1536.0 + x, 1024.0 + y, 256.0, 256.0);
        let at = BOARD + Vec3::new(1.2, 0.02, 0.022);
        chalk.picture(cut, at, Vec3::NEG_Z, Vec2::splat(0.3));
        let trigger = (Trigger::Pick(pick), false);
        set.show("tally", (&one(chalk), paint.decals), Vec3::ZERO, trigger);
    }
}

/// The queue: a pair of shoes for every right slide found so far. Gone in 1988.
fn queue(set: &mut Set<'_>, stuff: &Stuff) {
    for found in 1..4 {
        for node in shoes::stand(set.scene, stuff, found) {
            let show = Effect::new(Trigger::Pick(found), 0.0, EffectKind::Show(node));
            set.effects.push(show.and(Trigger::Now));
        }
    }
}

/// What the clue builder needs from the rest of the hall.
pub(super) struct Kit {
    pub paint: Paint,
    pub fresh: Fresh,
    pub stuff: Stuff,
    pub cues: Cues,
    pub tenth: super::tenth::Tenth,
    /// Where the loose things are left for the animation.
    pub moorings: super::afloat::Moorings,
}

/// Builds everything interactive, once the light is baked.
pub(super) fn build(scene: &mut Scene, kit: &Kit) -> crate::interact::Gameplay {
    let mut gameplay = crate::interact::Gameplay {
        display_name: "Landing hall",
        exit_name: "slide",
        // Whoever slides in finds it as they first did.
        tidies: true,
        // There is nothing to mend here, only to find out.
        puzzle: crate::puzzle::PuzzleDef {
            solved_objective: "Nine slides. One of them is open today.",
            ..Default::default()
        },
        ..Default::default()
    };
    bars::lay(scene, &kit.paint, &kit.fresh);
    lamps(scene, &kit.stuff);
    fittings::glows(scene, kit.paint.steel);
    for node in keep::build(scene, &kit.paint, &kit.stuff) {
        let show = EffectKind::Show(node);
        gameplay.effects.push(Effect::new(Trigger::Now, 0.0, show));
    }
    let mut set = Set {
        scene,
        effects: &mut gameplay.effects,
    };
    water(&mut set);
    flood(&mut set);
    drips(&mut set);
    rings(&mut set, &kit.cues);
    chains(&mut set, &kit.paint, &kit.stuff);
    numbers(&mut set, &kit.paint);
    tally(&mut set, &kit.paint);
    queue(&mut set, &kit.stuff);
    sunday::august(
        set.scene,
        set.effects,
        (&kit.paint, &kit.fresh, &kit.stuff),
        kit.tenth.swing,
    );
    play::add(scene, kit, &mut gameplay);
    // Last, so that 1988's surfaces and the mats are there to be found.
    thrift::unmirrored(scene);
    shade::draw(scene, kit.tenth.swing);
    gameplay
}
