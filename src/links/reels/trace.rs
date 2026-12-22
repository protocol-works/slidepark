//! What there is of a ride in the closed tubes at its ends: before it, a sign of what is coming,
//! and after it, something that came along.
//!
//! It lies on the wall as one more skin, whose shader leaves out what is not there, and a few small
//! things stand on it. All of it is out of sight of the bends where the scenes change.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::rail::Rail;
use super::look;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;
use crate::zone::{BuildCtx, BuildResult};

/// What is on the wall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::links) enum Trace {
    /// Sprocket holes, with light behind them.
    Holes,
    /// A red runner and a brass number.
    Runner,
    /// Grass that came through, and a tree of sponge.
    Grass,
    /// Light that falls in through a hole overhead, with dust in it.
    Shaft,
    /// A little of the sea, and a straw hat on it.
    Sea,
    /// Somebody's tray, and what was in the glass.
    Tray,
    /// A screw and some shavings.
    Screw,
    /// Soot, and the light of the bare lamp; a hat, and what is left of the film.
    Soot,
}

/// What a ride leaves in the closed tubes, for whoever joins it to its rooms ([`super::super::seam`]):
/// only then is it known how long they are.
#[derive(Clone, Copy, Debug)]
pub(in crate::links) struct Signs {
    /// Before the open part and after it.
    pub(super) traces: (Trace, Trace),
    /// Where the closed tubes end and start, in metres along the course.
    pub(in crate::links) closed: (f32, f32),
}

impl Signs {
    /// Lays them along `rail`, `before` and `after` being the lengths of tube that are free for it.
    pub(in crate::links) fn lay(
        &self,
        ctx: &mut BuildCtx<'_>,
        scene: &mut Scene,
        (rail, radius): (&Rail, f32),
        before: Option<(f32, f32)>,
        after: Option<(f32, f32)>,
    ) -> BuildResult<()> {
        for (span, trace) in [(before, self.traces.0), (after, self.traces.1)] {
            if let Some(span) = span.filter(|(from, to)| to - from > 2.0) {
                lay(scene, ctx, (rail, radius), span, trace, true)?;
            }
        }
        Ok(())
    }

    /// The trace in the tube that belongs to a room: the one it leaves by, or the one it comes by.
    pub(in crate::links) fn at(&self, leaving: bool) -> Trace {
        if leaving {
            self.traces.0
        } else {
            self.traces.1
        }
    }
}

impl Trace {
    /// Lays the least of it in the tube of a room, between the two distances along `path`: a first
    /// sign of the ride, or the last that is left of it.
    pub(in crate::links) fn lay_faint(
        self,
        ctx: &mut BuildCtx<'_>,
        scene: &mut Scene,
        (path, radius): (&[Vec3], f32),
        span: (f32, f32),
    ) -> BuildResult<Vec<NodeId>> {
        if span.1 - span.0 < 2.0 {
            return Ok(Vec::new());
        }
        let rail = Rail::from_curve(&CatmullRomCurve::new(path.to_vec()), 0.3);
        lay(scene, ctx, (&rail, radius), span, self, false)
    }
}

/// Points and directions in the tube: `s` metres along it, `turn` radians round from the floor to
/// the right, `far` from the middle.
struct Wall<'a> {
    rail: &'a Rail,
    /// How far from the middle the trace lies.
    skin: f32,
}

impl Wall<'_> {
    fn at(&self, s: f32, turn: f32, far: f32) -> Vec3 {
        let (_, right, up) = self.rail.level_frame(s);
        self.rail.position(s) + (right * turn.sin() - up * turn.cos()) * far
    }

    /// Axes at that place: along the ride, up from the wall, and round it.
    fn turned(&self, s: f32, turn: f32) -> Quat {
        let (ahead, ..) = self.rail.level_frame(s);
        let out = (self.rail.position(s) - self.at(s, turn, 1.0)).normalize_or(Vec3::Y);
        let ahead = ahead.reject_from_normalized(out).normalize_or(Vec3::X);
        Quat::from_mat3(&relic::glam::Mat3::from_cols(ahead, out, ahead.cross(out)))
    }
}

/// What a small thing is made of; the shader reads it from the texture coordinates.
#[derive(Clone, Copy)]
enum Made {
    Blade = 0,
    Sponge = 1,
    Silver = 2,
    Steel = 3,
    Shaving = 4,
    Felt = 5,
    Ribbon = 6,
}

/// Small things, collected in one mesh.
#[derive(Default)]
struct Things(Option<Parts>);

impl Things {
    fn put(&mut self, parts: Parts, made: Made, world: Mat4) {
        let mut mesh = parts.mesh();
        for v in &mut mesh.vertices {
            v.uv = [
                v.uv[0],
                made as u32 as f32 * 2.0 + v.uv[1].clamp(0.01, 0.99),
            ];
        }
        self.0.get_or_insert_with(Parts::new).add(&mesh, world);
    }
}

