//! Switches that take one cost out of a scene, to find out what a frame's time goes on. For
//! measuring only: a scene with parts switched off does not look right.

use relic::prelude::*;
use relic_xr::{XrActions, XrButtons, XrPose, XrStereoViews};
use slidepark::film::{Film, FilmPatch, Filmed};
use slidepark::world::World;
use slidepark::zone::BuildResult;

/// What can be left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The pass that draws depth before the colours.
    Prepass,
    /// The mirrors of wet floors, which draw the scene once more.
    Mirrors,
    /// Shadows of the sun and the lamps.
    Shadows,
    /// Lamps that are not baked.
    Lamps,
    /// The spot lights: where each shines there is a small round lamp instead, for which the shader
    /// has a shorter way.
    Spots,
    /// Normal, roughness and occlusion maps.
    Maps,
    /// Coats, wetness, relief and detail: what needs the larger shaders.
    Coats,
    /// Relief alone: the march through a height map.
    Relief,
    /// The fine second set of maps alone.
    Detail,
    /// The blend of three shifted copies that hides a texture's repeats, alone.
    Tiling,
    /// Wetness and varnish alone.
    Gloss,
    /// Glass that shows what is behind it, which needs a copy of the picture so far.
    Glass,
    /// Light shining through leaves.
    Leaves,
    /// Anisotropic filtering: the extra samples that keep textures sharp at a slant.
    Aniso,
    /// The four reads of a smooth lightmap, instead of one.
    Smooth,
    /// Surfaces that let light through: haze, shafts, glass, stains.
    Layers,
    /// Surfaces with shaders of their own.
    Custom,
    /// Loose points and sprites, such as dust.
    Dust,
    /// Something about the meshes of one name, such as `mesh:sunbeam`. A name that ends in `*` is
    /// every name that begins like it.
    Named(Less, String),
}

/// How much less is drawn of the meshes of one name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Less {
    /// `mesh:NAME`: nothing.
    All,
    /// `shape:NAME`: they are drawn, but have no triangles to speak of.
    Shape,
    /// `cloth:NAME`: their colour is left, without maps, bumps, sheen and coats.
    Cloth,
    /// `near:NAME`: the coarsest of their shapes at any distance, if they have coarser ones.
    Near,
}

impl Less {
    /// Each with what it is asked for by.
    const ALL: [(&'static str, Self); 4] = [
        ("mesh:", Self::All),
        ("shape:", Self::Shape),
        ("cloth:", Self::Cloth),
        ("near:", Self::Near),
    ];
}

impl Part {
    /// Every part, with the name it is switched off by.
    pub const ALL: [(&'static str, Self); 18] = [
        ("prepass", Self::Prepass),
        ("mirrors", Self::Mirrors),
        ("shadows", Self::Shadows),
        ("lamps", Self::Lamps),
        ("spots", Self::Spots),
        ("maps", Self::Maps),
        ("coats", Self::Coats),
        ("relief", Self::Relief),
        ("detail", Self::Detail),
        ("tiling", Self::Tiling),
        ("gloss", Self::Gloss),
        ("glass", Self::Glass),
        ("leaves", Self::Leaves),
        ("aniso", Self::Aniso),
        ("smooth", Self::Smooth),
        ("layers", Self::Layers),
        ("custom", Self::Custom),
        ("dust", Self::Dust),
    ];
}

/// What is done to the grey picture of 1936 to find out what it costs, or how it looks with so
/// much colour in it. Without a film in the scene nothing happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilmTrial {
    /// The same set, in its own colours.
    Off,
    /// The grey picture with exactly so many patches of colour before the player.
    Patches(usize),
}

impl FilmTrial {
    /// Reads `off` or a number of patches.
    pub fn parse(text: &str) -> BuildResult<Self> {
        if text == "off" {
            return Ok(Self::Off);
        }
        (text.parse().ok())
            .filter(|count| *count <= Film::MAX_PATCHES)
            .map(Self::Patches)
            .ok_or_else(|| {
                let most = Film::MAX_PATCHES;
                format!("unknown film '{text}': expected off or 0 to {most}").into()
            })
    }

