//! The light of 1936 on something small in a room that stands still in itself, such as the model on
//! the table of the miniature: a lightmap of its own, as fine as the model, with the shadows its
//! parts throw on one another. The game puts it up after the room was lit, and the probes that light
//! it otherwise know nothing of its shadows.
//!
//! What moves over the model must not be in the bake, or its shadow stays behind.

use std::collections::HashSet;
use std::sync::Arc;

use relic::core::{BakeSettings, generate_lightmap_uvs};
use relic::prelude::*;

use super::mirror::Mirror;
use super::shown::FilmLight;
use super::{BakeQuality, BakedLight, LightStore, SecondLight, cache, film, record};
use crate::zone::{BakeSpec, BakedLights, BuildResult, FilmModel};

/// A lamp that reaches no further than this hangs so near the model that its shadows are traced as
/// they are, and not as its shadow map would show them: that would lose the ones of the trees.
const NEAR: f32 = 10.0;

/// What gets less than this share of the even light that comes with the reflections (see
/// [`Mirror`]) lies in deep shadow. A bake can take away no more light than there is, so the paint
/// there gets darker instead, by [`DARKER`].
const DEEP: f32 = 0.7;
const DARKER: f32 = 0.35;
/// How many places along each side of a triangle are looked at for that.
const ACROSS: usize = 8;

/// How a model is baked, and where to.
struct Bake<'a> {
    settings: BakeSettings,
    quality: BakeQuality,
    store: &'a LightStore<'a>,
}

/// Bakes or loads the light of the model of the scene called `name`, if `spec` knows of one, and adds
/// it to the `light` of the room, whose lamps it shares.
pub(crate) fn light_model(
    name: &str,
    scene: &mut Scene,
    (baked, spec): (&BakedLights, &BakeSpec),
    light: &mut FilmLight,
    quality: BakeQuality,
    store: &LightStore<'_>,
) -> BuildResult<()> {
    let Some(find) = spec.film_model else {
        return Ok(());
    };
    let model = find(scene);
    let (settings, _) = quality.settings(spec);
    let fine = settings.texels_per_unit * model.fine;
    let bake = Bake {
        settings: settings
            .with_max_atlas_size(1024)
            .with_texels_per_unit(fine)
            .with_receivers(model.wears.iter().copied()),
        quality,
        store,
    };
    // Until the player has the goggles on, all of 1936 is hidden, and what is hidden is not baked.
    let hidden = reveal(scene, &model.wears);
    // The unwrap is deterministic, so a shipped atlas matches the UVs generated here.
    generate_lightmap_uvs(scene, &bake.settings);
    let maps = bake.maps(name, scene, &model, (baked, spec), light);
    for node in hidden {
        scene.set_visible(node, false);
    }
    let maps = maps?;
    let deep = (maps.first()).and_then(|all_lamps| sink(scene, model.painted?, all_lamps));
    light.wear(scene, model.wears.iter().copied().chain(deep), &maps);
    if let (Some((painted, _)), Some(deep)) = (model.painted, deep) {
        let worn = scene.mesh_mut(painted).and_then(|mesh| mesh.lightmap);
        if let Some(mesh) = scene.mesh_mut(deep) {
            mesh.lightmap = worn;
        }
    }
    Ok(())
}

/// Shows `nodes` and all they hang from. Returns what was hidden.
fn reveal(scene: &mut Scene, nodes: &[NodeId]) -> Vec<NodeId> {
    let mut hidden = Vec::new();
    for node in nodes {
        let mut next = Some(*node);
        while let Some((at, found)) = next.and_then(|at| Some((at, scene.graph().node(at)?))) {
            next = found.parent;
            if !found.transform.visible {
                scene.set_visible(at, true);
                hidden.push(at);
            }
        }
    }
    hidden
}

