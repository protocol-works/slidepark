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

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1, tint};
use super::super::rail::Rail;
use super::parts::{Ring, frame, outward, shell};
use super::{Form, TubeStyle, Wear};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// `uv` is metres along the tube and turns round it from the bottom line; the normal points out
/// of the tube.
///
/// Uniforms: 0 = direction to the sun, `w` = how much light the wall lets through; 1 = sunlight,
/// `w` = how far the light keeps the sun's colour; 2 = wall texture layout (scale along, mirror,
/// offsets); 3 = (1 for the glow of an open flume, 1 for a broken panel, how far its holes are
/// turned, fade); 4 = section centre, `w` = radius; 5 = tangent; 6 = right, `w` = centre's
/// distance along; 7 = up; 8 = skylight; 9 = gelcoat colour.
const LINING_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let tau = 6.2831853;
    let n = normalize(in.world_normal);
    let lay = model.custom[2];
    let glow_only = model.custom[3].x;
    let broken = model.custom[3].y;
    let radius = model.custom[4].w;
    let sun = normalize(model.custom[0].xyz);
    let warm = model.custom[1].rgb;
    let sky = model.custom[8].rgb;
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);

    let hole_uv = vec2<f32>(in.uv.x * lay.x, in.uv.y + model.custom[3].z);
    let crack = textureSample(tex1, tex_sampler, hole_uv);
    var albedo = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * lay.x + lay.z, in.uv.y * lay.y + lay.w)).rgb
        * model.custom[3].w;

    // Where sunlight that came in through a hole lands: follow the ray back towards the sun to
    // where it left the tube, and see whether the wall is missing there.
    let rel = in.world_pos - model.custom[4].xyz;
    let p = vec3<f32>(dot(rel, model.custom[5].xyz), dot(rel, model.custom[6].xyz), dot(rel, model.custom[7].xyz));
    let d = vec3<f32>(dot(sun, model.custom[5].xyz), dot(sun, model.custom[6].xyz), dot(sun, model.custom[7].xyz));
    let a2 = max(dot(d.yz, d.yz), 1e-4);
    let b = dot(p.yz, d.yz);
    let reach = (-b + sqrt(max(b * b - a2 * (dot(p.yz, p.yz) - radius * radius), 0.0))) / a2;
    let out = p + d * reach;
    let out_uv = vec2<f32>((model.custom[6].w + out.x) * lay.x, atan2(out.y, -out.z) / tau + model.custom[3].z);
    let gap = textureSampleLevel(tex1, tex_sampler, out_uv, 4.5).a;

    // The broken edge: glass fibre standing out of the laminate, ragged along the weave.
    let weave = noise(vec2<f32>(in.uv.x * 240.0 + in.uv.y * 900.0, in.uv.y * 380.0))
        * 0.6 + noise(vec2<f32>(in.uv.x * 60.0, in.uv.y * 2400.0)) * 0.4;
    let edge = crack.a + (weave - 0.5) * 0.16;
    if (broken > 0.5 && edge < 0.56) {
        discard;
    }
    let frayed = broken * smoothstep(0.82, 0.64, edge);
    // The cut edge of the laminate itself, a finger thick, in shade.
    let core = broken * smoothstep(0.65, 0.62, edge);
    albedo = albedo * mix(vec3<f32>(1.0), crack.rgb * 1.25, broken);

    // How much light a spot lets through: grime and algae block it, chalked gelcoat does not.
    let clear = 0.12 + 0.88 * smoothstep(0.02, 0.4, dot(albedo, vec3<f32>(0.3, 0.5, 0.2)));
    // Light that has crossed the laminate has lost the chalk's white and kept the gelcoat's
    // colour: push the wall's own colour towards the pigment and deepen it.
    let pigment = model.custom[9].rgb;
    let grey = dot(albedo, vec3<f32>(0.3, 0.5, 0.2));
    let vivid = max(mix(vec3<f32>(grey), albedo, 1.9), vec3<f32>(0.0));
    let through = mix(vivid, pigment * (0.35 + 1.5 * grey), 0.55) * 1.5;

    // Trees and trusses outside, as the sun projects them onto the tube.
    let e1 = normalize(cross(sun, vec3<f32>(0.0, 1.0, 0.0)));
    let e2 = cross(e1, sun);
    let q = vec2<f32>(dot(in.world_pos, e1), dot(in.world_pos, e2));
    let leafy = noise(q * 0.55) * 0.55 + noise(q * 1.7 + vec2<f32>(3.1, 7.7)) * 0.3 + noise(q * 4.3) * 0.15;
    let trunks = noise(vec2<f32>(q.x * 1.9, q.y * 0.15));
    let dapple = 0.2 + 0.8 * smoothstep(0.42, 0.6, leafy * 0.75 + trunks * 0.25);

    let facing = dot(n, sun);
    let wrap = pow(clamp((facing + 0.45) / 1.45, 0.0, 1.0), 1.7);
    let glow = 0.4 + 0.55 * model.custom[0].w;
    // Sunlight is warm already; `warmth` only says how much of that survives the gelcoat.
    let sunned = mix(vec3<f32>(dot(warm, vec3<f32>(0.33))), warm, 0.5 + 0.5 * model.custom[1].w);
    let tinted = through * sunned;
    var light = tinted * wrap * dapple * clear * glow * 3.4;
    // Looking straight at the sun through the wall: a soft hot spot.
    let at_sun = pow(max(dot(-to_eye, sun), 0.0), 18.0) * smoothstep(0.0, 0.4, facing);
    light += (tinted + warm * 0.12) * at_sun * dapple * clear * glow * 2.6;
    if (glow_only > 0.5) {
        return vec4<f32>(light * 0.4, 1.0);
    }
    // The sky through the wall, and the light that scatters about inside the tube.
    light += through * sky * (0.6 + 0.4 * n.y) * clear * glow * 0.5;
    light += (albedo * 0.5 + through * 0.4 + vec3<f32>(0.04)) * (warm * 0.5 + sky * 0.5) * (0.26 + 0.2 * glow);
    // Sun through a hole.
    let direct = broken * smoothstep(0.96, 0.62, gap) * max(dot(-n, sun), 0.0);
    light += (albedo + vec3<f32>(0.06)) * warm * direct * 2.2;

    // Shade gathers behind the ribs and in the bottom; the lower walls are wet and catch the
    // bright length of tube ahead.
    let step = model.custom[5].w;
    let along = fract(in.uv.x / step) * step;
    let rib = min(along, step - along);
    light *= (1.0 - 0.3 * exp(-rib / 0.07)) * mix(0.72, 1.0, smoothstep(0.0, 0.17, abs(in.uv.y)));
    let grazing = pow(1.0 - max(dot(-n, to_eye), 0.0), 4.0);
    let wet = smoothstep(0.24, 0.08, abs(in.uv.y) + (noise(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.06);
    light += (warm * 0.5 + sky * 0.35) * grazing * (0.04 + 0.3 * wet) * (0.3 + glow);

    let fibre = vec3<f32>(0.92, 0.88, 0.74) * (warm * 0.55 + sky * 0.35) * (0.5 + 0.9 * weave);
    light = mix(light, fibre, frayed);
    light = mix(light, fibre * (0.16 + 0.25 * smoothstep(0.45, 0.55, fract(edge * 55.0))), core);
    return vec4<f32>(light, 1.0);
}
"#;

/// A beam of sunlight through a hole: brightest down its middle, fading as it goes.
const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let across = 1.0 - abs(in.uv.x * 2.0 - 1.0);
    let along = in.uv.y;
    let streaks = 0.7 + 0.3 * sin(in.uv.x * 37.0) * sin(in.uv.x * 11.0 + 1.0);
    let a = pow(across, 1.4) * streaks * smoothstep(0.0, 0.05, along) * (1.0 - along * 0.5) * model.custom[0].a;
    return vec4<f32>(model.custom[0].rgb, a);
}
"#;

