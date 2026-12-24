//! Daylight through six round windows, and what the ball of water throws on the walls.

use std::f32::consts::FRAC_PI_2;

use relic::core::AmbientCube;
use relic::prelude::*;

use super::mats::Mats;
use crate::zone::BakedLights;
use crate::zones::yous::plan::{self, HALF, LIGHTS, Side};

/// Where the sun stands, from the middle of the room, and how far off its lamp is.
const SUN: Vec3 = Vec3::new(1.0, 0.50, 0.30);
const FAR: f32 = 70.0;
const BRIGHT: f32 = 9.0;
/// Texels to a side of the picture that lets the sun through the windows only.
const SIDE: u32 = 512;
/// What the ball throws, and the walls it does so on.
const THROWS: f32 = 26.0;
const WALLS: [Vec3; 5] = [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_Y, Vec3::NEG_X, Vec3::Y];

pub struct Lights {
    sun: usize,
    windows: [TextureId; 3],
    nets: [usize; WALLS.len()],
    /// The baked light of the air, turned for each of the three; the one in use is with the scene.
    airs: [Option<IrradianceVolume>; 3],
    now: Side,
}

/// The sun as it stands for `side`.
fn sun(side: Side) -> SpotLight {
    let from = SUN.normalize_or(Vec3::X) * FAR;
    let wide = 0.5 * (HALF.y * HALF.y + HALF.z * HALF.z).sqrt() / (FAR * 0.5 - 6.0);
    SpotLight::new(
        side.own(from),
        side.way(-from),
        0xff_ee_d2,
        BRIGHT * FAR * FAR,
        FAR * 1.7,
        wide.atan() * 1.05,
    )
}

/// What is to be seen from the sun of `side`: six round windows with their bars, and nothing else.
fn windows(side: Side) -> Texture2D {
    let lamp = sun(side);
    let back = lamp.projection_matrix(1.0).inverse();
    let mut texels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let to = |k: u32| (k as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
            let far = back.project_point3(Vec3::new(to(x), -to(y), 0.9));
            let (from, to) = (side.room(lamp.position), side.room(far));
            let way = to - from;
            let at = from + way * ((HALF.x + 0.2 - from.x) / way.x);
            let light = (LIGHTS.iter())
                .map(|window| {
                    let off = Vec2::new(at.y - window.y, at.z - window.z);
                    let r = off.length();
                    let edge = ((plan::LIGHT - r) / 0.10).clamp(0.0, 1.0);
                    // Eight bars from the inner ring out.
                    let eighth = off.y.atan2(off.x) / (FRAC_PI_2 * 0.5);
                    let bar = (eighth - eighth.round()).abs() * FRAC_PI_2 * 0.5 * r;
                    let bars = if r > 0.55 {
                        ((bar - 0.02) / 0.05).clamp(0.12, 1.0)
                    } else {
                        1.0
                    };
                    let ring = (((r - 0.55).abs() - 0.02) / 0.05).clamp(0.12, 1.0);
                    edge * bars * ring
                })
                .fold(0.0, f32::max);
            let byte = (light.powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([byte, byte, byte, 255]);
        }
    }
    Texture2D::from_rgba8(SIDE, SIDE, texels)
}

impl Lights {
    pub fn new(scene: &mut Scene, m: &Mats) -> (Self, BakedLights) {
        let windows = Side::ALL.map(|side| scene.add_texture(windows(side)));
        let first = sun(Side::Pink)
            .with_gobo(windows[0])
            .with_cast_shadow(true)
            .with_shadow_bias(0.0006);
        let sun = scene.add_spot_light(first);
        let nets = WALLS.map(|way| {
            let net = SpotLight::new(Vec3::ZERO, way, 0xbf_f4_ff, THROWS, 26.0, 1.12);
            scene.add_spot_light(net.with_gobo(m.net))
        });
        let mut baked = BakedLights::default();
        // The sky in every round window.
        for at in LIGHTS {
            baked.rects.push(RectAreaLight::look_at(
                Side::Pink.own(at - Vec3::X * 0.03),
                Side::Pink.own(at - Vec3::X * 3.0),
                0xdf_ee_ff,
                9.0,
                2.3,
                2.3,
            ));
        }
        // What the ball sends back of it.
        baked.points.push(PointLight::new(
            Side::Pink.own(Vec3::ZERO),
            0x9f_e6_ee,
            7.0,
            24.0,
        ));
        // A bulb under the roof of every cabin.
        for side in Side::ALL {
            let at = Side::Pink.own(side.lies(
                plan::inside(side),
                plan::LINTEL - 0.32,
                plan::SILL + 0.9,
            ));
            baked.points.push(PointLight::new(at, 0xff_cf_96, 2.6, 7.0));
        }
        let lights = Self {
            sun,
            windows,
            nets,
            airs: [None, None, None],
            now: Side::Pink,
        };
        (lights, baked)
    }

    /// Turns the baked light of the air for each of the three. To be called once, after the bake.
    pub fn turn(&mut self, scene: &mut Scene) {
        let Some(air) = scene.irradiance_volume.take() else {
            return;
        };
        let [nx, ny, nz] = air.counts();
        self.airs = Side::ALL.map(|side| {
            let (a, b) = (
                side.own(Side::Pink.room(air.min())),
                side.own(Side::Pink.room(air.max())),
            );
            let counts = if side == Side::Green {
                [ny, nx, nz]
            } else {
                [nx, ny, nz]
            };
            let turned = IrradianceVolume::from_fn(a.min(b), a.max(b), counts, |at| {
                let there = Side::Pink.own(side.room(at));
                AmbientCube::new(
                    [
                        Vec3::X,
                        Vec3::NEG_X,
                        Vec3::Y,
                        Vec3::NEG_Y,
                        Vec3::Z,
                        Vec3::NEG_Z,
                    ]
                    .map(|way| air.sample(there, Side::Pink.way(side.back(way)))),
                )
            });
            Some(turned.with_intensity(air.intensity))
        });
        scene.irradiance_volume = self.airs[Side::Pink as usize].take();
        self.now = Side::Pink;
    }

    /// How it falls at `time` for `side`.
    pub fn show(&mut self, scene: &mut Scene, time: f32, side: Side) {
        if side != self.now {
            if self.airs[side as usize].is_some() {
                self.airs[self.now as usize] = scene.irradiance_volume.take();
                scene.irradiance_volume = self.airs[side as usize].take();
            }
            self.now = side;
        }
        let stands = sun(side);
        if let Some(lamp) = scene.spot_lights_mut().get_mut(self.sun) {
            (lamp.position, lamp.direction) = (stands.position, stands.direction);
            lamp.gobo = Some(self.windows[side as usize]);
        }
        for (k, (index, way)) in self.nets.iter().zip(WALLS).enumerate() {
            let k = k as f32;
            // The net drifts as the ball turns, and breathes.
            let across = way.any_orthonormal_vector();
            let up = way.cross(across);
            let lean = across * (0.10 * (time * 0.23 + k).sin())
                + up * (0.10 * (time * 0.19 + k * 1.7).cos());
            if let Some(lamp) = scene.spot_lights_mut().get_mut(*index) {
                lamp.position = side.own(way * 0.6);
                lamp.direction = side.way((way + lean).normalize_or(way));
                lamp.intensity = THROWS * (1.0 + 0.12 * (time * 0.9 + k * 1.3).sin());
            }
        }
    }
}