impl Bake<'_> {
    /// The light on the model for each light of 1936 the room has, or none.
    fn maps(
        &self,
        name: &str,
        scene: &Scene,
        model: &FilmModel,
        (baked, spec): (&BakedLights, &BakeSpec),
        light: &FilmLight,
    ) -> BuildResult<Vec<BakedLight>> {
        let mut maps = Vec::new();
        let mut day = None;
        for (at, lamps) in spec.film_lamps.iter().enumerate() {
            let name = match at {
                0 => format!("{name}-1936-model"),
                _ => format!("{name}-1936-model-{}", at + 1),
            };
            let map = if self.quality == BakeQuality::Shipped {
                cache::shipped(self.store.files, &name)
            } else if let Some(mirror) = light.mirror(at + 1) {
                let (stage, day) = match &day {
                    Some(day) => day,
                    None => day.insert(self.by_day(&name, scene, model, baked)?),
                };
                let mut lit = stage.clone();
                let daylight = film::only(&mut lit, *lamps);
                Some(self.in_film(&name, stage, (day, daylight), lit, &mirror)?)
            } else {
                None
            };
            let Some(map) = map.filter(|map| !map.placements.is_empty()) else {
                eprintln!("warning: no light for '{name}': the model stays without its shadows");
                return Ok(Vec::new());
            };
            if let SecondLight::Export(folder) = self.store.second {
                record::write(folder, &name, &record::of_model(scene, &model.wears, &map))?;
                if self.quality != BakeQuality::Shipped {
                    cache::write(&folder.join(&name), &map)?;
                }
            }
            maps.push(map);
        }
        Ok(maps)
    }

    /// A copy of `scene` with nothing in it that stops light but the room and the `model`, and the
    /// light of the day on the model there.
    fn by_day(
        &self,
        name: &str,
        scene: &Scene,
        model: &FilmModel,
        baked: &BakedLights,
    ) -> BuildResult<(Scene, BakedLight)> {
        let stage = stage(scene, model);
        let (min, max) = spread(scene, model);
        let counts = [2; 3];
        let settings = &self.settings;
        let key = cache::bake_key(&stage, baked, settings, min, max, counts);
        let day = self.once(&format!("{name}-day"), key, || {
            super::trace(name, &stage, baked, settings, min, max, counts)
        })?;
        Ok((stage, day))
    }

    /// The light on the model with the lamps of `lit`, a copy of `stage`, on top of the given share of
    /// `day`, less what `mirror` adds.
    fn in_film(
        &self,
        name: &str,
        stage: &Scene,
        (day, daylight): (&BakedLight, f32),
        mut lit: Scene,
        mirror: &Mirror,
    ) -> BuildResult<BakedLight> {
        // What stands for the model where the room is baked is in its way here.
        let known: HashSet<NodeId> = stage.meshes().iter().map(|m| m.node).collect();
        let extra: Vec<NodeId> = (lit.meshes().iter().map(|m| m.node))
            .filter(|node| !known.contains(node))
            .collect();
        for node in extra {
            lit.set_visible(node, false);
        }
        let [min, max] = [day.volume_min, day.volume_max].map(Vec3::from);
        let none = BakedLights::default();
        let settings = &self.settings;
        let key = cache::bake_key(&lit, &none, settings, min, max, day.volume_counts);
        let light = self.once(name, cache::on_top(key, day, daylight), || {
            film::on_top((day, daylight), &lit, settings, NEAR)
        })?;
        let before = film::decode(&light);
        let mut light = film::without(light, mirror, &lit, settings);
        let even = mirror.over(&lit, &settings.clone().with_bounces(0));
        mark(&mut light, &before, &even);
        Ok(light)
    }

    /// The light called `name` and keyed `key`: from the cache, or as `trace` makes it.
    fn once(
        &self,
        name: &str,
        key: u64,
        trace: impl FnOnce() -> BakedLight,
    ) -> BuildResult<BakedLight> {
        let label = self.quality.label();
        let path = (self.store.cache_dir).join(format!("{name}-{label}-{key:016x}"));
        if let Some(known) = cache::load(&path) {
            return Ok(known);
        }
        let light = trace();
        cache::store(self.store.cache_dir, name, label, &path, &light)?;
        Ok(light)
    }
}

/// Leaves black only those texels of `light` that lie in deep shadow: which had a small part of the
/// `even` light `before` that was taken away.
fn mark(light: &mut BakedLight, before: &[[f32; 3]], even: &[Vec3]) {
    let texels = light.rgba.as_chunks_mut::<4>().0.iter_mut();
    for (texel, (before, even)) in texels.zip(before.iter().zip(even)) {
        let deep = Vec3::from(*before).element_sum() < even.element_sum() * DEEP;
        for code in &mut texel[..3] {
            *code = if deep { 0 } else { (*code).max(1) };
        }
    }
}

