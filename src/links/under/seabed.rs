//! What lies either side of the ride into the rooms where its tube has no roof: a beach at the
//! bottom of the sea, laid out for the day. `seabed/furniture.rs` is what stands in rows on it,
//! `seabed/sand.rs` the sand, `seabed/weed.rs` what grows there now, `seabed/buried.rs` what lies
//! half in it and `seabed/afloat.rs` what hangs over it.

mod afloat;
mod buried;
mod furniture;
mod sand;
mod weed;

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use self::furniture::{lounger, parasol};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, fbm, hash1, smooth};
use crate::links::rail::Rail;
use crate::sea::{self, Sea, Sunken};
use crate::zone::{BuildCtx, BuildResult};

/// Half the side of the sand, in metres. The water hides its edge.
const HALF: f32 = 82.0;
/// Height of the trough's centreline over the sand, and of the water's far side over that.
const STANDS: f32 = 4.1;
const CLEARANCE: f32 = 6.0;
/// The water's far side is also this high over the start of the course, so that it passes over
/// the bend the ride is joined to its room with.
const HEADROOM: f32 = 5.0;
/// Where the tube runs low the sand lies in a channel round it: how far under its centreline,
/// and how far from it the channel's floor ends and its banks do.
const CHANNEL: (f32, f32, f32) = (1.9, 3.0, 9.0);
/// The same for the hollow round the end of the course, where the bend that joins it to a room
/// goes on down and may turn either way.
const HOLLOW: (f32, f32, f32) = (9.0, 19.0, 32.0);
/// Distance between trestles.
const BAY: f32 = 4.8;

/// On the rider's left the sand rises: from how far off, to how far, and by how much.
const RISE: (f32, f32, f32) = (4.0, 25.0, 2.7);

/// The sand, as a function of place: level with the trough where it runs, rising to the left,
/// dunes further off.
pub(super) struct Ground {
    origin: Vec3,
    along: Vec3,
    /// Fall per metre along the trough.
    fall: f32,
    /// Length over which it falls.
    run: f32,
    /// The tube's centreline, a metre between points.
    tube: Vec<Vec3>,
    end: Vec3,
}

impl Ground {
    pub(super) fn height(&self, x: f32, z: f32) -> f32 {
        let d = Vec3::new(x, 0.0, z) - self.origin.with_y(0.0);
        let t = d.dot(self.along).clamp(0.0, self.run);
        let away = (d - self.along * t).length();
        let dunes = fbm(x * 0.07, z * 0.07, 5) * 0.9 + fbm(x * 0.31, z * 0.31, 6) * 0.16;
        let swell = ((away - 14.0) / 30.0).clamp(0.0, 1.0);
        let left = -d.dot(self.along.cross(Vec3::Y));
        let level = self.origin.y - STANDS - self.fall * t
            + dunes * (0.2 + 1.6 * swell)
            + swell * 0.7
            + smooth(RISE.0, RISE.1, left) * RISE.2;
        let dug = |p: Vec3, (under, floor, banks): (f32, f32, f32)| {
            let near = 1.0 - smooth(floor, banks, Vec2::new(p.x - x, p.z - z).length());
            level - (level - (p.y - under)).max(0.0) * near
        };
        self.tube
            .iter()
            .map(|p| dug(*p, CHANNEL))
            .fold(level.min(dug(self.end, HOLLOW)), f32::min)
    }

    fn at(&self, u: f32, w: f32) -> Vec3 {
        let p = self.origin + self.along * u + self.along.cross(Vec3::Y) * w;
        p.with_y(self.height(p.x, p.z))
    }
}

