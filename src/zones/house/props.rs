//! What the later visits bring: the hoist under the booth with a reel for it, the programme, the
//! door off the screen in both its sizes, and what is in the wall while there is none.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::rig::{DOOR, OPENING};
use super::state::House;
use super::visits::{LIFT, Pass, TRAY};
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::{STAGE_Y, reel};

/// Half the size of the programme and of the small door.
const LEAF: Vec3 = Vec3::new(0.105, 0.147, 0.006);
const SMALL: Vec3 = Vec3::new(0.125, 0.145, 0.014);
/// Where somebody in the first row holds the programme up.
const HELD: Vec3 = Vec3::new(-3.0, 1.62, -4.05);
/// Where the small door goes on the wall.
pub const HOOK: Vec3 = Vec3::new(DOOR.x + 0.05, 1.35, DOOR.z);

/// The lamp over the tray of the hoist.
pub const LAMP: Vec3 = Vec3::new(TRAY.x + 0.55, 3.85, 10.3);

/// What all of it is made of.
pub struct Looks {
    pub rust: StandardMaterial,
    pub brass: StandardMaterial,
    /// The printed faces of a reel.
    pub print: StandardMaterial,
    pub sun: StandardMaterial,
    pub programme: StandardMaterial,
    pub plaster: StandardMaterial,
    pub brick: StandardMaterial,
}

/// The nodes that move.
#[derive(Clone, Copy, Debug)]
pub struct Props {
    tray: NodeId,
    lamp: NodeId,
    leaves: [NodeId; 2],
    knobs: [NodeId; 2],
    wall: NodeId,
    bricks: NodeId,
    hat: [NodeId; 2],
}

/// Everything, sorted by when it is there.
pub struct Made {
    pub props: Props,
    /// The reel, the programme and the small door.
    pub items: [Item; 3],
    /// Nodes there are only in the film.
    pub film: Vec<NodeId>,
    /// Nodes there are only today.
    pub today: Vec<NodeId>,
}

fn origin() -> Pose3 {
    Pose3::new(Vec3::ZERO, Quat::IDENTITY)
}

/// One face of a leaf of the door: `side` is -1 for the left half as one looks at it along `-Z`.
fn half_of(face: &mut Parts, side: f32, size: Vec2, z: f32, out: f32) {
    let part = if side < 0.0 {
        [0.0, 0.0, 0.5, 1.0]
    } else {
        [0.5, 0.0, 1.0, 1.0]
    };
    face.card(
        Vec3::new(side * size.x * 0.5, 0.0, z),
        Vec3::X * (out * size.x),
        Vec3::Y * size.y,
        part,
    );
}

