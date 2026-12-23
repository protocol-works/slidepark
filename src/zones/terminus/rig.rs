//! Everything at Terminus that moves: the trolley pole with what it has caught, the basket over the first
//! mouth, the pieces of the stair, the hatch, the iris and the bell cord. It is built here and moved to
//! where [`Terminus`] says it is.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::hall::{HEART, HOLE};
use super::plan::{self, CHAIN, CLEAT, CLOCK, HATCH, KNOT, POLE, SLAB, STEPS, THROUGH, TOWER};
use super::set::{Set, hewn, still};
use super::state::{Leaf, SWINGS, Terminus, sway};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Pieces of rope between the tip of the pole and the cleat.
const LENGTHS: usize = 14;
/// Leaves of the iris.
const LEAVES: usize = 14;

/// The glint on what the pole has caught. Uniform 0 = how bright.
const GLINT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let edge = smoothstep(1.0, 0.35, r);
    let rays = exp(-abs(p.x) * 34.0) * exp(-abs(p.y) * 4.2) + exp(-abs(p.y) * 34.0) * exp(-abs(p.x) * 4.2);
    let soft = exp(-r * r * 26.0) * 0.8 + exp(-r * 7.0) * 0.16;
    let color = mix(vec3<f32>(0.55, 0.85, 1.0), vec3<f32>(1.0, 0.86, 0.98), 0.5 + 0.5 * p.x);
    return vec4<f32>(color * (rays * 0.9 + soft) * edge * model.custom[0].x, 1.0);
}
"#;

/// Its nodes.
pub struct Rig {
    pole: NodeId,
    rope: NodeId,
    knot: NodeId,
    gem: NodeId,
    glint: NodeId,
    basket: NodeId,
    chain: NodeId,
    stair: [NodeId; STEPS],
    hatch: NodeId,
    iris: NodeId,
    cord: NodeId,
}

/// The mesh of a step of the stair, one of the loose ones as well.
pub fn slab(long: f32) -> Parts {
    let mut parts = Parts::new();
    parts.block(
        Vec3::new(long, SLAB.y - 0.03, SLAB.z - 0.03),
        0.02,
        -Vec3::Y * 0.015,
        Quat::IDENTITY,
    );
    // The nosing stands out over what is under it.
    parts.block(
        Vec3::new(long, 0.045, SLAB.z),
        0.016,
        Vec3::Y * (SLAB.y * 0.5 - 0.0225),
        Quat::IDENTITY,
    );
    parts
}

impl Rig {
    pub fn new(set: &mut Set<'_>) -> Self {
        let (black, green, brass) = (set.skins.black, set.skins.iron, set.skins.brass);
        let hemp = StandardMaterial::from_hex(0x9c8560)
            .with_roughness(0.95)
            .with_rim(0.0);

        let mut arm = Parts::new();
        arm.cone(Vec3::ZERO, Vec3::Y * 0.96, 0.034, 0.02, 10);
        arm.cone(Vec3::Y * 0.96, Vec3::Y * 0.99, 0.03, 0.03, 10);
        arm.ring(Vec3::Y * 0.992, Vec3::X, 0.008, 0.004);
        let pole = set.put(arm, black, "terminus-pole", 0);
        let mut foot = Parts::new();
        foot.turned(
            &[
                (0.0, -0.36),
                (0.2, -0.36),
                (0.2, -0.1),
                (0.1, -0.02),
                (0.07, 0.05),
                (0.0, 0.05),
            ],
            16,
            POLE,
            Quat::IDENTITY,
        );
        set.put(foot, black, "terminus-pole-foot", 0);

        // An arm at the corner of the roof, with a block the rope runs through.
        let mut arm = Parts::new();
        let root = CLEAT + Vec3::new(0.36, -0.14, -0.10);
        arm.rod(root, CLEAT + Vec3::new(0.02, 0.045, 0.0), 0.017, 8);
        arm.rod(
            root - Vec3::Y * 0.12,
            CLEAT + Vec3::new(0.16, -0.02, -0.04),
            0.011,
            6,
        );
        arm.cuboid(
            Vec3::new(0.03, 0.26, 0.09),
            root - Vec3::Y * 0.05,
            Quat::IDENTITY,
        );
        for side in [-0.022, 0.022] {
            arm.cone(
                CLEAT + Vec3::Z * side,
                CLEAT + Vec3::Z * side * 1.5,
                0.05,
                0.05,
                16,
            );
        }
        arm.ring(CLEAT, Vec3::Z, 0.030, 0.014);
        set.put(arm, black, "terminus-pole-block", 0);

        let mut length = Parts::new();
        strands(&mut length, 1.0, 5.0);
        let rope = set.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(length.mesh()), hemp, LENGTHS)
                .with_name("terminus-rope")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        let mut knot = Parts::new();
        {
            let mut down = Parts::new();
            strands(&mut down, CLEAT.distance(KNOT), 5.0);
            let way = Quat::from_rotation_arc(Vec3::Y, (CLEAT - KNOT).normalize_or(Vec3::Y));
            knot.add(&down.mesh(), Mat4::from_quat(way));
        }
        knot.egg(Vec3::new(0.034, 0.04, 0.034), Vec3::ZERO, Quat::IDENTITY);
        knot.egg(
            Vec3::new(0.026, 0.03, 0.03),
            Vec3::Y * -0.045,
            Quat::IDENTITY,
        );
        for k in 0..7 {
            let a = k as f32 / 7.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            knot.rod(
                out * 0.012 - Vec3::Y * 0.06,
                out * 0.03 - Vec3::Y * 0.17,
                0.004,
                4,
            );
        }
        let knot = {
            // It hangs from the cleat and swings there.
            let mut hung = Parts::new();
            hung.add(&knot.mesh(), Mat4::from_translation(KNOT - CLEAT));
            set.lit(hung, hemp, "terminus-knot", 0)
        };

