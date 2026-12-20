//! August 1988: the sky where the sky should be, clean tiles, and the things of four hundred
//! bathers who are all just out of the picture.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::Frame;
use super::marks::card;
use super::play::{sandals, towel};
use super::pools::LONG;
use super::puzzle::OPENED;
use super::whirl::{EMPTY_Y, SECONDS};
use super::{HALL_X, HALL_Z, Mats, WATER_Y, signs, sun_dir};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::{self, Stuff};

const SKY_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
fn clouds(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var size = 0.5;
    var q = p;
    for (var i = 0; i < 6; i++) {
        sum += size * noise(q);
        q = vec2<f32>(q.x * 1.6 - q.y * 1.2, q.x * 1.2 + q.y * 1.6) + 7.3;
        size *= 0.5;
    }
    return sum;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_pos - scene.camera_pos.xyz);
    let up = max(ray.y, 0.08);
    let p = ray.xz / up * 1.5 + vec2<f32>(scene.time.x * 0.006, 2.0);
    let sun = normalize(model.custom[0].xyz);
    let near = max(dot(ray, sun), 0.0);
    var sky = mix(vec3<f32>(0.42, 0.62, 0.80), vec3<f32>(0.13, 0.34, 0.66), smoothstep(0.1, 0.9, up));
    sky += vec3<f32>(1.0, 0.92, 0.74) * (0.55 * pow(near, 24.0) + 5.0 * smoothstep(0.9985, 0.9993, near));
    let heap = clouds(p);
    let thick = smoothstep(0.52, 0.74, heap);
    let shade = smoothstep(0.50, 0.85, clouds(p + sun.xz * 0.16));
    let cloud = mix(vec3<f32>(1.12, 1.10, 1.04), vec3<f32>(0.62, 0.68, 0.76), shade * 0.75);
    return vec4<f32>(mix(sky, cloud, thick * 0.92), 1.0);
}
"#;

/// The summer sky of 1988, for the panes of the roof.
pub(super) fn sky() -> ShaderMaterial {
    let sun = sun_dir();
    ShaderMaterial::from_fragment(SKY_WGSL).with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
}

/// Everything the goggles change but the marks, and the rings on the pool in the wall.
pub(super) fn build(scene: &mut Scene, mats: &Mats, stuff: &Stuff) -> (Vec<Effect>, NodeId) {
    let turn = (Trigger::Now, Trigger::Then);
    let mut effects = Vec::new();
    for (name, clean) in [("walls", mats.wall_clean), ("deck", mats.deck_clean)] {
        effects.extend(kit::swap(scene, name, turn, |m| m.with_albedo_map(clean)));
    }
    effects.extend(kit::only(scene, "sea", Trigger::Now));
    effects.extend(kit::only(scene, "silt", Trigger::Now));
    effects.extend(kit::only(scene, "sky", Trigger::Then));
    effects.extend(kit::only(scene, "leak", Trigger::Now));
    effects.extend(kit::only(scene, "weeps", Trigger::Now));
    effects.extend(kit::only(scene, "stains", Trigger::Now));

    let mut then = Vec::new();
    // Across the hall, and along it; those of a colour are drawn as one.
    let across = [(3.6_f32, 0.7_f32), (-1.6, -0.7), (-6.9, 0.7)].map(|(z, skew)| {
        (
            Vec3::new(-3.98, 4.36, z + skew),
            Vec3::new(3.98, 4.36, z - skew),
            0.42,
        )
    });
    let strings: Vec<_> = across.into_iter().chain(super::august::flags()).collect();
    then.extend(things::buntings(scene, stuff, &strings));
    then.extend(belongings(scene, stuff));
    then.extend(bills(scene, mats));
    let shoes = stuff.matt(0x2f6f9a);
    let (prints, rings) = super::prints::build(scene, shoes, mats.pool.albedo_map);
    then.extend(prints);
    effects.extend(
        then.into_iter()
            .map(|node| Effect::new(Trigger::Then, 0.0, EffectKind::Show(node))),
    );
    // The lane ropes lie on the water, and go down with it.
    for node in ropes(scene, stuff) {
        effects.push(Effect::new(Trigger::Then, 0.0, EffectKind::Show(node)));
        effects.push(Effect::new(
            Trigger::Step(OPENED),
            SECONDS,
            EffectKind::Move {
                node,
                from: Vec3::ZERO,
                to: Vec3::Y * (EMPTY_Y - WATER_Y),
            },
        ));
    }
    (effects, rings)
}

