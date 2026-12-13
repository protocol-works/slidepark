//! The waterslide tube: faded translucent fibreglass sections bolted together at flanges, a
//! film of running water along the bottom, grime, leaves, cracked panels, open flume lengths
//! and a riveted steel sleeve at each end where the tube passes through a building's wall.
//!
//! [`add_tube`] builds the tube the rider is in; `tube/far.rs` builds the cheaper version the
//! other slides are seen as from the hillside.
//!
//! The wall is drawn as two layers. The outer one transmits a blurred view of the hillside.
//! The inner one is additive and shaded as if lit from outside, so the side of the tube that
//! faces the sun glows, and trees and towers cast their shadows onto it.

mod far;
mod parts;

use std::f32::consts::TAU;

use relic::prelude::*;

use super::meshkit::{Batch, add_batch, hash1, tint};
use super::rail::Rail;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

pub(super) use far::add_far_tube;
use parts::{Ring, band, shell, strip};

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
}

impl Default for TubeStyle {
    fn default() -> Self {
        Self {
            radius: 0.85,
            section_len: 2.4,
            radial_segments: 32,
            sleeve: 6.0,
            sun_dir: Vec3::new(-0.6, 0.2, 0.75),
        }
    }
}

/// Half the arc of wall an open flume keeps, measured from the bottom, in radians.
pub(super) const OPEN_HALF_ARC: f32 = 1.92;

/// The nodes [`add_tube`] created, for animation hooks.
#[derive(Clone, Debug, Default)]
pub struct TubeNodes {
    /// The water film meshes, start to end. Scroll their `uv_offset` to make the water run.
    pub water: Vec<NodeId>,
}

/// The sections a tube along `rail` is divided into: `(count, length of each)`.
pub(super) fn sections(rail: &Rail, style: &TubeStyle) -> (usize, f32) {
    let count = (rail.length() / style.section_len.max(0.5)).ceil().max(1.0) as usize;
    (count, rail.length() / count as f32)
}

/// How much of the light that lands on the outside of a wall comes out of the inside.
const GLOW: f32 = 0.36;

const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let across = 1.0 - abs(in.uv.x * 2.0 - 1.0);
    let along = in.uv.y;
    let a = pow(across, 1.6) * smoothstep(0.0, 0.06, along) * (1.0 - along * 0.55) * model.custom[0].a;
    return vec4<f32>(model.custom[0].rgb, a);
}
"#;

/// The water film: mostly clear, mirroring the bright wall at a glancing angle and breaking
/// into glints towards the sun. `uv` is metres across and along the tube.
const WATER_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let flow = scene.time.x * 2.6;
    let a = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * 1.1, in.uv.y * 0.3 - flow * 0.3)).xy;
    let b = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * 2.3 + 0.31, in.uv.y * 0.55 - flow * 0.5)).xy;
    let dist = length(scene.camera_pos.xyz - in.world_pos);
    let tilt = (a + b - vec2<f32>(1.0)) * 0.45 / (1.0 + dist * 0.1);
    let up = normalize(in.world_normal);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let along = normalize(cross(up, cross(view, up)));
    let across = cross(up, along);
    let n = normalize(up + across * tilt.x + along * tilt.y);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.03 + 0.97 * pow(1.0 - ndv, 5.0);
    let r = reflect(-view, n);
    let sun = normalize(model.custom[0].xyz);
    let toward = max(dot(r, sun), 0.0);
    let warm = model.custom[1].rgb;
    // What the film mirrors: the wall overhead, brighter towards the sun, and the sun itself.
    let wall = mix(vec3<f32>(0.1, 0.16, 0.14), warm * 0.55, clamp(r.y * 0.4 + 0.2 + toward * 0.5, 0.0, 1.0));
    let glint = warm * (pow(toward, 70.0) * 1.2 + pow(toward, 500.0) * 9.0);
    let edge = smoothstep(0.4, 0.3, abs(in.uv.x));
    let fog = clamp((dist - 20.0) / 300.0, 0.0, 0.6);
    let color = mix(wall * fresnel + glint, scene.fog_color.rgb, fog);
    let alpha = clamp(fresnel * 0.9 + 0.1 + length(glint) * 0.3, 0.05, 1.0);
    return vec4<f32>(color / alpha, alpha * edge);
}
"#;