    /// Changes the film of `scene` for a player with the eyes at `eye` who looks along `look`.
    pub fn apply(self, scene: &mut Scene, eye: Vec3, look: Vec3) {
        let Some(mut film) = scene.film() else {
            return;
        };
        let Self::Patches(count) = self else {
            scene.set_film(None);
            return;
        };
        film.patches = [FilmPatch::default(); Film::MAX_PATCHES];
        let ahead = look.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let side = ahead.cross(Vec3::Y);
        for (index, patch) in film.patches.iter_mut().enumerate().take(count) {
            // Two rows, from left to right, that overlap as neighbours do in play.
            let across = (index % 4) as f32 - 1.5;
            let away = 2.5 + 2.0 * (index / 4) as f32;
            // Low enough to lie on the floor, where everybody sees them.
            let at = eye + ahead * away + side * (across * 1.4) - Vec3::Y * 1.2;
            *patch = FilmPatch::new(at, 1.2);
        }
        scene.set_film(Some(film));
    }
}

/// Reads names separated by commas; `all` is every part and `mesh:NAME` the meshes of a name (see
/// [`Less`] for what else can be left out of them).
pub fn parse(names: &str) -> BuildResult<Vec<Part>> {
    let mut parts = Vec::new();
    for name in names.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        if name == "all" {
            parts.extend(Part::ALL.map(|(_, part)| part));
            continue;
        }
        let named = |(start, less): (&str, Less)| Some((less, name.strip_prefix(start)?));
        if let Some((less, mesh)) = Less::ALL.into_iter().find_map(named) {
            parts.push(Part::Named(less, mesh.to_owned()));
            continue;
        }
        let part = Part::ALL
            .into_iter()
            .find(|(known, _)| *known == name)
            .ok_or_else(|| format!("unknown part '{name}'"))?;
        parts.push(part.1);
    }
    Ok(parts)
}

/// Puts both eyes where a head at rest has them, whatever the headset says, so that every run
/// draws the same view.
pub fn hold_still(views: &mut XrStereoViews) {
    const HALF_EYE_DISTANCE: f32 = 0.032;
    views.left.pose = XrPose::from_position(Vec3::X * -HALF_EYE_DISTANCE);
    views.right.pose = XrPose::from_position(Vec3::X * HALF_EYE_DISTANCE);
}

/// Presses the button of the goggles once `every` so many seconds, `time` seconds after the start:
/// for the worst frame of a change of the year.
pub fn press_goggles(actions: &mut XrActions, time: f32, every: f32) {
    if every > 0.0 && time > every && time % every < 0.1 {
        actions.left.buttons |= XrButtons::SECONDARY;
    }
}

/// Takes `parts` out of every loaded zone and link of `world`.
pub fn leave_out(world: &mut World, parts: &[Part]) {
    for zone in world.zones.iter_mut().flatten() {
        for part in parts {
            strip(&mut zone.zone.scene, part);
        }
    }
    for link in world.links.iter_mut().flatten() {
        for part in parts {
            strip(&mut link.link.scene, part);
        }
    }
}

/// Puts out the spot lights of `scene` and lights a small round lamp on the way of each that burns.
/// Call it before each frame, once the lamps are chosen.
pub fn round_lamps(scene: &mut Scene) {
    const REACH: f32 = 1.0;
    let lamps: Vec<(Vec3, f32)> = (scene.spot_lights_mut().iter_mut())
        .map(|spot| {
            let half_way = spot.position + spot.direction * (spot.range * 0.5);
            (half_way, std::mem::replace(&mut spot.intensity, 0.0))
        })
        .collect();
    let round = |l: &PointLight| l.range.to_bits() == REACH.to_bits();
    let first = scene.point_lights().iter().position(round);
    let first = first.unwrap_or(scene.point_lights().len());
    for (at, (place, burns)) in lamps.into_iter().enumerate() {
        let intensity = if burns > 0.0 { 1.0 } else { 0.0 };
        if let Some(lamp) = scene.point_lights_mut().get_mut(first + at) {
            (lamp.position, lamp.intensity) = (place, intensity);
        } else {
            scene.add_point_light(PointLight::new(place, 0xffffff, intensity, REACH));
        }
    }
}

