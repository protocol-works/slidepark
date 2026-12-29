//! The bath itself: pool, deck, walls with their windows, and the glazed roof, all held by one
//! group that turns about the trough. It is laid out with the trough's centre as its `x` axis,
//! `y` towards its roof and `z` to the rider's right.

use relic::core::{Water, WaterSurface, WaveLayer};
use relic::prelude::*;

use super::super::to_cistern::stretch::{Stretch, empty, moved, patch, skin};
use super::film;
use super::shell::{Parts, bay, beam, end_wall, flat, pool, roof};
use crate::assets::{TexKind, detail::Surface, register};
use crate::links::meshkit::smooth;
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// Half the width of the bath and of its pool.
pub(super) const HALF: f32 = 4.7;
pub(super) const POOL: f32 = 3.2;
/// Heights of the water, the deck, where the roof starts to curve in, and the ceiling.
pub(super) const WATER: f32 = -2.2;
pub(super) const DECK: f32 = -1.95;
pub(super) const COVE: f32 = 0.6;
pub(super) const CEILING: f32 = 3.3;
/// Half the width of the glazing in the roof.
pub(super) const GLAZED: f32 = 1.35;
/// Distance between piers; there is a window between every two.
pub(super) const PITCH: f32 = 4.5;
/// How far in from the ends of the straight the end walls stand, and the holes in them.
pub(super) const ENDS: f32 = 0.9;
pub(super) const HOLE: f32 = 1.08;
/// Height of the dado over the deck.
pub(super) const DADO: f32 = 1.2;
/// What the far end is lost in.
pub(super) const AIR: u32 = 0x7fa9a2;

/// The turning room.
#[derive(Clone, Copy)]
pub(super) struct Bath {
    group: Group,
    /// The trough's centre where it starts, and the directions along it and to the right.
    pub(super) origin: Vec3,
    pub(super) along: Vec3,
    pub(super) right: Vec3,
    pub(super) length: f32,
}

impl Bath {
    pub(super) fn new(scene: &mut Scene, rail: &Rail, stretch: &Stretch) -> Self {
        let along = rail.position(stretch.to) - stretch.origin;
        Self {
            group: scene.add_group("bath", Transform::default()),
            origin: stretch.origin,
            along: along.normalize_or(stretch.along),
            right: stretch.along.cross(Vec3::Y),
            length: along.length(),
        }
    }

    /// From the bath's axes to the scene's, as it is built.
    pub(super) fn place(&self) -> Mat4 {
        Mat4::from_cols(
            self.along.extend(0.0),
            self.right.cross(self.along).extend(0.0),
            self.right.extend(0.0),
            self.origin.extend(1.0),
        )
    }

    fn spin(&self, turn: f32) -> Quat {
        Quat::from_axis_angle(self.along, turn)
    }

    /// Turns the whole bath by `turn` about the trough.
    pub(super) fn turn(&self, scene: &mut Scene, turn: f32) {
        if let Some(t) = scene.transform_mut(self.group) {
            t.rotation = self.spin(turn);
            t.position = self.origin - t.rotation * self.origin;
        }
    }

    /// The piers between the windows, from one end wall to the other.
    pub(super) fn piers(&self) -> impl Iterator<Item = f32> + use<> {
        let count = (self.length / PITCH) as u32;
        (0..=count).map(|k| k as f32 * PITCH)
    }

    /// Where the pool starts and ends.
    pub(super) fn pool(&self) -> (f32, f32) {
        (PITCH, self.length - PITCH)
    }

    /// The pool's floor at `x`.
    pub(super) fn bed(&self, x: f32) -> f32 {
        WATER - 1.0 - 1.5 * smooth(0.3, 0.62, x / self.length)
    }

