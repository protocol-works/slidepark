//! Everything at Terminus that moves: the trolley pole with what it has caught, the basket over the first
//! mouth, the line of the ring, the pieces of the stair and the bell cord. It is built here and moved to
//! where [`Terminus`] says it is.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{self, CHAIN, CLEAT, KNOT, POLE, SLAB, STEPS, THROUGH};
use super::set::{Set, Stick, hewn, still};
use super::state::{Leaf, Terminus, ease, sway};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Pieces of rope between the tip of the pole and the cleat.
const LENGTHS: usize = 14;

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

/// The cut stone: what comes to the eye out of it has gone round inside, off one facet after the other, and
/// each colour has gone its own way. The planes are those of [`brilliant`].
const GEM_WGSL: &str = r#"
fn sky(d: vec3<f32>) -> vec3<f32> {
    var c = mix(vec3<f32>(0.10, 0.07, 0.13), vec3<f32>(0.02, 0.03, 0.09), smoothstep(-0.1, 0.7, d.y));
    // The tram's bulbs, the lantern, the last of the day, and a star or two.
    c += vec3<f32>(3.0, 1.9, 0.9) * pow(max(dot(d, vec3<f32>(0.80, -0.36, 0.48)), 0.0), 60.0);
    c += vec3<f32>(3.4, 2.0, 0.9) * pow(max(dot(d, vec3<f32>(0.30, 0.10, 0.949)), 0.0), 120.0);
    c += vec3<f32>(2.4, 1.3, 1.7) * pow(max(dot(d, vec3<f32>(-0.92, 0.12, -0.373)), 0.0), 26.0);
    c += vec3<f32>(1.0, 2.2, 2.6) * pow(max(dot(d, vec3<f32>(-0.28, 0.90, -0.334)), 0.0), 70.0);
    c += vec3<f32>(2.2, 2.4, 3.2) * pow(max(dot(d, vec3<f32>(0.52, 0.75, 0.409)), 0.0), 90.0);
    c += vec3<f32>(1.6, 1.0, 2.4) * pow(max(dot(d, vec3<f32>(0.10, -0.70, -0.707)), 0.0), 40.0);
    return c;
}
fn plane(k: i32) -> vec4<f32> {
    if (k == 0) { return vec4<f32>(0.0, 1.0, 0.0, 0.0178); }
    let ring = (k - 1) / 8;
    let a = (f32((k - 1) % 8) + 0.5) * 0.7853982;
    let way = vec3<f32>(cos(a), 0.0, sin(a));
    if (ring == 0) { return vec4<f32>(way * 0.6958 + vec3<f32>(0.0, 0.7183, 0.0), 0.0289); }
    if (ring == 1) { return vec4<f32>(way, 0.0416); }
    return vec4<f32>(way * 0.7173 - vec3<f32>(0.0, 0.6967, 0.0), 0.0319);
}
fn inside(from_: vec3<f32>, into: vec3<f32>, ior: f32, back: mat3x3<f32>) -> vec3<f32> {
    var p = from_;
    var d = into;
    var left = 1.0;
    var sum = vec3<f32>(0.0);
    for (var bounce = 0; bounce < 6; bounce++) {
        var near = 1.0;
        var n = vec3<f32>(0.0, 1.0, 0.0);
        for (var k = 0; k < 25; k++) {
            let face = plane(k);
            let to = dot(face.xyz, d);
            if (to > 1e-4) {
                let t = max((face.w - dot(face.xyz, p)) / to, 0.0);
                if (t < near) { near = t; n = face.xyz; }
            }
        }
        p += d * near;
        let out = refract(d, -n, ior);
        if (dot(out, out) > 0.5) {
            let kept = 0.17 + 0.83 * pow(1.0 - clamp(dot(out, n), 0.0, 1.0), 5.0);
            sum += sky(back * out) * left * (1.0 - kept);
            left *= kept;
        }
        d = reflect(d, n);
    }
    return sum + sky(back * d) * left;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let back = mat3x3<f32>(normalize(model.world[0].xyz), normalize(model.world[1].xyz), normalize(model.world[2].xyz));
    let there = transpose(back);
    let p = there * (in.world_pos - model.world[3].xyz);
    let look = normalize(in.world_pos - scene.camera_pos.xyz);
    let n = normalize(in.world_normal);
    let view = there * look;
    let face = there * n;
    let red = inside(p, refract(view, face, 1.0 / 2.38), 2.38, back).r;
    let green = inside(p, refract(view, face, 1.0 / 2.42), 2.42, back).g;
    let blue = inside(p, refract(view, face, 1.0 / 2.47), 2.47, back).b;
    let kept = 0.17 + 0.83 * pow(1.0 - clamp(-dot(look, n), 0.0, 1.0), 5.0);
    let color = vec3<f32>(red, green, blue) * (1.0 - kept) + sky(reflect(look, n)) * kept;
    return vec4<f32>(color * 1.5, 1.0);
}
"#;

