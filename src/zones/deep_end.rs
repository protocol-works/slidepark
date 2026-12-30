//! The Deep End: tiled baths under the hill with the sea where the sky should be.
//!
//! Local coordinates: the deck is `y = 0`. The visitor lands in the changing room at `+Z` and
//! looks down `-Z` through one opening after another: the changing room, the bath hall with
//! the long pool under its glass vault, the plunge room, and two more behind a gate that go on
//! into the dark. The slide leaves at the bottom of the deep end and can be reached once the
//! pool has been let out.

mod aged;
mod answers;
mod august;
mod boat;
mod brim;
mod broken;
mod door;
mod downstairs;
mod dress;
mod drift;
mod duck;
mod earth;
mod fittings;
mod flotsam;
mod gates;
mod gear;
mod keeper;
mod keepsakes;
mod kit;
mod lamps;
mod leak;
mod left;
mod life;
mod loose;
mod marks;
mod mosaic;
mod palms;
mod plant;
mod play;
mod plumbing;
mod pools;
mod porthole;
mod prints;
mod puzzle;
mod roof;
mod script;
mod shell;
mod signs;
mod silt;
mod skin;
mod slide;
mod strays;
mod surface;
mod targets;
#[cfg(test)]
mod tests;
mod then;
mod tiling;
mod turtle;
mod valves;
mod water;
mod whirl;
mod works;
mod wrong;

use crate::shared::Shared;

use relic::prelude::*;

use crate::assets::detail::Surface;
use crate::assets::{TexKind, register};
use crate::interact::kit::find;
use crate::interact::things::Stuff;
use crate::look;
use crate::sea::Sea;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Collider, Exit, Pose, Shot, Zone, blank_scene};

use kit::Sheet;

/// Half the width of the bath hall, and the `z` of its near and far walls.
const HALL_X: f32 = 6.0;
const HALL_Z: (f32, f32) = (-12.0, 5.55);
/// Height of the hall's side ceilings, and where the glass vault springs from its kerb.
const HALL_H: f32 = 4.2;
const SPRING: f32 = 4.5;
/// Half the width of the vault and how far it rises.
const VAULT: (f32, f32) = (4.05, 1.7);
/// The changing room: half width, `z` range and height.
const ROOM_A: (f32, (f32, f32), f32) = (4.5, (6.0, 13.5), 3.0);
/// The plunge room.
const ROOM_C: (f32, (f32, f32), f32) = (4.05, (-20.1, -12.45), 3.3);
/// Half the width of the openings between the rooms, their height and the radius of their
/// upper corners.
const ARCH: (f32, f32, f32) = (1.65, 2.7, 0.45);
/// Height of the water below the deck in every pool.
const WATER_Y: f32 = -0.235;
/// The long pool: half width and `z` range; its floor at the shallow and at the deep end, and
/// the `z` between which it slopes.
const POOL_X: f32 = 3.0;
const POOL_Z: (f32, f32) = (-9.6, 2.4);
const POOL_Y: (f32, f32) = (-1.02, -2.43);
const SLOPE_Z: (f32, f32) = (1.05, -6.45);
/// Where the long pool empties.
const DRAIN: Vec3 = Vec3::new(0.0, POOL_Y.1, -7.5);
/// Centre of the slide mouth in the end wall of the long pool.
const MOUTH: Vec3 = Vec3::new(0.0, -1.5, -9.6);
/// Height of the floor the visitor treads water on while the pool is full.
const TREAD_Y: f32 = -1.42;

/// The sea over the baths.
fn sea_over(floor: f32) -> Sea {
    Sea {
        floor,
        depth: 13.0,
        sun: sun_dir(),
        ..Sea::default()
    }
}

/// Direction towards the sun: low, over the right wall and the deep end.
fn sun_dir() -> Vec3 {
    Vec3::new(0.64, 0.64, -0.43).normalize()
}

/// The height of the long pool's floor at `z`.
fn pool_floor(z: f32) -> f32 {
    let k = ((SLOPE_Z.0 - z) / (SLOPE_Z.0 - SLOPE_Z.1)).clamp(0.0, 1.0);
    POOL_Y.0 + (POOL_Y.1 - POOL_Y.0) * k
}

