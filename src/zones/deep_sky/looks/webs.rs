//! The neon of the Deep Sky (`crate::neon`): a funnel that winds up from the balloon stand to the hole
//! in her belly and one that winds down into her back, webs as large as houses further out, and the
//! wheel of stars that opens round her when she wakes.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::plan;
use super::super::state::Sky;
use super::super::state::show::ease;
use super::sparks::{self, Spark};
use super::{hash, unseen};
use crate::neon::{Neon, Shape, Turns};

/// Seconds it takes something to wake.
const WAKES: f32 = 4.0;

/// One that hangs far out.
struct Hung {
    /// How many stars she has to have before it lights up.
    wakes: usize,
    shape: fn() -> Shape,
    thick: f32,
    at: Vec3,
    /// Heading and pitch of its axis, radians.
    turned: (f32, f32),
    seconds: f32,
}

const FAR: [Hung; 4] = [
    // A pinwheel behind her, as wide as the park.
    Hung {
        wakes: 3,
        shape: || winds(58.0, 5, 2.4, 26.0, 0.02),
        thick: 0.50,
        at: Vec3::new(-34.0, 44.0, -150.0),
        turned: (0.22, 0.30),
        seconds: 96.0,
    },
    Hung {
        wakes: 2,
        shape: || Shape::web(21.0, 17, 11, 0.78),
        thick: 0.17,
        at: Vec3::new(58.0, 17.0, -44.0),
        turned: (-0.85, 0.12),
        seconds: -74.0,
    },
    Hung {
        wakes: 2,
        shape: || Shape::lattice([4, 4, 4], 7.0, 0.62),
        thick: 0.22,
        at: Vec3::new(76.0, 30.0, 40.0),
        turned: (0.6, 0.5),
        seconds: -84.0,
    },
    Hung {
        wakes: 2,
        shape: || Shape::web(24.0, 15, 9, 0.12),
        thick: 0.20,
        at: Vec3::new(-82.0, 30.0, 30.0),
        turned: (1.15, 0.06),
        seconds: 66.0,
    },
];

/// [`Shape::spiral`] with four times as many pieces: one stands close to these, or they fill the sky.
fn winds(radius: f32, arms: u32, turns: f32, depth: f32, hue: f32) -> Shape {
    let steps = (turns * 110.0) as u32;
    let mut shape = Shape::default();
    for arm in 0..arms {
        let points: Vec<Vec3> = (0..=steps)
            .map(|i| {
                let k = i as f32 / steps as f32;
                let turn = (arm as f32 / arms as f32 + turns * k) * TAU;
                let out = radius * (0.04 + 0.96 * k * k.sqrt());
                (Vec2::from_angle(turn) * out).extend(depth * k)
            })
            .collect();
        let tint = hue + 0.12 * arm as f32;
        shape.tube(&points, tint, tint + 0.45);
    }
    shape
}

/// Everything that turns here.
pub struct Webs {
    /// Those that wake with her second star, and with her last.
    far: [Neon; 2],
    funnels: Neon,
    /// How far each of her stars has woken what goes with it, `0.0..=1.0`.
    awake: [f32; 3],
    wheel: NodeId,
    turn: f32,
    then: f32,
}

