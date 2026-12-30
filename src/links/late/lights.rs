//! The visions of the ride (`crate::vision`, `crate::neon`), built of iron and glass like the roof of a
//! station: a funnel as large as a gasworks and a cobweb with drops on it stand beside the line in the
//! dark and turn, and then the tram goes through a tunnel of glass petals. Never more than that at once,
//! and by the time the car begins to repeat itself all of it is behind.
//!
//! They light what is near them: each has lamps that go round with it, so that their colours wander over
//! the seats, the clothes, the water and the cloud. The more of the view something fills, the slower it
//! turns, and what is next to each other turns opposite ways, so that nobody feels turned themself.
//!
//! And there is the hoop that each pull of the bell cord sends down the car.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::ops::Range;

use relic::prelude::*;

use super::line::{along, heading};
use super::rings::Rings;
use super::sky::Now;
use super::train::Drawn;
use crate::assets::register;
use crate::links::meshkit::{Batch, smooth};
use crate::links::tram::car::{FLOOR, HALF_WIDTH, RISE, SILL, SPRING};
use crate::neon::{Neon, Shape, Turns};
use crate::vision::{Bloom, Stuff};
use crate::zone::{BuildCtx, BuildResult};

/// How far each of them is lit, second by second. Terminus begins with none.
const FUNNEL: [(f32, f32); 4] = [(66.5, 0.0), (71.0, 1.0), (76.5, 1.0), (79.5, 0.0)];
const WEB: [(f32, f32); 4] = [(68.0, 0.0), (72.0, 1.0), (76.5, 1.0), (79.5, 0.0)];
const TUNNEL: [(f32, f32); 4] = [(69.0, 0.0), (73.0, 1.0), (77.5, 1.0), (81.0, 0.0)];
/// All three together.
pub(super) const PETALS: [(f32, f32); 4] = [FUNNEL[0], FUNNEL[1], TUNNEL[2], TUNNEL[3]];

/// How large the tunnel is, and how many petals go round it: each is as large as a door, and has
/// a glazing of its own ([`leaf`]).
const ROUND: f32 = 8.6;
const LONG: f32 = 38.0;
const FOLDS: u32 = 10;
/// When the car is at the near end of it, and how fast it falls behind, metres a second.
const ENTERS: f32 = 71.2;
const FALLS_BEHIND: f32 = 3.3;

/// Something large beside the line.
struct Vision {
    lit: &'static [(f32, f32)],
    /// Seconds for once round, about the axis that points at the car.
    turns: f32,
    /// When it stands beside the car, and how fast it falls behind, metres a second.
    beside: f32,
    falls: f32,
    /// Metres to the right of the line, and over it.
    aside: f32,
    over: f32,
    /// How far its face is turned from looking straight across at the car towards who comes, radians.
    slant: f32,
}

const VISIONS: [Vision; 2] = [
    Vision {
        lit: &FUNNEL,
        turns: 96.0,
        beside: 81.0,
        falls: 4.2,
        aside: -40.0,
        over: 9.0,
        slant: 0.75,
    },
    Vision {
        lit: &WEB,
        turns: -84.0,
        beside: 80.0,
        falls: 3.4,
        aside: 27.0,
        over: 5.0,
        slant: 0.65,
    },
];

/// One of them: its neon, what is hung there, and its lamps by their numbers in the scene.
struct Hung {
    neon: Neon,
    node: NodeId,
    lamps: Range<usize>,
}

/// All of it.
pub(super) struct Lights {
    /// Those of [`VISIONS`], and the tunnel.
    beside: [Hung; 2],
    tunnel: Hung,
    /// The hoops of the bell cord: three, each once ahead and once behind.
    cord: Neon,
    hoops: Vec<[NodeId; 2]>,
}

