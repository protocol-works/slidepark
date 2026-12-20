//! The skin over every tiled surface: the light of the swell moving on it, and what lies on the
//! tiles. Today that is thirty years of dirt, lime, rust and mould, with tiles gone from their
//! beds; in 1988 it is the glow of the lamps and the prints of wet feet.
//!
//! It is all worked out in one shader ([`skin.wgsl`](skin.wgsl)); this says where things are.

use relic::prelude::*;

use super::kit::Sheet;
use super::pools::{LONG, PLUNGE, SPLASH};
use super::roof::{LIGHT_A, LIGHT_C};
use super::signs::DEPTH;
use super::water::CAUSTIC_WGSL;
use super::whirl::{EMPTY_Y, GULPS, SECONDS};
use super::{
    Baths, DRAIN, HALL_H, HALL_X, HALL_Z, POOL_Y, ROOM_A, ROOM_C, SLOPE_Z, SPRING, VAULT, WATER_Y,
    answers, dress, lamps, mosaic, plumbing, porthole, silt, sun_dir,
};

const SKIN_WGSL: &str = include_str!("skin.wgsl");
const BASIN_WGSL: &str = include_str!("basin.wgsl");
/// What both share.
const TILES_WGSL: &str = include_str!("tiles.wgsl");
/// Where the level of the long pool stands among the uniforms of the basins' skin.
pub(super) const LEVEL: usize = 10;
/// Where the skin of the walls and floors has the seconds since the bell and the board were hit.
pub(super) const STRUCK: usize = 10;

/// Noise without a visible repeat, for the shaders of the baths.
pub(super) const NOISE_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
"#;

/// Which tiling a skin lies on. The order is the shader's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Wall,
    Dado,
    Deck,
    Small,
}

/// A wall or a floor, as the shader numbers them: four walls to a room, then floors, ceilings.
const CHANGING: f32 = 0.0;
const HALL: f32 = 4.0;
const PLUNGE_ROOM: f32 = 8.0;
const LEFT: f32 = 0.0;
const RIGHT: f32 = 1.0;
const FAR: f32 = 2.0;
const NEAR: f32 = 3.0;
const FLOOR: f32 = 20.0;
const CEILING: f32 = 24.0;

/// Where tiles are missing: the surface, the middle of the patch (along the wall and up it, or
/// `x` and `z`) and its radius.
pub(super) const GONE: [[f32; 4]; 23] = [
    [HALL + LEFT, 4.55, 1.8, 0.40],
    [HALL + LEFT, -11.0, 2.55, 0.52],
    [HALL + LEFT, -8.3, 3.6, 0.36],
    [HALL + RIGHT, -1.15, 2.6, 0.50],
    [HALL + RIGHT, 4.75, 3.25, 0.42],
    [HALL + RIGHT, -11.35, 1.75, 0.34],
    [HALL + RIGHT, -5.7, 3.6, 0.34],
    [HALL + FAR, -4.65, 2.25, 0.55],
    [HALL + FAR, 4.75, 3.2, 0.42],
    [HALL + NEAR, 5.0, 2.65, 0.40],
    [HALL + NEAR, -2.7, 3.35, 0.46],
    [CHANGING + LEFT, 6.75, 2.15, 0.34],
    [CHANGING + RIGHT, 11.6, 2.2, 0.36],
    [CHANGING + NEAR, -3.35, 1.95, 0.38],
    [PLUNGE_ROOM + LEFT, -14.1, 2.2, 0.24],
    [PLUNGE_ROOM + FAR, -2.9, 1.55, 0.28],
    [PLUNGE_ROOM + RIGHT, -17.4, 1.9, 0.26],
    [CEILING, 5.1, -2.7, 0.55],
    [CEILING, -5.15, 4.3, 0.42],
    [CEILING, 2.35, 10.9, 0.45],
    [FLOOR, 4.95, -8.75, 0.26],
    [FLOOR, 3.95, 2.35, 0.22],
    [FLOOR, 2.6, 12.45, 0.21],
];

/// The foot of a wall: the place, the way along it and the way out of it.
pub(super) struct Place {
    pub(super) foot: Vec3,
    pub(super) along: Vec3,
    pub(super) out: Vec3,
}

