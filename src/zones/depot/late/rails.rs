//! What the last tram runs on: the rails of the yard leave the ground, wind round one another as they
//! climb, and take the paving along. Round them turns a funnel of neon, and where they end, far out
//! over the hill, a spiral. Nothing of it is quick: it comes up within [`super::state::BENDS`] and then
//! goes on turning.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::{HALF_GAUGE, HALF_L, TRACKS, WALL_T};
use super::Kit;
use super::state::ease;
use crate::assets::uv;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::neon::{Neon, Shape, Turns};
use crate::sea::COMMON_WGSL;
use crate::shared::Shared;

/// How many pieces each track has, and how long each is.
const PIECES: usize = 96;
const PIECE: f32 = 1.5;
/// Sleepers to a piece.
const TIES: usize = 2;
/// How steeply they climb in the end, and how far to the left, in radians.
const CLIMB: f32 = 0.44;
const LEFT: f32 = 0.15;
/// How far a track leans out of that way as it winds round the other, and after how many metres it has
/// gone round once.
const LEANS: f32 = 0.62;
const ROUND: f32 = 46.0;
/// How many pieces of the yard come along.
const PAVING: usize = 700;
/// How wide the hole in the evening is, in metres to either side.
const HOLE: f32 = 36.0;

/// The light of the neon on the ground before the doors and in them: where it comes from, its colour,
/// how bright it is and how far it goes.
pub const FALLS_IN: (Vec3, (u32, f32, f32)) = (Vec3::new(-4.4, 6.5, -25.5), (0xb070ff, 12.0, 26.0));

/// The rails outside, which can bend.
pub struct Rails {
    rails: NodeId,
    ties: NodeId,
    /// The paving that hangs in the air round them.
    paving: NodeId,
    /// The middle between the two tracks, from piece to piece.
    path: [Vec3; PIECES + 1],
    /// The ground they came out of.
    scar: NodeId,
    /// How far they were bent when they were last drawn.
    bent: Shared<Option<f32>>,
}

/// The part of the bend in which they rise, and the point of it at which they begin to wind.
const RISEN: f32 = 0.6;
const WINDS_AT: f32 = 0.2;
/// How long the wave is that winds them, in metres.
const WAVE: f32 = 20.0;

/// One piece of track `track`, `s` pieces out, bent by `k`: its middle and how it is turned.
/// `from` is where the last one ended, and the end of this one is returned as well.
fn piece(track: usize, s: usize, k: f32, from: Vec3) -> (Vec3, Quat, Vec3) {
    let out = (s as f32 + 0.5) * PIECE;
    // Two screws, half a turn apart, so that each goes through the gaps of the other.
    let side = if track == 0 { 1.0 } else { -1.0 };
    let (sin, cos) = ((out - 9.0) / ROUND * TAU).sin_cos();
    // They rise first, and then the winding runs out along them: if they wound everywhere at once,
    // they would have to go through each other on the way.
    let up = ease(k / RISEN);
    let front = (k - WINDS_AT) / (1.0 - WINDS_AT) * (PIECES as f32 * PIECE + WAVE);
    let winds = side * LEANS * ease((out - 9.0) / 22.0) * ease((front - out) / WAVE);
    let pitch = up * CLIMB * ease(out / 30.0) + 0.9 * winds * sin;
    let yaw = up * LEFT * ease((out - 6.0) / 40.0) + winds * cos;
    let roll = 1.2 * winds * cos;
    let turn =
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
    let along = turn * Vec3::NEG_Z * PIECE;
    (from + along * 0.5, turn, from + along)
}

/// Where track `track` begins, at the wall.
fn start(track: usize) -> Vec3 {
    Vec3::new(TRACKS[track], 0.034, -HALF_L - WALL_T)
}

/// The middle between the two tracks `out` metres out, when they are where they lead to.
fn middle(out: f32) -> Vec3 {
    let pieces = ((out / PIECE).round() as usize).min(PIECES);
    let end = |track: usize| (0..pieces).fold(start(track), |end, s| piece(track, s, 1.0, end).2);
    (end(0) + end(1)) * 0.5
}