/// Its nodes.
pub struct Rig {
    pole: NodeId,
    rope: NodeId,
    knot: NodeId,
    /// What the ring tugs at in the water.
    line: NodeId,
    gem: NodeId,
    glint: NodeId,
    basket: NodeId,
    chain: NodeId,
    /// The hook at its end, which one is to see from afar: polished, while everything round it is dull.
    hook: NodeId,
    stair: [NodeId; STEPS],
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
        let (black, zinc, brass) = (set.skins.black, set.skins.zinc, set.skins.brass);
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
        arm.stick(root, CLEAT + Vec3::new(0.02, 0.045, 0.0), 0.017, 8);
        arm.stick(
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
        let mut thread = Parts::new();
        strands(&mut thread, 1.0, 5.0);
        let line = set.lit(thread, hemp, "terminus-line-of-the-ring", 0);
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
            knot.stick(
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
            set.scene.add(
                Mesh::from_shader(
                    Geometry::custom(brilliant().mesh()),
                    ShaderMaterial::from_fragment(GEM_WGSL),
                )
                .with_name("terminus-diamond")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
            )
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

        let node = basket().spawn(set.scene, zinc, "terminus-basket", still(Vec3::ZERO));
        let basket = set.join(node, 0);
        let chain = set.put(links(), zinc, "terminus-chain", 0);
        // Hardly a lamp reaches it, and what metal there mirrors is dark: so it is half lacquer, and glows a little.
        let shines = brass
            .with_color_hex(0xf2b24a)
            .with_metallic(0.45)
            .with_roughness(0.30)
            .with_emissive(0.13);
        let hook = set.put(hook(), shines, "terminus-hook", 0);
        let stair = std::array::from_fn(|k| {
            let (_, size) = plan::stair(k);
            let stone = set.skins.stone;
            set.put(slab(size.x), stone, "terminus-step", 0)
        });
        let mut pull = Parts::new();
        pull.stick(Vec3::ZERO, Vec3::Y * -0.42, 0.009, 6);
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
            line,
            gem,
            glint,
            basket,
            chain,
            hook,
            stair,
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
        scene.set_visible(self.line, now.buoy.or(now.carried).is_some());
        if let Some(ring) = now.carried {
            // The end of it hangs from the ring in one's hands, and in the sea it stands up from it: one sees
            // which way the ring would like to go.
            let wind = sway(now.time) * 0.22;
            let way = if now.pulls() { Vec3::Y } else { Vec3::NEG_Y };
            place(
                scene,
                self.line,
                ring + way * 0.05,
                Quat::from_rotation_arc(Vec3::Y, (way + wind).normalize_or(way)),
                Vec3::new(1.0, 0.62, 1.0),
            );
        } else if let Some(ring) = now.buoy {
            // From the cleat on the post, tight as a string.
            let (from, to) = (
                plan::BUOY + Vec3::new(0.06, 0.92, 0.0),
                ring - Vec3::Y * 0.34,
            );
            place(
                scene,
                self.line,
                from,
                Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y)),
                Vec3::new(1.0, from.distance(to), 1.0),
            );
        }

