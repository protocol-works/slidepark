//! The waterslide tube: faded translucent fibreglass sections bolted together at flanges, a
//! stream of water along the bottom, grime, algae, leaves, cracked and patched panels, open
//! flume lengths and a steel sleeve at each end where the tube passes through a building's wall.
//!
//! [`add_tube`] builds the tube the rider is in; `tube/far.rs` builds the cheaper version the
//! other slides are seen as from the hillside.
//!
//! The wall is drawn as two layers. The outer one transmits a blurred view of the hillside.
//! The inner one is additive and shaded as if lit from outside, so the side of the tube that
//! faces the sun glows, and trees and towers cast their shadows onto it.

mod dressing;
mod far;
mod parts;
mod water;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Batch, add_batch, hash1, hoop, tint};
use super::rail::Rail;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

pub(super) use far::add_far_tube;
use parts::{Ring, shell, strip};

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
    /// The wall textures: the usual one and one mixed in now and then.
    fn textures(self) -> [&'static str; 2] {
        match self {
            Self::Clean => ["clean", "worn"],
            Self::Worn => ["worn", "clean"],
            Self::Derelict => ["derelict", "worn"],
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
    /// The share of closed sections with a steel plate riveted over a crack, `0..=1`.
    pub patches: f32,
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
        }
    }
}

/// Half the arc of wall an open flume keeps, measured from the bottom, in radians.
pub(super) const OPEN_HALF_ARC: f32 = 1.62;

/// The sections a tube along `rail` is divided into: `(count, length of each)`.
pub(super) fn sections(rail: &Rail, style: &TubeStyle) -> (usize, f32) {
    let count = (rail.length() / style.section_len.max(0.5)).ceil().max(1.0) as usize;
    (count, rail.length() / count as f32)
}

/// Whether the wall shades the inside of the tube.
const WALL_CASTS: bool = true;

/// Sides of a flange or rib: enough that the rider, a hand's breadth away, sees a circle.
const HOOP_SIDES: u32 = 72;

/// A beam of sunlight through a hole: brightest down its middle, fading as it goes.
const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let across = 1.0 - abs(in.uv.x * 2.0 - 1.0);
    let along = in.uv.y;
    let a = pow(across, 1.6) * smoothstep(0.0, 0.06, along) * (1.0 - along * 0.6) * model.custom[0].a;
    return vec4<f32>(model.custom[0].rgb, a);
}
"#;

