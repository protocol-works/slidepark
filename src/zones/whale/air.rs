//! What drifts about the hall besides the whale: beach balls that hang at its height and trail
//! along behind it, the packing chips it blows out when it is hailed, and the chips and papers that
//! lie about until the mixer or the hooter stirs them up.

use std::cell::RefCell;
use std::f32::consts::TAU;
use std::rc::Rc;

use relic::prelude::*;

use super::beast::Beast;
use super::current::{rounds, shout, wake, whirl};
use super::kit::{Batch, Rng, smooth, unsmooth};
use super::litter::{self, Litter, Stir};
use super::way::{MIDDLE, ROUND};
use super::{WALL_X, WALL_Z, body, deck, roof, toys};
use crate::interact::spec::{Item, Pose3};
use crate::interact::things::{self, Stuff};
use crate::zone::Animator;

/// Radius of a drifting ball, and how much bigger that is than the ball it is a copy of.
const BALL: f32 = 0.27;
const SWELL: f32 = BALL / 0.2;
/// Longest step of the little simulation, and the most time it catches up on at once.
const STEP: f32 = 1.0 / 60.0;
const CATCH_UP: f32 = 5.0;
/// A drifting ball.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    node: NodeId,
    pub at: Vec3,
    pub speed: Vec3,
    turn: Quat,
    spin: Vec3,
    /// The height it keeps coming back to.
    height: f32,
}

/// What the puzzle's builder makes and the animation moves.
#[derive(Default)]
pub struct Loose {
    balls: Vec<Ball>,
    /// Things that can be thrown at the balls: node, radius, where it last was.
    thrown: Vec<(NodeId, f32, Vec3)>,
    litter: Litter,
    pub clocks: Option<Clocks>,
}

/// Nodes that run from `0` to `1` along Y after something was done, and what goes by them here.
#[derive(Clone, Copy)]
pub struct Clocks {
    /// After the hooter was hit, and after the ladder fell against it: this one runs back when the
    /// ladder is stood up again.
    pub hail: NodeId,
    pub knock: NodeId,
    /// While the mixer turns.
    pub stir: NodeId,
    /// The hooter's beacon, and its light among the point lights.
    pub beacon: NodeId,
    pub flash: usize,
}

/// How far the whale is through its answer, and what was last seen of the clocks.
#[derive(Default)]
struct Answer {
    greet: f32,
    knock: f32,
    rising: bool,
    asked: f32,
}

impl Answer {
    /// Reads the clocks. Returns the seconds since the hooter went off, before and now.
    fn step(&mut self, hail: f32, knock: f32, dt: f32) -> Option<(f32, f32)> {
        let on = |k: f32| if k < 1.0 { k } else { 0.0 };
        if knock != self.knock {
            self.rising = knock > self.knock;
            self.knock = knock;
        }
        let asked = on(hail).max(if self.rising { on(knock) } else { 0.0 });
        let before = std::mem::replace(&mut self.asked, asked);
        // It takes a moment to notice. Called again in the middle of it, it comes round first.
        let want = ((asked - 0.10) / 0.90).max(0.0);
        self.greet = if want >= self.greet {
            want
        } else if self.greet > 0.97 {
            0.0
        } else {
            (self.greet - 0.35 * dt).max(want)
        };
        let seconds = |k: f32| unsmooth(k) * toys::ANSWER;
        (asked > 0.0).then(|| {
            let from = if before < asked { before } else { 0.0 };
            (seconds(from), seconds(asked))
        })
    }
}

/// Shared between the two.
pub type Shared = Rc<RefCell<Loose>>;

