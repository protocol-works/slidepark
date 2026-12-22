//! The light of either year: a low sun through the skylight today, and in 1936 a studio lamp on a
//! stand, another one behind, and a lamp in every room.

use relic::prelude::*;

use super::fittings;
use super::plan::{BACK, CEILING, Cell, SOUTH, WIDE};
use super::shell::SKYLIGHT;
use super::state::{Hotel, Piano};
use crate::interact::film::Year;
use crate::look;
use crate::zone::{BakeSpec, Zone};

/// The one lamp that casts shadows: the sun today, the key light in 1936.
const KEY: usize = 0;
/// The one that somebody up there keeps on the piano, and one for the lobby.
const RIM: usize = 1;
const LOBBY: usize = 2;

/// Where the one on the piano hangs.
const FOLLOW: Vec3 = Vec3::new(-0.6, 12.9, 5.4);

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
    power: 3800.0,
    half: 0.34,
};
const LAMP: Beam = Beam {
    from: Vec3::new(6.8, 13.4, -2.9),
    to: Vec3::new(-3.4, 3.6, -6.4),
    colour: 0xffffff,
    power: 760.0,
    half: 0.6,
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
    let rim = dark(FOLLOW, super::plan::PERCH, 0.16);
    zone.scene.add_spot_light(rim);
    let lobby = dark(Vec3::new(6.0, 4.2, 6.2), Vec3::new(-3.6, 0.4, 0.8), 0.95);
    zone.scene.add_spot_light(lobby);
    for cell in Cell::ALL {
        let mut lamp = PointLight::new(fittings::light(cell), 0xffe2b4, 1.0, 5.2);
        lamp.intensity = 0.0;
        zone.scene.add_point_light(lamp);
    }

    // And one each for the tea and the bath.
    for at in [fittings::tea_light(), fittings::bath_light()] {
        let mut lamp = PointLight::new(at, 0xffe2b4, 1.0, 4.2);
        lamp.intensity = 0.0;
        zone.scene.add_point_light(lamp);
    }

    let (half, middle) = SKYLIGHT;
    zone.baked.rects.push(
        RectAreaLight::new(
            Vec3::new(middle.x, CEILING - 0.02, middle.y),
            0xdfe9f2,
            11.0,
            half.x,
            half.y,
        )
        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    // The evening in the three windows over the gallery.
    for (at, half) in super::shell::windows() {
        let light = RectAreaLight::new(at - Vec3::Z * 0.12, 0xffc98c, 7.0, half.x, half.y);
        zone.baked.rects.push(light);
    }
    zone.bake = BakeSpec::default().with_texels_per_unit(12.0).with_volume(
        Vec3::new(-WIDE + 0.35, 0.35, BACK + 0.45),
        Vec3::new(WIDE - 0.35, CEILING - 0.4, SOUTH - 0.4),
    );
    zone.bake.probe_lit = probe_lit;
    zone.post = look::with_shafts(look::base().with_exposure(1.0), 0.6, 0.0035);
}

/// Sets the lamps to the year `hotel` is in.
pub fn draw(scene: &mut Scene, hotel: &Hotel) {
    let film = hotel.year == Year::Film;
    let beam = if film { &LAMP } else { &SUN };
    // It is up once there is something to follow.
    let follow = match (film, hotel.piano) {
        (false, _) => 0.0,
        (true, Piano::Hangs) => 170.0,
        (true, Piano::Beat(t)) => 170.0 + 700.0 * t,
        (true, _) => 760.0,
    };
    let lamps = [
        (KEY, beam.power),
        (RIM, follow),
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
    if let Some(rim) = scene.spot_lights_mut().get_mut(RIM) {
        rim.direction = (hotel.piano_at.position - rim.position).normalize_or(Vec3::NEG_Y);
    }
    for (index, light) in scene.point_lights_mut().iter_mut().enumerate() {
        let swing = hotel.swings.get(index).map_or(0.0, |s| s.angle.length());
        light.intensity = if film {
            8.0 * (1.0 - 0.25 * swing)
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
