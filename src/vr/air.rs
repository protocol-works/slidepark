//! The air of the third lap's rooms on the headset. On a flat screen light hangs in it, which needs
//! a march through the room for every pixel. Without it whatever no lamp reaches is black. A little
//! fog, which costs next to nothing, gives the far side of a room back its greys.

use relic::prelude::*;

/// How much light the air has in it, in the film and today: its colour (linear), and from where to
/// where it gets denser. Without one for today the game's own stays.
struct Air {
    film: [f32; 3],
    today: Option<[f32; 3]>,
    near: f32,
    far: f32,
}

impl Air {
    fn of(name: &str) -> Option<Self> {
        let air = |film: f32, today: Option<[f32; 3]>, near: f32, far: f32| Self {
            film: [film; 3],
            today,
            near,
            far,
        };
        match name {
            "hotel" => Some(air(0.13, Some([0.070, 0.052, 0.030]), 2.5, 60.0)),
            "house" => Some(air(0.11, Some([0.050, 0.044, 0.036]), 3.0, 75.0)),
            "pier" => Some(air(0.055, None, 4.0, 60.0)),
            _ => None,
        }
    }
}

/// Fills the scene called `name` with the air of the year it is in.
pub(super) fn fill(scene: &mut Scene, name: &str) {
    if let Some(air) = Air::of(name) {
        let color = if scene.film.is_some() {
            Some(air.film)
        } else {
            air.today
        };
        if let Some(color) = color {
            scene.fog = Some(Fog::from_linear(color, air.near, air.far));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::blank_scene;

    #[test]
    fn only_rooms_with_light_in_the_air_have_any() {
        let mut scene = blank_scene(0);
        fill(&mut scene, "whale");
        assert!(scene.fog.is_none());
        fill(&mut scene, "hotel");
        let today = scene.fog.expect("air").color;
        scene.set_film(Some(Film::default()));
        fill(&mut scene, "hotel");
        let film = scene.fog.expect("air").color;
        assert!(today[0] > today[2] && film[0] == film[2]);
    }
}
