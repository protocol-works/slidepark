//! The waterslide tube: faded translucent fibreglass sections bolted together at flanges, a
//! stream of water along the bottom, grime, algae, leaves, cracked and patched panels, open
//! flume lengths and a steel sleeve at each end where the tube passes through a building's wall.
//!
//! [`add_tube`] builds the tube the rider is in; `tube/far.rs` builds the cheaper version the
//! other slides are seen as from the hillside.
//!
//! `tube/wall.rs` draws the wall, `tube/water.rs` the stream and `tube/dressing.rs` the litter.

mod dressing;
mod far;
mod parts;
mod wall;
mod water;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Batch, add_batch, hoop, smooth, tint};
use super::rail::Rail;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

pub(super) use far::add_far_tube;
use parts::{Ring, shell, strip};
use wall::{Panel, Walls};

/// How one section of tube is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Opaque riveted steel: the ends, where the tube passes through a wall.
    Sleeve,
    /// A whole translucent section.
    Closed,
    /// A translucent section with shards broken out of it.
    Cracked,
    /// An open flume: the top third of the tube is missing.
    Open,
}

/// One section of tube.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    /// Plastic colour, sRGB.
    pub color: u32,
    /// How it is built.
    pub form: Form,
}

/// How far gone a tube is: which grime it wears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wear {
    /// Faded and scuffed, but looked after until the end.
    Clean,
    /// Streaked, with algae along the waterline.
    Worn,
    /// Mould, soot and crazed gelcoat.
    Derelict,
}

impl Wear {
    /// The name its textures go by.
    fn name(self) -> &'static str {
        match self {
            Self::Clean => "clean",
            Self::Worn => "worn",
            Self::Derelict => "derelict",
        }
    }

    /// One step younger.
    fn milder(self) -> Self {
        match self {
            Self::Derelict => Self::Worn,
            _ => Self::Clean,
        }
    }
}

/// How a tube looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TubeStyle {
    /// Inner radius in metres.
    pub radius: f32,
    /// Length of one section in metres.
    pub section_len: f32,
    /// Vertices around the tube.
    pub radial_segments: u32,
    /// Length in metres of the steel sleeve at each end. The zone swap is hidden here.
    pub sleeve: f32,
    /// Direction towards the sun, for the light that falls through broken panels.
    pub sun_dir: Vec3,
    /// How weathered the wall is.
    pub wear: Wear,
    /// How much of the light that lands on the outside of a wall comes out of the inside.
    pub glow: f32,
    /// How much the transmitted light takes the sun's colour instead of the plastic's, `0..=1`.
    pub glow_warmth: f32,
    /// How much leaf litter has collected, `1.0` being a normal autumn's worth.
    pub litter: f32,
    /// The share of sections in the worst state, crazed and patched with resin, `0..=1`.
    pub patches: f32,
    /// Half the arc of wall an open flume keeps, measured from the bottom, in radians. Lower
    /// it (to about `1.2`) for a shallower trough with more of the hillside in view.
    pub open_half_arc: f32,
    /// Sunlight, linear RGB: the colour of what comes through the wall and glints on the water.
    pub sun_color: [f32; 3],
}

impl Default for TubeStyle {
    fn default() -> Self {
        Self {
            radius: 0.85,
            section_len: 2.4,
            radial_segments: 48,
            sleeve: 6.0,
            sun_dir: Vec3::new(-0.6, 0.2, 0.75),
            wear: Wear::Worn,
            glow: 0.4,
            glow_warmth: 0.25,
            litter: 1.0,
            patches: 0.0,
            open_half_arc: OPEN_HALF_ARC,
            sun_color: [1.0, 0.58, 0.28],
        }
    }
}

/// The usual [`TubeStyle::open_half_arc`].
pub(super) const OPEN_HALF_ARC: f32 = 1.62;

impl TubeStyle {
    /// Half the arc an open flume keeps: never so little that the stream would spill.
    pub(super) fn open_arc(&self) -> f32 {
        self.open_half_arc.clamp(1.05, 2.6)
    }
}

/// The sections a tube along `rail` is divided into: `(count, length of each)`.
pub(super) fn sections(rail: &Rail, style: &TubeStyle) -> (usize, f32) {
    let count = (rail.length() / style.section_len.max(0.5)).ceil().max(1.0) as usize;
    (count, rail.length() / count as f32)
}

/// Sides of a flange or rib: enough that the rider, a hand's breadth away, sees a circle.
const HOOP_SIDES: u32 = 40;

