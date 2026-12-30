//! The house of the lamp behind the gate, that one rides through: on the left an arc between two carbons
//! before a mirror, whose light a condenser as high as a man gathers into the lens; on the right the shutter, which
//! turns beside the way and never across it; and over the film the claw that draws it down, picture by picture.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_batch};
use super::super::film::{Film, PLACED_WGSL};
use super::super::kit::Metals;
use super::machine::{DEEP, HIGH, HOUSE, LENS, LOW, OVER, WIDE, plated};
use super::strips::{PITCH, UNDER, WIDE as FILM};
use crate::interact::kit::Parts;
use crate::zones::deep_sky::looks::unseen;

/// Where the light burns, where it is gathered, and where it goes to: in the machine's coordinates.
pub const ARC: Vec3 = Vec3::new(5.0, 0.9, 7.2);
const INTO: Vec3 = Vec3::new(0.0, 0.0, HOUSE + 1.4);
const CONDENSER: (f32, f32) = (2.5, 1.55);
/// The middle of the shutter, and how large it is.
const SHUTTER: (Vec3, f32) = (Vec3::new(-5.0, 0.5, 11.6), 2.75);
pub const CLAW: f32 = 15.4;

/// What burns: the arc, and the ends of the carbons. `uv.x` = how white it is.
const ARC_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    return vec4<f32>(mix(vec3<f32>(1.5, 0.42, 0.10), vec3<f32>(6.0, 5.4, 4.8), in.uv.x), 1.0);
}
"#;

/// Light in the dust: `uv` = (round it or across it, from where it begins to where it ends), and in the normal's
/// place nothing. Uniform 0 = (seconds, how much).
const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let facing = abs(dot(normalize(in.world_normal), away / max(far, 0.01)));
    let n = noise2(vec2<f32>(in.uv.x * 9.0, in.uv.y * 0.6 - how.x * 0.10));
    let c = vec3<f32>(1.0, 0.86, 0.66) * (0.55 + 0.7 * n) * pow(facing, 1.3);
    return vec4<f32>(c * how.y * 0.20 * smoothstep(0.0, 0.05, in.uv.y) * (1.0 - 0.6 * in.uv.y) * smoothstep(0.3, 2.0, far), 1.0);
}
"#;

/// The condenser and the mirror behind the arc. `uv` = from its middle, from -1 to 1.
const LIT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let rings = 0.95 + 0.05 * cos(r * 34.0);
    let c = vec3<f32>(1.0, 0.84, 0.60) * (0.45 * rings + 2.6 * exp(-r * r * 9.0)) + vec3<f32>(0.30, 0.55, 1.0) * smoothstep(0.86, 1.0, r) * 0.5;
    return vec4<f32>(c * model.custom[0].y, 1.0);
}
"#;

/// What of it moves.
pub struct House {
    shutter: Vec<NodeId>,
    claw: Vec<NodeId>,
    light: Vec<NodeId>,
    origin: Vec3,
    turn: Quat,
}