/// The neon: a funnel that the rails run through, with the thin end where they come out of the ground,
/// and the spiral they lead to. It is dark.
pub fn neon(scene: &mut Scene) -> (Neon, [NodeId; 2]) {
    let mut neon = Neon::default();
    let mut hang = |shape: &Shape, thick: f32, at: Vec3, along: Vec3, seconds: f32| {
        let place = Transform {
            rotation: Quat::from_rotation_arc(Vec3::Z, along.normalize_or(Vec3::Z)),
            ..Transform::from_translation(at)
        };
        let turns = Turns {
            round: Vec3::Z,
            seconds,
        };
        let node = neon.hang(scene, shape, thick, place, turns);
        scene.set_visible(node, false);
        node
    };
    let (near, far) = (middle(34.0), middle(PIECES as f32 * PIECE));
    let (along, long) = ((near - far).normalize_or(Vec3::Z), near.distance(far));
    // Its own +Z looks back at the shed, and its middle is where the rails end: it grows out of there.
    let mut funnel = Shape::default();
    let wide = |k: f32| 7.5 + 9.0 * k * k;
    const STRANDS: u32 = 6;
    const STEPS: u32 = 96;
    for strand in 0..STRANDS {
        let points: Vec<Vec3> = (0..=STEPS)
            .map(|i| {
                let k = i as f32 / STEPS as f32;
                let turn = (strand as f32 / STRANDS as f32 + 1.6 * k) * TAU;
                (Vec2::from_angle(turn) * wide(k)).extend(long * (1.0 - k))
            })
            .collect();
        let hue = 0.62 + 0.10 * (strand % 2) as f32;
        funnel.tube(&points, hue, hue + 0.55);
    }
    const RINGS: u32 = 11;
    for ring in 0..RINGS {
        let k = ring as f32 / (RINGS - 1) as f32;
        let points: Vec<Vec3> = (0..=36_u32)
            .map(|i| {
                let turn = Vec2::from_angle(i as f32 / 36.0 * TAU);
                (turn * wide(k)).extend(long * (1.0 - k))
            })
            .collect();
        funnel.tube(&points, 0.68 + 0.5 * k, 0.78 + 0.5 * k);
    }
    let funnel = hang(&funnel, 0.19, far, along, 48.0);
    let spiral = Shape::spiral(19.0, 5, 1.8, 12.0, 0.55);
    let spiral = hang(&spiral, 0.42, far - along * 4.0, along, -40.0);
    (neon, [funnel, spiral])
}

/// A hole in the evening, behind the spiral: in it is the night the tram goes into, with its stars as
/// far off as stars are. Uniform 0 = (how far it is open, seconds).
const NIGHT_WGSL: &str = r#"
fn stars(p: vec2<f32>, size: f32) -> f32 {
    let i = floor(p);
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    let bright = hash21(i + 9.7);
    return smoothstep(size * (0.45 + 0.55 * bright), 0.0, r) * pow(bright, 6.0);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let open = model.custom[0].x;
    let time = model.custom[0].y;
    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let a = atan2(p.y, p.x);
    // Its edge is torn, and wanders.
    let torn = noise2(vec2<f32>(cos(a), sin(a)) * 2.4 + time * 0.03) * 0.16 + noise2(vec2<f32>(cos(a), sin(a)) * 7.0 - time * 0.04) * 0.06;
    let edge = open * (1.0 - torn);
    let inside = smoothstep(edge, edge - 0.10 * open - 0.001, r);
    // One looks through it, not at it: what is there goes by the way one looks.
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let q = dir.xy / max(-dir.z, 0.05);
    var night = mix(vec3<f32>(0.013, 0.005, 0.030), vec3<f32>(0.0015, 0.0020, 0.009), smoothstep(1.0, 0.1, r));
    let dust = noise2(q * 6.0 + 3.0) * 0.6 + noise2(q * 17.0) * 0.4;
    night += vec3<f32>(0.020, 0.008, 0.034) * smoothstep(0.40, 0.85, dust);
    night += vec3<f32>(0.9, 0.85, 1.0) * (stars(q * 46.0, 0.10) * 1.5 + stars(q * 95.0 + 31.0, 0.14) * 0.6);
    // The last of the light catches in the torn edge.
    let rim = smoothstep(edge - 0.13 * open, edge - 0.02 * open, r);
    night += vec3<f32>(0.46, 0.10, 0.26) * rim * rim * rim;
    return vec4<f32>(night, inside);
}
"#;

