//! What the rooms of the last lap start as: a bare floor under an open sky, with a frame round every
//! way in and out of it, so that the whole lap can be played before any of them is built. A room that
//! is built gets rid of it, and the last of them of this file.

use relic::core::torus_mesh;
use relic::prelude::*;

use crate::assets::uv::box_m;
use crate::interact::film::{FilmSet, Machine, run_by};
use crate::interact::spec::Gameplay;
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Collider, Door, Exit, Pose, Shot, Zone, blank_scene,
    yaw_forward, yaw_towards,
};

/// Height of the middle of a mouth above the floor, and half the width of the hole it stands in.
const MOUTH: f32 = 1.12;
const HOLE: f32 = 0.86;
/// How far a frame reaches beyond its hole, and how thick it is.
const FRAME: (f32, f32) = (0.62, 0.36);
/// Half the size of the floor, in metres.
pub(super) const HALF: Vec2 = Vec2::new(9.0, 8.0);

/// Half a hole's width, and its lower and upper edge.
type Hole = (f32, f32, f32);

/// A bare room under construction.
pub(super) struct Platform {
    scene: Scene,
    colliders: Vec<Collider>,
    stone: StandardMaterial,
    exits: Vec<Exit>,
}

impl Platform {
    /// A floor of `tint`ed concrete under a sky of colour `sky`, with a light on it.
    pub fn new(ctx: &mut BuildCtx<'_>, sky: u32, tint: u32) -> BuildResult<Self> {
        let size = Vec3::new(HALF.x * 2.0, 0.5, HALF.y * 2.0);
        Self::over(ctx, sky, tint, &[(Vec3::NEG_Y * 0.25, size)])
    }