/// Lays `trace` on the wall of the tube of `radius` along `rail`, between two distances along it:
/// all of it, or only a sign.
fn lay(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    (rail, radius): (&Rail, f32),
    span: (f32, f32),
    trace: Trace,
    full: bool,
) -> BuildResult<Vec<NodeId>> {
    let wall = Wall {
        rail,
        skin: radius - 0.012,
    };
    let mut nodes = Vec::new();
    let picture = |scene: &mut Scene, ctx: &mut BuildCtx<'_>, file, kind| {
        look::picture(scene, ctx, file, kind)
    };
    let (first, second) = match trace {
        Trace::Runner => ("reel_runner.jpg", "reel_numbers.png"),
        _ => ("reel_flock_albedo.jpg", "reel_numbers.png"),
    };
    let first = picture(scene, ctx, first, TexKind::Color)?;
    let second = picture(scene, ctx, second, TexKind::Data)?;
    let look = look::loose(include_str!("trace.wgsl"))
        .with_uniform(
            4,
            [
                trace as u32 as f32,
                span.0,
                span.1,
                f32::from(u8::from(full)),
            ],
        )
        .with_texture(0, first)
        .with_texture(1, second)
        .transparent()
        .with_double_sided(true);
    let mut put = |scene: &mut Scene, mesh: MeshData, look: ShaderMaterial, name: &str| {
        nodes.push(
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), look)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_pickable(false),
            ),
        );
    };
    put(scene, skin(&wall, span), look, "tube-trace");

    let things = things(&wall, span, trace, full);
    if let Some(parts) = things.0 {
        let look = look::loose(include_str!("things.wgsl")).with_double_sided(true);
        put(scene, parts.mesh(), look, "tube-things");
    }
    if trace == Trace::Shaft {
        let look = look::loose(include_str!("shaft.wgsl"))
            .additive()
            .with_double_sided(true);
        put(scene, shaft(&wall, span), look, "light-shaft");
    }
    Ok(nodes)
}

/// The wall between the two distances, its texture coordinates in metres: along the tube, and round
/// it from the middle of the floor to the right.
fn skin(wall: &Wall<'_>, (from, to): (f32, f32)) -> MeshData {
    const ROUND: u16 = 40;
    let rows = ((to - from) / 0.25).ceil().max(1.0) as u16;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rows {
        let s = from + (to - from) * f32::from(i) / f32::from(rows);
        for k in 0..=ROUND {
            let turn = (f32::from(k) / f32::from(ROUND) - 0.5) * TAU;
            let at = wall.at(s, turn, wall.skin);
            let facing = (wall.rail.position(s) - at).normalize_or(Vec3::Y);
            mesh.vertices.push(Vertex::new(
                at.to_array(),
                facing.to_array(),
                [s, turn * wall.skin],
            ));
        }
    }
    let wide = ROUND + 1;
    for i in 0..rows {
        for k in 0..ROUND {
            let a = i * wide + k;
            mesh.indices
                .extend([a, a + 1, a + wide, a + 1, a + wide + 1, a + wide]);
        }
    }
    mesh
}

/// Where the light falls in, between the ends of a trace.
fn falls_in((from, to): (f32, f32)) -> f32 {
    from + (to - from) * 0.55
}

/// Two sheets across each other, from the hole overhead to the floor.
fn shaft(wall: &Wall<'_>, span: (f32, f32)) -> MeshData {
    let s = falls_in(span);
    let (top, foot) = (
        wall.at(s - 0.25, 2.75, wall.skin),
        wall.at(s + 0.35, -0.15, wall.skin),
    );
    let way = (foot - top).normalize_or(Vec3::NEG_Y);
    let side = way.any_orthonormal_vector();
    let other = way.cross(side);
    let mut parts = Parts::new();
    for k in 0..5 {
        let (sin, cos) = (k as f32 * TAU / 10.0).sin_cos();
        let across = side * cos + other * sin;
        parts.sheet(1, 8, |u, v| {
            let wide = 0.20 + 0.10 * v;
            (
                top.lerp(foot, v) + across * (u * 2.0 - 1.0) * wide,
                [u * 2.0 - 1.0, v],
            )
        });
    }
    parts.mesh()
}