/// The hoop of the bell cord: over the ceiling from sill to sill, and under the seats and across the
/// floor, as the car is inside.
fn hoop(hue: f32) -> Shape {
    let mut round = Vec::new();
    const STEPS: u32 = 28;
    let wide = HALF_WIDTH - 0.05;
    for k in 0..=STEPS {
        let a = PI * k as f32 / STEPS as f32;
        round.push(Vec3::new(
            -wide * a.cos(),
            SPRING + (RISE - 0.06) * a.sin(),
            0.0,
        ));
    }
    let seat = FLOOR + 0.475;
    let edge = HALF_WIDTH - 0.40;
    for (x, y) in [
        (wide, SILL),
        (wide, seat),
        (edge, seat),
        (edge, FLOOR + 0.03),
        (-edge, FLOOR + 0.03),
        (-edge, seat),
        (-wide, seat),
        (-wide, SILL),
        (-wide, SPRING),
    ] {
        round.push(Vec3::new(x, y, 0.0));
    }
    let mut shape = Shape::default();
    shape.tube(&round, hue, hue + 0.12);
    shape
}

/// A cobweb of iron rope, `radius` metres to the ends of its spokes, in the plane of X and Y: the neon on
/// it, the rope, and where the drops hang.
fn cobweb(radius: f32, spokes: u32, rounds: u32) -> (Shape, Batch, Vec<Mat4>) {
    let (mut neon, mut rope, mut drops) = (Shape::default(), Batch::new(), Vec::new());
    // No spider is exact.
    let angle = |s: u32| {
        let k = s % spokes;
        (k as f32 + 0.22 * (k as f32 * 2.4).sin()) / spokes as f32 * TAU
    };
    let reach = |s: u32| radius * (0.9 + 0.1 * ((s % spokes) as f32 * 1.7).cos());
    let on = |s: u32, k: f32| Vec2::from_angle(angle(s)).extend(0.0) * reach(s) * k;
    let over = Vec3::Z * 0.16;
    for s in 0..spokes {
        rope.rod(on(s, 0.0), on(s, 1.0), 0.09, 7);
    }
    let steps = rounds * spokes;
    let out = |step: u32| 0.95 - 0.86 * step as f32 / steps as f32;
    for step in 0..steps {
        let (a, b) = (on(step, out(step)), on(step + 1, out(step + 1)));
        let sag = |k: f32| a.lerp(b, k) * (1.0 - 0.36 * k * (1.0 - k));
        const PIECES: u32 = 5;
        let points: [Vec3; PIECES as usize + 1] =
            std::array::from_fn(|k| sag(k as f32 / PIECES as f32));
        for pair in points.windows(2) {
            rope.rod(pair[0], pair[1], 0.045, 6);
        }
        // From rose at the rim to blue in the middle.
        let hue = 0.62 + 0.45 * out(step);
        neon.tube(&points.map(|p| p + over), hue, hue);
        for (k, p) in points.iter().enumerate().take(PIECES as usize) {
            let wide = (0.12 + 0.02 * (step * 7 + k as u32 * 3).rem_euclid(5) as f32)
                * (0.55 + 0.45 * out(step))
                * if k == 0 { 1.7 } else { 1.0 };
            let hangs = Mat4::from_translation(*p + over * 0.4);
            drops.push(hangs * Mat4::from_scale(Vec3::splat(wide)));
        }
    }
    (neon, rope, drops)
}

