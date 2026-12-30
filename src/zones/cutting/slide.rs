//! The slide of the third take: its platform, its mouth, the water, the valve and the chain.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::mats::{Works, place, plank, slab};
use super::plan::{Bay, TOP, TOP_AT, WAY_OUT, ease};
use super::splash::bead;
use super::state::Cutting;
use super::tower::{self, VALVE};
use super::{fittings, lawn};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::Chute;
use crate::zones::cinema::{hash, shash};

const LEVEL: Quat = Quat::IDENTITY;
/// The middle of the mouth, and its radius.
const MOUTH: Vec3 = Vec3::new(WAY_OUT.x, TOP + 1.12, WAY_OUT.z);
pub const BORE: f32 = 0.86;
/// Where the steps up to the platform are cut off, by the edge of the picture.
pub const STAIRS: Vec3 = Vec3::new(8.25, 3.3, -6.2);
const CUT: f32 = 8.35;
/// The gutter at the front of the platform that the water comes down from.
const SPILL: Vec3 = Vec3::new(7.05, TOP + 0.02, -4.52);

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Slide {
    chain: [NodeId; 2],
    pub valve: NodeId,
    /// The water: what falls, what runs into the slide, and the pool of it on the ground.
    fall: NodeId,
    run: NodeId,
    splash: NodeId,
}