fn things(wall: &Wall<'_>, (from, to): (f32, f32), trace: Trace, full: bool) -> Things {
    let mut all = Things::default();
    let mid = (from + to) * 0.5;
    let skin = wall.skin;
    match trace {
        Trace::Grass => grass(&mut all, wall, (from, to), full),
        Trace::Tray => {
            let place = |s: f32, turn: f32, far: f32, tilt: f32| {
                Mat4::from_rotation_translation(
                    wall.turned(s, turn) * Quat::from_rotation_x(tilt),
                    wall.at(s, turn, far),
                )
            };
            let mut tray = Parts::new();
            // The tray comes to rest first; only the glass rolls on.
            if full {
                tray.turned(
                    &[
                        (0.0, 0.0),
                        (0.17, 0.0),
                        (0.20, 0.018),
                        (0.193, 0.021),
                        (0.165, 0.007),
                        (0.0, 0.007),
                    ],
                    40,
                    Vec3::ZERO,
                    Quat::IDENTITY,
                );
                all.put(
                    tray,
                    Made::Silver,
                    place(mid - 0.6, 0.95, skin - 0.06, 0.10),
                );
            }
            let mut glass = Parts::new();
            glass.turned(
                &[
                    (0.03, 0.0),
                    (0.005, 0.006),
                    (0.004, 0.06),
                    (0.03, 0.085),
                    (0.034, 0.13),
                    (0.03, 0.128),
                ],
                18,
                Vec3::ZERO,
                Quat::from_rotation_x(1.45),
            );
            all.put(
                glass,
                Made::Silver,
                place(mid + 0.1, 0.62, skin - 0.035, 0.0),
            );
            // Playing cards would be too much; a cork is not.
            let mut cork = Parts::new();
            cork.rod(
                Vec3::new(-0.02, 0.0, 0.0),
                Vec3::new(0.02, 0.0, 0.005),
                0.011,
                12,
            );
            all.put(
                cork,
                Made::Shaving,
                place(mid + 0.45, -0.5, skin - 0.02, 0.0),
            );
        }
        Trace::Screw => {
            let world = Mat4::from_rotation_translation(
                wall.turned(mid, 1.25),
                wall.at(mid, 1.25, wall.skin + 0.02),
            );
            let mut head = Parts::new();
            // A countersunk head with a slot, half out of the wall.
            for side in [-1.0_f32, 1.0] {
                head.sheet(24, 4, |u, v| {
                    let turn = u * TAU * 0.5;
                    let r = 0.21 * v;
                    let (x, z) = (r * turn.cos(), side * (0.022 + r * turn.sin()));
                    let dome = 0.115 - 0.055 * v * v;
                    (Vec3::new(x, dome, z), [u, v])
                });
            }
            head.turned(
                &[(0.10, -0.10), (0.21, 0.055), (0.205, 0.066)],
                40,
                Vec3::ZERO,
                Quat::IDENTITY,
            );
            head.block(
                Vec3::new(0.40, 0.02, 0.05),
                0.004,
                Vec3::Y * 0.045,
                Quat::IDENTITY,
            );
            if full {
                all.put(head, Made::Steel, world);
            }
            // Shavings curl along the floor.
            for i in 0..22_u32 {
                let s = from + 0.8 + (to - from - 1.6) * hash1(i, 71);
                let turn = (hash1(i, 72) - 0.5) * 1.5;
                let turn = turn + turn.signum() * 0.18;
                let r = 0.02 + 0.02 * hash1(i, 73);
                let curl: Vec<Vec3> = (0..18)
                    .map(|k| {
                        let a = k as f32 * 0.55;
                        let r = r * (1.0 - 0.03 * k as f32);
                        Vec3::new(k as f32 * 0.006, r + r * a.sin(), r * a.cos())
                    })
                    .collect();
                let mut shaving = Parts::new();
                shaving.strap(&curl, Vec3::X, 0.022, 0.002);
                let spin = Quat::from_rotation_y(hash1(i, 74) * TAU);
                let world = Mat4::from_rotation_translation(
                    wall.turned(s, turn) * spin,
                    wall.at(s, turn, skin - 0.005),
                );
                all.put(shaving, Made::Shaving, world);
            }
        }
        Trace::Sea if full => {
            // It rides on the water and has turned a little on its way.
            let turn = Quat::from_rotation_y(0.8) * Quat::from_rotation_x(0.10);
            let place = Mat4::from_rotation_translation(
                wall.turned(mid + 0.4, 0.42) * turn,
                wall.at(mid + 0.4, 0.42, skin - 0.012),
            );
            hat(&mut all, BOATER, Made::Shaving, place);
        }
        Trace::Soot if full => {
            let turn = Quat::from_rotation_y(-0.6) * Quat::from_rotation_z(0.22);
            let place = Mat4::from_rotation_translation(
                wall.turned(mid, 0.72) * turn,
                wall.at(mid, 0.72, skin - 0.030),
            );
            hat(&mut all, BOWLER, Made::Felt, place);
            // Curls of film that came along with the draught.
            for i in 0..9_u32 {
                let s = from + 1.0 + (to - from - 2.0) * hash1(i, 171);
                let turn = (hash1(i, 172) - 0.5) * 2.0;
                let r = 0.045 + 0.035 * hash1(i, 173);
                let round = 2.6 + 2.6 * hash1(i, 174);
                let curl: Vec<Vec3> = (0..=16)
                    .map(|k| {
                        let a = k as f32 / 16.0 * round;
                        Vec3::new(r * a.sin() * 1.4, r - r * a.cos(), 0.0)
                    })
                    .collect();
                let mut strip = Parts::new();
                strip.strap(&curl, Vec3::Z, 0.035, 0.0012);
                let spin = Quat::from_rotation_y(hash1(i, 175) * TAU);
                let world = Mat4::from_rotation_translation(
                    wall.turned(s, turn) * spin,
                    wall.at(s, turn, skin - 0.006),
                );
                all.put(strip, Made::Ribbon, world);
            }
        }
        _ => {}
    }
    all
}

