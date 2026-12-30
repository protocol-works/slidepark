//! What the baths draw with shaders of their own.

use std::collections::HashSet;

use relic::prelude::SHADER_PRELUDE_WGSL;

use super::baths;

/// What the engine adds for the light that was baked.
const PROBES: &str = "
fn relic_fog_color(p: vec3<f32>) -> vec3<f32> { return scene.fog_color.rgb * p.x; }
fn relic_probe_light(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> { return p * n; }
fn relic_probe_ambient(p: vec3<f32>) -> vec3<f32> { return p; }
";

/// Every shader is sound: one that is not would only be missed when its mesh is first drawn.
#[test]
fn every_shader_is_sound() {
    let zone = baths();
    let mut read = HashSet::new();
    for mesh in zone.scene.meshes() {
        let Some(shader) = &mesh.shader else { continue };
        if !read.insert(shader.wgsl.clone()) {
            continue;
        }
        let whole = if shader.is_fragment_only {
            format!("{SHADER_PRELUDE_WGSL}{PROBES}{}", shader.wgsl)
        } else {
            shader.wgsl.to_string()
        };
        let node = zone.scene.graph().node(mesh.node);
        let called = node.map_or("", |n| n.name.as_str());
        rune_wgsl::parse_and_validate_with_caps(&whole, rune_wgsl::WgslCapabilities::empty())
            .unwrap_or_else(|e| panic!("{called}: {e}"));
    }
    assert!(read.len() > 8, "only {} shaders", read.len());
}
