//! The loose boards over the gap in the sun deck. Each lies on the two edges and on nothing else:
//! it bends under whoever is on it, its ends come up, and when the weight goes it springs back,
//! knocks on the concrete and shakes the dust out.

mod festoon;

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::deck::{BOARDS_X, GAP, TOP};
use super::kit::{self, Batch, smooth};
use super::{Set, pipes};
use crate::zone::{Animator, Collider};

/// How many there are, how wide one is with the crack beside it, and how long and thick.
const COUNT: usize = 4;
const PITCH: f32 = 0.232;
const WIDE: f32 = 0.225;
const THICK: f32 = 0.038;
const LONG: f32 = GAP.1 - GAP.0 + 1.1;
/// Half of what lies free between the edges.
const SPAN: f32 = (GAP.1 - GAP.0) * 0.5;
/// The middle of the gap.
const MIDDLE: f32 = (GAP.0 + GAP.1) * 0.5;
/// Joints along each board.
const JOINTS: usize = 13;
/// How far a board goes down under somebody who stands still in the middle of it.
const GIVES: f32 = 0.11;
/// How each lies: a little aside, a little askew.
const SLIP: [f32; COUNT] = [0.05, -0.08, 0.10, 0.0];
const YAW: [f32; COUNT] = [0.012, -0.020, 0.006, 0.016];
/// And how it has warped, at rest: up in the middle by so much.
const CAMBER: [f32; COUNT] = [0.010, 0.018, 0.004, 0.014];

/// Where joint `j` is along a board.
fn joint(j: usize) -> f32 {
    (j as f32 / (JOINTS - 1) as f32 - 0.5) * LONG
}

/// The middle of board `k` on the edges.
fn rest(k: usize) -> Vec3 {
    Vec3::new(
        BOARDS_X + (k as f32 - 1.5) * PITCH,
        TOP + THICK * 0.5 + 0.001,
        MIDDLE + SLIP[k],
    )
}

/// The boards in the scene.
pub struct Boards {
    joints: Vec<NodeId>,
    dust: NodeId,
    shade: NodeId,
    /// The lamps over the edge of the deck, which feel every landing.
    festoon: festoon::Festoon,
}

/// Builds them.
pub fn build(set: &mut Set<'_, '_>) -> Boards {
    let joints: Vec<NodeId> = (0..COUNT * JOINTS)
        .map(|_| set.scene.add_group("board-joint", Transform::IDENTITY))
        .collect();
    let binds = (0..COUNT * JOINTS)
        .map(|n| Mat4::from_translation(-Vec3::new((n / JOINTS) as f32, 0.0, joint(n % JOINTS))))
        .collect();
    let skeleton = Skeleton::new(joints.clone(), binds);
    let (mut wood, mut iron) = (Batch::new(), Batch::new());
    for k in 0..COUNT {
        // Modelled side by side, a metre apart, so that a corner tells which board it is of.
        let side = Mat4::from_translation(Vec3::X * k as f32);
        wood.add(&plank(k), side);
        for end in [-1.0_f32, 1.0] {
            // The hoop-iron that stops the ends from splitting, and its nails.
            let at = Vec3::new(k as f32, 0.0, end * (LONG * 0.5 - 0.06));
            iron.cuboid(Vec3::new(0.228, THICK + 0.003, 0.028), at, Quat::IDENTITY);
            for x in [-0.07_f32, 0.06] {
                let top = at + Vec3::new(x, THICK * 0.5 + 0.0015, 0.0);
                iron.rod(top, top + Vec3::Y * 0.002, 0.006, 7);
            }
        }
    }
    for (batch, look, name) in [
        (wood, set.mats.plank, "loose-board"),
        (iron, set.mats.galv, "loose-board-iron"),
    ] {
        let mesh = pipes::whole(batch);
        let (mut bones, mut weights) = (Vec::new(), Vec::new());
        for v in &mesh.vertices {
            let board = v.pos[0].round().clamp(0.0, (COUNT - 1) as f32);
            let s = ((v.pos[2] / LONG + 0.5) * (JOINTS - 1) as f32).clamp(0.0, (JOINTS - 1) as f32);
            let from = (s as usize).min(JOINTS - 2);
            let base = board as u16 * JOINTS as u16 + from as u16;
            let w = smooth(0.0, 1.0, s - from as f32);
            bones.push([base, base + 1, 0, 0]);
            weights.push([1.0 - w, w, 0.0, 0.0]);
        }
        set.scene.add_skinned_mesh(
            SkinnedMesh::new(mesh, bones, weights, skeleton.clone(), look)
                .with_name(name)
                .with_cast_shadow(name == "loose-board")
                .with_pickable(false),
        );
    }
    let dust = set.scene.add(
        Mesh::from_shader(
            Geometry::custom(puffs()),
            ShaderMaterial::from_fragment(DUST_WGSL)
                .transparent()
                .with_double_sided(true),
        )
        .with_name("board-dust")
        .with_cast_shadow(false),
    );
    set.probe_lit.push(dust);
    let shade = set.scene.add(
        Mesh::from_shader(
            Geometry::custom(shades()),
            ShaderMaterial::from_fragment(SHADE_WGSL).transparent(),
        )
        .with_name("board-shade")
        .with_cast_shadow(false),
    );
    set.colliders.push(Collider::cuboid(
        Vec3::new(BOARDS_X, TOP, MIDDLE),
        Vec3::new(PITCH * COUNT as f32, 2.0 * THICK, LONG),
    ));
    Boards {
        joints,
        dust,
        shade,
        festoon: festoon::build(set),
    }
}

