//! The cinema: the river crosses it on a gutter between the projector and the screen, so that the rider's
//! shadow goes over that as large as a house, before rows of guests as large as their seats.

use relic::core::Vertex;
use relic::prelude::*;

use super::borrowed::{Hole, cut, raise};
use super::{Site, TIMES, bx};
use crate::assets::register;
use crate::interact::kit::Parts;
use crate::links::hill::{Building, Hour};
use crate::links::lucid::again::course::Way;
use crate::links::meshkit::{Batch, add_batch, hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// The screen: half its width, its lower edge and its upper one over the ground, and where it hangs.
const SCREEN: (f32, f32, f32, f32) = (17.0, 4.3, 20.5, -19.6);
/// Half the width of the hall within, how high it is there, and where it ends behind the last row.
const HALL: (f32, f32, f32) = (19.7, 26.4, 20.8);
/// The projector runs along the far bank beside the rider, as for a shot of somebody who walks: so their
/// shadow goes with them, all across the screen. Its lens: metres behind the rider, over the water and
/// aside. It is so low and so near that the shadow is as high as a house.
const LENS: (f32, f32, f32) = (0.45, 0.10, 1.15);
/// The rows before the screen: how far down the hall, how high their floor is, and how many seats there
/// are to either side of the middle one.
pub const ROWS: [(f32, f32, i32); 2] = [(-12.2, 2.8, 3), (-15.9, 3.0, 3)];
/// Metres from seat to seat.
pub const SEATS: f32 = 4.7;

/// The picture on the screen: the rose, as a film of long ago has it, warm and a little scratched. Its lower
/// part is dark: there the beam would fall on the rows.
fn film() -> Texture2D {
    const SIZE: u32 = 512;
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / (0.5 * SIZE as f32) - Vec2::ONE;
            // Its middle is where the shadow of a head comes to be.
            let off = p - Vec2::new(0.0, -0.32);
            let (r, a) = (off.length(), off.y.atan2(off.x));
            let ring = (r * 11.0).max(0.01).sqrt() * 3.2;
            let petals = (a / std::f32::consts::TAU * 24.0 + 0.5 * (ring.floor() % 2.0)).fract();
            let edge = (petals - 0.5).abs() * 2.0 + (ring.fract() * 2.0 - 1.0).powi(2);
            let glass = smooth(1.15, 0.55, edge);
            let grain = 0.94 + 0.12 * hash1(x * 7 + y * 911, 331);
            let light = (0.62 + 0.30 * glass) * (1.0 - 0.28 * smooth(0.2, 1.0, r)) * grain;
            let warm =
                Vec3::new(1.0, 0.80, 0.52).lerp(Vec3::new(1.0, 0.52, 0.38), smooth(0.1, 0.9, r));
            let there =
                smooth(0.17, 0.04, p.y) * smooth(1.0, 0.9, p.x.abs()) * smooth(-1.0, -0.9, p.y);
            for c in (warm * light * there).to_array() {
                texels.push((c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(SIZE, SIZE, texels)
}

/// See the head of the file.
pub struct Cinema {
    light: usize,
    case: NodeId,
}

/// A curtain from `a` to `b`, `high` metres long, in folds.
fn curtain(all: &mut MeshData, (a, b): (Vec3, Vec3), high: f32, folds: f32) {
    let many = (folds * 8.0) as u16;
    let along = b - a;
    let out = along.cross(Vec3::Y).normalize_or(Vec3::Z);
    let first = all.vertices.len() as u16;
    for i in 0..=many {
        let t = f32::from(i) / f32::from(many);
        let phase = t * folds * std::f32::consts::TAU;
        let deep = 0.34 * phase.sin() + 0.12 * (phase * 0.37 + 1.0).sin();
        let slope = 0.34 * phase.cos() * folds * std::f32::consts::TAU / along.length();
        let normal = (out - along.normalize_or(Vec3::X) * slope).normalize_or(out);
        for (y, swell) in [(0.0, 0.8), (-high, 1.25)] {
            let at = a + along * t + out * (deep * swell) + Vec3::Y * y;
            // The cloth has its own length: folds take up half as much again.
            let uv = [t * along.length() * 1.5, -y];
            (all.vertices).push(Vertex::new(at.to_array(), normal.to_array(), uv));
        }
    }
    for i in 0..many {
        let p = first + i * 2;
        all.indices.extend([p, p + 1, p + 2, p + 2, p + 1, p + 3]);
    }
}

impl Cinema {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        (way, hour): (&Way, &Hour),
        site: &Site,
    ) -> BuildResult<Self> {
        let c = site.at;
        let (water, on, _) = way.water(0.5 * (way.stops.hall.0 + way.stops.hall.1));
        let gate = Hole::gate(water, on, (-28.0, 28.0), 6.6, (-1.5, 11.5));
        // The black box under the hole in its roof: here one looks through that.
        let pit = Hole::gate(
            c + Vec3::new(-8.0, 0.0, -1.0),
            Vec3::X,
            (-10.4, 10.4),
            10.4,
            (16.0, 26.2),
        );
        let place = Mat4::from_scale_rotation_translation(Vec3::splat(TIMES), Quat::IDENTITY, c);
        raise(
            scene,
            ctx,
            hour,
            Building::Cinema,
            place,
            &[gate.clone(), pit],
        )?;

        let mut of = |scene: &mut Scene, name: &str, tile: f32| {
            ctx.assets.material(scene, "cinema", name, tile)
        };
        let paper = of(scene, "wallpaper", 4.2)?;
        let panel = of(scene, "panel", 5.4)?;
        let gilt = of(scene, "gilt", 3.0)?.with_metallic(0.7);
        let coffer = of(scene, "coffer", 7.5)?.with_double_sided(true);
        let carpet = of(scene, "carpet", 4.5)?;
        let velvet = of(scene, "velvet", 2.6)?.with_double_sided(true);

        let (wide, high, end) = HALL;
        let (half, low, top, z) = SCREEN;
        let (mut papers, mut panels, mut gold) = (Batch::new(), Batch::new(), Batch::new());
        for side in [-1.0_f32, 1.0] {
            let x = side * wide;
            let wall = |batch: &mut Batch, y0: f32, y1: f32| {
                let p = |y: f32, z: f32| c + Vec3::new(x, y, z);
                batch.quad(
                    [p(y0, z), p(y0, end), p(y1, end), p(y1, z)],
                    [[z, -y0], [end, -y0], [end, -y1], [z, -y1]],
                    Vec3::X * -side,
                );
            };
            wall(&mut panels, -1.0, 5.4);
            wall(&mut papers, 5.4, high);
            for z in [-18.0_f32, -14.2, 2.2, 8.0, 14.0, 20.0] {
                let (a, b) = (x, x - side * 0.6);
                bx(
                    &mut gold,
                    c,
                    [a.min(b), 0.0, z - 0.5],
                    [a.max(b), high, z + 0.5],
                );
            }
            let (a, b) = (x, x - side * 0.35);
            bx(&mut gold, c, [a.min(b), 5.2, z], [a.max(b), 5.7, end]);
        }
        let p = |x: f32, y: f32| c + Vec3::new(x, y, end);
        papers.quad(
            [p(-wide, 0.0), p(wide, 0.0), p(wide, high), p(-wide, high)],
            [[-wide, 0.0], [wide, 0.0], [wide, -high], [-wide, -high]],
            Vec3::NEG_Z,
        );
        for (batch, material, name) in [
            (papers, paper, "again-cinema-paper"),
            (panels, panel, "again-cinema-panel"),
            (gold, gilt, "again-cinema-gilt"),
        ] {
            for mesh in batch.finish() {
                for mesh in cut(mesh, std::slice::from_ref(&gate)) {
                    scene.add(
                        Mesh::new(Geometry::custom(mesh), material)
                            .with_name(name)
                            .with_pickable(false),
                    );
                }
            }
        }
        // The frame of the screen, of both the ways through, and the steps the rows stand on.
        let mut frame = Batch::new();
        for (min, max) in [
            (
                [-half - 1.4, low - 1.4, z - 0.6],
                [-half, top + 1.4, z + 0.8],
            ),
            ([half, low - 1.4, z - 0.6], [half + 1.4, top + 1.4, z + 0.8]),
            ([-half, top, z - 0.6], [half, top + 1.4, z + 0.8]),
            ([-half, low - 1.4, z - 0.6], [half, low, z + 0.8]),
        ] {
            bx(&mut frame, c, min, max);
        }
        let level = water.y - c.y;
        for side in [-1.0_f32, 1.0] {
            let (x0, x1) = (side * wide - 0.7, side * wide + 0.7);
            for (y, z) in [
                (level + 11.4, 0.0_f32),
                (level + 0.4, 6.9),
                (level + 0.4, -6.9),
            ] {
                let (y1, z0, z1) = if z == 0.0 {
                    (y + 1.0, -7.4, 7.4)
                } else {
                    (level + 11.6, z - 0.5, z + 0.5)
                };
                bx(&mut frame, c, [x0, y, z0 - 6.0], [x1, y1, z1 - 6.0]);
            }
        }
        add_batch(scene, frame, gilt, "again-cinema-frame", true);
        let mut floor = Batch::new();
        bx(&mut floor, c, [-wide, -1.0, z], [wide, 0.0, end]);
        for (z, y, _) in ROWS {
            if y > 0.0 {
                bx(&mut floor, c, [-wide, 0.0, z - 1.7], [wide, y, z + 2.2]);
            }
        }
        add_batch(scene, floor, carpet, "again-cinema-floor", false);
        // The ceiling, with the hole that fell in it.
        let mut ceiling = Batch::new();
        for (min, max) in [
            ([-wide, z], [-13.0, end]),
            ([-3.0, z], [wide, end]),
            ([-13.0, z], [-3.0, -6.0]),
            ([-13.0, 4.0], [-3.0, end]),
        ] {
            let p = |x: f32, z: f32| c + Vec3::new(x, high, z);
            let [x0, z0] = min;
            let [x1, z1] = max;
            ceiling.quad(
                [p(x0, z0), p(x1, z0), p(x1, z1), p(x0, z1)],
                [[x0, z0], [x1, z0], [x1, z1], [x0, z1]],
                Vec3::NEG_Y,
            );
        }
        add_batch(scene, ceiling, coffer, "again-cinema-ceiling", false);
        // Curtains, and the seats under the rows.
        let mut cloth = MeshData::new(Vec::new(), Vec::new());
        for side in [-1.0_f32, 1.0] {
            curtain(
                &mut cloth,
                (
                    c + Vec3::new(side * (half - 1.2), top + 0.6, z + 1.3),
                    c + Vec3::new(side * wide, top + 0.6, z + 1.3),
                ),
                top - 1.6,
                5.0,
            );
        }
        curtain(
            &mut cloth,
            (
                c + Vec3::new(-wide, top + 4.4, z + 1.7),
                c + Vec3::new(wide, top + 4.4, z + 1.7),
            ),
            4.6,
            26.0,
        );
        let mut seats = Parts::new();
        seats.add(&cloth, Mat4::IDENTITY);
        for (z, y, many) in ROWS {
            for k in -many..=many {
                let at = c + Vec3::new(k as f32 * SEATS, y, z);
                seats.block(
                    Vec3::new(3.0, 0.7, 2.2),
                    0.25,
                    at + Vec3::Y * 0.92,
                    Quat::IDENTITY,
                );
                seats.block(
                    Vec3::new(3.0, 1.1, 0.45),
                    0.25,
                    at + Vec3::new(0.0, 1.30, 1.45),
                    Quat::from_rotation_x(0.12),
                );
                for side in [-1.0_f32, 1.0] {
                    seats.block(
                        Vec3::new(0.35, 0.9, 2.3),
                        0.12,
                        at + Vec3::new(side * 1.72, 1.1, 0.1),
                        Quat::IDENTITY,
                    );
                }
            }
        }
        scene.add(
            Mesh::new(Geometry::custom(seats.mesh()), velvet)
                .with_name("again-cinema-velvet")
                .with_pickable(false),
        );
        let mut screen = Batch::new();
        let p = |x: f32, y: f32| c + Vec3::new(x, y, z);
        screen.quad(
            [p(-half, low), p(half, low), p(half, top), p(-half, top)],
            [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            Vec3::Z,
        );
        // A little light of its own, or its lower edge, where the rows are, is a hole.
        let white = crate::interact::kit::plain(0xa89878, 0.9, 0.0).with_emissive(0.05);
        add_batch(scene, screen, white, "again-screen", false);

        let film = register(scene, &film());
        let mut light = SpotLight::new(c, Vec3::NEG_Z, 0xffffff, 0.0, 60.0, 0.95).with_gobo(film);
        light.cast_shadow = true;
        let mut case = Parts::new();
        case.block(
            Vec3::new(0.56, 0.7, 1.2),
            0.06,
            Vec3::new(0.0, 0.05, 0.75),
            Quat::IDENTITY,
        );
        let iron = ctx.material(scene, "rust_steel", 1.0)?;
        let case = Mesh::new(Geometry::custom(case.mesh()), iron)
            .with_name("again-projector")
            .with_cast_shadow(false);
        Ok(Self {
            light: scene.add_spot_light(light),
            case: scene.add(case),
        })
    }

    /// The projector runs while the rider is on the way to it and in the hall.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32) {
        let hall = way.stops.hall;
        let lit = smooth(hall.0 - 40.0, hall.0 - 6.0, s) * smooth(hall.1 - 1.0, hall.1 - 15.0, s);
        let (behind, over, aside) = LENS;
        let (at, on) = way.afloat(s, -behind, aside);
        let at = at + Vec3::Y * over;
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.position = at;
            light.direction =
                (on.cross(Vec3::NEG_Y) + on * 0.2 + Vec3::Y * 0.42).normalize_or(Vec3::Y);
            light.intensity = 1300.0 * lit;
        }
        if let Some(transform) = scene.transform_mut(self.case) {
            transform.visible = lit > 0.0;
            transform.position = at;
        }
    }
}