/// What everything in the baths is made of.
#[derive(Clone, Copy)]
struct Mats {
    /// Hand-made cream and sea-green wall tiles, 15 cm.
    wall: StandardMaterial,
    /// Unglazed floor tiles, 10 cm.
    deck: StandardMaterial,
    /// Small sea-green tiles, 5 cm, for the pools.
    pool: StandardMaterial,
    /// The same in navy, for lanes and nosings.
    navy: StandardMaterial,
    /// Bottle-green bricks for the dado.
    dado: StandardMaterial,
    /// Glazed mouldings, a unit every 15 cm.
    trim: StandardMaterial,
    navy_trim: StandardMaterial,
    /// White paint with the rust coming through it.
    paint: StandardMaterial,
    /// Bare, dull steel.
    steel: StandardMaterial,
    /// Polished tube for rails and ladders.
    chrome: StandardMaterial,
    /// Locker green and the white of the hall's ironwork, both coming away in rust.
    green: StandardMaterial,
    white: StandardMaterial,
    brass: StandardMaterial,
    /// The sheet of enamel plates, and the same without its polish for what has to be read in the
    /// sun.
    signs: StandardMaterial,
    boards: StandardMaterial,
    /// Glazed white.
    glaze: StandardMaterial,
    /// What is behind the tiles: the bed they were set in, and the brick. Their alpha is height.
    bed: TextureId,
    brick: TextureId,
    /// Runs of lime and rust, and the wide stains of old leaks, cut out.
    grime: StandardMaterial,
    stain: StandardMaterial,
    /// The printed paper of 1988.
    bill: StandardMaterial,
    /// Flaking green paint over planks, a metre to a picture.
    hull: StandardMaterial,
    /// The sheet with the skins of today's loose things.
    things: StandardMaterial,
    /// The two foam boards, side by side.
    foam: StandardMaterial,
    /// The inside of a slide, 2.4 m to a picture.
    gelcoat: TextureId,
    /// The swan's gelcoat, 2.4 m to a picture.
    swan: StandardMaterial,
    /// The walls and the floor before thirty winters.
    wall_clean: TextureId,
    deck_clean: TextureId,
}

impl Mats {
    fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let mut tiles = |name: &str, repeat: f32, sunk: f32| {
            ctx.material_with(scene, name, repeat, Surface::NONE.with_relief(sunk))
        };
        let wall = tiles("wall", 2.4, 0.0019)?;
        let deck = tiles("deck", 1.6, 0.0012)?;
        let pool = tiles("pool", 1.2, 0.0016)?;
        let dado = tiles("dado", 1.2, 0.0026)?;
        let trim = ctx
            .material(scene, "trim", 1.0)?
            .with_uv_scale(1.0 / 1.2, 1.0 / 0.15);
        let relief = ctx
            .assets
            .normal_from_height("cistern/hull_height.jpg", 2.2)?;
        let relief = register(scene, &relief);
        let mut sheet = |file: &str, kind| -> BuildResult<TextureId> {
            let texture = ctx.assets.texture(file, kind)?;
            Ok(register(scene, &texture))
        };
        let paint = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(sheet("links/tube_paint_albedo.jpg", TexKind::Color)?)
            .with_roughness(1.0)
            .with_roughness_map(sheet("links/tube_paint_roughness.jpg", TexKind::Data)?)
            .with_uv_scale(0.8, 0.8)
            .with_rim(0.0);
        let grime = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(sheet("deep-end/grime_albedo.webp", TexKind::Color)?)
            .with_roughness(0.82)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_rim(0.0);
        let stain = grime.with_albedo_map(sheet("deep-end/stain_albedo.webp", TexKind::Color)?);
        // It hangs flat on the walls, where the light probes behind them are dark; a little light
        // of its own stands in for what the room gives it.
        let print = sheet("deep-end/bill_albedo.jpg", TexKind::Color)?;
        let bill = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(print)
            .with_emissive_map(print)
            .with_emissive(0.18)
            .with_roughness(0.7)
            .with_rim(0.0);
        let gelcoat = sheet("deep-end/gelcoat_albedo.jpg", TexKind::Color)?;
        let things = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(sheet("deep-end/things_albedo.webp", TexKind::Color)?)
            .with_roughness(0.68)
            .with_double_sided(true)
            .with_rim(0.0);
        let foam = things
            .with_albedo_map(sheet("deep-end/foam_albedo.webp", TexKind::Color)?)
            .with_roughness(0.88);
        let swan = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(sheet("deep-end/swan_albedo.jpg", TexKind::Color)?)
            .with_roughness(1.0)
            .with_roughness_map(sheet("deep-end/swan_roughness.jpg", TexKind::Data)?)
            .with_uv_scale(1.0 / 2.4, 1.0 / 2.4)
            .with_clearcoat(0.9, 0.07)
            .with_double_sided(true)
            .with_rim(0.0);
        let mut hull = StandardMaterial::from_hex(0xffffff)
            .with_albedo_map(sheet("cistern/hull_albedo.jpg", TexKind::Color)?)
            .with_roughness(1.0)
            .with_roughness_map(sheet("cistern/hull_roughness.jpg", TexKind::Data)?)
            .with_normal_map(relief)
            .with_normal_scale(0.35)
            .with_double_sided(true)
            .with_rim(0.0);
        // The picture was made for a darker room.
        hull.color = [2.3, 2.1, 2.0];
        let bed = sheet("deep-end/bed_albedo.webp", TexKind::Color)?;
        let brick = sheet("deep-end/brick_albedo.webp", TexKind::Color)?;
        let wall_clean = sheet("deep-end/walln_albedo.jpg", TexKind::Color)?;
        let deck_clean = sheet("deep-end/deckn_albedo.jpg", TexKind::Color)?;
        let signs = ctx
            .material(scene, "signs", 1.0)?
            .with_clearcoat(0.4, 0.12)
            .with_rim(0.0);
        // Next to no shine: in the sun it would cover what is printed on them.
        let mut boards = signs
            .with_clearcoat(0.0, 0.5)
            .with_roughness(0.9)
            .with_ior(1.08);
        boards.roughness_map = None;
        let stuff = Stuff::new(ctx, scene);
        Ok(Self {
            wall,
            deck,
            pool,
            navy: pool.with_color_hex(0x4a5c9c),
            dado,
            trim,
            navy_trim: trim.with_color_hex(0x39508e),
            paint,
            // With no sky to mirror, pure metal would read black.
            steel: stuff.metal(0xa9aca6, 0.32).with_metallic(0.54),
            chrome: stuff
                .metal(0xdce0dd, 0.14)
                .with_metallic(0.52)
                .with_clearcoat(0.65, 0.08),
            green: paint.with_color_hex(0x9dc3b2).with_uv_scale(0.5, 0.5),
            white: paint.with_color_hex(0xc9cfc4).with_uv_scale(1.7, 1.7),
            brass: stuff
                .metal(0xb68f46, 0.28)
                .with_metallic(0.58)
                .with_clearcoat(0.35, 0.16),
            signs,
            boards,
            glaze: stuff
                .plastic(0xd9ddd2)
                .with_roughness(0.2)
                .with_clearcoat(0.8, 0.08),
            bed,
            brick,
            grime,
            stain,
            bill,
            hull,
            things,
            foam,
            gelcoat,
            swan,
            wall_clean,
            deck_clean,
        })
    }
}

