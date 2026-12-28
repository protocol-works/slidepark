//! The zone contract: everything a building hands to the shared game, renderer and baker.
//!
//! A zone is one building. It owns one file, `src/zones/<name>.rs`, and one asset directory,
//! `assets/<name>/`. Its `build` function returns a [`Zone`]: a `relic` [`Scene`] plus the
//! gameplay and look data in this module. See `src/zones/README.md` for a worked example.

#![allow(
    dead_code,
    reason = "a toolkit for the zone and link files; not every helper is used yet"
)]

use std::error::Error;
use std::sync::Arc;

use relic::prelude::*;

use crate::assets::Assets;
use crate::route::Clue;
use crate::script::Step;

/// Error type of every build function.
pub type BuildError = Box<dyn Error>;
/// Result of every build function.
pub type BuildResult<T> = Result<T, BuildError>;

/// What a build function may use besides the engine.
pub struct BuildCtx<'a> {
    /// Texture loader and material helpers, shared by all zones (textures are cached).
    pub assets: &'a mut Assets,
    /// The zone's or link's own asset directory name: textures named `"tile"` resolve to
    /// `assets/<dir>/tile_*.{jpg,png,webp}`.
    pub dir: &'static str,
}

/// One entry of the zone registry in `src/zones/mod.rs`.
#[derive(Clone, Copy)]
pub struct ZoneDef {
    /// Short lowercase name: the file stem, the asset directory and the `--zone` argument.
    pub name: &'static str,
    /// Builds the zone. Called once at start-up; may load files.
    pub build: fn(&mut BuildCtx<'_>) -> BuildResult<Zone>,
}

/// Where the player stands and which way they face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Position of the player's feet.
    pub position: Vec3,
    /// Heading in radians: `0` looks down `-Z`, positive turns left (towards `-X`).
    pub yaw: f32,
}

impl Pose {
    /// A pose at `position` with heading `yaw`.
    pub const fn new(position: Vec3, yaw: f32) -> Self {
        Self { position, yaw }
    }

    /// A pose at `position` facing the point `target` (heights are ignored).
    pub fn facing(position: Vec3, target: Vec3) -> Self {
        Self::new(position, yaw_towards(position, target))
    }
}

/// The heading that looks from `from` towards `to`.
pub fn yaw_towards(from: Vec3, to: Vec3) -> f32 {
    let d = to - from;
    (-d.x).atan2(-d.z)
}

/// The horizontal unit vector a heading looks along.
pub fn yaw_forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// A named still camera, rendered by `--shots` and used to review a zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// File-name-safe name; the image is written as `<zone>-<name>.png`.
    pub name: &'static str,
    /// Camera position.
    pub eye: Vec3,
    /// Point the camera looks at.
    pub target: Vec3,
    /// Vertical field of view in degrees (the player camera uses 62).
    pub fov_y_deg: f32,
}

impl Shot {
    /// A shot with the player camera's field of view.
    pub const fn new(name: &'static str, eye: Vec3, target: Vec3) -> Self {
        Self {
            name,
            eye,
            target,
            fov_y_deg: 62.0,
        }
    }

    /// Sets the vertical field of view in degrees.
    pub const fn with_fov(mut self, fov_y_deg: f32) -> Self {
        self.fov_y_deg = fov_y_deg;
        self
    }
}

/// The mouth of the slide that leaves a zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exit {
    /// Centre of the tube opening. The camera glides here when the ride starts.
    pub mouth: Vec3,
    /// Unit direction the tube leaves along, pointing into the tube.
    pub direction: Vec3,
    /// Centre of the box the player walks into to start the ride (their feet are tested).
    pub trigger_center: Vec3,
    /// Half extents of that box.
    pub trigger_half: Vec3,
    /// Pressing E within this distance of [`Self::mouth`] also starts the ride.
    pub interact_radius: f32,
}

impl Exit {
    /// An exit at `mouth` leaving along `direction`, with a trigger box in front of it at floor
    /// height `floor_y`.
    pub fn new(mouth: Vec3, direction: Vec3, floor_y: f32) -> Self {
        let direction = direction.normalize_or(Vec3::NEG_Z);
        let flat = Vec3::new(direction.x, 0.0, direction.z).normalize_or(Vec3::NEG_Z);
        let front = mouth - flat * 0.7;
        Self {
            mouth,
            direction,
            trigger_center: Vec3::new(front.x, floor_y + 1.0, front.z),
            trigger_half: Vec3::new(0.8, 1.2, 0.8),
            interact_radius: 3.0,
        }
    }