/// The fine-wear cut-out repeats over this many metres, along and around.
const DETAIL_SPAN: f32 = 1.2;
/// What hangs from a flume's lip repeats over this many metres and reaches this far down.
const RIM_SPAN: f32 = 2.4;
const RIM_DEPTH: f32 = 0.3;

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
    maps: Vec<((bool, Wear), (TextureId, TextureId))>,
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
        })
    }

    /// The colour and roughness maps of a wall in one of the two gelcoats at one age.
    fn maps(
        &mut self,
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        coral: bool,
        wear: Wear,
    ) -> BuildResult<(TextureId, TextureId)> {
        if let Some((_, maps)) = self.maps.iter().find(|(key, _)| *key == (coral, wear)) {
            return Ok(*maps);
        }
        let (hue, age) = (if coral { "coral" } else { "teal" }, wear.name());
        let albedo = ctx.assets.texture(
            &format!("links/tube_wall_{hue}_{age}_albedo.jpg"),
            TexKind::Color,
        )?;
        let rough = ctx.assets.texture(
            &format!("links/tube_wall_{age}_roughness.jpg"),
            TexKind::Data,
        )?;
        let maps = (register(scene, &albedo), register(scene, &rough));
        self.maps.push(((coral, wear), maps));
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
        let ring = Ring {
            radius,
            half_arc: if open { style.open_arc() } else { PI },
            segments: style.radial_segments,
        };

        // Which wall this is: the gelcoat nearest its colour, at the tube's age, give or take.
        let coral = (panel.color >> 16) & 0xff > (panel.color >> 8) & 0xff;
        let roll = hash1(i, 8);
        let mut wear = style.wear;
        if panel.renewed {
            wear = wear.milder();
        } else if roll < style.patches {
            wear = Wear::Derelict;
        } else if roll > 0.8 {
            wear = wear.milder();
        }
        let map = self.maps(scene, ctx, coral, wear)?;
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
                .with_normal_scale(0.5)
                .with_uv_scale(lay[0], lay[1])
                .with_uv_offset(lay[2], lay[3])
        };
        // Only an open flume shows the rider this side of its wall, so the rest can be coarser.
        let outside = Ring {
            segments: if open {
                ring.segments
            } else {
                ring.segments / 2
            },
            ..ring
        };
        scene.add(
            Mesh::new(
                Geometry::custom(shell(rail, panel.from, panel.to, &outside, false)),
                outer.with_ao_map(self.roofless).with_double_sided(open),
            )
            .with_name("tube-section")
            .with_cast_shadow(true),
        );

        let lining = ShaderMaterial::from_fragment(LINING_WGSL)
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
            .with_uniform(7, [up.x, up.y, up.z, 0.0])
            .with_uniform(8, [0.5, 0.56, 0.74, 0.0])
            .with_uniform(9, [pigment[0], pigment[1], pigment[2], 0.0])
            .with_texture(0, map.0)
            .with_texture(1, self.cracked);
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
                        [[ua, 0.0], [ub, 0.0], [ub, 1.0], [ua, 1.0]],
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

    /// Adds what was gathered across sections: the beams of sunlight through broken panels.
    pub(super) fn finish(self, scene: &mut Scene) {
        let light = self.sunlight;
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
