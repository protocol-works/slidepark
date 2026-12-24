//! The evening outside: the sky over the cloud as it is on the last visit to Terminus, and that itself, below
//! and ahead, on the right.

use relic::prelude::*;

use super::super::super::late::station::Heavens;
use super::super::super::rail::Rail;
use super::{RIM, SHUT, WHOLE};
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::terminus::Distant;

/// How late it is at the rim and where the tube begins again: the evening falls on the way, to be nearly the night
/// that it is on the visit one comes to. And which that is.
const NIGHT: (f32, f32) = (0.33, 0.58);
const VISIT: usize = 3;
/// How far ahead of the end of the ride one would get off, how far to the right of it, where the gutter does not
/// hide it, and how far below.
const AHEAD: f32 = 35.0;
const ASIDE: f32 = 34.0;
const BELOW: f32 = 16.0;
/// By how much it is turned to the left against the way one goes: the tube at the end bends out of sight, and the
/// last light is behind the lamps this way.
const TURNED: f32 = 64.0;
/// From where on one can see out.
const SIGHT: f32 = 76.0;

pub struct Evening {
    heavens: Heavens,
    station: Distant,
    /// What the light outside is, before the walls of the bore take it.
    burns: f32,
}

/// Where Terminus is for `rail`.
pub fn place(rail: &Rail) -> Transform {
    let on = rail.tangent(WHOLE).with_y(0.0).normalize_or(Vec3::X);
    let (at, faces) = Distant::landing();
    let yaw = |way: Vec3| (-way.x).atan2(-way.z);
    let turn = Quat::from_rotation_y(yaw(on) - yaw(faces) + TURNED.to_radians());
    let lands = rail.position(WHOLE) + on * AHEAD + on.cross(Vec3::Y) * ASIDE - Vec3::Y * BELOW;
    Transform::from_translation(lands - turn * at).with_rotation(turn)
}

impl Evening {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Self> {
        let place = place(rail);
        let heavens = Heavens::placed(scene, ctx, place)?;
        let station = Distant::new(scene, ctx.assets, place, VISIT)?;
        Ok(Self {
            heavens,
            station,
            burns: 1.0,
        })
    }

    /// For a rider at `s`, who has so much of the sky round them as `out` says.
    pub fn show(&self, scene: &mut Scene, s: f32, out: f32, time: f32) {
        let night = NIGHT.0 + (NIGHT.1 - NIGHT.0) * smooth(RIM + 2.0, SHUT, s);
        self.heavens.show(scene, night, 0.4, time);
        let there = (SIGHT..SHUT + 4.0).contains(&s);
        let dusk = (self.heavens.west(), night);
        self.station.show(scene, there, self.burns, dusk, time);
        // In the bore there is lamplight on white tiles, and none of the last sun.
        scene.directional_light.intensity *= out * out;
        scene.environment_intensity = 0.16 + (scene.environment_intensity - 0.16) * out;
        if let Some(sky) = &mut scene.hemisphere_light {
            let mix = |own: [f32; 3], in_there: [f32; 3]| {
                Vec3::from(in_there).lerp(Vec3::from(own), out).to_array()
            };
            sky.sky_color = mix(sky.sky_color, [0.86, 0.92, 0.94]);
            sky.ground_color = mix(sky.ground_color, [0.74, 0.82, 0.82]);
            sky.intensity = 0.50 + (sky.intensity - 0.50) * out;
        }
        if let Some(fog) = &mut scene.fog {
            fog.near = 60.0;
            fog.far = 900.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::HORN;
    use super::super::tests::rail;
    use super::*;

    /// One sees it from the end of the bore on, on the right.
    #[test]
    fn terminus_is_ahead_and_below() {
        let rail = rail();
        let place = place(&rail);
        let (at, _) = Distant::landing();
        let on = rail.tangent(WHOLE).with_y(0.0).normalize();
        for s in [HORN, RIM, RIM + 15.0] {
            let to = place.position + place.rotation * at - rail.position(s);
            let on = rail.tangent(s).with_y(0.0).normalize();
            let aside = to.dot(on.cross(Vec3::Y)).atan2(to.dot(on)).to_degrees();
            let down = (-to.y / to.with_y(0.0).length()).atan().to_degrees();
            println!(
                "at {s}: {:.0} m, {down:.0} degrees down, {aside:.0} aside",
                to.length()
            );
            assert!((18.0..38.0).contains(&aside) && (8.0..24.0).contains(&down));
        }
        let west = Heavens::west_from(place);
        let aside = west.dot(on.cross(Vec3::Y)).atan2(west.dot(on)).to_degrees();
        println!("the last light is {aside:.0} degrees to the right");
        assert!((20.0..50.0).contains(&aside), "{aside}");
    }
}
