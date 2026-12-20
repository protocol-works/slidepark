//! The surface of the pools: what it mirrors, its ripples and rings, the line where it meets
//! the tiles and what floats, the funnel over the drain, and the green of the water under it.
//!
//! It is drawn over the pools as they are, which a shader cannot bend. Where the water has to bend
//! what is under it, at the funnel and before the mouth of the slide, it draws that itself.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::gates::SLOT;
use super::kit::Sheet;
use super::pools::{Basin, LONG, PLUNGE, PLUNGE_Y, SPLASH, SPLASH_Y};
use super::roof::{LIGHT_A, LIGHT_C};
use super::skin::NOISE_WGSL;
use super::slide;
use super::water::CAUSTIC_WGSL;
use super::whirl::{GULPS, HEAP, REACH, THROAT, WIDE};
use super::wrong::{UPRIGHT, Upright};
use super::{
    ARCH, Baths, DRAIN, HALL_H, HALL_X, HALL_Z, MOUTH, Mats, POOL_Y, ROOM_A, ROOM_C, SLOPE_Z,
    SPRING, VAULT, WATER_Y, sun_dir,
};

/// Places among a surface's uniforms: the funnel (level, how strongly the water turns, how far its
/// pattern has turned, how deep the dish is), the state (how deep the throat is, the time, whether
/// it is today, how high a gulp throws the water up), the air bed, the inner tube, what else
/// floats, the lane floats four by four, the ring, the board, the plug (its knock, the seconds
/// since, and where the duck is), and rings.
pub(super) const FUNNEL: usize = 0;
pub(super) const STATE: usize = 1;
pub(super) const BED: usize = 2;
pub(super) const TUBE: usize = 3;
pub(super) const GUESTS: usize = 4;
pub(super) const FLOATS: usize = 6;
pub(super) const RING: usize = 9;
pub(super) const BOARD: usize = 10;
pub(super) const PLUG: usize = 11;
pub(super) const RINGS: usize = 12;
/// How many rings there can be at once.
pub(super) const MOST_RINGS: usize = 4;
/// Where something is put that is not there.
pub(super) const AWAY: f32 = 90.0;

/// A place on the long pool as one number, or less than none if it is not there.
pub(super) fn packed(at: Vec2) -> f32 {
    const STEPS: f32 = 4095.0;
    let k =
        (at - Vec2::new(LONG.x.0, LONG.z.0)) / Vec2::new(LONG.x.1 - LONG.x.0, LONG.z.1 - LONG.z.0);
    if k.cmplt(Vec2::ZERO).any() || k.cmpgt(Vec2::ONE).any() {
        return -1.0;
    }
    let k = (k * STEPS).round();
    k.x * (STEPS + 1.0) + k.y
}

/// The force of a ring that stands for the strokes of the bell.
pub(super) const TOLLS: f32 = -1.0;

const SURFACE_WGSL: &str = include_str!("surface.wgsl");
const BELOW_WGSL: &str = include_str!("below.wgsl");
const MIRROR_WGSL: &str = include_str!("mirror.wgsl");

/// The room over a pool, as its water mirrors it.
struct Over {
    x: (f32, f32),
    z: (f32, f32),
    /// The flat ceiling, and the glass in it: its rectangle and its height.
    ceiling: f32,
    pane: ((f32, f32), (f32, f32)),
    glass: f32,
    /// Whether the glass is the hall's vault.
    vault: bool,
    /// Whether the walls have a dado; otherwise they are of the pool's tile.
    dado: bool,
}