fn strip(scene: &mut Scene, part: &Part) {
    match part {
        // The painter's business, and that of [`round_lamps`].
        Part::Prepass | Part::Spots => {}
        Part::Mirrors => {
            let nodes: Vec<_> = scene.reflectors().iter().map(|r| r.node).collect();
            for node in nodes {
                scene.set_visible(node, false);
            }
            let waters: Vec<_> = scene.waters().iter().map(|w| w.node).collect();
            for node in waters {
                if let Some(water) = scene.water_mut(node) {
                    water.surface.planar_reflection = false;
                    water.surface.ripples_sim = false;
                }
            }
        }
        Part::Shadows => {
            scene.directional_light.cast_shadow = false;
            for lamp in scene.point_lights_mut() {
                lamp.cast_shadow = false;
            }
            for lamp in scene.spot_lights_mut() {
                lamp.cast_shadow = false;
            }
        }
        Part::Lamps => {
            for lamp in scene.point_lights_mut() {
                lamp.intensity = 0.0;
            }
            for lamp in scene.spot_lights_mut() {
                lamp.intensity = 0.0;
            }
        }
        Part::Maps => materials(scene, |m| {
            m.normal_map = None;
            m.roughness_map = None;
            m.ao_map = None;
        }),
        Part::Coats => materials(scene, uncoat),
        Part::Relief => materials(scene, |m| m.parallax = None),
        Part::Detail => materials(scene, |m| m.detail_map = None),
        Part::Tiling => materials(scene, |m| m.hex_tiling = false),
        Part::Gloss => materials(scene, |m| {
            m.clearcoat = 0.0;
            m.wetness = 0.0;
        }),
        Part::Glass => materials(scene, |m| m.transmission = 0.0),
        Part::Leaves => materials(scene, |m| m.translucency = 0.0),
        Part::Aniso => blunt(scene),
        Part::Layers => hide(scene, |m| {
            m.shader.is_none() && m.material.blend_mode != BlendMode::Opaque
        }),
        Part::Named(less, name) => reduce(scene, *less, name),
        Part::Custom => hide(scene, |m| m.shader.is_some()),
        Part::Dust => {
            scene.clear_points();
            scene.clear_sprites();
        }
        Part::Smooth => {
            let nodes: Vec<_> = scene.meshes().iter().map(|m| m.node).collect();
            for node in nodes {
                if let Some(lightmap) = scene.mesh_mut(node).and_then(|m| m.lightmap.as_mut()) {
                    lightmap.filter = LightmapFilter::Texture;
                }
            }
        }
    }
}

/// Takes the coats and whatever else needs a larger shader off `m`.
fn uncoat(m: &mut StandardMaterial) {
    m.clearcoat = 0.0;
    m.sheen = 0.0;
    m.wetness = 0.0;
    m.glint_strength = 0.0;
    m.transmission = 0.0;
    m.translucency = 0.0;
    m.iridescence = 0.0;
    m.anisotropy = 0.0;
    m.hex_tiling = false;
    m.parallax = None;
    m.detail_map = None;
}