        let gem = {
            let ice = StandardMaterial::from_hex(0xd8f0ff)
                .with_roughness(0.04)
                .with_metallic(0.0)
                .with_clearcoat(1.0, 0.03)
                .with_emissive(0.35)
                .with_rim(0.0);
            let node = set.put(brilliant(), ice, "terminus-diamond", 0);
            set.shadowless(node)
        };
        let mut card = Parts::new();
        card.card(
            Vec3::ZERO,
            Vec3::X * 2.0,
            Vec3::Y * 2.0,
            [0.0, 0.0, 1.0, 1.0],
        );
        let glint = set.scene.add(
            Mesh::from_shader(
                Geometry::custom(card.mesh()),
                ShaderMaterial::from_fragment(GLINT_WGSL)
                    .additive()
                    .with_depth_write(false)
                    .with_double_sided(true),
            )
            .with_name("terminus-glint")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false),
        );

        let node = basket().spawn(set.scene, black, "terminus-basket", still(Vec3::ZERO));
        let basket = set.join(node, 0);
        let chain = set.put(links(), black, "terminus-chain", 0);
        let stair = std::array::from_fn(|k| {
            let (_, size) = plan::stair(k);
            let stone = set.skins.stone;
            set.put(slab(size.x), stone, "terminus-step", 0)
        });
        let hatch = set.put(lid(), green, "terminus-hatch", 2);
        let blade = StandardMaterial::from_hex(0xb08a4c)
            .with_metallic(1.0)
            .with_roughness(0.36)
            .with_rim(0.0);
        let iris = set.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(leaf().mesh()), blade, LEAVES)
                .with_name("terminus-iris")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        set.join(iris, 3);
        let mut pull = Parts::new();
        pull.rod(Vec3::ZERO, Vec3::Y * -0.42, 0.009, 6);
        pull.ring(Vec3::Y * -0.485, Vec3::Z, 0.055, 0.011);
        pull.turned(
            &[(0.0, 0.0), (0.03, 0.0), (0.022, 0.03), (0.0, 0.035)],
            12,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        let cord = set.put(pull, brass, "terminus-cord", 0);
        Self {
            pole,
            rope,
            knot,
            gem,
            glint,
            basket,
            chain,
            stair,
            hatch,
            iris,
            cord,
        }
    }

    /// What is outlined while one looks at the rope, and at the cord.
    pub fn handles(&self) -> (NodeId, NodeId) {
        (self.knot, self.cord)
    }

    /// Moves everything to where it is.
    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let tip = now.tip();
        let reach = tip - POLE;
        place(
            scene,
            self.pole,
            POLE,
            Quat::from_rotation_arc(Vec3::Y, reach.normalize_or(Vec3::Y)),
            Vec3::new(1.0, reach.length(), 1.0),
        );
        self.hang(scene, now, tip);
        self.glitter(scene, now);

        place(
            scene,
            self.basket,
            plan::hinge(),
            Quat::from_axis_angle(THROUGH[0].cross(Vec3::Y), -now.lifted()),
            Vec3::ONE,
        );
        let (edge, way) = now.chain();
        place(
            scene,
            self.chain,
            edge,
            Quat::from_rotation_arc(Vec3::NEG_Y, way),
            Vec3::ONE,
        );
        for (k, node) in self.stair.iter().enumerate() {
            let pose = now.piece(k);
            scene.set_visible(*node, pose.is_some());
            if let Some(pose) = pose {
                place(scene, *node, pose.position, pose.rotation, Vec3::ONE);
            }
        }
        let open = now.hatch.open(SWINGS) * 1.95;
        let hinge = TOWER + Vec3::new(0.0, HATCH + 1.0, -0.07);
        place(
            scene,
            self.hatch,
            hinge,
            Quat::from_rotation_x(open),
            Vec3::ONE,
        );
        self.open(scene, now.iris);
        // The cord gives, and swings when it is let go.
        let t = now.bell;
        let pulled = (-t * 5.0).exp() * (t * 16.0).cos().abs() * 0.07;
        let swing = 0.12 * (-t * 0.9).exp() * (t * 5.0).sin() + 0.02 * (now.time * 1.1).sin();
        place(
            scene,
            self.cord,
            plan::CORD + Vec3::Y * (0.45 - pulled),
            Quat::from_rotation_z(swing),
            Vec3::ONE,
        );
    }

    /// The rope from the tip of the pole to the cleat, with the knot at its end.
    fn hang(&self, scene: &mut Scene, now: &Terminus, tip: Vec3) {
        let from = tip - (tip - POLE).normalize_or(Vec3::Y) * 0.35;
        let slack = (5.6 - from.distance(CLEAT)).max(0.05);
        let blows = sway(now.time) * 0.04;
        let at = |k: usize| {
            let t = k as f32 / LENGTHS as f32;
            from.lerp(CLEAT, t) + (blows - Vec3::Y * slack * 0.52) * 4.0 * t * (1.0 - t)
        };
        if let Some(rope) = scene.instanced_mesh_mut(self.rope) {
            rope.refit_matrices(|k, matrix| *matrix = between(at(k), at(k + 1)));
        }
        let knocks = 0.16 * (now.time * 1.7).sin().max(-0.35);
        place(
            scene,
            self.knot,
            CLEAT,
            Quat::from_rotation_x(-knocks) * Quat::from_rotation_z(0.05 * (now.time * 1.1).sin()),
            Vec3::ONE,
        );
    }

    /// The diamond and the light it catches: it comes and goes as slowly as breath.
    fn glitter(&self, scene: &mut Scene, now: &Terminus) {
        let at = now.diamond();
        scene.set_visible(self.gem, at.is_some());
        scene.set_visible(self.glint, at.is_some());
        let Some(at) = at else {
            return;
        };
        place(
            scene,
            self.gem,
            at,
            Quat::from_rotation_y(now.time * 0.5),
            Vec3::ONE,
        );
        let off = now.eye - at;
        let far = off.length();
        let breath = 0.62 + 0.38 * (now.time * 1.3).sin();
        // From afar it is a star, from close by a spark on glass.
        let size = 0.14 + 0.05 * far.min(20.0);
        place(
            scene,
            self.glint,
            at + off.normalize_or(Vec3::Z) * 0.06,
            Quat::from_rotation_arc(Vec3::Z, off.normalize_or(Vec3::Z)),
            Vec3::splat(size),
        );
        if let Some(shader) = scene.shader_mut(self.glint) {
            shader.uniforms[0][0] = breath * (far / 3.0).clamp(0.25, 1.0) * 2.2;
        }
    }

    fn open(&self, scene: &mut Scene, open: f32) {
        let at = CLOCK + Vec3::Y * HEART;
        if let Some(leaves) = scene.instanced_mesh_mut(self.iris) {
            leaves.refit_matrices(|k, matrix| {
                let turn = k as f32 / LEAVES as f32 * TAU + open * 0.9;
                let out = Quat::from_rotation_z(turn);
                // Each lies on the next, and draws back behind the face.
                let deep = -0.02 - 0.006 * k as f32;
                let back = out * Vec3::X * (open * (HOLE + 0.06)) + Vec3::Z * deep;
                *matrix = Mat4::from_rotation_translation(
                    out * Quat::from_rotation_z(-0.55 * open),
                    at + back,
                );
            });
        }
    }
}

