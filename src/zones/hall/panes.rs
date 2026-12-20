//! The band of windows high in the west wall, half below the ground outside: the openings, their
//! steel, the dirty glass, and what throws the shadow of all this when the sun is there. Where the
//! sun stands is in [`sun`](super::sun).

use relic::prelude::*;

use super::geo::{Sheets, hash};
use super::paint::Paint;
use super::{BACK, HALF_X, NEAR, SLAB};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;

/// How many windows there are, from one middle to the next, how wide each is, and the first middle.
pub(super) const COUNT: usize = 5;
pub(super) const PITCH: f32 = 2.24;
pub(super) const WIDE: f32 = 1.9;
pub(super) const FIRST: f32 = -7.15;
/// The lower and the upper edge of them all, inside.
pub(super) const SILL: f32 = 1.92;
pub(super) const HEAD: f32 = 3.0;
/// How deep the wall is as far as the glass, how far behind that its outside is, and by how much the
/// sill rises towards the glass.
const DEEP: f32 = 0.3;
const OUTSIDE: f32 = 0.42;
const RISE: f32 = 0.1;
/// Panes across one window, and how far down the bar between its two rows is.
const PANES: usize = 4;
const TRANSOM: f32 = 0.36;

/// Where window `k` begins and ends along Z.
pub(super) fn span(k: usize) -> (f32, f32) {
    let middle = FIRST + PITCH * k as f32;
    (middle - WIDE * 0.5, middle + WIDE * 0.5)
}

/// Calls `piece` with every rectangle of the west wall between `low` and `high` that is no window:
/// from where to where along Z, and from where to where up. Neighbours meet corner to corner.
pub(super) fn around(low: f32, high: f32, mut piece: impl FnMut((f32, f32), (f32, f32))) {
    let mut stops = vec![BACK];
    for k in 0..COUNT {
        let (a, b) = span(k);
        stops.extend([a, b]);
    }
    stops.push(NEAR);
    for (c, along) in stops.windows(2).enumerate() {
        for (r, up) in [low, SILL, HEAD, high].windows(2).enumerate() {
            if c % 2 == 0 || r != 1 {
                piece((along[0], along[1]), (up[0], up[1]));
            }
        }
    }
}

/// The wall above the dado, and the reveals.
pub(super) fn wall(bare: &mut Sheets, low: f32) {
    around(low, SLAB, |(a, b), (lo, hi)| {
        bare.flat(
            Vec3::new(-HALF_X, lo, b),
            Vec3::Z * (a - b),
            Vec3::Y * (hi - lo),
            Vec2::new(NEAR - b, -lo),
        );
    });
    let out = -HALF_X - DEEP;
    for k in 0..COUNT {
        let (a, b) = span(k);
        let across = Vec3::X * DEEP;
        let from = |u: f32| Vec2::new(u, -SILL);
        // The sill slopes down into the room, so that what runs down the glass runs off.
        bare.flat(
            Vec3::new(-HALF_X, SILL, a),
            Vec3::new(-DEEP, RISE, 0.0),
            Vec3::Z * (b - a),
            from(a),
        )
        .flat(
            Vec3::new(out, HEAD, a),
            across,
            Vec3::Z * (b - a),
            from(a + 1.0),
        )
        .flat(
            Vec3::new(out, SILL, a),
            across,
            Vec3::Y * (HEAD - SILL),
            from(a),
        )
        .flat(
            Vec3::new(-HALF_X, SILL, b),
            -across,
            Vec3::Y * (HEAD - SILL),
            from(b),
        );
    }
}