/// What the shader needs to know of one pool.
fn facts(basin: &Basin, floor: (f32, f32), over: &Over) -> String {
    let four = |name: &str, v: [f32; 4]| {
        format!(
            "const {name} = vec4<f32>({:.5}, {:.5}, {:.5}, {:.5});\n",
            v[0], v[1], v[2], v[3]
        )
    };
    let (half, rise) = VAULT;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let sun = sun_dir();
    let leak = super::leak::foot();
    let (px, pz) = over.pane;
    let set_in = [UPRIGHT.u.0, UPRIGHT.u.1].map(|u| Upright::frame().at(u, 0.0, 0.0));
    let set_in = (set_in[0].min(set_in[1]), set_in[0].max(set_in[1]));
    let flag = |on: bool| if on { 1.0 } else { 0.0 };
    [
        four("POOL", [basin.x.0, basin.x.1, basin.z.0, basin.z.1]),
        four("BED", [floor.0, floor.1, SLOPE_Z.0, SLOPE_Z.1]),
        four("ROOM", [over.x.0, over.x.1, over.z.0, over.z.1]),
        four("PANE", [px.0, px.1, pz.0, pz.1]),
        four(
            "ROOF",
            [over.ceiling, over.glass, flag(over.vault), flag(over.dado)],
        ),
        four("VAULT", [half, SPRING, radius, SPRING + rise - radius]),
        format!("const SPRING = {SPRING:.5};\n"),
        four("SUN", [sun.x, sun.y, sun.z, 0.0]),
        four("ARCH", [ARCH.0, ARCH.1, ARCH.2, 0.0]),
        four("SET_IN", [set_in.0.z, set_in.1.z, UPRIGHT.v.0, UPRIGHT.v.1]),
        four("MOSAIC", super::mosaic::place()),
        four("DRAIN", [DRAIN.x, DRAIN.y, DRAIN.z, THROAT]),
        four("DISH", [WIDE, REACH.0, REACH.1, 0.0]),
        four("LEAK", [leak.x, leak.z, HEAP, flag(over.vault)]),
        four("MOUTH", [MOUTH.x, MOUTH.y, slide::COLLAR, MOUTH.z]),
        four("TUBE", [slide::BORE, slide::RING, SLOT, 0.0]),
        four("LAMP", [slide::LAMP.x, slide::LAMP.y, slide::LAMP.z, 0.0]),
        super::skin::places(
            "GULPS",
            &GULPS.map(|(from, long, high)| [from, long, high, 0.0]),
        ),
        super::lamps::lit(),
        super::silt::facts(),
        super::porthole::facts(),
        super::answers::on_water(),
    ]
    .concat()
}

/// One pool's surface, before anything touches it.
fn shader(basin: &Basin, floor: (f32, f32), over: &Over, skins: [TextureId; 4]) -> ShaderMaterial {
    let facts = facts(basin, floor, over);
    let source = [
        &facts,
        NOISE_WGSL,
        MIRROR_WGSL,
        SURFACE_WGSL,
        BELOW_WGSL,
        CAUSTIC_WGSL,
    ]
    .concat();
    let mut shader = ShaderMaterial::new(source)
        .with_uniform(FUNNEL, [WATER_Y, 0.0, 0.0, 0.0])
        .with_uniform(STATE, [0.0, 0.0, 1.0, 0.0])
        .with_blend_mode(BlendMode::Alpha)
        .with_double_sided(true);
    for slot in [BED, TUBE, GUESTS, GUESTS + 1, RING, BOARD] {
        shader = shader.with_uniform(slot, [AWAY, AWAY, 0.1, 0.0]);
    }
    for (slot, skin) in skins.into_iter().enumerate() {
        shader = shader.with_texture(slot, skin);
    }
    for slot in FLOATS..RING {
        shader = shader.with_uniform(slot, [-1.0; 4]);
    }
    shader.with_uniform(PLUG, [0.0, 0.0, AWAY, AWAY])
}

/// The long pool's sheet about the drain: finest at the throat, widening to the edges.
fn web() -> Sheet {
    const ROUND: u32 = 80;
    const OUT: u32 = 40;
    let (x, z) = (LONG.x, LONG.z);
    let edge = |a: f32| {
        let d = Vec2::from_angle(a);
        let along = |at: f32, lo: f32, hi: f32, d: f32| {
            if d.abs() < 1e-5 {
                f32::MAX
            } else {
                ((if d > 0.0 { hi } else { lo }) - at) / d
            }
        };
        along(DRAIN.x, x.0, x.1, d.x).min(along(DRAIN.z, z.0, z.1, d.y))
    };
    let mut turns: Vec<f32> = (0..ROUND).map(|k| k as f32 / ROUND as f32 * TAU).collect();
    turns.extend(
        [(x.0, z.0), (x.1, z.0), (x.1, z.1), (x.0, z.1)]
            .map(|(x, z)| (z - DRAIN.z).atan2(x - DRAIN.x).rem_euclid(TAU)),
    );
    turns.sort_by(f32::total_cmp);
    turns.push(turns[0] + TAU);
    let middle = Vec3::new((x.0 + x.1) * 0.5, 0.0, (z.0 + z.1) * 0.5);
    let mut sheet = Sheet::new();
    sheet.grid(turns.len() as u32 - 1, OUT, |i, j| {
        let a = turns[i as usize];
        let r = edge(a) * (j as f32 / OUT as f32).powi(2);
        let at = DRAIN.with_y(0.0) + Vec3::new(a.cos(), 0.0, a.sin()) * r;
        (at - middle, Vec3::Y, Vec2::new(at.x, at.z))
    });
    sheet
}