/// Whether the ring on the chain is the one that was hung there, and where it is.
pub fn hung(now: &Terminus) -> Option<Pose3> {
    if now.basket == Leaf::Shut || now.lit > 0 {
        return None;
    }
    let (edge, way) = now.chain();
    let out = THROUGH[0];
    let face = Quat::from_rotation_arc(Vec3::Y, out);
    let lean = Quat::from_rotation_arc(Vec3::NEG_Y, way);
    Some(Pose3::new(edge + way * (CHAIN + 0.30), lean * face))
}

fn place(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat, scale: Vec3) {
    if let Some(place) = scene.transform_mut(node) {
        (place.position, place.rotation, place.scale) = (at, turn, scale);
    }
}

/// Rope: three strands laid round each other, `long` metres along `+Y`.
fn strands(parts: &mut Parts, long: f32, turns: f32) {
    let steps = (long * turns * 5.0).ceil() as u32;
    for k in 0..3 {
        let line: Vec<Vec3> = (0..=steps)
            .map(|j| {
                let t = j as f32 / steps as f32;
                let a = (k as f32 / 3.0 + t * long * turns) * TAU;
                Vec3::new(a.cos() * 0.0062, t * long, a.sin() * 0.0062)
            })
            .collect();
        super::set::bar(parts, &line, 0.0072, 5);
    }
}