    /// Whether a player whose feet are at `feet` is inside the trigger box.
    pub fn triggered_by(&self, feet: Vec3) -> bool {
        let d = (feet - self.trigger_center).abs();
        d.x <= self.trigger_half.x && d.y <= self.trigger_half.y && d.z <= self.trigger_half.z
    }
}

/// A length of slide tube that the zone models itself: the bore behind [`Exit::mouth`], or the
/// tube a ride arrives in. The game lines it and carries the rider along it, so that walking up
/// to a slide, riding it and arriving in the next room is one unbroken movement.
///
/// Beyond the modelled length the game adds a hidden bend of its own, in which the scene is
/// changed for the next one. Anything of the zone's that stands inside the tube (an end cap, a
/// wall the modelled tube only pretends to pass through) is hidden while the rider is in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Chute {
    /// Centreline in ride order, in the zone's coordinates: a chute that leaves starts at the
    /// mouth, a chute that arrives ends at its open lip. At least two points.
    pub path: Vec<Vec3>,
    /// Inner radius of the modelled tube in metres.
    pub radius: f32,
    /// Bend of the hidden length beyond the set in radians: positive turns to the rider's
    /// right. Point it away from the room and from anything that shows through a window.
    pub turn: f32,
    /// Whether someone on the way in sees nothing of the room but through the lip. What does not
    /// show there is then left out of the picture until the rider is at the end of the tube.
    pub closed: bool,
}

impl Chute {
    /// A chute along `path` with the slides' usual bore and a hidden bend to the right.
    pub fn new(path: Vec<Vec3>) -> Self {
        Self {
            path,
            radius: 0.85,
            turn: 2.0,
            closed: false,
        }
    }

    /// Sets the inner radius of the modelled tube.
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Says that the tube has no window or gap: see [`Self::closed`].
    pub fn without_windows(mut self) -> Self {
        self.closed = true;
        self
    }

    /// Sets the hidden bend: positive turns to the rider's right.
    pub fn with_turn(mut self, turn: f32) -> Self {
        self.turn = turn;
        self
    }
}

/// A door a ride starts or ends behind (the tram). The game hangs a sliding leaf in it; the
/// scene is changed while the closed leaf fills the view, and the leaf then slides open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    /// Middle of the threshold, at floor height.
    pub sill: Vec3,
    /// Unit horizontal direction of travel through the door.
    pub through: Vec3,
    /// Clear width and height of the opening in metres.
    pub size: Vec2,
}

impl Door {
    /// A door at `sill` walked through along `through`, 0.92 m wide and 2.05 m high.
    pub fn new(sill: Vec3, through: Vec3) -> Self {
        Self {
            sill,
            through: Vec3::new(through.x, 0.0, through.z).normalize_or(Vec3::NEG_Z),
            size: Vec2::new(0.92, 2.05),
        }
    }
}

/// An opening a ride goes through in the open: no tube, no lining, no door. In the room it leaves one sees
/// the ride itself through it ([`crate::portal::hole::Hole`]), standing where the ride begins, and the scenes
/// are exchanged in its plane. In the room it arrives in there is nothing at all to be seen of it: there the
/// ride's last metres and the room have to look the same.
///
/// The ride has to be one that begins or ends in the open ([`crate::links::Bore::open`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    /// Where the rail goes through the plane of the opening. The rider's eye is a hand's width higher.
    pub middle: Vec3,
    /// Unit horizontal direction of travel through it, square to its plane.
    pub through: Vec3,
    /// How far the opening reaches from its middle, for what is seen through it.
    pub radius: f32,
    /// How many metres of the ride lie in this room, straight on: before the plane where the ride leaves,
    /// beyond it where it arrives.
    pub within: f32,
}

impl Gap {
    /// An opening at `middle`, gone through along `through`, as wide as a slide and with a pace of the ride
    /// on this side.
    pub fn new(middle: Vec3, through: Vec3) -> Self {
        Self {
            middle,
            through: Vec3::new(through.x, 0.0, through.z).normalize_or(Vec3::NEG_Z),
            radius: 0.85,
            within: 0.6,
        }
    }

    /// Sets how far it reaches from its middle.
    pub fn with_radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Sets how much of the ride lies in the room.
    pub fn with_within(mut self, metres: f32) -> Self {
        self.within = metres;
        self
    }
}

/// How a ride joins a zone.
#[derive(Clone, Debug, PartialEq)]
pub enum Gate {
    /// Through a length of slide tube.
    Chute(Chute),
    /// Through a door.
    Door(Door),
    /// Through an opening, in the open.
    Open(Gap),
}

