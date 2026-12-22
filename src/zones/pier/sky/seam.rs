//! The seam in the painted sky: two widths of canvas sewn together with string. One corner of it has
//! come undone and hangs down, and there is light behind it.

use relic::prelude::*;

use super::{hangs, jag, picture};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{tiny, unshadowed};
use crate::zones::pier::plan::{CLOTH, RENT, SEAM, ease};
use crate::zones::pier::shell::Set;
use crate::zones::pier::state::{Pier, Sky};

/// How far down the seam and how far along the hem the corner has come undone.
const UNDONE: (f32, f32) = (0.92, 0.66);
/// How far the upper canvas hangs down over the two sides.
pub const HEM: f32 = 0.10;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The line the corner is folded along: a point of it, its direction and the way to the corner.
fn fold() -> (Vec2, Vec2, Vec2) {
    let from = Vec2::new(SEAM.x, SEAM.y + RENT.y - UNDONE.0);
    let to = Vec2::new(SEAM.x + UNDONE.1, SEAM.y + RENT.y);
    let way = (to - from).normalize();
    (from, to - from, Vec2::new(-way.y, way.x))
}

/// How far the edge of either side is from the line of the seam: the string pulls it together, and
/// between two stitches it gapes.
fn gapes(y: f32) -> f32 {
    0.005 + 0.013 * (y * 22.4).sin().abs()
}

/// Which part of a side the chalk is.
const CHALK: usize = 2;

/// What moves of it.
#[derive(Clone, Debug)]
pub struct Seam {
    /// The painted sides, their bare backs and the chalk on them, left and right.
    sides: [[NodeId; 3]; 2],
    string: NodeId,
    behind: NodeId,
    halo: NodeId,
}

const BEHIND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = (in.uv - vec2<f32>(0.62, 0.22)) * vec2<f32>(1.1, 0.9);
    let near = exp(-dot(d, d) * 5.0);
    let boards = 0.86 + 0.14 * smoothstep(0.02, 0.05, abs(fract(in.uv.x * 11.0) - 0.5));
    let c = mix(vec3<f32>(0.22, 0.085, 0.03), vec3<f32>(0.86, 0.43, 0.15), near) * boards;
    return vec4<f32>(c * model.custom[0].x, 1.0);
}
"#;

const HALO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let x = (in.uv.x - 0.5) * 2.0;
    let y = in.uv.y;
    let slit = exp(-abs(x) * 9.0) * smoothstep(0.0, 0.25, y) * smoothstep(1.0, 0.8, y) * 0.35;
    let d = vec2<f32>(x - 0.16, (y - 0.20) * 1.7);
    let corner = exp(-dot(d, d) * 9.0);
    let edge = smoothstep(1.0, 0.6, abs(x)) * smoothstep(0.0, 0.08, y);
    return vec4<f32>(vec3<f32>(1.0, 0.62, 0.30) * (slit + corner) * edge * model.custom[0].x, 1.0);
}
"#;

