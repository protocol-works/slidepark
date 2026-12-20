//! Phase Two: the hall that was never finished, and the fibreglass whale that was delivered to
//! it, swimming round the rafters in its wrapping.
//!
//! One submodule each: the [`shell`] (walls, floor, the dry channel), the [`roof`] with its
//! skylights, the [`slides`], the [`lamps`], and the whale: its [`body`], what it is wrapped in
//! ([`wrap`]), how it swims ([`swim`]) and all of it together ([`beast`]). The [`pipes`], the [`water`] in them
//! and their [`puzzle`], the [`toys`], what drifts in the [`air`] and on its [`current`] with the [`litter`] and the hall as it was to be ([`then`])
//! are what there is to do, besides the loose [`boards`] on the [`deck`] and the [`mixer`]. What
//! lies and stands about is in [`clutter`], [`stock`], [`corner`], [`ground`] [`tools`] and [`tins`], what has
//! run down the walls in [`damp`], what the last week of work left on them in [`week`], and what should not be there at all in [`odd`].

mod air;
mod beast;
mod boards;
pub(crate) mod body;
mod clutter;
mod corner;
mod current;
mod damp;
mod deck;
mod errand;
mod ground;
mod hooter;
mod kit;
mod ladder;
mod lamps;
mod lids;
mod litter;
mod mixer;
mod odd;
mod passage;
mod phases;
mod pipes;
mod planks;
mod puzzle;
mod rock;
mod roof;
mod route;
mod shell;
mod site;
mod slides;
mod stock;
mod swim;
#[cfg(test)]
mod tests;
mod then;
mod tins;
mod tools;
mod toys;
mod water;
mod way;
mod week;
mod works;
mod wrap;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::assets::detail::{Grain, Surface};
use crate::interact::things::Stuff;
use crate::look;
use crate::sea::Sea;
use crate::zone::{
    Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Collider, Shot, Zone, blank_scene,
};

use kit::Batch;

/// Where along the hall the gaps in the run of pipe are, from the valve to the slide.
pub const GAPS: [f32; 3] = pipes::GAPS;

/// Half the hall's length (X) and width (Z), wall face to wall face.
const WALL_X: f32 = 15.0;
const WALL_Z: f32 = 12.0;
/// How sand, render and cloth look from close by.
const PLASTER: Surface = Surface::grain(Grain::Stone, 0.31, 0.24, 0.30);
/// How cast concrete does.
const CAST: Surface = Surface::grain(Grain::Stone, 0.57, 0.28, 0.40);
/// Where the tube arrives through the front wall, and where it leaves through the back one.
const FRONT_X: f32 = -4.0;
const BACK_X: f32 = -6.5;
/// Height of the middle of both tubes, and their inner radius.
const MOUTH: f32 = 1.25;
const TUBE: f32 = 0.85;
/// The sea over the skylights.
const SEA: Sea = Sea {
    sun: Vec3::new(0.32, 0.9, -0.28),
    depth: 13.0,
    floor: 9.6,
    deep: 0x0d3b46,
    haze: 0x4fa6a0,
    day: 0xd8ecec,
    murk: 0.026,
    gain: 1.15,
    fish: 1.0,
    glass: (0.05, 0.45),
};

/// The materials the parts share. Texture sets live in `assets/whale/`.
#[derive(Clone, Copy)]
struct Mats {
    /// Grey concrete blocks with their joints.
    block: StandardMaterial,
    /// Cast concrete that still shows its formwork.
    formed: StandardMaterial,
    /// Dusty floor screed.
    screed: StandardMaterial,
    /// Orange glued-laminated timber, its grain along `u`.
    glulam: StandardMaterial,
    /// Roof boards.
    boards: StandardMaterial,
    /// Rough-sawn scaffold boards, their grain along `u`.
    sawn: StandardMaterial,
    /// One such board, for the ones that are looked at closely.
    plank: StandardMaterial,
    /// The same wood for studs and battens.
    timber: StandardMaterial,
    /// Formwork plywood.
    ply: StandardMaterial,
    /// Rusty reinforcing bar.
    rust: StandardMaterial,
    /// Zinc-plated steel.
    galv: StandardMaterial,
    /// Corrugated cardboard.
    card: StandardMaterial,
    /// Cotton dust sheet.
    cloth: StandardMaterial,
    /// Orange sprayed rockwork.
    rock: StandardMaterial,
    /// Moulded glass fibre that has stood about; tint it.
    fibre: StandardMaterial,
}