impl House {
    /// Builds it round the way with the machine's front at `origin`, turned by `turn`.
    pub fn new(
        scene: &mut Scene,
        film: &Film,
        metals: &Metals,
        (origin, turn): (Vec3, Quat),
    ) -> Self {
        let place = Mat4::from_rotation_translation(turn, origin);
        let iron = metals.iron.with_color_hex(0x4c545c).with_metallic(0.35);
        let brass = metals.gilt.with_roughness(0.30);
        let slab = |batch: &mut Batch, from: Vec3, to: Vec3| {
            batch.cuboid((from + to) * 0.5, (to - from).abs() * 0.5, Quat::IDENTITY);
        };
        let (mut body, mut gilt) = (Batch::new(), Batch::new());
        // Its walls, its floor and its roof, with ribs in and out.
        for side in [-1.0_f32, 1.0] {
            slab(
                &mut body,
                Vec3::new(side * (WIDE - 0.25), LOW, DEEP),
                Vec3::new(side * WIDE, HIGH, HOUSE),
            );
            for k in 0..=5 {
                let z = DEEP + (HOUSE - DEEP) * k as f32 / 5.0;
                slab(
                    &mut body,
                    Vec3::new(side * (WIDE - 0.55), LOW, z - 0.16),
                    Vec3::new(side * (WIDE + 0.22), HIGH, z + 0.16),
                );
                for y in [-3.6, -1.2, 1.2, 3.6] {
                    let at = Vec3::new(side * (WIDE + 0.20), y, z);
                    gilt.rod(at, at + Vec3::X * side * 0.09, 0.09, 12);
                }
            }
            // Its plates, outside and in.
            let (up, on) = (Vec3::Y * (HIGH - LOW), Vec3::Z * (HOUSE - DEEP));
            for (x, out) in [(WIDE + 0.012, side), (WIDE - 0.262, -side)] {
                let from = Vec3::new(side * x, LOW, DEEP);
                let (long, wide) = if out > 0.0 { (up, on) } else { (on, up) };
                plated(&mut body, from, long, wide, 81 + (x * 40.0) as u32 % 11);
            }
            let floor = Vec3::new((side * 2.5).min(side * (WIDE - 0.25)), -2.338, DEEP);
            plated(&mut body, floor, on, Vec3::X * (WIDE - 2.75), 97);
            // A walkway of gratings for whoever trims the arc.
            slab(
                &mut body,
                Vec3::new(side * 2.5, -2.45, DEEP),
                Vec3::new(side * (WIDE - 0.25), -2.35, HOUSE),
            );
            for y in [-1.45, -1.95] {
                gilt.rod(
                    Vec3::new(side * 2.55, y, DEEP + 0.2),
                    Vec3::new(side * 2.55, y, HOUSE - 0.2),
                    0.025,
                    10,
                );
            }
        }
        for (low, high) in [(LOW, LOW + 0.3), (HIGH - 0.25, HIGH)] {
            slab(
                &mut body,
                Vec3::new(-WIDE, low, DEEP),
                Vec3::new(WIDE, high, HOUSE),
            );
        }
        // The wall that the lens is in, round its hole.
        let mut wall = Parts::new();
        for z in [HOUSE - 0.2, HOUSE + 0.2] {
            wall.sheet(72, 1, |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let square = Vec2::new(c, s) / c.abs().max(s.abs());
                let edge = Vec2::new(
                    square.x * WIDE,
                    0.5 * (HIGH + LOW) + square.y * 0.5 * (HIGH - LOW),
                );
                let at = (Vec2::new(c, s) * (LENS + 0.1)).lerp(edge, v);
                (at.extend(z), [at.x * 0.7, at.y * 0.7])
            });
        }
        body.append(&wall.mesh(), Mat4::IDENTITY);
        // The lamp: two carbons in their holders before a mirror, and the condenser on its foot.
        let on = (INTO - ARC).normalize_or(Vec3::Z);
        let across = on.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = across.cross(on);
        for (from, long, wide) in [(-0.16_f32, 1.9_f32, 0.11_f32), (0.16, 1.5, 0.09)] {
            let lean = if from < 0.0 { -up } else { up };
            let tip = ARC + lean * from.abs();
            body.rod(tip, tip + (lean * 0.9 - on * 0.5) * long, wide, 16);
            let hold = tip + (lean * 0.9 - on * 0.5) * long * 0.62;
            gilt.rod(hold, hold + (lean * 0.9 - on * 0.5) * 0.28, wide + 0.09, 20);
        }
        let glass = ARC + on * CONDENSER.0;
        for (at, long) in [(glass, 0.9), (ARC - on * 1.3, 0.6)] {
            let foot = Vec3::new(at.x, -2.35, at.z);
            let neck = at - Vec3::Y * (CONDENSER.1 + 0.05);
            gilt.rod(foot, neck, 0.09, 16);
            gilt.cone(foot, foot + Vec3::Y * 0.10, long * 0.62, long * 0.54, 24);
            gilt.cone(foot + Vec3::Y * 0.10, foot + Vec3::Y * 0.34, long * 0.50, 0.13, 24);
            gilt.cone(neck - Vec3::Y * 0.16, neck + Vec3::Y * 0.04, 0.12, 0.19, 16);
        }
        let rim: Vec<(f32, f32)> = vec![
            (CONDENSER.1, -0.22),
            (CONDENSER.1 + 0.16, -0.22),
            (CONDENSER.1 + 0.16, 0.22),
            (CONDENSER.1, 0.22),
            (CONDENSER.1, -0.22),
        ];
        let mut ring = Parts::new();
        ring.turned(&rim, 64, Vec3::ZERO, Quat::IDENTITY);
        let along = Quat::from_rotation_arc(Vec3::Y, on);
        gilt.append(&ring.mesh(), Mat4::from_rotation_translation(along, glass));
        for (batch, look, fine) in [(body, iron, 2.2), (gilt, brass, 1.0)] {
            let look = look.with_uv_scale(fine, fine).with_double_sided(true);
            for node in add_batch(scene, batch, look, "lamp-house", false) {
                if let Some(transform) = scene.transform_mut(node) {
                    (transform.position, transform.rotation) = (origin, turn);
                }
            }
        }