/// What the builders of the baths share.
struct Baths<'a, 'b> {
    ctx: &'a mut BuildCtx<'b>,
    scene: Scene,
    colliders: Vec<Collider>,
    probe_lit: Vec<NodeId>,
    baked: crate::zone::BakedLights,
    mats: Mats,
    stuff: Stuff,
}

impl Baths<'_, '_> {
    /// Adds tiling: meshes that receive a lightmap.
    fn tiled(&mut self, name: &str, sheet: Sheet, material: StandardMaterial) -> Vec<NodeId> {
        sheet
            .finish()
            .into_iter()
            .map(|mesh| {
                self.scene
                    .add(Mesh::new(Geometry::custom(mesh), material).with_name(name))
            })
            .collect()
    }

    /// Adds fittings, lit by the irradiance volume.
    fn fitting(&mut self, name: &str, mesh: MeshData, material: StandardMaterial) -> NodeId {
        let node = self
            .scene
            .add(Mesh::new(Geometry::custom(mesh), material).with_name(name));
        self.probe_lit.push(node);
        node
    }

    /// Adds what stands where no light probe is, in the plant room: it gets a lightmap as well.
    fn works(&mut self, name: &str, mesh: MeshData, material: StandardMaterial) {
        self.scene
            .add(Mesh::new(Geometry::custom(mesh), material).with_name(name));
    }

    /// Adds a surface with a shader of its own, which neither casts nor takes baked light.
    fn skin(&mut self, name: &str, sheet: Sheet, shader: &ShaderMaterial) {
        for mesh in sheet.finish() {
            let node = self.scene.add(
                Mesh::from_shader(Geometry::custom(mesh), shader.clone())
                    .with_name(name)
                    .with_cast_shadow(false),
            );
            self.probe_lit.push(node);
        }
    }

    /// Keeps a mesh that is only a film on something from casting a shadow of its own.
    fn no_shadow(&mut self, node: NodeId) {
        if let Some(mesh) = self.scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }

    fn solid(&mut self, min: Vec3, max: Vec3) {
        self.colliders.push(Collider::aabb(min, max));
    }
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x05100f);
    scene.add_group(keeper::UPSTAIRS, Transform::IDENTITY);
    scene.ambient_light = AmbientLight::new(0xd8e4e2, 0.01);
    // The sun through fourteen metres of sea: live, for the shadows of the glazing bars.
    scene.directional_light = life::sun(true);
    scene.fog = Some(life::air());

    let mats = Mats::load(ctx, &mut scene)?;
    let stuff = Stuff::new(ctx, &mut scene);
    let mut baths = Baths {
        ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        baked: crate::zone::BakedLights::default(),
        mats,
        stuff,
    };
    shell::build(&mut baths);
    wrong::build(&mut baths);
    boat::build(&mut baths);
    let swan = strays::build(&mut baths);
    fittings::build(&mut baths);
    plumbing::build(&mut baths);
    signs::build(&mut baths)?;
    pools::build(&mut baths);
    roof::build(&mut baths);
    let (way_in, way_out) = slide::build(&mut baths)?;
    water::build(&mut baths);
    let picture = mosaic::build(&mut baths)?;
    let waters = surface::build(&mut baths, picture);
    gates::lattice(&mut baths);
    play::shelf(&mut baths);
    dress::build(&mut baths);
    marks::weep(&mut baths);
    plant::build(&mut baths)?;
    let afloat = flotsam::build(&mut baths);

    let watched = Shared::new(life::Watched::default());
    let life = life::Life {
        waters,
        dance: [
            find(&baths.scene, "dance"),
            find(&baths.scene, "plant-door-film"),
        ]
        .concat(),
        basin: find(&baths.scene, "basin"),
        sea: find(&baths.scene, "sea").first().copied(),
        swan: strays::swan_when_new(&baths.scene, &mats),
        watched: watched.clone(),
    };
    let Baths {
        scene,
        colliders,
        probe_lit,
        baked,
        ..
    } = baths;
    let arrival = Pose::new(Vec3::new(0.0, 0.0, 11.7), 0.0);
    let exit = Exit::new(MOUTH, Vec3::NEG_Z, POOL_Y.1);
    let mut zone = Zone::new(scene, arrival, exit);
    zone.way_in = Some(way_in);
    zone.ways_out = vec![way_out];
    zone.colliders = colliders;
    zone.baked = baked;
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(30.0)
        .with_volume(Vec3::new(-5.8, -2.2, -18.825), Vec3::new(5.8, 4.4, 12.375));
    // The probes come to stand on either side of the walls between the rooms, not in them.
    zone.bake.probe_spacing = 1.2;
    zone.bake.probe_lit = probe_lit;
    zone.post = look::with_wet_reflections(
        look::with_shafts(look::base().with_exposure(1.0), 0.05, 0.006),
        0.5,
    );
    // The window of the plant room would throw its ghosts over everything that is dark down there.
    zone.post.lens_flare.intensity *= 0.12;
    // Everything the sun of 1988 falls on is clean and white.
    zone.then_gain = 0.95;
    zone.shots = shots();
    zone.animate = Some(life::animate(life));
    zone.puzzle = Some(puzzle::plan(mats, stuff, afloat, swan, watched));
    zone.script = script::leave(exit.trigger_center);
    Ok(zone)
}

fn shots() -> Vec<Shot> {
    let shot = |name, eye: [f32; 3], target: [f32; 3]| {
        Shot::new(name, Vec3::from_array(eye), Vec3::from_array(target))
    };
    vec![
        shot("way-in", [1.9, 1.62, 10.6], [0.1, 1.1, 13.5]),
        shot("enfilade", [0.9, 1.62, 12.4], [-0.35, 0.95, 0.0]),
        shot("hall", [4.9, 1.75, 4.6], [-2.2, 0.6, -6.0]),
        shot("deep-end", [-4.6, 1.65, -11.0], [2.0, -0.3, -2.0]),
        shot("wall-pool", [-3.1, 1.5, 0.8], [-5.3, 0.46, -1.75]),
        shot("vault", [1.4, 1.5, 3.6], [0.0, 5.3, -5.5]),
        shot("swan", [-3.5, 1.62, -3.9], [-5.1, 0.72, -6.8]),
        shot("plunge", [2.6, 1.6, -12.9], [-2.4, 0.5, -18.0]),
        shot("boat", [-1.3, 1.5, -14.9], [-3.4, 1.0, -16.4]),
        shot("walled-up", [2.5, 1.62, 9.9], [3.4, 1.0, 7.0]),
        shot("steps", [6.8, -0.4, 5.9], [5.4, -1.9, 0.5]),
        shot("plant-room", [6.2, -0.95, 4.4], [4.0, -1.5, -2.0]),
        shot("porthole", [5.6, -1.15, -0.9], [3.2, -1.1, -1.4]),
    ]
}