/// Adds the balls, the chips and the papers. `items` are the things that can be thrown.
pub fn build(
    scene: &mut Scene,
    stuff: &Stuff,
    paper: StandardMaterial,
    items: &[Item],
    loose: &Shared,
) {
    let mut loose = loose.borrow_mut();
    loose.litter = litter::build(scene, stuff, paper);
    let places = [
        (Vec3::new(8.6, 4.5, -4.4), [0xc9402f, 0x2c6f9e]),
        (Vec3::new(2.4, 5.2, -5.6), [0xdba42a, 0xc9402f]),
        (Vec3::new(-5.2, 4.3, -2.2), [0x2c6f9e, 0x3e8f63]),
        (Vec3::new(-3.2, 5.6, 4.6), [0x3e8f63, 0xdba42a]),
        (Vec3::new(6.4, 3.9, 4.2), [0xc9402f, 0xdba42a]),
    ];
    let chart = scene.add_texture(chart(&places.map(|(_, two)| two)));
    for (k, (at, colours)) in places.into_iter().enumerate() {
        let turn = Quat::from_rotation_x(0.4 + k as f32) * Quat::from_rotation_z(0.9 * k as f32);
        let ball = things::beach_ball(scene, stuff, colours, Pose3::new(at, turn));
        let node = in_one(scene, &ball.parts, stuff.plastic(0xffffff), chart, k);
        if let Some(t) = scene.transform_mut(node) {
            (t.position, t.rotation, t.scale) = (at, turn, Vec3::splat(SWELL));
        }
        loose.balls.push(Ball {
            node,
            at,
            speed: Vec3::ZERO,
            turn,
            spin: Vec3::new(0.1, 0.15, -0.08) * (1.0 - 0.5 * k as f32),
            height: at.y,
        });
    }
    for item in items {
        if let Some(node) = item.parts.first() {
            loose
                .thrown
                .push((*node, item.half.max_element(), item.home.position));
        }
    }
}