/// Draws `less` of what is called `name`, alone or in numbers. It lasts: the game places its
/// instances and shows and hides them, but does not make their shapes again.
fn reduce(scene: &mut Scene, less: Less, name: &str) {
    let graph = scene.graph();
    let called = |node: &NodeId| {
        graph
            .node(*node)
            .is_some_and(|n| match name.strip_suffix('*') {
                Some(start) => n.name.starts_with(start),
                None => n.name == name,
            })
    };
    let alone = scene.meshes().iter().map(|m| m.node);
    let many = scene.instanced_meshes().iter().map(|m| m.node);
    let nodes: Vec<NodeId> = alone.chain(many).filter(called).collect();
    let speck = || {
        let at = |x: f32| Vertex::new([x, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0; 2]);
        Geometry::custom(MeshData::new(
            vec![at(0.0), at(1e-5), at(2e-5)],
            vec![0, 1, 2],
        ))
    };
    for node in nodes {
        match less {
            // The game would show again what is only hidden.
            Less::All => {
                scene.remove_node(node);
            }
            Less::Cloth => {
                if let Some(look) = scene.material_mut(node) {
                    uncoat(look);
                    (look.albedo_map, look.normal_map) = (None, None);
                    (look.roughness_map, look.ao_map) = (None, None);
                }
            }
            Less::Shape => {
                if let Some(mesh) = scene.mesh_mut(node) {
                    mesh.geometry = speck();
                } else if let Some(mesh) = scene.instanced_mesh_mut(node) {
                    mesh.clear_lod_levels();
                    mesh.set_geometry(speck());
                }
            }
            Less::Near => {
                if let Some(mesh) = scene.instanced_mesh_mut(node)
                    && let Some(last) = mesh.lod_levels().last().map(|l| l.geometry.clone())
                {
                    mesh.clear_lod_levels();
                    mesh.set_geometry(last);
                }
            }
        }
    }
}

/// Gives every material copies of its textures that are read without anisotropic filtering.
fn blunt(scene: &mut Scene) {
    let mut copies: Vec<(TextureId, TextureId)> = Vec::new();
    let nodes: Vec<_> = scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .chain(scene.instanced_meshes().iter().map(|m| m.node))
        .collect();
    for node in nodes {
        let Some(mut material) = scene.material_mut(node).map(|m| *m) else {
            continue;
        };
        let detail = material.detail_map.as_mut().map(|d| &mut d.texture);
        let maps = [
            material.albedo_map.as_mut(),
            material.normal_map.as_mut(),
            material.roughness_map.as_mut(),
            material.emissive_map.as_mut(),
            material.ao_map.as_mut(),
            detail,
        ];
        for id in maps.into_iter().flatten() {
            if let Some((_, copy)) = copies.iter().find(|(original, _)| original == id) {
                *id = *copy;
            } else if let Some(texture) = scene.texture(*id).cloned() {
                let copy = scene.add_texture(texture.with_anisotropy(1));
                copies.push((*id, copy));
                *id = copy;
            }
        }
        if let Some(slot) = scene.material_mut(node) {
            *slot = material;
        }
    }
}

/// Hides the meshes `which` picks.
fn hide(scene: &mut Scene, which: impl Fn(&MeshEntry) -> bool) {
    let nodes: Vec<_> = scene
        .meshes()
        .iter()
        .filter(|m| which(m))
        .map(|m| m.node)
        .collect();
    for node in nodes {
        scene.set_visible(node, false);
    }
}

