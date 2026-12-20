//! The sun behind the hall's windows. The clock says three in the morning at every visit, and every
//! time the sun stands somewhere else: at first light, at noon, behind water, at the end of the
//! evening. When the hall is being kind there is none, and one lamp is what there is to see. The
//! shadows are live, and so is what the light does once it has landed, for the bake knows only the
//! sky in the windows.

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use super::HALF_X;
use super::pools::PUDDLES;

/// Lights that stand for what the sunlit places throw back into the room.
const PATCHES: usize = 2;

/// What a sunlit wall is as bright as in the puddles, for a sun of strength one.
const IN_PUDDLES: f32 = 0.11;

/// Where the sun stands at a visit, and what it does to the room.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hour {
    /// Degrees over the horizon, and from due west towards the near wall.
    high: f32,
    round: f32,
    colour: u32,
    strength: f32,
    /// The sky in the glass, and how bright that is.
    sky: u32,
    glow: f32,
    /// How bright the baked light is.
    pub baked: f32,
    /// What comes back off the places it falls on: where, in which colour, how strongly.
    patches: [(Vec3, u32, f32); PATCHES],
    /// How brightly the wide glow of [`sheen`] goes with it.
    sheen: f32,
}

/// The four visits.
const VISITS: [Hour; 4] = [
    // First light: in by the sill, all the way down the hall and across the mouths.
    Hour {
        high: 7.6,
        round: 15.0,
        colour: 0xffc27a,
        strength: 15.0,
        sky: 0xc9d8e2,
        glow: 1.5,
        baked: 1.65,
        patches: [
            (Vec3::new(-6.5, 1.9, -6.2), 0xffc48a, 1.8),
            (Vec3::ZERO, 0xffc48a, 0.0),
        ],
        sheen: 0.5,
    },
    // Noon: five hard patches under the windows, in the film of water.
    Hour {
        high: 30.0,
        round: 12.0,
        colour: 0xfff3dc,
        strength: 7.0,
        sky: 0xbfd6ee,
        glow: 2.3,
        baked: 1.45,
        patches: [
            (Vec3::new(-10.4, 0.6, -5.0), 0xfff0d8, 4.2),
            (Vec3::new(-10.4, 0.6, 0.6), 0xfff0d8, 3.4),
        ],
        sheen: 0.0,
    },
    // The same water outside as in here, and the sun somewhere over both.
    Hour {
        high: 10.5,
        round: 15.0,
        colour: 0x8fe0c8,
        strength: 24.0,
        sky: 0x9fd8d0,
        glow: 1.5,
        baked: 1.2,
        patches: [
            (Vec3::new(-8.0, 1.2, -4.8), 0x7fd8c0, 2.0),
            (Vec3::new(0.6, 1.3, -1.0), 0x7fd8c0, 4.4),
        ],
        sheen: 0.0,
    },
    // The end of an evening: as far as the tenth slide, and red.
    Hour {
        high: 4.2,
        round: 13.0,
        colour: 0xff8246,
        strength: 15.0,
        sky: 0xb06a5c,
        glow: 1.2,
        baked: 1.0,
        patches: [
            // Off the lit slides back on to the floor, where the shoes stand.
            (Vec3::new(-0.6, 1.5, -2.4), 0xff9058, 4.6),
            (Vec3::new(11.0, 1.4, -4.6), 0xff8048, 2.6),
        ],
        sheen: 0.0,
    },
];

/// When the hall is being kind: night, or as good as.
const KIND: Hour = Hour {
    high: 10.0,
    round: 20.0,
    colour: 0x8fa8c8,
    strength: 0.0,
    sky: 0x51657a,
    glow: 0.12,
    baked: 0.42,
    patches: [(Vec3::ZERO, 0x8fa8c8, 0.0); PATCHES],
    sheen: 0.0,
};

/// A Sunday in August, about two.
const AUGUST: Hour = Hour {
    high: 17.0,
    round: 14.0,
    colour: 0xfff0d2,
    strength: 9.0,
    sky: 0xa9d2f4,
    glow: 3.4,
    baked: 3.0,
    patches: [
        (Vec3::new(-10.0, 0.7, -5.2), 0xfff0d8, 2.4),
        (Vec3::new(-10.0, 0.7, 0.4), 0xfff0d8, 2.4),
    ],
    sheen: 0.0,
};

/// The hour at `visit`, from `0`.
pub(super) fn hour(visit: usize, mercy: bool, then: bool) -> &'static Hour {
    match (then, mercy) {
        (true, _) => &AUGUST,
        (false, true) => &KIND,
        (false, false) => &VISITS[visit.min(VISITS.len() - 1)],
    }
}

fn linear(hex: u32) -> [f32; 3] {
    srgb_to_linear(hex_rgb(hex))
}

