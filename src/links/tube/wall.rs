//! The wall of the tube: chalked, stained fibreglass that lets the evening through.
//!
//! From outside, and inside an open flume, the wall is an ordinary lit surface. Inside a closed
//! section it is drawn by [`LINING_WGSL`] instead, as light arriving through the wall: the side
//! towards the sun glows warm, with the trees outside standing against it as blurred shadows,
//! and the far side is lit dimly and coolly by the sky. Where a panel is broken, the same shader
//! frays the edge of the hole and lays the sunlight that falls through it on the opposite wall.
//!
//! # The recipe, for a length of tube built elsewhere
//!
//! Seen from inside, a closed fibreglass tube is lit by what comes *through* its wall, so shade
//! it by the wall's outward normal `n`, not the inward one:
//!
//! 1. Take the wall's weathered colour (`links/tube_wall_<teal|coral>_<age>_albedo.jpg`: metres
//!    along in `u`, one texture per two sections; once round in `v`, bottom line at `v = 0`).
//! 2. Transmitted colour: push it towards the gelcoat pigment and deepen it
//!    (`mix(saturate x1.9, pigment * (0.35 + 1.5 * luma), 0.55) * 1.5`). Chalk bleaches only
//!    the outside; teal stays teal and coral stays coral in transmission.
//! 3. Sun side: `transmitted * sun colour * wrap(dot(n, sun))` with a wide wrap
//!    (`((d + 0.45) / 1.45)^1.7`), times about 3; dim it where the albedo is dark (grime blocks
//!    light) and by soft shadows of whatever stands outside.
//! 4. Shade side: `transmitted * sky colour * (0.6 + 0.4 * n.y) * 0.5`, cool and dim.
//! 5. Add a little unshadowed bounce (`(albedo * 0.5 + transmitted * 0.4) * 0.4`), darken
//!    behind ribs and along the bottom, and give the wet lower wall a grazing sheen.
//!
//! With the built-in material the nearest match is a shell wound to face inwards that keeps
//! its outward normals, emissive off, roughness about 0.9, coloured with the transmitted
//! colour: the engine's sun then lights the sunward side and leaves the far side to ambient.

mod shaders;

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1, tint};
use super::super::rail::Rail;
use super::parts::{Fixings, Ring, frame, outward, shell};
use super::{Form, TubeStyle, Wear};
use crate::assets::{TexKind, register};
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};

use shaders::{IN_THE_OPEN_WGSL, LINING_WGSL, SHAFT_WGSL, UNDERGROUND_WGSL};

/// Sides of a closed tube underground, at least.
const LIT_SIDES: u32 = 56;
/// The fine-wear cut-out repeats over this many metres, along and around.
const DETAIL_SPAN: f32 = 1.2;
/// What hangs from a flume's lip repeats over this many metres and reaches this far down.
const RIM_SPAN: f32 = 2.4;
const RIM_DEPTH: f32 = 0.3;
/// How far down its picture what hangs from the rim goes: right at its foot the picture starts
/// again with the dark under the lip, and a row of black dots would show along the wall.
const RIM_FOOT: f32 = 0.94;

/// The gelcoats there are textures of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gelcoat {
    Coral,
    Teal,
    /// The rides under the hill.
    Yellow,
}

impl Gelcoat {
    /// The one nearest to an sRGB colour.
    fn nearest(color: u32) -> Self {
        let [r, g, b] = [16, 8, 0].map(|shift| (color >> shift) & 0xff);
        if r <= g {
            Self::Teal
        } else if g > b * 2 && r < g * 5 / 4 {
            Self::Yellow
        } else {
            Self::Coral
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Coral => "coral",
            Self::Teal => "teal",
            Self::Yellow => "yellow",
        }
    }
}

/// One section of wall to build.
pub(super) struct Panel {
    pub index: usize,
    pub from: f32,
    pub to: f32,
    /// Gelcoat colour, sRGB.
    pub color: u32,
    pub form: Form,
    /// Whether the section replaced an original one, and so is younger than the rest.
    pub renewed: bool,
}