/// A static shape the player cannot walk through. Floors are colliders too.
#[derive(Clone, Debug)]
pub enum Collider {
    /// An oriented box.
    Box {
        /// World-space centre.
        center: Vec3,
        /// Half extents along the box's own axes.
        half_extents: Vec3,
        /// World-space orientation.
        rotation: Quat,
    },
    /// A triangle mesh, for anything that is not a box (round walls, ramps, props).
    Mesh {
        /// The triangles, in the mesh's local space.
        mesh: Arc<MeshData>,
        /// World-space position of the local origin.
        position: Vec3,
        /// World-space orientation.
        rotation: Quat,
        /// Local scale.
        scale: Vec3,
    },
}

impl Collider {
    /// An axis-aligned box from its centre and full size.
    pub fn cuboid(center: Vec3, size: Vec3) -> Self {
        Self::Box {
            center,
            half_extents: size * 0.5,
            rotation: Quat::IDENTITY,
        }
    }

    /// An axis-aligned box from two opposite corners.
    pub fn aabb(min: Vec3, max: Vec3) -> Self {
        Self::cuboid((min + max) * 0.5, (max - min).abs())
    }

    /// A box turned about the vertical axis by `yaw`.
    pub fn cuboid_yaw(center: Vec3, size: Vec3, yaw: f32) -> Self {
        Self::Box {
            center,
            half_extents: size * 0.5,
            rotation: Quat::from_rotation_y(yaw),
        }
    }

    /// A slab of floor: `size_x` by `size_z` metres with its top surface at `top_y`, centred on
    /// `(center_x, center_z)`.
    pub fn floor(center_x: f32, center_z: f32, size_x: f32, size_z: f32, top_y: f32) -> Self {
        Self::cuboid(
            Vec3::new(center_x, top_y - 0.25, center_z),
            Vec3::new(size_x, 0.5, size_z),
        )
    }