impl Webs {
    pub fn new(scene: &mut Scene) -> Self {
        let mut far = [Neon::default(), Neon::default()];
        let turns = |seconds: f32| Turns {
            round: Vec3::Z,
            seconds,
        };
        for one in &FAR {
            let (yaw, pitch) = one.turned;
            let place = Transform::from_translation(one.at)
                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch));
            let node = far[one.wakes.saturating_sub(2).min(1)].hang(
                scene,
                &(one.shape)(),
                one.thick,
                place,
                turns(one.seconds),
            );
            glow(scene, node);
        }
        // The way of what rises off the stand, and of what runs through the beach.
        let mut funnels = Neon::default();
        for (hole, wide, long, hue) in [(plan::BELLY, 1.9, 6.6, 0.46), (plan::BACK, 1.7, 6.4, 0.34)]
        {
            let (own, out) = plan::hole(hole);
            let at = plan::ROOST.place(own) + out * 0.7;
            let place = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, out));
            let shape = winds(wide, 3, 2.6, long, hue);
            let node = funnels.hang(scene, &shape, 0.026, place, turns(30.0));
            glow(scene, node);
        }
        let look = sparks::lit(0.0, 0.30, 0.45);
        let wheel = scene.add(unseen(
            Geometry::custom(sparks::mesh(&arms())),
            look,
            "her-wheel",
        ));
        Self {
            far,
            funnels,
            awake: [0.0; 3],
            wheel,
            turn: 0.0,
            then: 0.0,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let galaxy = sky.show.galaxy();
        // Every star she gets wakes a part of the night, slowly.
        let lit = sky.lit();
        for (k, awake) in self.awake.iter_mut().enumerate() {
            let to = f32::from(u8::from(lit > k));
            *awake += (to - *awake).clamp(-dt / WAKES, dt / WAKES);
        }
        let [first, second, last] = self.awake.map(ease);
        let calm = if sky.wet { 0.42 } else { 0.62 };
        for (webs, share) in self.far.iter_mut().zip([
            second * (calm + 0.38 * galaxy),
            last * galaxy * (calm + 0.38 * galaxy),
        ]) {
            webs.run(scene, time, share);
        }
        // They show the way in from the start, faintly; full light comes with the first star. Once she
        // has all of them there is nothing for them to lead to.
        let hint = 0.26 + 0.54 * first;
        self.funnels.run(scene, time, hint * (1.0 - galaxy));
        self.turn = (self.turn + dt * TAU / 150.0) % TAU;
        scene.set_visible(self.wheel, galaxy > 0.0);
        let berth = sky.berth();
        let opens = galaxy * galaxy * (3.0 - 2.0 * galaxy);
        if let Some(place) = scene.transform_mut(self.wheel) {
            // Its plane goes through her, a little tilted, and turns round her middle.
            place.position = berth.at;
            place.rotation = berth.turn
                * Quat::from_rotation_z(0.16)
                * Quat::from_rotation_x(0.08)
                * Quat::from_rotation_y(self.turn);
            place.scale = Vec3::splat(0.12 + 0.88 * opens);
        }
        if let Some(shader) = scene.shader_mut(self.wheel) {
            shader.uniforms[0][0] = 0.95 * opens;
        }
    }
}

fn glow(scene: &mut Scene, node: NodeId) {
    if let Some(lines) = scene.lines_mut(node) {
        lines.blend_mode = BlendMode::Additive;
        lines.depth_write = false;
    }
}

/// The stars of the wheel: two long arms and two short ones, warm within and blue at their ends, with
/// room in the middle for her.
pub fn arms() -> Vec<Spark> {
    (0..5200_u32)
        .map(|k| {
            let roll = |j: u32| hash(k, 700 + j);
            let arm = k % 4;
            let far = roll(1).powf(0.72);
            let reach = if arm % 2 == 0 { 74.0 } else { 52.0 };
            let r = 9.0 + reach * far;
            let spread = (roll(2) - 0.5) * (roll(3) * 1.5 + 0.12);
            let a = arm as f32 * FRAC_PI_2 + far * 3.7 + spread * (1.2 - 0.55 * far);
            let thick = 5.5 * (1.0 - far) + 1.3;
            let lifts = (roll(4) + roll(5) - 1.0) * thick;
            Spark {
                at: Vec3::new(a.cos() * r, lifts, a.sin() * r),
                size: 0.16 + 0.95 * roll(6).powi(6) + 0.10 * far,
                warm: ((1.0 - far) * 0.9 + 0.35 * (roll(7) - 0.5)).clamp(0.0, 1.0),
            }
        })
        .collect()
}