fn materials(scene: &mut Scene, change: impl Fn(&mut StandardMaterial)) {
    let nodes: Vec<_> = scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .chain(scene.instanced_meshes().iter().map(|m| m.node))
        .collect();
    for node in nodes {
        if let Some(material) = scene.material_mut(node) {
            change(material);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_head_gives_the_same_view_wherever_it_was() {
        let mut views = XrStereoViews::default();
        hold_still(&mut views);
        let turned = XrPose::new(Vec3::new(1.0, 2.0, 3.0), Quat::from_rotation_y(0.7));
        let mut moved = views.transformed_by(turned);
        assert_ne!(moved.left.pose, views.left.pose);
        hold_still(&mut moved);
        assert_eq!(moved.left.pose, views.left.pose);
        assert_eq!(moved.right.pose, views.right.pose);
    }

    #[test]
    fn a_trial_of_the_film_has_as_many_patches_as_it_says_and_leaves_other_scenes_alone() {
        let strong = |scene: &Scene| {
            (scene.film().iter().flat_map(|film| &film.patches))
                .filter(|patch| patch.is_active())
                .count()
        };
        let mut scene = Scene::new();
        FilmTrial::Patches(8).apply(&mut scene, Vec3::ZERO, Vec3::X);
        assert!(!scene.in_film());
        for count in [0, 1, 8] {
            scene.set_film(Some(Film::new()));
            let trial = FilmTrial::parse(&count.to_string()).expect("a number");
            trial.apply(&mut scene, Vec3::ZERO, Vec3::X);
            assert_eq!(strong(&scene), count);
        }
        FilmTrial::Off.apply(&mut scene, Vec3::ZERO, Vec3::X);
        assert!(!scene.in_film());
        assert!(FilmTrial::parse("9").is_err() && FilmTrial::parse("grey").is_err());
    }

    #[test]
    fn many_of_one_name_can_be_left_out_or_lose_their_shape_for_good() {
        let ball = || Geometry::custom(MeshData::unit_sphere(12, 16));
        let guests = |scene: &mut Scene| {
            let look = StandardMaterial::from_hex(0xffffff).with_clearcoat(1.0, 0.1);
            let mut mesh = InstancedMesh::new(ball(), look, 3).with_name("guests");
            mesh.push_lod_level(4.0, Geometry::custom(MeshData::unit_sphere(4, 6)));
            scene.add_instanced_mesh(mesh)
        };
        let triangles = |scene: &Scene, node| {
            let mesh = scene.instanced_mesh(node).expect("the guests");
            let Geometry::Custom(shape) = mesh.geometry() else {
                panic!("a mesh");
            };
            (shape.triangle_count(), mesh.lod_levels().len())
        };
        let mut scene = Scene::new();
        let node = guests(&mut scene);
        let (whole, _) = triangles(&scene, node);
        reduce(&mut scene, Less::Near, "gue*");
        let (coarse, levels) = triangles(&scene, node);
        assert!(coarse < whole && levels == 0);
        reduce(&mut scene, Less::Cloth, "guests");
        assert!(scene.material_mut(node).is_some_and(|m| m.clearcoat == 0.0));
        reduce(&mut scene, Less::Shape, "guests");
        assert_eq!(triangles(&scene, node), (1, 0));
        reduce(&mut scene, Less::All, "guest");
        assert!(scene.instanced_mesh(node).is_some(), "another name");
        reduce(&mut scene, Less::All, "guests");
        assert!(scene.instanced_mesh(node).is_none());
    }

    #[test]
    fn round_lamps_burn_for_the_spots_that_do() {
        let mut scene = Scene::new();
        scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffffff, 2.0, 4.0));
        for power in [0.0, 5.0] {
            scene.add_spot_light(SpotLight::look_at(
                Vec3::Y * 9.0,
                Vec3::ZERO,
                0xffffff,
                power,
                10.0,
                0.1,
            ));
        }
        for burning in [5.0, 0.0] {
            scene.spot_lights_mut()[1].intensity = burning;
            round_lamps(&mut scene);
            let lamps: Vec<f32> = scene.point_lights().iter().map(|l| l.intensity).collect();
            assert_eq!(lamps, [2.0, 0.0, burning.min(1.0)]);
            assert!(scene.spot_lights().iter().all(|l| l.intensity == 0.0));
        }
        assert_eq!(scene.point_lights()[2].position, Vec3::Y * 4.0);
    }

    #[test]
    fn parts_are_read_by_name_and_an_unknown_one_is_refused() {
        assert!(parse("").is_ok_and(|p| p.is_empty()));
        assert!(parse("shadows, lamps").is_ok_and(|p| p == [Part::Shadows, Part::Lamps]));
        assert!(parse("all").is_ok_and(|p| p.len() == Part::ALL.len()));
        assert!(
            parse("mesh:sunbeam").is_ok_and(|p| p == [Part::Named(Less::All, "sunbeam".into())])
        );
        assert!(
            parse("cloth:new-*").is_ok_and(|p| p == [Part::Named(Less::Cloth, "new-*".into())])
        );
        assert!(parse("shadow").is_err());
    }
}