    /// An upright cylinder (column, tank, tree trunk) with its base centre at `base`.
    pub fn cylinder(base: Vec3, radius: f32, height: f32) -> Self {
        Self::Mesh {
            mesh: Arc::new(CylinderGeometry::new(radius, radius, height, 16).to_mesh_data()),
            position: base + Vec3::Y * (height * 0.5),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    /// The collider that matches a mesh already in `scene`: a box for box geometry, the mesh's
    /// own triangles for anything else. Returns `None` when `node` is not a mesh.
    ///
    /// Call it right after `scene.add(...)`, before baking replaces geometry (the game does the
    /// baking after `build` returns, so inside `build` this is always safe).
    pub fn for_node(scene: &Scene, node: NodeId) -> Option<Self> {
        let entry = scene.meshes().iter().find(|m| m.node == node)?;
        let (scale, rotation, position) = scene.world_matrix(node).to_scale_rotation_translation();
        Some(match &entry.geometry {
            Geometry::Box(size) => Self::Box {
                center: position,
                half_extents: *size * scale * 0.5,
                rotation,
            },
            Geometry::Custom(mesh) => Self::Mesh {
                mesh: Arc::clone(mesh),
                position,
                rotation,
                scale,
            },
            other => Self::Mesh {
                mesh: Arc::new(other.to_mesh_data()),
                position,
                rotation,
                scale,
            },
        })
    }
}

/// Lights that exist only in the bake: they light the lightmaps and probes with soft traced
/// shadows and cost nothing at runtime, but give no specular highlight and light nothing that
/// moves except through the irradiance volume.
///
/// Lights added to the [`Scene`] itself stay live at runtime (highlights, shadow maps, light
/// shafts, the flashlight competing with them); only their bounced light is baked.
#[derive(Clone, Debug, Default)]
pub struct BakedLights {
    /// Baked-only point lights.
    pub points: Vec<PointLight>,
    /// Baked-only spot lights.
    pub spots: Vec<SpotLight>,
    /// Baked-only rectangular area lights (windows, light boxes, skylights).
    pub rects: Vec<RectAreaLight>,
    /// Baked-only directional lights.
    pub directionals: Vec<DirectionalLight>,
}

impl BakedLights {
    /// Whether there is nothing to bake from this set.
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
            && self.spots.is_empty()
            && self.rects.is_empty()
            && self.directionals.is_empty()
    }

    /// Adds every light of the set to `scene` as a runtime light.
    pub fn add_to(&self, scene: &mut Scene) {
        for light in &self.points {
            scene.add_point_light(*light);
        }
        for light in &self.spots {
            scene.add_spot_light(*light);
        }
        for light in &self.rects {
            scene.add_rect_area_light(*light);
        }
        for light in &self.directionals {
            scene.add_directional_light(*light);
        }
    }
}

/// How a zone wants its light baked. See `src/bake.rs` for what the baker can and cannot do.
#[derive(Clone, Debug)]
pub struct BakeSpec {
    /// `false` skips baking for this scene entirely.
    pub enabled: bool,
    /// Lightmap texels per metre at `--bake final` (draft uses a fraction). 12 to 24 is typical.
    pub texels_per_unit: f32,
    /// Corners of the box the irradiance volume covers, or `None` for no volume. Keep the box
    /// inside the room: a probe inside a wall is dark.
    pub volume: Option<(Vec3, Vec3)>,
    /// Probe spacing of the volume in metres at `--bake final`.
    pub probe_spacing: f32,
    /// Meshes that get no lightmap and are lit by the irradiance volume instead: anything that
    /// moves, and small or thin props that would waste atlas space. They still block baked
    /// light unless their `cast_shadow` is off.
    pub probe_lit: Vec<NodeId>,
    /// Whether the scene's fog is tinted by the irradiance volume, so fog in a dark corner is
    /// dark (default `true`). The fog colour is then the colour it has in full light.
    pub fog_takes_probe_light: bool,
    /// Sets the lamps of 1936 that never move as they are when the player comes in, and puts out
    /// all others, for a second bake (see `src/bake/film.rs`). Returns how much of today's baked light
    /// the room leaves on then. A room where a puzzle puts lamps out has one more for the rest of
    /// them, a room without that year has none.
    pub film_lamps: &'static [fn(&mut Scene) -> f32],
    /// Where things stand in front of the volume, beyond its smallest `Z`, that those lamps shine on.
    /// Out there everything has the light of one place, this one.
    pub film_beyond: Option<Vec3>,
    /// Finds what stands still on something small that the game puts up in 1936, to be baked by
    /// itself and finer than the room (see `src/bake/model.rs`).
    pub film_model: Option<fn(&Scene) -> FilmModel>,
}

/// Something small that gets the light of 1936 by itself.
#[derive(Clone, Debug, Default)]
pub struct FilmModel {
    /// What of it wears the light, and throws shadows on the rest.
    pub wears: Vec<NodeId>,
    /// Instanced meshes that only throw shadows.
    pub stands: Vec<NodeId>,
    /// How many times as fine as the room it is baked.
    pub fine: f32,
    /// The mesh of those that has the paint for deep shadow, and the corners of that paint on its
    /// sheet.
    pub painted: Option<(NodeId, [Vec2; 2])>,
}

impl Default for BakeSpec {
    fn default() -> Self {
        Self {
            enabled: true,
            texels_per_unit: 16.0,
            volume: None,
            probe_spacing: 1.25,
            probe_lit: Vec::new(),
            fog_takes_probe_light: true,
            film_lamps: &[],
            film_beyond: None,
            film_model: None,
        }
    }
}

impl BakeSpec {
    /// A spec that bakes nothing (outdoor link scenes lit by the sun and sky).
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }

    /// Sets the box covered by the irradiance volume.
    pub fn with_volume(mut self, min: Vec3, max: Vec3) -> Self {
        self.volume = Some((min.min(max), min.max(max)));
        self
    }

    /// Sets the lightmap density at `--bake final`.
    pub fn with_texels_per_unit(mut self, texels_per_unit: f32) -> Self {
        self.texels_per_unit = texels_per_unit;
        self
    }
}

/// What a script for a later lap has to know.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visit {
    /// What the Landing Hall shows.
    pub clue: Option<Clue>,
    /// Reels of the film brought back so far.
    pub reels: u8,
    /// Constellations lit so far, on the last lap.
    pub lit: Option<u8>,
    /// The way out to take.
    pub take: usize,
}

/// Per-frame hook for things that move (water, flickering lamps, swinging doors).
///
/// Called once per rendered frame with the scene and the game time in seconds. It must not
/// allocate per frame or touch files, and it must depend on the time only, so the scripted
/// playthrough stays reproducible.
pub type Animator = Box<dyn FnMut(&mut Scene, f32) + Send>;