/// Hangs that hole. It is shut.
pub fn night(scene: &mut Scene) -> NodeId {
    let out = PIECES as f32 * PIECE;
    let (far, before) = (middle(out), middle(out * 0.4));
    let back = (before - far).normalize_or(Vec3::Z);
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{NIGHT_WGSL}"))
        .transparent()
        .with_double_sided(true);
    let mut pane = Parts::new();
    pane.sheet(1, 1, |u, v| {
        let at = Vec3::new(2.0 * u - 1.0, 2.0 * v - 1.0, 0.0) * HOLE;
        (at, [u, v])
    });
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(pane.mesh()), shader)
            .with_name("late-night")
            .with_position(far - back * 9.0)
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, back))
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    );
    scene.set_visible(node, false);
    node
}

/// The shade over the yard ends at a line 25 metres out. In 1988 no weeds hide that, so from there on
/// this one goes on under the trees and thins out over the setts.
const SHADE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let crowns = noise2(p * vec2<f32>(0.22, 0.10)) * 0.65 + noise2(p * vec2<f32>(0.75, 0.30) + 7.0) * 0.35;
    let thin = smoothstep(0.38, 1.0, in.uv.y * 1.35 - 0.55 * crowns * in.uv.y);
    return vec4<f32>(0.004, 0.003, 0.004, 0.95 * smoothstep(0.0, 0.14, in.uv.y) * (1.0 - thin) * (1.0 - 0.35 * crowns * in.uv.y));
}
"#;

/// Lays that shade.
pub fn shade(scene: &mut Scene) -> NodeId {
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHADE_WGSL}")).transparent();
    let near = -HALF_L - WALL_T - 17.0;
    let mut sheet = Parts::new();
    sheet.sheet(1, 1, |u, v| {
        (Vec3::new(120.0 * u - 60.0, 0.03, near - 44.0 * v), [u, v])
    });
    scene.add(
        Mesh::from_shader(Geometry::custom(sheet.mesh()), shader)
            .with_name("late-shade")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    )
}

/// How large the spiral and the funnel are, `0.0..=1.0`.
pub fn grow(scene: &mut Scene, tubes: [NodeId; 2], [funnel, spiral]: [f32; 2]) {
    for (node, k) in tubes.into_iter().zip([funnel, spiral]) {
        scene.set_visible(node, k > 0.0);
        if let Some(place) = scene.transform_mut(node) {
            place.scale = Vec3::splat(k.max(1e-3));
        }
    }
}

/// Opens it by `k`, `0.0..=1.0`, at `time`.
pub fn open(scene: &mut Scene, night: NodeId, k: f32, time: f32) {
    if let Some(shader) = scene.shader_mut(night) {
        shader.uniforms[0] = [k, time, 0.0, 0.0];
    }
}

/// A piece of the yard as it broke out of it: setts above, ragged below, a metre across.
fn slab() -> Parts {
    let mut slab = Parts::new();
    const CORNERS: u32 = 9;
    let edge = |i: u32, k: f32, salt: i32| {
        let i = i % CORNERS;
        let turn = i as f32 / CORNERS as f32 * TAU;
        let r = 0.5 * k * (0.78 + 0.30 * hash(i as i32, salt));
        Vec3::new(turn.sin() * r, 0.0, turn.cos() * r)
    };
    let rows = [
        (0.02, 0.0, 5),
        (1.0, 0.0, 5),
        (0.96, -0.13, 5),
        (0.62, -0.24, 6),
        (0.02, -0.33, 6),
    ];
    for pair in rows.windows(2) {
        slab.sheet(CORNERS, 1, |u, v| {
            let i = (u * CORNERS as f32).round() as u32;
            let (k, y, salt) = pair[usize::from(v > 0.5)];
            let at = edge(i, k, salt) + Vec3::Y * y;
            // The setts run over the edge.
            (at, [at.x + at.y * 0.7, at.z + at.y * 0.7])
        });
    }
    slab
}

