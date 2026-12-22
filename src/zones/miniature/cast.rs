//! Everything that is there, and where it is drawn from: one state, at two sizes and sometimes at
//! three. What is on the table hangs under one group in the model and under another on the set.

use std::f32::consts::TAU;

use relic::glam::Vec4;
use relic::prelude::*;

use super::board::{self, Board, put};
use super::fittings::{self, CORD, LAMP};
use super::ground;
use super::loft::{self, BORE, LIP, Shell};
use super::loose::{self, Pair};
use super::movers;
use super::paints::Paints;
use super::scale::{TABLE_MAX, TIMES, grown};
use super::sides::SKYLIGHT;
use super::small::{Small, Swatch, paint};
use super::state::{MOUTH, Stage};
use super::{old, turnings};
use crate::interact::kit::{self, Parts, plain};
use crate::interact::spec::{Effect, Item, Pose3, Trigger};
use crate::zones::guests::{Dress, Figure, Hat};

const HERE: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
/// Length of the flex of the lamp.
const FLEX: f32 = 2.0;

/// How the guests are dressed.
const GUESTS: [Dress; 3] = [
    Dress {
        hat: Hat::Cloche,
        coat: 0x3f5a6a,
        felt: 0x8a3d36,
    },
    Dress {
        hat: Hat::Trilby,
        coat: 0x5a4a36,
        felt: 0x3a3a34,
    },
    Dress {
        hat: Hat::Bowler,
        coat: 0x2f3a4a,
        felt: 0x1c1b1e,
    },
];

/// All the nodes that move.
pub struct Cast {
    boards: [Board; 2],
    /// The hills that are floorboards, and the curtain that is clouds.
    swell: NodeId,
    curtain: NodeId,
    old: NodeId,
    pairs: Vec<Pair>,
    guests: Vec<Figure>,
    /// The player, tiny and giant.
    selves: [NodeId; 2],
    lamps: [NodeId; 2],
    bulbs: Vec<NodeId>,
    marble: NodeId,
    finger: NodeId,
    /// Its shadow, on the floor.
    shadow: NodeId,
    patches: Vec<NodeId>,
    meadow: [Vec<Vec4>; 3],
    bloomed: f32,
    /// What there is only in the film, in both years, and only today.
    pub film: Vec<NodeId>,
    pub today: Vec<NodeId>,
    pub wheel: NodeId,
    pub cord: NodeId,
    pub roof: NodeId,
}

