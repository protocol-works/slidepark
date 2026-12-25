//! Time left standing in the air. Once somebody has turned a wheel, the moments that a take has gone
//! through stay where they were, as things: the diver all along the way to the water, the crown inside
//! itself, every page of the gust along its own way, the key in an arc. They are dyed as film is, and
//! bear nobody. When all three takes stand still they open like a fan, and turn as one.
//!
//! And when the way out is open, the afternoon lets go: what the wind had goes up into the reel.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::crown::sheet_of_it;
use super::deck::{airbed, sheet_of_paper};
use super::gust::{self, HATS, PAGES};
use super::mats::Works;
use super::plan::{Bay, LEDGE, WAY_OUT, ease};
use super::splash::HIDDEN;
use super::state::Cutting;
use super::take::{self, ENTRY};
use super::{fittings, tower};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

/// Pictures of the diver from the board to the water, and how many of these there are side by side
/// once the fan is open.
const DIVES: usize = 14;
const ARMS: usize = 6;
/// When the diver leaves the board, and when they meet the water.
const DIVE: (f32, f32) = (3.02, 4.98);
/// The crowns inside the crown.
const CROWNS: usize = 5;
/// Pictures of every page and every hat, from when to when.
const FLUTTERS: usize = 8;
const FLIES: (f32, f32) = (6.9, 9.3);
/// Pictures of the key on its way down, and how many ways there are when the fan is open.
const KEYS: usize = 9;
const WAYS: usize = 7;
/// Pictures of the airbed along the way that it came down.
const BEDS: usize = 9;
/// How many pages and keys come first when the afternoon lets go, from behind whoever has opened the chain, and
/// how long they take past them, into the mouth of the slide and out again over their head.
const FIRST: (u32, usize) = (15, 4);
const PAST: f32 = 4.6;
/// How long after the keys the pages come, and how long after each other: closer than that they flicker past the
/// edge of the eye.
const LATE: f32 = 0.5;
const APART: f32 = 0.20;
/// What the pages turn round.
const EYE: Vec3 = Vec3::new(1.9, 0.0, -4.3);

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Echo {
    /// The later ones and the earlier ones, which are thinner.
    divers: [NodeId; 2],
    crowns: NodeId,
    pages: [NodeId; 2],
    hats: NodeId,
    keys: NodeId,
    beds: NodeId,
}

/// The dye of what is `k` of the way back in time, in linear light: amber at first, then rose, then
/// violet, and the blue of the night at last.
pub fn dye(k: f32) -> [f32; 3] {
    const DYES: [Vec3; 4] = [
        Vec3::new(1.0, 0.62, 0.20),
        Vec3::new(1.0, 0.22, 0.24),
        Vec3::new(0.52, 0.16, 0.86),
        Vec3::new(0.08, 0.50, 0.86),
    ];
    let at = k.clamp(0.0, 1.0) * (DYES.len() - 1) as f32;
    let low = (at as usize).min(DYES.len() - 2);
    DYES[low].lerp(DYES[low + 1], at - low as f32).to_array()
}

/// Which of `many` comes when: those far apart first, so that a few already show the whole way.
fn turn_of(index: usize, many: usize) -> f32 {
    let bits = usize::BITS - (many - 1).leading_zeros();
    let turned = (index + many / 2).rem_euclid(many).reverse_bits() >> (usize::BITS - bits);
    turned as f32 / (1 << bits) as f32
}

/// Which picture is number `slot` of the `late` half of all rows of `many`, or of the early one.
const fn half(slot: usize, many: usize, late: bool) -> usize {
    let own = many / 2;
    slot / own * many + slot % own + if late { own } else { 0 }
}

/// How large picture `index` of `many` is, that was taken at `then`, when it is `now` and the room has
/// come so far with its pictures of the past.
fn shown(index: usize, many: usize, then: f32, now: f32, past: f32) -> f32 {
    ease(now - then, 0.02, 0.14) * ease(past * 1.12 - turn_of(index, many), 0.0, 0.12)
}