/// One building, as returned by its `build` function.
pub struct Zone {
    /// The zone's own scene. Runtime lights live here; baked-only lights go in [`Self::baked`].
    pub scene: Scene,
    /// Everything solid, floors included.
    pub colliders: Vec<Collider>,
    /// Where the player starts when the game or `--zone` begins here.
    pub spawn: Pose,
    /// Where the player lands when a ride ends in this zone.
    pub arrival: Pose,
    /// The slide mouths that leave this zone. Most zones have one; [`crate::route`] says where
    /// each leads.
    pub exits: Vec<Exit>,
    /// How the ride that leaves by each of [`Self::exits`] joins the zone: the bore behind the
    /// mouth, or the tram's door. One that is missing is derived from its exit: a straight bore
    /// along the exit direction.
    pub ways_out: Vec<Gate>,
    /// How the ride that arrives joins the zone: the tube it comes down, or a door.
    /// `None` derives it from [`Self::arrival`]: a short tube that ends just behind it.
    pub way_in: Option<Gate>,
    /// A second way in, for a zone that is reached by the slides of [`Self::way_in`] and by the tram as
    /// well: its door.
    pub door_in: Option<Door>,
    /// Named review cameras for `--shots`.
    pub shots: Vec<Shot>,
    /// Post-processing for this zone. Start from [`crate::look::base`].
    pub post: PostProcessConfig,
    /// How much further the goggles' camera is turned up here: more than `1.0` in a dark room.
    pub then_gain: f32,
    /// How hard the film of 1936 is: the contrast of its grey, `1.0` for none. A bright room takes a
    /// lot of it, in a dark one everybody in the shade would be lost.
    pub film_contrast: f32,
    /// Lights that exist only in the bake.
    pub baked: BakedLights,
    /// Bake settings.
    pub bake: BakeSpec,
    /// The scripted walk through this zone for `--playthrough`: from [`Self::arrival`] (or
    /// [`Self::spawn`] for the first zone) to the exit trigger, with `Step::Shot` marks.
    pub script: Vec<Step>,
    /// The scripted walk of a visit on the second lap, in place of the puzzle's solution and
    /// [`Self::script`], for a zone that is different then.
    pub revisit: Option<fn(&Visit) -> Vec<Step>>,
    /// Doorways that show another room, which [`crate::world`] puts behind them.
    pub portals: Vec<crate::portal::Portal>,
    /// Openings that show the ride behind them ([`Gate::Open`]): the game puts it there and films it.
    pub holes: Vec<crate::portal::hole::Hole>,
    /// Optional per-frame animation hook.
    pub animate: Option<Animator>,
    /// Builds the zone's interactive things once its light is baked (see `src/interact.rs`).
    pub puzzle: Option<crate::interact::PuzzleBuilder>,
    /// The interactive things themselves, filled in by `crate::interact::install`.
    pub gameplay: crate::interact::Gameplay,
}

impl Zone {
    /// A zone with the shared default look, no colliders, shots or script, and baking on.
    pub fn new(scene: Scene, spawn: Pose, exit: Exit) -> Self {
        Self {
            scene,
            colliders: Vec::new(),
            spawn,
            arrival: spawn,
            exits: vec![exit],
            ways_out: Vec::new(),
            way_in: None,
            door_in: None,
            shots: Vec::new(),
            post: crate::look::base(),
            then_gain: 1.0,
            film_contrast: crate::look::FILM_CONTRAST,
            baked: BakedLights::default(),
            bake: BakeSpec::default(),
            script: Vec::new(),
            revisit: None,
            portals: Vec::new(),
            holes: Vec::new(),
            animate: None,
            puzzle: None,
            gameplay: crate::interact::Gameplay::default(),
        }
    }
}

/// An empty scene with the engine's stylised defaults switched off: no studio key light, no
/// ambient light, no fake studio reflections and no bevel highlight on boxes. Start every zone
/// and link from this, then add exactly the light you mean.
pub fn blank_scene(background_srgb: u32) -> Scene {
    let mut scene = Scene::new()
        .with_background(background_srgb)
        .with_box_bevel(0.0);
    scene.ambient_light.intensity = 0.0;
    scene.directional_light.intensity = 0.0;
    scene.directional_light.cast_shadow = false;
    scene.environment_intensity = 0.0;
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yaw_zero_looks_down_negative_z() {
        assert!((yaw_forward(0.0) - Vec3::NEG_Z).length() < 1e-6);
        let yaw = yaw_towards(Vec3::ZERO, Vec3::new(-3.0, 0.0, 0.0));
        assert!((yaw_forward(yaw) - Vec3::NEG_X).length() < 1e-5);
    }

    #[test]
    fn exit_trigger_sits_in_front_of_the_mouth() {
        let exit = Exit::new(Vec3::new(0.0, 1.4, -5.0), Vec3::NEG_Z, 0.0);
        assert!(exit.triggered_by(Vec3::new(0.0, 0.0, -4.3)));
        assert!(!exit.triggered_by(Vec3::new(0.0, 0.0, 0.0)));
    }
}