/// A sawn board along Z with its edges taken off, cut up so that it can bend.
fn plank(k: usize) -> MeshData {
    const CELLS: usize = 36;
    let (w, t, e) = (WIDE * 0.5, THICK * 0.5, 0.004);
    let outline = [
        (w - e, -t),
        (w, -t + e),
        (w, t - e),
        (w - e, t),
        (-w + e, t),
        (-w, t - e),
        (-w, -t + e),
        (-w + e, -t),
    ];
    // Two boards fit across the picture: each gets the one or the other, from another place.
    let (u0, v0) = (0.37 * k as f32, WIDE * (k % 2) as f32);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        let normal = Vec3::new(b.1 - a.1, a.0 - b.0, 0.0).normalize_or(Vec3::Y);
        let base = mesh.vertices.len() as u16;
        for c in 0..=CELLS {
            let z = (c as f32 / CELLS as f32 - 0.5) * LONG;
            for p in [a, b] {
                // Their long edges are not quite straight.
                let x = p.0 + 0.0022 * (z * 2.3 + k as f32 * 1.9).sin();
                let across = if normal.y.abs() > 0.5 { p.0 } else { w + p.1 };
                mesh.vertices.push(Vertex::new(
                    [x, p.1, z],
                    normal.to_array(),
                    [z + u0, across + w + v0],
                ));
            }
        }
        for c in 0..CELLS as u16 {
            let j = base + c * 2;
            mesh.indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
        }
    }
    for end in [-1.0_f32, 1.0] {
        let base = mesh.vertices.len() as u16;
        for (x, y) in outline {
            mesh.vertices.push(Vertex::new(
                [x, y, end * LONG * 0.5],
                [0.0, 0.0, end],
                [y * 0.4, x + w + v0],
            ));
        }
        for i in 1..outline.len() as u16 - 1 {
            mesh.indices.extend([base, base + i, base + i + 1]);
        }
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// How far a beam on two edges goes down at `s` if somebody stands on it at `foot`, as a share of
/// what it does in the middle for one who stands there. Past the edges it goes up.
fn bend(s: f32, foot: f32) -> f32 {
    let l = 2.0 * SPAN;
    let foot = foot.clamp(-SPAN * 0.96, SPAN * 0.96);
    // From the nearer edge on the side of `s`.
    let within = |s: f32| {
        let (x, b) = if s < foot {
            (s + SPAN, SPAN - foot)
        } else {
            (SPAN - s, foot + SPAN)
        };
        8.0 * x * b * (l * l - b * b - x * x) / (l * l * l * l)
    };
    if s.abs() <= SPAN {
        within(s)
    } else {
        let edge = SPAN * s.signum();
        let slope = (within(edge * 0.98) - within(edge)) / (0.02 * SPAN);
        -slope * (s.abs() - SPAN)
    }
}

/// Where somebody is in relation to the boards.
#[derive(Clone, Copy)]
enum Feet {
    Elsewhere,
    /// On them, having walked so far since the last footfall.
    Down {
        walked: f32,
        left: bool,
    },
    /// Over them in the air, coming down this fast at most.
    Up {
        falls: f32,
    },
}

/// One board: how far it is bent and rolled, and how fast that changes.
#[derive(Clone, Copy, Default)]
struct Sprung {
    sag: f32,
    speed: f32,
    roll: f32,
    spin: f32,
    /// Where along it the weight is, or was last.
    foot: f32,
}

/// Moves them. `eye` is the index of the spot light the game keeps at the player's eye (their
/// torch), `her` whatever stirs the air along the deck.
pub fn animate(mut boards: Boards, eye: usize, her: [NodeId; 3]) -> Animator {
    let mut feet = Feet::Elsewhere;
    let mut sprung = [Sprung::default(); COUNT];
    let (mut last, mut before) = (0.0_f32, Vec3::ZERO);
    let mut was: Option<[Vec3; 3]> = None;
    // Seconds since each end last knocked on the concrete, and how hard.
    let mut puff = [(9.0_f32, 0.0_f32); 2];
    Box::new(move |scene: &mut Scene, time: f32| {
        let Some(at) = scene.spot_lights().get(eye).map(|l| {
            // The torch is held a little to the right of the eye, below and before it.
            let right = l.direction.cross(Vec3::Y).normalize_or(Vec3::X);
            l.position - l.direction * 0.10 - right * 0.18 - Vec3::Y * (1.62 - 0.16)
        }) else {
            return;
        };
        let dt = (time - last).clamp(0.0, 0.25);
        last = time;
        let moved = at - before;
        before = at;
        let along = at.z - MIDDLE;
        let aside = (at.x - BOARDS_X).abs();
        let here = aside < PITCH * 2.0 + 0.10
            && along.abs() < SPAN + 0.25
            && (-0.3..1.6).contains(&(at.y - TOP - 2.0 * THICK * 0.5));
        let high = at.y - TOP - THICK > 0.09;
        // What it gets: a knock, and whether there is weight on it.
        let mut knock = 0.0;
        let mut landed = 0.0;
        let mut side = 0.0;
        feet = match (here, high, feet) {
            (false, ..) => Feet::Elsewhere,
            (true, true, Feet::Up { falls }) => Feet::Up {
                falls: falls.max(-moved.y / dt.max(0.004)).min(7.0),
            },
            (true, true, Feet::Down { .. }) => {
                // Pushing off presses it down once more.
                knock = 0.9;
                Feet::Up { falls: 0.0 }
            }
            (true, true, Feet::Elsewhere) => Feet::Up { falls: 0.0 },
            (true, false, Feet::Up { falls }) => {
                knock = 0.50 * falls.max(2.0);
                landed = (falls / 5.0).min(1.0);
                Feet::Down {
                    walked: 0.0,
                    left: false,
                }
            }
            (true, false, Feet::Elsewhere) => Feet::Down {
                walked: 0.4,
                left: false,
            },
            (true, false, Feet::Down { walked, left }) => {
                let walked = walked + moved.with_y(0.0).length();
                if walked > 0.62 {
                    knock = 0.42;
                    side = if left { 0.09 } else { -0.09 };
                    Feet::Down {
                        walked: 0.0,
                        left: !left,
                    }
                } else {
                    Feet::Down { walked, left }
                }
            }
        };
        let standing = matches!(feet, Feet::Down { .. });
        let mean = sprung.iter().map(|s| s.speed).sum::<f32>() / COUNT as f32;
        let steps = ((dt / 0.004).ceil() as usize).clamp(1, 64);
        let h = dt / steps as f32;
        for (k, board) in sprung.iter_mut().enumerate() {
            let across = at.x + side - rest(k).x;
            let share = (-(across / 0.16).powi(2)).exp();
            let full = (1.0 - (along / SPAN).powi(2)).clamp(0.0, 1.0);
            let load = if standing { GIVES * share } else { 0.0 };
            if standing && share > 0.05 {
                board.foot = along - SLIP[k];
            }
            // Those beside it are thrown up by what the edges pass on.
            board.speed += knock * (1.40 * share - 0.40) * (0.30 + 0.70 * full);
            board.spin += knock * (across / 0.10).clamp(-1.0, 1.0) * (0.12 + share) * 2.4;
            let lean = if standing {
                -(across * 0.9).clamp(-0.08, 0.08) * share
            } else {
                0.0
            };
            // With somebody on it a board swings slowly, without it quivers. The next one drags at
            // it.
            let stiff = 250.0 + 22.0 * k as f32 - if standing { 120.0 * share } else { 0.0 };
            for _ in 0..steps {
                board.speed += ((load - board.sag) * stiff - board.speed * 2.3
                    + (mean - board.speed) * 0.8)
                    * h;
                board.sag += board.speed * h;
                board.spin += ((lean - board.roll) * 480.0 - board.spin * 4.5) * h;
                board.roll += board.spin * h;
            }
            board.sag = board.sag.clamp(-0.12, 0.32);
            board.roll = board.roll.clamp(-0.20, 0.20);
        }
        let there = her.map(|n| {
            let node = scene.graph().node(n);
            node.map_or(Vec3::ZERO, |n| n.transform.position)
        });
        let came = was.replace(there).unwrap_or(there);
        let air: [festoon::Gust; 3] =
            std::array::from_fn(|k| (there[k], (there[k] - came[k]) / dt.max(0.004)));
        (boards.festoon).step(scene, dt, landed.max(knock * 0.20), &air);
        // Dust jumps where the ends come down: when the fastest of them passes its rest.
        for (k, (age, hard)) in puff.iter_mut().enumerate() {
            *age += dt;
            let end = if k == 0 { -1.0 } else { 1.0 };
            let lands = sprung
                .iter()
                .filter(|b| b.sag < 0.02 && b.speed < -0.22)
                .map(|b| -b.speed * (1.0 + 0.4 * end * b.foot / SPAN))
                .fold(0.0_f32, f32::max);
            // And where they are pressed down all at once.
            let lands = landed.max((lands * 0.9).min(1.0));
            if lands > 0.0 && *age > 0.25 {
                (*age, *hard) = (0.0, lands);
            }
        }
        if let Some(look) = scene.shader_mut(boards.dust) {
            look.uniforms[0] = [puff[0].0, puff[0].1, puff[1].0, puff[1].1];
        }
        let mut lifts = [[0.0_f32; COUNT]; 2];
        for (k, board) in sprung.iter().enumerate() {
            let turn = Quat::from_rotation_y(YAW[k]);
            let shape = |s: f32| {
                let crown = CAMBER[k] * (1.0 - (s / LONG * 2.0).powi(2));
                if board.sag >= 0.0 {
                    crown - board.sag * bend(s, board.foot)
                } else {
                    // Sprung up, it stands on its ends.
                    crown - board.sag * (s / LONG * PI).cos()
                }
            };
            for j in 0..JOINTS {
                let s = joint(j);
                let pitch = ((shape(s + 0.02) - shape(s - 0.02)) / 0.04).atan();
                // Held flat where it lies on the edges, free to roll between.
                let roll = board.roll * (0.22 + 0.78 * (s / LONG * PI).cos().max(0.0));
                let lift = roll.abs() * WIDE * 0.5 * smooth(SPAN * 0.7, SPAN, s.abs());
                if j == 0 || j == JOINTS - 1 {
                    lifts[usize::from(j > 0)][k] = shape(s) + lift;
                }
                if let Some(t) = scene.transform_mut(boards.joints[k * JOINTS + j]) {
                    t.position = rest(k) + turn * Vec3::new(0.0, shape(s) + lift, s);
                    t.rotation = turn * Quat::from_rotation_x(-pitch) * Quat::from_rotation_z(roll);
                }
            }
        }
        if let Some(look) = scene.shader_mut(boards.shade) {
            look.uniforms[..2].copy_from_slice(&lifts);
        }
    })
}

/// What of the deck the ends shade, a sheet each: the whole part of `u` says which, the rest how
/// far aside of the board's middle, and `v` how far past its end.
fn shades() -> MeshData {
    let mut batch = Batch::new();
    for n in 0..2 * COUNT {
        let (k, way) = (n % COUNT, if n < COUNT { -1.0_f32 } else { 1.0 });
        let mesh = kit::sheet(1, 1, |u, v| {
            let aside = (u - 0.5) * 0.62;
            let s = way * (SPAN + 0.02 + (LONG * 0.5 - SPAN + 0.26) * v);
            let at = rest(k) + Quat::from_rotation_y(YAW[k]) * Vec3::new(aside, 0.0, s);
            (
                at.with_y(TOP + 0.0025 + 0.0002 * k as f32),
                [n as f32 + 0.5 + aside, s.abs() - LONG * 0.5],
            )
        });
        batch.add(&super::shell::towards(mesh, Vec3::Y), Mat4::IDENTITY);
    }
    pipes::whole(batch)
}

/// Low sheets one behind the other along both edges of the gap, for the dust. The whole part of
/// `u` says which edge.
fn puffs() -> MeshData {
    let mut batch = Batch::new();
    for (k, end) in [-1.0_f32, 1.0].into_iter().enumerate() {
        for n in 0..5 {
            let z = MIDDLE + end * (SPAN + 0.10 + 0.13 * n as f32);
            let wide = 1.5;
            let point = |u: f32, v: f32| {
                let lean = end * 0.10 * v;
                (
                    Vec3::new(
                        BOARDS_X + (u - 0.5) * wide,
                        TOP + 0.004 + 0.34 * v,
                        z + lean,
                    ),
                    [k as f32 + u * 0.999, v + 2.0 * n as f32],
                )
            };
            batch.add(&kit::sheet(1, 1, point), Mat4::IDENTITY);
        }
    }
    pipes::whole(batch)
}

/// Uniforms 0 and 1: how high the back ends and the front ends are off the deck. The higher, the
/// further from under the board its shade lies, and the softer it is.
const SHADE_WGSL: &str = r#"
fn inside(x: f32, edge: f32, soft: f32) -> f32 {
    return smoothstep(-soft, soft, edge - x);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = u32(clamp(floor(in.uv.x), 0.0, 7.0));
    let lift = max(model.custom[n / 4u][n % 4u], 0.0);
    // The end is as high as that, the place where it leaves the edge not at all.
    let high = lift * clamp(1.0 + in.uv.y / 0.55, 0.0, 1.3);
    let soft = 0.030 + 0.40 * high;
    // The light comes over the edge from the hall: the shade goes to the wall and away from the gap.
    let x = fract(in.uv.x) - 0.5 + 0.45 * high;
    let dark = inside(abs(x), 0.1125, soft) * inside(in.uv.y, 0.75 * high, soft);
    let alpha = dark * (0.80 - 1.4 * min(high, 0.16));
    if (alpha < 0.004) { discard; }
    return vec4<f32>(vec3<f32>(0.012, 0.013, 0.014), alpha);
}
"#;

/// Uniform 0: for the edge at the back and the one in front, seconds since it was hit, how hard.
const DUST_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let edge = floor(in.uv.x);
    let hit = select(model.custom[0].xy, model.custom[0].zw, edge > 0.5);
    let age = hit.x;
    if (age > 2.4 || hit.y <= 0.0) { discard; }
    let sheet = floor(in.uv.y * 0.5);
    let v = in.uv.y - 2.0 * sheet;
    let x = (fract(in.uv.x) - 0.5) * 2.0;
    // Out and up fast, then it hangs.
    let grown = 1.0 - exp(-age * 5.0);
    let up = v / (0.12 + 0.88 * grown);
    let p = vec2<f32>(x * 2.6 + sheet * 3.7, v * 2.2 - age * 0.35);
    let cloud = noise2(p * 2.1 + 5.0) * 0.6 + noise2(p * 5.3 - age * 0.5) * 0.4;
    let body = smoothstep(0.30, 0.78, cloud + 0.30 * (1.0 - up)) * smoothstep(1.0, 0.35, up) * smoothstep(0.10, 0.55, v);
    let wide = smoothstep(1.0, 0.45, abs(x));
    let thin = exp(-age * 2.1) * hit.y;
    let alpha = body * wide * thin * 0.90;
    if (alpha < 0.004) { discard; }
    let light = relic_probe_light(in.world_pos, vec3<f32>(0.0, 1.0, 0.0));
    return vec4<f32>(vec3<f32>(1.25, 1.16, 1.00) * light, alpha);
}
"#;