/// Everything the part builders add to.
struct Set<'a, 'b> {
    ctx: &'a mut BuildCtx<'b>,
    scene: Scene,
    colliders: Vec<Collider>,
    probe_lit: Vec<NodeId>,
    held: Vec<Held>,
    tints: Tints,
    baked: BakedLights,
    /// Per-frame hooks; all of them run each frame.
    animators: Vec<Animator>,
    mats: Mats,
    stuff: Stuff,
}

impl Set<'_, '_> {
    /// Adds a merged batch as lightmapped, shadow-casting meshes.
    fn solid(&mut self, batch: Batch, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        batch.spawn(&mut self.scene, material, name, true)
    }

    /// Adds a merged batch lit by the irradiance volume (small, thin or detailed parts).
    fn detail(&mut self, batch: Batch, material: StandardMaterial, name: &'static str) {
        self.dyed(batch, material, name, true);
    }

    /// The same for what is too small for its shadow to be missed, and for decals and glows.
    fn trim(&mut self, batch: Batch, material: StandardMaterial, name: &'static str) {
        self.dyed(batch, material, name, false);
    }

    /// Gathers `batch`. All in a plain colour share a material that takes it from a little chart of
    /// them all.
    fn dyed(&mut self, batch: Batch, material: StandardMaterial, name: &'static str, shadow: bool) {
        match self.tints.coat(&material) {
            Some((coat, cell)) => {
                let mut dyed = Batch::new();
                for mut mesh in batch.finish() {
                    mesh.vertices.iter_mut().for_each(|v| v.uv = cell);
                    dyed.add(&mesh, Mat4::IDENTITY);
                }
                self.gather(dyed, coat, name, shadow);
            }
            None => self.gather(batch, material, name, shadow),
        }
    }

    /// Keeps `batch` back to go into one mesh with everything else of its material that is seen
    /// at the same times: always, only today, or in other paint through the goggles.
    fn gather(
        &mut self,
        batch: Batch,
        material: StandardMaterial,
        name: &'static str,
        shadow: bool,
    ) {
        let class = then::class(name);
        let same = |h: &&mut Held| h.class == class && h.shadow == shadow && h.material == material;
        match self.held.iter_mut().find(same) {
            Some(held) => {
                for mesh in batch.finish() {
                    held.batch.add(&mesh, Mat4::IDENTITY);
                }
            }
            None => self.held.push(Held {
                class,
                shadow,
                material,
                batch,
            }),
        }
    }

    /// Adds a batch by itself at once, for the caller to keep hold of.
    fn single(
        &mut self,
        batch: Batch,
        material: StandardMaterial,
        name: &str,
        shadow: bool,
    ) -> Vec<NodeId> {
        let nodes = batch.spawn(&mut self.scene, material, name, shadow);
        self.probe_lit.extend(&nodes);
        nodes
    }

    /// Puts everything that was gathered into the scene.
    fn settle(&mut self) {
        let chart = self.scene.add_texture(self.tints.chart());
        for held in std::mem::take(&mut self.held) {
            let mut material = held.material;
            if Tints::is_coat(&material) {
                material.albedo_map = Some(chart);
            }
            let nodes = held
                .batch
                .spawn(&mut self.scene, material, held.class, held.shadow);
            self.probe_lit.extend(&nodes);
        }
    }
}

/// The plain colours small things are painted in, for one texture that holds them all.
#[derive(Default)]
struct Tints(Vec<[f32; 3]>);

impl Tints {
    /// Cells along each side of the chart.
    const SIDE: usize = 8;
    /// No other material is as rough as this on paper: it marks the ones that wait for the chart.
    const GLOSS: f32 = 0.4001;
    const MATT: f32 = 0.8601;

