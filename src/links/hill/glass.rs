//! Old glass under years of dirt, as the low sun shows it: the panes are nearly clear, the dust
//! on them glows when the sun is behind it, the sky shows in them at a glancing angle and
//! the sun itself glints off a pane that happens to face the right way.
//!
//! The dirt comes from a texture: colour, with how much of it there is in alpha. Alpha above
//! about `0.9` is solid (a glazing bar, a painted-over pane) and takes no glow.

use relic::prelude::*;

use super::super::meshkit::tint;
use super::Hour;

const GLASS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dirt = textureSample(tex0, tex_sampler, in.uv * model.custom[4].xy);
    let to_point = in.world_pos - scene.camera_pos.xyz;
    let dist = length(to_point);
    let view = to_point / max(dist, 0.0001);
    var normal = normalize(in.world_normal);
    let sun = model.custom[0].xyz;
    let solid = smoothstep(0.86, 0.95, dirt.a);
    // Where a pane has fallen out there is nothing to glow or to mirror the sky.
    let pane = smoothstep(0.02, 0.12, dirt.a);
    // Dust scatters forward: a pane between the eye and the sun glows, the others stay dull.
    let behind = smoothstep(-0.05, 0.25, dot(normal, sun) * sign(dot(normal, -view)) * -1.0);
    let toward = max(dot(view, sun), 0.0);
    let scatter = behind * (0.03 + 0.07 * pow(toward, 6.0) + 2.0 * pow(toward, 48.0)) * (1.0 - solid)
        * model.custom[5].w;
    // Solid parts are lit like any matt surface facing the viewer.
    if dot(normal, view) > 0.0 { normal = -normal; }
    let front = max(dot(normal, sun), 0.0) * solid * 0.6;
    let lit = dirt.rgb * model.custom[5].rgb * (model.custom[2].rgb + model.custom[1].rgb * (scatter + front));
    // The glass itself: sky at a glancing angle, and the sun where it mirrors into the eye.
    let glance = pow(1.0 - abs(dot(normal, view)), 5.0) * (1.0 - solid) * model.custom[5].w * pane;
    let mirrored = reflect(view, normal);
    // Dirt breaks the mirror up: only the cleaner parts of a pane flash.
    let glint = pow(max(dot(mirrored, sun), 0.0), 220.0) * model.custom[4].z * (1.0 - solid) * pane
        * smoothstep(0.75, 0.2, dirt.a);
    let cover = clamp(dirt.a * model.custom[0].w + model.custom[4].w * (1.0 - solid) * pane, 0.0, 1.0);
    let alpha = clamp(cover + glance * 0.6 + glint, 0.0, 0.97);
    var color = (lit * cover + model.custom[3].rgb * glance * 0.6 + model.custom[1].rgb * glint * 1.6)
        / max(alpha, 0.001);
    let fog = clamp((dist - scene.fog_params.x) / max(scene.fog_params.y, 0.001), 0.0, 1.0)
        * step(0.001, scene.fog_params.y);
    color = mix(color, scene.fog_color.rgb, fog);
    return vec4<f32>(color, alpha);
}
"#;

/// How one kind of old glass looks.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct OldGlass {
    /// Repeats of the dirt texture per unit of UV.
    pub tile: [f32; 2],
    /// Multiplier on the texture's alpha.
    pub dirt: f32,
    /// Opacity of even the cleanest glass.
    pub film: f32,
    /// Strength of the sun's glint.
    pub glint: f32,
    /// Tint of the dirt, linear.
    pub tint: [f32; 3],
    /// How much the dirt glows against the sun and the glass mirrors the sky; `0` for a stain
    /// on a solid wall.
    pub glow: f32,
}

impl Default for OldGlass {
    fn default() -> Self {
        Self {
            tile: [1.0, 1.0],
            dirt: 1.0,
            film: 0.0,
            glint: 0.0,
            tint: [1.0, 1.0, 1.0],
            glow: 1.0,
        }
    }
}

/// The material for old glass textured with `dirt`, lit for `hour`.
pub(in super::super) fn old_glass(hour: &Hour, dirt: TextureId, look: OldGlass) -> ShaderMaterial {
    let sun = tint(hour.sun_color, hour.sun_intensity * 0.5);
    let ambient = tint(hour.hemisphere.0, 0.5);
    let sky = tint(hour.hemisphere.0, 0.55);
    ShaderMaterial::from_fragment(GLASS_WGSL)
        .with_uniform(
            0,
            [hour.sun_dir.x, hour.sun_dir.y, hour.sun_dir.z, look.dirt],
        )
        .with_uniform(1, [sun[0], sun[1], sun[2], 0.0])
        .with_uniform(2, [ambient[0], ambient[1], ambient[2], 0.0])
        .with_uniform(3, [sky[0], sky[1], sky[2], 0.0])
        .with_uniform(4, [look.tile[0], look.tile[1], look.glint, look.film])
        .with_uniform(5, [look.tint[0], look.tint[1], look.tint[2], look.glow])
        .with_texture(0, dirt)
        .transparent()
        .with_double_sided(true)
}

/// Adds `mesh` as a sheet of old glass.
pub(in super::super) fn add_glass(
    scene: &mut Scene,
    parent: Option<NodeId>,
    mesh: MeshData,
    material: &ShaderMaterial,
    name: &str,
) -> NodeId {
    let mesh = Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
        .with_shader(material.clone())
        .with_name(name)
        .with_cast_shadow(false)
        .with_receive_shadow(false)
        .with_pickable(false);
    match parent {
        Some(parent) => scene.add_mesh_to(parent, mesh),
        None => scene.add(mesh),
    }
}