/// A tiling ripple normal map for the water film.
fn ripples() -> Texture2D {
    const SIZE: usize = 256;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32 * TAU, y as f32 / SIZE as f32 * TAU);
            // Sums of whole-period waves tile exactly.
            let h = (u * 3.0 + (v * 2.0).sin() * 1.3).sin() * 0.3
                + (v * 5.0 + (u * 2.0).cos() * 1.7).sin() * 0.25
                + (u * 7.0 - v * 4.0 + (v * 3.0).sin()).sin() * 0.2
                + (u * 13.0 + v * 9.0).sin() * 0.13
                + (u * 21.0 - v * 17.0 + (u * 5.0).sin() * 2.0).sin() * 0.12;
            let g = ((h * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
    }
    let height = Texture2D::from_linear_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear);
    crate::assets::normal::normal_from_height(&height, 2.2)
}

/// Adds the tube the rider travels through, swept along `rail`. `plan` gives each section's
/// colour and form; the first and last [`TubeStyle::sleeve`] metres are always steel.
pub fn add_tube(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    plan: &dyn Fn(usize, f32) -> Section,
) -> BuildResult<TubeNodes> {
    let length = rail.length();
    let radius = style.radius;
    let (count, step) = sections(rail, style);

    let grime = ctx
        .assets
        .texture("links/tube_wall_albedo.jpg", TexKind::Color)?;
    let grime = register(scene, &grime);
    let cracked = ctx
        .assets
        .texture("links/plastic_cracked_albedo.png", TexKind::Color)?;
    let cracked = register(scene, &cracked);
    let rough = ctx
        .assets
        .texture("links/tube_wall_roughness.jpg", TexKind::Data)?;
    let rough = register(scene, &rough);
    let bump = ctx
        .assets
        .normal_from_height("links/plastic_grime_height.jpg", 1.2)?;
    let bump = register(scene, &bump);
    let steel = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.6);

    // UVs run along the tube in metres and once around it; the texture covers a square of
    // wall one circumference long. `shift` slides it so no two sections weather alike.
    let around = TAU * radius;
    let wall_material = |color: [f32; 3], map: TextureId, holes: bool, shift: f32| {
        let mut m = StandardMaterial::new(color, 0.0, 0.42)
            .with_albedo_map(map)
            .with_roughness_map(rough)
            .with_normal_map(bump)
            .with_normal_scale(0.5)
            .with_uv_scale(1.0 / around, 1.0)
            .with_uv_offset(shift, 0.0)
            .with_transmission(0.2, 1.3)
            .with_thickness(0.02)
            .with_double_sided(true);
        if holes {
            m = m.with_alpha_cutoff(0.5);
        }
        m
    };
    let glow_material = |color: [f32; 3], map: TextureId, holes: bool, shift: f32| {
        let mut m = StandardMaterial::new(color, 0.0, 1.0)
            .with_albedo_map(map)
            .with_uv_scale(1.0 / around, 1.0)
            .with_uv_offset(shift, 0.0)
            .additive();
        if holes {
            m = m.with_alpha_cutoff(0.5);
        }
        m
    };

    // Per colour: the steel flanges outside and the painted ribs inside.
    let mut flanges: Vec<(u32, Batch, Batch)> = Vec::new();
    let mut trim = Batch::new();
    let mut lips = Batch::new();
    let mut bolts: Vec<Mat4> = Vec::new();
    let mut forms = Vec::with_capacity(count);
    let mut shafts = Batch::new();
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
            let fade = 0.82 + 0.3 * hash1(i as u32, 7);
            let color = tint(section.color, fade);
            let holes = section.form == Form::Cracked;
            let map = if holes { cracked } else { grime };
            // Cracked panels keep the texture where the holes were drawn.
            let shift = if holes {
                -from / around
            } else {
                hash1(i as u32, 9)
            };
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, from, to, &ring, false)),
                    wall_material(color, map, holes, shift),
                )
                .with_name("tube-section")
                .with_cast_shadow(false),
            );
            let inner = Ring {
                radius: radius - 0.006,
                ..ring
            };
            // Light that has passed through the plastic comes out more saturated than the wall.
            let glow = [
                color[0].powf(1.4) * GLOW,
                color[1].powf(1.4) * GLOW,
                color[2].powf(1.4) * GLOW,
            ];
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, from, to, &inner, true)),
                    glow_material(glow, map, holes, shift),
                )
                .with_name("tube-glow")
                .with_cast_shadow(false),
            );
            if holes {
                // Sunlight falls through the broken panel as a few hard beams.
                let (center, (_, right, up)) = (rail.position(mid), rail.frame(mid));
                let sun = style.sun_dir.normalize_or(Vec3::Y);
                let toward = (right * sun.dot(right) + up * sun.dot(up)).normalize_or(up);
                let hole = center + toward * (radius - 0.02);
                for (k, offset) in [-0.35_f32, 0.1, 0.5].into_iter().enumerate() {
                    let start = hole + rail.tangent(mid) * offset + sun * 0.25;
                    let end = start - sun * 2.3;
                    let side = sun
                        .cross(Quat::from_axis_angle(sun, k as f32 * 1.1) * up)
                        .normalize_or(right);
                    let w = 0.16 + 0.07 * k as f32;
                    shafts.quad(
                        [
                            start - side * w,
                            start + side * w,
                            end + side * w * 1.5,
                            end - side * w * 1.5,
                        ],
                        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                        side.cross(sun),
                    );
                }
            }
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
        band(
            batch,
            center,
            tangent,
            right,
            up,
            (radius + 0.004, radius + reach),
            half,
            half_arc,
            48,
        );
        band(
            ribs,
            center,
            tangent,
            right,
            up,
            (radius - 0.045, radius),
            0.05,
            half_arc,
            48,
        );
        band(
            &mut trim,
            center,
            tangent,
            right,
            up,
            (radius - 0.048, radius - 0.04),
            0.012,
            half_arc,
            48,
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
                        lips.rod(edge(a), edge(b), 0.034, 8);
                    }
                }
            }
        }
    }

    for (color, batch, ribs) in flanges {
        let mut material = steel;
        // Painted to match the plastic once; mostly rust now.
        let c = tint(color, 0.5);
        material.color = [0.3 + c[0], 0.3 + c[1], 0.3 + c[2]];
        add_batch(scene, batch, material, "tube-flanges", true);
        // The ribs inside are moulded in the same plastic, a shade deeper and dirtier.
        let rib = StandardMaterial::new(tint(color, 0.62), 0.0, 0.55)
            .with_albedo_map(grime)
            .with_uv_scale(0.9, 0.9);
        add_batch(scene, ribs, rib, "tube-ribs", false);
    }
    let mut gasket = steel;
    gasket.color = [0.22, 0.26, 0.2];
    add_batch(scene, trim, gasket.with_metallic(0.2), "tube-trim", false);
    let mut lip = steel.with_metallic(0.1);
    lip.color = [0.8, 0.85, 0.8];
    add_batch(scene, lips, lip, "tube-lips", false);
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            CylinderGeometry::new(0.019, 0.019, 0.05, 6),
            StandardMaterial::from_hex(0x4a3a30)
                .with_metallic(0.8)
                .with_roughness(0.6),
            bolts,
        )
        .with_name("tube-bolts")
        .with_pickable(false)
        .with_cast_shadow(false),
    );
    if !shafts.is_empty() {
        let warm = tint(0xffc890, 1.0);
        for mesh in shafts.finish() {
            scene.add(
                Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                    .with_shader(
                        ShaderMaterial::from_fragment(SHAFT_WGSL)
                            .with_uniform(0, [warm[0], warm[1], warm[2], 0.5])
                            .additive()
                            .with_double_sided(true),
                    )
                    .with_name("tube-shafts")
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

    parts::add_leaves(scene, ctx, rail, style, &forms, step)?;

    // The water: a thin moving film, deeper down the middle.
    let ripple = scene.add_texture(ripples());
    let sun = style.sun_dir.normalize_or(Vec3::Y);
    let warm = tint(0xffd9a8, 1.0);
    let water = ShaderMaterial::from_fragment(WATER_WGSL)
        .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
        .with_uniform(1, [warm[0], warm[1], warm[2], 0.0])
        .with_texture(0, ripple)
        .transparent();
    let mut nodes = TubeNodes::default();
    let chunks = (length / 16.0).ceil().max(1.0) as u32;
    for i in 0..chunks {
        let (from, to) = (
            length * i as f32 / chunks as f32,
            length * (i + 1) as f32 / chunks as f32,
        );
        nodes.water.push(
            scene.add(
                Mesh::new(
                    Geometry::custom(parts::water(rail, from, to, radius)),
                    StandardMaterial::default(),
                )
                .with_shader(water.clone())
                .with_name("tube-water")
                .with_cast_shadow(false),
            ),
        );
    }
    Ok(nodes)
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
