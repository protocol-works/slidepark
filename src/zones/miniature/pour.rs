//! What falls from the hook: a rope of every colour out of the can, and water out of the jug, with
//! the splash and the pool where it lands. On the set it is a column that comes down from the sky.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::fittings::HOOK_AT;
use super::ground;
use super::paints::Paints;
use super::scale::grown;
use super::state::{POURS_AT, Stage};
use crate::interact::spec::Pose3;
use crate::zones::cinema::hash;

/// How far what hangs on the hook is turned, so that its lip is over the open valley, and tipped.
const TURN: f32 = -0.343;
const TIPS: f32 = 2.05;
/// How far the lip is from the middle of the can, up and out.
const LIP: Vec2 = Vec2::new(0.086, 0.074);
/// What it falls with: a little slowly, as it would in a film.
const G: f32 = 4.5;
/// The seconds that run down the pictures of `tools/pour.py`: from where to where, when it is cut
/// off, and which of them repeat for as long as it pours.
const FROM: f32 = -0.6;
const TO: f32 = 4.6;
const CUT: f32 = 4.0;
const LOOP: (f32, f32) = (1.0, 3.4);
/// Seconds the pool takes to spread, and to soak in.
const SPREADS: f32 = 3.2;
const SOAKS: f32 = 5.0;
/// Drops of the splash.
const DROPS: usize = 70;

/// Where the colour reaches outside the window, and how far: round the can in the sky, where it
/// lands, over the hills behind and to both sides. None of it comes back in through the window.
pub const OUT_THERE: [(Vec3, f32); 5] = [
    (Vec3::new(-6.25, 13.0, -14.0), 15.0),
    (Vec3::new(-6.25, -1.6, -12.05), 9.5),
    (Vec3::new(-6.6, -2.0, -52.0), 48.0),
    (Vec3::new(-26.0, -2.0, -17.0), 17.0),
    (Vec3::new(18.0, -2.0, -19.0), 17.0),
];
/// The middle of the table, on the model.
pub const TABLE_MIDDLE: Vec3 = Vec3::new(0.0, 0.85, -0.25);

/// How the can and the jug hang on the hook.
pub fn tipped() -> Pose3 {
    let turn = Quat::from_rotation_y(TURN) * Quat::from_rotation_x(TIPS);
    Pose3::new(HOOK_AT, turn)
}

/// Where it runs over the lip.
fn lip() -> Vec3 {
    let hangs = tipped();
    hangs.position + hangs.rotation * Vec3::new(0.0, LIP.x, LIP.y)
}

/// Seconds it falls.
fn falls() -> f32 {
    (2.0 * (lip().y - POURS_AT.y).max(0.0) / G).sqrt()
}

/// Where it is `t` seconds after it left the lip.
fn fallen(t: f32) -> Vec3 {
    let from = lip();
    let way = (POURS_AT - from).with_y(0.0) / falls();
    from + way * t - Vec3::Y * (0.5 * G * t * t)
}

/// Something that is poured.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    /// The second of the picture that is at the lip now; there is none at `0.0`.
    at: f32,
    /// How far the pool has spread, `0.0..=1.0`.
    pub pool: f32,
}

impl Flow {
    /// One tick; whether it reaches the ground in this one.
    pub fn step(&mut self, dt: f32, on: bool) -> bool {
        let was = self.at;
        if on {
            // What was on its way out begins again.
            self.at = if self.at >= CUT { 0.0 } else { self.at } + dt;
            if self.at >= LOOP.1 {
                self.at -= LOOP.1 - LOOP.0;
            }
        } else if self.at > 0.0 {
            self.at = self.at.max(CUT) + dt;
            if self.at > CUT + 0.35 + falls() {
                self.at = 0.0;
            }
        }
        let grows = if self.splash() > 0.0 {
            dt / SPREADS
        } else {
            -dt / SOAKS
        };
        self.pool = (self.pool + grows).clamp(0.0, 1.0);
        on && was < falls() && self.at >= falls()
    }