/// Where what has come off the patch `gone` lies: at the foot of its wall, if it is in one.
pub(super) fn below(gone: &[f32; 4]) -> Option<Place> {
    let [code, at, ..] = *gone;
    if code >= FLOOR {
        return None;
    }
    let (half, (z0, z1), _) = [ROOM_A, (HALL_X, HALL_Z, HALL_H), ROOM_C][(code / 4.0) as usize];
    let (foot, along, out) = match (code % 4.0) as u32 {
        0 => (Vec3::new(-half, 0.0, at), Vec3::Z, Vec3::X),
        1 => (Vec3::new(half, 0.0, at), Vec3::Z, Vec3::NEG_X),
        2 => (Vec3::new(at, 0.0, z0), Vec3::X, Vec3::Z),
        _ => (Vec3::new(at, 0.0, z1), Vec3::X, Vec3::NEG_Z),
    };
    Some(Place { foot, along, out })
}

/// Where something bolted to a wall lets rust down it: the wall, along it, the top of the run
/// and half its width.
const RUNS: [[f32; 4]; 27] = [
    [HALL + LEFT, -0.3, 3.22, 0.10],
    [HALL + LEFT, -5.35, 3.22, 0.12],
    [HALL + LEFT, -10.0, 3.22, 0.09],
    [HALL + RIGHT, 2.35, 3.22, 0.11],
    [HALL + RIGHT, -2.9, 3.22, 0.10],
    [HALL + RIGHT, -7.0, 3.22, 0.12],
    [HALL + FAR, -3.3, 3.22, 0.10],
    [HALL + FAR, 3.3, 3.22, 0.11],
    [CHANGING + LEFT, 11.0, 2.32, 0.10],
    [HALL + FAR, 0.12, 3.5, 0.13],
    [HALL + FAR, 2.7, 2.2, 0.22],
    [HALL + RIGHT, -4.35, 2.36, 0.10],
    [HALL + LEFT, 1.5, 2.40, 0.07],
    [HALL + LEFT, 4.1, 2.40, 0.09],
    [HALL + LEFT, -6.5, 2.40, 0.08],
    [HALL + LEFT, -8.9, 2.40, 0.10],
    [HALL + LEFT, -1.5, 0.62, 0.09],
    [HALL + LEFT, -3.2, 0.62, 0.12],
    [PLUNGE_ROOM + LEFT, -16.2, 0.80, 0.30],
    [PLUNGE_ROOM + LEFT, -15.75, 1.0, 0.12],
    [HALL + RIGHT, plumbing::VALVES[0], 1.92, 0.06],
    [HALL + RIGHT, plumbing::VALVES[1], 1.92, 0.07],
    [HALL + RIGHT, -7.0, 0.95, 0.14],
    [HALL + RIGHT, -0.6, 1.5, 0.08],
    [HALL + RIGHT, 1.05, 0.28, 0.24],
    [HALL + RIGHT, 3.3, 0.46, 0.10],
    [HALL + RIGHT, 4.5, 0.46, 0.09],
];

/// Rings of rust on the deck where a can or the foot of something stood: `x`, `z`, radius and
/// how strong.
const MARKS: [[f32; 4]; 7] = [
    [4.62, -9.45, 0.17, 0.9],
    [4.97, -9.2, 0.17, 0.5],
    [-4.15, 1.15, 0.21, 0.8],
    [3.35, 10.9, 0.14, 0.9],
    [5.45, 2.45, 0.19, 0.8],
    [-2.9, 12.9, 0.16, 0.7],
    [dress::PARASOL.x, dress::PARASOL.z, 0.23, 0.9],
];

/// Standing water on the deck today: the middle and the half extents.
const PUDDLES: [[f32; 4]; 7] = [
    [4.55, -7.75, 0.80, 0.52],
    [4.1, 1.9, 0.55, 0.85],
    [-4.0, -9.9, 0.55, 0.50],
    [-4.2, -0.75, 0.40, 0.75],
    [2.3, 4.25, 0.85, 0.42],
    [3.2, 8.05, 0.85, 0.95],
    [3.1, -13.4, 0.55, 0.40],
];

