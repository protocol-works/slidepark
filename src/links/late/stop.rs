//! The stop at the observatory: a landing on long legs beside the line, where the tram is waved on,
//! and the dome below it, whose slit and telescope turn after the car.
//!
//! The dome is that of the hill. Its copper and its ironwork are turned as they are; the dark of the
//! slit, which on the hill is one mesh with much else, is covered by the turned copper and made anew.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::line::{self, Clock};
use crate::interact::things::Stuff;
use crate::links::hill::{self, GOLDEN, OBSERVATORY};
use crate::links::meshkit::{Batch, add_batch, smooth};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::{Bearing, Crowd, Detail, Dress, Hat, Manner, Style};

/// The foot of the dome over the observatory's terrace, and its radius (`hill/observatory.rs`).
const FOOT: f32 = 9.52;
const RADIUS: f32 = 6.3;

/// When the tram goes by the landing, seconds.
const PASSES: f32 = 30.9;
/// When the dome begins to turn, and when it has caught up with the tram.
const TURNS: (f32, f32) = (23.0, 29.5);
/// How far behind the tram the telescope looks, seconds.
const LAGS: f32 = 1.3;

/// How far the middle of the landing is from the middle of the track, and half its size.
const ASIDE: f32 = 3.45;
const HALF: Vec2 = Vec2::new(1.3, 4.2);

/// The stop.
pub(super) struct Stop {
    /// The copper and the iron of the dome.
    dome: Vec<(NodeId, bool)>,
    /// The slit and the telescope, and the telescope alone.
    slit: NodeId,
    barrel: NodeId,
    /// Which way the slit looks on the hill.
    rest: f32,
    waiting: Crowd,
    manners: [Manner; 2],
    then: f32,
}

/// The angle in plan of the way `d`.
fn angle(d: Vec3) -> f32 {
    d.z.atan2(d.x)
}