/// Builds the wall of a tube, section by section.
pub(super) struct Walls {
    style: TubeStyle,
    /// Texture repeats per metre along the tube: one texture spans two sections.
    along: f32,
    step: f32,
    maps: Vec<((Gelcoat, Wear), (TextureId, TextureId))>,
    cracked: TextureId,
    bump: TextureId,
    /// Ambient occlusion of a surface open to most of the sky.
    pub roofless: TextureId,
    sun: Vec3,
    sunlight: [f32; 3],
    detail: TextureId,
    rim: TextureId,
    /// Fine wear laid over the walls of open flumes, and what hangs from their lips.
    details: Batch,
    rims: Batch,
    shafts: Batch,
    /// Outdoor open-flume outer walls and glow linings batched by material to save draw calls.
    open_outer: Vec<((Gelcoat, Wear), Batch)>,
    open_lining: Vec<((Gelcoat, Wear, u32), Batch)>,
    /// What is bolted to the closed sections underground.
    fixings: Fixings,
}

impl Walls {
    /// Loads what every section shares. `step` is the length of one section.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        style: &TubeStyle,
        step: f32,
    ) -> BuildResult<Self> {
        let cracked = ctx
            .assets
            .texture("links/tube_cracked_albedo.png", TexKind::Color)?;
        let bump = ctx
            .assets
            .normal_from_height("links/plastic_grime_height.jpg", 1.2)?;
        let detail = ctx
            .assets
            .texture("links/tube_detail_albedo.png", TexKind::Color)?;
        let rim = ctx
            .assets
            .texture("links/tube_rim_albedo.png", TexKind::Color)?;
        Ok(Self {
            style: *style,
            along: 1.0 / (2.0 * step),
            step,
            maps: Vec::new(),
            cracked: register(scene, &cracked),
            bump: register(scene, &bump),
            roofless: scene.add_texture(Texture2D::from_linear_rgba8(
                1,
                1,
                vec![200, 200, 200, 255],
            )),
            sun: style.sun_dir.normalize_or(Vec3::Y),
            sunlight: style.sun_color,
            detail: register(scene, &detail),
            rim: register(scene, &rim),
            details: Batch::new(),
            rims: Batch::new(),
            shafts: Batch::new(),
            open_outer: Vec::new(),
            open_lining: Vec::new(),
            fixings: Fixings::default(),
        })
    }

    /// The colour and roughness maps of a wall in one of the gelcoats at one age.
    fn maps(
        &mut self,
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        coat: Gelcoat,
        wear: Wear,
    ) -> BuildResult<(TextureId, TextureId)> {
        if let Some((_, maps)) = self.maps.iter().find(|(key, _)| *key == (coat, wear)) {
            return Ok(*maps);
        }
        let (hue, age) = (coat.name(), wear.name());
        let albedo = ctx.assets.texture(
            &format!("links/tube_wall_{hue}_{age}_albedo.jpg"),
            TexKind::Color,
        )?;
        let rough = ctx.assets.texture(
            &format!("links/tube_wall_{age}_roughness.jpg"),
            TexKind::Data,
        )?;
        let maps = (register(scene, &albedo), register(scene, &rough));
        self.maps.push(((coat, wear), maps));
        Ok(maps)
    }

    /// Adds one section of translucent wall.
    pub(super) fn add(
        &mut self,
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        rail: &Rail,
        panel: &Panel,
    ) -> BuildResult<()> {
        let style = self.style;
        let (i, radius) = (panel.index as u32, style.radius);
        let open = panel.form == Form::Open;
        let holes = panel.form == Form::Cracked;
        let glazed = panel.form == Form::Glazed;
        let ring = Ring {
            radius,
            half_arc: if open { style.open_arc() } else { PI },
            // Gloss shows every facet.
            segments: if style.lamps && !open {
                style.radial_segments.max(LIT_SIDES)
            } else {
                style.radial_segments
            },
        };

        // Which wall this is: the gelcoat nearest its colour, at the tube's age, give or take.
        let coat = Gelcoat::nearest(panel.color);
        let roll = hash1(i, 8);
        let mut wear = style.wear;
        if panel.renewed {
            wear = wear.milder();
        } else if roll < style.patches {
            wear = Wear::Derelict;
        } else if roll > 0.8 {
            wear = wear.milder();
        }
        // Underground the lining takes its colour from the section and only its stains from the
        // texture, so one texture serves them all.
        let lining_map = self.maps(
            scene,
            ctx,
            if style.lamps { Gelcoat::Coral } else { coat },
            wear,
        )?;
        // Nobody sees the outside of a closed tube down there.
        let map = if style.lamps && open {
            self.maps(scene, ctx, coat, wear)?
        } else {
            lining_map
        };
        let fade = if panel.renewed {
            1.0
        } else {
            0.82 + 0.18 * hash1(i, 7)
        };

        let mid = (panel.from + panel.to) * 0.5;
        let (center, (tangent, right, up)) = (rail.position(mid), rail.frame(mid));
        let sun = self.sun;
        let toward = (right * sun.dot(right) + up * sun.dot(up)).normalize_or(up);
        // A broken panel's big hole is in its crown: turn it to face the sun.
        let turn = if holes {
            0.5 - toward.dot(right).atan2(-toward.dot(up)) / TAU
        } else {
            0.0
        };
        // The textures span two sections; shift them so neighbours differ (never
        // mirrored: the stencilled marks have to read).
        let lay = [self.along, 1.0, 0.5 * (hash1(i, 10) * 2.0).floor(), 0.0];

        let pigment = tint(panel.color, 1.0);
        let outer = if holes {
            StandardMaterial::new(tint(panel.color, fade * 0.8), 0.0, 0.85)
                .with_albedo_map(self.cracked)
                .with_uv_scale(self.along, 1.0)
                .with_uv_offset(0.0, turn)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
        } else {
            StandardMaterial::new([fade; 3], 0.0, 0.9)
                .with_albedo_map(map.0)
                .with_roughness_map(map.1)
                .with_normal_map(self.bump)
                .with_normal_scale(if style.lamps { 0.14 } else { 0.5 })
                .with_uv_scale(lay[0], lay[1])
                .with_uv_offset(lay[2], lay[3])
        };
        let outer = if style.seen && !open && !holes {
            StandardMaterial::new(tint(panel.color, 0.9), 0.0, 0.5)
                .with_roughness_map(map.1)
                .with_normal_map(self.bump)
                .with_normal_scale(0.14)
                .with_uv_scale(lay[0], lay[1])
                .with_uv_offset(lay[2], lay[3])
        } else {
            outer
        };
        // Only an open flume shows the rider this side of its wall, so the rest can be coarser.
        let outside = Ring {
            segments: if open {
                ring.segments
            } else {
                ring.segments / 2
            },
            // Coarse sides cut the corner, and must not come through the lining.
            radius: if style.lamps && !open {
                radius + 0.016
            } else {
                radius
            },
            ..ring
        };
        // Where there are windows, whoever builds what is behind them builds the outside too.
        let batch_open = open && !style.lamps && !holes;
        if batch_open {
            let mut mesh = shell(rail, panel.from, panel.to, &outside, false);
            for v in &mut mesh.vertices {
                v.uv = [v.uv[0] * lay[0] + lay[2], v.uv[1] * lay[1] + lay[3]];
            }
            let slot = match self.open_outer.iter().position(|(k, _)| *k == (coat, wear)) {
                Some(slot) => slot,
                None => {
                    self.open_outer.push(((coat, wear), Batch::new()));
                    self.open_outer.len() - 1
                }
            };
            self.open_outer[slot].1.append(&mesh, Mat4::IDENTITY);
        } else if !glazed {
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, panel.from, panel.to, &outside, false)),
                    outer.with_ao_map(self.roofless).with_double_sided(open),
                )
                .with_name("tube-section")
                .with_cast_shadow(true),
            );
        }
        if style.lamps && !open {
            let sections = ((panel.to - panel.from) / self.step).round().max(1.0) as u32;
            for k in 0..sections {
                let start = panel.from + self.step * k as f32;
                self.fixings
                    .add(rail, (start, start + self.step), radius, glazed);
            }
        }

        if batch_open {
            let inner = Ring {
                radius: radius - 0.006,
                ..ring
            };
            let mut mesh = shell(rail, panel.from, panel.to, &inner, true);
            for v in &mut mesh.vertices {
                v.uv = [v.uv[0] * lay[0] + lay[2], v.uv[1] * lay[1] + lay[3]];
            }
            let key = (coat, wear, panel.color);
            let slot = match self.open_lining.iter().position(|(k, _)| *k == key) {
                Some(slot) => slot,
                None => {
                    self.open_lining.push((key, Batch::new()));
                    self.open_lining.len() - 1
                }
            };
            self.open_lining[slot].1.append(&mesh, Mat4::IDENTITY);
        } else {
            let shader = if style.lamps {
                format!("{COMMON_WGSL}{UNDERGROUND_WGSL}{LINING_WGSL}")
            } else {
                format!("{IN_THE_OPEN_WGSL}{LINING_WGSL}")
            };
            let lining = ShaderMaterial::from_fragment(shader)
                .with_uniform(0, [sun.x, sun.y, sun.z, style.glow])
                .with_uniform(
                    1,
                    [
                        self.sunlight[0],
                        self.sunlight[1],
                        self.sunlight[2],
                        style.glow_warmth,
                    ],
                )
                .with_uniform(2, lay)
                .with_uniform(3, [f32::from(open), f32::from(holes), turn, fade])
                .with_uniform(4, [center.x, center.y, center.z, radius])
                .with_uniform(5, [tangent.x, tangent.y, tangent.z, self.step])
                .with_uniform(6, [right.x, right.y, right.z, mid])
                .with_uniform(7, [up.x, up.y, up.z, f32::from(style.lamps)])
                .with_uniform(
                    8,
                    if style.lamps {
                        [0.1, 0.11, 0.08, f32::from(glazed)]
                    } else {
                        [0.5, 0.56, 0.74, 0.0]
                    },
                )
                .with_uniform(9, [pigment[0], pigment[1], pigment[2], 0.0])
                .with_uniform(10, style.window(self.step).uniform(radius))
                .with_texture(0, lining_map.0)
                .with_texture(1, self.cracked)
                .with_texture(2, self.detail)
                .with_texture(3, self.bump);
            // An open flume keeps its lit wall and only gains the glow of its sunward side.
            let (lining, inset) = if open {
                (lining.additive().with_depth_write(false), 0.006)
            } else {
                (lining, 0.002)
            };
            let inner = Ring {
                radius: radius - inset,
                ..ring
            };
            scene.add(
                Mesh::new(
                    Geometry::custom(shell(rail, panel.from, panel.to, &inner, true)),
                    StandardMaterial::default(),
                )
                .with_shader(lining)
                .with_name("tube-lining")
                .with_cast_shadow(false),
            );
        }

        if open {
            // Close to, the wall's own texture is soft: a cut-out of scratches, pits and chips
            // lies a hair above it, and droppings and moss hang from the lip.
            let over = Ring {
                radius: radius - 0.0025,
                ..ring
            };
            self.details.append(
                &shell(rail, panel.from, panel.to, &over, false),
                Mat4::IDENTITY,
            );
            let steps = ((panel.to - panel.from) / 0.3).ceil().max(1.0) as u32;
            let (deep, arc) = (RIM_DEPTH / radius, ring.half_arc);
            for side in [-1.0_f32, 1.0] {
                let edge = |s: f32, down: f32| {
                    let (c, r, u) = frame(rail, s);
                    let out = outward(r, u, side * (arc - down * deep));
                    (c + out * (radius - 0.0035), -out)
                };
                for k in 0..steps {
                    let (a, b) = (
                        panel.from + (panel.to - panel.from) * k as f32 / steps as f32,
                        panel.from + (panel.to - panel.from) * (k + 1) as f32 / steps as f32,
                    );
                    let corners = [edge(a, 0.0), edge(b, 0.0), edge(b, 1.0), edge(a, 1.0)];
                    let (ua, ub) = (a / RIM_SPAN + side * 0.23, b / RIM_SPAN + side * 0.23);
                    self.rims.quad_n(
                        corners.map(|c| c.0),
                        [[ua, 0.0], [ub, 0.0], [ub, RIM_FOOT], [ua, RIM_FOOT]],
                        corners.map(|c| c.1),
                        corners[0].1,
                    );
                }
            }
        }
        if holes {
            // The beam itself, hanging in the damp air between the hole and where it lands.
            let hole = center + toward * (radius - 0.03);
            let reach = (1..60)
                .map(|k| k as f32 * 0.05)
                .find(|t| {
                    let p = hole - sun * *t - center;
                    Vec2::new(p.dot(right), p.dot(up)).length() > radius - 0.02
                })
                .unwrap_or(1.6);
            let hit = hole - sun * reach;
            for across in [tangent, tangent.cross(sun).normalize_or(up)] {
                let w = across * 0.2;
                self.shafts.quad(
                    [hole - w, hole + w, hit + w * 1.1, hit - w * 1.1],
                    [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                    across.cross(sun),
                );
            }
        }
        Ok(())
    }

    /// Adds what was gathered across sections: batched open flumes, detail wear, and shafts.
    pub(super) fn finish(self, scene: &mut Scene) {
        let light = self.sunlight;
        let style = self.style;
        let sun = self.sun;
        for ((coat, wear), batch) in self.open_outer {
            let Some(&(_, (albedo, rough))) = self.maps.iter().find(|(k, _)| *k == (coat, wear))
            else {
                continue;
            };
            let shade = match coat {
                Gelcoat::Teal => [0.82, 0.91, 0.89],
                _ => [0.91; 3],
            };
            let outer = StandardMaterial::new(shade, 0.0, 0.9)
                .with_albedo_map(albedo)
                .with_roughness_map(rough)
                .with_normal_map(self.bump)
                .with_normal_scale(0.5)
                .with_ao_map(self.roofless)
                .with_double_sided(true);
            add_batch(scene, batch, outer, "tube-section", true);
        }
        let open_shader = format!("{IN_THE_OPEN_WGSL}{LINING_WGSL}");
        for ((coat, wear, color), batch) in self.open_lining {
            let Some(&(_, (albedo, _))) = self.maps.iter().find(|(k, _)| *k == (coat, wear)) else {
                continue;
            };
            let pigment = tint(color, 1.0);
            let lining = ShaderMaterial::from_fragment(open_shader.clone())
                .with_uniform(0, [sun.x, sun.y, sun.z, style.glow])
                .with_uniform(1, [light[0], light[1], light[2], style.glow_warmth])
                .with_uniform(2, [1.0, 1.0, 0.0, 0.0])
                .with_uniform(3, [1.0, 0.0, 0.0, 0.91])
                .with_uniform(4, [0.0, 0.0, 0.0, style.radius])
                .with_uniform(5, [0.0, 0.0, 1.0, self.step])
                .with_uniform(6, [1.0, 0.0, 0.0, 0.0])
                .with_uniform(7, [0.0, 1.0, 0.0, 0.0])
                .with_uniform(8, [0.5, 0.56, 0.74, 0.0])
                .with_uniform(9, [pigment[0], pigment[1], pigment[2], 0.0])
                .with_uniform(10, style.window(self.step).uniform(style.radius))
                .with_texture(0, albedo)
                .with_texture(1, self.cracked)
                .with_texture(2, self.detail)
                .with_texture(3, self.bump)
                .additive()
                .with_depth_write(false);
            for mesh in batch.finish() {
                scene.add(
                    Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                        .with_shader(lining.clone())
                        .with_name("tube-lining")
                        .with_cast_shadow(false),
                );
            }
        }
        self.fixings
            .finish(scene, self.style.radius, self.sun, light);
        let cutout = |map: TextureId| {
            StandardMaterial::new([1.0; 3], 0.0, 0.8)
                .with_albedo_map(map)
                .with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
                .with_ao_map(self.roofless)
        };
        let turns = TAU * self.style.radius / DETAIL_SPAN;
        add_batch(
            scene,
            self.details,
            // Seen from behind, which turns its normals to face the rider.
            cutout(self.detail)
                .with_uv_scale(1.0 / DETAIL_SPAN, turns)
                .with_double_sided(true),
            "tube-wear",
            false,
        );
        add_batch(scene, self.rims, cutout(self.rim), "tube-rim-litter", false);
        for mesh in self.shafts.finish() {
            scene.add(
                Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                    .with_shader(
                        ShaderMaterial::from_fragment(SHAFT_WGSL)
                            .with_uniform(0, [light[0], light[1], light[2], 0.22])
                            .additive()
                            .with_double_sided(true),
                    )
                    .with_name("tube-shafts")
                    .with_cast_shadow(false),
            );
        }
    }
}