/// The glass of a petal that is as large as a door: panes between ribs of lead, as a leaf has them, each
/// out of another pot, with streaks and bubbles in it.
fn leaf() -> Texture2D {
    const WIDE: u32 = 256;
    const HIGH: u32 = 512;
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let u = (x as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0;
            let v = (y as f32 + 0.5) / HIGH as f32;
            let aside = u.abs();
            // The ribs leave the middle one slanting, and bend on their way out.
            let rib = v * 9.0 - aside * 2.1 + aside * aside * 0.8;
            let (nth, within) = (rib.floor(), rib - rib.floor());
            // Every other field is parted once more half way out.
            let half = aside - 0.30 - 0.05 * (nth * 2.4).sin();
            let parted = (nth.rem_euclid(2.0) < 1.0) as u32 as f32;
            let lead = (within.min(1.0 - within) * 0.10)
                .min(aside * 0.85)
                .min(half.abs() + (1.0 - parted));
            let open = smooth(0.006, 0.020, lead);
            let pot = nth * 2.0
                + f32::from(u8::from(u > 0.0))
                + 31.0 * parted * smooth(-0.01, 0.01, half);
            let roll = |salt: f32| ((pot * 12.989 + salt).sin() * 43_758.547).fract().abs();
            let streak = (u * 9.0 + 2.2 * (v * 11.0 + pot).sin()).sin() * 0.5
                + (u * 23.0 + v * 6.0 + 1.7 * (v * 19.0).sin()).sin() * 0.3
                + (u * 51.0 - v * 13.0 + 1.3 * (v * 37.0 + pot).sin()).sin() * 0.2;
            let lamp = 0.40 + 0.60 * (-(u * u * 1.6 + (v - 0.45).powi(2) * 3.4)).exp();
            let speck = (x * 193 + y * 389 + (x * y) % 71) % 509;
            let bubble = if speck == 0 { 1.45 } else { 1.0 };
            // Subtle bevelled-glass catchlight right beside each lead rib.
            let bevel = smooth(0.016, 0.032, lead) * (1.0 - smooth(0.032, 0.068, lead)) * 0.24;
            let light =
                open * lamp * (0.50 + 0.50 * roll(1.0)) * (0.80 + 0.34 * streak) * bubble + bevel;
            // Thin glass lets the lamp behind it through, thick glass has its colour.
            let pale = 0.55 * roll(2.0);
            for k in 0..3 {
                let tint = 1.0 - (0.55 - pale * 0.4) * roll(3.0 + k as f32);
                let value = (light * tint + 0.010).clamp(0.0, 1.0).powf(1.0 / 2.2);
                texels.push((value * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

impl Lights {
    /// Hangs all of it, dark, along the way on which the car goes to `way`. The car's body is
    /// `body`.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        body: NodeId,
        way: Vec3,
    ) -> BuildResult<Self> {
        let stuff = Stuff::new(ctx, scene)?;
        let ahead = Quat::from_rotation_arc(Vec3::NEG_Z, way);
        let none = Transform::default().with_visible(false);
        let spins = |seconds: f32| Turns {
            round: Vec3::Z,
            seconds,
        };
        let face = |vision: &Vision| {
            let side = -vision.aside.signum();
            let turn = Quat::from_rotation_y(side * (FRAC_PI_2 - vision.slant * 0.6));
            none.with_rotation(ahead * turn)
        };
        let [funnel, web] = &VISIONS;
        let shine = |scene: &mut Scene, neon: &mut Neon, shape: &Shape, (n, bright, reach)| {
            let first = scene.point_lights().len();
            neon.shine(scene, shape, n, bright, reach);
            first..scene.point_lights().len()
        };

        let funnel = {
            let mut neon = Neon::default();
            let bloom = Bloom::funnel(20.0, 30.0, 20, 0.32, (0.50, 1.18));
            let look = (0.075, 1, 1.25);
            let (node, leading) = bloom.raise(
                scene,
                &mut neon,
                &stuff,
                look,
                face(funnel),
                spins(funnel.turns),
            );
            let lamps = shine(scene, &mut neon, &leading, (3, 520.0, 70.0));
            Hung { neon, node, lamps }
        };
        let web = {
            let mut neon = Neon::default();
            let (shape, rope, drops) = cobweb(19.0, 15, 8);
            let node = neon.hang(scene, &shape, 0.05, face(web), spins(web.turns));
            for mesh in rope.finish() {
                let mesh = Mesh::new(Geometry::custom(mesh), stuff.iron)
                    .with_name("late-web")
                    .with_cast_shadow(false)
                    .with_pickable(false);
                let mesh = scene.add(mesh);
                neon.dress(scene, mesh, 0.0);
            }
            let glass = StandardMaterial::new([0.75, 0.62, 1.0], 0.0, 0.08)
                .with_emissive(0.0)
                .with_clearcoat(1.0, 0.04);
            let mesh = InstancedMesh::from_matrices(SphereGeometry::new(1.0, 6), glass, drops)
                .with_name("late-web")
                .with_cast_shadow(false)
                .with_pickable(false);
            let mesh = scene.add_instanced_mesh(mesh);
            neon.dress(scene, mesh, 0.9);
            let lamps = shine(scene, &mut neon, &shape, (3, 260.0, 48.0));
            Hung { neon, node, lamps }
        };
        let tunnel = {
            let mut neon = Neon::default();
            let bloom = Bloom::tunnel(ROUND, LONG, FOLDS, 0.36, (0.08, 0.92));
            let glazed = register(scene, &leaf());
            let stuff = Stuff {
                glass: stuff.glass.with_emissive_map(glazed),
                ..stuff
            };
            let place = none.with_rotation(ahead);
            let (node, leading) = bloom.raise(
                scene,
                &mut neon,
                &stuff,
                (0.055, 1, 1.0),
                place,
                spins(-110.0),
            );
            let lamps = shine(scene, &mut neon, &leading, (8, 62.0, 19.0));
            Hung { neon, node, lamps }
        };

        // Lit from within: no lamp throws the shadow of their frames, which would be drawn anew in every
        // picture as they turn.
        let frames: Vec<NodeId> = (scene.instanced_meshes().iter())
            .filter(|row| row.mesh.name == "vision-iron")
            .map(|row| row.node)
            .collect();
        for frame in frames {
            if let Some(row) = scene.instanced_mesh_mut(frame) {
                row.cast_shadow = false;
            }
        }

        let mut cord = Neon::default();
        let hoops: Vec<[NodeId; 2]> = (0..3)
            .map(|k| {
                // The neon's own numbers for the colours of [`Rings`].
                let shape = hoop([0.36, 0.08, 0.78][k]);
                std::array::from_fn(|_| {
                    let still = Turns {
                        round: Vec3::Y,
                        seconds: f32::MAX,
                    };
                    let node = cord.hang(scene, &shape, 0.022, none, still);
                    scene.graph_mut().set_parent(node, Some(body));
                    node
                })
            })
            .collect();
        for node in (hoops.iter().flatten().copied()).chain([funnel.node, web.node, tunnel.node]) {
            // Light and nothing else: a tube that is still dim is not a black wire.
            if let Some(tubes) = scene.lines_mut(node) {
                tubes.blend_mode = BlendMode::Additive;
                tubes.depth_write = false;
            }
        }
        Ok(Self {
            beside: [funnel, web],
            tunnel,
            cord,
            hoops,
        })
    }

    /// The light that falls from them on the car whose body is at `body`: on its left side and on its
    /// right, linear.
    pub(super) fn thrown(&self, scene: &Scene, body: Mat4) -> [Vec3; 2] {
        let home = body.inverse();
        let mut sides = [Vec3::ZERO; 2];
        for hung in self.beside.iter().chain([&self.tunnel]) {
            for lamp in scene.point_lights().get(hung.lamps.clone()).unwrap_or(&[]) {
                if lamp.intensity <= 0.0 {
                    continue;
                }
                let at = home.transform_point3(lamp.position);
                let much = lamp.intensity / (1.0 + at.length_squared()) * 0.55;
                let right = smooth(-3.0, 3.0, at.x);
                sides[0] += Vec3::from(lamp.color) * (much * (1.0 - right));
                sides[1] += Vec3::from(lamp.color) * (much * right);
            }
        }
        sides
    }

    /// The brightest lamp of the funnel and of the web, for the cloud under them: where, how bright, and
    /// its colour.
    pub(super) fn on_the_cloud(&self, scene: &Scene) -> [(Vec3, f32, Vec3); 2] {
        std::array::from_fn(|k| {
            let lamps = scene.point_lights().get(self.beside[k].lamps.clone());
            let mut sum = (Vec3::ZERO, Vec3::ZERO, 0.0);
            for lamp in lamps.unwrap_or(&[]) {
                sum.0 += lamp.position;
                sum.1 += Vec3::from(lamp.color);
                sum.2 += lamp.intensity;
            }
            let n = lamps.map_or(1, <[PointLight]>::len).max(1) as f32;
            (sum.0 / n, sum.2 / n, sum.1 / n)
        })
    }

    /// Moves it on to where the car is `now`.
    pub(super) fn show(&mut self, scene: &mut Scene, now: &Now, drawn: &Drawn, rings: &Rings) {
        let ride = now.ride;
        let right = now.way.cross(Vec3::Y);
        let mut put = |hung: &mut Hung, lit: f32, from: f32, at: Vec3| {
            if let Some(transform) = scene.transform_mut(hung.node) {
                transform.position = at;
                transform.visible = (from..83.0).contains(&ride);
            }
            hung.neon.run(scene, now.time, lit);
        };
        for (vision, hung) in VISIONS.iter().zip(&mut self.beside) {
            let ahead = (vision.beside - ride) * vision.falls;
            let at = now.at + now.way * ahead + right * vision.aside + Vec3::Y * vision.over;
            put(hung, along(vision.lit, ride), vision.lit[0].0, at);
        }
        let at = now.at + now.way * tunnel(ride) + Vec3::Y * 1.7;
        put(&mut self.tunnel, along(&TUNNEL, ride), TUNNEL[0].0, at);

        self.cord.run(scene, now.time, 1.0);
        for (k, pair) in self.hoops.iter().enumerate() {
            // Each ring has the hoop of its own colour.
            let (far, much) = rings.hoop(k);
            for (node, sign) in pair.iter().zip([1.0_f32, -1.0]) {
                let (at, turn, there) = drawn.along(far * sign);
                let much = much * there;
                if let Some(transform) = scene.transform_mut(*node) {
                    transform.position = at;
                    transform.rotation = Quat::from_rotation_y(heading(turn));
                    transform.visible = much > 0.002;
                }
                if let Some(tubes) = scene.lines_mut(*node) {
                    tubes.emissive = 1.9 * much;
                }
            }
        }
    }
}

/// How far ahead of the car the middle of the tunnel is. It comes up faster from afar.
fn tunnel(ride: f32) -> f32 {
    let early = (ENTERS - 1.5 - ride).max(0.0);
    LONG * 0.5 - FALLS_BEHIND * (ride - ENTERS) + 2.2 * early * early
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A row of petals passes a window no more than once in two seconds, and what fills the view takes the
    /// better part of two minutes to go round.
    #[test]
    fn nothing_large_hurries() {
        let bloom = Bloom::tunnel(ROUND, LONG, FOLDS, 0.36, (0.0, 1.0));
        let rows: Vec<f32> = (bloom.places())
            .step_by(FOLDS as usize)
            .map(|(at, _)| at.w_axis.z)
            .collect();
        assert!(rows.len() >= 3);
        for pair in rows.windows(2) {
            assert!((pair[1] - pair[0]).abs() / FALLS_BEHIND > 1.95, "{rows:?}");
        }
        for vision in &VISIONS {
            assert!(vision.turns.abs() >= 60.0);
            assert!(vision.aside.abs() / vision.falls > 5.0, "it rushes by");
        }
    }

    /// Never more than three at once, and none when the car begins to repeat itself.
    #[test]
    fn they_are_gone_before_the_same_car_comes() {
        for tick in 0..1000 {
            let ride = tick as f32 * 0.1;
            let lit = [&FUNNEL, &WEB, &TUNNEL].map(|keys| along(keys, ride));
            let drawn = Drawn::at(ride, ride).count;
            assert!(drawn < 0.6 || lit.iter().all(|lit| *lit < 0.05), "{ride}");
        }
    }

    /// The car is clear of the glass all the way through.
    #[test]
    fn the_tunnel_is_wide_enough() {
        let inner = ROUND * (PI / FOLDS as f32).cos();
        assert!(inner - 1.7 > 4.0, "{inner}");
        assert!(tunnel(ENTERS) - LONG * 0.5 < 0.1 && tunnel(ENTERS - 6.0) > LONG);
    }
}
