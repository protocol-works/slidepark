//! The light of either year: a low sun through the skylight today, and in 1936 a studio lamp on a
//! stand, another one behind, and a lamp in every room.

use relic::prelude::*;

use super::fittings;
use super::plan::{BACK, CEILING, Cell, FRONT, SOUTH, WIDE};
use super::shell::SKYLIGHT;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::look;
use crate::zone::{BakeSpec, Zone};

/// The one lamp that casts shadows: the sun today, the key light in 1936.
const KEY: usize = 0;
/// The lamp behind, and one for the lobby.
const RIM: usize = 1;
const LOBBY: usize = 2;

/// Where the key light is, what it shines at, how strong it is and how wide its beam.
struct Beam {
    from: Vec3,
    to: Vec3,
    colour: u32,
    power: f32,
    half: f32,
}

const SUN: Beam = Beam {
    from: Vec3::new(5.0, 21.0, 6.2),
    to: Vec3::new(-2.6, 2.0, -4.6),
    colour: 0xffd9a0,
    power: 2600.0,
    half: 0.34,
};
const LAMP: Beam = Beam {
    from: Vec3::new(4.6, 12.6, 6.4),
    to: Vec3::new(-0.8, 4.6, -5.4),
    colour: 0xffffff,
    power: 900.0,
    half: 0.72,
};

/// Lights `zone` and says how its light is baked.
pub fn set(zone: &mut Zone, probe_lit: Vec<NodeId>) {
    let spot = |beam: &Beam| {
        SpotLight::look_at(beam.from, beam.to, beam.colour, beam.power, 45.0, beam.half)
    };
    let mut key = spot(&SUN);
    key.cast_shadow = true;
    zone.scene.add_spot_light(key);
    let dark = |from: Vec3, to: Vec3, half: f32| {
        let mut light = SpotLight::look_at(from, to, 0xffffff, 1.0, 30.0, half);
        light.intensity = 0.0;
        light
    };
    let rim = dark(Vec3::new(-6.6, 12.9, 5.6), Vec3::new(1.5, 4.5, -4.6), 0.75);
    zone.scene.add_spot_light(rim);
    let lobby = dark(Vec3::new(6.0, 4.2, 6.2), Vec3::new(-3.6, 0.4, 0.8), 0.95);
    zone.scene.add_spot_light(lobby);
    for cell in Cell::ALL {
        let mut lamp = PointLight::new(fittings::light(cell), 0xffe2b4, 1.0, 5.2);
        lamp.intensity = 0.0;
        zone.scene.add_point_light(lamp);
    }

    let (half, middle) = SKYLIGHT;
    zone.baked.rects.push(
        RectAreaLight::new(
            Vec3::new(middle.x, CEILING - 0.02, middle.y),
            0xdfe9f2,
            9.0,
            half.x,
            half.y,
        )
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    // Some of the evening comes in through the open front of the building behind the arrival.
    zone.baked.rects.push(RectAreaLight::new(
        Vec3::new(0.0, 3.0, SOUTH - 0.5),
        0xffe6c4,
        1.1,
        4.5,
        1.0,
    ));
    zone.bake = BakeSpec::default().with_texels_per_unit(12.0).with_volume(
        Vec3::new(-WIDE + 0.35, 0.35, BACK + 0.45),
        Vec3::new(WIDE - 0.35, CEILING - 0.4, SOUTH - 0.4),
    );
    zone.bake.probe_lit = probe_lit;
    zone.post = look::with_shafts(look::base().with_exposure(1.0), 0.55, 0.022);
    let _ = FRONT;
}

/// Sets the lamps to the year `hotel` is in.
pub fn draw(scene: &mut Scene, hotel: &Hotel) {
    let film = hotel.year == Year::Film;
    let beam = if film { &LAMP } else { &SUN };
    let lamps = [
        (KEY, beam.power),
        (RIM, if film { 260.0 } else { 0.0 }),
        (LOBBY, if film { 34.0 } else { 0.0 }),
    ];
    for (index, power) in lamps {
        if let Some(light) = scene.spot_lights_mut().get_mut(index) {
            light.intensity = power;
        }
    }
    if let Some(key) = scene.spot_lights_mut().get_mut(KEY) {
        key.position = beam.from;
        key.direction = (beam.to - beam.from).normalize_or(Vec3::NEG_Y);
        key.color = LinearColour::of(beam.colour);
        (key.inner_angle, key.outer_angle) = (beam.half * 0.7, beam.half);
    }
    for (light, cell) in scene.point_lights_mut().iter_mut().zip(Cell::ALL) {
        let swing = hotel.swings[cell as usize].angle.length();
        light.intensity = if film {
            5.5 * (1.0 - 0.25 * swing)
        } else {
            0.0
        };
    }
}

/// Colours the lights are set to.
struct LinearColour;

impl LinearColour {
    fn of(hex: u32) -> [f32; 3] {
        StandardMaterial::from_hex(hex).color
    }
}