/// Where piece `index` of the paving is `t` seconds after the car let go.
fn paving(index: usize, t: f32, path: &[Vec3; PIECES + 1]) -> Mat4 {
    let own = |salt: i32| hash(index as i32, salt);
    // It lay somewhere in the yard, and rises when the rails beside it have.
    let out = 3.0 + 46.0 * own(1);
    let home = Vec3::new((own(2) - 0.5) * 13.0, -0.03, -HALF_L - WALL_T - out);
    let up = ease((t - 0.8 - out * 0.07 - 1.2 * own(3)) / (5.0 + 3.0 * own(4)));
    // Then it goes round the way of the rails, slowly, some of it near and some far off.
    let along = 10.0 + 118.0 * own(5).powf(1.3);
    let at = along / PIECE;
    let i = (at as usize).min(PIECES - 1);
    let middle = path[i].lerp(path[i + 1], at - i as f32);
    let forth = (path[i + 1] - path[i]).normalize_or(Vec3::NEG_Z);
    let (right, over) = (forth.cross(Vec3::Y).normalize_or(Vec3::X), Vec3::Y);
    let far = 4.6 + 6.5 * own(6) * own(6) + 0.02 * along;
    let turn = own(7) * TAU + t * (0.05 + 0.05 * own(8));
    let round = middle + right * (turn.cos() * far) + over * (turn.sin() * far);
    // Nothing goes back into the ground.
    let round = round.with_y(round.y.max(0.9 + 1.5 * own(9)));
    let bob = 0.12 * (t * (0.3 + 0.3 * own(10)) + own(11) * TAU).sin();
    let place = home.lerp(round, up) + Vec3::Y * (bob + 1.6 * (up * TAU * 0.5).sin()) * up;
    let axis = Vec3::new(own(12) - 0.5, 0.35, own(13) - 0.5).normalize_or(Vec3::Y);
    let lean = Quat::from_axis_angle(axis, up * (own(14) * 2.4 + t * 0.07 * (own(15) - 0.3)));
    // Single setts, and whole pieces with a dozen of them.
    let size = 0.20 + 0.75 * own(16).powi(4);
    Mat4::from_scale_rotation_translation(Vec3::splat(size), lean, place)
}