fn plain(basin: &Basin) -> Sheet {
    let half = Vec2::new(basin.x.1 - basin.x.0, basin.z.1 - basin.z.0) * 0.5;
    let mut sheet = Sheet::new();
    let corners = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
        .map(|(x, z)| Vec3::new(x * half.x, 0.0, z * half.y));
    sheet.quad(corners, Vec3::Y, corners.map(|p| Vec2::new(p.x, p.z)));
    sheet
}

/// The surfaces of the three pools: the long one's, the changing room's and the plunge room's.
pub(super) fn build(baths: &mut Baths<'_, '_>, mosaic: TextureId) -> Option<[NodeId; 3]> {
    let Mats {
        pool, wall, dado, ..
    } = baths.mats;
    let [pool, wall, dado] = [pool.albedo_map?, wall.albedo_map?, dado.albedo_map?];
    let gelcoat = baths.mats.gelcoat;
    let hall = Over {
        x: (-HALL_X, HALL_X),
        z: HALL_Z,
        ceiling: HALL_H,
        // The sun comes in between the solid ceilings on both sides of the vault.
        pane: ((-VAULT.0, VAULT.0), HALL_Z),
        glass: HALL_H + 0.1,
        vault: true,
        dado: true,
    };
    let room = |room: (f32, (f32, f32), f32), light: &super::roof::Lantern, dado| Over {
        x: (-room.0, room.0),
        z: room.1,
        ceiling: room.2,
        pane: light.hole(),
        glass: light.glass(),
        vault: false,
        dado,
    };
    let mut add = |name: &str, basin: &Basin, floor: (f32, f32), over: &Over, sheet: Sheet| {
        // Only the long pool has a slide, and only the first a mosaic over it.
        let own = if over.vault { gelcoat } else { mosaic };
        let shader = shader(basin, floor, over, [pool, own, wall, dado]);
        let at = Vec3::new(
            (basin.x.0 + basin.x.1) * 0.5,
            WATER_Y,
            (basin.z.0 + basin.z.1) * 0.5,
        );
        let node = baths.scene.add(
            Mesh::from_shader(Geometry::custom(sheet.finish().pop()?), shader)
                .with_name(name)
                .with_position(at)
                .with_cast_shadow(false),
        );
        baths.probe_lit.push(node);
        Some(node)
    };
    Some([
        add("long-water", &LONG, POOL_Y, &hall, web())?,
        add(
            "splash-water",
            &SPLASH,
            (SPLASH_Y, SPLASH_Y),
            &room(ROOM_A, &LIGHT_A, true),
            plain(&SPLASH),
        )?,
        add(
            "plunge-water",
            &PLUNGE,
            (PLUNGE_Y, PLUNGE_Y),
            &room(ROOM_C, &LIGHT_C, false),
            plain(&PLUNGE),
        )?,
    ])
}

/// How a loose thing lies on the water: the outline the surface draws an edge round.
#[derive(Clone, Copy)]
pub(super) enum Outline {
    /// Outer and inner radius; the inner one is zero if it has no hole.
    Round(f32, f32),
    /// Half the length of a board.
    Board(f32),
}

impl Outline {
    /// How far it reaches from its middle.
    pub(super) fn reach(self) -> f32 {
        match self {
            Self::Round(outer, _) => outer,
            Self::Board(half) => half,
        }
    }

    /// The outline of a thing at `at` as the shader takes it.
    pub(super) fn slot(self, at: &Transform) -> [f32; 4] {
        let p = at.position;
        match self {
            Self::Round(outer, inner) => [p.x, p.z, outer, inner],
            Self::Board(half) => [p.x, p.z, half, -8.0 - yaw(at.rotation)],
        }
    }
}

/// Which way a thing's long side lies.
pub(super) fn yaw(turn: Quat) -> f32 {
    let along = turn * Vec3::Z;
    along.x.atan2(along.z)
}
