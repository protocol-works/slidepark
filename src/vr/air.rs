//! The air of the third lap's rooms on the headset. On a flat screen light hangs in it, which needs
//! a march through the room for every pixel. Without it whatever no lamp reaches is black. A little
//! fog, which costs next to nothing, gives the far side of a room back its greys.

use relic::prelude::*;

use crate::film::Filmed;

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

/// The air that was put into a scene: what it had before, and what it has instead.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Filled(Option<(Option<Fog>, Fog)>);

impl Filled {
    /// Fills the scene called `name` with the air of the year it is in.
    pub fn fill(&mut self, scene: &mut Scene, name: &str) {
        let Some(air) = Air::of(name) else {
            return;
        };
        let color = if scene.in_film() {
            Some(air.film)
        } else {
            air.today
        };
        let before = self.before(scene);
        self.0 = color.map(|color| {
            let fog = Fog::from_linear(color, air.near, air.far);
            scene.fog = Some(fog);
            (before, fog)
        });
    }

    /// Lets it out again.
    pub fn clear(&mut self, scene: &mut Scene) {
        scene.fog = self.before(scene);
        self.0 = None;
    }

    /// The fog that `scene` has without this, or that the game has given it since.
    fn before(&self, scene: &Scene) -> Option<Fog> {
        let same = |a: Fog, b: Fog| (a.color, a.near, a.far) == (b.color, b.near, b.far);
        match self.0 {
            Some((before, filled)) if scene.fog.is_some_and(|now| same(now, filled)) => before,
            _ => scene.fog,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::film::Film;
    use crate::zone::blank_scene;

    #[test]
    fn only_rooms_with_light_in_the_air_have_any() {
        let mut scene = blank_scene(0);
        let mut air = Filled::default();
        air.fill(&mut scene, "whale");
        assert!(scene.fog.is_none());
        air.fill(&mut scene, "hotel");
        let today = scene.fog.expect("air").color;
        scene.set_film(Some(Film::default()));
        air.fill(&mut scene, "hotel");
        let film = scene.fog.expect("air").color;
        assert!(today[0] > today[2] && film[0] == film[2]);
        air.clear(&mut scene);
        assert!(scene.fog.is_none());
    }

    #[test]
    fn the_fog_of_the_game_comes_back() {
        let mut scene = blank_scene(0);
        scene.set_film(Some(Film::default()));
        let own = |at: f32| Some(Fog::from_linear([0.2; 3], at, 50.0));
        let mut air = Filled::default();
        for at in [1.0, 2.0] {
            // The room sets it once, and it is replaced frame after frame.
            scene.fog = own(at);
            for _ in 0..3 {
                air.fill(&mut scene, "pier");
                assert_ne!(scene.fog, own(at));
            }
        }
        air.clear(&mut scene);
        assert_eq!(scene.fog, own(2.0));
        air.clear(&mut scene);
        assert_eq!(scene.fog, own(2.0));
    }
}