impl Rails {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let z0 = -HALF_L - WALL_T;
        let mut rail = Parts::new();
        // A grooved rail as streets have them: head, web and foot.
        let long = PIECE * 1.02;
        for side in [-1.0_f32, 1.0] {
            let x = side * HALF_GAUGE;
            rail.cuboid(
                Vec3::new(0.062, 0.036, long),
                Vec3::new(x, -0.018, 0.0),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.016, 0.09, long),
                Vec3::new(x, -0.080, 0.0),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.13, 0.016, long),
                Vec3::new(x, -0.132, 0.0),
                Quat::IDENTITY,
            );
        }
        let mut tie = Parts::new();
        let beam = uv::rounded_box_m(Vec3::new(2.15, 0.13, 0.23), 0.012, 1);
        tie.add(&beam, Mat4::from_translation(Vec3::Y * -0.205));
        for side in [-1.0_f32, 1.0] {
            tie.cuboid(
                Vec3::new(0.24, 0.022, 0.15),
                Vec3::new(side * HALF_GAUGE, -0.134, 0.0),
                Quat::IDENTITY,
            );
        }
        let many = |scene: &mut Scene, part: Parts, look, count: usize, name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, count)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false)
                .with_frustum_culled(false);
            scene.add_instanced_mesh(mesh)
        };
        let rails = many(scene, rail, kit.rail, TRACKS.len() * PIECES, "late-rails");
        let ties = many(
            scene,
            tie,
            kit.timber,
            TRACKS.len() * PIECES * TIES,
            "late-ties",
        );
        // Setts closed over the place where they lay, with the yard's own texture.
        let mut scar = Parts::new();
        for x in TRACKS {
            let (near, far, half) = (z0 + 0.02, -70.0, HALF_GAUGE + 0.12);
            scar.sheet(1, 1, |u, v| {
                let at = Vec3::new(x + half * (2.0 * u - 1.0), 0.022, near + (far - near) * v);
                (at, [at.x, at.z])
            });
        }
        let scar = scar.spawn(
            scene,
            kit.setts,
            "late-scar",
            Pose3::new(Vec3::ZERO, Quat::IDENTITY),
        );
        // They hang in the shade of the hill, where nothing but the sky lights them.
        let mut pale = kit.setts;
        pale.color = pale.color.map(|k| k * 1.7);
        let paving = many(scene, slab(), pale, PAVING, "late-paving");
        Self {
            rails,
            ties,
            paving,
            path: std::array::from_fn(|s| middle(s as f32 * PIECE)),
            scar,
            bent: Shared::new(None),
        }
    }

    /// Its meshes, which are there while the rails have left the ground.
    pub fn nodes(&self) -> [NodeId; 4] {
        [self.rails, self.ties, self.paving, self.scar]
    }

    /// Draws them bent by `k`, `0.0..=1.0`, `t` seconds after the car let go of them.
    pub fn draw(&self, scene: &mut Scene, k: f32, t: f32) {
        if k > 0.0
            && let Some(mesh) = scene.instanced_mesh_mut(self.paving)
        {
            mesh.refit_matrices(|index, matrix| *matrix = paving(index, t, &self.path));
        }
        if self.bent.borrow().is_some_and(|was| was == k) {
            return;
        }
        self.bent.replace(Some(k));
        for (node, each) in [(self.rails, 1), (self.ties, TIES)] {
            let Some(mesh) = scene.instanced_mesh_mut(node) else {
                continue;
            };
            let mut end = Vec3::ZERO;
            mesh.refit_matrices(|index, matrix| {
                let (nth, sub) = (index / each, index % each);
                let (track, s) = (nth / PIECES, nth % PIECES);
                if s == 0 && sub == 0 {
                    end = start(track);
                }
                let (middle, turn, next) = piece(track, s, k, end);
                let off = ((sub as f32 + 0.5) / each as f32 - 0.5) * PIECE;
                *matrix = Mat4::from_rotation_translation(turn, middle + turn * Vec3::Z * off);
                if sub + 1 == each {
                    end = next;
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middles of the pieces of both tracks, bent by `k`.
    fn tracks(k: f32) -> [Vec<Vec3>; 2] {
        [0, 1].map(|track| {
            let mut end = start(track);
            (0..PIECES)
                .map(|s| {
                    let (middle, _, next) = piece(track, s, k, end);
                    end = next;
                    middle
                })
                .collect()
        })
    }

    #[test]
    fn neither_track_runs_into_the_other_or_the_ground() {
        for step in 0..=60 {
            let [a, b] = tracks(step as f32 / 60.0);
            for (i, p) in a.iter().enumerate() {
                assert!(p.y > 0.0 && b[i].y > 0.0, "piece {i} at step {step}");
                // A track is as wide as a sleeper is long, and one may cross high over the other.
                let near = b.iter().map(|q| p.distance(*q)).fold(f32::MAX, f32::min);
                assert!(near > 2.3, "piece {i} at step {step}: {near}");
            }
        }
    }

    #[test]
    fn the_paving_lies_still_and_then_never_comes_down_again() {
        let path = std::array::from_fn(|s| middle(s as f32 * PIECE));
        for index in 0..PAVING {
            let at = |t: f32| paving(index, t, &path).w_axis.truncate();
            assert!((at(0.0).y + 0.03).abs() < 1e-3, "{index}: {}", at(0.0));
            for t in [20.0, 60.0, 200.0, 900.0] {
                assert!(at(t).y > 0.5, "{index} at {t}: {}", at(t));
                assert!(at(t).z < -HALF_L - WALL_T - 1.0, "{index} at {t}");
            }
        }
    }
}