const STILL: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);

/// Two ropes of floats down the pool, red at the ends and white and blue between.
fn ropes(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let mut floats = [Parts::new(), Parts::new(), Parts::new()];
    let mut cord = Parts::new();
    let (z0, z1) = (LONG.z.0 + 0.1, LONG.z.1 - 0.1);
    for x in [-1.5_f32, 1.5] {
        let x = x * 1.32;
        cord.rod(
            Vec3::new(x, WATER_Y, z0),
            Vec3::new(x, WATER_Y, z1),
            0.004,
            8,
        );
        let count = ((z1 - z0) / 0.115) as i32;
        for k in 0..count {
            let z = z0 + 0.06 + 0.115 * k as f32;
            let end = k < 12 || k > count - 12;
            let which = if end { 0 } else { 1 + (k / 8 % 2) as usize };
            floats[which].turned(
                &[
                    (0.012, -0.045),
                    (0.034, -0.043),
                    (0.045, -0.034),
                    (0.047, 0.0),
                    (0.045, 0.034),
                    (0.034, 0.043),
                    (0.012, 0.045),
                ],
                8,
                Vec3::new(x, WATER_Y, z),
                Quat::from_rotation_x(FRAC_PI_2),
            );
        }
    }
    let [red, white, blue] = floats;
    vec![
        cord.spawn(scene, stuff.matt(0x9c9484), "lane-rope", STILL),
        red.spawn(scene, stuff.plastic(0xc24432), "lane-rope", STILL),
        white.spawn(scene, stuff.plastic(0xece6d6), "lane-rope", STILL),
        blue.spawn(scene, stuff.plastic(0x2c6da0), "lane-rope", STILL),
    ]
}