    /// The shared material and the place in the chart for `material`, if it is a plain colour.
    fn coat(&mut self, material: &StandardMaterial) -> Option<(StandardMaterial, [f32; 2])> {
        let m = material;
        let plain =
            m.albedo_map.is_none() && m.emissive == 0.0 && m.opacity >= 1.0 && m.metallic < 0.5;
        if !plain || m.blend_mode != BlendMode::Opaque {
            return None;
        }
        let known = self.0.iter().position(|c| *c == m.color);
        let k = match known {
            Some(k) => k,
            None if self.0.len() < Self::SIDE * Self::SIDE => {
                self.0.push(m.color);
                self.0.len() - 1
            }
            None => return None,
        };
        let cell = |k: usize| (k as f32 + 0.5) / Self::SIDE as f32;
        let rough = if m.clearcoat > 0.0 {
            Self::GLOSS
        } else {
            Self::MATT
        };
        let coat = StandardMaterial::new([1.0; 3], 0.0, rough)
            .with_rim(0.0)
            .with_double_sided(true);
        Some((coat, [cell(k % Self::SIDE), cell(k / Self::SIDE)]))
    }

    fn is_coat(material: &StandardMaterial) -> bool {
        material.albedo_map.is_none() && [Self::GLOSS, Self::MATT].contains(&material.roughness)
    }

    /// The texture: a square of a few pixels for every colour.
    fn chart(&self) -> Texture2D {
        const CELL: usize = 4;
        let wide = Self::SIDE * CELL;
        let pixels = (0..wide * wide).flat_map(|i| {
            let k = i / wide / CELL * Self::SIDE + i % wide / CELL;
            let colour = self.0.get(k).copied().unwrap_or([0.5; 3]);
            let [r, g, b] = relic::core::color::linear_to_srgb(colour)
                .map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
            [r, g, b, 255]
        });
        Texture2D::from_rgba8(wide as u32, wide as u32, pixels.collect::<Vec<u8>>())
            .with_generate_mipmaps(false)
    }
}

/// A batch that waits for more of its kind.
struct Held {
    class: &'static str,
    shadow: bool,
    material: StandardMaterial,
    batch: Batch,
}

fn materials(ctx: &mut BuildCtx<'_>, scene: &mut Scene, stuff: &Stuff) -> BuildResult<Mats> {
    const BLOCK: Surface = Surface::grain(Grain::Stone, 0.43, 0.22, 0.45).with_relief(0.006);
    const WOOD: Surface = Surface::grain(Grain::Wood, 0.50, 0.30, 0.30);
    Ok(Mats {
        block: ctx
            .material_with(scene, "block", 3.2, BLOCK)?
            .with_color_hex(0xe6eef6)
            .with_rim(0.0),
        formed: ctx
            .material_with(scene, "formed", 2.6, CAST)?
            .with_normal_scale(0.30)
            .with_rim(0.0),
        screed: ctx
            .material_with(scene, "screed", 3.0, CAST)?
            .with_color_hex(0x9c9a94)
            .with_normal_scale(0.28)
            .with_rim(0.0),
        glulam: ctx
            .material_with(scene, "glulam", 0.60, WOOD)?
            .with_color_hex(0xd8ccc0)
            .with_rim(0.0),
        boards: ctx
            .material_with(scene, "boards", 1.25, WOOD)?
            .with_color_hex(0xbfb4aa)
            .with_rim(0.0),
        sawn: ctx.material_with(scene, "sawn", 0.72, WOOD)?.with_rim(0.0),
        // Across the grain one repeat is two boards of 225 mm.
        plank: ctx
            .material_with(scene, "plank", 0.9, WOOD)?
            .with_uv_scale(0.5, 2.0)
            .with_rim(0.0),
        timber: ctx
            .material_with(scene, "sawn", 1.1, WOOD)?
            .with_color_hex(0xf2dcb8)
            .with_rim(0.0),
        ply: ctx
            .material_with(scene, "ply", 1.22, WOOD)?
            .with_normal_scale(0.22)
            .with_rim(0.0),
        rust: ctx
            .material(scene, "rust", 0.6)?
            .with_metallic(0.2)
            .with_rim(0.0),
        galv: stuff.metal(0xa9adae, 0.48).with_rim(0.0),
        card: ctx.material(scene, "card", 0.5)?.with_rim(0.0),
        cloth: ctx
            .material_with(scene, "sheet", 1.1, PLASTER)?
            .with_normal_scale(0.6)
            .with_rim(0.0)
            .with_double_sided(true),
        rock: ctx
            .material_with(scene, "rock", 2.1, CAST)?
            .with_normal_scale(0.8)
            .with_rim(0.0),
        fibre: ctx
            .material_with(
                scene,
                "grime",
                1.4,
                Surface::grain(Grain::Stone, 0.37, 0.12, 0.12),
            )?
            .with_normal_scale(0.35)
            .with_clearcoat(0.35, 0.25)
            .with_rim(0.0),
    })
}