impl Cast {
    /// Makes everything that is not part of the baked loft. Returns the loose things too.
    pub fn new(
        scene: &mut Scene,
        paints: &Paints,
        shell: &Lofts,
        stage: &Stage,
    ) -> (Self, Vec<Item>) {
        let stuff = &paints.stuff;
        let meadow = [0, 1, 2].map(|k| movers::meadow(&stage.track, k));
        let boards = board::boards(scene, paints, &stage.track, &meadow);
        let mut film: Vec<NodeId> = boards.iter().map(|b| b.root).collect();

        // The model of the loft on the edge of the table, and the giant one round the set.
        let [tiny, _] = [1.0 / TIMES, TIMES].map(|size| {
            let root = scene.add_group("loft", grown(size));
            for (mesh, paint) in &shell.0 {
                put(scene, root, mesh, *paint, "loft");
            }
            if size > 1.0 {
                film.push(root);
            }
            root
        });
        let bracket = {
            let mut iron = Parts::new();
            let low = super::scale::inside(Vec3::ZERO).y - 0.004;
            for x in [0.16, 0.54] {
                iron.bent(
                    &[
                        Vec3::new(x, 0.50, 0.70),
                        Vec3::new(x, 0.66, 0.78),
                        Vec3::new(x, low - 0.03, 0.90),
                        Vec3::new(x, low, 1.06),
                    ],
                    0.008,
                    8,
                );
                iron.rod(Vec3::new(x, low, 0.77), Vec3::new(x, low, 1.08), 0.006, 6);
            }
            iron.spawn(scene, stuff.metal(0x4a4844, 0.5), "bracket", HERE)
        };
        film.push(bracket);

        let lamp = fittings::lamp(FLEX).map(|parts| Geometry::custom(parts.mesh()));
        let mut bulbs = Vec::new();
        let lamps = [1.0, TIMES].map(|size| {
            let root = scene.add_group("lamp-size", grown(size));
            let hang = Transform::from_translation(LAMP + Vec3::Y * FLEX);
            let group = scene.add_group_to(root, "lamp", hang);
            put(scene, group, &lamp[0], stuff.metal(0x3a3936, 0.5), "flex");
            let enamel = stuff.paint(0x2f5a4a).with_double_sided(true);
            let shade = put(scene, group, &lamp[1], enamel, "shade");
            if let Some(mesh) = scene.mesh_mut(shade) {
                mesh.cast_shadow = false;
            }
            let glass = plain(0xfff2d8, 0.3, 0.0).with_emissive(6.0);
            let bulb = put(scene, group, &lamp[2], glass, "bulb");
            if let Some(mesh) = scene.mesh_mut(bulb) {
                mesh.cast_shadow = false;
            }
            bulbs.push(bulb);
            if size > 1.0 {
                film.push(root);
            }
            group
        });
        let cord = fittings::cord().spawn(
            scene,
            stuff.matt(0xb39d74),
            "cord",
            Pose3::new(CORD, Quat::IDENTITY),
        );
        let wheel = fittings::helm(scene, paints);
        fittings::hook(scene, paints);
        fittings::rack(scene, paints);

        let body = fittings::somebody().map(|parts| Geometry::custom(parts.mesh()));
        let coats = [
            stuff.paint(0xe8b81e).with_double_sided(true),
            stuff.paint(0x2f4a3a),
            stuff.matt(0xd9a883),
        ];
        let selves = [1.0 / TIMES, TIMES].map(|size| {
            let root = scene.add_group("self-size", grown(size));
            film.push(root);
            let group = scene.add_group_to(root, "self", Transform::IDENTITY);
            for (mesh, paint) in body.iter().zip(coats) {
                put(scene, group, mesh, paint, "self");
            }
            group
        });
        let finger = scene.add_group("finger", Transform::IDENTITY.with_uniform_scale(TIMES));
        for (parts, paint) in fittings::finger()
            .into_iter()
            .zip([
                stuff.matt(0xd9a883),
                stuff.paint(0xe8b81e),
                stuff.paint(0xf0cdb4),
            ])
        {
            put(
                scene,
                finger,
                &Geometry::custom(parts.mesh()),
                paint,
                "finger",
            );
        }

        let shadow = scene.add_group("hand-shadow", Transform::IDENTITY);
        for (k, soft) in [0.0, 0.05, 0.11].into_iter().enumerate() {
            let dark = plain(0x000000, 1.0, 0.0)
                .transparent(0.26)
                .with_double_sided(true);
            let mesh = Geometry::custom(fittings::hand_shadow(soft).mesh());
            let node = put(scene, shadow, &mesh, dark, "hand-shadow");
            if let Some(node) = scene.transform_mut(node) {
                node.position.y = 0.006 + 0.002 * k as f32;
            }
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.cast_shadow = false;
            }
        }

        let marble = {
            let mut glass = Parts::new();
            glass.egg(Vec3::splat(0.011), Vec3::ZERO, Quat::IDENTITY);
            glass.spawn(scene, stuff.paint(0x2a6fb0), "marble", HERE)
        };
        let patches = mouth(scene, paints);
        film.push(marble);

        let guests: Vec<Figure> = (GUESTS.iter().zip(&stage.guests))
            .map(|(dress, manner)| Figure::new(scene, stuff, *dress, manner))
            .collect();
        film.extend(guests.iter().flat_map(Figure::nodes));
        let (items, pairs) = loose::build(scene, stuff);

