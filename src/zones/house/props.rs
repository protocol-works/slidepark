//! What the later visits bring: the hoist under the booth with a reel for it, the programme, the
//! door off the screen in both its sizes, and what is in the wall while there is none.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::rig::{DOOR, OPENING, TOP, swing};
use super::state::House;
use super::toy::{self, SMALL, Toy};
use super::visits::{LIFT, Pass, TRAY};
use crate::interact::film::Year;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::{STAGE_Y, reel};

/// Half the size of the programme.
const LEAF: Vec3 = Vec3::new(0.105, 0.147, 0.006);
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
    /// Brass that has been knocked about for years.
    pub beaten: StandardMaterial,
    /// Oak, oiled by hands.
    pub oak: StandardMaterial,
    /// The printed faces of a reel.
    pub print: StandardMaterial,
    pub sun: StandardMaterial,
    /// The desert that the door stood in, with a light of its own.
    pub desert: StandardMaterial,
    pub programme: StandardMaterial,
    pub plaster: StandardMaterial,
    pub brick: StandardMaterial,
}

/// The nodes that move.
#[derive(Clone, Copy, Debug)]
pub struct Props {
    tray: [NodeId; 2],
    lamp: NodeId,
    leaves: [NodeId; 2],
    light: NodeId,
    pulls: [NodeId; 2],
    toy: Toy,
    wall: [NodeId; 4],
    bricks: NodeId,
    hat: [NodeId; 2],
}

/// Everything, sorted by when it is there.
pub struct Made {
    pub props: Props,
    /// The reel, a programme, the small door, and another programme.
    pub items: [Item; 4],
    /// Nodes there are only in the film.
    pub film: Vec<NodeId>,
    /// Nodes there are only today.
    pub today: Vec<NodeId>,
}