    /// Whether there is anything of it in the air.
    pub fn runs(&self) -> bool {
        self.at > 0.0
    }

    /// How hard it hits the ground, `0.0..=1.0`.
    fn splash(&self) -> f32 {
        let lands = self.at - falls();
        (lands * 8.0).min((CUT + 0.1 - lands) * 5.0).clamp(0.0, 1.0)
    }
}

/// The nodes of it at one size: first of the colour, then of the water.
#[derive(Clone, Copy, Debug)]
pub struct Pour {
    ropes: [NodeId; 2],
    drops: [NodeId; 2],
    pool: NodeId,
}

/// What both sizes are made of.
pub struct Shapes {
    rope: Geometry,
    drop: Geometry,
    pool: Geometry,
}

impl Shapes {
    /// Models them.
    pub fn new() -> Self {
        Self {
            rope: Geometry::custom(rope()),
            drop: Geometry::custom(relic::core::sphere_mesh(1.0, 6, 9)),
            pool: Geometry::custom(pool()),
        }
    }
}

impl Pour {
    /// Hangs it in the loft that is `size` times as big, and its splash on the table `root`.
    pub fn new(
        scene: &mut Scene,
        paints: &Paints,
        shapes: &Shapes,
        root: Group,
        size: f32,
    ) -> Self {
        let hook = scene.add_group("pour", grown(size));
        let ropes = [paints.pour, paints.pour_water].map(|paint| {
            let solid = paint.blend_mode == BlendMode::Opaque;
            let mesh = Mesh::new(shapes.rope.clone(), paint)
                .with_name("rope")
                .with_cast_shadow(solid);
            scene.add_mesh_to(hook, mesh)
        });
        let none = vec![Mat4::from_scale(Vec3::ZERO); DROPS];
        let drops = [paints.wet_paint, paints.drops].map(|paint| {
            let mut mesh = InstancedMesh::from_matrices(shapes.drop.clone(), paint, none.clone())
                .with_name("splash")
                .with_cast_shadow(false)
                .with_frustum_culled(false);
            if paint.blend_mode == BlendMode::Opaque {
                for k in 0..DROPS {
                    mesh.set_color_at(k, COLOURS[k % COLOURS.len()]);
                }
            }
            scene.add_instanced_mesh_to(root, mesh)
        });
        let pool = Mesh::new(shapes.pool.clone(), paints.pool)
            .with_name("pool")
            .with_cast_shadow(false);
        let pool = scene.add_mesh_to(root, pool);
        Self { ropes, drops, pool }
    }

    /// Draws `stage`.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage) {
        let flows = [stage.paint, stage.sides.water];
        for ((rope, drops), flow) in self.ropes.into_iter().zip(self.drops).zip(flows) {
            scene.set_visible(rope, flow.runs());
            if let Some(paint) = scene.material_mut(rope) {
                paint.uv_offset = [0.0, (flow.at - FROM) / (TO - FROM)];
            }
            let hard = flow.splash();
            scene.set_visible(drops, hard > 0.0);
            if hard <= 0.0 {
                continue;
            }
            if let Some(mesh) = scene.instanced_mesh_mut(drops) {
                mesh.refit_matrices(|index, matrix| *matrix = splashed(index, stage.time, hard));
            }
        }
        let pool = stage.paint.pool;
        scene.set_visible(self.pool, pool > 0.0);
        if let Some(node) = scene.transform_mut(self.pool) {
            // Quick at first; when it soaks in it goes flat before it goes.
            let wide = 1.0 - (1.0 - pool).powi(2);
            node.position = POURS_AT;
            node.scale = Vec3::new(wide, 0.25 + 0.75 * pool, wide);
        }
    }
}

/// Red, yellow, blue and cream, as they are on the rim of the can; linear.
const COLOURS: [[f32; 3]; 4] = [
    [0.78, 0.015, 0.006],
    [0.92, 0.40, 0.004],
    [0.004, 0.15, 0.39],
    [0.90, 0.82, 0.62],
];