        let swell = scene.add_group("swell", Transform::IDENTITY);
        let grass = Geometry::custom(turnings::grass());
        put(scene, swell, &grass, paints.ground, "swell-grass");
        let planks = Geometry::custom(turnings::boards());
        let wood = paints.boards.with_double_sided(true);
        put(scene, swell, &planks, wood, "swell-boards");
        let tree = Geometry::custom(movers::sponge(0));
        scene.add_instanced_mesh_to(
            swell,
            InstancedMesh::from_matrices(tree, paints.sponge[0], turnings::trees())
                .with_name("sponge"),
        );
        let curtain = scene.add_group("curtain", Transform::IDENTITY);
        let cloth = Geometry::custom(turnings::curtain());
        put(scene, curtain, &cloth, paints.curtain, "curtain");
        let rail = turnings::rail();
        rail.spawn(scene, stuff.metal(0xb08a48, 0.3), "rail", HERE);
        film.extend([swell, curtain, sky(scene, paints)]);

        let old = old::table(scene, paints, &stage.track);
        let mut today = old::stage(scene, paints);
        today.push(old);
        let cast = Self {
            boards,
            swell,
            curtain,
            old,
            pairs,
            guests,
            selves,
            lamps,
            bulbs,
            marble,
            finger,
            shadow,
            patches,
            meadow,
            bloomed: -1.0,
            film,
            today,
            wheel,
            cord,
            roof: tiny,
        };
        (cast, items)
    }

    /// Draws `stage`.
    pub fn draw(&mut self, scene: &mut Scene, stage: &Stage) {
        if stage.time == 0.0 {
            // The still cameras come before the game has said which year it is.
            for node in &self.today {
                scene.set_visible(*node, true);
            }
        }
        for board in &self.boards {
            board.draw(scene, stage);
        }
        if let Some(node) = scene.transform_mut(self.old) {
            *node = stage.rocked.transform(1.0);
        }
        if let Some(node) = scene.transform_mut(self.swell) {
            // It hangs on the end of the table, and stands on the floor.
            let end = Vec3::new(TABLE_MAX.x, ground::height(TABLE_MAX.x, -0.45), -0.45);
            let now = stage.rocked.place(end);
            node.scale.y = now.y / end.y;
            node.position.x = now.x - end.x;
        }
        if let Some(node) = scene.transform_mut(self.curtain) {
            let sway = 0.0035 * (stage.time * 0.31).sin();
            let rail = Vec3::new(-2.42, 2.36, -2.5);
            node.rotation = Quat::from_rotation_z(sway) * Quat::from_rotation_x(sway * 0.6);
            node.position = rail - node.rotation * rail;
        }
        for (index, pair) in self.pairs.iter().enumerate() {
            pair.draw(scene, stage, index);
        }
        for (figure, manner) in self.guests.iter().zip(&stage.guests) {
            figure.pose(scene, &manner.posture());
        }
        for me in self.selves {
            if let (Some(node), Some((feet, yaw))) = (scene.transform_mut(me), stage.player) {
                node.position = feet;
                node.rotation = Quat::from_rotation_y(yaw);
            }
        }
        for lamp in self.lamps {
            if let Some(node) = scene.transform_mut(lamp) {
                node.rotation = Quat::from_rotation_z(stage.shake.x * 0.5)
                    * Quat::from_rotation_x(stage.shake.x * 0.3);
            }
        }
        for bulb in &self.bulbs {
            if let Some(paint) = scene.material_mut(*bulb) {
                paint.emissive = 6.0 * stage.lamp;
            }
        }
        if let Some(node) = scene.transform_mut(self.marble) {
            let z = super::scale::TABLE_MAX.y - 0.02;
            let x = -0.75 + 0.62 * stage.marble.0;
            node.position = stage
                .rocked
                .place(Vec3::new(x, ground::height(x, z) + 0.009, z));
            node.rotation = Quat::from_rotation_z(-stage.marble.0 * 56.0);
        }
        self.tap(scene, stage);
        for (index, patch) in self.patches.iter().enumerate() {
            // The paint gives way to the real thing from the middle outwards.
            let gone = stage.mouth * (self.patches.len() as f32 + 0.5) > index as f32 + 0.5;
            if scene.graph().world_visible(*patch) == gone {
                scene.set_visible(*patch, !gone);
            }
        }
        if (stage.bloom - self.bloomed).abs() > 1e-4 {
            self.bloomed = stage.bloom;
            for board in &self.boards {
                board.grow(scene, &self.meadow, stage.bloom);
            }
        }
        if let Some(ghost) = scene.point_lights_mut().first_mut() {
            ghost.intensity = if stage.film { 0.0 } else { super::GHOST_LIGHT };
        }
        for (index, light) in scene.spot_lights_mut().iter_mut().enumerate() {
            if let Some(full) = super::LIGHTS.get(index) {
                let own = if index < 2 { stage.lamp } else { 1.0 };
                let year = if stage.film { full.film } else { full.today };
                light.intensity = year * own;
            }
        }
    }

    /// The finger on the skylight.
    fn tap(&self, scene: &mut Scene, stage: &Stage) {
        let far = stage.sides.finger();
        scene.set_visible(self.finger, far.is_some());
        scene.set_visible(self.shadow, far.is_some());
        if let (Some(far), Some(node)) = (far, scene.transform_mut(self.shadow)) {
            // It falls across the floor and over whoever looks into the tiny loft.
            node.rotation = Quat::from_rotation_y(0.16);
            node.position = Vec3::new(-0.30, 0.0, 1.22) + node.rotation * Vec3::X * (far * 2.6);
        }
        let (Some(far), Some(node)) = (far, scene.transform_mut(self.finger)) else {
            return;
        };
        let lean = Quat::from_rotation_z(-0.42) * Quat::from_rotation_x(0.18);
        node.rotation = lean;
        node.position = SKYLIGHT + Vec3::new(-0.17, 0.19, 0.0) + lean * Vec3::Y * (far * 2.2);
    }
}