fn origin() -> Pose3 {
    Pose3::new(Vec3::ZERO, Quat::IDENTITY)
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
            )
            // Top cable-sheave pulley wheel under the projection booth soffit.
            .turned(
                &[
                    (0.001, -0.018),
                    (0.068, -0.018),
                    (0.068, -0.012),
                    (0.052, -0.004),
                    (0.052, 0.004),
                    (0.068, 0.012),
                    (0.068, 0.018),
                    (0.001, 0.018),
                ],
                18,
                rail + Vec3::new(0.0, top - 0.06, 0.14),
                Quat::from_rotation_z(FRAC_PI_2),
            );
        // Wall-anchor brackets with bolt heads along the back rail.
        for y in [0.05_f32, 0.86, top - 0.05] {
            let bracket = rail + Vec3::new(0.0, y, 0.31);
            shaft
                .block(
                    Vec3::new(0.075, 0.095, 0.016),
                    0.003,
                    bracket,
                    Quat::IDENTITY,
                )
                .bead(
                    0.006,
                    bracket + Vec3::new(0.0, 0.03, -0.01),
                    Quat::IDENTITY,
                )
                .bead(
                    0.006,
                    bracket + Vec3::new(0.0, -0.03, -0.01),
                    Quat::IDENTITY,
                );
        }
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
    // The tray: a pan of beaten brass with a rolled rim, and oak slats in it for the cans to lie on.
    let hung = Pose3::new(TRAY, Quat::IDENTITY);
    let mut tray = Parts::new();
    tray.block(
        Vec3::new(0.56, 0.014, 0.48),
        0.005,
        Vec3::NEG_Y * 0.052,
        Quat::IDENTITY,
    );
    let rim = Vec3::new(0.272, 0.016, 0.232);
    for side in [-1.0_f32, 1.0] {
        let (x, z) = (side * rim.x, side * rim.z);
        tray.block(
            Vec3::new(0.56, 0.072, 0.012),
            0.004,
            Vec3::new(0.0, -0.02, z),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.012, 0.072, 0.48),
            0.004,
            Vec3::new(x, -0.02, 0.0),
            Quat::IDENTITY,
        )
        .rod(
            Vec3::new(-rim.x, rim.y, z),
            Vec3::new(rim.x, rim.y, z),
            0.0095,
            12,
        )
        .rod(
            Vec3::new(x, rim.y, -rim.z),
            Vec3::new(x, rim.y, rim.z),
            0.0095,
            12,
        );
        for end in [-1.0_f32, 1.0] {
            let corner = Vec3::new(x, rim.y, end * rim.z);
            tray.bead(0.012, corner, Quat::IDENTITY);
            // A strap round each corner, riveted.
            tray.block(
                Vec3::new(0.07, 0.03, 0.017),
                0.003,
                Vec3::new(side * 0.243, -0.022, end * rim.z),
                Quat::IDENTITY,
            )
            .bead(
                0.007,
                Vec3::new(side * 0.226, -0.022, end * (rim.z + 0.008)),
                Quat::IDENTITY,
            )
            .bead(
                0.007,
                Vec3::new(side * 0.256, -0.022, end * (rim.z + 0.008)),
                Quat::IDENTITY,
            );
        }
        // An ear on either side for its cable.
        tray.ring(Vec3::new(x, 0.042, 0.0), Vec3::X, 0.018, 0.005)
            .rod(Vec3::new(x, 0.056, 0.0), Vec3::new(x, 3.3, 0.0), 0.0045, 6);
    }
    // The spindle that a reel sits on.
    tray.turned(
        &[
            (0.001, -0.046),
            (0.05, -0.046),
            (0.046, -0.034),
            (0.0085, -0.03),
            (0.0085, 0.046),
            (0.001, 0.052),
        ],
        20,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut bed = Parts::new();
    for slat in 0..6_u8 {
        let z = -0.1875 + 0.075 * f32::from(slat);
        bed.block(
            Vec3::new(0.525, 0.012, 0.066),
            0.0035,
            Vec3::new(0.0, -0.04, z),
            Quat::IDENTITY,
        );
    }
    let tray = [
        tray.spawn(scene, looks.beaten, "hoist-tray", hung),
        bed.spawn(scene, looks.oak, "hoist-bed", hung),
    ];
    let lamp_at = LAMP + Vec3::Y * 0.02;
    let lean = Quat::from_rotation_arc(Vec3::NEG_Y, (TRAY - LAMP).normalize());
    let mut shade = Parts::new();
    shade.turned(
        &[
            (0.001, 0.145),
            (0.024, 0.145),
            (0.026, 0.12),
            (0.034, 0.115),
            (0.038, 0.07),
            (0.144, 0.0),
            (0.152, -0.004),
            (0.148, 0.008),
            (0.04, 0.085),
        ],
        28,
        lamp_at,
        lean,
    );
    let wall = lamp_at.with_z(11.0) + Vec3::Y * 0.12;
    shade
        .bent(
            &[wall, wall.with_z(10.5), lamp_at + lean * (Vec3::Y * 0.14)],
            0.012,
            8,
        )
        .turned(
            &[(0.001, 0.0), (0.048, 0.0), (0.044, 0.012), (0.018, 0.022)],
            16,
            wall,
            Quat::from_rotation_x(-FRAC_PI_2),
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
    let [programme, another] = [(); 2].map(|()| {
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
        Item {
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
        }
    });

    // --- The door as one takes it off the screen. ---
    let small = Pose3::new(HOOK, Quat::from_rotation_y(FRAC_PI_2));
    let (doorlet, toy) = toy::build(scene, stuff, looks, small);
    film.push(toy.loose());

    // --- The same door on the wall: two leaves about their hinges, and a knob on each. ---
    let (half, high) = OPENING;
    let sill = 1.0 - high / TOP;
    let leaves = [-1.0_f32, 1.0].map(|side| {
        // As one looks at the wall, along -X, +Z is to the left.
        let mut leaf = Parts::new();
        let middle = Vec3::new(0.0, (high - TOP) * 0.5, -side * half * 0.5);
        for (x, out) in [(0.02, 1.0_f32), (-0.02, -1.0)] {
            let part = if side > 0.0 {
                [0.0, sill, 0.5, 1.0]
            } else {
                [0.5, sill, 1.0, 1.0]
            };
            leaf.card(
                middle + Vec3::X * x,
                Vec3::NEG_Z * (out * half),
                Vec3::Y * high,
                part,
            );
        }
        // The edges of it.
        for z in [0.0, -side * half] {
            leaf.sheet(1, 1, |u, v| {
                let at = Vec3::new(0.02 - 0.04 * u, middle.y + high * (v - 0.5), z);
                (at, [0.004 + 0.008 * u, 0.5 + 0.4 * v])
            });
        }
        leaf.spawn(
            scene,
            looks.sun.with_double_sided(true),
            "sun-door",
            origin(),
        )
    });
    // The light over it does not open.
    let mut light = Parts::new();
    light.card(
        Vec3::new(0.0, high * 0.5, 0.0),
        Vec3::NEG_Z * (half * 2.0),
        Vec3::Y * (TOP - high),
        [0.0, 0.0, 1.0, sill],
    );
    let light = light.spawn(scene, looks.sun, "sun-light", origin());
    let pulls = [(); 2].map(|()| {
        // A bar of brass on two feet.
        let mut pull = Parts::new();
        let bar = Vec3::X * 0.058;
        pull.rod(bar - Vec3::Y * 0.2, bar + Vec3::Y * 0.2, 0.0135, 16);
        for y in [-1.0_f32, 1.0] {
            pull.egg(
                Vec3::new(0.0165, 0.012, 0.0165),
                bar + Vec3::Y * (y * 0.2),
                Quat::IDENTITY,
            );
            let foot = Vec3::Y * (y * 0.15);
            pull.rod(foot, foot + bar, 0.009, 12).turned(
                &[(0.001, 0.0), (0.021, 0.0), (0.019, 0.006), (0.009, 0.01)],
                18,
                foot,
                Quat::from_rotation_z(-FRAC_PI_2),
            );
        }
        pull.spawn(scene, looks.brass, "sun-pull", origin())
    });
    film.extend(leaves);
    film.push(light);
    film.extend(pulls);

    // --- What is in the wall otherwise: plaster then, and bricks today. ---
    let mut wall = Parts::new();
    wall.cuboid(
        Vec3::new(0.02, high + 0.02, half * 2.0 + 0.02),
        Vec3::new(DOOR.x - 0.075, high * 0.5, DOOR.z),
        Quat::IDENTITY,
    );
    let paint = |hex: u32| looks.plaster.with_color_hex(hex);
    // Something hung there for years: the paint behind it has kept its colour, there is a line of
    // dust where its frame was, and the hook is still in the wall.
    let kept = SMALL.x + 0.10;
    let plane = |out: f32| Vec3::new(DOOR.x - 0.065 + out, HOOK.y - 0.02, DOOR.z);
    let mut pale = Parts::new();
    pale.card(
        plane(0.0016),
        Vec3::NEG_Z * (kept * 2.0),
        Vec3::Y * (kept * 2.7),
        [0.0, 0.0, kept * 2.0, kept * 2.7],
    );
    let mut dust = Parts::new();
    dust.card(
        plane(0.0008),
        Vec3::NEG_Z * (kept * 2.0 + 0.022),
        Vec3::Y * (kept * 2.7 + 0.022),
        [0.0, 0.0, kept * 2.0, kept * 2.7],
    );
    let mut hook = Parts::new();
    let nail = plane(0.0) + Vec3::Y * (SMALL.y + 0.075);
    hook.rod(nail - Vec3::X * 0.01, nail + Vec3::X * 0.016, 0.0035, 8)
        .egg(
            Vec3::new(0.004, 0.008, 0.008),
            nail + Vec3::X * 0.017,
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.003, 0.05, 0.014),
            nail + Vec3::new(0.004, -0.014, 0.0),
            Quat::IDENTITY,
        )
        .bent(
            &[
                nail + Vec3::new(0.005, -0.036, 0.0),
                nail + Vec3::new(0.011, -0.046, 0.0),
                nail + Vec3::new(0.018, -0.040, 0.0),
                nail + Vec3::new(0.019, -0.028, 0.0),
            ],
            0.0032,
            7,
        );
    let wall = [
        wall.spawn(scene, paint(0xc48b78), "blank-wall", origin()),
        dust.spawn(scene, paint(0x8d6a5e), "blank-wall-dust", origin()),
        pale.spawn(scene, paint(0xe8b8a4), "blank-wall-pale", origin()),
        hook.spawn(scene, looks.brass, "blank-wall-hook", origin()),
    ];
    film.extend(wall);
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
            light,
            pulls,
            toy,
            wall,
            bricks,
            hat,
        },
        items: [reel, programme, doorlet, another],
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
        for node in self.tray {
            put(node, tray, Quat::IDENTITY, Vec3::ONE);
        }

        // The door grows out of the place it was hung in.
        let size = house.hang.size();
        let (half, _) = OPENING;
        let middle = Vec3::new(DOOR.x - 0.03, TOP * 0.5, DOOR.z);
        let middle = HOOK.lerp(middle, size.clamp(0.0, 1.0));
        let scale = if size > 0.0 {
            Vec3::splat(size.max(0.06))
        } else {
            GONE
        };
        // The light stands in front of the wall, the leaves in the opening.
        let proud = Vec3::X * (0.046 * scale.x);
        put(self.light, middle + proud, Quat::IDENTITY, scale);
        for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let (swing, along) = swing(house, side);
            let hinge = middle + Vec3::Z * (side * half * scale.x) + along;
            put(self.leaves[index], hinge, swing, scale);
            let pull = Vec3::new(0.02, 1.06 - TOP * 0.5, -side * (half - 0.067));
            put(
                self.pulls[index],
                hinge + swing * (pull * scale),
                swing,
                scale,
            );
        }
        for node in self.wall {
            let bare = there(house.reels > 0 && size < 1.0);
            put(node, Vec3::ZERO, Quat::IDENTITY, bare);
        }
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
        self.toy.draw(scene, &house.peep);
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
