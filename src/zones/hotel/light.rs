//! The light of either year: a low sun through the skylight today, and in 1936 a studio lamp on a
//! stand, another one behind, and a lamp in every room.

use relic::prelude::*;

use super::fittings;
use super::plan::{BACK, CEILING, Cell, SOUTH, WIDE};
use super::shell::SKYLIGHT;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit;
use crate::look;
use crate::zone::{BakeSpec, Zone};

/// The one lamp that casts shadows: the sun today, the key light in 1936.
const KEY: usize = 0;
/// The one that somebody up there keeps on the piano, and one for the lobby.
const RIM: usize = 1;
const LOBBY: usize = 2;

/// Where the one on the piano hangs.
pub const FOLLOW: Vec3 = Vec3::new(-0.6, 12.9, 5.4);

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
/// One hard lamp over the glass of the roof, high up on the right: it lights the floors near the
/// front and the faces of things, and leaves the backs of the rooms to themselves.
const LAMP: Beam = Beam {
    from: Vec3::new(6.0, 26.5, 8.5),
    to: Vec3::new(-1.6, 5.0, -5.4),
    colour: 0xffffff,
    power: 7000.0,
    half: 0.30,
};
/// How bright the lamp of a room is: no two are alike, all are well under the lamp over the roof,
/// and the one behind the piano, on the pale fan of the bandstand, is the brightest.
const fn lamp(cell: Cell) -> f32 {
    match cell {
        Cell::Bar => 3.4,
        Cell::Safe => 2.0,
        Cell::Desk => 8.0,
        Cell::Study => 2.4,
        Cell::Band => 5.6,
        Cell::Parlour => 4.2,
        Cell::Bed => 2.4,
        Cell::Ball => 2.5,
        Cell::Loft => 4.2,
    }
}