/// A rod one metre long along `+Y`, between `a` and `b`.
fn between(a: Vec3, b: Vec3) -> Mat4 {
    let way = b - a;
    let long = way.length().max(1e-4);
    Mat4::from_scale_rotation_translation(
        Vec3::new(1.0, long, 1.0),
        Quat::from_rotation_arc(Vec3::Y, way / long),
        a,
    )
}

/// A cut stone nine centimetres across, on the ring it was lost off.
fn brilliant() -> Parts {
    const ROUND: u32 = 8;
    let mut parts = Parts::new();
    let at = |r: f32, y: f32, k: f32| {
        let a = k / ROUND as f32 * TAU;
        Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    let mut face = |p: [Vec3; 4]| {
        // Every facet is a thin plate of its own, so that its edges stay sharp.
        let middle = p.iter().copied().sum::<Vec3>() * 0.25;
        hewn(&mut parts, p, p.map(|c| c * 0.96 + middle * 0.0));
    };
    let (wide, table) = (0.045, 0.026);
    for k in 0..ROUND {
        let k = k as f32;
        face([
            at(wide, 0.0, k),
            at(wide, 0.0, k + 1.0),
            at(table, 0.017, k + 1.0),
            at(table, 0.017, k),
        ]);
        face([
            at(wide, -0.003, k),
            at(wide, -0.003, k + 1.0),
            at(0.004, -0.042, k + 1.0),
            at(0.004, -0.042, k),
        ]);
        face([
            at(table, 0.017, k),
            at(table, 0.017, k + 1.0),
            at(0.001, 0.018, k + 1.0),
            at(0.001, 0.018, k),
        ]);
    }
    parts
}

/// The basket: hoops and staves over the mouth, hinged at the top. Its origin is the hinge.
fn basket() -> Parts {
    let mut parts = Parts::new();
    let middle = Vec3::NEG_Y * 1.08 + THROUGH[0] * 0.08;
    let (out, across) = (-THROUGH[0], THROUGH[0].cross(Vec3::Y));
    let on = |ring: f32, a: f32| {
        // From the lip outwards: a dome a little flat at the front.
        let t = ring * std::f32::consts::FRAC_PI_2;
        let r = 1.08 * t.cos().max(0.0);
        middle + across * (a.cos() * r) + Vec3::Y * (a.sin() * r) + out * (0.95 * t.sin())
    };
    for (ring, thick) in [(0.0, 0.026), (0.3, 0.014), (0.56, 0.014), (0.78, 0.014)] {
        let hoop: Vec<Vec3> = (0..=20).map(|k| on(ring, k as f32 / 20.0 * TAU)).collect();
        parts.bent(&hoop, thick, 6);
    }
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let stave: Vec<Vec3> = (0..=6).map(|j| on(j as f32 / 6.0 * 0.98, a)).collect();
        parts.bent(&stave, 0.013, 5);
    }
    parts.egg(Vec3::splat(0.06), on(1.0, 0.0), Quat::IDENTITY);
    // The hinge, and the eye the chain is made fast to.
    parts.rod(across * -0.24, across * 0.24, 0.035, 10);
    parts.ring(plan::rim() - plan::hinge(), across, 0.045, 0.012);
    parts
}