/// Makes what of the mesh `painted` lies in deep shadow in `light` a mesh of its own, darker and dull:
/// paint that shines would show the reflections of a bright room that cannot be seen from in there.
/// So does the paint between `least` and `most` on its sheet, which stands for a shadow.
fn sink(
    scene: &mut Scene,
    (painted, [least, most]): (NodeId, [Vec2; 2]),
    light: &BakedLight,
) -> Option<NodeId> {
    let at = scene.meshes().iter().position(|m| m.node == painted)?;
    let (_, scale, offset) = (light.placements.iter()).find(|(index, ..)| *index as usize == at)?;
    let size = Vec2::new(light.width as f32, light.height as f32);
    let deep = |uv: Vec2| {
        let at = (uv * Vec2::from(*scale) + Vec2::from(*offset)) * size;
        let at = at.clamp(Vec2::ZERO, size - 1.0).as_uvec2();
        let first = (at.y * light.width + at.x) as usize * 4;
        (light.rgba.get(first..first + 3)).is_some_and(|code| code == [0; 3])
    };
    let parent = scene.graph().node(painted)?.parent?;
    let entry = scene.mesh_mut(painted)?;
    let Geometry::Custom(whole) = &entry.geometry else {
        return None;
    };
    let whole = Arc::clone(whole);
    let (dark, bright): (Vec<[u16; 3]>, Vec<[u16; 3]>) = whole
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .partition(|corners| {
            // Paint that stands for a shadow is dull wherever it is.
            let shadow = |v: &u16| {
                let uv = Vec2::from(whole.vertices[usize::from(*v)].uv);
                uv.clamp(least, most) == uv
            };
            if corners.iter().all(shadow) {
                return true;
            }
            let [a, b, c] = corners.map(|v| Vec2::from(whole.lightmap_uvs[usize::from(v)]));
            // A small spot of light on a large floor does not count.
            let spots = (0..ACROSS).flat_map(|i| (0..ACROSS - i).map(move |j| (i, j)));
            let of = |k: usize| (k as f32 + 1.0 / 3.0) / ACROSS as f32;
            let (all, lie) = spots.fold((0, 0), |(all, lie), (i, j)| {
                let at = a + (b - a) * of(i) + (c - a) * of(j);
                (all + 1, lie + usize::from(deep(at)))
            });
            lie * 5 >= all * 4
        });
    if dark.is_empty() || bright.is_empty() {
        return None;
    }
    entry.geometry = Geometry::custom(part(&whole, &bright));
    let mut paint = entry.material.with_roughness(1.0);
    paint.color = paint.color.map(|c| c * DARKER);
    (paint.roughness_map, paint.normal_map) = (None, None);
    let mesh = Mesh::new(Geometry::custom(part(&whole, &dark)), paint).with_name("deep");
    Some(scene.add_mesh_to(parent, mesh))
}

/// The given triangles of `whole`, with the corners they need.
fn part(whole: &MeshData, triangles: &[[u16; 3]]) -> MeshData {
    let mut places = vec![None; whole.vertices.len()];
    let (mut vertices, mut light) = (Vec::new(), Vec::new());
    let mut indices = Vec::with_capacity(triangles.len() * 3);
    for corner in triangles.iter().flatten() {
        let old = usize::from(*corner);
        // No more corners than before, so they can be numbered in the same way.
        indices.push(*places[old].get_or_insert_with(|| {
            vertices.push(whole.vertices[old]);
            light.push(whole.lightmap_uvs[old]);
            (vertices.len() - 1) as u16
        }));
    }
    MeshData::new(vertices, indices).with_lightmap_uvs(light)
}

/// A copy of `scene` in which only the room and the `model` stop light.
fn stage(scene: &Scene, model: &FilmModel) -> Scene {
    let mut stage = scene.clone();
    // The room was baked with all that is in it, whatever the year.
    let room: Vec<NodeId> = (stage.meshes().iter())
        .filter(|m| m.lightmap.is_some())
        .map(|m| m.node)
        .collect();
    reveal(&mut stage, &room);
    let others: Vec<NodeId> = (stage.meshes().iter())
        .filter(|m| m.lightmap.is_none() && !model.wears.contains(&m.node))
        .map(|m| m.node)
        .collect();
    for node in others {
        if let Some(mesh) = stage.mesh_mut(node) {
            mesh.cast_shadow = false;
            mesh.material.emissive = 0.0;
        }
    }
    // Instanced meshes take no part in a bake, so each of them stands there by itself.
    for node in &model.stands {
        let world = scene.world_matrix(*node);
        let Some(many) = scene.instanced_mesh(*node) else {
            continue;
        };
        for own in many.matrices() {
            let (scale, rotation, position) = (world * *own).to_scale_rotation_translation();
            let one = Mesh::new(many.geometry().clone(), many.material)
                .with_position(position)
                .with_rotation(rotation)
                .with_scale(scale);
            stage.add(one);
        }
    }
    stage
}