/// The water's far side, seen from below: level at height `top` over the ride, and rounded down
/// behind the sand all round. One skin without a crease, which would show as a line.
fn vault(centre: Vec3, top: f32) -> MeshData {
    const ROUND: u16 = 64;
    const RINGS: u16 = 20;
    let drop = top - centre.y + 12.0;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        // Along a rounded box from the middle of the ceiling to the foot of the wall.
        let (sin, cos) = (f32::from(ring) / f32::from(RINGS) * FRAC_PI_2).sin_cos();
        let (out, up) = (sin.powf(0.4) * HALF * 0.99, cos.max(0.0).powf(0.4));
        for k in 0..=ROUND {
            let (z, x) = (f32::from(k) / f32::from(ROUND) * TAU).sin_cos();
            let at = Vec3::new(
                centre.x + x * out,
                top - drop * (1.0 - up),
                centre.z + z * out,
            );
            let inward = Vec3::new(-x * sin, -cos, -z * sin);
            mesh.vertices
                .push(Vertex::new(at.to_array(), inward.to_array(), [at.x, at.z]));
        }
    }
    let round = ROUND + 1;
    for ring in 0..RINGS {
        for k in 0..ROUND {
            let a = ring * round + k;
            mesh.indices
                .extend([a, a + 1, a + round, a + 1, a + round + 1, a + round]);
        }
    }
    mesh
}

fn dunes(ground: &Ground, centre: Vec3) -> MeshData {
    const CELLS: u16 = 150;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // Finer where the trough is.
    let place = |i: u16| {
        let t = f32::from(i) / f32::from(CELLS) * 2.0 - 1.0;
        (0.35 * t + 0.65 * t * t * t) * HALF
    };
    for j in 0..=CELLS {
        for i in 0..=CELLS {
            let (x, z) = (centre.x + place(i), centre.z + place(j));
            let h = |dx: f32, dz: f32| ground.height(x + dx, z + dz);
            let n = Vec3::new(h(-0.3, 0.0) - h(0.3, 0.0), 0.6, h(0.0, -0.3) - h(0.0, 0.3));
            mesh.vertices.push(Vertex::new(
                [x, h(0.0, 0.0), z],
                n.normalize_or(Vec3::Y).to_array(),
                [x, z],
            ));
        }
    }
    let across = CELLS + 1;
    for j in 0..CELLS {
        for i in 0..CELLS {
            let a = j * across + i;
            mesh.indices
                .extend([a, a + across, a + 1, a + 1, a + across, a + across + 1]);
        }
    }
    mesh
}

/// Soft dark patches on the sand under what stands on it.
const SHADE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = abs(in.uv * 2.0 - 1.0);
    let edge = smoothstep(1.0, 0.25, d.x) * smoothstep(1.0, 0.25, d.y);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    return vec4<f32>(0.0, 0.012, 0.016, edge * 0.62 * exp(-far * 0.035));
}
"#;

/// Something that has come off the sand and hangs in the water.
pub(super) struct Adrift {
    node: NodeId,
    at: Vec3,
    turn: Quat,
    phase: f32,
}

impl Adrift {
    /// Lets it rise and fall and roll a little, in its own time.
    pub(super) fn sway(&self, scene: &mut Scene, time: f32) {
        let t = time * 0.55 + self.phase * TAU;
        if let Some(place) = scene.transform_mut(self.node) {
            place.position = self.at
                + Vec3::new(
                    0.16 * (t * 0.6).sin(),
                    0.14 * t.sin(),
                    0.16 * (t * 0.47).cos(),
                );
            place.rotation = Quat::from_rotation_x(0.1 * (t * 0.8).sin())
                * Quat::from_rotation_z(0.12 * (t * 0.7).cos())
                * self.turn;
        }
    }
}

/// The beach, for whoever puts more on it.
pub(super) struct Beach {
    pub(super) ground: Ground,
    pub(super) water: Sea,
    pub(super) sand: MeshData,
    pub(super) adrift: Vec<Adrift>,
}

