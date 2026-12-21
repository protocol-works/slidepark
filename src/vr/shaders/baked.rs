//! Upgrades VR-rewritten [`ShaderMaterial`]s to sample pre-baked ASTC lookup textures
//! ([`super::super::bake::VrBakedTextures`]) whenever `vr/caustic_lut` and/or `vr/deep_end_grime`
//! are present in [`crate::files::Files`].
//!
//! When neither texture is present (e.g. desktop `cargo test --release`), this pass is a no-op and
//! the procedural VR WGSL shaders run unchanged.

use std::collections::HashMap;
use std::sync::Arc;

use relic::prelude::*;

use super::replace_exact;
use crate::vr::bake::VrBakedTextures;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct BakedShaderKey {
    has_caustic_tex3: bool,
    has_caustic_tex0: bool,
    has_grime_tex1: bool,
}

/// Binds available [`VrBakedTextures`] onto free `ShaderMaterial` texture slots in `scene` and
/// swaps procedural Voronoi / Jacobian / 3-octave grime evaluations for hardware ASTC LUT taps.
pub(in crate::vr) fn apply_baked_luts_to_scene(scene: &mut Scene, bakes: &VrBakedTextures) {
    if !bakes.has_any() {
        return;
    }
    let mut caustic_id: Option<TextureId> = None;
    let mut grime_id: Option<TextureId> = None;
    let mut cache: HashMap<(Arc<str>, BakedShaderKey), Arc<str>> = HashMap::new();

    let nodes: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter_map(|m| m.shader.as_ref().map(|_| m.node))
        .collect();

    for node in nodes {
        let (src, tex_slots, is_frag) = match scene.shader_mut(node) {
            Some(s) => (Arc::clone(&s.wgsl), s.textures, s.is_fragment_only),
            None => continue,
        };
        if !is_frag {
            continue;
        }
        let is_sea = src.contains("fn net(p: vec2<f32>, t: f32) -> f32");
        let is_cistern = src.contains("fn web(p: vec2<f32>, t: f32) -> f32");
        let is_skin = src.contains("let big = noise(at * 0.62 + seed);");
        let is_basin = src.contains("let grain = noise(at * 9.0);");
        let is_porthole = src.contains("let fine = 0.95;")
            && src.contains("fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32");

        // Deep-end skins laid over tiles (`lay_as`) already bind albedo/bed/brick on 0/2/3 and
        // the grime LUT on 1, so only `basin` and `film` skins have `tex3` free for caustics.
        let want_caustic_tex3 = bakes.caustic_lut.is_some()
            && tex_slots[3].is_none()
            && (is_sea || is_cistern || is_porthole || is_skin || is_basin);
        let want_caustic_tex0 = false;
        let want_grime_tex1 =
            bakes.deep_end_grime.is_some() && tex_slots[1].is_none() && (is_skin || is_basin);

        if !want_caustic_tex3 && !want_caustic_tex0 && !want_grime_tex1 {
            continue;
        }

        if (want_caustic_tex3 || want_caustic_tex0)
            && caustic_id.is_none()
            && let Some(tex) = &bakes.caustic_lut
        {
            caustic_id = Some(scene.add_texture(tex.clone()));
        }
        if want_grime_tex1
            && grime_id.is_none()
            && let Some(tex) = &bakes.deep_end_grime
        {
            grime_id = Some(scene.add_texture(tex.clone()));
        }

        let key = BakedShaderKey {
            has_caustic_tex3: want_caustic_tex3,
            has_caustic_tex0: want_caustic_tex0,
            has_grime_tex1: want_grime_tex1,
        };
        let upgraded = cache
            .entry((src, key))
            .or_insert_with_key(|(orig, k)| rewrite_with_baked_luts(orig, *k))
            .clone();

        if let Some(shader) = scene.shader_mut(node)
            && upgraded.as_ref() != shader.wgsl.as_ref()
        {
            shader.wgsl = upgraded;
            if want_caustic_tex3 {
                shader.textures[3] = caustic_id;
            }
            if want_caustic_tex0 {
                shader.textures[0] = caustic_id;
            }
            if want_grime_tex1 {
                shader.textures[1] = grime_id;
            }
        }
    }
}