/// Where wet feet went in 1988, from and to.
const FEET: [[f32; 4]; 7] = [
    [0.35, 2.75, -3.1, 3.95],
    [-0.35, 2.75, 0.75, 7.1],
    [0.95, 2.8, 4.5, 3.75],
    [3.4, -1.6, 4.75, -5.0],
    [-3.4, -4.6, -4.0, 1.4],
    [-0.35, 8.9, 3.3, 10.3],
    [0.4, -13.9, 0.7, -9.95],
];
/// And where water was slopped over the edge.
const SLOPS: [[f32; 4]; 6] = [
    [0.0, 2.95, 1.35, 0.42],
    [3.55, -2.2, 0.36, 1.3],
    [-3.6, -5.2, 0.32, 1.5],
    [-0.15, 8.8, 0.36, 0.85],
    [0.0, -14.0, 1.5, 0.34],
    [2.0, -9.95, 1.1, 0.30],
];

/// Where the plates of the marks were that are gone: the surface, the middle, and whether they hung
/// across it.
pub(super) fn traces() -> [[f32; 4]; 2] {
    let [_, over, last] = super::marks::places();
    [(CEILING, over), (PLUNGE_ROOM + LEFT, last)].map(|(code, (frame, u, v))| {
        let at = frame.at(u, v, 0.0);
        if code == CEILING {
            [
                code,
                at.x,
                at.z,
                if frame.u.x.abs() < 0.5 { 1.0 } else { 0.0 },
            ]
        } else {
            [code, at.z, at.y, 0.0]
        }
    })
}

/// A list of places as the shader takes it.
pub(super) fn places(name: &str, list: &[[f32; 4]]) -> String {
    let rows: Vec<String> = list
        .iter()
        .map(|v| {
            format!(
                "vec4<f32>({:.4}, {:.4}, {:.4}, {:.4})",
                v[0], v[1], v[2], v[3]
            )
        })
        .collect();
    format!(
        "const {name} = array<vec4<f32>, {}>({});\n",
        rows.len(),
        rows.join(", ")
    )
}

/// What the shader has to know of the place.
pub(super) fn facts() -> String {
    let (half, rise) = VAULT;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let lamps: Vec<[f32; 4]> = lamps::lamps()
        .iter()
        .map(|(frame, u, v)| {
            let p = frame.at(*u, *v, 0.13);
            [p.x, p.y, p.z, 1.0]
        })
        .collect();
    let rooms = [
        [ROOM_A.0, ROOM_A.1.0, ROOM_A.1.1, 0.0],
        [HALL_X, HALL_Z.0, HALL_Z.1, 0.0],
        [ROOM_C.0, ROOM_C.1.0, ROOM_C.1.1, 0.0],
    ];
    let count = |name: &str, n: usize| format!("const {name}_COUNT = {n};\n");
    [
        places("ROOMS", &rooms),
        places("GONE", &GONE),
        places("TRACES", &traces()),
        format!(
            "const PLATE = vec2<f32>({:.4}, {:.4});\n",
            DEPTH.x * 0.5,
            DEPTH.y * 0.5
        ),
        places("RUNS", &RUNS),
        places("MARKS", &MARKS),
        places("PUDDLES", &PUDDLES),
        places("FEET", &FEET),
        places("SLOPS", &SLOPS),
        places("LAMPS", &lamps),
        count("GONE", GONE.len()),
        count("TRACES", traces().len()),
        count("RUN", RUNS.len()),
        count("MARK", MARKS.len()),
        count("PUDDLE", PUDDLES.len()),
        count("FEET", FEET.len()),
        count("SLOP", SLOPS.len()),
        count("LAMP", lamps.len()),
        format!(
            "const HEIGHTS = array<f32, 3>({:.3}, {:.3}, {:.3});\n",
            ROOM_A.2, HALL_H, ROOM_C.2
        ),
        lamps::lit(),
        silt::facts(),
        answers::facts(),
        format!(
            "const VAULT = vec4<f32>({:.4}, {:.4}, {:.4}, {:.4});\n",
            half,
            SPRING,
            radius,
            SPRING + rise - radius
        ),
    ]
    .concat()
}

fn rect(x: (f32, f32), z: (f32, f32)) -> [f32; 4] {
    [x.0, x.1, z.0, z.1]
}

