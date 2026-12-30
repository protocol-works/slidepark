//! The tram car, built around the passenger: an old saloon with dark varnished framing,
//! scuffed slatted benches down both sides, a boarded arched ceiling on timber ribs with
//! advert cards in the cove, brass poles and strap rails, leather straps, milk-glass lamps and
//! dirty windows, between two open driving platforms.
//!
//! The car faces `-Z`. Its origin is the rail point under the passenger, who sits on the
//! right-hand bench looking across the car, so the body is built [`SEAT`] to the left of it.
//!
//! - `parts.rs`: timber, bands and the roof arch.
//! - `fittings.rs`: benches, brass, lamps, straps and the driver's controls.
//! - `glass.rs`: the grimy panes.
//! - `outside.rs`: roof, underframe and running gear.
//! - `loan.rs`: what the car in the depot has of this one.

mod fittings;
mod glass;
pub(in crate::links) mod loan;
mod outside;
mod parts;

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::hill::Hour;
use super::super::meshkit::{Batch, tint};
use crate::zone::{BuildCtx, BuildResult};
use parts::{arch_skin, board, lunette, rib};

/// Height of the passenger's eye above the rail: seated on the right-hand bench.
pub(super) const EYE_HEIGHT: f32 = 1.76;
/// How far right of the car's centre line the passenger sits.
pub(in crate::links) const SEAT: f32 = 0.74;

/// Top of the floor boards above the rail.
pub(in crate::links) const FLOOR: f32 = 0.55;
/// Half the inside width of the saloon.
pub(in crate::links) const HALF_WIDTH: f32 = 1.12;
/// Distance from the passenger to each bulkhead between saloon and platform.
pub(in crate::links) const BULKHEAD: f32 = 3.9;
/// Distance from the passenger to each end of the car.
const END: f32 = 5.3;
/// Window sill and window head.
pub(in crate::links) const SILL: f32 = 1.42;
pub(in crate::links) const HEAD: f32 = 2.54;
/// Where the ceiling arch springs from the walls, and how far it rises to the crown.
pub(in crate::links) const SPRING: f32 = 2.62;
pub(in crate::links) const RISE: f32 = 0.48;
/// Spacing of the window posts and roof ribs.
pub(in crate::links) const BAY: f32 = 1.3;

/// A light that travels with the car, in the car's own coordinates.
#[derive(Clone, Copy, Debug)]
pub(super) struct CarLight {
    /// Position in the car.
    pub at: Vec3,
    /// Colour, sRGB.
    pub color: u32,
    /// Strength and reach in metres.
    pub intensity: f32,
    pub range: f32,
}

/// The finished car.
pub(super) struct Car {
    /// The group the ride moves along the passenger's rail.
    pub node: NodeId,
    /// The car body inside it, centred on the track.
    pub body: NodeId,
    /// Groups of straps, each swinging about the rail it hangs from.
    pub straps: [NodeId; 4],
    /// The lamps and the bounce light they and the sun leave in the saloon.
    pub lights: Vec<CarLight>,
}

/// Geometry collected per material.
#[derive(Default)]
struct Batches {
    varnish: Batch,
    floor: Batch,
    ceiling: Batch,
    adverts: Batch,
    bench: Batch,
    poles: Batch,
    rails: Batch,
    iron: Batch,
    livery: Batch,
    cream: Batch,
    roof: Batch,
}

/// What everything over the heads of the passengers is made of.
struct Looks {
    varnish: StandardMaterial,
    ceiling: StandardMaterial,
    adverts: StandardMaterial,
    poles: StandardMaterial,
    rails: StandardMaterial,
}

impl Looks {
    fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let brass = ctx.material(scene, "tram_brass", 1.0)?.with_metallic(1.0);
        Ok(Self {
            varnish: ctx
                .material(scene, "tram_varnish", 0.9)?
                .with_normal_scale(0.3),
            ceiling: ctx
                .material(scene, "tram_ceiling", 1.0)?
                .with_normal_scale(0.25)
                .with_roughness(0.82),
            adverts: ctx
                .material(scene, "tram_adverts", 1.0)?
                .with_roughness(0.62),
            poles: brass.with_uv_scale(9.0, 0.5),
            rails: brass.with_uv_scale(9.0, 1.0 / 0.65),
        })
    }
}