/// The picture of a bathing costume, striped all the way round, with nobody in it: from the seams of its
/// short legs to its shoulders, and a strap over each of these.
fn costume() -> Parts {
    let mut parts = Parts::new();
    // Rings round a line of middles, so and so wide across and deep, smoothly from one to the next.
    let mut tube = |across: u32, along: u32, stops: &[(Vec3, Vec2)]| {
        parts.sheet(across, along, |u, v| {
            let last = stops.len() - 1;
            let at = v * last as f32;
            let low = (at as usize).min(last - 1);
            let get = |n: usize| stops[n.min(last)];
            let (a, b, c, d) = (
                get(low.saturating_sub(1)),
                get(low),
                get(low + 1),
                get(low + 2),
            );
            let k = at - low as f32;
            let blend = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (c - a) * k
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * k * k
                    + (3.0 * b - a - 3.0 * c + d) * k * k * k)
            };
            let x = blend(a.0.x, b.0.x, c.0.x, d.0.x);
            let y = blend(a.0.y, b.0.y, c.0.y, d.0.y);
            let wide = blend(a.1.x, b.1.x, c.1.x, d.1.x);
            let deep = blend(a.1.y, b.1.y, c.1.y, d.1.y);
            let (s, c) = (u * TAU).sin_cos();
            // The stripes go round it.
            (Vec3::new(x + s * wide, y, c * deep), [y * 2.6, u * 0.8])
        });
    };
    let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
    tube(
        18,
        10,
        &[
            (at(0.0, -0.10), Vec2::new(0.120, 0.080)),
            (at(0.0, 0.00), Vec2::new(0.178, 0.122)),
            (at(0.0, 0.14), Vec2::new(0.156, 0.102)),
            (at(0.0, 0.28), Vec2::new(0.172, 0.112)),
            (at(0.0, 0.42), Vec2::new(0.186, 0.108)),
            (at(0.0, 0.50), Vec2::new(0.160, 0.088)),
        ],
    );
    for side in [-1.0_f32, 1.0] {
        tube(
            12,
            4,
            &[
                (at(side * 0.106, -0.27), Vec2::new(0.092, 0.104)),
                (at(side * 0.096, -0.14), Vec2::new(0.090, 0.108)),
                (at(side * 0.080, 0.00), Vec2::new(0.084, 0.104)),
            ],
        );
    }
    for side in [-1.0_f32, 1.0] {
        // Its strap, a band from the front over the shoulder to the back.
        parts.sheet(2, 10, |u, v| {
            let (s, c) = (PI * v).sin_cos();
            let x = side * (0.105 + 0.045 * (u - 0.5));
            (
                Vec3::new(x, 0.485 + 0.105 * s, 0.092 * c),
                [0.02, 0.1 + 0.1 * u],
            )
        });
    }
    parts
}

/// Builds them, out of sight.
pub fn build(works: &mut Works<'_>, paper: StandardMaterial) -> Echo {
    let m = works.m;
    let mut many = |mesh: Parts, look: StandardMaterial, count: usize, name: &str, mirrored| {
        works.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(mesh.mesh()), look, count)
                .with_name(name)
                .with_pickable(false)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_reflect_in_mirrors(mirrored)
                .with_frustum_culled(false),
        )
    };
    // As a slide is with light behind it: it shines a little by itself, most at its edges.
    let gel = |look: StandardMaterial, dense: f32, glow: f32, rim: f32| {
        let mut look = look
            .with_double_sided(true)
            .with_roughness(0.55)
            .with_emissive(glow)
            .with_rim(rim)
            .transparent(dense);
        // One sees the front of each and not all of it at once.
        look.depth_write = true;
        look
    };
    let cloth = m.canvas.with_normal_scale(0.0);
    let cloth = match cloth.albedo_map {
        Some(map) => cloth.with_emissive_map(map),
        None => cloth,
    };
    let count = DIVES * ARMS / 2;
    let divers = [(0.50, 0.26), (0.20, 0.16)].map(|(dense, glow)| {
        many(
            costume(),
            gel(cloth, dense, glow, 0.25),
            count,
            "cutting-dives",
            true,
        )
    });
    let veil = StandardMaterial::from_hex(0xffffff);
    let crowns = many(
        sheet_of_it(230, 12),
        gel(veil, 0.17, 0.16, 0.7).with_roughness(0.2),
        CROWNS,
        "cutting-crowns",
        true,
    );
    let paper = match paper.albedo_map {
        Some(map) => paper
            .with_emissive_map(map)
            .with_translucency(0.0, 0xffffff),
        None => paper,
    };
    let pages = [(0.42, 0.30), (0.24, 0.24)].map(|(dense, glow)| {
        many(
            sheet_of_paper(4, 3),
            // Each side has a print of its own, and nobody reads one through the other.
            gel(paper, dense, glow, 0.7).with_double_sided(false),
            PAGES * FLUTTERS / 2,
            "cutting-flutters",
            false,
        )
    });
    let hats = many(
        super::deck::hat(20),
        gel(StandardMaterial::from_hex(0xf4d08a), 0.30, 0.3, 0.7),
        HATS * FLUTTERS,
        "cutting-hats",
        false,
    );
    let (brass, _) = fittings::key_parts();
    let gold = StandardMaterial::from_hex(0xffffff)
        .with_metallic(0.20)
        .with_roughness(0.45)
        // Any brighter, and by day nothing is left of its colour.
        .with_emissive(0.26)
        .with_rim(0.2);
    let keys = many(brass, gold, KEYS * WAYS, "cutting-keys", false);
    let beds = many(
        airbed(16, 8),
        // Without its stripes, and thin: the airbed that is there is the only one that looks like one.
        gel(veil, 0.13, 0.12, 0.0),
        BEDS,
        "cutting-beds",
        true,
    );
    Echo {
        divers,
        crowns,
        pages,
        hats,
        keys,
        beds,
    }
}