/// Builds it.
pub fn build(works: &mut Works<'_>) -> Slide {
    let m = works.m;
    let (low, high) = TOP_AT;
    // The platform, on posts with braces.
    let mut deck = Parts::new();
    const PLANKS: u32 = 27;
    let deep = (high.y - low.y) / PLANKS as f32;
    for k in 0..PLANKS {
        plank(
            &mut deck,
            Vec3::new(
                (low.x + high.x) * 0.5,
                TOP + 0.002 * shash(k, 82),
                low.y + deep * (k as f32 + 0.5),
            ),
            Vec3::new(high.x - low.x, 0.05, deep - 0.008),
            k + 60,
        );
    }
    works.fix(deck, m.planks, "cutting-platform");
    works.solid(
        Vec3::new(low.x, TOP - 0.22, low.y - 0.6),
        Vec3::new(high.x, TOP, high.y),
    );
    let mut frame = Parts::new();
    for x in [low.x + 0.1, high.x - 0.1] {
        slab(
            &mut frame,
            Vec3::new(x - 0.06, TOP - 0.24, low.y),
            Vec3::new(x + 0.06, TOP - 0.05, high.y),
        );
    }
    for z in [low.y + 0.1, (low.y + high.y) * 0.5, high.y - 0.08] {
        slab(
            &mut frame,
            // Between the two along the sides: an end that stood out past them was a white plate on the edge.
            Vec3::new(low.x + 0.06, TOP - 0.24, z - 0.06),
            Vec3::new(high.x - 0.06, TOP - 0.05, z + 0.06),
        );
    }
    let posts = [
        Vec3::new(low.x + 0.1, 0.0, low.y + 0.1),
        Vec3::new(high.x - 0.1, 0.0, low.y + 0.1),
        Vec3::new(low.x + 0.1, 0.0, high.y - 0.08),
        Vec3::new(high.x - 0.1, 0.0, high.y - 0.08),
    ];
    for at in posts {
        frame.rod(at, at + Vec3::Y * (TOP - 0.2), 0.075, 16);
        frame.turned(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.17, 0.03),
                (0.085, 0.05),
                (0.0, 0.05),
            ],
            20,
            at,
            LEVEL,
        );
        works.solid(
            at - Vec3::new(0.09, 0.0, 0.09),
            at + Vec3::new(0.09, TOP - 0.2, 0.09),
        );
    }
    for (a, b) in [
        (posts[0], posts[2]),
        (posts[1], posts[3]),
        (posts[0], posts[1]),
    ] {
        frame.rod(a + Vec3::Y * 0.4, b + Vec3::Y * (TOP - 0.5), 0.025, 8);
        frame.rod(b + Vec3::Y * 0.4, a + Vec3::Y * (TOP - 0.5), 0.025, 8);
    }
    works.fix(frame, m.white, "cutting-tower");
    // Rails, with a gap towards the deck.
    let mut rail = Parts::new();
    let run = |rail: &mut Parts, works: &mut Works<'_>, points: &[Vec3]| {
        for at in points {
            rail.rod(*at, *at + Vec3::Y * 1.0, 0.024, 10);
            rail.bead(0.027, *at + Vec3::Y * 1.0, LEVEL);
            rail.turned(
                &[
                    (0.0, 0.0),
                    (0.048, 0.0),
                    (0.048, 0.012),
                    (0.028, 0.022),
                    (0.0, 0.022),
                ],
                10,
                *at,
                LEVEL,
            );
        }
        for pair in points.windows(2) {
            for y in [0.98, 0.66, 0.34] {
                rail.rod(pair[0] + Vec3::Y * y, pair[1] + Vec3::Y * y, 0.017, 8);
            }
            let edge = Vec3::new(0.03, 0.0, 0.03);
            works.solid(
                pair[0].min(pair[1]) - edge,
                pair[0].max(pair[1]) + edge + Vec3::Y,
            );
        }
    };
    let y = TOP;
    run(
        &mut rail,
        works,
        &[
            Vec3::new(low.x + 0.06, y, high.y - 0.9),
            Vec3::new(low.x + 0.06, y, high.y - 0.06),
            Vec3::new(5.9, y, high.y - 0.06),
            Vec3::new(high.x - 0.06, y, high.y - 0.06),
            Vec3::new(high.x - 0.06, y, -5.6),
        ],
    );
    run(
        &mut rail,
        works,
        &[
            Vec3::new(high.x - 0.06, y, -6.8),
            Vec3::new(high.x - 0.06, y, low.y + 0.05),
            Vec3::new(WAY_OUT.x + 1.0, y, low.y + 0.05),
        ],
    );
    run(
        &mut rail,
        works,
        &[
            Vec3::new(WAY_OUT.x - 1.0, y, low.y + 0.05),
            Vec3::new(low.x + 0.06, y, low.y + 0.05),
        ],
    );
    let red_paint = m
        .white
        .with_color_hex(0xcf3d28)
        .with_roughness(0.36)
        .with_metallic(0.18)
        .with_clearcoat(0.35, 0.22);
    works.trinket(rail, red_paint, "cutting-tower-rail");
    // The steps up to it, as far as they are in the picture.
    let mut steps = Parts::new();
    for k in 0..3 {
        let (x, y) = (high.x + 0.02 + 0.27 * k as f32, TOP - 0.2 * (k + 1) as f32);
        let end = (x + 0.29).min(CUT);
        if end > x + 0.02 {
            slab(
                &mut steps,
                Vec3::new(x, y - 0.04, -6.75),
                Vec3::new(end, y, -5.65),
            );
        }
    }
    for z in [-6.8, -5.6] {
        steps.add(
            &strut(
                Vec3::new(high.x, TOP - 0.3, z),
                Vec3::new(CUT, TOP - 0.63, z),
            ),
            Mat4::IDENTITY,
        );
    }
    works.trinket(steps, m.white, "cutting-steps");
    works.solid(
        Vec3::new(high.x - 0.02, TOP - 0.5, -6.8),
        Vec3::new(high.x + 0.45, TOP + 1.2, -5.6),
    );

    mouth(works);
    let valve = fittings::pipe(works);
    let chain = fittings::chain(works);
    fittings::chair(works);

    // The water that does not fit into the slide comes down at the front.
    let look = StandardMaterial::refractive_glass(0xf4fbfa, 1.33, 0.05)
        .with_thickness(0.06)
        .with_double_sided(true)
        .with_clearcoat(1.0, 0.05)
        .with_rim(0.1);
    let fall = works.mover(strands(), look, "cutting-fall", SPILL);
    // It lies in the bottom of the bore, and goes round the bend with it.
    let mut run = Parts::new();
    // Where the ride's own tube begins it goes under the water in that, or it would lie on it until the scene
    // changes and be gone after.
    let under = (RIDDEN as f32 / LENGTHS as f32 + 0.01) / 0.44;
    run.sheet(28, 120, |u, v| {
        let across = 2.0 * u - 1.0;
        let sinks = 0.034 * ((v - 0.90) / 0.10).max(0.0);
        let v = v * under;
        let runs = 1.0 - (1.0 - v / 0.03).max(0.0).powi(2);
        // As a skin of water that climbs the wall a little on the outside of the bend.
        let wide = runs * (0.52 + 0.025 * (v * 23.0).sin() + 0.012 * (v * 61.0).sin());
        let a = across * wide - 0.16 * (v / 0.3).min(1.0);
        let (at, side, up) = bore(0.44 * v);
        let deep = (1.0 - across * across).max(0.0).powf(1.5);
        let waves = 0.007 * (v * 150.0 + 4.0 * across * across).sin()
            + 0.005 * (v * 83.0 + across * 9.0).sin()
            + 0.006 * (across * 13.0 + (v * 17.0).sin() * 2.0).sin();
        let r = BORE - 0.084 + sinks - deep * (0.022 + waves) * (1.0 - sinks / 0.034);
        let (s, c) = a.sin_cos();
        (at - MOUTH + side * (r * s) - up * (r * c), [u, v / under])
    });
    let run = works.mover(run, look, "cutting-run", MOUTH);
    let splash = works.mover(rebounds(), look, "cutting-puddle", SPILL.with_y(0.0));
    for node in [fall, run, splash] {
        works.unshaded(node);
    }
    Slide {
        chain,
        valve,
        fall,
        run,
        splash,
    }
}

