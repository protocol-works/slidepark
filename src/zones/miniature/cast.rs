//! Everything that is there, and where it is drawn from: one state, at two sizes and sometimes at
//! three. What is on the table hangs under one group in the model and under another on the set.

use relic::glam::Vec4;
use relic::prelude::*;

use super::board::{self, Board, put};
use super::fittings::{self, CORD, LAMP};
use super::ground;
use super::loft::Shell;
use super::loose::{self, Pair};
use super::movers;
use super::paints::Paints;
use super::projector::{self, Picture};
use super::scale::{KNEE, LOFT_X, RIDGE, TABLE_MAX, TIMES, grown};
use super::sides::SKYLIGHT;
use super::small::Small;
use super::state::Stage;
use super::{booth, hand, joinery, old, tubes, turnings, window};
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
    /// Its shadow, on the boards and on the model.
    shadows: [NodeId; 2],
    /// Everything that is lit by the bake, and how brightly.
    baked: Vec<(NodeId, f32)>,
    shaded: f32,
    pub picture: Picture,
    pub gloom: tubes::Gloom,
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
                let node = put(scene, root, mesh, *paint, "loft");
                // The giant one is behind every lamp there is.
                if let (true, Some(mesh)) = (size > 1.0, scene.mesh_mut(node)) {
                    mesh.cast_shadow = false;
                }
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
            stuff.matt(0x4a3a28),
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
        for (parts, paint) in hand::hand().into_iter().zip([
            stuff.matt(0xfffdf6),
            stuff.matt(0x8d8577),
            stuff.matt(0xf6f4ee),
            stuff.matt(0x23262b),
        ]) {
            let mesh = Geometry::custom(parts.mesh());
            // The weave stays as fine as cotton is, however large the hand.
            let [u, v] = paint.uv_scale;
            let paint = paint
                .with_uv_scale(u * 14.0, v * 14.0)
                .with_normal_scale(0.4);
            put(scene, finger, &mesh, paint, "finger");
        }
        let shadows = hand::shade().map(|mesh| {
            let mesh = Mesh::new(Geometry::custom(mesh), paints.shade);
            scene.add(mesh.with_name("hand-shadow").with_cast_shadow(false))
        });

        let marble = {
            let mut glass = Parts::new();
            glass.egg(Vec3::splat(0.011), Vec3::ZERO, Quat::IDENTITY);
            glass.spawn(scene, stuff.paint(0x2a6fb0), "marble", HERE)
        };
        let picture = projector::build(scene, paints);
        let gloom = tubes::Gloom::new(scene, paints);
        film.push(marble);

        let guests: Vec<Figure> = (GUESTS.iter().zip(&stage.guests))
            .map(|(dress, manner)| Figure::new(scene, stuff, *dress, manner))
            .collect();
        film.extend(guests.iter().flat_map(Figure::nodes));
        let (items, pairs) = loose::build(scene, stuff);

        let swell = scene.add_group("swell", Transform::IDENTITY);
        let grass = Geometry::custom(turnings::growth());
        let green = paints.paint.with_double_sided(true);
        put(scene, swell, &grass, green, "swell-grass");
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
        for (cloth, paint) in
            (turnings::curtain().into_iter()).zip([paints.curtain, paints.cloud_far])
        {
            let node = put(scene, curtain, &Geometry::custom(cloth), paint, "curtain");
            if let (BlendMode::Alpha, Some(mesh)) = (paint.blend_mode, scene.mesh_mut(node)) {
                mesh.cast_shadow = false;
            }
        }
        let clouds = Mesh::new(Geometry::custom(turnings::clouds()), paints.clouds)
            .with_name("clouds")
            .with_cast_shadow(false)
            .with_receive_shadow(false);
        film.push(scene.add(clouds));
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
            shadows,
            baked: (scene.meshes().iter())
                .filter_map(|m| Some((m.node, m.lightmap.as_ref()?.intensity)))
                .collect(),
            picture,
            gloom,
            meadow,
            shaded: 1.0,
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
        self.picture.draw(scene, stage);
        self.gloom.draw(scene, stage.player.map(|(feet, _)| feet));
        if (stage.bloom - self.bloomed).abs() > 1e-4 {
            self.bloomed = stage.bloom;
            for board in &self.boards {
                board.grow(scene, &self.meadow, stage.bloom);
            }
        }
        if let Some(ghost) = scene.point_lights_mut().first_mut() {
            // Today it is the bulb on the empty stage, in the film the lamp over the tiny reel.
            let lamp = stage.rocked.place(booth::lamp_at());
            (ghost.position, ghost.intensity, ghost.range) = if stage.film {
                (lamp, 0.022 * stage.lamp, 0.45)
            } else {
                (old::GHOST, super::GHOST_LIGHT, 45.0)
            };
        }
        // The hand takes the light from the room.
        let shaded = 1.0 - 0.45 * stage.sides.shade().map_or(0.0, |(dark, _)| dark);
        if (shaded - self.shaded).abs() > 1e-4 {
            self.shaded = shaded;
            for (node, full) in &self.baked {
                if let Some(light) = scene.mesh_mut(*node).and_then(|m| m.lightmap.as_mut()) {
                    light.intensity = full * shaded;
                }
            }
        }
        for (index, light) in scene.spot_lights_mut().iter_mut().enumerate() {
            if let Some(full) = super::LIGHTS.get(index) {
                let own = if index < 2 { stage.lamp } else { 1.0 };
                let own = if index == 0 { own * shaded } else { own };
                let year = if stage.film { full.film } else { full.today };
                light.intensity = year * own;
            }
        }
    }

    /// The finger on the skylight, and the shadow of the hand, which comes first.
    fn tap(&self, scene: &mut Scene, stage: &Stage) {
        let shade = stage.sides.shade();
        for (index, node) in self.shadows.into_iter().enumerate() {
            scene.set_visible(node, shade.is_some());
            let Some((dark, off)) = shade else {
                continue;
            };
            if let Some(paint) = scene.material_mut(node) {
                paint.opacity = dark;
                // It comes in along the arm.
                paint.uv_offset = [-0.80 * off / hand::COVERS, -0.60 * off / hand::COVERS];
            }
            if let (1, Some(place)) = (index, scene.transform_mut(node)) {
                *place = stage.rocked.transform(1.0);
            }
        }
        let far = stage.sides.finger();
        scene.set_visible(self.finger, far.is_some());
        let (Some(far), Some(node)) = (far, scene.transform_mut(self.finger)) else {
            return;
        };
        // It lies low over the glass, from the ridge down, so that one sees all of it.
        let slope = Vec2::new(LOFT_X, RIDGE - KNEE).normalize();
        let (out, up) = (
            Vec3::new(slope.y, slope.x, 0.0),
            Vec3::new(-slope.x, slope.y, 0.0),
        );
        let along = (up * 0.62 + Vec3::Z * 0.78).normalize_or(up);
        let y = (out * 0.60 + along * 0.80).normalize_or(out);
        let z = (-out - y * (-out).dot(y)).normalize_or(Vec3::NEG_Y);
        node.rotation = Quat::from_mat3(&relic::glam::Mat3::from_cols(y.cross(z), y, z));
        node.position = SKYLIGHT + out * 0.085 - along * 0.42 + (y * 0.8 + out * 0.6) * (far * 1.9);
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
        lining,
        slates,
        plaster,
        beams,
        frame,
        back,
        cut: [cut_boards, cut_plaster, cut_beams, cut_lining, cut_frame],
        ..
    } = shell;
    let mut kept = Vec::new();
    for (parts, cut, old, new, name) in [
        (
            boards,
            cut_boards,
            paints.boards_old,
            paints.boards,
            "shell-boards",
        ),
        (
            lining,
            cut_lining,
            paints.lining_old,
            paints.lining,
            "shell-lining",
        ),
        (
            plaster,
            cut_plaster,
            paints.plaster_old,
            paints.plaster,
            "shell-plaster",
        ),
        (
            beams,
            cut_beams,
            paints.beams_old,
            paints.beams,
            "shell-beams",
        ),
        (
            frame,
            cut_frame,
            paints.frame_old,
            paints.frame,
            "shell-frame",
        ),
    ] {
        let mesh = parts.mesh();
        // The other two are whole: no way out goes through them.
        let mut whole = Parts::new();
        whole.add(&mesh, Mat4::IDENTITY);
        whole.add(&cut.mesh(), Mat4::IDENTITY);
        scene.add(Mesh::new(Geometry::custom(mesh), old).with_name(name));
        kept.push((Geometry::custom(whole.mesh()), new));
    }
    kept.push((Geometry::custom(slates.mesh()), paints.slates));
    back.spawn(scene, paints.plaster_old, "shell-plaster", HERE);
    joinery::trestle().spawn(scene, paints.beams_old, "shell-beams", HERE);
    joinery::bench().spawn(scene, paints.beams_old, "shell-beams", HERE);
    tubes::raise(scene, paints);
    Lofts(kept)
}

/// The effects that make the loft new in the film.
pub fn renew(scene: &mut Scene, paints: &Paints) -> Vec<Effect> {
    let years = (Trigger::Unfilmed, Trigger::Film);
    [
        ("shell-boards", paints.boards),
        ("shell-lining", paints.lining),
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
    let mesh = Mesh::new(Geometry::custom(window::panes()), paints.pane)
        .with_name("panes")
        .with_cast_shadow(false);
    scene.add(mesh);
    let marks = Mesh::new(Geometry::custom(joinery::marks()), paints.marks)
        .with_name("wall-marks")
        .with_cast_shadow(false);
    scene.add(marks);
}
