//! Light with a picture in it, thrown on the place from above. From the second visit on it comes through
//! the glass of the hall: lozenges of teal, rose and amber that drift over setts, stones and guests as
//! slowly as the hall turns. With the diamond, on the first, it is the net a swell throws on the ground.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{MIDDLE, OVER};
use super::state::ease;
use crate::assets::register;
use crate::zones::cinema::hash;

/// Points across either picture.
const WIDE: u32 = 1024;
/// How high over the setts the lamps behind the pictures are, and how far out what they show reaches.
const HIGH: f32 = 24.0;
const REACH: f32 = 17.0;

/// One of the lamps: where from the middle, towards which place, and how bright.
struct Throw {
    light: usize,
    from: Vec3,
    to: Vec3,
    bright: f32,
}

/// The lamps, all without shadows.
pub struct Thrown {
    glass: [Throw; 3],
    swell: [Throw; 3],
}

/// Texels of a square picture, from linear light at `(x, y)` in `-1.0..=1.0`.
fn picture(colour: impl Fn(Vec2) -> Vec3) -> Texture2D {
    let mut texels = Vec::with_capacity((WIDE * WIDE * 4) as usize);
    let at = |k: u32| (k as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0;
    for y in 0..WIDE {
        for x in 0..WIDE {
            let light = colour(Vec2::new(at(x), at(y)));
            let byte = |c: f32| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([byte(light.x), byte(light.y), byte(light.z), 255]);
        }
    }
    Texture2D::from_rgba8(WIDE, WIDE, texels)
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    ease((x - from) / (to - from))
}

/// The panes as they lie on the setts: rings of lozenges that grow outwards, with their leading dark
/// between them, each a little brighter at its heart.
fn panes() -> Texture2D {
    const ROUND: f32 = 24.0;
    // One ring of them is as much larger than the last as a lozenge is wide.
    const GROWS: f32 = 0.30;
    const GLASS: [[f32; 3]; 4] = [
        [0.03, 0.78, 0.52],
        [1.0, 0.10, 0.24],
        [1.0, 0.46, 0.06],
        [0.10, 0.30, 1.0],
    ];
    picture(|at| {
        let r = at.length() * REACH;
        let out = (r.max(0.05) / 1.4).ln() / GROWS;
        let turn = at.y.atan2(at.x) / TAU * ROUND;
        // The sides of the lozenges run either way round.
        let (a, b) = (turn * 0.5 + out, out - turn * 0.5);
        let ring = (a.floor() + b.floor()) as i32;
        let (u, v) = (a.rem_euclid(1.0), b.rem_euclid(1.0));
        let edge = u.min(1.0 - u).min(v).min(1.0 - v);
        // As far as it is thrown the leading is soft, and as wide everywhere.
        let size = r.max(1.0) * GROWS;
        let lead = smooth(0.02, 0.16, edge * size);
        let cell = (a.floor() * 57.0 + (b.floor() - a.floor()).rem_euclid(ROUND) * 7.0) as i32;
        let whim = hash(cell as u32, 611);
        let glass = Vec3::from(GLASS[ring.rem_euclid(4) as usize]);
        // Within a pane there are scales of the same glass, lighter and darker.
        let scales = 0.78 + 0.22 * ((u + v) * TAU * 1.5).cos();
        let heart = 0.45 + 0.55 * smooth(0.0, 0.5, edge);
        let pale = glass.lerp(Vec3::ONE, 0.10 * whim);
        let fades = smooth(0.25, 1.6, r) * (1.0 - smooth(0.80, 0.99, at.length()));
        pale * (lead * heart * scales * (0.55 + 0.45 * whim) * fades)
    })
}

/// The bright net under a swell: the borders of uneven cells, brightest where they meet.
fn net() -> Texture2D {
    let cells = |p: Vec2, salt: u32| {
        let home = p.floor();
        let (mut near, mut next) = (9.0_f32, 9.0_f32);
        for y in -1..=1 {
            for x in -1..=1 {
                let cell = home + Vec2::new(x as f32, y as f32);
                let k = (cell.x as i32 + 512) as u32 * 1031 + (cell.y as i32 + 512) as u32;
                let point = cell + Vec2::new(hash(k, salt), hash(k, salt + 1));
                let far = p.distance(point);
                if far < near {
                    (near, next) = (far, near);
                } else if far < next {
                    next = far;
                }
            }
        }
        next - near
    };
    picture(|at| {
        let p = at * REACH;
        // Nothing in water is straight.
        let bent = p
            + Vec2::new((p.y * 1.9 + p.x * 0.4).sin(), (p.x * 1.7 - p.y * 0.5).sin()) * 0.17
            + Vec2::new((p.y * 4.3).sin(), (p.x * 4.9).cos()) * 0.05;
        let large = (-cells(bent * 0.95, 620) * 9.0).exp();
        let small = (-cells(bent * 1.9 + 40.0, 630) * 6.5).exp();
        let line = large * (0.45 + 0.75 * small) + small * 0.16;
        let light = line.powf(1.35) + 0.035;
        let fades = 1.0 - smooth(0.80, 0.99, at.length());
        Vec3::new(0.55, 0.95, 1.0) * (light * fades)
    })
}

impl Thrown {
    pub fn new(scene: &mut Scene) -> Self {
        let (glass, swell) = (register(scene, &panes()), register(scene, &net()));
        let wide = (REACH / HIGH).atan();
        let throw = |scene: &mut Scene, picture, from: Vec3, to: Vec3, bright: f32| {
            let lamp = SpotLight::look_at(MIDDLE + from, MIDDLE + to, 0xffffff, 0.0, 95.0, wide)
                .with_angles(wide * 0.98, wide)
                .with_gobo(picture);
            Throw {
                light: scene.add_spot_light(lamp),
                from,
                to,
                bright,
            }
        };
        // One for the setts, and the others for what stands on them.
        let over = Vec3::Y * HIGH;
        Self {
            glass: [
                throw(scene, glass, over, Vec3::ZERO, 900.0),
                throw(
                    scene,
                    glass,
                    Vec3::new(9.5, 17.0, -10.5),
                    Vec3::new(-6.0, 3.0, 8.0),
                    620.0,
                ),
                // And one for the setts overhead, for the last visit.
                throw(
                    scene,
                    glass,
                    Vec3::Y * (OVER[3] - HIGH),
                    Vec3::Y * OVER[3],
                    1100.0,
                ),
            ],
            swell: [
                throw(scene, swell, over, Vec3::ZERO, 1100.0),
                throw(
                    scene,
                    swell,
                    Vec3::new(13.0, 17.0, -2.0),
                    Vec3::new(-10.0, 4.0, 0.0),
                    900.0,
                ),
                throw(
                    scene,
                    swell,
                    Vec3::new(-8.0, 17.0, -4.0),
                    Vec3::new(13.0, 1.6, -5.0),
                    760.0,
                ),
            ],
        }
    }

    /// `glass` is how much light comes through the hall for each of its lamps, and `swell` how much through the water.
    pub fn show(&self, scene: &mut Scene, glass: [f32; 3], swell: f32, time: f32) {
        for (k, throw) in self.glass.iter().enumerate() {
            let turn = time * TAU / 340.0 + k as f32;
            // A lamp that leans a little turns its picture as it goes round.
            let (from, to) = if k != 1 {
                let lean = Vec3::new(turn.cos(), 0.0, turn.sin()) * HIGH * 0.155;
                (throw.from + lean, throw.to)
            } else {
                let wanders = Vec3::new(0.0, turn.sin(), (turn * 1.7).cos()) * 1.6;
                (throw.from + wanders * 0.4, throw.to + wanders)
            };
            throw.put(scene, from, to, glass[k]);
        }
        for (k, throw) in self.swell.iter().enumerate() {
            // The net crawls and breathes: a lamp that comes nearer draws it together.
            let k = k as f32;
            let drift = Vec3::new(
                (time * 0.11 + k * 2.1).sin(),
                0.5 * (time * 0.17 + k).sin(),
                (time * 0.083 + k * 1.3).cos(),
            );
            throw.put(
                scene,
                throw.from + drift * 1.5,
                throw.to - drift * 0.5,
                swell,
            );
        }
    }
}

impl Throw {
    fn put(&self, scene: &mut Scene, from: Vec3, to: Vec3, share: f32) {
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.position = MIDDLE + from;
            light.direction = (to - from).normalize_or(Vec3::NEG_Y);
            light.intensity = self.bright * share;
        }
    }
}