/// The strands of what falls: where each leaves the gutter, how thick it is, how far it is thrown to the
/// side, and up to which share of the way down it holds together.
const STRANDS: [(f32, f32, f32, f32); 4] = [
    (-0.40, 0.040, -0.10, 0.62),
    (-0.10, 0.078, -0.20, 0.78),
    (0.14, 0.050, -0.46, 0.70),
    (0.40, 0.031, -0.20, 0.54),
];

/// The middle of strand `index` after a share `drop` of the way down, from the gutter. The second and the
/// third of them run into one another.
fn strand(index: usize, drop: f32) -> Vec3 {
    let (from, _, aside, _) = STRANDS[index.min(STRANDS.len() - 1)];
    let own = index as f32;
    let sways = 0.035 * drop * (drop * 7.0 + 2.1 * own).sin();
    Vec3::new(
        from + aside * drop.sqrt() + sways,
        -drop * (TOP + 0.02),
        (0.55 + 0.05 * own) * drop.sqrt(),
    )
}

/// The water that falls: one sheet at the gutter, which tears into strands of all sizes, and these into
/// beads.
fn strands() -> Parts {
    let mut fall = Parts::new();
    for (index, &(_, thick, _, ends)) in STRANDS.iter().enumerate() {
        let id = index as u32 + 300;
        fall.sheet(14, 110, |u, v| {
            let (s, c) = (u * TAU).sin_cos();
            let drop = v * ends;
            // It leaves the gutter flat, next to the others.
            let torn = (drop / 0.055).min(1.0);
            let torn = torn * torn * (3.0 - 2.0 * torn);
            let necks = 0.16 * (drop * 31.0 + 6.0 * hash(id, 2)).sin()
                + 0.12 * (drop * 57.0 + 6.0 * hash(id, 3)).sin();
            let loose = ((drop / ends - 0.55) / 0.45).max(0.0);
            let r =
                thick * (1.15 - 0.35 * drop / ends) * (1.0 + necks * (0.5 + 1.8 * loose) * torn);
            let tip = (1.0 - ((v - 0.985) / 0.015).max(0.0).powi(2))
                .max(0.0)
                .sqrt();
            let (wide, deep) = (0.135 + (r - 0.135) * torn, 0.010 + (r - 0.010) * torn);
            let at = strand(index, drop);
            (at + Vec3::new(-c * wide, 0.0, s * deep) * tip, [u, v])
        });
        // Each bead a little later than the last, as they fall faster and faster.
        let mut drop = ends + 0.012;
        let mut k = 0;
        while drop < 0.99 {
            let own = id * 40 + k;
            let size = thick * (0.45 + 0.65 * hash(own, 4));
            let off = Vec3::new(shash(own, 5), 0.0, shash(own, 6)) * (0.10 * (drop - ends));
            let tall = 1.2 + 0.7 * hash(own, 7);
            bead(&mut fall, strand(index, drop) + off, size, tall);
            // And finer ones beside it.
            let fine = 0.005 + 0.007 * hash(own, 8);
            let aside = Vec3::new(shash(own, 9), 0.4 * shash(own, 10), shash(own, 11)) * 0.13;
            bead(&mut fall, strand(index, drop) + aside, fine, 1.0);
            drop += 0.014 + 0.030 * hash(own, 12);
            k += 1;
        }
    }
    fall
}