/// The patch of sun a beam leaves on the far wall: a hard-edged, ragged blob.
const PATCH_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv * 2.0 - vec2<f32>(1.0);
    let angle = atan2(p.y, p.x);
    let ragged = 0.72 + 0.14 * sin(angle * 5.0 + 1.0) + 0.09 * sin(angle * 9.0);
    let a = smoothstep(ragged, ragged - 0.07, length(p)) * model.custom[0].a;
    return vec4<f32>(model.custom[0].rgb, a);
}
"#;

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

    let mut load = |scene: &mut Scene, file: &str, kind: TexKind| -> BuildResult<TextureId> {
        Ok(register(scene, &ctx.assets.texture(file, kind)?))
    };
    let names = style.wear.textures();
    let mut pair = |scene: &mut Scene, name: &str| -> BuildResult<(TextureId, TextureId)> {
        Ok((
            load(
                scene,
                &format!("links/tube_wall_{name}_albedo.jpg"),
                TexKind::Color,
            )?,
            load(
                scene,
                &format!("links/tube_wall_{name}_roughness.jpg"),
                TexKind::Data,
            )?,
        ))
    };
    let maps = [pair(scene, names[0])?, pair(scene, names[1])?];
    let cracked = load(scene, "links/tube_cracked_albedo.png", TexKind::Color)?;
    let paint = load(scene, "links/tube_paint_albedo.jpg", TexKind::Color)?;
    let paint_rough = load(scene, "links/tube_paint_roughness.jpg", TexKind::Data)?;
    let bump = ctx
        .assets
        .normal_from_height("links/plastic_grime_height.jpg", 1.2)?;
    let bump = register(scene, &bump);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);

    // UVs run along the tube in metres and once around it. The wall textures span two sections
    // with a joint's stains at each end and in the middle, so `scale` lays them out section by
    // section; `offset` turns and mirrors them so that no two sections weather alike.
    let along = 1.0 / (2.0 * step);
    // Little of the sky finds its way into a closed tube: without this the wall mirrors the
    // whole evening sky at a glancing angle and the tube fills with a milky veil.
    let mut shade = |level: u8| {
        scene.add_texture(Texture2D::from_linear_rgba8(
            1,
            1,
            vec![level, level, level, 255],
        ))
    };
    let (enclosed, roofless, none) = (shade(120), shade(200), shade(0));
    let wall_material =
        |color: [f32; 3], map: (TextureId, TextureId), holes: bool, open: bool, uv: [f32; 3]| {
            let mut m = StandardMaterial::new(color, 0.0, 0.9)
                .with_albedo_map(map.0)
                .with_roughness_map(map.1)
                .with_normal_map(bump)
                .with_normal_scale(0.4)
                .with_uv_scale(along, uv[2])
                .with_uv_offset(uv[0], uv[1])
                .with_transmission(0.1, 1.3)
                .with_thickness(0.02)
                .with_ao_map(if open { roofless } else { enclosed })
                .with_double_sided(true);
            if holes {
                m = m.with_alpha_cutoff(0.5);
            }
            m
        };
    let glow_material = |color: [f32; 3], map: TextureId, holes: bool, uv: [f32; 3]| {
        // Fairly smooth, so that its highlight is a soft hot spot where the sun stands behind
        // the wall: a rough surface lit from behind throws a grey sheen over the whole of it.
        let mut m = StandardMaterial::new(color, 0.0, 0.2)
            .with_albedo_map(map)
            .with_uv_scale(along, uv[2])
            .with_uv_offset(uv[0], uv[1])
            // Only the sun lights this layer: lit from behind, it would otherwise mirror the
            // whole sky and fill the tube with a milky veil.
            .with_ao_map(none)
            .additive();
        if holes {
            m = m.with_alpha_cutoff(0.5);
        }
        m
    };
    let sun = style.sun_dir.normalize_or(Vec3::Y);
    let sunlight = tint(0xffc890, 1.0);

    // Per colour: the steel flanges outside and the painted ribs inside.
    let mut flanges: Vec<(u32, Batch, Batch)> = Vec::new();
    let mut trim = Batch::new();
    let mut lips = Batch::new();
    let mut bolts: Vec<Mat4> = Vec::new();
    let mut forms = Vec::with_capacity(count);
    let mut shafts = Batch::new();
    let mut sun_patches = Batch::new();
    let mut runs: Vec<(f32, f32, [f32; 3], bool)> = Vec::new();
    let bolt = |at: Vec3, axis: Vec3| {
        Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, axis), at)
    };

    for i in 0..count {
        let (from, to) = (i as f32 * step, (i + 1) as f32 * step);
        let mid = (from + to) * 0.5;
        let mut section = plan(i, mid);
        if mid < style.sleeve || mid > length - style.sleeve {
            section.form = Form::Sleeve;
        }
        forms.push(section.form);
        let half_arc = if section.form == Form::Open {
            OPEN_HALF_ARC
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
                .with_name("tube-sleeve"),
            );
        } else {
            // Every section has faded a little differently.
            let fade = 0.62 + 0.3 * hash1(i as u32, 7);
            let color = tint(section.color, fade);
            let holes = section.form == Form::Cracked;
            let (center, (_, right, up)) = (rail.position(mid), rail.frame(mid));
            let toward = (right * sun.dot(right) + up * sun.dot(up)).normalize_or(up);
            let map = if holes {
                (cracked, maps[0].1)
            } else {
                maps[usize::from(hash1(i as u32, 8) < 0.3)]
            };
            let uv = if holes {
                // The broken panel's big hole is in its crown: turn it to face the sun.
                let phi = toward.dot(right).atan2(-toward.dot(up));
                [0.0, 0.5 - phi / TAU, 1.0]
            } else {
                let mirror = if hash1(i as u32, 9) < 0.5 { -1.0 } else { 1.0 };
                [0.5 * (hash1(i as u32, 10) * 2.0).floor(), 0.0, mirror]
            };
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, from, to, &ring, false)),
                    wall_material(color, map, holes, section.form == Form::Open, uv),
                )
                .with_name("tube-section")
                .with_cast_shadow(WALL_CASTS),
            );
            let inner = Ring {
                radius: radius - 0.006,
                ..ring
            };
            // Light that has passed through the plastic comes out deeper in colour, and warm.
            // An open flume is lit from above anyway, so it needs less of it.
            let lit = if section.form == Form::Open { 0.4 } else { 1.0 };
            let glow: [f32; 3] = std::array::from_fn(|k| {
                let through = color[k].powf(1.6) * 2.2;
                (through + (sunlight[k] * 0.55 - through) * style.glow_warmth * 0.6)
                    * style.glow
                    * lit
            });
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, from, to, &inner, true)),
                    glow_material(glow, map.0, holes, uv),
                )
                .with_name("tube-glow")
                .with_cast_shadow(false),
            );
            if holes {
                // Sunlight falls through the hole as a hard beam and lands on the far wall.
                let hole = center + toward * (radius - 0.03);
                let reach = (1..60)
                    .map(|k| k as f32 * 0.05)
                    .find(|t| {
                        let p = hole - sun * *t - center;
                        Vec2::new(p.dot(right), p.dot(up)).length() > radius - 0.02
                    })
                    .unwrap_or(1.6);
                let hit = hole - sun * reach;
                let tangent = rail.tangent(mid);
                for across in [tangent, tangent.cross(sun).normalize_or(up)] {
                    let w = across * 0.17;
                    shafts.quad(
                        [hole - w, hole + w, hit + w * 1.15, hit - w * 1.15],
                        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                        across.cross(sun),
                    );
                }
                let inward = (center - hit).normalize_or(up);
                let spot = hit + inward * 0.012;
                let (a, b) = (
                    tangent * 0.3,
                    tangent.cross(inward).normalize_or(right) * 0.34,
                );
                sun_patches.quad(
                    [spot - a - b, spot + a - b, spot + a + b, spot - a + b],
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                    inward,
                );
            }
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
        hoop(
            ribs,
            center,
            tangent,
            right,
            up,
            (radius - 0.045, radius),
            0.05,
            half_arc,
            HOOP_SIDES,
        );
        hoop(
            &mut trim,
            center,
            tangent,
            right,
            up,
            (radius - 0.048, radius - 0.04),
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
                    radius - 0.012,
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
                    let phi = side * OPEN_HALF_ARC;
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
            true,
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
    for (batch, wgsl, strength, name) in [
        (shafts, SHAFT_WGSL, 0.3, "tube-shafts"),
        (sun_patches, PATCH_WGSL, 0.8, "tube-sun-patches"),
    ] {
        for mesh in batch.finish() {
            scene.add(
                Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                    .with_shader(
                        ShaderMaterial::from_fragment(wgsl)
                            .with_uniform(0, [sunlight[0], sunlight[1], sunlight[2], strength])
                            .additive()
                            .with_double_sided(true),
                    )
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }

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
                .with_name("tube-sleeve"),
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
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, tangent)),
        );
    }

    dressing::add_litter(scene, ctx, rail, style, &forms, step)?;
    dressing::add_patches(scene, ctx, rail, style, &forms, step)?;

    let look = water::WaterLook {
        radius,
        section_len: step,
        sun_dir: sun,
        warm: tint(0xffd9a8, 1.0),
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