/// The steel of all five: four panes by two, one of the upper ones ajar, a blind that hangs by one
/// end, and a board where a pane has gone.
fn steel(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let (mut bars, mut wood) = (Parts::new(), Parts::new());
    let x = -HALF_X - DEEP + 0.03;
    let low = SILL + RISE;
    for k in 0..COUNT {
        let (a, b) = span(k);
        for p in 0..=PANES {
            let t = p as f32 / PANES as f32;
            let wide = if p == 0 || p == PANES { 0.05 } else { 0.034 };
            let z = a + wide * 0.5 + (b - a - wide) * t;
            bars.cuboid(
                Vec3::new(0.04, HEAD - low, wide),
                Vec3::new(x, (HEAD + low) * 0.5, z),
                Quat::IDENTITY,
            );
        }
        for (y, high) in [
            (low + 0.02, 0.05),
            (HEAD - TRANSOM, 0.036),
            (HEAD - 0.022, 0.044),
        ] {
            bars.cuboid(
                Vec3::new(0.044, high, b - a),
                Vec3::new(x, y, (a + b) * 0.5),
                Quat::IDENTITY,
            );
        }
        // A stay and its peg on every other upper pane.
        let z = a + (b - a) * 0.375;
        bars.rod(
            Vec3::new(x + 0.03, HEAD - TRANSOM + 0.02, z),
            Vec3::new(x + 0.14, HEAD - TRANSOM - 0.05, z + 0.02),
            0.007,
            6,
        );
    }
    // The blind: slats on two tapes, one of which has let go.
    let (a, b) = span(3);
    for k in 0..7 {
        let t = k as f32 / 6.0;
        let drop = 0.1 + 0.085 * k as f32;
        let lean = 0.1 + 0.3 * t;
        let turn = Quat::from_rotation_x(-lean) * Quat::from_rotation_z(0.75);
        bars.cuboid(
            Vec3::new(0.05, 0.0025, b - a - 0.12),
            Vec3::new(x + 0.09, HEAD - drop - 0.14 * t, (a + b) * 0.5),
            turn,
        );
    }
    let (a, b) = span(1);
    let wide = (b - a) / PANES as f32;
    wood.block(
        Vec3::new(0.014, HEAD - low - TRANSOM + 0.06, wide + 0.05),
        0.003,
        Vec3::new(x + 0.03, (HEAD - TRANSOM + low) * 0.5, b - wide * 1.5),
        Quat::from_rotation_x(0.03),
    );
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let rust = paint.rust.with_color_hex(0x8d938c);
    vec![
        bars.spawn(scene, rust, "panes-steel", still),
        wood.spawn(scene, paint.wood, "panes-board", still),
    ]
}

/// The outside of the room as the sun meets it: a skin with the windows in it, and the weeds that
/// stand against the glass. Nobody sees either; the shadow map does.
pub(super) fn outside(scene: &mut Scene) {
    let mut skin = Sheets::new();
    let x = -HALF_X - OUTSIDE;
    // Much longer than the room: the tubes that begin and end in it are not for the sun either.
    let (first, last) = (BACK - 15.0, NEAR + 15.0);
    around(-0.6, SLAB + 0.2, |(a, b), (lo, hi)| {
        let a = if a == BACK { first } else { a };
        let b = if b == NEAR { last } else { b };
        let up = Vec3::Y * (hi - lo);
        skin.flat(Vec3::new(x, lo, a), Vec3::Z * (b - a), up, Vec2::ZERO);
    });
    skin.flat(
        Vec3::new(x, SLAB + 0.2, last),
        Vec3::X * (2.0 * HALF_X + 2.0 * OUTSIDE),
        Vec3::Z * (first - last),
        Vec2::ZERO,
    );
    let mut mesh = skin.finish().into_iter();
    let dark = plain(0x101010, 1.0, 0.0);
    let mut add = |mesh: MeshData, name: &str| {
        scene.add(Mesh::new(Geometry::custom(mesh), dark).with_name(name));
    };
    let none = || MeshData::new(Vec::new(), Vec::new());
    add(mesh.next().unwrap_or_else(none), "panes-outside");
    add(weeds(), "panes-weeds");
}

/// Stems and leaves outside, low down, facing the sun.
fn weeds() -> MeshData {
    let mut sheet = Sheets::new();
    for k in 0..COUNT as i32 {
        let (a, b) = span(k as usize);
        for n in 0..15 {
            let h = |salt: u32| hash(k, n, 700 + salt);
            let z = a + (b - a) * h(0);
            let x = -HALF_X - OUTSIDE - 0.05 - 0.3 * h(1);
            let tall = 0.2 + 0.62 * h(2) * h(2) + if n < 3 { 0.18 } else { 0.0 };
            let wide = if h(3) < 0.3 {
                0.055
            } else {
                0.012 + 0.012 * h(4)
            };
            let bend = (h(5) - 0.5) * 0.7 * tall;
            let rows: Vec<_> = (0..=4)
                .map(|r| {
                    let t = r as f32 / 4.0;
                    let half = wide * (1.0 - t * t).max(0.04) * (0.5 + t * (1.0 - t) * 2.2);
                    let z = z + bend * t * t;
                    let y = SILL - 0.12 + tall * t;
                    vec![
                        (Vec3::new(x, y, z - half), Vec2::ZERO),
                        (Vec3::new(x, y, z + half), Vec2::ZERO),
                    ]
                })
                .collect();
            sheet.whole(&rows, false);
        }
    }
    let none = || MeshData::new(Vec::new(), Vec::new());
    sheet.finish().into_iter().next().unwrap_or_else(none)
}