        place(
            scene,
            self.basket,
            plan::hinge(),
            Quat::from_axis_angle(THROUGH[0].cross(Vec3::Y), -now.lifted()),
            Vec3::ONE,
        );
        let (edge, way) = now.chain();
        let turn = Quat::from_rotation_arc(Vec3::NEG_Y, way);
        for node in [self.chain, self.hook] {
            place(scene, node, edge, turn, Vec3::ONE);
        }
        for (k, node) in self.stair.iter().enumerate() {
            let pose = now.piece(k);
            scene.set_visible(*node, pose.is_some());
            if let Some(pose) = pose {
                place(scene, *node, pose.position, pose.rotation, Vec3::ONE);
            }
        }
        // The cord gives, and swings when it is let go.
        let t = now.bell;
        let pulled = (-t * 5.0).exp() * (t * 16.0).cos().abs() * 0.07;
        let swing = 0.12 * (-t * 0.9).exp() * (t * 5.0).sin() + 0.02 * (now.time * 1.1).sin();
        place(
            scene,
            self.cord,
            plan::CORD + Vec3::Y * (0.45 - pulled),
            now.hung_over() * Quat::from_rotation_z(swing),
            Vec3::ONE,
        );
    }

    /// The rope from the tip of the pole to the cleat, with the knot at its end.
    fn hang(&self, scene: &mut Scene, now: &Terminus, tip: Vec3) {
        let from = tip - (tip - POLE).normalize_or(Vec3::Y) * 0.35;
        let slack = (5.6 - from.distance(CLEAT)).max(0.05);
        let (blows, down) = (sway(now.time) * 0.04, now.hangs());
        let at = |k: usize| {
            let t = k as f32 / LENGTHS as f32;
            from.lerp(CLEAT, t) + (blows + down * slack * 0.52) * 4.0 * t * (1.0 - t)
        };
        if let Some(rope) = scene.instanced_mesh_mut(self.rope) {
            rope.refit_matrices(|k, matrix| *matrix = between(at(k), at(k + 1)));
        }
        let knocks = 0.16 * (now.time * 1.7).sin().max(-0.35);
        place(
            scene,
            self.knot,
            CLEAT,
            now.hung_over()
                * Quat::from_rotation_x(-knocks)
                * Quat::from_rotation_z(0.05 * (now.time * 1.1).sin()),
            // It comes down with the hand that pulls at it.
            Vec3::new(
                1.0,
                1.0 + 0.55 * now.tug.gives().max(0.3 * (-now.bell * 4.0).exp()),
                1.0,
            ),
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
            at - off.normalize_or(Vec3::Z) * 0.07,
            Quat::from_rotation_arc(Vec3::Z, off.normalize_or(Vec3::Z)),
            Vec3::splat(size),
        );
        if let Some(shader) = scene.shader_mut(self.glint) {
            shader.uniforms[0][0] = breath * (0.06 + 0.94 * ease((far - 1.2) / 4.0)) * 2.2;
        }
    }
}

/// Where the ring is on the chain, or the ball if that is what was hung there, once it has lifted the basket.
pub fn hung(now: &Terminus, ball: bool) -> Option<Pose3> {
    if now.basket == Leaf::Shut || now.lit > 0 || now.by_ball != ball {
        return None;
    }
    let (edge, way) = now.chain();
    if ball {
        return Some(Pose3::new(
            edge + way * (CHAIN + 0.24),
            Quat::from_rotation_arc(Vec3::NEG_Y, way),
        ));
    }
    let out = THROUGH[0];
    let face = Quat::from_rotation_arc(Vec3::Y, out);
    let lean = Quat::from_rotation_arc(Vec3::NEG_Y, way);
    Some(Pose3::new(edge + way * (CHAIN + 0.30), lean * face))
}

pub fn place(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat, scale: Vec3) {
    if let Some(place) = scene.transform_mut(node) {
        (place.position, place.rotation, place.scale) = (at, turn, scale);
    }
}

/// Rope: three strands laid round each other, `long` metres along `+Y`.
pub fn strands(parts: &mut Parts, long: f32, turns: f32) {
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
pub fn between(a: Vec3, b: Vec3) -> Mat4 {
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
        hewn(&mut parts, p, p.map(|c| c * 0.96));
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
        let hoop: Vec<Vec3> = (0..=36).map(|k| on(ring, k as f32 / 36.0 * TAU)).collect();
        super::set::bar(&mut parts, &hoop, thick, 6);
    }
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let stave: Vec<Vec3> = (0..=10).map(|j| on(j as f32 / 10.0 * 0.98, a)).collect();
        super::set::bar(&mut parts, &stave, 0.013, 5);
    }
    parts.egg(Vec3::splat(0.06), on(1.0, 0.0), Quat::IDENTITY);
    // The hinge, and the eye the chain is made fast to.
    parts.stick(across * -0.24, across * 0.24, 0.035, 10);
    parts.ring(plan::rim() - plan::hinge(), across, 0.045, 0.012);
    parts
}

/// A chain that hangs down from its first link.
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
            parts.stick(pair[0], pair[1], 0.0065, 4);
        }
    }
    parts
}

/// The hook at its end, from the same origin: a swivel, and a bow as thick as a thumb.
fn hook() -> Parts {
    let mut parts = Parts::new();
    let end = -(CHAIN - 0.05);
    let at = |x: f32, y: f32| Vec3::new(x, end + y, 0.0);
    parts.cone(at(0.0, 0.03), at(0.0, -0.05), 0.026, 0.034, 14);
    parts.egg(Vec3::splat(0.030), at(0.0, 0.035), Quat::IDENTITY);
    let curl = [
        (0.0, -0.04),
        (0.005, -0.10),
        (0.075, -0.17),
        (0.055, -0.26),
        (-0.02, -0.285),
        (-0.085, -0.225),
        (-0.095, -0.155),
    ]
    .map(|(x, y)| at(x, y));
    parts.bent(&curl, 0.019, 12);
    parts.egg(Vec3::splat(0.026), at(-0.095, -0.150), Quat::IDENTITY);
    parts
}