/// Where drop `k` of the splash is `time` seconds on: each jumps up in a bow, over and over.
fn splashed(k: usize, time: f32, hard: f32) -> Mat4 {
    let own = |c: u32| hash(k as u32, c);
    let up = 0.42 + 0.72 * own(1) * own(1);
    let lasts = 2.0 * up / G;
    let turns = time / lasts + own(2);
    let t = turns.fract() * lasts;
    // Every jump goes somewhere else.
    let way = Vec2::from_angle((own(3) + turns.floor() * 0.618).fract() * TAU);
    let out = way * (0.02 + (0.16 + 0.34 * own(4)) * t);
    let y = up * t - 0.5 * G * t * t;
    let at = POURS_AT + Vec3::new(out.x, y.max(0.0), out.y);
    let size = (0.0030 + 0.0062 * own(5).powi(3)) * hard;
    let speed = up - G * t;
    // Stretched the way it flies.
    let fly = Vec3::new(way.x * 0.4, speed, way.y * 0.4);
    let long = 1.0 + 1.6 * fly.length();
    let turn = Quat::from_rotation_arc(Vec3::Y, fly.normalize_or(Vec3::Y));
    Mat4::from_scale_rotation_translation(Vec3::new(size, size * long, size), turn, at)
}

/// The rope: broad and flat at the lip, twisted and rounder further down, with ridges along it.
fn rope() -> MeshData {
    const ALONG: u16 = 44;
    const ROUND: u16 = 30;
    let lasts = falls();
    let inward = -(tipped().rotation * Vec3::Y);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=ALONG {
        // It starts inside the can, on its lower side.
        let t = (f32::from(j) - 4.0) / f32::from(ALONG - 4) * (lasts + 0.012);
        let at = fallen(t.max(0.0)) + inward * (-t).max(0.0) * 1.2;
        let ahead = if t < 0.0 {
            -inward
        } else {
            (fallen(t + 0.01) - fallen(t)).normalize_or(Vec3::NEG_Y)
        };
        let k = (t / lasts).clamp(0.0, 1.0);
        let side = Quat::from_rotation_y(TURN) * Vec3::X;
        let side = (side - ahead * side.dot(ahead)).normalize_or(Vec3::X);
        let twist = Quat::from_axis_angle(ahead, 1.5 * k * k);
        let (side, up) = (twist * side, twist * side.cross(ahead));
        // What falls faster is thinner, and it spreads where it lands.
        let foot = ((k - 0.94) / 0.06).max(0.0).powi(2);
        let half = Vec2::new(0.047 - 0.018 * k + 0.030 * foot, 0.013 + 0.007 * k);
        let half = half * (1.0 + 0.10 * (k * 17.0).sin() * k);
        for i in 0..=ROUND {
            let a = f32::from(i) / f32::from(ROUND) * TAU;
            let ridge = 1.0 + 0.09 * (a * 5.0 + k * 4.0).cos() * (0.4 + 0.6 * k);
            let out = side * (a.cos() * half.x * ridge) + up * (a.sin() * half.y * ridge);
            let normal = side * (a.cos() / half.x) + up * (a.sin() / half.y);
            let steep = (a * 5.0 + k * 4.0).sin() * 0.30;
            let round = side * -a.sin() + up * a.cos();
            let normal = (normal.normalize_or(up) + round * steep).normalize_or(up);
            mesh.vertices.push(Vertex::new(
                (at + out).to_array(),
                normal.to_array(),
                [f32::from(i) / f32::from(ROUND), -t / (TO - FROM)],
            ));
        }
    }
    let wide = ROUND + 1;
    for j in 0..ALONG {
        for i in 0..ROUND {
            let a = j * wide + i;
            let (b, c, d) = (a + 1, a + wide, a + wide + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// The pool about where it lands: thick, with a round edge and tongues that run down the valley,
/// and rings that go out from the middle.
fn pool() -> MeshData {
    const ROUND: u16 = 72;
    const OUT: u16 = 14;
    let reach = |a: f32| {
        let along = 0.115 + 0.075 * a.cos().powi(2);
        along * (1.0 + 0.16 * (a * 5.0 + 0.7).sin() + 0.09 * (a * 11.0 + 2.0).sin())
    };
    let point = |i: u16, j: u16| {
        let a = -f32::from(i) / f32::from(ROUND) * TAU;
        let k = f32::from(j) / f32::from(OUT);
        let flat = Vec2::from_angle(a) * reach(a) * k;
        let edge = (1.0 - k.powi(8)).max(0.0).sqrt();
        let rings = 0.0022 * (k * 21.0).cos() * (1.0 - k).powi(2);
        let y = ground::height(POURS_AT.x + flat.x, POURS_AT.z + flat.y) - POURS_AT.y;
        let y = y - 0.004 + 0.0125 * edge + rings;
        let map = Vec2::from_angle(a) * k * 0.49 + 0.5;
        (Vec3::new(flat.x, y, flat.y), map.to_array())
    };
    let mut mesh = super::small::woven(OUT, ROUND, |i, j| point(j, i));
    // The middle is one point, and has no way of its own.
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        if p.with_y(0.0).length() < 1e-4 {
            v.normal = [0.0, 1.0, 0.0];
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_falls_from_the_lip_to_where_it_pours() {
        assert!(fallen(falls()).distance(POURS_AT) < 1e-3);
        assert!((POURS_AT.y - ground::height(POURS_AT.x, POURS_AT.z)).abs() < 0.01);
        // The lowest of the rim, and not the underside of the can.
        assert!(lip().y < HOOK_AT.y - 0.08 && lip().z > HOOK_AT.z);
    }

    #[test]
    fn it_comes_goes_on_and_ends() {
        let mut flow = Flow::default();
        let dt = 1.0 / 60.0;
        let landed = (0..600).filter(|_| flow.step(dt, true)).count();
        assert_eq!(landed, 1, "it lands once");
        assert!(flow.runs() && flow.at < CUT && flow.pool == 1.0 && flow.splash() == 1.0);
        for _ in 0..90 {
            flow.step(dt, false);
        }
        assert!(!flow.runs() && flow.splash() == 0.0 && flow.pool < 1.0);
    }

    #[test]
    fn its_skins_face_outwards() {
        for mesh in [rope(), pool()] {
            for t in mesh.indices.chunks(3) {
                let p = |k: usize| Vec3::from(mesh.vertices[usize::from(t[k])].pos);
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                let normal = Vec3::from(mesh.vertices[usize::from(t[0])].normal);
                assert!(face.length() < 1e-7 || face.normalize().dot(normal) > -0.35);
            }
        }
    }

    /// A room that turns to colour as a whole is for the last evening in the picture house.
    #[test]
    fn the_colour_outside_does_not_come_in_through_the_window() {
        use super::super::scale::{LOFT_BACK, LOFT_FRONT, LOFT_X, RIDGE, outside};
        use crate::interact::film::Leak;
        let most = |at: Vec3| {
            let leaks = OUT_THERE.map(|(from, reach)| Leak::new(from, reach).colour_at(at));
            leaks.into_iter().fold(0.0, f32::max)
        };
        for k in 0..1000 {
            let part = Vec3::new((k % 10) as f32, (k / 10 % 10) as f32, (k / 100) as f32) / 9.0;
            let (low, high) = (
                Vec3::new(-LOFT_X, 0.0, LOFT_FRONT),
                Vec3::new(LOFT_X, RIDGE, LOFT_BACK),
            );
            let at = low + (high - low) * part;
            assert!(most(at) < 0.1, "{at} has {}", most(at));
        }
        assert!(most(outside(POURS_AT)) > 0.95 && most(outside(HOOK_AT)) > 0.95);
    }
}