/// `a` brought to within half a turn of nought.
fn wrapped(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

/// The middle of the car after `ride` seconds.
fn car(clock: &Clock, ride: f32) -> Vec3 {
    line::car(clock.progress(ride)).0
}

impl Stop {
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        stuff: &Stuff,
        clock: &Clock,
    ) -> BuildResult<Self> {
        let dome = (scene.meshes().iter())
            .filter_map(|mesh| {
                let name = &scene.graph().node(mesh.node)?.name;
                match name.as_str() {
                    "observatory-dome" => Some((mesh.node, true)),
                    "observatory-iron" => Some((mesh.node, false)),
                    _ => None,
                }
            })
            .collect();
        let base = OBSERVATORY + Vec3::Y * FOOT;
        let slit = scene.add_group("late-slit", Transform::from_translation(base));
        // The dark of the room behind it, looking along `X`.
        let mut dark = Batch::new();
        const STEPS: u32 = 9;
        for k in 0..STEPS {
            let at = |k: u32| {
                let e = 0.13 + 0.97 * k as f32 / STEPS as f32;
                Vec3::new(e.cos(), e.sin(), 0.0) * (RADIUS + 0.10)
            };
            let (a, b) = (at(k), at(k + 1));
            let side = Vec3::Z * 0.9;
            dark.quad(
                [a - side, a + side, b + side, b - side],
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                a + b,
            );
        }
        let black = StandardMaterial::from_hex(0x0b0908).with_roughness(1.0);
        for mesh in dark.finish() {
            let mesh = Mesh::new(Geometry::custom(mesh), black).with_name("late-slit");
            scene.add_mesh_to(slit, mesh.with_cast_shadow(false));
        }
        let pivot = Transform::from_translation(Vec3::Y * 0.9);
        let barrel = scene.add_group_to(slit, "late-telescope", pivot);
        let (mut paint, mut brass) = (Batch::new(), Batch::new());
        let along = |x: f32| Vec3::X * x;
        paint.cone(along(3.0), along(7.7), 0.42, 0.42, 24);
        paint.cone(along(7.7), along(9.5), 0.50, 0.50, 24);
        paint.cone(along(7.69), along(7.70), 0.42, 0.50, 24);
        for x in [6.6, 7.74, 9.42] {
            brass.cone(along(x), along(x + 0.12), 0.535, 0.535, 24);
        }
        brass.cone(along(9.54), along(9.50), 0.535, 0.44, 24);
        // The finder beside it.
        paint.rod(
            Vec3::new(6.4, 0.62, 0.0),
            Vec3::new(8.6, 0.62, 0.0),
            0.09,
            14,
        );
        for x in [6.8, 8.2] {
            brass.rod(Vec3::new(x, 0.4, 0.0), Vec3::new(x, 0.62, 0.0), 0.03, 8);
        }
        let mut glass = Batch::new();
        glass.cone(along(9.47), along(9.475), 0.44, 0.0, 24);
        let ivory = ctx
            .material(scene, "tram_paint", 1.4)?
            .with_color_hex(0xd8ceb0);
        let gilt = ctx.material(scene, "tram_brass", 1.0)?.with_metallic(1.0);
        let lens = StandardMaterial::from_hex(0x3a3d66)
            .with_roughness(0.05)
            .with_metallic(0.6);
        for (batch, look) in [(paint, ivory), (brass, gilt), (glass, lens)] {
            for mesh in batch.finish() {
                scene.add_mesh_to(
                    barrel,
                    Mesh::new(Geometry::custom(mesh), look).with_name("late-telescope"),
                );
            }
        }

        let (waiting, manners) = Self::landing(scene, ctx, stuff, clock)?;
        Ok(Self {
            dome,
            slit,
            barrel,
            rest: angle(GOLDEN.sun_dir),
            waiting,
            manners,
            then: 0.0,
        })
    }

    /// Builds the landing and those who wait there.
    fn landing(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        stuff: &Stuff,
        clock: &Clock,
    ) -> BuildResult<(Crowd, [Manner; 2])> {
        let (at, way) = line::car(clock.progress(PASSES));
        let turn = Quat::from_rotation_arc(Vec3::NEG_Z, way);
        let deck = at + way.cross(Vec3::Y) * ASIDE + Vec3::Y * 0.12;
        let place = |x: f32, y: f32, z: f32| deck + turn * Vec3::new(x, y, z);

        let (mut wood, mut iron, mut paint) = (Batch::new(), Batch::new(), Batch::new());
        let planks = 28;
        for k in 0..planks {
            let z = -HALF.y + 2.0 * HALF.y * (k as f32 + 0.5) / planks as f32;
            wood.cuboid(
                place(0.0, -0.03, z),
                Vec3::new(HALF.x, 0.03, HALF.y / planks as f32 - 0.006),
                turn,
            );
        }
        for x in [-HALF.x + 0.1, 0.0, HALF.x - 0.1] {
            iron.cuboid(place(x, -0.16, 0.0), Vec3::new(0.06, 0.1, HALF.y), turn);
        }
        // Long legs down to the hill, braced crosswise.
        let feet = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0_f32)].map(|(x, z)| {
            let top = place(x * (HALF.x - 0.15), -0.2, z * (HALF.y - 0.5));
            let out = turn * Vec3::new(x * 1.5, 0.0, z * 1.1);
            let foot = top + out;
            (top, foot.with_y(hill::ground(foot.x, foot.z) - 0.3))
        });
        for (k, (top, foot)) in feet.iter().enumerate() {
            iron.beam(*top, *foot, 0.16, 0.16);
            let (other, below) = feet[(k + 1) % 4];
            const FIELDS: u32 = 5;
            for field in 0..FIELDS {
                let t = |field: u32| field as f32 / FIELDS as f32;
                let (a, b) = (top.lerp(*foot, t(field)), top.lerp(*foot, t(field + 1)));
                let (c, d) = (other.lerp(below, t(field)), other.lerp(below, t(field + 1)));
                iron.beam(a, d, 0.05, 0.05);
                iron.beam(c, b, 0.05, 0.05);
                iron.beam(b, d, 0.07, 0.07);
            }
        }
        // The railing on the far side, a lamp, and the sign: a ring with a bar across.
        for k in 0..=6 {
            let z = -HALF.y + 2.0 * HALF.y * k as f32 / 6.0;
            iron.rod(place(HALF.x, 0.0, z), place(HALF.x, 1.05, z), 0.022, 8);
        }
        for y in [0.55, 1.05] {
            iron.rod(
                place(HALF.x, y, -HALF.y),
                place(HALF.x, y, HALF.y),
                0.022,
                8,
            );
        }
        let post = (HALF.x - 0.35, -1.5);
        iron.rod(
            place(post.0, 0.0, post.1),
            place(post.0, 2.5, post.1),
            0.035,
            12,
        );
        let sign = place(post.0, 2.62, post.1);
        for k in 0..28_u32 {
            let at = |k: u32| {
                let a = k as f32 / 28.0 * TAU;
                sign + turn * Vec3::new(0.0, a.sin(), a.cos()) * 0.36
            };
            paint.rod(at(k), at(k + 1), 0.045, 8);
        }
        paint.cuboid(sign, Vec3::new(0.03, 0.085, 0.52), turn);
        let lamp = (HALF.x - 0.3, 2.9);
        iron.rod(
            place(lamp.0, 0.0, lamp.1),
            place(lamp.0, 2.45, lamp.1),
            0.03,
            12,
        );
        iron.cone(
            place(lamp.0, 2.72, lamp.1),
            place(lamp.0, 2.84, lamp.1),
            0.20,
            0.03,
            16,
        );
        let timber = ctx.material(scene, "hill_sleeper", 2.2)?;
        let mut dark = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.3);
        dark.color = crate::links::meshkit::tint(0x5a4d44, 1.0);
        let red = ctx
            .material(scene, "tram_paint", 1.4)?
            .with_color_hex(0xb03a2c);
        add_batch(scene, wood, timber, "late-landing", true);
        add_batch(scene, iron, dark, "late-landing-iron", true);
        add_batch(scene, paint, red, "late-landing-sign", true);
        scene.add(
            Mesh::new(
                SphereGeometry::new(0.13, 20),
                StandardMaterial::from_hex(0xffcf90).with_emissive(1.6),
            )
            .with_name("late-landing-lamp")
            .with_position(place(lamp.0, 2.58, lamp.1))
            .with_cast_shadow(false),
        );

        let heading = line::heading(turn);
        let stand = |x: f32, z: f32, turned: f32| {
            Manner::new(place(x, 0.0, z), heading + turned, Bearing::Standing)
        };
        let manners = [stand(-0.35, -2.4, PI * 0.5), stand(-0.1, 0.6, PI * 0.5)];
        let cast = [
            (
                Dress {
                    hat: Hat::Boater,
                    coat: 0xb98a4a,
                    felt: 0xe0cd9c,
                },
                Style::Coat,
                manners[0],
            ),
            (
                Dress {
                    hat: Hat::Cloche,
                    coat: 0x5a7f95,
                    felt: 0x7a3a44,
                },
                Style::Gown,
                manners[1],
            ),
        ];
        let waiting = Crowd::styled(scene, stuff, &cast, Detail::Plain);
        Ok((waiting, manners))
    }

    /// Where the slit looks after `ride` seconds, as an angle in plan.
    fn looks(&self, clock: &Clock, ride: f32) -> f32 {
        let turned = |ride: f32| wrapped(angle(car(clock, ride) - OBSERVATORY) - self.rest);
        // It follows as heavy things do: the mean of where the tram was.
        const SEEN: u32 = 8;
        let mean = (0..SEEN)
            .map(|k| turned(ride - LAGS * k as f32 / (SEEN - 1) as f32))
            .sum::<f32>()
            / SEEN as f32;
        self.rest + mean * smooth(TURNS.0, TURNS.1, ride)
    }

    /// Turns the dome, and has those who wait greet the tram.
    pub(super) fn show(&mut self, scene: &mut Scene, clock: &Clock, (ride, time): (f32, f32)) {
        let dt = (time - self.then).clamp(0.0, 0.05);
        self.then = time;
        let seen = (17.0..41.0).contains(&ride);
        scene.set_visible(self.slit, seen);
        for node in self.waiting.nodes() {
            scene.set_visible(node, seen);
        }
        if !seen {
            return;
        }
        let looks = self.looks(clock, ride);
        let base = OBSERVATORY + Vec3::Y * FOOT;
        let turn = Quat::from_rotation_y(self.rest - looks);
        for (node, copper) in &self.dome {
            if let Some(transform) = scene.transform_mut(*node) {
                transform.rotation = turn;
                if *copper {
                    // Over the dark of the slit that stays behind.
                    transform.scale = Vec3::splat(1.0095);
                } else {
                    transform.position = OBSERVATORY - turn * OBSERVATORY;
                }
            }
        }
        if let Some(transform) = scene.transform_mut(self.slit) {
            transform.rotation = Quat::from_rotation_y(-looks);
        }
        let to = car(clock, ride - 0.4) + Vec3::Y * 1.7 - base;
        let up = to.y.atan2(to.with_y(0.0).length()).clamp(0.24, 0.78);
        let up = 0.35 + (up - 0.35) * smooth(TURNS.0, TURNS.1, ride);
        if let Some(transform) = scene.transform_mut(self.barrel) {
            transform.rotation = Quat::from_rotation_z(up);
        }
        let tram = car(clock, ride) + Vec3::Y * 1.6;
        for (k, manner) in self.manners.iter_mut().enumerate() {
            manner.watch(Some(tram));
            if ride > PASSES - 2.2 + k as f32 * 0.5 && ride < PASSES + 0.5 {
                manner.tip();
            }
            manner.step(dt);
        }
        let manners = &self.manners;
        self.waiting.draw(scene, |who| manners.get(who).copied());
    }

    /// What there is to look at here from within the car after `ride` seconds, in the world.
    pub(super) fn sight(ride: f32) -> Option<Vec3> {
        ((25.0..37.5).contains(&ride)).then_some(OBSERVATORY + Vec3::Y * (FOOT + 4.0))
    }
}