/// Sews it. `paint` is the skin of the sky.
pub fn build(set: &mut Set<'_>, paint: StandardMaterial) -> Seam {
    let (low, top) = (SEAM.y - RENT.y, SEAM.y + RENT.y);
    let (corner, along, out) = fold();
    let sides = [-1.0_f32, 1.0].map(|side| {
        let hinge = SEAM.x + side * RENT.x;
        // A point of this side, `a` from its hinge to the seam, `b` up.
        let cloth = |a: f32, b: f32| {
            let y = low + (top - low) * b;
            let edge = SEAM.x + jag(y) + side * gapes(y);
            let mut p = Vec2::new(hinge + (edge - hinge) * a, y);
            if side > 0.0 {
                p -= out * (p - corner).dot(out).max(0.0);
            }
            p
        };
        let hung = |p: Vec2, off: f32| v(p.x - hinge, p.y - SEAM.y, hangs(p.x, p.y) + off);
        let mut face = Parts::new();
        let mut back = Parts::new();
        let turned = |a: f32| if side < 0.0 { a } else { 1.0 - a };
        face.sheet(20, 60, |a, b| {
            let p = cloth(turned(a), b);
            (hung(p, 0.0), picture(p.x, p.y))
        });
        back.sheet(10, 30, |a, b| {
            let p = cloth(1.0 - turned(a), b);
            (hung(p, -0.006), [p.x, p.y])
        });
        if side > 0.0 {
            // The corner, rolled over the fold and down in front of the rest.
            let tip = Vec2::new(SEAM.x, top);
            back.sheet(14, 14, |a, b| {
                let p = (corner + along * a).lerp(tip, b);
                let s = (p - corner).dot(out).max(0.0);
                let (r, most) = (0.05, 2.55_f32);
                let turn = (s / r).min(most);
                let rest = (s - r * most).max(0.0);
                let up = r * turn.sin() + rest * most.cos();
                let fore = r * (1.0 - turn.cos()) + rest * most.sin();
                let at = p - out * (s - up);
                (hung(at, fore + 0.004), [p.x * 1.0, p.y])
            });
            // A hem along the edge that has come undone.
            let line: Vec<Vec3> = (0..=8)
                .map(|k| hung(corner + along * (k as f32 / 8.0), 0.012))
                .collect();
            back.bent(&line, 0.011, 6);
        }
        // Where the moon was to go: a circle of chalk, and nobody has painted it.
        let mut chalk = Parts::new();
        let ring = SEAM.truncate() - Vec2::Y * 0.12;
        for k in 0..46_u8 {
            let a = (f32::from(k) + 0.5) / 46.0 * std::f32::consts::TAU;
            let p = ring + Vec2::from_angle(a) * (0.80 + 0.006 * (a * 9.0).sin());
            let undone = side > 0.0 && (p - corner).dot(out) > -0.42;
            if (p.x - SEAM.x) * side < 0.06 || undone {
                continue;
            }
            let long = 0.085 + 0.02 * (a * 13.0).sin();
            chalk.cuboid(
                v(0.014, long, 0.002),
                hung(p, 0.006),
                Quat::from_rotation_z(a),
            );
        }
        let at = Pose3::new(v(hinge, SEAM.y, CLOTH), Quat::IDENTITY);
        let raw = set
            .skins
            .canvas
            .with_color_hex(0xc3b597)
            .with_double_sided(true);
        let pale = plain(0xe9e6da, 0.95, 0.0).with_emissive(0.12);
        let nodes = [
            face.spawn(set.scene, paint.with_double_sided(false), "sky-flap", at),
            back.spawn(set.scene, raw, "sky-flap", at),
            chalk.spawn(set.scene, pale, "sky-flap", at),
        ];
        set.loose.extend(nodes);
        nodes.map(|node| unshadowed(set.scene, node))
    });

    // String, over and under, as far up as it has held.
    let mut string = Parts::new();
    let until = top - UNDONE.0 - 0.02;
    let mut y = low + 0.1;
    let mut last: Option<Vec3> = None;
    let mut over = 1.0_f32;
    while y < until {
        let at = v(jag(y) + over * 0.05, y - SEAM.y, hangs(SEAM.x, y) + 0.012);
        if let Some(last) = last {
            string.rod(last, at, 0.0055, 5);
        }
        string.bead(0.009, at, Quat::IDENTITY);
        last = Some(at);
        over = -over;
        y += 0.07;
    }
    // Its end has slipped out of the last holes and hangs.
    if let Some(end) = last {
        string.bent(
            &[
                end,
                end + v(0.05, 0.05, 0.03),
                end + v(0.10, -0.03, 0.05),
                end + v(0.11, -0.22, 0.04),
            ],
            0.0055,
            5,
        );
    }
    let hemp = StandardMaterial::from_hex(0xd8c9a0)
        .with_roughness(0.9)
        .with_rim(0.0);
    let string = string.spawn(
        set.scene,
        hemp,
        "sky-string",
        Pose3::new(SEAM, Quat::IDENTITY),
    );
    let string = tiny(set.scene, string);
    set.loose.push(string);

    let mut card = |name: &str, z: f32, half: Vec2, shader: ShaderMaterial| {
        let mut parts = Parts::new();
        parts.card(
            v(SEAM.x, SEAM.y, z),
            Vec3::X * (2.0 * half.x),
            Vec3::Y * (2.0 * half.y),
            [0.0, 0.0, 1.0, 1.0],
        );
        let node = set.scene.add(
            Mesh::new(Geometry::custom(parts.mesh()), plain(0xffffff, 1.0, 0.0))
                .with_shader(shader.with_uniform(0, [0.0; 4]))
                .with_name(name)
                .with_cast_shadow(false)
                .with_receive_shadow(false),
        );
        set.loose.push(node);
        node
    };
    let behind = card(
        "seam-behind",
        CLOTH - 0.41,
        RENT,
        ShaderMaterial::from_fragment(BEHIND_WGSL),
    );
    let halo = card(
        "seam-halo",
        CLOTH + 0.24,
        Vec2::new(0.95, RENT.y),
        ShaderMaterial::from_fragment(HALO_WGSL).additive(),
    );
    Seam {
        sides,
        string,
        behind,
        halo,
    }
}

impl Seam {
    /// The painted sides, which glow with the rest of the canvas.
    pub fn faces(&self) -> [NodeId; 2] {
        self.sides.map(|side| side[0])
    }

    /// Puts it where it is now: closed and breathing, bulging from what hit it, or torn.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier, film: bool) {
        let t = pier.time;
        let give = pier.gives();
        let breath = 0.022 + 0.014 * (t * 0.9).sin() + 0.03 * pier.wind.blows * (t * 5.0).sin();
        let (open, whole) = match pier.sky {
            Sky::Torn(t) => {
                let k = ease(0.0, 1.1, t);
                (1.62 * k + 0.12 * (t * 6.0).sin() * (-t * 0.8).exp(), false)
            }
            _ => (breath.max(0.0) + 0.52 * give, true),
        };
        let mut put = |node: NodeId, shown: bool, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_visible(shown);
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        for (nodes, side) in self.sides.into_iter().zip([-1.0_f32, 1.0]) {
            // Neither of them quite as far as the frame behind it.
            let own = open * if whole { 1.0 } else { 0.91 - 0.02 * side };
            let at = v(SEAM.x + side * RENT.x, SEAM.y, CLOTH);
            for (index, node) in nodes.into_iter().enumerate() {
                put(
                    node,
                    film && (index != CHALK || pier.shows > 0.5),
                    at,
                    Quat::from_rotation_y(-side * own),
                    Vec3::ONE,
                );
            }
        }
        // The string stretches as far as it has to, and no further.
        let (s, c) = open.sin_cos();
        let apart = 1.0 + 2.0 * RENT.x * (1.0 - c) / 0.10;
        put(
            self.string,
            film && whole,
            SEAM - Vec3::Z * (RENT.x * s),
            Quat::IDENTITY,
            v(apart, 1.0, 1.0),
        );
        for (node, by) in [
            (self.behind, 0.05 + 0.95 * pier.shows + 0.8 * give),
            (self.halo, 0.10 * pier.shows + 0.35 * give),
        ] {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_visible(film && whole);
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [by * (0.94 + 0.06 * (t * 1.7).sin()), 0.0, 0.0, 0.0];
            }
        }
    }
}