/// Lights `zone` and says how its light is baked.
pub fn set(zone: &mut Zone, probe_lit: Vec<NodeId>) {
    let spot = |beam: &Beam| {
        SpotLight::look_at(beam.from, beam.to, beam.colour, beam.power, 60.0, beam.half)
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

    // And one each for the tea and the bath, and two for the gallery.
    let gallery = [-2.6_f32, 3.4].map(|x| Vec3::new(x, 7.3, 5.7));
    for at in [fittings::tea_light(), fittings::bath_light()]
        .into_iter()
        .chain(gallery)
    {
        let mut lamp = PointLight::new(at, 0xffe2b4, 1.0, 4.8);
        lamp.intensity = 0.0;
        zone.scene.add_point_light(lamp);
    }

    zone.scene.set_environment(Some(
        EnvironmentConfig::new(lobby_environment())
            .with_intensity(0.55)
            .with_background_intensity(0.0),
    ));
    zone.scene.set_studio_fill_intensity(0.0);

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
    zone.bake.film_lamps = BAKED;
    zone.post = look::with_shafts(look::base().with_exposure(1.0), 0.3, 0.0028);
}

/// What polished things reflect where there is nothing better: a dark hall, a bright roof light and
/// rows of lamps to the north, three tall windows to the south.
fn lobby_environment() -> EnvironmentMap {
    const W: u32 = 256;
    const H: u32 = 128;
    use std::f32::consts::{PI, TAU};
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for j in 0..H {
        let polar = (j as f32 + 0.5) / H as f32 * PI;
        for i in 0..W {
            let turn = (i as f32 + 0.5) / W as f32 * TAU;
            let d = Vec3::new(
                polar.sin() * turn.cos(),
                polar.cos(),
                polar.sin() * turn.sin(),
            );
            let mut rgb = Vec3::splat(0.035 + 0.03 * d.y.max(0.0));
            if d.y > 0.25 {
                let at = Vec2::new(d.x, d.z) / d.y;
                let bars = (at.x * 4.0).fract().abs() > 0.08 && (at.y * 3.0).fract().abs() > 0.1;
                if at.x.abs() < 0.8 && at.y.abs() < 0.55 && bars {
                    rgb = Vec3::new(2.3, 2.4, 2.5);
                }
            }
            if d.z < -0.2 {
                // Three storeys of lit rooms, with a lamp in each.
                let at = Vec2::new(d.x, d.y) / -d.z;
                let (column, row) = ((at.x + 1.5).rem_euclid(1.0), (at.y + 0.3).rem_euclid(0.62));
                if at.x.abs() < 1.5 && (-0.3..1.56).contains(&at.y) {
                    let frame = !(0.05..0.95).contains(&column) || !(0.05..0.57).contains(&row);
                    let lamp = Vec2::new(column - 0.5, row - 0.42).length();
                    let glow = 0.25 + 5.0 * (-(lamp / 0.07).powi(2)).exp();
                    rgb = Vec3::new(1.0, 0.86, 0.66) * if frame { 0.03 } else { glow };
                }
            }
            if d.z > 0.2 {
                let at = Vec2::new(d.x, d.y) / d.z;
                let near = ((at.x / 0.62).round() * 0.62).clamp(-0.62, 0.62);
                if (at.x - near).abs() < 0.12 && (0.15..0.75).contains(&at.y) {
                    rgb = Vec3::new(1.9, 1.5, 1.05);
                }
            }
            pixels.push(rgb.to_array());
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// Sets the lamps to the year `hotel` is in.
pub fn draw(scene: &mut Scene, hotel: &Hotel) {
    let film = hotel.year == Year::Film;
    let beam = if film { &LAMP } else { &SUN };
    let lamps = [
        (KEY, beam.power),
        (RIM, hotel.beam),
        (LOBBY, if film { 130.0 } else { 0.0 }),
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
        // Today it is the sun.
        let colour = if film { 0xffffff } else { 0xffcf8c };
        rim.color = LinearColour::of(colour);
        rim.direction = (hotel.lit - rim.position).normalize_or(Vec3::NEG_Y);
    }
    // What gets its colour back today glows for a moment: with a lamp that has nothing else to do then.
    let (at, since) = hotel.flush;
    let glows = if film {
        0.0
    } else {
        5.0 * (-since * 2.6).exp() * (since * 9.0).min(1.0)
    };
    let (awake, glow) = (
        super::bed::burns(hotel.alarm),
        super::bandstand::glow(hotel),
    );
    // A safe has a lamp inside, as an icebox has, and the door has just come off the switch.
    let sprung = hotel.sprung.map(|t| t - 0.2).filter(|t| *t > 0.0);
    for (index, light) in scene.point_lights_mut().iter_mut().enumerate() {
        let swing = hotel.swings.get(index).map_or(0.0, |s| s.angle.length());
        let power = Cell::ALL.get(index).map_or(
            // Tea, bath, then the gallery.
            match index.checked_sub(Cell::ALL.len()) {
                Some(0) => 4.6,
                Some(1) => 2.7,
                _ => 15.0,
            },
            |cell| match cell {
                // The one beside the bed is out until somebody drops in.
                Cell::Bed if awake => 11.0,
                Cell::Bed => 1.7,
                Cell::Band => lamp(*cell) * (1.0 + 1.1 * glow),
                Cell::Safe => sprung.map_or(lamp(*cell), |t| 7.0 + 11.0 * (-t * 1.6).exp()),
                _ => lamp(*cell),
            },
        );
        if index == Cell::Safe as usize {
            light.position = if sprung.is_some() {
                super::safe::REEL + Vec3::new(0.0, 0.25, 0.55)
            } else {
                fittings::light(Cell::Safe)
            };
        }
        if index == Cell::Bed as usize {
            light.position = if awake {
                super::bed::light()
            } else {
                fittings::light(Cell::Bed)
            };
        }
        // Two of them stand over the gallery, where today the sun leaves nothing but black.
        let over = index >= Cell::ALL.len() + 2;
        light.intensity = match (film, over) {
            (true, _) => power * (1.0 - 0.25 * swing),
            (false, true) => 3.0,
            _ => 0.0,
        };
        if index == 0 {
            light.position = if film {
                fittings::light(Cell::Bar)
            } else {
                at + Vec3::Y * 0.3
            };
            light.color = LinearColour::of(if film { 0xffe2b4 } else { 0xff8a3c });
            if !film {
                light.intensity = if glows > 0.01 { glows } else { 0.0 };
            }
        }
    }
}

/// The lights of 1936 that are baked. The lamp beside the bed is another one while somebody is awake
/// there, and so is that of the safe once its door is off.
const BAKED: &[fn(&mut Scene) -> f32] = &[
    |scene| at_rest(scene, None, true),
    |scene| at_rest(scene, None, false),
    |scene| at_rest(scene, Some(60.0), true),
    |scene| at_rest(scene, Some(60.0), false),
];

/// Sets the lamps to 1936 with nobody about: all of them but the one that follows the pianist.
/// `sprung` is how long the safe has been open, and `bed` whether the lamp there is one of them.
fn at_rest(scene: &mut Scene, sprung: Option<f32>, bed: bool) -> f32 {
    let mut hotel = Hotel::default();
    (hotel.year, hotel.sprung) = (Year::Film, sprung);
    draw(scene, &hotel);
    if let Some(rim) = scene.spot_lights_mut().get_mut(RIM) {
        rim.intensity = 0.0;
    }
    if let Some(lamp) = scene.point_lights_mut().get_mut(Cell::Bed as usize) {
        lamp.intensity *= f32::from(u8::from(bed));
    }
    // The ivy and the rubble of today are not there to stand in the light.
    kit::lets_light_through(scene, |name| name.contains(super::kit::TODAY));
    1.0
}

/// Colours the lights are set to.
struct LinearColour;

impl LinearColour {
    fn of(hex: u32) -> [f32; 3] {
        StandardMaterial::from_hex(hex).color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lamp that is baked in one place and burns in another would shine at both.
    #[test]
    fn a_light_of_1936_has_no_lamp_that_has_been_moved() {
        let lit = |sprung: Option<f32>, awake: bool| {
            let mut scene = crate::zone::blank_scene(0);
            let mut zone = Zone::new(
                scene.clone(),
                crate::zone::Pose::facing(Vec3::ZERO, Vec3::Z),
                crate::zone::Exit::new(Vec3::ZERO, Vec3::Z, 0.0),
            );
            set(&mut zone, Vec::new());
            std::mem::swap(&mut scene, &mut zone.scene);
            let mut hotel = Hotel::default();
            (hotel.year, hotel.sprung) = (Year::Film, sprung);
            if awake {
                let on = |t: &f32| super::super::bed::burns(Some(*t));
                hotel.alarm = (0..200).map(|t| t as f32 * 0.1).find(on);
                assert!(hotel.alarm.is_some());
            }
            draw(&mut scene, &hotel);
            scene
        };
        for (sprung, awake) in [
            (None, false),
            (None, true),
            (Some(9.0), false),
            (Some(9.0), true),
        ] {
            let now = lit(sprung, awake);
            let fits = BAKED.iter().any(|lamps| {
                let mut baked = now.clone();
                lamps(&mut baked);
                (baked.point_lights().iter().zip(now.point_lights())).all(|(baked, now)| {
                    baked.intensity == 0.0
                        || baked.position == now.position && now.intensity >= baked.intensity * 0.5
                })
            });
            assert!(fits, "{sprung:?} {awake}");
        }
    }
}