fn rewrite_with_baked_luts(src: &Arc<str>, key: BakedShaderKey) -> Arc<str> {
    let mut s = src.as_ref().to_owned();

    if key.has_caustic_tex3 {
        // 1. `sea::COMMON_WGSL` (`OVERHEAD_WGSL` & `PANE_WGSL`): 2-tap crossing 9-cell Voronoi LUT.
        const SEA_NET_VR: &str = r#"fn net(p: vec2<f32>, t: f32) -> f32 {
    let warp = 0.24 * vec2<f32>(sin(p.y * 1.9 + t * 0.55), cos(p.x * 1.7 - t * 0.48));
    let a = cells(p + warp + t * vec2<f32>(0.05, 0.02), t);
    let turned = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80) * 1.27;
    let b = cells(turned - warp * 0.85 - t * vec2<f32>(0.03, 0.06), t * 1.17 + 3.0);
    let la = exp(-a * 2.35);
    let lb = exp(-b * 2.35);
    let knot = min(la, lb);
    return 2.3 * knot * knot * knot + 0.55 * la * lb + 0.05 * (la + lb);
}"#;

        const SEA_NET_LUT: &str = r#"fn net(p: vec2<f32>, t: f32) -> f32 {
    let uv_a = p * 0.125 + vec2<f32>(t * 0.011, t * 0.006);
    let s_a = textureSampleLevel(tex3, tex_sampler, uv_a, 0.0);
    let warp = (s_a.a - 0.5) * 0.045;
    let turned = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80) * 0.15875;
    let la = textureSampleLevel(tex3, tex_sampler, uv_a + warp, 0.0).r;
    let lb = textureSampleLevel(tex3, tex_sampler, turned - warp - vec2<f32>(t * 0.007, t * 0.012), 0.0).g;
    let knot = min(la, lb);
    return 2.3 * knot * knot * knot + 0.55 * la * lb + 0.05 * (la + lb);
}"#;
        replace_exact(&mut s, SEA_NET_VR, SEA_NET_LUT);

        // 2. `cistern` `DAPPLE_WGSL`: true cellular Voronoi filament LUT tap.
        const CISTERN_WEB_VR: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let q = p * 3.14159265;
    let u = q.x + 0.62 * sin(q.y * 0.74 + t * 0.9);
    let v = q.y + 0.62 * cos(q.x * 0.71 - t * 0.85);
    return (abs(sin(u)) + abs(sin(v * 0.93 + u * 0.29)) * 0.75) * 0.34;
}"#;

        const CISTERN_WEB_LUT: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let a = textureSampleLevel(tex3, tex_sampler, p * 0.125 + vec2<f32>(t * 0.016, t * 0.009), 0.0).r;
    let b = textureSampleLevel(tex3, tex_sampler, p * 0.137 - vec2<f32>(t * 0.011, t * 0.015), 0.0).g;
    return (1.0 - min(a, b)) * 0.52;
}"#;
        replace_exact(&mut s, CISTERN_WEB_VR, CISTERN_WEB_LUT);

        // 3. `deep-end` porthole `NET_WGSL`: 2-tap counter-scrolling Jacobian caustic LUT (`tex3`).
        replace_caustic_fn(&mut s, "tex3");
    }

    if key.has_caustic_tex0 {
        replace_caustic_fn(&mut s, "tex0");
    }

    if key.has_grime_tex1 {
        // `deep-end` `skin.wgsl`: 1 mipmapped ASTC tap replaces 4 procedural noise calls while
        // restoring full 3-octave grime/lime/mould richness!
        const SKIN_LAYERS_VR: &str = r#"    let big = noise(at * 0.62 + seed);
    let mid = noise(at * 2.7 + seed * 1.7);
    let fine = noise(at * 11.0 + seed);
    let grain = 0.5;"#;

        const SKIN_LAYERS_LUT: &str = r#"    let grime_lod = clamp(log2(px * 256.0), 0.0, 6.0);
    let grime_s = textureSampleLevel(tex1, tex_sampler, at * 0.25 + seed * 0.13, grime_lod);
    let big = grime_s.r;
    let mid = grime_s.g;
    let fine = grime_s.b;
    let grain = grime_s.b;"#;

        replace_exact(&mut s, SKIN_LAYERS_VR, SKIN_LAYERS_LUT);
        replace_exact(
            &mut s,
            "        let drip_n = noise(vec2<f32>(at.x * 11.0, at.y * 0.28 + seed));",
            "        let drip_n = grime_s.a;",
        );

        // `deep-end` `basin.wgsl`: 1 mipmapped ASTC tap replaces `grain`, `mid`, `big` + `drip`.
        const BASIN_LAYERS_VR: &str = r#"    let grain = noise(at * 9.0);
    let mid = layers(at * 2.3 + 3.0);
    let big = noise(at * 0.7 + 9.0);"#;

        const BASIN_LAYERS_LUT: &str = r#"    let grime_lod = clamp(log2(px * 256.0), 0.0, 6.0);
    let grime_s = textureSampleLevel(tex1, tex_sampler, at * 0.25, grime_lod);
    let grain = grime_s.b;
    let mid = grime_s.g;
    let big = grime_s.r;"#;

        replace_exact(&mut s, BASIN_LAYERS_VR, BASIN_LAYERS_LUT);
        replace_exact(
            &mut s,
            "        let drip = smoothstep(0.56, 0.84, noise(vec2<f32>((p.x + p.z) * 15.0, 2.0 + p.y * 1.4)));",
            "        let drip = smoothstep(0.56, 0.84, grime_s.a);",
        );
    }

    if s == src.as_ref() {
        Arc::clone(src)
    } else {
        Arc::from(s)
    }
}

fn replace_caustic_fn(s: &mut String, tex_ident: &str) {
    const CAUSTIC_HEAD: &str = "fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32 {";
    const CAUSTIC_TAIL: &str = "    return 1.0 / sqrt(spread * spread + 0.13);\n}";
    let Some(start) = s.find(CAUSTIC_HEAD) else {
        return;
    };
    let Some(rel_end) = s[start..].find(CAUSTIC_TAIL) else {
        return;
    };
    let end = start + rel_end + CAUSTIC_TAIL.len();
    let replacement = format!(
        "fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32 {{\n    \
         let uv = p * (0.15915494 * max(lens, 0.4));\n    \
         let c0 = textureSampleLevel({tex_ident}, tex_sampler, uv + vec2<f32>(t * 0.031, -t * 0.023), 0.0).b;\n    \
         let c1 = textureSampleLevel({tex_ident}, tex_sampler, uv * 1.19 + vec2<f32>(-t * 0.024, t * 0.029) + 0.37, 0.0).b;\n    \
         return (c0 + c1) * 1.45;\n\
         }}"
    );
    s.replace_range(start..end, &replacement);
}