/// Where that comes down: a low ring round the foot of each strand, and drops that jump up again.
fn rebounds() -> Parts {
    let mut splash = Parts::new();
    for (index, &(_, thick, _, _)) in STRANDS.iter().enumerate() {
        let id = index as u32 + 340;
        let foot = strand(index, 1.0).with_y(0.004);
        let wide = 0.10 + 3.6 * thick;
        splash.sheet(40, 6, |u, v| {
            let (a, off) = (u * TAU, 2.0 * v - 1.0);
            let edge = 1.0 + 0.10 * (3.0 * a + id as f32).sin() + 0.06 * (7.0 * a).sin();
            let high = 0.030 * (1.0 - off * off) * (1.0 + 0.6 * (5.0 * a + id as f32).sin());
            let r = wide * edge * (1.0 + 0.30 * off);
            (foot + Vec3::new(a.sin() * r, high, a.cos() * r), [u, v])
        });
        for k in 0..(5.0 + 140.0 * thick) as u32 {
            let own = id * 30 + k;
            let a = TAU * hash(own, 1);
            let far = wide * (0.5 + 1.5 * hash(own, 2));
            let high = 0.02 + 0.30 * hash(own, 3).powi(2);
            let size = 0.005 + 0.013 * hash(own, 4).powi(2);
            let at = foot + Vec3::new(a.sin() * far, high, a.cos() * far);
            bead(&mut splash, at, size, 1.3);
        }
    }
    splash
}

/// How long the slide is, about, to where it goes into the hill.
pub const LONG: f32 = 30.0;
/// How many lengths there are between the points of [`COURSE`], and how many of them the rider goes along before
/// the way leads on into the ride.
const LENGTHS: usize = COURSE.len() - 1;
const RIDDEN: usize = 6;
/// Where its middle goes, seen from the mouth, a point every metre and a half: away from it, to the right, and
/// round to the left. From the end of what is ridden here it lies round the hidden bend that every ride begins
/// with, or that would stand beside it in the park.
const COURSE: [Vec3; 21] = [
    Vec3::new(0.00, 0.00, 0.00),
    Vec3::new(-0.07, -0.03, -1.50),
    Vec3::new(0.09, -0.10, -2.98),
    Vec3::new(0.60, -0.23, -4.39),
    Vec3::new(1.31, -0.39, -5.69),
    Vec3::new(2.34, -0.57, -6.77),
    Vec3::new(3.63, -0.77, -7.50),
    Vec3::new(4.94, -0.98, -8.24),
    Vec3::new(5.97, -1.18, -9.34),
    Vec3::new(6.53, -1.37, -10.74),
    Vec3::new(6.53, -1.56, -12.24),
    Vec3::new(5.99, -1.73, -13.66),
    Vec3::new(4.95, -1.91, -14.74),
    Vec3::new(3.75, -2.06, -15.63),
    Vec3::new(2.56, -2.21, -16.55),
    Vec3::new(1.35, -2.37, -17.43),
    Vec3::new(0.05, -2.56, -18.17),
    Vec3::new(-0.98, -3.36, -18.92),
    Vec3::new(-1.93, -4.35, -19.58),
    Vec3::new(-2.78, -5.52, -20.12),
    Vec3::new(-3.50, -6.85, -20.58),
];

