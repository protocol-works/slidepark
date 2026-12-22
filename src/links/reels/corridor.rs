//! The corridor, to the Hotel.
//!
//! The round bore squares off and is a hotel corridor: red runner, doors with brass numbers, lamps.
//! A waiter with nobody in his tails steps aside. Then the corridor twists round the rider like a
//! ribbon, a quarter turn until its doors hang overhead, and another; only two brass rails stay
//! where they are, and carry the trolley. What is left goes round again.

use relic::prelude::*;

use super::super::Link;
use super::line::{Follow, GROUND, Line};
use super::sheet::{Side, Slice, corner, round, sheet, stations};
use super::trolley::Trolley;
use super::{CORAL, LAPPED, Reel, TUBE, YELLOW, build, look};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::smooth;
use crate::zone::{Animator, BuildCtx, BuildResult};

mod fittings;
mod waiter;

use waiter::Waiter;

pub(in crate::links) fn house_to_hotel(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &Reel {
            straight: &[(72.0, 4.5)],
            bends: (-1.0, -1.0),
            colors: (CORAL, YELLOW),
            marks: &[
                (5.0, "squares"),
                (12.0, "waiter"),
                (24.0, "twist"),
                (34.0, "overhead"),
                (47.0, "upside-down"),
                (58.0, "round"),
            ],
            gaze: &[],
            exposure: 1.05,
            pace: &[(0.0, TUBE), (8.0, 6.0), (60.0, 6.0), (70.0, TUBE)],
            dress,
        },
    )
}

/// Half the width of the corridor, and its height.
const HALF: f32 = 1.25;
const HIGH: f32 = 2.5;
/// Radius of the tube's lining.
const BORE: f32 = 0.79;
/// Where the bore squares off and where it goes round again, in metres along the straight.
const SQUARE: (f32, f32) = (4.0, 12.5);
const ROUND: (f32, f32) = (57.0, 66.0);
/// The two quarter turns.
const TURNS: [(f32, f32); 2] = [(19.0, 32.0), (40.0, 53.0)];
/// A door every so many metres, on both sides, with a lamp half-way between.
const PITCH: f32 = 3.0;
/// Where the waiters stand, and which way they step: the second one's floor is overhead by then, and
/// he hangs from it.
const WAITERS: [(f32, f32); 2] = [(16.5, -1.0), (52.5, -1.0)];

/// How square the bore is at `x`.
fn square(x: f32) -> f32 {
    smooth(SQUARE.0, SQUARE.1, x) * (1.0 - smooth(ROUND.0, ROUND.1, x))
}

/// How far the corridor is turned at `x`, in radians.
fn turned(x: f32) -> f32 {
    TURNS
        .iter()
        .map(|(from, to)| smooth(*from, *to, x))
        .sum::<f32>()
        * std::f32::consts::FRAC_PI_2
}

/// How much lower the floor lies than in the tube, so that the corridor turns about its middle.
fn sunk(x: f32) -> f32 {
    (HIGH * 0.5 - BORE) * smooth(17.0, 24.0, x) * (1.0 - smooth(ROUND.0, ROUND.1, x))
}

/// From the corridor as if it had never been turned, with its floor at [`GROUND`], to where it is.
fn twist(p: Vec3) -> Vec3 {
    Quat::from_rotation_x(turned(p.x)) * (p - Vec3::Y * sunk(p.x))
}

fn section(x: f32) -> Slice {
    let k = square(x);
    let tube = round(BORE);
    let wide = std::f32::consts::PI * BORE;
    let full = 2.0 * HALF + HIGH;
    let size = 0.07;
    let turn = |u: f32| {
        // The same share of the way round, so that corners gather where they belong.
        let share = u / (wide + (full - wide) * k);
        let box_ = corner(share * full, HALF, size) + corner(share * full, HALF + HIGH, size);
        let scale = full / (wide + (full - wide) * k);
        tube(u) * wide / (wide + (full - wide) * k) * (1.0 - k) + box_ * scale * k
    };
    let side = || Side {
        wide: wide + (full - wide) * k,
        turn: &turn,
    };
    let (sin, cos) = turned(x).sin_cos();
    let down = sunk(x);
    Slice::new(&side(), &side(), 72, GROUND - super::line::FLOOR).moved(|_, p| {
        let y = p.x - down;
        Vec2::new(y * cos - p.y * sin, y * sin + p.y * cos)
    })
}

/// Tells a shader the shape of the corridor.
fn shaped(look: ShaderMaterial, long: f32) -> ShaderMaterial {
    look.with_uniform(4, [LAPPED, long - LAPPED, HALF, HIGH])
        .with_uniform(5, [SQUARE.0, SQUARE.1, ROUND.0, ROUND.1])
        .with_uniform(6, [TURNS[0].0, TURNS[0].1, TURNS[1].0, TURNS[1].1])
        .with_uniform(7, [PITCH, 13.5, 55.6, 0.0])
}

fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, line: &Line) -> BuildResult<Animator> {
    let long = line.length();
    let runner = look::picture(scene, ctx, "reel_runner.jpg", TexKind::Color)?;
    let panels = look::picture(scene, ctx, "reel_wainscot_albedo.jpg", TexKind::Color)?;
    let paper = look::picture(scene, ctx, "reel_wallpaper_albedo.jpg", TexKind::Color)?;
    let boards = look::picture(scene, ctx, "wood_planks_albedo.jpg", TexKind::Color)?;
    let light = include_str!("corridor/light.wgsl");
    let walls = shaped(
        look::shader(
            line,
            &format!("{light}{}", include_str!("corridor/walls.wgsl")),
        ),
        long,
    )
    .with_texture(0, runner)
    .with_texture(1, panels)
    .with_texture(2, paper)
    .with_texture(3, boards)
    .with_double_sided(true);
    let mut nodes = Vec::new();
    for mesh in sheet(
        &stations(LAPPED - 5.0, long - LAPPED + 5.0, |_| 0.2),
        section,
        |_, _| 0.0,
    ) {
        nodes.push(line.put(scene, mesh, walls.clone(), "corridor"));
    }
    let look = shaped(
        look::shader(
            line,
            &format!("{light}{}", include_str!("corridor/fittings.wgsl")),
        ),
        long,
    )
    .with_texture(
        0,
        look::picture(scene, ctx, "reel_door.jpg", TexKind::Color)?,
    )
    .with_texture(
        1,
        look::picture(scene, ctx, "reel_numbers.png", TexKind::Data)?,
    )
    .with_texture(2, panels)
    .with_double_sided(true);
    for mesh in fittings::meshes().into_iter().chain([rails()]) {
        nodes.push(line.put(scene, mesh, look.clone(), "corridor-fittings"));
    }
    let stuff = Stuff::new(ctx, scene);

    let waiters = WAITERS.map(|(x, side)| Waiter::new(scene, &stuff, line, x, side));
    let trolley = Trolley::new(scene, ctx, (1.5, long - 1.5)).lit(scene, 0xffdcae, 1.5);
    let (line, mut follow) = (line.clone(), Follow::default());
    Ok(Box::new(move |scene: &mut Scene, time| {
        follow.step(scene, &line, time);
        trolley.step(scene, &line, &follow);
        look::colours(scene, &line, follow.x);
        for waiter in &waiters {
            waiter.step(scene, &line, follow.x);
        }
        look::tell(scene, &nodes, [follow.x, 0.0, follow.pace, time]);
    }))
}

/// The two rails that stay level. They lie in the runner and are left over when it turns away.
fn rails() -> MeshData {
    let mut parts = Parts::new();
    let (from, to) = (TURNS[0].0 - 3.0, ROUND.1 - 1.5);
    for side in [-0.3, 0.3] {
        let mut x = from;
        while x < to - 0.1 {
            let next = (x + 3.0).min(to);
            let at = |x: f32| {
                // Its ends go down into the floor.
                let dip =
                    0.05 * (1.0 - smooth(from, from + 2.5, x) * (1.0 - smooth(to - 2.0, to, x)));
                Vec3::new(x, GROUND - 0.016 - dip, side)
            };
            parts.rod(at(x), at(next), 0.016, 10);
            parts.egg(Vec3::new(0.03, 0.021, 0.021), at(next), Quat::IDENTITY);
            x = next;
        }
    }
    let mut mesh = parts.mesh();
    for v in &mut mesh.vertices {
        // Brass: see the shader.
        v.uv[1] = 4.5;
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever the corridor is turned to, it stays off the trolley and the rider.
    #[test]
    fn the_twist_leaves_room() {
        for i in 0..720 {
            let x = i as f32 * 0.1;
            let (sin, cos) = turned(x).sin_cos();
            for (y, z) in [(-0.7, 0.3), (-0.55, 0.47), (0.45, 0.2), (0.0, 0.45)] {
                for z in [z, -z] {
                    // Back to the corridor as if it had never been turned.
                    let own = Vec2::new(y * cos + z * sin + sunk(x), -y * sin + z * cos);
                    let k = square(x);
                    if k > 0.98 {
                        assert!(own.y.abs() < HALF - 0.1, "{x}: {own}");
                        assert!(own.x > GROUND + 0.02 && own.x < GROUND + HIGH - 0.1);
                    }
                }
            }
        }
    }
}