/// The walls, bulkheads, ends, floor and ceiling.
fn shell(b: &mut Batches) {
    let dado_mid = (FLOOR + SILL) * 0.5;
    let dado_half = (SILL - FLOOR) * 0.5;
    let light_mid = (SILL + HEAD) * 0.5;
    let light_half = (HEAD - SILL) * 0.5;
    for side in [-1.0_f32, 1.0] {
        let x = side * HALF_WIDTH;
        // Matchboard below the windows, coach panels outside.
        board(
            &mut b.varnish,
            Vec3::new(x + side * 0.012, dado_mid, 0.0),
            Vec3::new(0.012, dado_half, BULKHEAD),
            1,
        );
        b.livery.cuboid(
            Vec3::new(x + side * 0.045, dado_mid - 0.07, 0.0),
            Vec3::new(0.02, dado_half + 0.07, BULKHEAD + 0.05),
            Quat::IDENTITY,
        );
        for k in 0..=6 {
            let z = -BULKHEAD + BAY * k as f32;
            board(
                &mut b.varnish,
                Vec3::new(x + side * 0.02, light_mid, z),
                Vec3::new(0.045, light_half, 0.045),
                1,
            );
        }
        for end in [-1.0_f32, 1.0] {
            board(
                &mut b.varnish,
                Vec3::new(x + side * 0.02, (FLOOR + HEAD) * 0.5, end * END),
                Vec3::new(0.05, (HEAD - FLOOR) * 0.5, 0.05),
                1,
            );
        }
        board(
            &mut b.varnish,
            Vec3::new(side * (HALF_WIDTH - 0.01), SILL, 0.0),
            Vec3::new(0.075, 0.02, BULKHEAD),
            2,
        );
        board(
            &mut b.varnish,
            Vec3::new(x + side * 0.012, (HEAD + SPRING) * 0.5, 0.0),
            Vec3::new(0.052, (SPRING - HEAD) * 0.5 + 0.012, END),
            2,
        );
        b.cream.cuboid(
            Vec3::new(x + side * 0.072, (HEAD + SPRING) * 0.5 + 0.03, 0.0),
            Vec3::new(0.012, (SPRING - HEAD) * 0.5 + 0.07, END + 0.06),
            Quat::IDENTITY,
        );
    }
    // The bulkheads: panelled below, glazed above, an open doorway in the middle.
    for end in [-1.0_f32, 1.0] {
        let z = end * BULKHEAD;
        for side in [-1.0_f32, 1.0] {
            let (x0, x1) = (0.42, HALF_WIDTH);
            let (mid, half) = (side * (x0 + x1) * 0.5, (x1 - x0) * 0.5);
            board(
                &mut b.varnish,
                Vec3::new(mid, dado_mid, z),
                Vec3::new(half, dado_half, 0.02),
                1,
            );
            board(
                &mut b.varnish,
                Vec3::new(side * 0.42, (FLOOR + HEAD) * 0.5, z),
                Vec3::new(0.04, (HEAD - FLOOR) * 0.5, 0.05),
                1,
            );
            board(
                &mut b.varnish,
                Vec3::new(mid, SILL, z),
                Vec3::new(half, 0.02, 0.05),
                0,
            );
        }
        board(
            &mut b.varnish,
            Vec3::new(0.0, HEAD + 0.04, z),
            Vec3::new(HALF_WIDTH, 0.05, 0.05),
            0,
        );
        lunette(&mut b.varnish, z, HEAD + 0.08, 0.03);
        b.poles.cuboid(
            Vec3::new(0.0, FLOOR + 0.004, z),
            Vec3::new(0.38, 0.005, 0.07),
            Quat::IDENTITY,
        );
    }
    // The ends: a dash below, three lights above.
    for end in [-1.0_f32, 1.0] {
        let z = end * END;
        board(
            &mut b.varnish,
            Vec3::new(0.0, dado_mid, z + end * 0.012),
            Vec3::new(HALF_WIDTH, dado_half, 0.012),
            1,
        );
        b.livery.cuboid(
            Vec3::new(0.0, dado_mid - 0.07, z + end * 0.045),
            Vec3::new(HALF_WIDTH + 0.065, dado_half + 0.07, 0.02),
            Quat::IDENTITY,
        );
        for x in [-0.4_f32, 0.4] {
            board(
                &mut b.varnish,
                Vec3::new(x, light_mid, z + end * 0.02),
                Vec3::new(0.04, light_half, 0.04),
                1,
            );
        }
        board(
            &mut b.varnish,
            Vec3::new(0.0, SILL, z - end * 0.02),
            Vec3::new(HALF_WIDTH, 0.02, 0.085),
            0,
        );
        board(
            &mut b.varnish,
            Vec3::new(0.0, HEAD + 0.04, z + end * 0.02),
            Vec3::new(HALF_WIDTH + 0.05, 0.05, 0.05),
            0,
        );
        lunette(&mut b.varnish, z + end * 0.02, HEAD + 0.08, 0.04);
    }

    // The floor: one skin, the texture spanning the width and repeating along the car.
    let w = HALF_WIDTH + 0.05;
    let uv = |x: f32, z: f32| [(z + END) / 4.48, (x + HALF_WIDTH) / (2.0 * HALF_WIDTH)];
    b.floor.quad(
        [
            Vec3::new(-w, FLOOR, -END),
            Vec3::new(w, FLOOR, -END),
            Vec3::new(w, FLOOR, END),
            Vec3::new(-w, FLOOR, END),
        ],
        [uv(-w, -END), uv(w, -END), uv(w, END), uv(-w, END)],
        Vec3::Y,
    );

    overhead(b, END + 0.02);
    for end in [-1.0_f32, 1.0] {
        rib(&mut b.varnish, end * (END - 0.05), 0.05, 0.05);
    }
}