/// Towels, bags, sandals, a radio and cold drinks.
fn belongings(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let mut nodes = Vec::new();
    // Towels spread on the deck, striped across. Those of a colour are drawn as one.
    let mut colours: Vec<(u32, Parts)> = Vec::new();
    for (k, (x, z, yaw, one, two)) in [
        (-4.75_f32, 0.2_f32, 0.12_f32, 0xc8503a_u32, 0xe9dfc4_u32),
        (-4.55, -4.2, -0.12, 0x2f7698, 0xe9dfc4),
        (4.6, -0.75, 0.3, 0xd9a336, 0x9a3c4e),
        (4.5, 2.35, 0.1, 0x3d8f7c, 0xe9dfc4),
        (4.35, -5.2, -0.3, 0xe9dfc4, 0xc8503a),
    ]
    .into_iter()
    .enumerate()
    {
        let cloth = [one, two].map(|colour| {
            let known = colours.iter().position(|(other, _)| *other == colour);
            known.unwrap_or_else(|| {
                colours.push((colour, Parts::new()));
                colours.len() - 1
            })
        });
        let turn = Quat::from_rotation_y(yaw);
        for j in 0..11 {
            let at = Vec3::new(x, 0.006, z) + turn * Vec3::new(0.0, 0.0, (j as f32 - 5.0) * 0.14);
            colours[cloth[j % 2]]
                .1
                .cuboid(Vec3::new(0.78, 0.011, 0.14), at, turn);
        }
        // Rolled up at one end for a pillow.
        let pillow = Vec3::new(x, 0.062, z) + turn * Vec3::new(0.0, 0.0, -0.74);
        let side = turn * Vec3::X;
        colours[cloth[k % 2]].1.bent(
            &[
                pillow - side * 0.33,
                pillow + Vec3::Y * 0.006,
                pillow + side * 0.33,
            ],
            0.06,
            16,
        );
    }
    for (colour, parts) in colours {
        nodes.push(parts.spawn(scene, stuff.matt(colour), "towel-then", STILL));
    }
    // One over the back of the bench, one on the attendant's chair.
    let wall = Frame::wall_x(HALL_X, -1.0);
    let hung = towel(
        super::fittings::CHAIR + Vec3::new(0.0, 1.92, -0.29),
        Vec3::X,
        Vec3::NEG_Z,
        0.34,
        0.7,
    );
    nodes.push(hung.spawn(
        scene,
        stuff.matt(0xc8503a).with_double_sided(true),
        "towel-then",
        STILL,
    ));

    // A bag on each bench, and a radio beside one of them.
    nodes.extend(bag(
        scene,
        stuff,
        wall.at(3.35, 0.60, 0.27),
        [0x2d5f86, 0xd9a336],
    ));
    nodes.extend(pegs(scene, stuff));
    let at = wall.at(4.2, 0.565, 0.25);
    let (mut case, mut metal) = (Parts::new(), Parts::new());
    case.block(Vec3::new(0.085, 0.19, 0.34), 0.016, at, Quat::IDENTITY);
    for z in [-0.095_f32, 0.095] {
        let front = at + Vec3::new(-0.043, -0.02, z);
        let out = Quat::from_rotation_z(FRAC_PI_2);
        metal.turned(
            &[
                (0.062, 0.0),
                (0.06, 0.006),
                (0.05, 0.005),
                (0.02, 0.002),
                (0.0, 0.006),
            ],
            28,
            front,
            out,
        );
    }
    metal.block(
        Vec3::new(0.004, 0.03, 0.26),
        0.0015,
        at + Vec3::new(-0.043, 0.065, 0.0),
        Quat::IDENTITY,
    );
    metal.rod(
        at + Vec3::new(0.03, 0.09, 0.15),
        at + Vec3::new(0.08, 0.46, 0.08),
        0.0025,
        8,
    );
    metal.bent(
        &[
            at + Vec3::new(0.0, 0.08, -0.15),
            at + Vec3::new(0.0, 0.14, -0.145),
            at + Vec3::new(0.0, 0.15, 0.0),
            at + Vec3::new(0.0, 0.14, 0.145),
            at + Vec3::new(0.0, 0.08, 0.15),
        ],
        0.007,
        10,
    );
    nodes.push(case.spawn(scene, stuff.plastic(0x2b2c2e), "radio", STILL));
    nodes.push(metal.spawn(scene, stuff.metal(0xb9bcb8, 0.3), "radio", STILL));

    // Sandals in a row by the steps and along the wall of the changing room.
    let mut shoes = [Parts::new(), Parts::new(), Parts::new()];
    for (k, (x, z, yaw)) in [
        (-1.75_f32, 3.05_f32, 3.0_f32),
        (-2.1, 3.1, 3.4),
        (1.8, 3.1, 2.9),
        (2.2, 3.0, 3.3),
        (2.65, 3.15, 3.1),
        (-4.2, 6.35, 1.5),
        (-4.2, 6.75, 1.75),
        (3.7, 7.6, -1.5),
        (3.7, 8.6, -1.7),
        (3.72, 9.6, -1.45),
        (-3.78, 11.75, 1.45),
        (-3.72, 12.5, 1.7),
    ]
    .into_iter()
    .enumerate()
    {
        sandals(
            &mut shoes[k % 3],
            Vec3::new(x, 0.001, z),
            Quat::from_rotation_y(yaw),
            0.06,
        );
    }
    for (parts, colour) in shoes.into_iter().zip([0xc8503a_u32, 0x2f6f9a, 0xe6d9b4]) {
        nodes.push(parts.spawn(scene, stuff.matt(colour), "sandals-then", STILL));
    }
    nodes
}

/// A canvas bag with two handles and a rolled towel out of the top, in two `colours`.
fn bag(scene: &mut Scene, stuff: &Stuff, at: Vec3, colours: [u32; 2]) -> [NodeId; 3] {
    let mut bag = Parts::new();
    bag.block(Vec3::new(0.22, 0.26, 0.42), 0.07, at, Quat::IDENTITY);
    let mut straps = Parts::new();
    for x in [-0.075_f32, 0.075] {
        straps.bent(
            &[
                at + Vec3::new(x, 0.08, -0.11),
                at + Vec3::new(x * 0.9, 0.2, -0.09),
                at + Vec3::new(x * 0.6, 0.27, 0.0),
                at + Vec3::new(x * 0.9, 0.2, 0.09),
                at + Vec3::new(x, 0.08, 0.11),
            ],
            0.009,
            10,
        );
    }
    let mut roll = Parts::new();
    roll.bent(
        &[
            at + Vec3::new(0.0, 0.135, -0.15),
            at + Vec3::new(0.01, 0.16, 0.0),
            at + Vec3::new(0.0, 0.14, 0.15),
        ],
        0.055,
        16,
    );
    [
        bag.spawn(scene, stuff.matt(colours[0]), "bag", STILL),
        straps.spawn(scene, stuff.matt(0xe9dfc4), "bag", STILL),
        roll.spawn(scene, stuff.matt(colours[1]), "bag", STILL),
    ]
}