/// What polished things see round them: the cold panes overhead, the warm lamps low down and
/// the orange roof between.
fn reflections() -> EnvironmentMap {
    const W: u32 = 96;
    const H: u32 = 48;
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for row in 0..H {
        let polar = (row as f32 + 0.5) / H as f32 * std::f32::consts::PI;
        for column in 0..W {
            let angle = ((column as f32 + 0.5) / W as f32 - 0.5) * std::f32::consts::TAU;
            let d = Vec3::new(
                angle.cos() * polar.sin(),
                polar.cos(),
                angle.sin() * polar.sin(),
            );
            let lamp = |way: Vec3| d.dot(way.normalize()).max(0.0).powf(60.0);
            let warm =
                2.2 * lamp(Vec3::new(0.8, -0.05, -0.5)) + 1.4 * lamp(Vec3::new(0.6, 0.0, 0.75));
            // One field of panes in the middle of the ceiling.
            let (px, pz) = (d.x / d.y.max(0.05), d.z / d.y.max(0.05));
            let pane = |v: f32, pitch: f32, share: f32| {
                let f = (v / pitch).rem_euclid(1.0);
                kit::smooth(0.0, 0.08, f) * kit::smooth(share + 0.08, share, f)
            };
            let sky = if d.y > 0.12 {
                3.2 * pane(px, 0.52, 0.86)
                    * pane(pz, 0.55, 0.74)
                    * kit::smooth(0.56, 0.48, px.abs())
                    * kit::smooth(1.14, 1.06, pz.abs())
            } else {
                0.0
            };
            let roof = 0.05 * kit::smooth(-0.05, 0.4, d.y);
            let floor = 0.07 * kit::smooth(0.1, -0.4, d.y);
            pixels.push([
                0.03 + floor + 1.6 * roof + 0.62 * sky + warm,
                0.034 + floor + 0.8 * roof + 0.95 * sky + 0.60 * warm,
                0.04 + floor + 0.4 * roof + 1.0 * sky + 0.25 * warm,
            ]);
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// Builds the hall.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x05080a);
    scene.fog = Some(Fog::new(0x8fa3a6, 16.0, 260.0));
    scene.set_environment(Some(
        EnvironmentConfig::new(reflections())
            .with_intensity(14.0)
            .with_skybox(false),
    ));
    scene.environment_intensity = 0.02;
    let stuff = Stuff::new(ctx, &mut scene);
    let mats = materials(ctx, &mut scene, &stuff)?;
    let skins = beast::skins(ctx, &mut scene, &stuff)?;
    let mut set = Set {
        ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        held: Vec::new(),
        tints: Tints::default(),
        baked: BakedLights::default(),
        animators: Vec::new(),
        mats,
        stuff,
    };
    shell::build(&mut set);
    roof::build(&mut set);
    roof::stubs(&mut set);
    let (way_in, way_out, exit) = slides::build(&mut set)?;
    deck::build(&mut set)?;
    let planks = boards::build(&mut set);
    clutter::build(&mut set);
    rock::build(&mut set);
    passage::bridge(&mut set);
    let wheel = pipes::build(&mut set);
    let way = lamps::build(&mut set)?;
    let floods = (1..set.scene.spot_lights().len()).collect();
    let site = site::build(&mut set)?;
    stock::build(&mut set)?;
    tins::build(&mut set);
    corner::build(&mut set)?;
    phases::build(&mut set)?;
    works::build(&mut set);
    let puddles = ground::build(&mut set)?;
    week::build(&mut set)?;
    let odd = odd::build(&mut set);
    let picture = |file: &str, set: &mut Set<'_, '_>| -> BuildResult<StandardMaterial> {
        let map = set.ctx.texture(&mut set.scene, file, TexKind::Color)?;
        Ok(StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.7)
            .with_rim(0.0)
            .with_albedo_map(map))
    };
    let signs = picture("signs.jpg", &mut set)?;
    let tins = picture("tins.webp", &mut set)?.with_roughness(0.40);
    let plates = picture("drawings.jpg", &mut set)?;
    let words = ground::layer(&mut set, "pipe.webp")?.with_roughness(0.6);
    let net = deck::netting(&mut set)?;
    let gate = passage::barrier(&mut set, net, signs);
    let green = then::materials(set.ctx, &mut set.scene, &skins)?;
    // The game keeps the player's torch, which it adds last, at the player's eye.
    let eye = set.scene.spot_lights().len();
    let loose = air::Shared::default();
    let beast = beast::Beast::new(&mut set.scene, &skins);
    let (swimmer, skeleton) = (beast.swimmer.clone(), beast.skeleton.clone());
    let stirs = beast.stirs();
    set.animators.push(boards::animate(planks, eye, stirs));
    set.animators
        .push(air::animate(beast, loose.clone(), eye, puddles));
    let afloat = then::Afloat::default();
    set.animators.push(then::drift(afloat.clone()));
    let rig = pipes::rig::Shared::default();
    set.animators.push(pipes::rig::animate(rig.clone()));
    let flow = water::Shared::default();
    set.animators.push(water::animate(flow.clone()));
    set.settle();
    let props = puzzle::Props {
        wheel,
        gate,
        site,
        mats,
        stuff: set.stuff,
        plates,
        signs,
        tins,
        foam: skins.foam,
        words,
        paper: plates.with_roughness(0.86).with_double_sided(true),
        green,
        loose,
        rig,
        flow,
        floods,
        way,
        odd,
        afloat,
        swimmer,
        skeleton,
    };

    let Set {
        scene,
        colliders,
        probe_lit,
        baked,
        mut animators,
        ..
    } = set;
    let arrival = route::arrival();
    let mut zone = Zone::new(scene, arrival, exit);
    zone.way_in = Some(way_in);
    zone.ways_out = vec![way_out];
    zone.colliders = colliders;
    zone.baked = baked;
    zone.animate = Some(Box::new(move |scene: &mut Scene, time: f32| {
        for animate in &mut animators {
            animate(scene, time);
        }
    }));
    let eye = Vec3::Y * 1.62;
    zone.shots = vec![
        Shot::new("hall", arrival.position + eye, Vec3::new(2.0, 2.9, -4.0)).with_fov(68.0),
        Shot::new(
            "on-deck",
            Vec3::new(-13.0, 4.72, 4.2),
            Vec3::new(-8.0, 4.6, -6.0),
        )
        .with_fov(66.0),
        Shot::new("site", Vec3::new(5.2, 1.62, 3.9), Vec3::new(8.0, 1.1, 10.0)).with_fov(66.0),
        Shot::new(
            "valve",
            Vec3::new(10.9, 1.62, -9.9),
            Vec3::new(11.6, 0.95, -11.5),
        )
        .with_fov(55.0),
        Shot::new("pool", Vec3::new(8.9, 1.62, 5.0), Vec3::new(15.0, 4.6, 6.2)).with_fov(60.0),
        Shot::new(
            "tools",
            Vec3::new(-3.7, 1.62, 10.6),
            Vec3::new(-1.1, 1.35, 8.8),
        )
        .with_fov(60.0),
        Shot::new(
            "sand",
            Vec3::new(9.2, 1.62, -8.6),
            Vec3::new(13.0, 0.6, -6.6),
        )
        .with_fov(64.0),
        Shot::new(
            "way-out",
            Vec3::new(-7.4, 1.62, -7.6),
            Vec3::new(-8.5, 1.15, -11.9),
        )
        .with_fov(66.0),
        Shot::new("roof", Vec3::new(-7.0, 1.6, 6.0), Vec3::new(3.0, 8.4, -2.0)).with_fov(70.0),
    ];
    zone.post = look::with_shafts(look::base().with_exposure(1.0), 0.036, 0.010);
    // Dust rather than mist: it shows the beams from the side and does not flare round a lamp.
    zone.post.light_shafts.anisotropy = 0.1;
    // Only under the skylights: the air round the work lamps is clear, and none of it hangs in the
    // tubes, where it would show that the ride changes rooms.
    zone.post.light_shafts.bounds = Some(([-WALL_X, -1.0, -WALL_Z], [6.0, 10.6, WALL_Z]));
    zone.post.bloom.intensity = 0.07;
    zone.post.lens_flare.intensity = 0.02;
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(14.0)
        .with_volume(Vec3::new(-14.6, 0.3, -11.6), Vec3::new(14.6, 8.6, 11.6));
    zone.bake.probe_lit = probe_lit;
    zone.script = route::tour(&exit);
    zone.puzzle = Some(Box::new(move |scene: &mut Scene| {
        puzzle::build(scene, &props)
    }));
    Ok(zone)
}