/// Where the middle of the slide goes, a share of the way along it.
pub fn course(share: f32) -> Vec3 {
    MOUTH + lawn::along(&COURSE, share)
}

/// The way that the ride takes through the slide before it is on its own.
pub fn way_out() -> Chute {
    let path = COURSE[..=RIDDEN].iter().map(|at| MOUTH + *at).collect();
    Chute::new(path).with_turn(-2.0)
}

/// How far in there is film on the walls of the bore once it is open, metres: as far as the rider sees it before the
/// ride goes on with film of its own.
pub const FILMED: f32 = LONG * RIDDEN as f32 / LENGTHS as f32;

/// The same with what is to its side and what is up there.
pub fn bore(share: f32) -> (Vec3, Vec3, Vec3) {
    let ahead = (course(share + 0.004) - course(share - 0.004)).normalize_or(Vec3::NEG_Z);
    let side = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    (course(share), side, side.cross(ahead))
}

/// A slanting beam from `a` to `b`.
fn strut(a: Vec3, b: Vec3) -> MeshData {
    let mut parts = Parts::new();
    let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X));
    parts.cuboid(Vec3::new(a.distance(b), 0.2, 0.05), a.midpoint(b), turn);
    parts.mesh()
}

/// The flared collar round the mouth.
fn collar() -> Parts {
    let mut collar = Parts::new();
    collar.turned(
        // From the outside over the lip to the inside: the other way round one looks into its hollow.
        &[
            (BORE + 0.12, -0.5),
            (BORE + 0.12, -0.10),
            (BORE + 0.23, -0.03),
            (BORE + 0.22, 0.02),
            (BORE + 0.16, 0.03),
            (BORE + 0.05, -0.04),
            (BORE + 0.02, -0.3),
        ],
        56,
        MOUTH,
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
    );
    collar
}

/// The mouth of the slide: its collar of coral gelcoat, and the bore behind it.
fn mouth(works: &mut Works<'_>) {
    let m = works.m;
    works.fix(collar(), m.coral, "cutting-mouth");
    // Inside, as far as one can look into it, and outside all the way. The sun comes through the wall.
    let mut inner = Parts::new();
    inner.sheet(48, 48, |u, v| {
        // It leaves at a slight angle, so it begins behind the collar and comes out from under its inner edge.
        let deep = 0.2 + (0.52 * LONG - 0.2) * v;
        let (at, side, up) = bore(deep / LONG);
        let (s, c) = (u * TAU).sin_cos();
        let r = BORE + 0.10 * (1.0 - deep / 0.8).max(0.0);
        let spot = at + (side * s + up * c) * r;
        (spot, [u * TAU * BORE, deep])
    });
    let mut shines = m.coral.with_double_sided(true);
    if let Some(map) = shines.albedo_map {
        shines = shines.with_emissive_map(map).with_emissive(0.20);
    }
    works.fix(inner, shines, "cutting-bore");
    let mut outer = Parts::new();
    outer.sheet(40, 110, |u, v| {
        // Its first edge lies within the collar.
        let v = v.max(0.006);
        let (at, side, up) = bore(v);
        let (s, c) = (u * TAU).sin_cos();
        let joint = (v * LONG / 2.4).fract();
        let r = BORE + 0.09 + if joint < 0.05 { 0.06 } else { 0.0 };
        let spot = at + (side * -s + up * c) * r;
        (spot, [u * TAU * r, v * LONG])
    });
    works.trinket(outer, m.coral.with_double_sided(true), "cutting-tube");
    // The saddles it lies in.
    let mut saddle = Parts::new();
    for k in 0..9 {
        let (at, side, _) = bore(0.012 + 0.092 * k as f32);
        if at.y < 1.2 {
            continue;
        }
        for x in [-0.8, 0.8] {
            let foot = at + side * x;
            saddle.rod(foot.with_y(-0.3), foot.with_y(at.y - 0.55), 0.05, 12);
        }
        let low = at - Vec3::Y * (BORE + 0.14);
        saddle.rod(low - side * 0.82, low + side * 0.82, 0.045, 10);
    }
    works.trinket(saddle, m.white, "cutting-saddle");
    // Nobody walks in, and nothing is thrown in: the ride begins in front of the mouth.
    works.solid(
        Vec3::new(TOP_AT.0.x, TOP, MOUTH.z - 0.5),
        Vec3::new(TOP_AT.1.x, TOP + 2.6, MOUTH.z - 0.25),
    );
}