/// The mouth that is painted on the wall, in rings, the innermost first: a tunnel in perspective,
/// by somebody who had more yellow than time.
fn mouth(scene: &mut Scene, paints: &Paints) -> Vec<NodeId> {
    const RINGS: usize = 11;
    let round = |k: usize| {
        let far = k as f32 / RINGS as f32;
        // The tunnel bends away: its rings crowd together towards one side.
        let middle = Vec2::new(-0.34, 0.20) * (1.0 - far).powf(1.6) * BORE;
        (middle, BORE * 1.035 * far.powf(1.25))
    };
    let mut patches: Vec<NodeId> = (0..RINGS)
        .map(|k| {
            let ((from, inner), (to, outer)) = (round(k), round(k + 1));
            let mut ring = Parts::new();
            ring.sheet(48, 1, |u, v| {
                let way = Vec2::from_angle(u * TAU);
                let p = (from + way * inner).lerp(to + way * outer, v);
                let uv = p / (BORE * 2.07);
                (Vec3::new(-0.012, p.y, p.x), [0.5 + uv.x, 0.5 - uv.y])
            });
            let mesh = Mesh::new(
                Geometry::custom(ring.mesh()),
                paints.tunnel.with_double_sided(true),
            );
            scene.add(mesh.with_name("painted-mouth").with_position(MOUTH))
        })
        .collect();
    let mut ran = Parts::new();
    drips(&mut ran);
    let mesh = Mesh::new(
        Geometry::custom(paint(ran.mesh(), Swatch::Yellow)),
        paints.paint.with_double_sided(true),
    );
    patches.push(scene.add(mesh.with_name("painted-mouth").with_position(MOUTH)));
    patches
}