/// The ceiling, `far` to either side of the middle: painted boards on the arch, a lamp at the middle of every
/// second bay.
fn overhead(b: &mut Batches, far: f32) {
    arch_skin(
        &mut b.ceiling,
        (-far, far),
        (0.0, PI),
        28,
        0.0,
        true,
        |t, z| [(z + BULKHEAD) / (2.0 * BAY), t * 0.72],
    );
    for k in 0..=6 {
        rib(&mut b.varnish, -BULKHEAD + BAY * k as f32, 0.05, 0.05);
    }
    // Advert cards in the cove above the windows, one panel of the sheet per bay.
    const COVE: f32 = 0.64;
    for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
        for k in 0..6 {
            let z0 = -BULKHEAD + BAY * k as f32 + 0.025;
            let z1 = z0 + BAY - 0.05;
            let cell = (k * 3 + index * 5) % 8;
            let (col, row) = ((cell % 2) as f32, (cell / 2) as f32);
            let angles = if side < 0.0 {
                (0.0, COVE)
            } else {
                (PI, PI - COVE)
            };
            arch_skin(&mut b.adverts, (z0, z1), angles, 5, 0.014, true, |t, z| {
                // Read left to right as the passenger faces the wall.
                let along = (z - z0) / (z1 - z0);
                let reading = if side < 0.0 { 1.0 - along } else { along };
                [(col + reading) * 0.5, (row + 1.0 - t) * 0.25]
            });
        }
    }
}

/// Which car it is: what it has over its roof and its doorways depends on that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::links) enum Duty {
    /// Back up the hill, on the first laps: its trolley pole is tied down, and over each doorway is a
    /// roller blind in its box.
    UpTheHill,
    /// The late tram: its pole is tied down too, and in place of a blind it has a board.
    Late,
    /// At its stand in Terminus: no blind, and no pole. Whoever wants that on the wire adds one.
    AtTheStand,
}

impl Duty {
    /// Whether the trolley pole is tied down on the roof.
    const fn has_pole_tied(self) -> bool {
        matches!(self, Self::UpTheHill | Self::Late)
    }

    /// Whether the boxes of the roller blinds are there.
    const fn has_blinds(self) -> bool {
        matches!(self, Self::UpTheHill)
    }
}

/// Builds the car in `scene`, lit for `hour`, with what it needs for its `duty`.
pub(super) fn add_car(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    duty: Duty,
) -> BuildResult<Car> {
    let carriage = scene.add_group("tram-car", Transform::default());
    let node = scene.add_group_to(carriage, "tram-body", Transform::from_xyz(-SEAT, 0.0, 0.0));
    let mut b = Batches::default();
    shell(&mut b);
    fittings::benches(&mut b);
    fittings::brass(&mut b);
    fittings::controls(&mut b);
    if duty.has_blinds() {
        fittings::blinds(&mut b);
    }
    outside::add(&mut b, duty.has_pole_tied());

    let tinted = |mut m: StandardMaterial, hex: u32, gain: f32| {
        m.color = tint(hex, gain);
        m
    };
    let looks = Looks::new(scene, ctx)?;
    let iron = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.3);
    let parts: [(Batch, StandardMaterial, &str, bool); 11] = [
        (
            b.varnish,
            looks.varnish,
            "tram-varnish",
            true,
        ),
        (
            b.floor,
            ctx.material(scene, "tram_floor", 1.0)?,
            "tram-floor",
            true,
        ),
        (
            b.ceiling,
            looks.ceiling,
            "tram-ceiling",
            false,
        ),
        (
            b.adverts,
            looks.adverts,
            "tram-adverts",
            false,
        ),
        (
            b.bench,
            ctx.material(scene, "tram_bench", 1.1)?
                .with_normal_scale(0.28)
                .with_roughness(0.72),
            "tram-benches",
            true,
        ),
        (b.poles, looks.poles, "tram-brass", true),
        (
            b.rails,
            looks.rails,
            "tram-brass",
            false,
        ),
        (b.iron, tinted(iron, 0x4a4642, 1.0), "tram-iron", true),
        (
            b.livery,
            tinted(ctx.material(scene, "tram_livery", BAY)?, 0xc88a82, 1.0)
                .with_roughness(0.58),
            "tram-livery",
            true,
        ),
        (
            b.cream,
            tinted(ctx.material(scene, "tram_paint", 1.4)?, 0xd9cfaa, 1.0),
            "tram-cream",
            true,
        ),
        (
            b.roof,
            tinted(ctx.material(scene, "concrete", 2.2)?, 0x6a6a60, 1.0),
            "tram-roof",
            true,
        ),
    ];
    for (batch, material, name, shadow) in parts {
        for mesh in batch.finish() {
            scene.add_mesh_to(
                node,
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(shadow),
            );
        }
    }
    let lights = fittings::add_lamps(scene, node);
    let straps = fittings::add_straps(scene, ctx, node)?;
    glass::add(scene, ctx, node, hour)?;
    Ok(Car {
        node: carriage,
        body: node,
        straps,
        lights,
    })
}