/// The colours of the balls: a row for each, its cream and its two others.
fn chart(balls: &[[u32; 2]]) -> Texture2D {
    const CELL: usize = 8;
    let rows = balls.iter().flat_map(|[one, two]| {
        let row = [0xe9e4d6, *one, *two, *two]
            .into_iter()
            .flat_map(|hex: u32| [[(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255]; CELL]);
        vec![row.flatten().collect::<Vec<u8>>(); CELL]
    });
    let pixels: Vec<u8> = rows.flatten().collect();
    Texture2D::from_rgba8(4 * CELL as u32, (balls.len() * CELL) as u32, pixels)
        .with_generate_mipmaps(false)
}

/// Makes one mesh of a ball's three `parts`, coloured from row `k` of the `chart`.
fn in_one(
    scene: &mut Scene,
    parts: &[NodeId],
    look: StandardMaterial,
    chart: TextureId,
    k: usize,
) -> NodeId {
    let mut whole = Batch::new();
    for (column, node) in parts.iter().enumerate() {
        let panel = scene.mesh_mut(*node).and_then(|m| match &m.geometry {
            Geometry::Custom(data) => Some(MeshData::clone(data)),
            _ => None,
        });
        if let Some(mut panel) = panel {
            let place = [(column as f32 + 0.5) / 4.0, (k as f32 + 0.5) / 5.0];
            panel.vertices.iter_mut().for_each(|v| v.uv = place);
            // The white under the colours is only there for the shadow, which the colours throw here.
            let hidden = |i: &u16| {
                let v = panel.vertices.get(*i as usize);
                v.is_some_and(|v| Vec3::from(v.pos).length() < 0.2 * 0.98)
            };
            let (seen, _) = panel.indices.as_chunks::<3>();
            panel.indices = seen
                .iter()
                .filter(|t| !t.iter().all(hidden))
                .flatten()
                .copied()
                .collect();
            whole.add(&panel, Mat4::IDENTITY);
        }
        scene.remove_node(*node);
    }
    let look = StandardMaterial {
        albedo_map: Some(chart),
        normal_map: None,
        roughness_map: None,
        uv_scale: [1.0; 2],
        ..look
    };
    let mesh = whole
        .finish()
        .pop()
        .unwrap_or_else(|| MeshData::new(Vec::new(), Vec::new()));
    scene.add(Mesh::new(Geometry::custom(mesh), look).with_name("ball"))
}

/// Moves `ball` by `h` seconds among the whale's rounds `before` and `now`.
pub fn drift(ball: &mut Ball, h: f32, before: &[(Vec3, f32)], now: &[(Vec3, f32)]) {
    // It hangs in the air like something in a slow stream, and is drawn back to the whale's way.
    let round = Vec3::new((ball.at.x - MIDDLE.x) / ROUND.0, 0.0, ball.at.z / ROUND.1);
    let out = round.length().max(0.05);
    let home = round / out * ((1.0 - out) * 0.16);
    let lift = (ball.height - ball.at.y) * 0.35 - ball.speed.y * 0.5;
    ball.speed += (home + Vec3::Y * lift) * h;
    ball.speed *= 1.0 - 0.16 * h;
    // Close to the whale the water goes with it, and takes the ball along.
    let (with, pull) = wake(ball.at, before, now, h);
    ball.speed += (with * 0.92 - ball.speed) * (1.1 * pull * h);
    ball.at += ball.speed * h;
    for (was, is) in before.iter().zip(now) {
        bounce(ball, is.0, is.1, (is.0 - was.0) / h, 0.55);
    }
    // Walls, floor, roof and the deck.
    let top = roof::soffit(ball.at.x) - BALL;
    let low = if ball.at.x < deck::EDGE + BALL && ball.at.z < 6.0 {
        deck::TOP
    } else {
        0.1
    } + BALL;
    let (wide, deep) = (WALL_X - 0.4 - BALL, WALL_Z - 0.4 - BALL);
    for (value, speed, lo, hi) in [
        (&mut ball.at.x, &mut ball.speed.x, -wide, wide),
        (&mut ball.at.y, &mut ball.speed.y, low, top),
        (&mut ball.at.z, &mut ball.speed.z, -deep, deep),
    ] {
        if *value < lo || *value > hi {
            *value = value.clamp(lo, hi);
            *speed *= -0.7;
        }
    }
    ball.speed = ball.speed.clamp_length_max(9.0);
    let spin = ball.spin.length();
    if spin > 1e-4 {
        ball.turn = (Quat::from_axis_angle(ball.spin / spin, spin * h) * ball.turn).normalize();
    }
    ball.spin *= 1.0 - 0.10 * h;
}

/// Knocks `ball` off something round at `at` that moves at `speed`.
fn bounce(ball: &mut Ball, at: Vec3, radius: f32, speed: Vec3, keeps: f32) {
    let away = ball.at - at;
    let gap = away.length();
    if gap > radius + BALL || gap < 1e-4 {
        return;
    }
    let n = away / gap;
    ball.at = at + n * (radius + BALL);
    let into = (ball.speed - speed).dot(n);
    if into < 0.0 {
        ball.speed -= n * ((1.0 + keeps) * into);
        ball.spin += n.cross(speed) * 0.9;
        ball.spin = ball.spin.clamp_length_max(7.0);
    }
}

/// Moves the whale and everything that drifts. `eye` is the index of the spot light the game
/// keeps at the player's eye, and `puddles` the water on the floor that mirrors the whale.
pub fn animate(beast: Beast, loose: Shared, eye: usize, puddles: NodeId) -> Animator {
    let mut last = 0.0_f32;
    let mut drawn = beast.swimmer.borrow_mut().drawn(0.0, 0.0).1;
    let mut answer = Answer::default();
    let mut rng = Rng::new(5);
    let mut head = Vec3::ZERO;
    Box::new(move |scene: &mut Scene, time: f32| {
        let mut loose = loose.borrow_mut();
        let Loose {
            balls,
            thrown,
            litter,
            clocks,
        } = &mut *loose;
        let dt = (time - last).clamp(0.0, CATCH_UP);
        last = time;
        let (mut shouted, mut whirls) = (None, 0.0);
        if let Some(clocks) = clocks {
            let read = |node| {
                let node = scene.graph().node(node);
                node.map_or(0.0, |n| n.transform.position.y)
            };
            shouted = answer.step(read(clocks.hail), read(clocks.knock), dt);
            let spun = unsmooth(read(clocks.stir));
            whirls = smooth(0.02, 0.16, spun) * smooth(0.92, 0.50, spun);
            // The beacon lights up the wall, the pipes and whoever stands there, and goes out.
            let flash = shouted.map_or(0.0, |(_, t)| {
                let beat = (t * 2.1 * TAU).sin().max(0.0).powi(2);
                beat * smooth(toys::ANSWER, toys::ANSWER - 2.0, t)
            });
            if let Some(m) = scene.material_mut(clocks.beacon) {
                m.emissive = 7.0 * flash;
            }
            if let Some(light) = scene.point_lights_mut().get_mut(clocks.flash) {
                light.intensity = 22.0 * flash;
            }
        }
        let greet = answer.greet;
        let seen = scene.spot_lights().get(eye).map(|l| l.position);
        let pose = beast.place(scene, time, greet, seen);
        let was = std::mem::replace(&mut drawn, pose);
        if let Some(water) = scene.shader_mut(puddles) {
            for (slot, (at, r)) in water.uniforms.iter_mut().skip(2).zip(rounds(&pose)) {
                *slot = [at.x, at.y, at.z, r];
            }
        }
        let from = head;
        head = seen.unwrap_or(from);
        if dt <= 0.0 {
            return;
        }
        let steps = (dt / STEP).ceil() as usize;
        let h = dt / steps as f32;

        // What was thrown, and how fast it goes.
        for (node, radius, was) in thrown.iter_mut() {
            let at = scene.world_matrix(*node).w_axis.truncate();
            let speed = (at - *was) / dt;
            *was = at;
            if speed.length() > 0.8 && speed.length() < 25.0 {
                for ball in balls.iter_mut() {
                    bounce(ball, at, *radius, speed, 0.8);
                }
            }
        }
        // A shout shoves them away, the nearer the harder.
        if let Some((a, b)) = shouted {
            for ball in balls.iter_mut() {
                if let Some(push) = shout(ball.at, a, b) {
                    ball.speed += push * 1.5;
                    ball.spin += push.cross(Vec3::Y) * 2.5;
                }
            }
        }
        // The player's head shoves them too.
        if seen.is_some() && (head - from).length() < 1.0 {
            let speed = (head - from) / dt;
            for ball in balls.iter_mut() {
                bounce(ball, head, 0.34, speed, 0.3);
            }
        }

        let (first, then) = (rounds(&was), rounds(&pose));
        let mut before = first;
        for k in 1..=steps {
            let mut now = then;
            for (at, from) in now.iter_mut().zip(&first) {
                at.0 = from.0.lerp(at.0, k as f32 / steps as f32);
            }
            for ball in balls.iter_mut() {
                // Round the mixer they go round with everything else, higher up.
                let (way, hold) = whirl(ball.at - Vec3::Y * 1.2, whirls);
                ball.speed += (way - ball.speed) * (2.2 * hold * h);
                drift(ball, h, &before, &now);
            }
            for i in 1..balls.len() {
                let (a, b) = balls.split_at_mut(i);
                let Some(one) = b.first_mut() else { continue };
                for other in a {
                    let (p, q) = (*one, *other);
                    bounce(one, q.at, BALL, q.speed, 0.5);
                    bounce(other, p.at, BALL, p.speed, 0.5);
                }
            }
            before = now;
        }
        for ball in balls.iter() {
            if let Some(t) = scene.transform_mut(ball.node) {
                t.position = ball.at;
                t.rotation = ball.turn;
            }
        }

        // The chips: out of the blowhole in a burst, then down like snow.
        let hole = pose.frame(body::BLOWHOLE);
        let spout = hole.position + hole.rotation * (Vec3::Y * 0.62);
        let on = (pose.frame(0.2).position - was.frame(0.2).position) / dt;
        litter.blow(
            &mut rng,
            smooth(0.24, 0.62, greet),
            spout,
            on,
            hole.rotation,
        );
        litter.step(
            scene,
            &Stir {
                time,
                steps,
                h,
                whirl: whirls,
                shout: shouted,
            },
        );
    })
}

#[cfg(test)]
impl Ball {
    /// A ball at rest for the tests.
    pub fn at_rest(at: Vec3) -> Self {
        let node = Scene::new().add_group("ball", Transform::IDENTITY);
        Self {
            node,
            at,
            speed: Vec3::ZERO,
            turn: Quat::IDENTITY,
            spin: Vec3::ZERO,
            height: at.y,
        }
    }
}