    /// Adds `meshes`, built in the bath's own axes, to what turns.
    pub(super) fn put(
        &self,
        scene: &mut Scene,
        meshes: Vec<MeshData>,
        material: StandardMaterial,
        name: &str,
    ) {
        for mesh in meshes {
            let mesh = moved(&mesh, self.place());
            scene.add_mesh_to(
                self.group,
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }

    /// Adds `shape` once at each of `places`, held in memory only once: for what there are hundreds of.
    pub(super) fn put_copies(
        &self,
        scene: &mut Scene,
        shape: &Geometry,
        places: Vec<Mat4>,
        material: StandardMaterial,
        name: &str,
    ) {
        let places = places.into_iter().map(|place| self.place() * place);
        scene.add_instanced_mesh_to(
            self.group,
            InstancedMesh::from_matrices(shape.clone(), material, places)
                .with_name(name)
                .with_pickable(false)
                .with_cast_shadow(false),
        );
    }

    /// Adds `meshes` that have a shader of their own.
    pub(super) fn put_skin(
        &self,
        scene: &mut Scene,
        meshes: Vec<MeshData>,
        shader: &ShaderMaterial,
        name: &str,
    ) {
        for mesh in meshes {
            let mesh = moved(&mesh, self.place());
            scene.add_mesh_to(
                self.group,
                Mesh::from_shader(Geometry::custom(mesh), shader.clone())
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_pickable(false),
            );
        }
    }
}

/// Builds the bath and fills its pool.
pub(super) fn build(scene: &mut Scene, ctx: &mut BuildCtx<'_>, bath: &Bath) -> BuildResult<()> {
    let mut out = Parts::default();
    let piers: Vec<f32> = bath.piers().collect();
    for pair in piers.windows(2) {
        let span = (pair[0].max(ENDS), pair[1].min(bath.length - ENDS));
        for side in [-1.0, 1.0] {
            bay(&mut out, span, side);
        }
        roof(&mut out, span);
    }
    for x in &piers[1..piers.len() - 1] {
        beam(&mut out, *x);
    }
    // What is left over between the last pier and the end wall.
    if let Some(last) = piers.last()
        && bath.length - ENDS - last > 0.05
    {
        let span = (*last, bath.length - ENDS);
        roof(&mut out, span);
        for side in [-1.0_f32, 1.0] {
            let n = Vec3::NEG_Z * side;
            let at = |x: f32, y: f32| Vec3::new(x, y, side * HALF);
            let foot = DECK + DADO;
            for (batch, low, high) in [
                (&mut out.dado, DECK, foot),
                (&mut out.wall, foot, CEILING - COVE),
            ] {
                flat(
                    batch,
                    n,
                    |a, b| at(span.0 + (span.1 - span.0) * a, low + (high - low) * b),
                    |p| [p.x, -p.y],
                );
            }
        }
    }
    end_wall(&mut out, ENDS, 1.0);
    end_wall(&mut out, bath.length - ENDS, -1.0);
    pool(&mut out, bath);

    let mut made = |name: &str, tile: f32, relief: f32| {
        let surface = Surface::NONE.with_relief(relief);
        ctx.assets
            .material_with(scene, "deep-end", name, tile, surface)
    };
    let wall = made("wall", 2.4, 0.0019)?;
    let dado = made("dado", 1.2, 0.0026)?;
    let deck = made("deck", 1.6, 0.0)?.with_wetness(0.25);
    let tiles = made("pool", 1.2, 0.0)?;
    let trim = made("trim", 1.0, 0.0)?.with_uv_scale(1.0 / 1.2, 1.0 / 0.15);
    let navy = trim.with_color_hex(0x3d568f);
    let plaster = ctx
        .assets
        .material(scene, "hall", "paintwall", 2.4)?
        .with_normal_scale(0.5);
    let iron = ctx
        .assets
        .material(scene, "links", "tube_paint", 1.1)?
        .with_color_hex(0xf4f4ee);
    let mut map = |file: &str| -> BuildResult<TextureId> {
        let texture = ctx.assets.texture(file, TexKind::Color)?;
        Ok(register(scene, &texture))
    };
    let films = [
        film::damp(bath, map("deep-end/wall_albedo.jpg")?, 2.4, 1.15),
        film::damp(bath, map("deep-end/dado_albedo.jpg")?, 1.2, 1.5),
        film::damp(bath, map("deep-end/deck_albedo.jpg")?, 1.6, 0.35),
        film::damp(bath, map("hall/paintwall_albedo.jpg")?, 2.4, 1.0),
    ];
    for (batch, material, film, name) in [
        (out.wall, wall, Some(0), "outside-bath-wall"),
        (out.dado, dado, Some(1), "outside-bath-dado"),
        (out.deck, deck, Some(2), "outside-bath-deck"),
        (out.plaster, plaster, Some(3), "outside-bath-roof"),
        (out.pool, tiles, None, "outside-bath-pool"),
        (out.trim, trim, None, "outside-bath-trim"),
        (out.navy, navy, None, "outside-bath-navy"),
        (out.iron, iron, None, "outside-bath-iron"),
    ] {
        let meshes = batch.finish();
        if let Some(film) = film {
            let laid = meshes.iter().map(|m| skin(m, 0.003)).collect();
            bath.put_skin(scene, laid, &films[film], "outside-bath-damp");
        }
        bath.put(scene, meshes, material, name);
    }
    let pane = film::pane(bath, [0.82, 1.62, 1.55]);
    bath.put_skin(scene, out.glass.finish(), &pane, "outside-bath-glass");

    let mut slices = empty();
    const SLICE: f32 = 0.9;
    for k in 2..(bath.length / SLICE) as u32 - 1 {
        let x = k as f32 * SLICE;
        patch(&mut slices, (1, 1), |a, b| {
            let p = Vec3::new(x, CEILING - 5.4 * b, 3.6 * (2.0 * a - 1.0));
            (p, Vec3::NEG_X, [a, b])
        });
    }
    bath.put_skin(
        scene,
        vec![slices],
        &film::beam(bath, CEILING, GLAZED),
        "light-in-the-air",
    );

    let (from, to) = bath.pool();
    let surface = WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(0.8, 0.6), 2.1, 0.09).with_strength(0.9),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.5, 0.9), 0.85, 0.07).with_strength(0.65),
        )
        .with_distortion(0.2)
        .with_colors_hex(0xa6f0e2, 0x35a3a0)
        .with_clarity(2.6)
        .with_shore_softness(0.03)
        .with_reflectivity(0.08)
        .with_roughness(0.02)
        .with_planar_reflection(true)
        .with_resolution_scale(0.6)
        .with_max_draw_distance(40.0)
        .with_caustics(0.0)
        .with_shoreline_foam(0.0);
    let (_, rotation, at) = (bath.place()
        * Mat4::from_translation(Vec3::new((from + to) * 0.5, WATER, 0.0)))
    .to_scale_rotation_translation();
    scene.add_water_to(
        bath.group,
        Water::new(to - from, POOL * 2.0)
            .with_name("bath-water")
            .with_transform(Transform::from_translation(at).with_rotation(rotation))
            .with_surface(surface),
    );
    Ok(())
}