/// An interior rib or gasket ring that tapers smoothly into the wall below the waterline
/// (`|phi| < 0.64`) so open flume joints never poke out of the flat water sheet as sharp horns.
#[allow(
    clippy::too_many_arguments,
    reason = "a ring in a frame has this many dimensions"
)]
fn recessed_hoop(
    batch: &mut Batch,
    center: Vec3,
    tangent: Vec3,
    right: Vec3,
    up: Vec3,
    wall_radius: f32,
    inset_outer: f32,
    depth: f32,
    half: f32,
    half_arc: f32,
    segments: u32,
) {
    let out = |phi: f32| -up * phi.cos() + right * phi.sin();
    let radii = |phi: f32| {
        let keep = smooth(0.38, 0.66, phi.abs());
        let outer = wall_radius - inset_outer * keep;
        let inner = outer - depth * keep;
        (inner, outer)
    };
    for k in 0..segments {
        let phi0 = -half_arc + 2.0 * half_arc * k as f32 / segments as f32;
        let phi1 = -half_arc + 2.0 * half_arc * (k + 1) as f32 / segments as f32;
        let (in0, out0) = radii(phi0);
        let (in1, out1) = radii(phi1);
        if (out0 - in0) < 1e-4 && (out1 - in1) < 1e-4 {
            continue;
        }
        let (o0, o1) = (out(phi0), out(phi1));
        let p = |o: Vec3, r: f32, side: f32| center + o * r + tangent * (side * half);
        let (u0, u1) = (phi0 * wall_radius, phi1 * wall_radius);
        batch.quad_n(
            [
                p(o0, in0, -1.0),
                p(o1, in1, -1.0),
                p(o1, in1, 1.0),
                p(o0, in0, 1.0),
            ],
            [[u0, 0.0], [u1, 0.0], [u1, 2.0 * half], [u0, 2.0 * half]],
            [-o0, -o1, -o1, -o0],
            -(o0 + o1),
        );
        for side in [-1.0_f32, 1.0] {
            batch.quad(
                [
                    p(o0, in0, side),
                    p(o1, in1, side),
                    p(o1, out1, side),
                    p(o0, out0, side),
                ],
                [
                    [u0, 0.0],
                    [u1, 0.0],
                    [u1, (out1 - in1).max(1e-3)],
                    [u0, (out0 - in0).max(1e-3)],
                ],
                tangent * side,
            );
        }
    }
}