/// The box round the model.
fn spread(scene: &Scene, model: &FilmModel) -> (Vec3, Vec3) {
    let boxes = model.wears.iter().filter_map(|n| scene.node_world_aabb(*n));
    boxes
        .map(|b| (b.min, b.max))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        .unwrap_or((Vec3::ZERO, Vec3::ONE))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A hidden floor with a hidden box over it, and a ball that belongs to neither.
    #[test]
    fn what_is_hidden_is_baked_and_what_moves_throws_no_shadow() {
        let mut scene = Scene::new();
        let root = scene.add_group("film", Transform::IDENTITY.with_visible(false));
        let paint = StandardMaterial::from_hex(0x808080);
        let part = |size: Vec3, at: Vec3| {
            Mesh::new(BoxGeometry::new(size.x, size.y, size.z), paint).with_position(at)
        };
        let floor = scene.add_mesh_to(root, part(Vec3::new(4.0, 0.1, 4.0), Vec3::ZERO));
        let roof = scene.add_mesh_to(root, part(Vec3::new(1.0, 0.1, 1.0), Vec3::Y));
        let ball = scene.add(part(Vec3::ONE, Vec3::new(1.5, 1.0, 0.0)));
        let model = FilmModel {
            wears: vec![floor, roof],
            stands: Vec::new(),
            fine: 1.0,
            painted: None,
        };
        let hidden = reveal(&mut scene, &model.wears);
        assert_eq!(hidden, [root]);
        let stage = stage(&scene, &model);
        let blocks = |node| (stage.meshes().iter()).any(|m| m.node == node && m.cast_shadow);
        assert!(blocks(floor) && blocks(roof) && !blocks(ball));
        let settings = BakeSettings::default().with_receivers(model.wears.clone());
        generate_lightmap_uvs(&mut scene, &settings);
        let baked = relic::core::bake_lightmaps(&scene, &settings.with_samples(1));
        assert_eq!(baked.placements().len(), 2);
    }

    #[test]
    fn what_lies_in_deep_shadow_is_a_mesh_of_its_own() {
        let mut scene = Scene::new();
        let root = scene.add_group("film", Transform::IDENTITY);
        let corner = |x: f32, z: f32| Vertex::new([x, 0.0, z], [0.0, 1.0, 0.0], [x, z]);
        // One triangle on the left half of the light, one on the right half.
        let vertices = [
            (0.0, 0.0),
            (0.0, 1.0),
            (0.4, 0.0),
            (0.6, 1.0),
            (1.0, 0.0),
            (1.0, 1.0),
        ];
        let light: Vec<[f32; 2]> = vertices.map(|(x, z)| [x, z]).to_vec();
        let vertices = vertices.map(|(x, z)| corner(x, z)).to_vec();
        let mesh = MeshData::new(vertices, vec![0, 1, 2, 3, 4, 5]).with_lightmap_uvs(light);
        let paint = StandardMaterial::from_hex(0x808080);
        let painted = scene.add_mesh_to(root, Mesh::new(Geometry::custom(mesh), paint));
        let half = |x: usize| {
            if x < 2 {
                [0, 0, 0, 255]
            } else {
                [9, 9, 9, 255]
            }
        };
        let light = BakedLight {
            width: 4,
            height: 4,
            rgba: (0..16).flat_map(|at| half(at % 4)).collect(),
            intensity: 1.0,
            bicubic: false,
            placements: vec![(0, [1.0; 2], [0.0; 2])],
            volume_min: [0.0; 3],
            volume_max: [1.0; 3],
            volume_counts: [2; 3],
            probes: Vec::new(),
        };
        let mut other = scene.clone();
        let nowhere = [Vec2::splat(2.0), Vec2::splat(3.0)];
        let deep = sink(&mut scene, (painted, nowhere), &light).expect("the left one is deep");
        for (node, left) in [(painted, false), (deep, true)] {
            let bounds = scene.node_world_aabb(node).expect("a mesh");
            assert_eq!(bounds.max.x < 0.5, left);
        }
        // The paint of the right one stands for a shadow: then nothing is left in the light.
        let right = [Vec2::new(0.5, 0.0), Vec2::ONE];
        assert!(sink(&mut other, (painted, right), &light).is_none());
    }
}