/// What the basins' shader has to know besides: how the level falls, the slope of the long pool's
/// floor, the drain, and where the leak in the vault comes down.
fn depths() -> String {
    let four = |name: &str, v: [f32; 4]| {
        format!(
            "const {name} = vec4<f32>({:.5}, {:.5}, {:.5}, {:.5});\n",
            v[0], v[1], v[2], v[3]
        )
    };
    let leak = super::leak::foot();
    [
        four("LEVELS", [WATER_Y, EMPTY_Y, SECONDS, 0.0]),
        four("BED", [POOL_Y.0, POOL_Y.1, SLOPE_Z.0, SLOPE_Z.1]),
        four("DRAIN", [DRAIN.x, DRAIN.y, DRAIN.z, 0.0]),
        four("LEAK", [leak.x, leak.y, leak.z, 0.0]),
        places(
            "GULPS",
            &GULPS.map(|(from, long, high)| [from, long, high, 0.0]),
        ),
    ]
    .concat()
}

/// The fragment shader `own` with all that those of the skins have to use.
pub(super) fn source(own: &str) -> String {
    [&facts(), NOISE_WGSL, CAUSTIC_WGSL, TILES_WGSL, own].concat()
}

/// A film on the tiles with the fragment shader `own`.
pub(super) fn film(own: &str) -> ShaderMaterial {
    lit(ShaderMaterial::from_fragment(source(own)), 1.0, 1.0)
        .with_uniform(9, [1.0, 0.0, 0.0, 0.0])
        .transparent()
}

/// Lays what the water has left over the tiles of the basins, or over glazed `mouldings`.
pub(super) fn basin(baths: &mut Baths<'_, '_>, sheets: &[&Sheet], mouldings: bool) {
    let mut all = Sheet::new();
    for sheet in sheets {
        all.join(sheet);
    }
    let source = [
        &facts(),
        &depths(),
        &porthole::facts(),
        NOISE_WGSL,
        CAUSTIC_WGSL,
        TILES_WGSL,
        BASIN_WGSL,
    ]
    .concat();
    let shader = lit(ShaderMaterial::from_fragment(source), 1.0, 1.0)
        .with_uniform(9, [1.0, if mouldings { 1.0 } else { 0.0 }, 0.0, 0.0])
        .with_uniform(LEVEL, [WATER_Y, 0.0, 0.0, 0.0])
        .transparent();
    baths.skin("basin", all.lifted(0.004), &shader);
}

/// The places of the light in a skin's uniforms, which the shaders of the baths share.
pub(super) fn lit(shader: ShaderMaterial, strength: f32, repeats: f32) -> ShaderMaterial {
    let sun = sun_dir();
    let (ax, az) = LIGHT_A.hole();
    let (cx, cz) = LIGHT_C.hole();
    shader
        .with_uniform(0, [sun.x, sun.y, sun.z, strength])
        .with_uniform_color_hex(1, 0xfff8ee, repeats)
        .with_uniform(2, rect((-VAULT.0, VAULT.0), HALL_Z))
        .with_uniform(3, rect(ax, az))
        .with_uniform(4, rect(cx, cz))
        .with_uniform(
            5,
            [SPRING + 0.25, LIGHT_A.glass(), LIGHT_C.glass(), WATER_Y],
        )
        .with_uniform(6, rect(LONG.x, LONG.z))
        .with_uniform(7, rect(SPLASH.x, SPLASH.z))
        .with_uniform(8, rect(PLUNGE.x, PLUNGE.z))
}

/// Lays the skin over `sheet`, tiled in `material`.
pub(super) fn lay(
    baths: &mut Baths<'_, '_>,
    sheet: &Sheet,
    material: StandardMaterial,
    kind: Kind,
) {
    lay_as(baths, "dance", sheet, material, kind);
}

/// The same under a `name` of its own.
pub(super) fn lay_as(
    baths: &mut Baths<'_, '_>,
    name: &str,
    sheet: &Sheet,
    material: StandardMaterial,
    kind: Kind,
) {
    let Some(albedo) = material.albedo_map else {
        return;
    };
    let source = [
        &facts(),
        NOISE_WGSL,
        CAUSTIC_WGSL,
        TILES_WGSL,
        &mosaic::facts(),
        super::broken::WGSL,
        SKIN_WGSL,
    ]
    .concat();
    let shader = lit(
        ShaderMaterial::from_fragment(source),
        1.0,
        material.uv_scale[0],
    )
    .with_uniform(9, [1.0, kind as u8 as f32, 0.0, 0.0])
    .with_texture(0, albedo)
    .with_texture(2, baths.mats.bed)
    .with_texture(3, baths.mats.brick)
    .transparent();
    baths.skin(name, sheet.lifted(0.005), &shader);
}