/// Adds the tube the rider travels through, swept along `rail`. `plan` gives each section's
/// colour and form; the first and last [`TubeStyle::sleeve`] metres are always steel.
pub fn add_tube(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    plan: &dyn Fn(usize, f32) -> Section,
) -> BuildResult<()> {
    let length = rail.length();
    let radius = style.radius;
    let (count, step) = sections(rail, style);

    let paint = ctx
        .assets
        .texture("links/tube_paint_albedo.jpg", TexKind::Color)?;
    let paint = register(scene, &paint);
    let paint_rough = ctx
        .assets
        .texture("links/tube_paint_roughness.jpg", TexKind::Data)?;
    let paint_rough = register(scene, &paint_rough);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);
    let mut walls = Walls::new(scene, ctx, style, step)?;
    let roofless = walls.roofless;
    let sun = style.sun_dir.normalize_or(Vec3::Y);

    // Per colour: the steel flanges outside and the painted ribs inside.
    let mut flanges: Vec<(u32, Batch, Batch)> = Vec::new();
    let mut trim = Batch::new();
    let mut lips = Batch::new();
    let mut bolts: Vec<Mat4> = Vec::new();
    let mut forms = Vec::with_capacity(count);
    let mut couplings = Batch::new();
    // The colour the tube was built in: any other is a section replaced since.
    let mut original = None;
    let mut previous: Option<u32> = None;
    let mut runs: Vec<(f32, f32, [f32; 3], bool)> = Vec::new();
    let bolt = |at: Vec3, axis: Vec3| {
        Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, axis), at)
    };

    let at = |i: usize| {
        let mid = (i as f32 + 0.5) * step;
        let mut section = plan(i, mid);
        if mid < style.sleeve || mid > length - style.sleeve {
            section.form = Form::Sleeve;
        }
        section
    };
    // Whole sections are laid two to a mesh: the wall textures span a pair.
    let mut paired = false;
    for i in 0..count {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let mid = (from + to) * 0.5;
        let section = at(i);
        forms.push(section.form);
        let half_arc = if section.form == Form::Open {
            style.open_arc()
        } else {
            std::f32::consts::PI
        };
        let ring = Ring {
            radius,
            half_arc,
            segments: style.radial_segments,
        };

        if section.form == Form::Sleeve {
            // Steel, darker the deeper into the wall it runs.
            let depth = if mid < length * 0.5 {
                mid
            } else {
                length - mid
            };
            let k = 0.05 + 0.3 * (depth / style.sleeve).clamp(0.0, 1.0).powi(2);
            let mut material = steel.with_double_sided(true);
            material.color = [k * 0.85, k * 0.95, k];
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, from, to, &ring, false)),
                    material,
                )
                .with_name("tube-sleeve")
                .with_cast_shadow(false),
            );
        } else {
            let renewed = *original.get_or_insert(section.color) != section.color;
            let pair =
                !paired && section.form != Form::Cracked && i + 1 < count && at(i + 1) == section;
            let panel = Panel {
                index: i,
                from,
                to: if pair { to + step } else { to },
                color: section.color,
                form: section.form,
                renewed,
            };
            if !paired {
                walls.add(scene, ctx, rail, &panel)?;
            }
            paired = pair;
        }
        // The water mirrors whatever wall is over it.
        let over = match section.form {
            Form::Sleeve => [0.05, 0.055, 0.06],
            _ => tint(section.color, 0.8),
        };
        let open = section.form == Form::Open;
        match runs.last_mut() {
            Some(run) if run.2 == over && run.3 == open => run.1 = to,
            _ => runs.push((from, to, over, open)),
        }

        // The joint this section starts at: flanges outside, a gasket inside, bolts through.
        let (center, (tangent, right, up)) = (rail.position(from), rail.frame(from));
        let slot = match flanges.iter().position(|(c, ..)| *c == section.color) {
            Some(slot) => slot,
            None => {
                flanges.push((section.color, Batch::new(), Batch::new()));
                flanges.len() - 1
            }
        };
        let (_, batch, ribs) = &mut flanges[slot];
        let heavy = section.form == Form::Sleeve;
        // Where a replacement section meets the old tube the two were never the same moulding:
        // a wide steel coupling band takes up the difference.
        if !heavy && previous.is_some_and(|c| c != section.color) {
            hoop(
                &mut couplings,
                center,
                tangent,
                right,
                up,
                (radius - 0.022, radius + 0.13),
                0.12,
                half_arc,
                HOOP_SIDES,
            );
            for b in 0..40 {
                let phi = -half_arc * 0.96 + 2.0 * half_arc * 0.96 * (b as f32 + 0.5) / 40.0;
                let out = -up * phi.cos() + right * phi.sin();
                for side in [-0.08_f32, 0.08] {
                    bolts.push(bolt(center + out * (radius - 0.008) + tangent * side, out));
                }
            }
        }
        if !heavy {
            previous = Some(section.color);
        }
        let (reach, half) = if heavy { (0.16, 0.06) } else { (0.1, 0.045) };
        hoop(
            batch,
            center,
            tangent,
            right,
            up,
            (radius + 0.004, radius + reach),
            half,
            half_arc,
            HOOP_SIDES,
        );
        recessed_hoop(
            ribs,
            center,
            tangent,
            right,
            up,
            radius,
            0.0,
            0.045,
            0.05,
            half_arc,
            HOOP_SIDES,
        );
        recessed_hoop(
            &mut trim,
            center,
            tangent,
            right,
            up,
            radius,
            0.04,
            0.008,
            0.012,
            half_arc,
            HOOP_SIDES,
        );
        let count_bolts = if section.form == Form::Open { 10 } else { 16 };
        for b in 0..count_bolts {
            let phi =
                -half_arc * 0.94 + 2.0 * half_arc * 0.94 * (b as f32 + 0.5) / count_bolts as f32;
            let out = -up * phi.cos() + right * phi.sin();
            bolts.push(bolt(center + out * (radius + reach * 0.62), tangent));
        }
        // Side seams: a bolted strip down each side of a closed section.
        if section.form != Form::Sleeve {
            for side in [-1.0_f32, 1.0] {
                strip(
                    ribs,
                    rail,
                    from,
                    to,
                    radius - 0.014,
                    side * TAU * 0.25,
                    0.04,
                    true,
                );
                strip(
                    batch,
                    rail,
                    from,
                    to,
                    radius + 0.03,
                    side * TAU * 0.25,
                    0.045,
                    false,
                );
                let mut s = from + 0.2;
                while s < to - 0.1 {
                    let (c, (_, r, _)) = (rail.position(s), rail.frame(s));
                    bolts.push(bolt(c + r * (side * (radius - 0.006)), r * side));
                    s += 0.4;
                }
                if section.form == Form::Open {
                    // The rolled lip along the cut edge shows the wall's thickness.
                    let phi = side * style.open_arc();
                    let edge = |s: f32| {
                        let (c, (_, r, u)) = (rail.position(s), rail.frame(s));
                        c + (-u * phi.cos() + r * phi.sin()) * (radius + 0.012)
                    };
                    let n = ((to - from) / 0.4).ceil().max(1.0) as u32;
                    for j in 0..n {
                        let (a, b) = (
                            from + (to - from) * j as f32 / n as f32,
                            from + (to - from) * (j + 1) as f32 / n as f32,
                        );
                        lips.rod(edge(a), edge(b), 0.03, 12);
                    }
                }
            }
        }
    }

    let painted = |color: [f32; 3]| {
        StandardMaterial::new(color, 0.0, 1.0)
            .with_albedo_map(paint)
            .with_roughness_map(paint_rough)
            .with_ao_map(roofless)
            .with_uv_scale(1.7, 1.7)
    };
    for (color, batch, ribs) in flanges {
        // Steel painted to match the plastic once; chipped back to rust now.
        let c = tint(color, 0.55);
        add_batch(
            scene,
            batch,
            painted([0.25 + c[0], 0.25 + c[1], 0.25 + c[2]]).with_metallic(0.3),
            "tube-flanges",
            false,
        );
        // The ribs inside are moulded in the same plastic, a shade deeper.
        add_batch(scene, ribs, painted(tint(color, 0.6)), "tube-ribs", false);
    }
    let mut gasket = steel;
    gasket.color = [0.2, 0.22, 0.18];
    add_batch(scene, trim, gasket.with_metallic(0.2), "tube-trim", false);
    add_batch(
        scene,
        lips,
        painted([0.62, 0.64, 0.6]).with_metallic(0.4),
        "tube-lips",
        false,
    );
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            CylinderGeometry::new(0.012, 0.012, 0.04, 8),
            StandardMaterial::from_hex(0x3a2c24)
                .with_metallic(0.8)
                .with_roughness(0.6),
            bolts,
        )
        .with_name("tube-bolts")
        .with_pickable(false)
        .with_cast_shadow(false),
    );
    walls.finish(scene);
    add_batch(
        scene,
        couplings,
        steel.with_metallic(0.5),
        "tube-couplings",
        false,
    );

    // The steel carries on into the dark past both ends of the rail, so the rider never sees
    // an end to the tube.
    let dark = Ring {
        radius,
        half_arc: std::f32::consts::PI,
        segments: style.radial_segments,
    };
    let mut black = steel.with_double_sided(true);
    black.color = [0.03, 0.03, 0.03];
    for (a, b) in [(-8.0, 0.0), (length, length + 8.0)] {
        scene.add(
            Mesh::new(Geometry::custom(shell(rail, a, b, &dark, false)), black)
                .with_name("tube-sleeve")
                .with_cast_shadow(false),
        );
    }
    let plug = StandardMaterial::from_hex(0x000000)
        .with_roughness(1.0)
        .with_double_sided(true);
    for s in [-8.0, length + 8.0] {
        let (center, tangent) = parts::sample(rail, s);
        scene.add(
            Mesh::new(
                CylinderGeometry::new(radius + 0.05, radius + 0.05, 0.06, 24),
                plug,
            )
            .with_name("tube-end")
            .with_position(center)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, tangent))
            .with_cast_shadow(false),
        );
    }

    dressing::add_litter(scene, ctx, rail, style, &forms, step)?;

    let look = water::WaterLook {
        radius,
        section_len: step,
        sun_dir: sun,
        warm: style.sun_color,
    };
    water::add_water(scene, rail, &look, &runs);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tube_is_cut_into_whole_sections_of_about_the_styled_length() {
        let curve = CatmullRomCurve::new(vec![
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(4.0, 8.0, -12.0),
            Vec3::new(0.0, 5.0, -24.0),
        ]);
        let rail = Rail::from_curve(&curve, 0.3);
        let style = TubeStyle::default();
        let (count, step) = sections(&rail, &style);
        assert!((count as f32 * step - rail.length()).abs() < 1e-3);
        assert!(step <= style.section_len && step > style.section_len * 0.8);
    }
}