/// The changing room's bench in use: a rail of pegs over it with towels on it, and a bag and
/// folded towels on the slats.
fn pegs(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let wall = Frame::wall_x(-super::ROOM_A.0, 1.0);
    let middle = -12.2_f32;
    let mut nodes = Vec::new();
    nodes.extend(bag(
        scene,
        stuff,
        wall.at(middle - 0.62, 0.60, 0.27),
        [0xb4472f, 0xe9dfc4],
    ));
    let mut rail = Parts::new();
    rail.block(
        Vec3::new(1.7, 0.09, 0.022),
        0.005,
        wall.at(middle, 1.76, 0.011),
        wall.rotation(),
    );
    for k in 0..6 {
        let u = middle - 0.7 + 0.28 * k as f32;
        rail.rod(wall.at(u, 1.75, 0.015), wall.at(u, 1.775, 0.095), 0.009, 10);
    }
    nodes.push(rail.spawn(scene, stuff.timber(0x8a6238), "pegs", STILL));
    let mut cloth = [Parts::new(), Parts::new(), Parts::new()];
    for (k, (peg, wide, long)) in [(0.0_f32, 0.46, 0.86), (2.0, 0.4, 0.7), (5.0, 0.48, 0.92)]
        .into_iter()
        .enumerate()
    {
        let at = wall.at(middle - 0.7 + 0.28 * peg, 1.768, 0.055);
        cloth[k] = towel(at, wall.u, wall.n, wide, long);
    }
    // Folded on the slats, each a little askew on the one below.
    for k in 0..5_usize {
        let turn = wall.rotation() * Quat::from_rotation_y(0.07 * (k as f32 * 2.3).sin());
        let at = wall.at(middle + 0.45, 0.4655 + 0.021 + 0.042 * k as f32, 0.27);
        cloth[k % 3].block(Vec3::new(0.36, 0.04, 0.27), 0.017, at, turn);
    }
    for (parts, colour) in cloth.into_iter().zip([0x2f7698_u32, 0xd9a336, 0xe9dfc4]) {
        nodes.push(parts.spawn(
            scene,
            stuff.matt(colour).with_double_sided(true),
            "towel-then",
            STILL,
        ));
    }
    nodes
}

/// The bill of the gala and the day's board, on the near wall of the hall and by the lockers.
fn bills(scene: &mut Scene, mats: &Mats) -> Vec<NodeId> {
    let near = Frame::wall_z(HALL_Z.1, -1.0);
    let changing = Frame::wall_x(-super::ROOM_A.0, 1.0);
    let mut paper = Parts::new();
    let bill = (2.0, 2.0, 632.0, 1020.0);
    let board = (664.0, 2.0, 358.0, 1020.0);
    paper.add(
        &card(Vec2::new(0.56, 0.9), bill, 1024.0),
        signs::on(&near, 2.9, 1.75, 0.004),
    );
    paper.add(
        &card(Vec2::new(0.56, 0.9), bill, 1024.0),
        signs::on(&changing, -7.2, 1.85, 0.004),
    );
    let mut day = Parts::new();
    day.add(
        &card(Vec2::new(0.42, 1.18), board, 1024.0),
        signs::on(&near, 3.75, 1.75, 0.019),
    );
    let mut frame = Parts::new();
    frame.block(
        Vec3::new(0.47, 1.23, 0.03),
        0.006,
        near.at(3.75, 1.75, 0.002),
        near.rotation(),
    );
    vec![
        paper.spawn(scene, mats.bill, "bill", STILL),
        day.spawn(scene, mats.bill, "bill", STILL),
        frame.spawn(scene, mats.steel, "bill", STILL),
    ]
}
