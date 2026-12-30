//! Who sits in the house: in 1936 coats, gloves and hats with nobody in them. Today only the hats
//! are left, in the air over the seats, and they have not noticed.

use relic::prelude::*;

use super::super::line::Line;
use super::cuts::Cut;
use super::hall::rise;
use super::{HALF, PIT, Show};
use crate::assets::uv;
use crate::film::Filmed;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::hash1;
use crate::zone::{BuildCtx, yaw_towards};
use crate::zones::guests::{Bearing, Crowd, Detail, Dress, Hat, Manner, Style};

/// How far apart rows and seats are, how far the first seat is from the middle, and how many there
/// are in a row on each side.
const ROW: f32 = 1.25;
const SEAT: f32 = 0.72;
const AISLE: f32 = 1.42;
const SEATS: u32 = 6;
/// How many of those, from the aisle, are looked at from an arm's length, and from a few metres.
const NEAR: (u32, u32) = (1, 3);
/// The first row, and how far before the wall with the lens the last one is.
const FIRST: f32 = 11.0;
const LAST: f32 = 4.5;
/// How far the rows keep off the frame of the film that jams, before it and behind it.
const OFF: (f32, f32) = (1.6, 2.6);

/// One of them.
struct Guest {
    manner: Manner,
    /// Where they are along the straight, and their own chance.
    x: f32,
    whim: f32,
    /// Whether they sit behind the film that jams, and get up for whoever comes through it.
    stands: bool,
}

/// Those who are looked at equally closely.
struct Block {
    crowd: Crowd,
    guests: Vec<Guest>,
    /// Everything of theirs but the hats.
    bodies: Vec<NodeId>,
}

impl Block {
    fn new(
        scene: &mut Scene,
        stuff: &Stuff,
        cast: Vec<((Dress, Style), Guest)>,
        detail: Detail,
    ) -> Self {
        let all: Vec<_> = (cast.iter())
            .map(|((dress, style), guest)| (*dress, *style, guest.manner))
            .collect();
        let crowd = Crowd::styled(scene, stuff, &all, detail);
        crowd.shade(scene, false);
        // A crowd makes its hats last, a crown and a band of each kind.
        let kinds = [Hat::Bowler, Hat::Top, Hat::Trilby, Hat::Cloche, Hat::Boater]
            .into_iter()
            .filter(|hat| all.iter().any(|(dress, _, _)| dress.hat == *hat))
            .count();
        let count = crowd.nodes().count().saturating_sub(2 * kinds);
        let bodies = crowd.nodes().take(count).collect();
        Self {
            crowd,
            guests: cast.into_iter().map(|(_, guest)| guest).collect(),
            bodies,
        }
    }
}

/// Those who came, in their seats.
pub(super) struct Audience {
    blocks: [Block; 3],
    /// Where the film jams, if it does.
    jam: Option<f32>,
    then: f32,
}

impl Audience {
    /// Seats them wherever none of the `cuts` stands. Every show has its own audience.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        line: &Line,
        show: Show,
        cuts: &[Cut],
    ) -> Self {
        let stuff = Stuff::new(ctx, scene);
        let last = show.glass() - LAST;
        let (mut near, mut middle, mut far) = (Vec::new(), Vec::new(), Vec::new());
        let mut chairs = Vec::new();
        let rows = ((last - FIRST) / ROW) as u32 + 1;
        for row in 0..rows {
            let x = FIRST + row as f32 * ROW;
            let jams = (show.jam()).is_some_and(|at| (at - OFF.0..at + OFF.1).contains(&x));
            if jams || cuts.iter().any(|cut| cut.stands_at(x)) {
                continue;
            }
            for k in 0..SEATS * 2 {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let z =
                    side * (AISLE + (k / 2) as f32 * SEAT + if row % 2 == 0 { 0.0 } else { 0.3 });
                if z.abs() > HALF - 1.75 {
                    continue;
                }
                let chance = |salt| hash1(row * 16 + k + show as u32 * 1009, salt);
                // Up the walls the floor rises.
                let feet = line.transform(Vec3::new(x, PIT + rise(z), z));
                chairs.push(feet.local_matrix());
                let stands = show.jam().is_some_and(|at| x > at);
                // Nobody who is going to get up has stayed at home.
                if chance(21) > if stands { 0.90 } else { 0.68 } {
                    continue;
                }
                let feet = feet.position;
                // They watch the film, which is where the ride comes from.
                let yaw = yaw_towards(feet, feet - line.along.with_y(0.0));
                let guest = Guest {
                    manner: Manner::new(feet, yaw, Bearing::Seated),
                    x,
                    whim: chance(31),
                    stands,
                };
                let dressed = dressed(&chance);
                if k / 2 < NEAR.0 {
                    near.push((dressed, guest));
                } else if k / 2 < NEAR.1 {
                    middle.push((dressed, guest));
                } else {
                    far.push(((dressed.0, Style::Coat), guest));
                }
            }
        }
        seats(scene, &stuff, &chairs);
        let blocks = [
            Block::new(scene, &stuff, near, Detail::Fine),
            Block::new(scene, &stuff, middle, Detail::Middle),
            Block::new(scene, &stuff, far, Detail::Plain),
        ];
        // The lens is behind them: it draws the edge of every brim.
        scene.directional_light.direction = (line.along + Vec3::Y * 0.10).normalize();
        scene.directional_light.color = [1.0, 0.86, 0.64];
        Self {
            blocks,
            jam: show.jam(),
            then: 0.0,
        }
    }

    /// What goes by on the trolley is the one thing in the house with colours: they turn after it,
    /// and here and there a hat is lifted. Whoever sits behind the film that burns gets up.
    pub(super) fn step(&mut self, scene: &mut Scene, line: &Line, x: f32, time: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        // Nobody sits in the light at the ends, where the change of scene is.
        let ends = ((x + 8.0).min(line.length() - x) / 4.0).clamp(0.0, 1.0);
        scene.ambient_light.intensity = 0.55 * ends;
        scene.directional_light.intensity = 3.4 * ends;
        scene.fog = (ends > 0.0).then(|| Fog::new(0x33291e, 4.0, 80.0));
        let film = scene.in_film();
        let rider = line.place().transform_point3(Vec3::new(x + 0.6, 0.0, 0.0));
        let up = self.jam.is_some_and(|at| x > at - 6.0);
        for block in &mut self.blocks {
            for guest in &mut block.guests {
                let ahead = guest.x - x;
                guest
                    .manner
                    .watch((-3.0..15.0).contains(&ahead).then_some(rider));
                if guest.stands {
                    guest.manner.rise(up);
                    // One hat after the other, and again for as long as somebody goes by.
                    if up && (0.0..4.0 + 9.0 * guest.whim).contains(&ahead) {
                        guest.manner.tip();
                    }
                } else if guest.whim < 0.16 && (4.5..6.0).contains(&ahead) {
                    guest.manner.tip();
                }
                guest.manner.step(dt);
            }
            let guests = &block.guests;
            block
                .crowd
                .draw(scene, |who| guests.get(who).map(|guest| guest.manner));
            if !film {
                for node in &block.bodies {
                    scene.set_visible(*node, false);
                }
            }
        }
    }
}

