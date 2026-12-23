//! Timber that has no picture but its grain, on the headset. A grain is a second set of maps over
//! the first, and what draws it is a shader of its own that costs a headset a quarter of its frame
//! in the hotel. With nothing under the grain, the same picture is an ordinary one.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use relic::core::DETAIL_NEUTRAL;
use relic::core::color::linear_channel_to_srgb;
use relic::prelude::*;

/// The colour and the normal map drawn from a grain, by the grain and its strength in percent.
pub(super) type Pictures = HashMap<(TextureId, u8), [TextureId; 2]>;

/// Whether `m` has no maps but its grain.
fn is_all_there_is(m: &StandardMaterial) -> bool {
    m.albedo_map.is_none()
        && m.normal_map.is_none()
        && m.roughness_map.is_none()
        && m.ao_map.is_none()
        && m.emissive_map.is_none()
}

/// Draws the grain of the mesh at `node` with ordinary maps. `pictures` keeps those of its scene.
pub(super) fn as_a_picture(scene: &mut Scene, node: NodeId, pictures: &mut Pictures) {
    let Some(m) = scene.material_mut(node) else {
        return;
    };
    let Some(grain) = m.detail_map.filter(|_| is_all_there_is(m)) else {
        return;
    };
    let strength = (grain.albedo_strength.clamp(0.0, 1.0) * 100.0).round() as u8;
    let [albedo, normal] = match pictures.entry((grain.texture, strength)) {
        Entry::Occupied(known) => *known.get(),
        Entry::Vacant(place) => {
            let Some(drawn) = scene.texture(grain.texture).and_then(|t| draw(t, strength)) else {
                return;
            };
            *place.insert(drawn.map(|texture| scene.add_texture(texture)))
        }
    };
    let Some(m) = scene.material_mut(node) else {
        return;
    };
    m.detail_map = None;
    m.albedo_map = Some(albedo);
    m.normal_map = Some(normal);
    m.normal_scale = grain.normal_strength;
    // The picture is as dark as the brightest fibre needs it to be.
    m.color = m.color.map(|c| c * brightest(strength));
    for axis in 0..2 {
        m.uv_offset[axis] = m.uv_offset[axis] * grain.uv_scale[axis] + grain.uv_offset[axis];
        m.uv_scale[axis] *= grain.uv_scale[axis];
    }
}

/// How much a grain of `strength` percent brightens a surface at most.
fn brightest(strength: u8) -> f32 {
    1.0 + (255.0 / f32::from(DETAIL_NEUTRAL) - 1.0) * f32::from(strength) / 100.0
}

/// `grain` as a colour map of `strength` percent, and as a normal map. `None` without its texels.
fn draw(grain: &Texture2D, strength: u8) -> Option<[Texture2D; 2]> {
    let texels = grain.rgba().as_chunks::<4>().0;
    if texels.len() != (grain.width() * grain.height()) as usize {
        return None;
    }
    let neutral = f32::from(DETAIL_NEUTRAL);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let share = f32::from(strength) / 100.0;
    let colour: Vec<u8> = (texels.iter())
        .flat_map(|t| {
            let light = 1.0 + (f32::from(t[0]) / neutral - 1.0) * share;
            let grey = byte(linear_channel_to_srgb(light / brightest(strength)));
            [grey, grey, grey, 255]
        })
        .collect();
    let normal: Vec<u8> = (texels.iter())
        .flat_map(|t| {
            let [x, y] = [t[1], t[2]].map(|v| (f32::from(v) - neutral) / 127.0);
            let up = (1.0 - x * x - y * y).max(0.0).sqrt();
            [t[1], t[2], byte(up * 0.5 + 0.5), 255]
        })
        .collect();
    let (width, height) = (grain.width(), grain.height());
    let like = |texture: Texture2D| {
        texture
            .with_wrap(grain.wrap())
            .with_filter(grain.filter())
            .with_anisotropy(grain.anisotropy())
    };
    Some([
        like(Texture2D::from_rgba8(width, height, colour)),
        like(Texture2D::from_linear_rgba8(width, height, normal)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::detail::Grain;
    use crate::zone::blank_scene;
    use relic::core::color::srgb_channel_to_linear;

    #[test]
    fn a_grain_and_its_picture_are_as_bright_everywhere() {
        let mut scene = blank_scene(0);
        let grain = Grain::Wood.texture();
        let texels = grain.rgba().to_vec();
        let grain = scene.add_texture(grain);
        let look = StandardMaterial::from_hex(0x5a4733)
            .with_uv_scale(0.5, 2.0)
            .with_detail_map(
                DetailMap::new(grain)
                    .with_uv_scale(3.0, 4.0)
                    .with_uv_offset(0.1, 0.2)
                    .with_albedo_strength(0.5)
                    .with_normal_strength(0.7),
            );
        let [one, two, papered] = [look, look, look.with_albedo_map(grain)]
            .map(|look| scene.add(Mesh::new(BoxGeometry::cube(1.0), look)));
        let mut pictures = Pictures::new();
        for node in [one, two, papered] {
            as_a_picture(&mut scene, node, &mut pictures);
        }
        assert_eq!(pictures.len(), 1);
        let mut of = |node| *scene.material_mut(node).expect("a material");
        assert!(of(papered).detail_map.is_some());
        let m = of(one);
        assert_eq!(m, of(two));
        assert!(m.detail_map.is_none() && m.normal_map.is_some());
        assert_eq!((m.uv_scale, m.uv_offset), ([1.5, 8.0], [0.1, 0.2]));
        assert_eq!(m.normal_scale, 0.7);
        let drawn = scene.texture(m.albedo_map.expect("a picture")).expect("it");
        for (old, new) in (texels.as_chunks::<4>().0.iter()).zip(drawn.rgba().as_chunks::<4>().0) {
            let before = look.color[1] * (1.0 + (f32::from(old[0]) / 128.0 - 1.0) * 0.5);
            let after = m.color[1] * srgb_channel_to_linear(f32::from(new[1]) / 255.0);
            assert!((before - after).abs() < 0.01 * look.color[1].max(before));
        }
    }
}
