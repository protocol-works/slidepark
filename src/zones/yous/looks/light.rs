//! Daylight through six round windows, an hour of its own for each of the three, and what the ball of water makes of
//! it: a net of light on all six sides, and the sun gathered to one bright patch.

use relic::core::AmbientCube;
use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::mats::{Mats, Of};
use super::shell::way_out;
use crate::zone::BakedLights;
use crate::zones::yous::plan::{self, HALF, LIGHTS, Side};

mod cast;

pub use cast::bath as reflected;

/// How far off the sun's lamp is.
const FAR: f32 = 70.0;
/// What the ball throws, and the walls it does so on.
const THROWS: f32 = 74.0;
const WALLS: [Vec3; 6] = [
    Vec3::NEG_Z,
    Vec3::Z,
    Vec3::NEG_Y,
    Vec3::NEG_X,
    Vec3::Y,
    Vec3::X,
];
/// How much brighter than the sun it is where the ball gathers it.
const GATHERS: f32 = 900.0;

/// The time of day one of the three has: by it one knows at once whose floor one stands on.
struct Hour {
    /// Where the sun stands, from the middle of the room, in the room's own coordinates.
    sun: Vec3,
    colour: u32,
    bright: f32,
    /// The sky in the round windows, and how bright it is.
    sky: (u32, f32),
    /// What the rooms go out into, far off.
    haze: u32,
    /// The colour of what the walls send back, and how much of it.
    walls: (u32, f32),
}

const fn hour(side: Side) -> Hour {
    match side {
        // Early: it comes in low from the right, and everything is rosy.
        Side::Pink => Hour {
            sun: Vec3::new(1.0, 0.42, 0.30),
            colour: 0xff_c8_a2,
            bright: 23.0,
            sky: (0xff_e4_da, 2.6),
            haze: 0xe2_c6_cc,
            walls: (0xff_f4_ee, 1.0),
        },
        // Noon: it stands over the windows in the roof, white, and the walls send back the green of the water.
        Side::Green => Hour {
            sun: Vec3::new(1.0, 0.34, 0.15),
            colour: 0xff_fb_ea,
            bright: 26.0,
            sky: (0xf2_fd_ff, 3.2),
            haze: 0xc4_e6_d8,
            walls: (0xf2_ff_f4, 1.12),
        },
        // Evening: the last of it, amber and nearly level, in a room that is blue already.
        Side::Blue => Hour {
            sun: Vec3::new(1.0, -0.34, -0.14),
            colour: 0xff_a8_5c,
            bright: 24.0,
            sky: (0xff_c0_8a, 2.0),
            haze: 0x7c_9c_d0,
            walls: (0xc8_da_ff, 0.80),
        },
    }
}

/// What the rooms go out into before anybody has had a turn.
pub const HAZE: u32 = hour(Side::Pink).haze;

pub struct Lights {
    sun: usize,
    /// The sun as the ball gathers it.
    patch: usize,
    windows: [TextureId; 3],
    patches: [TextureId; 3],
    nets: [usize; WALLS.len()],
    /// The baked light of the air, turned for each of the three; the one in use is with the scene.
    airs: [Option<IrradianceVolume>; 3],
    now: Side,
    /// What the hour changes the look of: the tiles, what has baked light, and the sky.
    tiles: Vec<NodeId>,
    baked: Vec<(NodeId, f32)>,
    skies: Vec<NodeId>,
}

/// The sun as it stands for `side`.
fn sun(side: Side) -> SpotLight {
    let hour = hour(side);
    let from = hour.sun.normalize_or(Vec3::X) * FAR;
    let wide = 0.5 * (HALF.y * HALF.y + HALF.z * HALF.z).sqrt() / (FAR * 0.5 - 6.0);
    SpotLight::new(
        side.own(from),
        side.way(-from),
        hour.colour,
        hour.bright * FAR * FAR,
        FAR * 1.7,
        wide.atan() * 1.05,
    )
}

/// The sun over the way out: it falls through the round light on the robes.
fn over() -> SpotLight {
    let way = Vec3::new(0.62, 1.0, 0.06).normalize_or(Vec3::Y);
    let light = way_out::LIGHT;
    let far = 24.0;
    SpotLight::new(
        light + way * far,
        -way,
        0xff_e2_b8,
        9.0 * far * far,
        far * 1.6,
        0.085,
    )
}

/// The lamp in the ball that throws what it has gathered at `time`.
fn patch(side: Side, time: f32) -> SpotLight {
    let hour = hour(side);
    let way = -hour.sun.normalize_or(Vec3::X);
    // As the ball breathes and turns, it wanders over the wall by an arm's length.
    let wander = Vec3::new(
        0.0,
        0.050 * (time * 0.41).sin() + 0.022 * (time * 0.97).cos(),
        0.044 * (time * 0.33 + 1.0).cos() + 0.018 * (time * 1.13).sin(),
    );
    let way = (way + wander).normalize_or(way);
    SpotLight::new(
        side.own(Vec3::ZERO),
        side.way(way),
        hour.colour,
        GATHERS * (1.0 + 0.10 * (time * 0.7).sin()),
        24.0,
        cast::GATHERED,
    )
}