/// What somebody has on, for their `chance` with each salt.
fn dressed(chance: &dyn Fn(u32) -> f32) -> (Dress, Style) {
    let pick = |of: &[u32], salt| of[(chance(salt) * of.len() as f32) as usize % of.len()];
    let (style, hat) = match (chance(22) * 12.0) as u32 {
        0..=2 => (Style::Coat, Hat::Trilby),
        3 | 4 => (Style::Coat, Hat::Bowler),
        5 | 6 => (Style::Coat, Hat::Cloche),
        7 | 8 => (Style::Gown, Hat::Cloche),
        9 => (Style::Short, Hat::Bowler),
        _ => (Style::Short, Hat::Top),
    };
    let coat = match style {
        Style::Gown => pick(&[0x8c4a4e, 0x4f7a78, 0xa8905c, 0x74688e], 23),
        Style::Short => pick(&[0x3e3e48, 0x4a4038], 23),
        _ => pick(&[0x62626c, 0x7c6858, 0x4e6468, 0x8a8274], 23),
    };
    let felt = match hat {
        Hat::Top => 0x3c3836,
        _ => pick(&[0x4a4540, 0x85786a, 0xa89a84], 24),
    };
    (Dress { hat, coat, felt }, style)
}

/// Every seat of the house, its back to the lens, at `places`.
fn seats(scene: &mut Scene, stuff: &Stuff, places: &[Mat4]) {
    let turn = Quat::IDENTITY;
    let v = Vec3::new;
    // There are a great many of them: their edges are bevelled once and no more.
    let block = |parts: &mut Parts, size: Vec3, radius: f32, at: Vec3, turn: Quat| {
        parts.add(
            &uv::rounded_box_m(size, radius, 1),
            Mat4::from_rotation_translation(turn, at),
        );
    };
    let mut plush = Parts::new();
    block(
        &mut plush,
        v(0.46, 0.10, 0.50),
        0.03,
        v(0.02, 0.385, 0.0),
        turn,
    );
    block(
        &mut plush,
        v(0.09, 0.50, 0.50),
        0.035,
        v(0.27, 0.62, 0.0),
        Quat::from_rotation_z(-0.12),
    );
    // Curved bolster roll at the front of the cushion for a 1930s cinema profile.
    plush.rod(
        v(-0.19, 0.385, -0.23),
        v(-0.19, 0.385, 0.23),
        0.048,
        10,
    );
    let mut wood = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let z = side * 0.29;
        // Shaped armrest pad.
        block(
            &mut wood,
            v(0.44, 0.038, 0.060),
            0.014,
            v(0.02, 0.62, z),
            turn,
        );
        // Full-height Art Deco side standard extending below y=0 so outer seats ground into the
        // curved auditorium floor with zero floating gap.
        wood.cuboid(v(0.075, 0.84, 0.038), v(0.20, 0.20, z), turn);
        wood.cuboid(v(0.060, 0.84, 0.038), v(-0.13, 0.20, z), turn);
        // Lower side apron and weighted pedestal foot.
        wood.cuboid(v(0.38, 0.22, 0.026), v(0.035, 0.24, z), turn);
        wood.cuboid(v(0.44, 0.055, 0.075), v(0.035, -0.01, z), turn);
    }
    block(
        &mut wood,
        v(0.055, 0.055, 0.62),
        0.016,
        v(0.305, 0.89, 0.0),
        Quat::from_rotation_z(-0.12),
    );
    for (parts, look, name) in [
        (plush, stuff.matt(0x8a2a2c), "light-seats"),
        (wood, stuff.timber(0x6a4630), "light-seats-wood"),
    ] {
        let mut mesh =
            InstancedMesh::new(Geometry::custom(parts.mesh()), look, places.len().max(1))
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false);
        mesh.refit_matrices(|i, matrix| {
            *matrix = (places.get(i).copied()).unwrap_or(Mat4::from_scale(Vec3::splat(1e-4)));
        });
        scene.add_instanced_mesh(mesh);
    }
}