impl Slide {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.shown(Bay::Tower);
        let open = room.chain();
        for (node, side) in self.chain.into_iter().zip([-1.0_f32, 1.0]) {
            if let Some(place) = scene.transform_mut(node) {
                // Each half swings down on its own end.
                place.rotation = tower::half(side, open);
            }
        }
        // It goes round with the take, whichever of its two handles is turned.
        let turned = Quat::from_rotation_z(-room.wheel(Bay::Tower));
        place(scene, self.valve, Pose3::new(VALVE, turned));
        let water = tower::water(t);
        // In the bore it is gone as soon as there is film there.
        let runs_in = water * (1.0 - ease(room.let_go(), 0.0, 1.2));
        for (node, much) in [
            (self.fall, water),
            (self.run, runs_in),
            (self.splash, water),
        ] {
            scene.set_visible(node, much > 0.02);
        }
        // It comes down as a sheet that grows, and runs a little: every moment has a shape of its own.
        let runs = (t * 7.0).sin() * 0.012;
        if let Some(place) = scene.transform_mut(self.fall) {
            place.scale = Vec3::new(0.35 + 0.65 * water, water.powf(0.3).max(0.05), 1.0 + runs);
            place.position = SPILL + Vec3::X * (0.4 * runs);
        }
        if let Some(place) = scene.transform_mut(self.run) {
            place.scale = Vec3::new(0.5 + 0.5 * runs_in, 1.0 - 0.004 * (t * 5.0).sin(), 1.0);
        }
        if let Some(place) = scene.transform_mut(self.splash) {
            place.scale = Vec3::new(0.3 + 0.7 * water, 1.0 + 14.0 * runs, 0.3 + 0.7 * water);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::join::leave;

    /// Whoever stands before the mouth sees the front of its lip, and not past it into the hollow behind.
    #[test]
    fn the_collar_is_not_inside_out() {
        let mesh = collar().mesh();
        let mut lip = 0;
        for face in mesh.indices.chunks(3) {
            let at = |k: usize| Vec3::from(mesh.vertices[usize::from(face[k])].pos);
            if (0..3).all(|k| at(k).z > MOUTH.z + 0.015) {
                lip += 1;
                assert!((at(1) - at(0)).cross(at(2) - at(0)).z > 0.0);
            }
        }
        assert_eq!(lip, 2 * 56);
    }

    #[test]
    fn the_first_bend_of_the_ride_lies_in_the_slide() {
        let way = leave(&way_out(), Vec3::ZERO, Vec3::new(1.0, -0.1, 0.0), 3.0);
        let middle: Vec<Vec3> = (0..=600).map(|k| course(k as f32 / 600.0)).collect();
        let off = |at: &Vec3| (middle.iter()).fold(9.0_f32, |off, m| off.min(m.distance(*at)));
        let worst = way.path.iter().map(off).fold(0.0, f32::max);
        assert!(worst + way.radius < BORE - 0.005, "{worst}");
        assert!(way.swap < FILMED + 2.5, "{} {FILMED}", way.swap);
    }
}