/// Paint that ran down the wall under it.
fn drips(ring: &mut Parts) {
    for k in 0..9 {
        let a = -2.55 + k as f32 * 0.24 + 0.05 * (k as f32 * 2.7).sin();
        let long = 0.05 + 0.055 * (1.0 + (k as f32 * 4.1).sin());
        let wide = 0.012 + 0.004 * (k as f32 * 1.9).cos();
        let foot = Vec2::from_angle(a) * BORE * 1.02;
        ring.sheet(1, 5, |u, v| {
            let taper = if v > 0.8 { 1.25 } else { 0.7 + 0.3 * (1.0 - v) };
            let z = foot.x + (u - 0.5) * wide * taper;
            let y = foot.y + 0.01 - long * v;
            // Never lower than the hole's own rim allows the wall to show.
            (Vec3::new(-0.011, y, z), [u * 0.02, v * 0.1])
        });
    }
}

/// The painted sky that hangs beyond the far larger window at the back of the set.
fn sky(scene: &mut Scene, paints: &Paints) -> NodeId {
    let mut cloth = Small::new();
    cloth.sheet(24, 1, |u, v| {
        let a = (u - 0.5) * 1.75;
        let at = Vec3::new(118.0 * a.sin(), -12.0 + 100.0 * v, 20.0 - 118.0 * a.cos());
        (at, [u, 1.0 - v])
    });
    let mesh = Mesh::new(Geometry::custom(cloth.mesh()), paints.sky)
        .with_name("sky")
        .with_cast_shadow(false)
        .with_receive_shadow(false);
    scene.add(mesh)
}

/// The meshes of the loft that the tiny one and the giant one are made of.
pub struct Lofts(pub Vec<(Geometry, StandardMaterial)>);

/// Puts the loft itself in the scene, and keeps what the other two are made of.
pub fn raise(scene: &mut Scene, paints: &Paints, shell: Shell) -> Lofts {
    let Shell {
        boards,
        slates,
        plaster,
        beams,
        frame,
        back,
        ..
    } = shell;
    let mut kept = Vec::new();
    for (parts, old, new, name) in [
        (boards, paints.boards_old, paints.boards, "shell-boards"),
        (plaster, paints.plaster_old, paints.plaster, "shell-plaster"),
        (beams, paints.beams_old, paints.beams, "shell-beams"),
        (frame, paints.frame_old, paints.frame, "shell-frame"),
    ] {
        let mesh = Geometry::custom(parts.mesh());
        scene.add(Mesh::new(mesh.clone(), old).with_name(name));
        kept.push((mesh, new));
    }
    kept.push((Geometry::custom(slates.mesh()), paints.slates));
    back.spawn(scene, paints.plaster_old, "shell-plaster", HERE);
    loft::trestle().spawn(scene, paints.beams_old, "shell-beams", HERE);
    loft::bench().spawn(scene, paints.beams_old, "shell-beams", HERE);
    for (a, b) in [(LIP + Vec3::Z * 2.4, LIP), (MOUTH, MOUTH + Vec3::X * 2.4)] {
        let mesh = Geometry::custom(loft::tube(a, b, BORE));
        scene.add(Mesh::new(mesh, paints.tube).with_name("bore"));
    }
    Lofts(kept)
}

/// The effects that make the loft new in the film.
pub fn renew(scene: &mut Scene, paints: &Paints) -> Vec<Effect> {
    let years = (Trigger::Unfilmed, Trigger::Film);
    [
        ("shell-boards", paints.boards),
        ("shell-plaster", paints.plaster),
        ("shell-beams", paints.beams),
        ("shell-frame", paints.frame),
    ]
    .into_iter()
    .flat_map(|(name, new)| kit::swap(scene, name, years, move |_| new))
    .collect()
}

/// The panes of the window, which nothing baked may see.
pub fn glaze(scene: &mut Scene, paints: &Paints) {
    let mesh = Mesh::new(Geometry::custom(loft::panes()), paints.pane)
        .with_name("panes")
        .with_cast_shadow(false);
    scene.add(mesh);
}