impl Hour {
    /// The way to the sun.
    pub fn way(&self) -> Vec3 {
        let (high, round) = (self.high.to_radians(), self.round.to_radians());
        Vec3::new(
            -high.cos() * round.cos(),
            high.sin(),
            high.cos() * round.sin(),
        )
    }

    /// The light in the windows as a wet thing mirrors it.
    pub fn glass(&self) -> [f32; 4] {
        let [r, g, b] = linear(self.sky).map(|c| c * self.glow);
        [r, g, b, self.strength]
    }
}

/// What shows the hour: the sun itself, the light off what it falls on, and the glass.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sun {
    /// Index of the first live light of the patches.
    patches: usize,
    glass: NodeId,
    puddles: [NodeId; PUDDLES],
}

/// What comes back off the sunlit slides on to the floor before them, as wide as the row of them: a
/// point would stand in every ripple as a lamp, and the end of a short panel as a straight edge. Added after the bake, whose key knows every light.
pub(super) fn sheen(scene: &mut Scene) {
    let (at, to) = (Vec3::new(0.0, 2.1, -3.2), Vec3::new(0.0, 0.0, 0.6));
    scene.add_rect_area_light(RectAreaLight::look_at(
        at,
        to,
        0xffc48a,
        0.0,
        2.0 * HALF_X,
        1.4,
    ));
}

impl Sun {
    /// Adds the lights, none of which the bake is to know.
    pub fn build(scene: &mut Scene, glass: NodeId, puddles: [NodeId; PUDDLES]) -> Self {
        let patches = scene.point_lights().len();
        for _ in 0..PATCHES {
            scene.add_point_light(PointLight::new(Vec3::Y, 0xffffff, 0.0, 9.0));
        }
        scene.directional_light = DirectionalLight::new(VISITS[0].way(), 0.0)
            .with_cast_shadow(true)
            .with_shadow_extent(16.0)
            .with_shadow_bias(0.0011)
            .with_shadow_light_radius(0.055);
        Self {
            patches,
            glass,
            puddles,
        }
    }

    /// Shows `hour`, with the water outside standing at `level` if the hall is full.
    pub fn show(self, scene: &mut Scene, hour: &Hour, level: Option<f32>, then: bool) {
        let sun = &mut scene.directional_light;
        sun.direction = hour.way();
        sun.color = linear(hour.colour);
        sun.intensity = hour.strength;
        for (k, (at, colour, strength)) in hour.patches.into_iter().enumerate() {
            if let Some(light) = scene.point_lights_mut().get_mut(self.patches + k) {
                light.position = at;
                light.color = linear(colour);
                light.intensity = strength;
            }
        }
        if let Some(panel) = scene.rect_area_lights_mut().first_mut() {
            panel.intensity = hour.sheen;
        }
        for node in self.puddles {
            if let Some(shader) = scene.shader_mut(node) {
                let way = hour.way();
                shader.uniforms[14] = [way.x, way.y, way.z, hour.strength * IN_PUDDLES];
                let [r, g, b] = linear(hour.colour);
                shader.uniforms[15] = [r, g, b, 0.0];
            }
        }
        if let Some(shader) = scene.shader_mut(self.glass) {
            let [r, g, b] = linear(hour.sky);
            shader.uniforms[0] = [r, g, b, hour.glow];
            let way = hour.way();
            let burns = hour.strength * 0.16;
            shader.uniforms[1] = [way.x, way.y, way.z, burns];
            let clean = if then { 1.0 } else { 0.0 };
            shader.uniforms[2] = [level.unwrap_or(-9.0), clean, 0.0, 0.0];
            let [r, g, b] = linear(hour.colour);
            shader.uniforms[3] = [r, g, b, 0.0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zones::hall::{BACK, NEAR, panes};

    /// Every visit has its own sun; it stands in the west, and comes in from the near side, where
    /// the room has an outside to keep it off.
    #[test]
    fn the_sun_is_never_where_it_was_and_always_behind_the_windows() {
        for (k, hour) in VISITS.iter().chain([&AUGUST]).enumerate() {
            let way = hour.way();
            assert!(way.x < -0.7 && way.y > 0.05 && way.z >= 0.0, "{k}: {way}");
            for other in &VISITS[..k.min(VISITS.len())] {
                assert!(way.angle_between(other.way()).to_degrees() > 2.0, "{k}");
            }
            // It falls into the room: from the middle of a window it gets in as far as a metre.
            let from = Vec3::new(-HALF_X, (panes::SILL + panes::HEAD) * 0.5, panes::FIRST);
            let lands = from - way * (from.y / way.y);
            assert!(lands.x > -HALF_X + 1.0, "{k} lands at {lands}");
        }
        assert!(hour(0, true, false).strength == 0.0);
        const { assert!(BACK < NEAR) };
    }
}