    /// The same with a floor of blocks of its own, each given by its middle and its size.
    pub fn over(
        ctx: &mut BuildCtx<'_>,
        sky: u32,
        tint: u32,
        floor: &[(Vec3, Vec3)],
    ) -> BuildResult<Self> {
        let mut scene = blank_scene(sky);
        scene.ambient_light = AmbientLight::new(sky, 0.55);
        scene.directional_light = DirectionalLight::new(Vec3::new(0.35, 0.8, 0.5).normalize(), 2.6)
            .with_cast_shadow(true);
        // The concrete of the Landing Hall does for now.
        let mut borrowed = BuildCtx {
            assets: ctx.assets,
            dir: "hall",
        };
        let stone = borrowed
            .material(&mut scene, "slab", 2.4)?
            .with_color_hex(tint)
            .with_rim(0.0);
        let mut room = Self {
            scene,
            colliders: Vec::new(),
            stone,
            exits: Vec::new(),
        };
        for (centre, size) in floor {
            room.block(*centre, *size, 0.0);
        }
        // Nobody falls off: there is nothing to be seen of what holds them.
        for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let out = side * (Vec3::new(HALF.x, 0.0, HALF.y) + Vec3::splat(0.1));
            let along = Vec3::new(side.z, 0.0, side.x).abs() * 24.0;
            let size = side.abs() * 0.2 + along + Vec3::Y * 6.0;
            room.colliders
                .push(Collider::cuboid(out + Vec3::Y * 3.0, size));
        }
        Ok(room)
    }

    /// A block of concrete nobody walks through.
    fn block(&mut self, centre: Vec3, size: Vec3, yaw: f32) {
        self.scene.add(
            Mesh::new(Geometry::custom(box_m(size)), self.stone)
                .with_name("platform")
                .with_position(centre)
                .with_rotation(Quat::from_rotation_y(yaw)),
        );
        self.colliders.push(Collider::cuboid_yaw(centre, size, yaw));
    }

    /// A frame round a hole in a plane at `at` on the floor, walked or slid through along `ahead`.
    fn frame(&mut self, at: Vec3, ahead: Vec3, (half, low, high): Hole) {
        let yaw = yaw_towards(Vec3::ZERO, ahead);
        let right = ahead.cross(Vec3::Y);
        let (wide, thick) = FRAME;
        let top = high + wide;
        for side in [-1.0, 1.0] {
            let post = at + right * side * (half + wide * 0.5) + Vec3::Y * top * 0.5;
            self.block(post, Vec3::new(wide, top, thick), yaw);
        }
        let lintel = at + Vec3::Y * (high + wide * 0.5);
        self.block(lintel, Vec3::new(half * 2.0, wide, thick), yaw);
        if low > 0.0 {
            let step = at + Vec3::Y * low * 0.5;
            self.block(step, Vec3::new(half * 2.0, low, thick), yaw);
        }
    }

    /// The open end of a slide over `at` on the floor. The tube goes on along `ahead`, or comes from
    /// there; `out` is the way out of the frame into the room.
    fn collar(&mut self, at: Vec3, ahead: Vec3, out: Vec3) {
        let hole = (HOLE, MOUTH - HOLE, MOUTH + HOLE);
        self.frame(at - out * FRAME.1 * 0.5, ahead, hole);
        let ring = Mesh::new(
            Geometry::custom(torus_mesh(0.93, 0.1, 12, 48)),
            self.stone.with_color_hex(0xd8cdb8),
        );
        self.scene.add(
            ring.with_name("platform-ring")
                .with_position(at + Vec3::Y * MOUTH)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, ahead)),
        );
    }

    /// A way out over `at` on the floor, along `ahead`. All of them are the same mouth.
    pub fn way_out(&mut self, at: Vec3, ahead: Vec3) {
        self.collar(at, ahead, -ahead);
        self.exits
            .push(Exit::new(at + Vec3::Y * MOUTH, ahead, at.y));
    }

    /// The way in of somebody who comes to stand at `arrival`: the tube the game lays there by itself.
    pub fn way_in(&mut self, arrival: Pose) {
        let ahead = yaw_forward(arrival.yaw);
        let at = arrival.position - ahead * 1.2;
        let hole = (HOLE, 1.0 - HOLE, 1.0 + HOLE);
        self.frame(at - ahead * FRAME.1 * 0.5, ahead, hole);
    }

    /// The frame of `door`.
    pub fn door(&mut self, door: &Door) {
        let hole = (door.size.x * 0.5, 0.0, door.size.y);
        // Behind the leaf that is hung there.
        self.frame(door.sill - door.through * 0.3, door.through, hole);
    }

    /// Something to be found there: a small post at `at`.
    pub fn post(&mut self, at: Vec3) {
        self.block(at + Vec3::Y * 0.5, Vec3::new(0.3, 1.0, 0.3), 0.0);
    }

    /// The room, called `name`, where one arrives at `arrival`, with `machine` for what goes on in it.
    pub fn finish<M>(self, name: &'static str, arrival: Pose, machine: &Shared<M>) -> Zone
    where
        M: Machine + Send + Sync + 'static,
    {
        let Self {
            scene,
            colliders,
            exits,
            ..
        } = self;
        // `Zone::new` wants one; a room without any has none.
        let first = Exit::new(Vec3::Y * MOUTH, Vec3::NEG_Z, 0.0);
        let mut zone = Zone::new(scene, arrival, first);
        zone.exits = exits;
        zone.colliders = colliders;
        zone.bake = BakeSpec::disabled();
        let eye = Vec3::Y * 1.62;
        zone.shots = vec![Shot::new(
            "arrival",
            arrival.position + eye,
            arrival.position + eye + yaw_forward(arrival.yaw) * 5.0,
        )];
        let machine = machine.clone();
        zone.puzzle = Some(Box::new(move |_: &mut Scene| Gameplay {
            display_name: name,
            film: Some(FilmSet {
                machine: Some(run_by(&machine)),
                apart: true,
                stays_grey: true,
                ..FilmSet::default()
            }),
            bounds: Some((
                Vec3::new(-HALF.x - 1.0, -4.0, -HALF.y - 1.0),
                Vec3::new(HALF.x + 1.0, 20.0, HALF.y + 1.0),
            )),
            ..Gameplay::default()
        }));
        zone
    }
}

/// Straight to `exit`, with a look at it on the way.
pub(super) fn walk_to(exit: &Exit) -> Vec<Step> {
    vec![
        Step::Wait(0.5),
        Step::Shot("arrival"),
        Step::LookAt(exit.mouth),
        Step::WalkTo(exit.trigger_center - exit.direction * 2.0),
        Step::LookAt(exit.mouth),
        Step::Shot("way-out"),
        Step::WalkTo(exit.trigger_center),
    ]
}