/// A hat as it is turned on a lathe, and the height and radius of its ribbon.
type Turned = (&'static [(f32, f32)], (f32, f32));
const BOATER: Turned = (
    &[
        (0.0, 0.004),
        (0.16, 0.0),
        (0.162, 0.006),
        (0.098, 0.009),
        (0.095, 0.080),
        (0.088, 0.086),
        (0.0, 0.087),
    ],
    (0.014, 0.0975),
);
const BOWLER: Turned = (
    &[
        (0.0, 0.006),
        (0.105, 0.0),
        (0.142, 0.012),
        (0.146, 0.020),
        (0.138, 0.018),
        (0.102, 0.010),
        (0.098, 0.050),
        (0.088, 0.088),
        (0.062, 0.112),
        (0.030, 0.121),
        (0.0, 0.123),
    ],
    (0.013, 0.1015),
);

/// Somebody's hat, on its brim.
fn hat(all: &mut Things, (shape, (high, r)): Turned, made: Made, place: Mat4) {
    let mut felt = Parts::new();
    felt.turned(shape, 40, Vec3::ZERO, Quat::IDENTITY);
    all.put(felt, made, place);
    let mut ribbon = Parts::new();
    ribbon.turned(
        &[(r, high), (r + 0.0015, high + 0.003), (r, high + 0.026)],
        40,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    all.put(ribbon, Made::Ribbon, place);
}

/// Blades that lean in from both sides, more and more of them, and one tree on a wire.
fn grass(all: &mut Things, wall: &Wall<'_>, (from, to): (f32, f32), full: bool) {
    let mut blades = Parts::new();
    for i in 0..if full { 1500 } else { 500_u32 } {
        // In tufts, thicker towards the ride.
        let tuft = i / 14;
        let s = from + (to - from) * hash1(tuft, 81).sqrt() + 0.16 * (hash1(i, 82) - 0.5);
        let side = if tuft % 2 == 0 { 1.0 } else { -1.0 };
        let turn = side * (0.62 + 0.75 * hash1(tuft, 83)) + 0.10 * (hash1(i, 84) - 0.5);
        let root = wall.at(s, turn, wall.skin + 0.01);
        let out = (wall.rail.position(s) - root).normalize_or(Vec3::Y);
        let (ahead, ..) = wall.rail.level_frame(s);
        let long = 0.09 + 0.15 * hash1(i, 85);
        let lean = out * 0.7
            + Vec3::Y * 0.75
            + ahead * (hash1(i, 86) - 0.5) * 0.9
            + out.cross(ahead) * (hash1(i, 87) - 0.5) * 0.5;
        let tip = root + lean.normalize_or(Vec3::Y) * long;
        let bend = (root + tip) * 0.5 + Vec3::Y * long * 0.12;
        let wide = ahead * (0.004 + 0.003 * hash1(i, 88));
        blades.sheet(1, 3, |u, v| {
            let at = root.lerp(bend, v).lerp(bend.lerp(tip, v), v);
            (at + wide * (u * 2.0 - 1.0) * (1.0 - v), [hash1(i, 89), v])
        });
    }
    all.put(blades, Made::Blade, Mat4::IDENTITY);
    if !full {
        return;
    }
    let s = from + (to - from) * 0.66;
    let root = wall.at(s, 0.95, wall.skin);
    let mut wire = Parts::new();
    let top = root + Vec3::Y * 0.42;
    wire.rod(root, top, 0.012, 10);
    all.put(wire, Made::Steel, Mat4::IDENTITY);
    let mut crown = Parts::new();
    for i in 0..9_u32 {
        let off = Vec3::new(hash1(i, 91) - 0.5, hash1(i, 92) - 0.35, hash1(i, 93) - 0.5);
        crown.egg(
            Vec3::splat(0.075 + 0.035 * hash1(i, 94)),
            top + off * Vec3::new(0.20, 0.22, 0.20),
            Quat::IDENTITY,
        );
    }
    all.put(crown, Made::Sponge, Mat4::IDENTITY);
}