/// Builds all of it.
pub fn build(scene: &mut Scene, stuff: &Stuff, looks: &Looks) -> Made {
    let mut film = Vec::new();

    // --- The hoist: two rails up the back wall, a tray on cables, a lamp over it. ---
    let foot = Vec3::new(TRAY.x, 1.5, 10.66);
    let top = 2.5;
    let mut shaft = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let rail = foot + Vec3::X * (side * 0.31);
        shaft
            .rod(rail, rail + Vec3::Y * top, 0.022, 10)
            .rod(
                rail + Vec3::Z * 0.3,
                rail + Vec3::new(0.0, top, 0.3),
                0.022,
                10,
            )
            .turned(
                &[(0.001, 0.0), (0.05, 0.0), (0.05, 0.012), (0.024, 0.03)],
                16,
                rail,
                Quat::IDENTITY,
            );
    }
    for y in [0.05, 0.86, top - 0.05] {
        shaft.block(
            Vec3::new(0.68, 0.045, 0.045),
            0.008,
            foot + Vec3::new(0.0, y, 0.16),
            Quat::IDENTITY,
        );
    }
    shaft.spawn(scene, looks.rust, "hoist-rails", origin());
    let mut tray = Parts::new();
    tray.block(
        Vec3::new(0.54, 0.02, 0.46),
        0.006,
        Vec3::NEG_Y * 0.042,
        Quat::IDENTITY,
    );
    for (size, at) in [
        (Vec3::new(0.54, 0.05, 0.016), Vec3::new(0.0, -0.01, -0.222)),
        (Vec3::new(0.54, 0.05, 0.016), Vec3::new(0.0, -0.01, 0.222)),
        (Vec3::new(0.016, 0.05, 0.46), Vec3::new(-0.262, -0.01, 0.0)),
        (Vec3::new(0.016, 0.05, 0.46), Vec3::new(0.262, -0.01, 0.0)),
    ] {
        tray.block(size, 0.004, at, Quat::IDENTITY);
    }
    for side in [-1.0_f32, 1.0] {
        tray.rod(
            Vec3::new(side * 0.262, 0.0, 0.0),
            Vec3::new(side * 0.262, 3.3, 0.0),
            0.005,
            6,
        );
    }
    // The spindle that a reel sits on.
    tray.rod(Vec3::NEG_Y * 0.04, Vec3::Y * 0.05, 0.0085, 12);
    let tray = tray.spawn(
        scene,
        looks.brass,
        "hoist-tray",
        Pose3::new(TRAY, Quat::IDENTITY),
    );
    let lamp_at = LAMP + Vec3::Y * 0.02;
    let lean = Quat::from_rotation_arc(Vec3::NEG_Y, (TRAY - LAMP).normalize());
    let mut shade = Parts::new();
    shade.turned(
        &[
            (0.001, 0.12),
            (0.03, 0.12),
            (0.035, 0.07),
            (0.14, 0.0),
            (0.146, 0.0),
            (0.04, 0.085),
        ],
        28,
        lamp_at,
        lean,
    );
    let wall = lamp_at.with_z(11.0) + Vec3::Y * 0.12;
    shade.bent(
        &[wall, wall.with_z(10.5), lamp_at + lean * (Vec3::Y * 0.12)],
        0.012,
        8,
    );
    shade.spawn(scene, looks.brass, "hoist-shade", origin());
    let mut bulb = Parts::new();
    bulb.egg(
        Vec3::new(0.03, 0.036, 0.03),
        lamp_at + Vec3::Y * 0.02,
        Quat::IDENTITY,
    );
    let lamp = scene.add(
        Mesh::new(
            Geometry::custom(bulb.mesh()),
            StandardMaterial::emissive_hex(0xffd9a0, 0.0),
        )
        .with_name("hoist-lamp")
        .with_cast_shadow(false),
    );

    // --- The reel. ---
    let home = Pose3::new(
        Vec3::new(0.7, STAGE_Y + reel::THICK + 0.002, -8.1),
        Quat::from_rotation_y(0.4),
    );
    let reel = Item {
        name: "film reel",
        parts: reel::build(scene, stuff, looks.print, home),
        half: Vec3::new(reel::RADIUS, reel::THICK, reel::RADIUS),
        home,
        mass: 2.2,
        hold: Quat::from_rotation_x(1.05),
        nature: Nature::PLAIN,
    };

    // --- The programme, printed on both sides. ---
    let held = Pose3::new(HELD, Quat::IDENTITY);
    let mut sheets = Parts::new();
    sheets.block(
        LEAF * 2.0 - Vec3::splat(0.003),
        0.002,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut covers = Parts::new();
    for out in [1.0_f32, -1.0] {
        covers.card(
            Vec3::Z * (out * LEAF.z),
            Vec3::X * (out * LEAF.x * 2.0),
            Vec3::Y * (LEAF.y * 2.0),
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    let programme = Item {
        name: "programme",
        parts: vec![
            sheets.spawn(scene, stuff.matt(0xe4d9bd), "programme-sheets", held),
            covers.spawn(scene, looks.programme, "programme-cover", held),
        ],
        half: LEAF,
        home: held,
        mass: 0.2,
        hold: Quat::from_rotation_x(-0.12),
        nature: Nature::PLAIN,
    };

    // --- The door as one takes it off the screen. ---
    let small = Pose3::new(HOOK, Quat::from_rotation_y(FRAC_PI_2));
    let mut slab = Parts::new();
    slab.block(SMALL * 2.0, 0.004, Vec3::ZERO, Quat::IDENTITY);
    let mut faces = Parts::new();
    for out in [1.0_f32, -1.0] {
        for side in [-1.0_f32, 1.0] {
            let size = Vec2::new(SMALL.x - 0.008, SMALL.y * 2.0 - 0.016);
            half_of(&mut faces, side * out, size, out * (SMALL.z + 0.0008), out);
        }
    }
    let mut handles = Parts::new();
    for out in [1.0_f32, -1.0] {
        for side in [-1.0_f32, 1.0] {
            handles.egg(
                Vec3::new(0.0045, 0.0045, 0.006),
                Vec3::new(side * 0.012, -0.004, out * (SMALL.z + 0.005)),
                Quat::IDENTITY,
            );
        }
    }
    let doorlet = Item {
        name: "small door",
        parts: vec![
            slab.spawn(scene, looks.brass, "doorlet-frame", small),
            faces.spawn(scene, looks.sun, "doorlet", small),
            handles.spawn(scene, looks.brass, "doorlet-knobs", small),
        ],
        half: SMALL,
        home: small,
        mass: 0.6,
        hold: Quat::from_rotation_y(0.25),
        nature: Nature::PLAIN,
    };

    // --- The same door on the wall: two leaves about their hinges, and a knob on each. ---
    let (half, high) = OPENING;
    let leaves = [-1.0_f32, 1.0].map(|side| {
        // As one looks at the wall, along -X, +Z is to the left.
        let mut leaf = Parts::new();
        let middle = Vec3::new(0.0, 0.0, -side * half * 0.5);
        for (x, out) in [(0.02, 1.0_f32), (-0.02, -1.0)] {
            let part = if side > 0.0 {
                [0.0, 0.0, 0.5, 1.0]
            } else {
                [0.5, 0.0, 1.0, 1.0]
            };
            leaf.card(
                middle + Vec3::X * x,
                Vec3::NEG_Z * (out * half),
                Vec3::Y * high,
                part,
            );
        }
        leaf.spawn(scene, looks.sun, "sun-door", origin())
    });
    let knobs = [(); 2].map(|()| {
        let mut knob = Parts::new();
        knob.turned(
            &[
                (0.001, 0.0),
                (0.034, 0.0),
                (0.032, 0.008),
                (0.011, 0.012),
                (0.011, 0.034),
                (0.026, 0.044),
                (0.031, 0.058),
                (0.024, 0.071),
                (0.001, 0.075),
            ],
            24,
            Vec3::ZERO,
            Quat::from_rotation_z(-FRAC_PI_2),
        );
        knob.spawn(scene, looks.brass, "sun-knob", origin())
    });
    film.extend(leaves);
    film.extend(knobs);

    // --- What is in the wall otherwise: plaster then, and bricks today. ---
    let mut wall = Parts::new();
    wall.cuboid(
        Vec3::new(0.02, high + 0.02, half * 2.0 + 0.02),
        Vec3::new(DOOR.x - 0.075, high * 0.5, DOOR.z),
        Quat::IDENTITY,
    );
    let wall = wall.spawn(scene, looks.plaster, "blank-wall", origin());
    film.push(wall);
    let mut bricks = Parts::new();
    bricks.card(
        Vec3::new(DOOR.x - 0.05, high * 0.5, DOOR.z),
        Vec3::NEG_Z * (half * 2.0 + 0.02),
        Vec3::Y * (high + 0.02),
        [0.0, 0.0, half * 2.0, high],
    );
    let bricks = bricks.spawn(scene, looks.brick, "bricked-up", origin());

    // --- The hat that goes from glove to glove. ---
    let hat = crate::zones::guests::hat(scene, stuff, crate::zones::guests::Hat::Bowler, 0x6a2f3c);
    film.extend(hat);

    Made {
        props: Props {
            tray,
            lamp,
            leaves,
            knobs,
            wall,
            bricks,
            hat,
        },
        items: [reel, programme, doorlet],
        film,
        today: vec![bricks],
    }
}

/// Out of sight without being hidden: whether a node is visible belongs to the effects.
const GONE: Vec3 = Vec3::splat(1e-4);

impl Props {
    /// Puts everything where `house` has it.
    pub fn draw(&self, scene: &mut Scene, house: &House) {
        let mut put = |node: NodeId, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        let there = |yes: bool| if yes { Vec3::ONE } else { GONE };
        let tray = TRAY + Vec3::Y * (LIFT * house.feed.up());
        put(self.tray, tray, Quat::IDENTITY, Vec3::ONE);

        // The door grows out of the place it was hung in.
        let size = house.hang.size();
        let (half, high) = OPENING;
        let middle = Vec3::new(DOOR.x - 0.03, high * 0.5, DOOR.z);
        let middle = HOOK.lerp(middle, size.clamp(0.0, 1.0));
        let scale = if size > 0.0 {
            Vec3::splat(size.max(0.06))
        } else {
            GONE
        };
        let k = house.door * house.door * (3.0 - 2.0 * house.door);
        for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let swing = Quat::from_rotation_y(side * (1.72 * k + 0.012 * house.shake().abs()));
            let hinge = middle + Vec3::Z * (side * half * scale.x);
            put(self.leaves[index], hinge, swing, scale);
            let knob = Vec3::new(0.02, -0.03, -side * (half - 0.085));
            let turn = swing * Quat::from_rotation_x(house.shake() * 0.5);
            put(
                self.knobs[index],
                hinge + swing * (knob * scale),
                turn,
                scale,
            );
        }
        put(
            self.wall,
            Vec3::ZERO,
            Quat::IDENTITY,
            there(house.reels > 0 && size < 1.0),
        );
        put(
            self.bricks,
            Vec3::ZERO,
            Quat::IDENTITY,
            there(house.door <= 0.0),
        );
        let hat = Pass::hat(house.time);
        let tilt = Quat::from_euler(relic::glam::EulerRot::YXZ, house.time * 1.3, 0.2, 0.15);
        let passed = house.pass == Pass::Waiting && house.year == Year::Film;
        for node in self.hat {
            put(node, hat, tilt, there(passed));
        }
        let lit = 0.3 + house.hoist_light() * 0.5;
        if let Some(lamp) = scene.material_mut(self.lamp) {
            lamp.emissive = lit;
        }
    }
}

/// The look of a picture on something flat.
pub fn printed(picture: TextureId, roughness: f32) -> StandardMaterial {
    let mut look = plain(0xffffff, roughness, 0.0).with_albedo_map(picture);
    look.uv_scale = [1.0, 1.0];
    look
}