/// A chain that hangs down from its first link, with a hook at its end.
fn links() -> Parts {
    let mut parts = Parts::new();
    const LINK: f32 = 0.075;
    let count = (CHAIN / LINK) as u32;
    for k in 0..count {
        let y = -(k as f32 + 0.5) * LINK;
        let side = if k % 2 == 0 { Vec3::X } else { Vec3::Z };
        let ends: Vec<Vec3> = (0..=6)
            .map(|j| {
                let a = j as f32 / 6.0 * TAU;
                Vec3::Y * (y + a.sin() * LINK * 0.62) + side * (a.cos() * 0.02)
            })
            .collect();
        for pair in ends.windows(2) {
            parts.rod(pair[0], pair[1], 0.0065, 4);
        }
    }
    let end = -(CHAIN - 0.05);
    let curl: Vec<Vec3> = [
        (0.0, 0.05),
        (0.0, -0.06),
        (0.05, -0.12),
        (0.0, -0.19),
        (-0.055, -0.14),
        (-0.06, -0.09),
    ]
    .map(|(x, y)| Vec3::new(x, end + y, 0.0))
    .to_vec();
    parts.bent(&curl, 0.012, 8);
    parts
}

/// The hatch in the front of the tower. Its origin is its hinge, at the top.
fn lid() -> Parts {
    let mut parts = Parts::new();
    let middle = Vec3::NEG_Y * 1.0;
    parts.turned(
        &[
            (0.0, -0.03),
            (1.0, -0.03),
            (1.0, 0.02),
            (0.94, 0.035),
            (0.9, 0.02),
            (0.0, 0.03),
        ],
        40,
        middle,
        Quat::from_rotation_arc(Vec3::Y, Vec3::NEG_Z),
    );
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        parts.bead(
            0.022,
            middle + Vec3::new(a.cos() * 0.97, a.sin() * 0.97, -0.03),
            Quat::IDENTITY,
        );
    }
    for x in [-0.45, 0.45] {
        parts.cuboid(
            Vec3::new(0.09, 1.7, 0.02),
            middle + Vec3::new(x, 0.08, -0.03),
            Quat::IDENTITY,
        );
        parts.rod(
            Vec3::new(x - 0.1, 0.0, -0.02),
            Vec3::new(x + 0.1, 0.0, -0.02),
            0.03,
            10,
        );
    }
    parts
}

/// One leaf of the iris: from the middle of the clock out along `+X`, over the next.
fn leaf() -> Parts {
    let mut parts = Parts::new();
    let wide = TAU / LEAVES as f32 * 1.35;
    let on = |r: f32, a: f32, z: f32| Vec3::new(r * a.cos(), r * a.sin(), z);
    const PIECES: u32 = 6;
    let edge = |k: u32| (k as f32 / PIECES as f32) * (HOLE + 0.1);
    for k in 0..PIECES {
        let (a, b) = (edge(k).max(0.004), edge(k + 1));
        let (low, high) = (-0.02, wide);
        // Swept like the blade of a fan.
        let bend = |r: f32| -0.22 * (r / HOLE);
        let ring = [
            on(a, low + bend(a), 0.0),
            on(b, low + bend(b), 0.0),
            on(b, high + bend(b), 0.0),
            on(a, high + bend(a), 0.0),
        ];
        hewn(&mut parts, ring, ring.map(|p| p + Vec3::Z * 0.004));
    }
    parts
}