/// The light of the roof's glazing, of the two rows of windows and of the lamps, each where it
/// was before the bath turned, with its place among the scene's lights.
pub(super) struct Lights {
    panes: [(usize, Vec3, Quat); 3],
    lamps: Vec<(usize, Vec3)>,
}

impl Lights {
    /// Keeps the light with the glass it comes through.
    pub(super) fn turn(&self, scene: &mut Scene, bath: &Bath, turn: f32) {
        let spin = bath.spin(turn);
        let to = |at: Vec3| bath.origin + spin * (at - bath.origin);
        let panes = scene.rect_area_lights_mut();
        for (index, at, rotation) in &self.panes {
            if let Some(light) = panes.get_mut(*index) {
                light.position = to(*at);
                light.rotation = spin * *rotation;
            }
        }
        let lamps = scene.point_lights_mut();
        for (index, at) in &self.lamps {
            if let Some(light) = lamps.get_mut(*index) {
                light.position = to(*at);
            }
        }
    }
}

/// Lights the bath through its glass, and at `lamps`.
pub(super) fn light(scene: &mut Scene, bath: &Bath, lamps: &[Vec3]) -> Lights {
    let place = bath.place();
    let long = bath.length - 2.0 * ENDS;
    let middle = bath.length * 0.5;
    let mut panel = |at: Vec3, toward: Vec3, gain: f32, wide: f32| {
        let (p, aim) = (place.transform_point3(at), place.transform_vector3(toward));
        // Long along the bath, `wide` across, shining along its own `-Z`.
        let (x, z) = (bath.along, -aim);
        let axes = Mat4::from_cols(
            x.extend(0.0),
            z.cross(x).extend(0.0),
            z.extend(0.0),
            p.extend(1.0),
        );
        let (_, rotation, _) = axes.to_scale_rotation_translation();
        let mut light = RectAreaLight::new(p, 0xdcf7ee, gain, long, wide);
        light.rotation = rotation;
        (scene.add_rect_area_light(light), p, rotation)
    };
    let panes = [
        panel(
            Vec3::new(middle, CEILING, 0.0),
            Vec3::NEG_Y,
            3.3,
            2.0 * GLAZED,
        ),
        panel(Vec3::new(middle, 1.0, HALF), Vec3::NEG_Z, 0.8, 1.7),
        panel(Vec3::new(middle, 1.0, -HALF), Vec3::Z, 0.8, 1.7),
    ];
    let lamps = lamps
        .iter()
        .map(|at| {
            let p = place.transform_point3(*at);
            let light = PointLight::new(p, 0xffc98a, 1.5, 4.0);
            (scene.add_point_light(light), p)
        })
        .collect();
    Lights { panes, lamps }
}