        // What shines there.
        let disc = |parts: &mut Parts, middle: Vec3, wide: f32, bulge: f32| {
            parts.sheet(48, 8, |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let at = middle + (across * c + up * s) * (wide * v) + on * (bulge * (1.0 - v * v));
                (place.transform_point3(at), [c * v, s * v])
            });
        };
        let mut lit = Parts::new();
        disc(&mut lit, glass, CONDENSER.1, 0.42);
        disc(&mut lit, glass, CONDENSER.1, -0.42);
        disc(&mut lit, ARC - on * 0.75, 1.45, -0.65);
        let mut arc = Parts::new();
        for (at, wide, white) in [
            (ARC, 0.15, 1.0),
            (ARC + up * 0.20, 0.095, 0.25),
            (ARC - up * 0.20, 0.115, 0.25),
        ] {
            arc.sheet(20, 10, |u, v| {
                let ((s, c), (t, h)) = ((u * TAU).sin_cos(), (v * PI).sin_cos());
                let out = across * (c * t) + on * (s * t) + up * h;
                (place.transform_point3(at + out * wide), [white, v])
            });
        }
        let mut shaft = Parts::new();
        for part in [0.5, 1.0] {
            shaft.sheet(48, 12, |u, v| {
                let (s, c) = (u * TAU).sin_cos();
                let from = glass + on * 0.3;
                let wide = part * (CONDENSER.1 + (0.55 - CONDENSER.1) * v);
                let at = from.lerp(INTO, v) + (across * c + up * s) * wide;
                (place.transform_point3(at), [u, v])
            });
        }
        let look = |own: &str| film.look(&[PLACED_WGSL, own]).with_double_sided(true);
        let light = [
            (lit, look(LIT_WGSL)),
            (arc, look(ARC_WGSL)),
            (shaft, look(SHAFT_WGSL).additive().with_depth_write(false)),
        ]
        .into_iter()
        .map(|(parts, look)| scene.add(unseen(Geometry::custom(parts.mesh()), look, "arc-lamp")))
        .collect();

        // The shutter: two blades on a hub, within a ring.
        let (mut black, mut rings) = (Batch::new(), Batch::new());
        let mut blades = Parts::new();
        for half in [0.0, PI] {
            for z in [-0.03, 0.03] {
                blades.sheet(24, 1, |u, v| {
                    let a = half + (u - 0.5) * 0.5 * PI;
                    let r = 0.3 + (SHUTTER.1 - 0.42) * v;
                    let at = Vec3::new(a.cos() * r, a.sin() * r, z);
                    (at, [at.x * 0.4, at.y * 0.4])
                });
            }
        }
        black.append(&blades.mesh(), Mat4::IDENTITY);
        let mut hoop = Parts::new();
        let w = SHUTTER.1;
        hoop.turned(
            &[
                (w - 0.14, -0.06),
                (w, -0.06),
                (w, 0.06),
                (w - 0.14, 0.06),
                (w - 0.14, -0.06),
            ],
            72,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        rings.append(
            &hoop.mesh(),
            Mat4::from_quat(Quat::from_rotation_x(0.5 * PI)),
        );
        rings.rod(Vec3::Z * -0.5, Vec3::Z * 0.5, 0.34, 32);
        // Stepped brass hub flange, central locknut, and spoke-root collars.
        rings.cone(Vec3::Z * -0.56, Vec3::Z * -0.46, 0.22, 0.39, 24);
        rings.cone(Vec3::Z * 0.46, Vec3::Z * 0.56, 0.39, 0.22, 24);
        for k in 0..6 {
            let out = Vec3::new(
                (TAU * k as f32 / 6.0).cos(),
                (TAU * k as f32 / 6.0).sin(),
                0.0,
            );
            rings.rod(out * 0.3, out * (w - 0.1), 0.045, 10);
            rings.rod(out * 0.34, out * 0.52, 0.072, 10);
            rings.rod(out * (w - 0.22), out * (w - 0.06), 0.068, 10);
        }
        // The claw: a yoke over the way with a leg on either side and two teeth on each.
        let mut yoke = Batch::new();
        let floor = -OVER - UNDER;
        yoke.rod(
            Vec3::new(-2.15, 2.0, 0.0),
            Vec3::new(2.15, 2.0, 0.0),
            0.10,
            20,
        );
        for side in [-1.0_f32, 1.0] {
            let x = side * 2.15;
            yoke.rod(
                Vec3::new(x, 2.0, 0.0),
                Vec3::new(x, floor + 0.35, 0.0),
                0.085,
                18,
            );
            yoke.rod(
                Vec3::new(x, floor + 0.35, -0.42),
                Vec3::new(x, floor + 0.35, 0.42),
                0.07,
                16,
            );
            for z in [-0.33, 0.33] {
                let from = Vec3::new(x, floor + 0.35, z);
                let to = Vec3::new(side * FILM * 0.452, floor + 0.10, z);
                yoke.cone(from, to, 0.065, 0.03, 12);
            }
        }
        let moving = |scene: &mut Scene, batch: Batch, look: StandardMaterial| {
            let look = look.with_uv_scale(0.8, 0.8).with_double_sided(true);
            add_batch(scene, batch, look, "lamp-house-works", false)
        };
        let mut shutter = moving(scene, black, metals.iron.with_color_hex(0x9a2a18));
        shutter.extend(moving(scene, rings, brass));
        let claw = moving(scene, yoke, brass);
        Self {
            shutter,
            claw,
            light,
            origin,
            turn,
        }
    }

    /// `wound` metres of film have run through it; `lit` is how much brighter the lamp burns.
    pub fn show(&self, scene: &mut Scene, time: f32, wound: f32, lit: f32) {
        // Half a turn to a picture.
        let turned = PI * wound / PITCH;
        let place = |scene: &mut Scene, node: NodeId, at: Vec3, own: Quat| {
            if let Some(transform) = scene.transform_mut(node) {
                transform.position = self.origin + self.turn * at;
                transform.rotation = self.turn * own;
            }
        };
        for node in &self.shutter {
            place(scene, *node, SHUTTER.0, Quat::from_rotation_z(turned));
        }
        // It goes along with the film, lets go of it, and comes back for the next picture.
        let (sin, cos) = (TAU * wound / PITCH).sin_cos();
        let at = Vec3::new(0.0, 0.11 - 0.11 * cos, CLAW + 0.42 * sin);
        for node in &self.claw {
            place(scene, *node, at, Quat::IDENTITY);
        }
        for node in &self.light {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [time, 1.0 + 0.4 * lit, 0.0, 0.0];
            }
        }
    }
}