/// Where the first of what the afternoon lets go of is, `k` of its way: from behind whoever stands at the
/// chain, past their shoulders into the mouth of the slide, up in there and out again over their head, and from
/// there to where all the rest of it goes.
fn led_round(own: u32, k: f32) -> Vec3 {
    let side = if own.is_multiple_of(2) { -1.0 } else { 1.0 };
    let off = 0.12 * shash(own, 77);
    // Nor do they all come past at one height.
    let high = 0.5 * shash(own, 78);
    let way = [
        Vec3::new(side * (1.5 + off), 1.1 + high, 3.4),
        Vec3::new(side * (0.95 + off), 1.35 + high, 1.6),
        Vec3::new(side * (0.55 + 0.5 * off), 1.45 + 0.7 * high, 0.2),
        Vec3::new(side * 0.32, 1.20 + off, -0.70),
        Vec3::new(side * 0.10, 1.60, -1.20),
        Vec3::new(side * -0.12, 1.95, -0.55),
        Vec3::new(side * -0.30 + off, 2.35, 0.50),
        Vec3::new(side * -0.60, 2.70, 1.90),
        Vec3::new(side * -0.90, 2.70, 3.40),
    ];
    WAY_OUT + through(&way, k)
}

/// Where a smooth line through all of `way` is a share `k` along it.
fn through(way: &[Vec3], k: f32) -> Vec3 {
    let last = way.len() - 1;
    let at = k.clamp(0.0, 1.0) * last as f32;
    let low = (at as usize).min(last - 1);
    let get = |n: usize| way[n.min(last)];
    let (a, b, c, d) = (
        get(low.saturating_sub(1)),
        get(low),
        get(low + 1),
        get(low + 2),
    );
    let f = at - low as f32;
    0.5 * (2.0 * b
        + (c - a) * f
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
        + (3.0 * b - a - 3.0 * c + d) * f * f * f)
}