/// The glass of all five, under what there is outside. `uv.x` is the window plus the share of it,
/// `uv.y` runs down.
///
/// Uniforms: 0 = the colour of the light out there and how strong it is; 1 = where the sun is seen
/// from the glass, and how hard it burns through; 2 = (height of the water outside, how clean the
/// glass is, 0, 0); 3 = the colour of the sun.
const GLASS: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sky = model.custom[0];
    let sun = model.custom[1];
    let how = model.custom[2];
    let t = scene.time.x;
    let p = in.world_pos;
    let see = normalize(p - scene.camera_pos.xyz);
    let k = floor(in.uv.x);
    let s = in.uv.x - k;
    // Every window another piece of the same picture, every second one the other way round.
    var u = fract(k * 0.37) * 0.58 + 0.42 * select(s, 1.0 - s, k % 2.0 > 0.5);
    var v = 0.03 + 0.94 * in.uv.y;
    let drowned = smoothstep(how.x + 0.012, how.x - 0.012, p.y + 0.008 * sin(p.z * 5.0 + t * 1.1));
    let sway = drowned * 0.006;
    u += sway * sin(v * 9.0 + t * 0.8 + k);
    v += sway * sin(u * 23.0 - t * 1.1);
    let photo = textureSample(tex0, tex_sampler, vec2<f32>(u, v)).rgb;
    let grey = dot(photo, vec3<f32>(0.3, 0.6, 0.1));
    // In 1988 it was washed every week, and outside there was a lawn.
    let dirt = mix(grey * grey * 1.5, 0.78 + 0.22 * smoothstep(0.1, 0.45, grey), how.y);
    // One pane was mended with a clearer one.
    let pane = floor(s * 4.0);
    let mend = step(abs(k * 4.0 + pane - 10.0), 0.1) * step(0.36, in.uv.y);
    let through = mix(dirt, 0.5 + 0.5 * grey, mend);
    // It is brightest low down on clear days: that is the way to the sun.
    let up = 1.0 - in.uv.y;
    var light = sky.rgb * sky.w * (0.62 + 0.5 * up) * through;
    // Frosted glass burns round where the sun stands behind it.
    let to = max(dot(see, sun.xyz), 0.0);
    let halo = pow(to, 7.0) * 0.7 + pow(to, 60.0) * 2.2 + pow(to, 700.0) * 9.0;
    light += model.custom[3].rgb * sun.w * halo * (0.25 + 0.9 * through) * (1.0 - 0.65 * drowned);
    // Under water it is green, and the light in it comes and goes.
    let net = 0.5 + 0.5 * sin(p.z * 6.0 + 2.2 * sin(p.y * 9.0 + t * 0.9) + t * 0.6) * sin(p.y * 11.0 - t * 0.8 + 1.7 * sin(p.z * 4.0 - t * 0.5));
    light = mix(light, light * vec3<f32>(0.30, 0.72, 0.62) * (0.62 + 0.6 * net), drowned);
    let line = smoothstep(0.016, 0.0, abs(p.y + 0.008 * sin(p.z * 5.0 + t * 1.1) - how.x)) * step(0.1, how.x);
    light += sky.rgb * sky.w * line * 0.5;
    return vec4<f32>(light, 1.0);
}
"#;

/// What the rest of the hall needs of the windows.
pub(super) struct Panes {
    pub glass: NodeId,
    /// Everything that takes no lightmap.
    pub small: Vec<NodeId>,
}

/// Builds them, with `picture` on the glass.
pub(super) fn build(scene: &mut Scene, paint: &Paint, picture: TextureId) -> Panes {
    let mut sheet = Sheets::new();
    let x = -HALF_X - DEEP + 0.012;
    for k in 0..COUNT {
        let (a, b) = span(k);
        let row = |t: f32| {
            let y = HEAD + (SILL + RISE - HEAD) * t;
            let at = |z: f32, s: f32| (Vec3::new(x, y, z), Vec2::new(k as f32 + s, t));
            vec![at(b, 0.001), at(a, 0.999)]
        };
        sheet.whole(&[row(1.0), row(0.0)], false);
    }
    let look = ShaderMaterial::from_fragment(GLASS).with_texture(0, picture);
    let glass = super::wet::lay(scene, sheet, look, "panes-glass", Vec3::ZERO);
    let mut small = steel(scene, paint);
    small.push(glass);
    Panes { glass, small }
}
