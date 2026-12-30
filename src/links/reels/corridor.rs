//! The corridor, to the Hotel.
//!
//! The round bore squares off and is a hotel corridor: red runner, doors with brass numbers, lamps.
//! A waiter with nobody in his tails steps aside. Then the corridor twists round the rider like a
//! ribbon, a quarter turn until its doors hang overhead, and another. What does not turn is there to
//! hold on to: the trolley, two brass rails that carry it, and a lit doorway at the far end, upright
//! from first to last. What is left behind it goes round again.
//!
//! In 1936 there are shoes outside the doors, and a guest opens one and politely shuts it again
//! (`guest.rs`).

use relic::prelude::*;

use super::super::Link;
use super::line::{Follow, GROUND, Line};
use super::sheet::{Side, Slice, corner, round, sheet, stations};
use super::trace::Trace;
use super::trolley::Trolley;
use super::{CORAL, LAPPED, Reel, TUBE, YELLOW, build, look};
use crate::assets::TexKind;
use crate::film::Filmed;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::smooth;
use crate::zone::{Animator, BuildCtx, BuildResult};

mod fittings;
mod guest;
mod keys;
mod waiter;

use waiter::Waiter;

pub(in crate::links) fn house_to_hotel(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &Reel {
            straight: &[(75.0, 4.3)],
            bends: (-1.0, -1.0),
            colors: (CORAL, YELLOW),
            marks: &[
                (5.0, "squares"),
                (10.5, "waiter"),
                (24.0, "twist"),
                (34.0, "overhead"),
                (51.5, "upside-down"),
                (59.0, "doorway"),
            ],
            gaze: &[],
            exposure: 1.05,
            pace: &[
                (0.0, TUBE),
                (9.0, 5.2),
                (17.0, 4.6),
                (24.0, 6.0),
                (46.0, 6.2),
                (53.0, 4.8),
                (58.0, 5.0),
                (71.0, TUBE),
            ],
            traces: (Trace::Runner, Trace::Tray),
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
const SQUARE: (f32, f32) = (3.0, 9.5);
const ROUND: (f32, f32) = (62.0, 70.0);
/// The two quarter turns: long, so that they are slow.
const TURNS: [(f32, f32); 2] = [(16.5, 35.0), (37.5, 56.0)];
/// The lit doorway that stands upright at the end: where, half its width, and its height over the
/// middle of the ride and under it.
const DOORWAY: f32 = 61.0;
const OPENING: (f32, f32, f32) = (0.78, 1.0, 0.86);
/// The first and the last lamp.
const LAMPS: (f32, f32) = (10.5, 58.5);
/// A door every so many metres, on both sides, with a lamp half-way between.
const PITCH: f32 = 3.0;
/// Where the waiters stand, and which way they step: the second one's floor is overhead by then, and
/// he hangs from it.
const WAITERS: [(f32, f32); 2] = [(15.2, -1.0), (56.6, -1.0)];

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
    (HIGH * 0.5 - BORE) * smooth(14.0, 22.0, x) * (1.0 - smooth(ROUND.0, ROUND.1, x))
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
        .with_uniform(7, [PITCH, LAMPS.0, LAMPS.1 + 0.1, DOORWAY])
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
    for mesh in fittings::meshes().into_iter().chain([rails(), doorway()]) {
        nodes.push(line.put(scene, mesh, look.clone(), "corridor-fittings"));
    }
    let stuff = Stuff::new(ctx, scene);

    let shoes = line.put(scene, fittings::shoes(), look, "corridor-fittings-shoes");
    nodes.push(shoes);
    let mut guest = guest::Guest::new(scene, ctx, &stuff, line)?;
    let waiters = WAITERS
        .into_iter()
        .zip([waiter::Task::Lifts, waiter::Task::Pours])
        .map(|((x, side), task)| Waiter::new(scene, &stuff, line, (x, side), task))
        .collect::<Vec<_>>();
    let keys = keys::Keys::new(scene, &stuff, line);
    let trolley = Trolley::new(scene, ctx, (1.5, long - 1.5))?.lit(scene, 0xffdcae, 1.5);
    let (line, mut follow) = (line.clone(), Follow::default());
    Ok(Box::new(move |scene: &mut Scene, time| {
        follow.step(scene, &line, time);
        trolley.step(scene, &line, &follow);
        look::colours(scene, &line, follow.x);
        for waiter in &waiters {
            waiter.step(scene, &line, follow.x);
        }
        keys.step(scene, &line, follow.x);
        scene.set_visible(shoes, scene.in_film());
        guest.step(scene, &line, follow.x, time);
        look::tell(scene, &nodes, [follow.x, 0.0, follow.pace, time]);
    }))
}

/// The two rails that stay level. They lie in the runner and are left over when it turns away.
fn rails() -> MeshData {
    let mut parts = Parts::new();
    let (from, to) = (TURNS[0].0 - 3.0, ROUND.1 - 1.0);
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

/// The wall across the end with its doorway: panels, a frame, a bright strip inside it. It is not
/// turned with the corridor.
fn doorway() -> MeshData {
    let (half, over, under) = OPENING;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut put = |parts: Parts, made: f32| {
        let part = parts.mesh();
        let base = mesh.vertices.len() as u16;
        mesh.vertices.extend(part.vertices.iter().map(|v| {
            let mut v = *v;
            v.uv[1] = made * 2.0 + v.uv[1].rem_euclid(1.0) * 0.98 + 0.01;
            v
        }));
        mesh.indices.extend(part.indices.iter().map(|i| base + i));
    };
    let up = Quat::IDENTITY;
    let v = Vec3::new;
    let mut wall = Parts::new();
    let out = HALF + 0.3;
    for side in [-1.0_f32, 1.0] {
        let wide = out - half;
        wall.block(
            v(0.06, 2.0 * out, wide),
            0.004,
            v(DOORWAY, 0.0, side * (half + wide * 0.5)),
            up,
        );
        // Panels on it.
        for (y, high) in [(-0.62, 0.62), (0.36, 0.95)] {
            wall.block(
                v(0.05, high, 0.30),
                0.012,
                v(DOORWAY - 0.03, y, side * (half + 0.27)),
                up,
            );
        }
    }
    wall.block(
        v(0.06, out - over, 2.0 * half),
        0.004,
        v(DOORWAY, (out + over) * 0.5, 0.0),
        up,
    );
    wall.block(
        v(0.06, out - under, 2.0 * half),
        0.004,
        v(DOORWAY, -(out + under) * 0.5, 0.0),
        up,
    );
    for side in [-1.0_f32, 1.0] {
        wall.block(
            v(0.16, over + under, 0.10),
            0.014,
            v(DOORWAY - 0.06, (over - under) * 0.5, side * (half + 0.05)),
            up,
        );
    }
    wall.block(
        v(0.18, 0.13, 2.0 * half + 0.32),
        0.014,
        v(DOORWAY - 0.06, over + 0.065, 0.0),
        up,
    );
    wall.block(
        v(0.24, 0.04, 2.0 * half + 0.42),
        0.012,
        v(DOORWAY - 0.08, over + 0.15, 0.0),
        up,
    );
    put(wall, 1.0);
    // Brass canopy, stem bracket and finial holding the over-door lamp to the wall.
    let mut trim = Parts::new();
    trim.block(
        v(0.03, 0.09, 0.22),
        0.006,
        v(DOORWAY - 0.04, over + 0.22, 0.0),
        up,
    );
    trim.rod(
        v(DOORWAY - 0.04, over + 0.22, 0.0),
        v(DOORWAY - 0.14, over + 0.22, 0.0),
        0.012,
        10,
    );
    trim.ring(
        v(DOORWAY - 0.14, over + 0.21, 0.0),
        Vec3::X,
        0.060,
        0.008,
    );
    for side in [-1.0_f32, 1.0] {
        trim.block(
            v(0.018, 0.024, 0.08),
            0.004,
            v(DOORWAY - 0.13, over + 0.065, side * (half + 0.05)),
            up,
        );
    }
    put(trim, 2.0);
    // Light comes round the frame from behind, and over it hangs a lamp.
    let mut glow = Parts::new();
    for side in [-1.0_f32, 1.0] {
        glow.block(
            v(0.02, over + under - 0.02, 0.022),
            0.004,
            v(DOORWAY + 0.05, (over - under) * 0.5, side * (half - 0.012)),
            up,
        );
    }
    glow.block(
        v(0.02, 0.022, 2.0 * half - 0.02),
        0.004,
        v(DOORWAY + 0.05, over - 0.012, 0.0),
        up,
    );
    glow.egg(
        v(0.05, 0.055, 0.16),
        v(DOORWAY - 0.14, over + 0.21, 0.0),
        up,
    );
    put(glow, 4.0);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wherever the corridor is turned to, it stays off the trolley and the rider.
    #[test]
    fn the_twist_leaves_room() {
        for i in 0..750 {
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