/// Where what flies on is once the afternoon lets go: on one long screw, from round whoever stands up
/// by the slide through the gate and up into the reel. `k` is how far along it, and `round` where on it.
fn screw(k: f32, round: f32) -> Vec3 {
    const WAY: [(Vec3, f32); 6] = [
        (Vec3::new(2.6, 3.6, -5.0), 3.9),
        (Vec3::new(1.6, 4.9, -2.2), 3.0),
        (Vec3::new(1.0, 5.0, 1.4), 2.1),
        (Vec3::new(1.0, 9.0, 9.5), 3.4),
        (Vec3::new(1.0, 19.0, 13.3), 4.6),
        (Vec3::new(1.0, 35.0, 13.3), 1.3),
    ];
    let at = k.clamp(0.0, 1.0) * (WAY.len() - 1) as f32;
    let low = (at as usize).min(WAY.len() - 2);
    let get = |n: isize| WAY[(low as isize + n).clamp(0, WAY.len() as isize - 1) as usize];
    let f = at - low as f32;
    // Smooth through all of them.
    let (a, b, c, d) = (get(-1), get(0), get(1), get(2));
    let through = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, f: f32| {
        0.5 * (2.0 * b
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    let middle = through(a.0, b.0, c.0, d.0, f);
    let ahead = (through(a.0, b.0, c.0, d.0, f + 0.05) - middle).normalize_or(Vec3::Y);
    let wide = b.1 + (c.1 - b.1) * f * f * (3.0 - 2.0 * f);
    let side = ahead
        .cross(Vec3::new(0.35, 0.1, -0.93))
        .normalize_or(Vec3::X);
    let turn = Quat::from_axis_angle(ahead, round + 13.0 * k);
    middle + turn * side * wide
}

/// Where thing number `own` that the wind had is, `since` seconds after the afternoon has let go, and
/// how large, when `from` is where it hung.
pub fn let_go(own: u32, from: (Pose3, f32), since: f32) -> (Pose3, f32) {
    if since <= 0.0 {
        return from;
    }
    // One after the other, those that hang highest in the list last.
    let k = ease(since - 1.6 * hash(own, 71), 0.0, 4.2);
    let far = (own as f32 * 0.618_034 + 0.020 * (since - 2.0).max(0.0)).fract();
    let whole = ease(far, 0.0, 0.05) * (1.0 - ease(far, 0.93, 1.0));
    // Two threads of them, one across from the other.
    let thread = PI * (own % 2) as f32 + 0.16 * shash(own, 73);
    let at = screw(far, TAU * 0.038 * since + thread);
    let turn = Quat::from_axis_angle(
        Vec3::new(shash(own, 74), 0.6, shash(own, 75)).normalize_or(Vec3::Y),
        0.5 * since + TAU * hash(own, 76),
    );
    let (pose, size) = from;
    if own < FIRST.0 {
        // They are off at once, one after the other, and join the rest later.
        let late = LATE + APART * own as f32;
        let goes = (since - late) / PAST;
        let k = ease(since - late, 0.0, 0.9);
        let near = led_round(own, (goes - 0.09).max(0.0) / 0.91);
        let joins = ease(goes, 0.92, 1.5);
        let to = pose.position.lerp(near, k).lerp(at, joins);
        let size = size + (0.62 - size) * k;
        return (
            Pose3::new(to, pose.rotation.slerp(turn, k)),
            size + (whole.max(0.3) - size) * joins,
        );
    }
    let to = Pose3::new(pose.position.lerp(at, k), pose.rotation.slerp(turn, k));
    (to, size + (whole.max(size * (1.0 - k)) - size) * k)
}

impl Echo {
    /// Draws them as `room` has them.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let (past, fan, spin) = (room.past(), room.fan(), room.spin());
        scene.set_visible(self.beds, room.trail().max(room.ahead()) > 0.01);
        let mut put = |node: NodeId, own: &mut dyn FnMut(usize) -> Option<(Pose3, Vec3, f32)>| {
            let Some(mesh) = scene.instanced_mesh_mut(node) else {
                return;
            };
            for slot in 0..mesh.instance_count() {
                let own = own(slot);
                let own = own.filter(|(_, size, _)| size.max_element() > 0.01);
                let Some((pose, size, back)) = own else {
                    if mesh.matrix_at(slot) != Some(HIDDEN) {
                        mesh.set_matrix_at(slot, HIDDEN);
                    }
                    continue;
                };
                // Nobody has one in the face: it makes itself small, and is gone before it is a toy.
                let near = if room.let_go() > 0.0 {
                    (0.2, 0.7)
                } else {
                    (0.7, 1.9)
                };
                let near = ease(room.near(pose.position), near.0, near.1);
                let small = near * ease(near, 0.10, 0.35);
                let at = if small < 0.2 {
                    HIDDEN
                } else {
                    let size = size * small;
                    Mat4::from_scale_rotation_translation(size, pose.rotation, pose.position)
                };
                mesh.set_matrix_at(slot, at);
                mesh.set_color_at(slot, dye(back));
            }
        };

        // The diver. The fan stands over the water, so that the way up goes on under it.
        let t = room.shown(Bay::Pool);
        let dive = |slot: usize| {
            let (arm, index) = (slot / DIVES, slot % DIVES);
            if arm > 0 && fan < 0.01 {
                return None;
            }
            let k = index as f32 / (DIVES - 1) as f32;
            let then = DIVE.0 + (DIVE.1 - DIVE.0) * k;
            // Few enough of them that one counts them, until there is room for all.
            let some = if index % 2 == 1 {
                1.0
            } else {
                ease(fan, 0.0, 0.4)
            };
            let size = shown(index, DIVES, then, t, past) * some;
            let pose = take::diver(then);
            let turn = Quat::from_rotation_y(spin + fan * TAU * arm as f32 / ARMS as f32);
            let off = pose.position - ENTRY;
            let up = fan * (1.25 + 0.5 * k);
            let at = ENTRY + turn * off + Vec3::Y * up;
            Some((
                Pose3::new(at, turn * pose.rotation),
                Vec3::splat(size * (0.72 + 0.24 * k)),
                1.0 - k,
            ))
        };
        for (which, node) in self.divers.into_iter().enumerate() {
            put(node, &mut |slot| dive(half(slot, DIVES, which == 0)));
        }
        put(self.crowns, &mut |slot| {
            let k = slot as f32 / (CROWNS - 1) as f32;
            let then = 5.32 + 0.98 * k;
            let size = shown(slot, CROWNS, then, t, past);
            let (wide, high) = take::crown(then)?;
            // Each comes up out of the last, as the leaves of a bud do, over the middle of the water and
            // inside of what one climbs.
            let up = fan * (1.0 - k) * 2.3;
            let turn = Quat::from_rotation_y(spin * (1.0 + 0.5 * (1.0 - k)) + 0.4 * slot as f32);
            let grows = (0.80 - 0.42 * fan * (1.0 - k)) * size;
            // Whoever comes near has none of it in the face.
            let apart = room.apart(ENTRY);
            let grows = grows * ease(apart - 1.35 * wide * grows, 0.0, 0.9);
            let size = Vec3::new(wide, high * 0.55, wide) * grows;
            Some((
                Pose3::new(ENTRY + Vec3::Y * up, turn),
                size,
                0.15 + 0.8 * (1.0 - k),
            ))
        });

        // What the wind has. It winds up round the middle of the deck, further the higher it is.
        let t = room.shown(Bay::Deck);
        let gone = room.let_go();
        let wound = |pose: Pose3, k: f32| {
            let high = pose.position.y - LEDGE;
            let turn = Quat::from_rotation_y(spin + fan * (0.34 * high + 0.5 * (1.0 - k)));
            let off = (pose.position - EYE).with_y(0.0) * (1.0 + 0.18 * fan);
            let at = EYE + turn * off + Vec3::Y * (LEDGE + high * (1.0 + 0.75 * fan) + 0.5 * fan);
            Pose3::new(at, turn * pose.rotation)
        };
        let then = |k: f32| FLIES.0 + (FLIES.1 - FLIES.0) * k;
        let flutter = |slot: usize| {
            let (own, index) = (slot / FLUTTERS, slot % FLUTTERS);
            let k = index as f32 / (FLUTTERS - 1) as f32;
            let size = shown(index, FLUTTERS, then(k), t, past);
            let (pose, whole) = gust::page(own, then(k))?;
            let from = (wound(pose, k), whole * size * (0.52 + 0.33 * k));
            let (pose, size) = let_go(slot as u32 + 100, from, gone);
            Some((pose, Vec3::splat(size), 1.0 - k))
        };
        for (which, node) in self.pages.into_iter().enumerate() {
            put(node, &mut |slot| flutter(half(slot, FLUTTERS, which == 0)));
        }
        put(self.hats, &mut |slot| {
            let (own, index) = (slot / FLUTTERS, slot % FLUTTERS);
            let k = index as f32 / (FLUTTERS - 1) as f32;
            let size = shown(index, FLUTTERS, then(k), t, past) * ease(then(k), 6.6, 7.4);
            let from = Vec3::new(0.4 + own as f32, LEDGE + 1.6, -5.4);
            let pose = wound(gust::hat(own, from, then(k)), k);
            let (pose, size) = let_go(slot as u32 + 900, (pose, size * (0.7 + 0.2 * k)), gone);
            Some((pose, Vec3::splat(size), 1.0 - k))
        });

        // The airbed along the way it came down, from the last up to the first.
        let (trail, ahead) = (room.trail(), room.ahead());
        put(self.beds, &mut |slot| {
            let k = slot as f32 / (BEDS - 1) as f32;
            let then = gust::trail(k);
            let own = ease(trail * 1.5 - 0.5 * k, 0.0, 1.0) * ease(t - then, 0.05, 0.3);
            // And where it will go, the other way round, for whoever leaves it hanging. None of them lies on the
            // water or low over it, where from the hall it would look like an airbed that is there.
            let pose = room.bed_at(then);
            let own = own.max(ease(ahead * 1.5 - 0.5 * (1.0 - k), 0.0, 1.0));
            let own = own * ease(pose.position.y, 2.1, 2.5);
            Some((pose, Vec3::splat(own * (0.86 - 0.22 * k)), k))
        });

        // The key. Whoever has taken it out of its moment has that moment, and so it stays.
        let t = room.shown(Bay::Tower).max(room.took());
        let falls = tower::falls();
        put(self.keys, &mut |slot| {
            let (way, index) = (slot / KEYS, slot % KEYS);
            if way > 0 && fan < 0.01 {
                return None;
            }
            let k = index as f32 / (KEYS - 1) as f32;
            let then = falls.0 + (falls.1 - falls.0) * k;
            let pose = tower::key(then)?;
            if way == 0 && index < FIRST.1 && gone > 0.0 {
                // The first four lead the pages.
                let k = (gone - 0.22 * index as f32) / PAST;
                let at = led_round(index as u32 + 40, k.max(0.0));
                let size = ease(k, 0.0, 0.08) * (1.0 - ease(k, 0.90, 1.0));
                let turn = Quat::from_rotation_y(1.7 * gone + index as f32);
                return Some((
                    Pose3::new(at, turn),
                    Vec3::splat(2.1 * size),
                    0.13 * index as f32,
                ));
            }
            let size = shown(index, KEYS, then, t, past);
            // None of them where the key itself can be had: nobody shall reach for the wrong one.
            let real = tower::key(tower::REACHED)?.position;
            let clear = 1.0 - ease(fan, 0.0, 0.3);
            let size = if gone <= 0.0 && pose.position.distance(real) < 1.0 {
                size * (1.0 - clear)
            } else {
                size
            };
            let foot = tower::key(falls.1)?.position;
            let turn = Quat::from_rotation_y(fan * (TAU * way as f32 / WAYS as f32) - spin);
            let at = foot + turn * (pose.position - foot) * (1.0 + 0.1 * fan) + Vec3::Y * fan * 0.9;
            let glints = Quat::from_rotation_y(2.0 * PI * k);
            Some((
                Pose3::new(at, turn * glints * pose.rotation),
                Vec3::splat(size * 2.1),
                0.4 * (1.0 - k),
            ))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_come_first_and_all_at_last() {
        let count = |past: f32| {
            (0..DIVES)
                .filter(|index| shown(*index, DIVES, 3.0, 9.0, past) > 0.5)
                .count()
        };
        assert_eq!(count(0.0), 0);
        assert!((4..=8).contains(&count(0.34)), "{}", count(0.34));
        assert_eq!(count(1.0), DIVES);
    }

    #[test]
    fn what_flies_up_goes_through_the_gate() {
        for own in 0..60 {
            let mut last = None;
            for k in 0..=400 {
                let at = screw(k as f32 / 400.0, own as f32 * 0.105);
                if let Some(last) = last.replace(at) {
                    let (low, high): (Vec3, Vec3) = if last.z < at.z {
                        (last, at)
                    } else {
                        (at, last)
                    };
                    if low.z < 0.0 && high.z >= 0.0 {
                        let (left, right, over) = super::super::plan::GATE;
                        assert!((left + 0.3..right - 0.3).contains(&at.x), "{at}");
                        assert!((0.4..over - 0.2).contains(&at.y), "{at}");
                    }
                }
            }
        }
    }
}