#[cfg(test)]
mod check {
    use super::*;

    /// Between the edges it goes down, most under the foot's side, at them not at all, and past
    /// them up.
    #[test]
    fn a_board_bends_like_a_beam() {
        assert!((bend(0.0, 0.0) - 1.0).abs() < 1e-3, "{}", bend(0.0, 0.0));
        for foot in [-0.9_f32, -0.3, 0.0, 0.6] {
            for side in [-1.0_f32, 1.0] {
                assert!(bend(side * SPAN, foot).abs() < 1e-3);
                assert!(bend(side * LONG * 0.5, foot) < -0.02, "{foot}");
            }
            for k in -11..=11 {
                let down = bend(k as f32 * 0.1, foot);
                assert!((0.0..=1.001).contains(&down), "{down} at {k} for {foot}");
            }
        }
        assert!(bend(-0.4, -0.6) > bend(0.4, -0.6));
    }

    /// Somebody stands on them, jumps, lands and walks off: they bend, dip deep under the landing
    /// while their ends come up, and are back where they were soon after.
    #[test]
    fn they_give_and_spring_back() {
        let mut scene = Scene::new();
        let joints: Vec<NodeId> = (0..COUNT * JOINTS)
            .map(|_| scene.add_group("joint", Transform::IDENTITY))
            .collect();
        let [dust, shade] = ["dust", "shade"].map(|n| scene.add_group(n, Transform::IDENTITY));
        let eye = scene.add_spot_light(SpotLight::new(
            Vec3::ZERO,
            Vec3::NEG_Z,
            0xffffff,
            0.0,
            5.0,
            0.5,
        ));
        let own = joints.clone();
        let mut step = animate(
            Boards {
                joints,
                dust,
                shade,
                festoon: festoon::Festoon::default(),
            },
            eye,
            [dust; 3],
        );
        let mut time = 0.0_f32;
        let mut run = |scene: &mut Scene, seconds: f32, feet: &dyn Fn(f32) -> Vec3| {
            let began = time;
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            while time - began < seconds {
                time += 1.0 / 60.0;
                if let Some(l) = scene.spot_lights_mut().get_mut(eye) {
                    l.position = feet(time - began) + Vec3::new(0.18, 1.46, -0.1);
                }
                step(scene, time);
                let y = |j: usize| {
                    let node = own[JOINTS + j];
                    scene
                        .graph()
                        .node(node)
                        .map_or(0.0, |n| n.transform.position.y)
                        - rest(1).y
                };
                low = low.min(y(JOINTS / 2));
                high = high.max(y(JOINTS - 1));
            }
            (low, high)
        };
        let on = rest(1).with_y(TOP + 2.0 * THICK * 0.5);
        let stands = run(&mut scene, 2.0, &|_| on);
        assert!(stands.0 < -0.05, "{stands:?}");
        run(&mut scene, 0.6, &|t| {
            on + Vec3::Y * (5.4 * t - 9.0 * t * t).max(0.0)
        });
        let lands = run(&mut scene, 1.0, &|_| on);
        assert!(lands.0 < -0.17 && lands.1 > 0.08, "{lands:?}");
        run(&mut scene, 4.0, &|_| Vec3::ZERO);
        let after = run(&mut scene, 0.5, &|_| Vec3::ZERO);
        assert!(after.0.abs() < 0.03 && after.1.abs() < 0.01, "{after:?}");
    }
}