impl Lights {
    pub fn new(scene: &mut Scene, m: &Mats) -> (Self, BakedLights) {
        let windows = Side::ALL.map(|side| scene.add_texture(cast::windows(side)));
        let patches = Side::ALL.map(|side| scene.add_texture(cast::gathered(side)));
        let first = sun(Side::Pink)
            .with_gobo(windows[0])
            .with_cast_shadow(true)
            .with_shadow_bias(0.0006);
        let sun = scene.add_spot_light(first);
        // Only the first four lights that cast something are to be seen in the haze. The nets would fill the whole room
        // with it, so two lamps that light nothing take their places.
        for _ in 0..2 {
            let dark = SpotLight::new(Vec3::Y * 900.0, Vec3::Y, 0xff_ff_ff, 1e-4, 0.01, 0.1);
            scene.add_spot_light(dark.with_cast_shadow(true));
        }
        let patch = scene.add_spot_light(patch(Side::Pink, 0.0).with_gobo(patches[0]));
        let nets = WALLS.map(|way| {
            let net = SpotLight::new(Vec3::ZERO, way, 0xd0_f6_ff, THROWS, 26.0, 1.12);
            scene.add_spot_light(net.with_gobo(m.net))
        });
        let mut baked = BakedLights::default();
        // The sky in every round window.
        for at in LIGHTS {
            baked.rects.push(RectAreaLight::look_at(
                Side::Pink.own(at - Vec3::X * 0.03),
                Side::Pink.own(at - Vec3::X * 3.0),
                0xe8_f2_ff,
                13.0,
                2.3,
                2.3,
            ));
        }
        // What the ball sends back of it.
        baked.points.push(PointLight::new(
            Side::Pink.own(Vec3::ZERO),
            0xb4_ec_f0,
            15.0,
            24.0,
        ));
        // The sky over the way out.
        let light = way_out::LIGHT;
        baked.rects.push(RectAreaLight::look_at(
            light + Vec3::Y * 0.05,
            light - Vec3::Y * 2.0,
            0xf2_f6_ff,
            16.0,
            way_out::ACROSS * 1.7,
            way_out::ACROSS * 1.7,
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
            patch,
            windows,
            patches,
            nets,
            airs: [None, None, None],
            now: Side::Pink,
            tiles: Vec::new(),
            baked: Vec::new(),
            skies: Vec::new(),
        };
        (lights, baked)
    }

    /// Everything of the shell, here and in the other rooms, once it has its baked light.
    pub fn falls_on(&mut self, scene: &mut Scene, shell: &[(NodeId, Of)]) {
        for (node, of) in shell {
            match of {
                Of::Tile => self.tiles.push(*node),
                Of::Sky => self.skies.push(*node),
                _ => {}
            }
            if let Some(map) = scene.mesh_mut(*node).and_then(|mesh| mesh.lightmap) {
                self.baked.push((*node, map.intensity));
            }
        }
        self.hour(scene, Side::Pink);
    }

    /// Makes it the hour of `side`.
    fn hour(&self, scene: &mut Scene, side: Side) {
        let hour = hour(side);
        let (tint, much) = hour.walls;
        for node in &self.tiles {
            if let Some(tile) = scene.material_mut(*node) {
                tile.color = srgb_to_linear(hex_rgb(tint));
            }
        }
        for (node, own) in &self.baked {
            if let Some(map) = scene
                .mesh_mut(*node)
                .and_then(|mesh| mesh.lightmap.as_mut())
            {
                map.intensity = own * much;
            }
        }
        for node in &self.skies {
            if let Some(sky) = scene.material_mut(*node) {
                sky.color = srgb_to_linear(hex_rgb(hour.sky.0));
                sky.emissive = hour.sky.1;
            }
        }
        scene.background = srgb_to_linear(hex_rgb(hour.haze));
        if let Some(fog) = &mut scene.fog {
            fog.color = srgb_to_linear(hex_rgb(hour.haze));
        }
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

    /// How it falls at `time` for `side`, or on their way out.
    pub fn show(&mut self, scene: &mut Scene, time: f32, side: Side, out: bool) {
        if side != self.now {
            if self.airs[side as usize].is_some() {
                self.airs[self.now as usize] = scene.irradiance_volume.take();
                scene.irradiance_volume = self.airs[side as usize].take();
            }
            self.now = side;
            self.hour(scene, side);
        }
        let k = side as usize;
        for (index, stands, gobo) in [
            (
                self.sun,
                if out { over() } else { sun(side) },
                self.windows[k],
            ),
            (self.patch, patch(side, time), self.patches[k]),
        ] {
            if let Some(lamp) = scene.spot_lights_mut().get_mut(index) {
                *lamp = SpotLight {
                    cast_shadow: lamp.cast_shadow,
                    shadow_bias: lamp.shadow_bias,
                    // The roof of the way out has a hole in it, which is as good.
                    gobo: Some(gobo).filter(|_| !(out && index == self.sun)),
                    ..stands
                };
            }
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
