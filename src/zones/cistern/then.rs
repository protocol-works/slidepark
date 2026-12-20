//! August 1988, when the reservoir was the boating grotto: whitewash, flags, towels on the
//! railings, lights on the water. All of it hidden until the goggles are on.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::{EAST, HIGH, Mats, NORTH, PIER, PITCH, SOUTH, Set, WEST, geo, rust};
use crate::interact::kit::{self, Parts};
use crate::interact::spec::{Effect, EffectKind, Trigger};
use crate::interact::things::{self, Stuff};
use crate::zone::BuildResult;

/// Colours of the paper lights and of the festoon's bulbs.
const LIGHTS: [u32; 4] = [0xff8a5a, 0xffd27a, 0x7fd6ff, 0xff9fb8];

/// Adds what was there then. Returns what floats.
pub(super) fn build(set: &mut Set<'_, '_>, stuff: &Stuff) -> BuildResult<Vec<NodeId>> {
    whitewash(set)?;
    festoon(set, stuff);
    towels(set, stuff);
    flags(set, stuff);
    Ok(paper_lights(set))
}

/// Adds a hidden mesh.
fn hidden(set: &mut Set<'_, '_>, mesh: MeshData, material: StandardMaterial, name: &str) -> NodeId {
    let node = set.detail(mesh, material, name);
    if let Some(mesh) = set.scene.mesh_mut(node) {
        mesh.cast_shadow = false;
    }
    set.scene.set_visible(node, false);
    node
}

/// The piers limewashed to shoulder height, with a blue line along the top.
fn whitewash(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let white = set
        .ctx
        .material(&mut set.scene, "white", 1.35)?
        .with_color_hex(0xd9dcd6);
    let blue = set
        .ctx
        .material(&mut set.scene, "white", 1.35)?
        .with_color_hex(0x2f6ea0);
    let (mut wash, mut line) = (geo::empty(), geo::empty());
    for i in 0..=3 {
        for j in 0..=5 {
            let base = Vec3::new(WEST + PITCH * i as f32, 0.0, SOUTH - PITCH * j as f32);
            let half = PIER * 0.5 + 0.007;
            geo::column(&mut wash, base, &[(half, 0.4), (half, 1.52)], 0.016);
            geo::column(&mut line, base, &[(half, 1.52), (half, 1.6)], 0.016);
        }
    }
    hidden(set, wash, white, "then-whitewash");
    hidden(set, line, blue, "then-line");
    Ok(())
}

/// Strings of coloured bulbs down both sides of the nave, hanging upwards.
fn festoon(set: &mut Set<'_, '_>, stuff: &Stuff) {
    let mut cord = Parts::new();
    let mut bulbs = LIGHTS.map(|_| Parts::new());
    let mut count = 0_usize;
    for x in [-1.72_f32, 1.72] {
        for j in 0..5 {
            let (a, b) = (
                SOUTH - PITCH * j as f32 - 0.2,
                SOUTH - PITCH * (j + 1) as f32 + 0.2,
            );
            let at = |t: f32| Vec3::new(x, 3.28 + 1.4 * t * (1.0 - t), a + (b - a) * t);
            let line: Vec<Vec3> = (0..=8).map(|k| at(k as f32 / 8.0)).collect();
            cord.bent(&line, 0.005, 5);
            for k in 0..8 {
                let p = at((k as f32 + 0.5) / 8.0);
                cord.rod(p, p + Vec3::Y * 0.035, 0.012, 8);
                bulbs[count % LIGHTS.len()].turned(
                    &[
                        (0.011, 0.0),
                        (0.022, 0.014),
                        (0.026, 0.032),
                        (0.021, 0.052),
                        (0.01, 0.064),
                        (0.0, 0.067),
                    ],
                    10,
                    p + Vec3::Y * 0.03,
                    Quat::IDENTITY,
                );
                count += 1;
            }
        }
    }
    hidden(set, cord.mesh(), stuff.matt(0x22261f), "then-festoon");
    for (bulb, colour) in bulbs.into_iter().zip(LIGHTS) {
        let glass = StandardMaterial::from_hex(colour)
            .with_rim(0.0)
            .with_emissive(3.2);
        hidden(set, bulb.mesh(), glass, "then-bulbs");
    }
}

/// Paper lights on the water, set adrift for the evening.
fn paper_lights(set: &mut Set<'_, '_>) -> Vec<NodeId> {
    let mut paper = [Parts::new(), Parts::new()];
    for k in 0..34_u32 {
        let x = geo::between(k * 3 + 500, WEST + 0.8, EAST + 5.0);
        let z = geo::between(k * 3 + 501, NORTH - 5.0, SOUTH - 0.8);
        let near = |v: f32| ((v / PITCH).fract().abs() - 0.5).abs() * PITCH;
        if near(x) < 0.65 && near(z) < 0.65 {
            continue;
        }
        let turn = Quat::from_rotation_y(geo::hash(k * 3 + 502) * TAU) * Quat::from_rotation_x(PI);
        paper[k as usize % 2].turned(
            &[
                (0.0, 0.004),
                (0.085, 0.004),
                (0.095, 0.02),
                (0.088, 0.1),
                (0.074, 0.13),
                (0.07, 0.13),
                (0.084, 0.1),
                (0.09, 0.02),
                (0.0, 0.01),
            ],
            8,
            Vec3::new(x, 0.0, z),
            turn,
        );
    }
    paper
        .into_iter()
        .zip([LIGHTS[0], LIGHTS[1]])
        .map(|(paper, colour)| {
            let lit = StandardMaterial::from_hex(colour)
                .with_rim(0.0)
                .with_roughness(0.9)
                .with_emissive(1.5);
            let node = hidden(set, paper.mesh(), lit, "then-paper");
            if let Some(t) = set.scene.transform_mut(node) {
                t.position.y = HIGH;
            }
            node
        })
        .collect()
}

