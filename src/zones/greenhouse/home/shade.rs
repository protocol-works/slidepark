//! What keeps the evening sun out of the house while the water stands over it: the water. Level
//! sheets at its height, all round the house and nowhere in it, that throw a shadow and are never
//! seen, for they have no underside. So the sun comes in over the line as that goes down the glass,
//! beam by beam, and everything that answers to shadows answers to it.

use relic::prelude::*;

use super::super::HALF_L;
use super::course::{RIDGE, half_wide};

/// What they are called.
pub const SHADE: &str = "home-shade";
/// How far they reach from the house.
const REACH: f32 = 70.0;
/// Below the sill they have nothing more to keep out, and the eye might come over them.
const DONE: f32 = 1.3;

/// A sheet a metre square that looks up, from its corner.
fn sheet() -> MeshData {
    let corner = |x: f32, z: f32| Vertex::new([x, 0.0, z], [0.0, 1.0, 0.0], [x, z]);
    MeshData::new(
        vec![
            corner(0.0, 0.0),
            corner(0.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, 0.0),
        ],
        vec![0, 1, 2, 0, 2, 3],
    )
}

/// The sheets: one on the sun's side of the house, one beyond its far gable, one behind it.
pub fn meshes(dark: StandardMaterial) -> [Mesh; 3] {
    [0; 3].map(|_| {
        Mesh::new(Geometry::custom(sheet()), dark)
            .with_name(SHADE)
            .with_reflect_in_mirrors(false)
    })
}

/// Where each of them lies when the water stands at `level`: its corner and its size.
pub fn lies(level: f32) -> Option<[(Vec3, Vec3); 3]> {
    if level < DONE {
        return None;
    }
    // Over the ridge there is no gap between them.
    let half = if level < RIDGE {
        half_wide(level) + 0.06
    } else {
        0.0
    };
    let long = HALF_L + 0.06;
    Some([
        (
            Vec3::new(half, level, -REACH),
            Vec3::new(REACH, 1.0, REACH + 20.0),
        ),
        (
            Vec3::new(-REACH, level, -REACH),
            Vec3::new(REACH + half, 1.0, REACH - long),
        ),
        (
            Vec3::new(-REACH, level, -long),
            Vec3::new(REACH - half, 1.0, long + 20.0),
        ),
    ])
}

#[cfg(test)]
mod tests {
    use super::super::super::{HALF_W, sun_direction};
    use super::*;

    fn keeps_off(p: Vec3, level: f32) -> bool {
        let up = p + sun_direction() * ((level - p.y) / sun_direction().y);
        lies(level).is_some_and(|all| {
            (all.iter()).any(|(at, size)| {
                let q = (up - *at) / *size;
                (0.0..=1.0).contains(&q.x) && (0.0..=1.0).contains(&q.z)
            })
        })
    }

    #[test]
    fn the_sun_comes_in_over_the_water_and_not_through_it() {
        let places = [
            Vec3::new(-2.0, 0.2, 0.0),
            Vec3::new(1.5, 1.6, -13.0),
            Vec3::new(-HALF_W + 0.2, 3.0, 13.0),
            Vec3::new(-4.0, 8.0, -3.0),
        ];
        for p in places {
            assert!(keeps_off(p, RIDGE + 0.2), "{p}");
            assert!(!keeps_off(p, DONE - 0.01), "{p}");
        }
        // High up by the ridge first, then the far side of the vault, the floor last.
        assert!(!keeps_off(places[3], 8.6) && keeps_off(places[0], 8.6));
        assert!(!keeps_off(places[0], 2.0));
    }
}