/// Lays the beach along `rail` where it runs open, between the distances `open`, and puts the
/// sea over it.
pub(super) fn add_beach(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    open: (f32, f32),
) -> BuildResult<Beach> {
    let (from, to) = (rail.position(open.0), rail.position(open.1));
    let run = (to - from).with_y(0.0);
    let ground = Ground {
        origin: from,
        along: run.normalize_or(Vec3::X),
        fall: (from.y - to.y) / run.length().max(1.0),
        run: run.length(),
        tube: (0..=rail.length() as u32)
            .map(|s| rail.position(s as f32))
            .collect(),
        end: rail.position(rail.length()),
    };
    let centre = from.lerp(to, 0.5);
    let water = Sea {
        sun: Vec3::new(0.3, 0.9, 0.35),
        depth: 11.0,
        floor: (from.y + CLEARANCE).max(rail.position(0.0).y + HEADROOM),
        murk: 0.036,
        gain: 1.12,
        deep: 0x11505a,
        glass: (0.0, 0.0),
        ..Sea::default()
    };

    // What falls on the trough. The beach has its own light in its material.
    scene.directional_light = DirectionalLight::new(water.sun, 2.6)
        .with_color_hex(0xbfeedd)
        .with_csm(2, 70.0)
        .with_shadow_bias(0.0025);
    scene.hemisphere_light = Some(HemisphereLight::new(0x7cc7bb, 0x2f544c, 0.9));

    let mut map = |file: &str, kind| -> BuildResult<TextureId> {
        Ok(register(scene, &ctx.assets.texture(file, kind)?))
    };
    let sand_maps = (
        map("links/beach_sand_albedo.jpg", TexKind::Color)?,
        map("links/beach_sand_height.jpg", TexKind::Data)?,
    );
    let canvas = map("links/beach_canvas_albedo.jpg", TexKind::Color)?;
    let paint = map("links/tube_paint_albedo.jpg", TexKind::Color)?;
    let notice = map("links/beach_notice_albedo.jpg", TexKind::Color)?;
    let plain = |texture, tint, shine, thin| {
        let look = Sunken {
            tint,
            repeat: 1.0,
            relief: 0.0,
            thin,
            shine,
        };
        sea::sunken(&water, (texture, sand_maps.1), look)
    };
    let mut put = |mesh: MeshData, shader: ShaderMaterial, name: &str| {
        scene.add(
            Mesh::from_shader(Geometry::custom(mesh), shader)
                .with_name(name)
                .with_cast_shadow(false),
        );
    };

    let dunes = dunes(&ground, centre);
    let combed = sand::material(&water, sand_maps);
    put(dunes.clone(), combed.clone(), "outside-sand");
    put(
        vault(centre, water.floor),
        sea::overhead(&water),
        "outside-sea",
    );

    let clear = |at: Vec3| {
        let steps = (rail.length() / 1.5) as u32;
        (0..=steps).all(|i| (rail.position(i as f32 * 1.5) - at).with_y(0.0).length() > 2.5)
    };
    let (mut frames, mut cloths, mut shade) = (Batch::new(), Batch::new(), Batch::new());
    let (lounger_frame, lounger_cloth) = lounger();
    // Their frames are many small tubes: all of them are one mesh.
    let mut loungers: Vec<Transform> = Vec::new();
    let (up, down) = (parasol(1.0), parasol(0.08));
    let toward = Quat::from_rotation_y(
        (-ground.along.cross(Vec3::Y))
            .x
            .atan2((-ground.along.cross(Vec3::Y)).z),
    );
    let mut patch = |at: Vec3, turn: Quat, half: Vec2| {
        let p = |x: f32, z: f32| {
            let q = at + turn * Vec3::new(x * half.x, 0.0, z * half.y);
            q.with_y(ground.height(q.x, q.z) + 0.025)
        };
        shade.quad(
            [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)],
            [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            Vec3::Y,
        );
    };
    // Where the boat, the castle and the buoy's block are, along the trough and off it.
    const BOAT: (f32, f32) = (47.0, -15.0);
    const CASTLE: (f32, f32) = (28.0, -14.0);
    let [boat, castle, block] = [BOAT, CASTLE, (25.5, -6.9)].map(|(u, w)| ground.at(u, w));
    let free = |at: Vec3, room: f32| {
        clear(at) && [boat, castle, block].iter().all(|p| p.distance(at) > room)
    };
    // Nobody lay where the rider sees them from, or they would be hidden.
    let between = |u: f32, w: f32| {
        [(BOAT, 11.0_f32), (CASTLE, 7.5)]
            .iter()
            .any(|((far, aside), room)| {
                (far - room..far + 3.5).contains(&u) && w < aside * 0.5 && w > aside - 1.8
            })
    };
    let mut seed = 0;
    let mut hanging: Vec<(Mat4, f32)> = Vec::new();
    for side in [-1.0_f32, 1.0] {
        // The sand falls away on the right: what stood there has gone.
        let rows: &[f32] = if side < 0.0 {
            &[3.6, 7.2, 10.8, 14.6, 18.6, 22.8, 27.2]
        } else {
            &[10.8, 14.6, 18.6]
        };
        for (row, w) in rows.iter().copied().enumerate() {
            let turn = if side < 0.0 {
                toward * Quat::from_rotation_y(PI)
            } else {
                toward
            };
            let mut u = -7.0 + 0.9 * (row % 2) as f32;
            while u < ground.run + 8.0 {
                seed += 1;
                let roll = hash1(seed, 71);
                let at = ground.at(u, side * w);
                let bare = between(u, side * w) || !free(at, 2.5) || roll < 0.1;
                u += 3.1;
                if bare {
                    continue;
                }
                for (k, x) in [(0_u32, -0.62_f32), (1, 0.62)] {
                    let jitter = hash1(seed * 2 + k, 72) - 0.5;
                    let yaw = turn * Quat::from_rotation_y(jitter * 0.22);
                    let p = at + turn * Vec3::new(x, 0.0, jitter * 0.3);
                    let p = p.with_y(ground.height(p.x, p.z) - 0.012);
                    // One in eleven has come off the sand, and hangs there.
                    let (lift, yaw) = if hash1(seed * 2 + k, 73) < 0.09 {
                        let tip = Quat::from_rotation_x(jitter * 1.1)
                            * Quat::from_rotation_z(0.5 * jitter + 0.2);
                        (1.6 + 2.6 * hash1(seed * 2 + k, 74), yaw * tip)
                    } else {
                        (0.0, yaw)
                    };
                    let place = Mat4::from_rotation_translation(yaw, p + Vec3::Y * lift);
                    if lift > 0.0 {
                        hanging.push((place, jitter + 0.5));
                    } else {
                        loungers.push(Transform::from_translation(p).with_rotation(yaw));
                        cloths.append(&lounger_cloth, place);
                    }
                    patch(
                        p + water.sun.with_y(0.0) * (-0.12 - lift),
                        turn,
                        Vec2::new(0.52, 1.25) * (1.0 + 0.25 * lift),
                    );
                }
                // A parasol between every other pair: the rest lie in the sun.
                if seed % 2 == 0 {
                    continue;
                }
                let (pole, canopy) = if roll < 0.35 { &down } else { &up };
                let p = at + turn * Vec3::new(0.0, 0.0, -0.35);
                let p = p.with_y(ground.height(p.x, p.z) - 0.02);
                let lean = Quat::from_rotation_z((roll - 0.6) * 0.12);
                let place =
                    Mat4::from_rotation_translation(lean * Quat::from_rotation_y(roll * 9.0), p);
                frames.append(pole, place);
                cloths.append(canopy, place);
                if roll >= 0.35 {
                    patch(
                        p - water.sun.with_y(0.0) * 2.6,
                        Quat::IDENTITY,
                        Vec2::splat(1.5),
                    );
                }
            }
        }
    }

    // Here and there one has gone into the sand up to its arms.
    for (k, (u, w, sunk)) in [
        (40.0_f32, -18.5_f32, 0.34_f32),
        (22.0, -10.4, 0.42),
        (34.5, -10.5, 0.30),
        (30.0, 9.4, 0.38),
    ]
    .into_iter()
    .enumerate()
    {
        let at = ground.at(u, w) - Vec3::Y * sunk;
        let turn = toward
            * Quat::from_rotation_y(1.9 * k as f32 + 0.6)
            * Quat::from_rotation_x(0.34 - 0.2 * k as f32)
            * Quat::from_rotation_z(0.5);
        let place = Mat4::from_rotation_translation(turn, at);
        loungers.push(Transform::from_translation(at).with_rotation(turn));
        cloths.append(&lounger_cloth, place);
        patch(at, turn, Vec2::new(0.55, 1.1));
    }
    let nose = toward
        * Quat::from_rotation_y(0.8)
        * Quat::from_rotation_x(-0.26)
        * Quat::from_rotation_z(-0.42);
    let mut timber = Batch::new();
    timber.append(
        &buried::boat(),
        Mat4::from_rotation_translation(nose, boat - Vec3::Y * 0.12),
    );
    patch(
        boat,
        toward * Quat::from_rotation_y(0.8),
        Vec2::new(1.5, 2.5),
    );
    let (sticks, cloth) = buried::flags(castle.with_y(ground.height(castle.x, castle.z)));
    frames.append(&sticks, Mat4::IDENTITY);
    cloths.append(&cloth, Mat4::IDENTITY);
    let mut steel = Batch::new();
    steel.append(
        &buried::sinker(),
        Mat4::from_rotation_translation(Quat::from_rotation_z(0.16), block - Vec3::Y * 0.17),
    );
    patch(block, Quat::IDENTITY, Vec2::splat(0.9));

    // The trestles the trough stands on.
    let mut s = open.0 - 6.0;
    while s < open.1 + 6.0 {
        let (_, right, _) = rail.frame(s);
        let right = right.with_y(0.0).normalize_or(Vec3::X);
        let head = rail.position(s) - Vec3::Y * 0.98;
        let mut trestle = Parts::new();
        trestle.rod(head - right * 0.75, head + right * 0.75, 0.05, 10);
        for side in [-1.0_f32, 1.0] {
            let foot = head + right * (side * 1.15);
            let foot = foot.with_y(ground.height(foot.x, foot.z) - 0.1);
            trestle.rod(head + right * (side * 0.62), foot, 0.045, 10);
            trestle.rod(
                head + right * (side * 0.62),
                head + right * (side * 0.86) + Vec3::Y * 0.62,
                0.04,
                8,
            );
            let knee = (head + right * (side * 0.62)).lerp(foot, 0.62);
            let other = (head - right * (side * 0.62)).lerp(foot - right * (side * 2.3), 0.1);
            trestle.rod(knee, other, 0.018, 6);
            trestle.turned(
                &[(0.0, 0.0), (0.22, 0.0), (0.2, 0.16), (0.0, 0.18)],
                20,
                foot,
                Quat::IDENTITY,
            );
            patch(foot, Quat::IDENTITY, Vec2::splat(0.5));
        }
        steel.append(&trestle.mesh(), Mat4::IDENTITY);
        s += BAY;
    }

    // A notice for the swimmers.
    let at = ground.at(ground.run * 0.8, 2.15);
    let tall = STANDS + 0.75;
    let facing = Quat::from_rotation_arc(Vec3::Z, -ground.along) * Quat::from_rotation_y(0.42);
    let mut post = Parts::new();
    post.rod(at - Vec3::Y * 0.2, at + Vec3::Y * (tall + 0.25), 0.03, 10)
        .block(
            Vec3::new(1.14, 0.6, 0.02),
            0.008,
            at + Vec3::Y * tall + facing * Vec3::Z * 0.03,
            facing,
        );
    frames.append(&post.mesh(), Mat4::IDENTITY);
    let mut board = Batch::new();
    let p = |x: f32, y: f32| at + Vec3::Y * tall + facing * Vec3::new(x * 0.55, y * 0.28, 0.0415);
    board.quad(
        [p(-1.0, 1.0), p(1.0, 1.0), p(1.0, -1.0), p(-1.0, -1.0)],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        facing * Vec3::Z,
    );
    patch(at, Quat::IDENTITY, Vec2::splat(0.35));

    put(buried::castle_on(&ground, castle), combed, "beach-castle");
    for bed in weed::beds(&ground, |at| free(at, 1.5)) {
        put(bed, weed::material(&water), "beach-weed");
    }

    let frame_look = plain(paint, 0xf0ece0, 0.25, 0.0);
    let cloth_look = plain(canvas, 0xffffff, 0.0, 0.75);
    for (batch, shader, name) in [
        (frames, frame_look.clone(), "beach-frames"),
        (cloths, cloth_look.clone(), "beach-canvas"),
        (steel, plain(paint, 0x6f8a86, 0.2, 0.0), "beach-trestles"),
        (timber, plain(paint, 0xe6efe8, 0.05, 0.0), "beach-boat"),
        (board, plain(notice, 0xffffff, 0.12, 0.0), "beach-notice"),
        (
            shade,
            ShaderMaterial::from_fragment(SHADE_WGSL).transparent(),
            "beach-shade",
        ),
    ] {
        for mesh in batch.finish() {
            put(mesh, shader.clone(), name);
        }
    }

    let frame = Geometry::custom(lounger_frame.clone());
    for place in loungers {
        let mut mesh = Mesh::from_shader(frame.clone(), frame_look.clone())
            .with_name("beach-frames")
            .with_cast_shadow(false);
        mesh.transform = place;
        scene.add(mesh);
    }

    // What has come off the sand, and what somebody let go of.
    let mut adrift = Vec::new();
    let mut hang = |parts: &[(&MeshData, &ShaderMaterial)], at: Vec3, turn: Quat, phase: f32| {
        let group = scene.add_group(
            "adrift",
            Transform::from_translation(at).with_rotation(turn),
        );
        for (mesh, shader) in parts {
            scene.add_mesh_to(
                group,
                Mesh::from_shader(Geometry::custom((*mesh).clone()), (*shader).clone())
                    .with_name("beach-adrift")
                    .with_cast_shadow(false),
            );
        }
        adrift.push(Adrift {
            node: group,
            at,
            turn,
            phase,
        });
    };
    for (place, phase) in hanging {
        let (_, turn, at) = place.to_scale_rotation_translation();
        hang(
            &[(&lounger_frame, &frame_look), (&lounger_cloth, &cloth_look)],
            at,
            turn,
            phase,
        );
    }
    let air = afloat::material(&water);
    let (ring, ball) = (afloat::ring(), afloat::ball());
    for k in 0..9_u32 {
        // One in three over the hollow, the rest over the parasols.
        let side = if k % 3 == 2 { 2.4 } else { -1.0 };
        let u = ground.run * (0.14 + 0.11 * k as f32);
        let w = side * (3.4 + 6.0 * hash1(k, 75));
        let level = from.y - ground.fall * u;
        // Those on the left stay low: she goes by above them.
        let high = if side < 0.0 { 0.9 } else { 2.4 };
        let at = ground.at(u, w).with_y(level + 0.1 + high * hash1(k, 76));
        let turn = Quat::from_rotation_x(k as f32) * Quat::from_rotation_y(1.7 * k as f32);
        let shape = if k % 3 == 1 { &ring } else { &ball };
        hang(&[(shape, &air)], at, turn, hash1(k, 77));
    }
    // The buoy pulls at its chain, a little over the rider's eyes.
    let high = 5.6;
    let at = block + Vec3::new(0.55, high, 0.35);
    let held = afloat::buoy(high - 0.35, Vec3::new(-0.55, 0.0, -0.35));
    hang(&[(&held, &air)], at, Quat::IDENTITY, 0.35);
    Ok(Beach {
        ground,
        water,
        sand: dunes,
        adrift,
    })
}