/// Towels hung over the top rail to dry. They hang up.
fn towels(set: &mut Set<'_, '_>, stuff: &Stuff) {
    let rail = 1.1;
    let colours = [0xe6e0d0, 0xb8453a, 0x2f7f93];
    let mut cloth = colours.map(|_| Parts::new());
    for (n, (z, main)) in [
        (8.4_f32, 1),
        (7.4, 2),
        (3.9, 1),
        (-0.7, 2),
        (-1.7, 1),
        (-6.2, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let wide = 0.62 + 0.1 * geo::hash(n as u32 + 31);
        let long = [0.62, 0.5 + 0.2 * geo::hash(n as u32 + 41)];
        const STRIPES: u16 = 7;
        for s in 0..STRIPES {
            let (a0, a1) = (
                f32::from(s) / f32::from(STRIPES),
                f32::from(s + 1) / f32::from(STRIPES),
            );
            let mut strip = geo::empty();
            geo::patch(&mut strip, (3, 36), |a, b| {
                let a = a0 + (a1 - a0) * a;
                let reach = b * (long[0] + long[1]) - long[0];
                let side = reach.signum();
                let up = reach.abs();
                let fold = 0.028 * (a * 13.0 + n as f32 * 1.7).sin() * (up * 2.2).min(1.0)
                    + 0.012 * (a * 29.0 + up * 4.0).sin() * (up * 2.0).min(1.0);
                let over = (up / 0.045).min(1.0);
                // The free end flops over.
                let flop = (up - 0.34).max(0.0);
                let p = Vec3::new(
                    EAST + 0.12
                        + side
                            * (0.03 * (over * PI * 0.5).sin()
                                + 0.02 * up
                                + 0.9 * flop * flop
                                + 0.3 * flop)
                        + fold,
                    rail + 0.15 - 0.03 * (over * PI * 0.5).cos() + up - 0.17 - 0.8 * flop * flop,
                    z + (a - 0.5) * wide,
                );
                (p, Vec3::X * if side < 0.0 { -1.0 } else { 1.0 }, [p.z, up])
            });
            let colour = if s % 2 == 0 { main } else { 0 };
            cloth[colour].add(&strip, Mat4::IDENTITY);
        }
    }
    for (cloth, colour) in cloth.into_iter().zip(colours) {
        hidden(
            set,
            cloth.mesh(),
            stuff.matt(colour).with_double_sided(true),
            "then-towels",
        );
    }
}

/// Paper flags across the nave, their points to the ceiling.
fn flags(set: &mut Set<'_, '_>, stuff: &Stuff) {
    // They are strung in a room the other way up, which is then turned over with them.
    let over = Quat::from_rotation_x(PI);
    let strings = [(7.6_f32, 3.35_f32), (2.6, 3.5)].map(|(z, y)| {
        let (a, b) = (Vec3::new(-1.78, y, z), Vec3::new(1.78, y, z + 0.1));
        (over * a, over * b, 0.32)
    });
    for node in things::buntings(&mut set.scene, stuff, &strings) {
        if let Some(t) = set.scene.transform_mut(node) {
            t.rotation = over;
        }
        if let Some(mesh) = set.scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
        set.scene.set_visible(node, false);
        set.probe_lit.push(node);
    }
}

/// The effects that change today for then: what is named for either, the brick and the floor
/// cleaned.
pub(super) fn effects(scene: &mut Scene, mats: &Mats) -> Vec<Effect> {
    let brick = rust::weathered(scene);
    let mut effects = Vec::new();
    for (id, node) in scene.graph().iter() {
        let when = if node.name.starts_with("then-") || node.name.starts_with("bunting") {
            Trigger::Then
        } else if node.name.starts_with("now-") {
            Trigger::Now
        } else {
            continue;
        };
        effects.push(Effect::new(when, 0.0, EffectKind::Show(id)));
    }
    for (name, light) in [
        ("floor", 1.45_f32),
        ("brick", 1.3),
        ("stone", 1.25),
        ("kerb", 1.25),
    ] {
        effects.extend(kit::swap(
            scene,
            name,
            (Trigger::Now, Trigger::Then),
            |own| {
                let mut clean = own.with_wetness(0.1);
                clean.color = own.color.map(|c| c * light);
                clean
            },
        ));
    }
    effects.extend(rust::age(scene, &mats.skins, &brick));
    effects
}
