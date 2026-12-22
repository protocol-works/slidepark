//! The projection box on the roof of the tiny cinema, with the reel that has the size of a button.

use relic::prelude::*;

use super::buildings::window;
use super::ground::{CINEMA, on};
use super::park::{Kind, Pile};
use super::small::Small;

const LEVEL: Quat = Quat::IDENTITY;

/// Where the tiny reel stands on the roof of the cinema's projection box, and how big it is.
pub fn reel_at() -> Vec3 {
    on(CINEMA) + BOX + Vec3::new(0.0, BOX_HALF.y + 0.012 + REEL_R, 0.0)
}
/// See [`reel_at`].
pub const REEL_R: f32 = 0.055;
/// How it leans back, so that whoever stands at the table sees its face.
pub const REEL_LEAN: Quat = Quat::from_xyzw(-0.17365, 0.0, 0.0, 0.98481);
/// The projection box: its middle, from the foot of the cinema, and half its size.
pub const BOX: Vec3 = Vec3::new(0.122, 0.179, 0.196);
pub const BOX_HALF: Vec3 = Vec3::new(0.078, 0.027, 0.050);

/// The projection box over the back rows, with the reel as its sign, and a lamp that lights it.
pub fn build(pile: &mut Pile) {
    let foot = on(CINEMA);
    let at = |x: f32, y: f32, z: f32| foot + BOX + Vec3::new(x, y, z);
    let half = BOX_HALF;
    (pile.of(Kind::Render)).block(half * 2.0, 0.003, at(0.0, 0.0, 0.0), LEVEL);
    pile.of(Kind::White).block(
        Vec3::new(half.x * 2.0 + 0.014, 0.006, half.z * 2.0 + 0.014),
        0.002,
        at(0.0, half.y + 0.003, 0.0),
        LEVEL,
    );
    // Tarred, so that what stands on it stands out.
    pile.of(Kind::Dark).cuboid(
        Vec3::new(half.x * 2.0, 0.002, half.z * 2.0),
        at(0.0, half.y + 0.0065, 0.0),
        LEVEL,
    );
    // Its ports, that look down at the screen, and a window to the street.
    for x in [-0.030, 0.0, 0.030] {
        pile.of(Kind::Dark).cuboid(
            Vec3::new(0.013, 0.013, 0.002),
            at(x, 0.002, -half.z - 0.0005),
            LEVEL,
        );
    }
    for x in [-0.034, 0.034] {
        window(
            pile,
            at(x, 0.0, half.z + 0.001),
            LEVEL,
            Vec2::new(0.036, 0.026),
            false,
        );
    }
    let iron = pile.of(Kind::Iron);
    // Two posts carry what the walls do not.
    for z in [-0.040, 0.030] {
        let foot = at(-half.x + 0.006, 0.0, z);
        iron.rod(foot.with_y(foot.y - 0.17), foot, 0.0026, 6);
    }
    // The stand of the reel: a fork that holds it by its rim.
    let reel = reel_at();
    let turn = REEL_LEAN;
    for side in [-1.0, 1.0] {
        let hold = reel + turn * Vec3::new(side * 0.018, -REEL_R * 0.93, 0.0);
        iron.rod(at(side * 0.026, half.y, 0.0), hold, 0.0022, 6);
    }
    // The lamp on its bent arm.
    let bulb = lamp_at();
    iron.bent(
        &[
            at(0.052, half.y, 0.030),
            at(0.066, half.y + 0.060, 0.046),
            at(0.054, half.y + 0.130, 0.064),
            bulb + Vec3::new(0.004, 0.008, 0.0),
        ],
        0.0016,
        5,
    );
    let shade = [
        (0.014, -0.002),
        (0.0135, 0.0),
        (0.006, 0.009),
        (0.001, 0.010),
    ];
    iron.turned(&shade, 16, bulb, Quat::from_rotation_x(-0.5));
}

/// The lines of light round the top of the cinema: along both walls, up the steps of the front to
/// its fin, and round the canopy.
pub fn neon() -> MeshData {
    let foot = on(CINEMA);
    let mut glass = Small::new();
    let mut line = |points: &[Vec3]| {
        let at: Vec<Vec3> = points.iter().map(|p| foot + *p).collect();
        for pair in at.windows(2) {
            glass.rod(pair[0], pair[1], 0.0019, 6);
        }
    };
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.219;
        line(&[Vec3::new(x, 0.1545, -0.262), Vec3::new(x, 0.1545, 0.262)]);
        let z = 0.274;
        let steps = [
            (0.205, 0.152),
            (0.111, 0.152),
            (0.111, 0.172),
            (0.047, 0.172),
            (0.047, 0.194),
            (0.024, 0.194),
            (0.024, 0.232),
        ];
        line(&steps.map(|(x, y)| Vec3::new(side * x, y, z)));
        let (y, z) = (0.066, 0.313);
        line(&[
            Vec3::new(0.0, y, z),
            Vec3::new(side * 0.124, y, z),
            Vec3::new(side * 0.131, y, 0.270),
        ]);
    }
    line(&[
        Vec3::new(-0.205, 0.1745, -0.262),
        Vec3::new(0.205, 0.1745, -0.262),
    ]);
    glass.mesh()
}

/// The bulb of the lamp over the tiny reel.
pub fn lamp_at() -> Vec3 {
    on(CINEMA) + BOX + Vec3::new(0.022, BOX_HALF.y + 0.126, 0.068)
}
