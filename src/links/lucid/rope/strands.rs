//! The tubes round the rider's own: where each is, and all their glass and steel. They do not move. That they
//! wind round one is only the way one goes along them.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::super::meshkit::{Batch, add_copies};
use super::super::super::rail::Rail;
use super::super::spiral::noisy;
use super::mist::SUN;
use super::{MOUTH, SHUT};
use crate::interact::kit::plain;

/// How wide every tube is, and how many there are besides one's own: the inner ones, and all.
pub const RADIUS: f32 = 0.85;
pub const INNER: usize = 4;
pub const ALL: usize = 16;
/// How far from one's own the inner ones are, and the others.
const SLOTS: (f32, f32) = (2.0, 4.2);
/// Over how many metres each comes to its place, and from how far. Further back it goes on outwards by so much
/// for every metre.
const COMES: (f32, f32) = (24.0, 9.0);
const SPREADS: f32 = 0.45;
/// Where the inner ones have come to their places, and where they leave them.
const INNERS: [(f32, f32); INNER] = [(33.0, 188.0), (74.0, 176.0), (79.0, 178.0), (90.0, 180.0)];
/// The same for the first of the outer ones, and how much further on every next one does.
const OUTERS: (f32, f32) = (96.0, 158.0);
const EVERY: f32 = 1.1;
/// Between where and where the inner ones wind half way round, and how far on the outer ones go round once, the
/// other way.
const WINDS: (f32, f32) = (76.0, 152.0);
const LAY: f32 = 128.0;
/// How far off a tube is no longer there: the mist has it.
const GONE: f32 = 24.0;
/// A hoop every so many metres, and on the others at every second of these: one passes them all at once.
pub const HOOPS: f32 = 4.0;

/// How far out a tube is that has `left` metres to go to its place.
fn comes(left: f32) -> f32 {
    let (long, out) = COMES;
    if left <= 0.0 {
        return 0.0;
    }
    if left >= long {
        return out + (left - long) * SPREADS;
    }
    // Flat at its place, and at the other end as steep as it goes on.
    let t = left / long;
    let (a, b) = (3.0 * t * t - 2.0 * t * t * t, t * t * t - t * t);
    a * out + b * SPREADS * long
}

/// Where tube `i` is `s` metres along the ride: how far from it, and which way, in radians from the left over
/// the top.
pub fn strand(i: usize, s: f32) -> (f32, f32) {
    if i < INNER {
        let (from, to) = INNERS[i];
        let wound = (-4..=4)
            .map(|n| ((s + n as f32 - WINDS.0) / (WINDS.1 - WINDS.0)).clamp(0.0, 1.0))
            .sum::<f32>()
            / 9.0;
        let off = comes(from - s).max(comes(s - to));
        return (SLOTS.0 + off, i as f32 * PI * 0.5 + wound * PI);
    }
    let j = (i - INNER) as f32;
    // Neighbours one after the other: a funnel that closes, and a rope that frays.
    let off = comes(OUTERS.0 + EVERY * j - s).max(comes(s - OUTERS.1 - EVERY * j));
    (SLOTS.1 + off, j / 12.0 * TAU - s / LAY * TAU)
}

/// The same as a place, for `rail`.
pub fn place(rail: &Rail, i: usize, s: f32) -> Vec3 {
    let (far, a) = strand(i, s);
    let (_, right, up) = rail.level_frame(s);
    rail.position(s) + (up * a.sin() - right * a.cos()) * far
}

/// Whether tube `i` is there at all at `s`.
pub fn there(i: usize, s: f32) -> bool {
    (MOUTH + 1.0..SHUT - 1.0).contains(&s) && strand(i, s).0 < GONE
}

/// Clear glass. What one sees of it is what lies on it: a line of sun along it, a thin cool one on its other side,
/// its outline, drops and trickles, and the water in it. All of these go by its own axis, so that they wind as it
/// winds and there is nothing where one looks along it. `uv` = (round it, from the right over the top; metres
/// along). Uniform 0 = (towards the sun, how far one sees), 1 = (how strong its outline is, whether it is the
/// rider's own, where dew ends, where it begins again), 2 = (seconds, where the first robes of the inner and of the outer
/// tubes are, how far behind them the next ones). Of the outer tubes the first of `uv` is two more.
const GLASS_WGSL: &str = r"
fn over(under: vec4<f32>, color: vec3<f32>, alpha: f32) -> vec4<f32> {
    let a = clamp(alpha, 0.0, 1.0);
    let all = a + under.a * (1.0 - a);
    return vec4<f32>((color * a + under.rgb * under.a * (1.0 - a)) / max(all, 1e-4), all);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = scene.camera_pos.xyz - in.world_pos;
    let far = length(away);
    let view = away / max(far, 0.01);
    let n = normalize(in.world_normal);
    let own = model.custom[1].y;
    let outer = step(1.5, in.uv.x);
    let u = in.uv.x - 2.0 * outer;
    let time = model.custom[2].x;
    let sees = model.custom[0].w;
    // The way along it: where the first of `uv` stays as it is.
    let du = vec2<f32>(dpdx(in.uv.x), dpdy(in.uv.x));
    let raw = dpdx(in.world_pos) * du.y - dpdy(in.world_pos) * du.x;
    let axis = normalize(raw - n * dot(raw, n) + vec3<f32>(1e-7, 0.0, 0.0));
    let beside = normalize(view - axis * dot(view, axis));
    let outline = 1.0 - abs(dot(n, beside));
    let sun = normalize(model.custom[0].xyz);
    let half_way = normalize(sun + view);
    let bright = normalize(half_way - axis * dot(half_way, axis));
    let off = acos(clamp(abs(dot(n, bright)), 0.0, 1.0));
    let mist = 1.0 - smoothstep(0.35, 1.05, far / sees);
    // What lies on the glass in front of a robe would hide it: where the eye goes on to the middle of the tube.
    let raise = dpdx(in.uv.y) * dot(dpdx(in.world_pos), axis) + dpdy(in.uv.y) * dot(dpdy(in.world_pos), axis);
    let goes = -dot(view, axis) * sign(raise);
    let steep = max(sqrt(max(1.0 - goes * goes, 0.0)), 0.05);
    let middle = in.uv.y + 0.85 * abs(dot(n, beside)) * goes / steep;
    let past = middle - mix(model.custom[2].y, model.custom[2].z, outer);
    let nearest = min(abs(past), abs(past - model.custom[2].w));
    let robe = (1.0 - own) * smoothstep(1.7, 1.0, nearest) * smoothstep(0.80, 0.50, 0.85 * sqrt(max(1.0 - pow(dot(n, beside), 2.0), 0.0)));
    let clear = 1.0 - 0.88 * robe;
    // Far away the line of sun is enough.
    let fine = clear * mix(1.0, 0.5, smoothstep(9.0, 16.0, far) * (1.0 - own));
    // Lines keep a pixel's width far away.
    let least = fwidth(off) * 0.8;
    var c = vec4<f32>(vec3<f32>(0.10, 0.30, 0.34), (0.022 + model.custom[1].x * pow(outline, 3.0)) * mist);
    // Of the others one sees the near wall only, or each would be a sheaf of lines.
    let faces = max(own, step(0.0, dot(n, view)));
    c = over(c, vec3<f32>(0.05, 0.21, 0.26), 0.62 * smoothstep(0.84, 0.985, outline) * fine * mist * (1.0 - own));
    let wide = max(0.035, least);
    let along = in.uv.y * 0.9;
    let broken = 0.72 + 0.28 * noise2(vec2<f32>(along, floor(in.world_pos.y * 0.2)));
    let line = exp(-pow(off / wide, 2.0)) * broken + 0.26 * exp(-pow(off / 0.17, 2.0));
    c = over(c, vec3<f32>(1.75, 1.60, 1.36), line * faces * clear * mix(0.95, 0.42, own) * mist);
    let other = exp(-pow((off - 1.12) / max(0.022, least), 2.0));
    c = over(c, vec3<f32>(0.88, 1.02, 1.06), other * faces * fine * mix(0.30, 0.25, own) * mist);
    // Water runs along its bottom.
    let x = (u - 0.75) * 5.34;
    let y = in.uv.y - time * 5.2;
    let edge = 0.30 + 0.09 * noise2(vec2<f32>(y * 0.8, 2.0 + sign(x) * 5.0));
    let inside = edge - abs(x);
    let streaks = noise2(vec2<f32>(x * 13.0, y * 0.5)) * 0.6 + noise2(vec2<f32>(x * 29.0, y * 1.2)) * 0.4;
    let close = smoothstep(26.0, 5.0, far);
    let foam = max(smoothstep(0.58, 0.82, streaks) * 0.6, smoothstep(0.09, 0.0, inside) * smoothstep(0.3, 0.6, noise2(vec2<f32>(x * 22.0, y * 2.4)))) * close;
    if (inside > 0.0) {
        c = over(c, vec3<f32>(0.16, 0.42, 0.46), (0.16 + 0.12 * smoothstep(0.0, 0.2, inside)) * mist);
        c = over(c, vec3<f32>(1.05, 1.10, 1.08), foam * fine * mix(0.32, 0.75, own) * mist);
    }
    // Drops that hang on it, bright below and dark above, and trickles.
    let shown = smoothstep(9.0, 3.0, far) * step(0.0, -inside);
    if (shown > 0.0) {
        let place = vec2<f32>(u * 5.34, in.uv.y) / vec2<f32>(0.13, 0.19);
        let cell = floor(place);
        let luck = hash21(cell);
        let at = (fract(place) - 0.5 - (vec2<f32>(hash21(cell + 7.0), hash21(cell + 13.0)) - 0.5) * 0.6) * vec2<f32>(0.13, 0.19);
        let size = 0.006 + 0.012 * hash21(cell + 21.0);
        let r = length(at * vec2<f32>(1.0, 0.8)) / size;
        let there = step(luck, 0.36) * smoothstep(1.0, 0.75, r) * shown;
        c = over(c, mix(vec3<f32>(0.16, 0.30, 0.33), vec3<f32>(1.45, 1.42, 1.32), smoothstep(-0.3, 0.6, (at.x + at.y) / size)), there * 0.70);
        let lane = floor(u * 11.0);
        let bend = (hash21(vec2<f32>(lane, 3.0)) - 0.5) * 0.5 + 0.22 * (noise2(vec2<f32>(in.uv.y * 0.8, lane * 3.7)) - 0.5);
        let run = abs(fract(u * 11.0) - 0.5 - bend) * 0.485;
        let wet = smoothstep(0.35, 0.6, noise2(vec2<f32>(in.uv.y * 0.22 + lane * 5.0, 1.5)));
        c = over(c, vec3<f32>(1.25, 1.28, 1.24), smoothstep(0.009, 0.002, run) * wet * 0.42 * shown);
    }
    // Dew at both ends, with the light behind it. At the first nothing is to be seen through it yet; at the last it
    // is thin and runs down, and the sea and the sun stay behind it.
    let grain = 0.6 * noise2(in.uv * vec2<f32>(60.0, 9.0));
    let first = smoothstep(model.custom[1].z, model.custom[1].z - 5.0, in.uv.y + grain);
    let last = smoothstep(model.custom[1].w, model.custom[1].w + 5.0, in.uv.y - grain);
    let runs = noise2(vec2<f32>(in.uv.y * 2.6, in.world_pos.y * 0.7)) * 0.6 + noise2(vec2<f32>(in.uv.y * 7.0, in.world_pos.y * 1.3)) * 0.4;
    return over(c, vec3<f32>(0.80, 0.87, 0.89), max(first * 0.97, last * (0.28 + 0.34 * runs)));
}
";

/// A tube along `line` (middle, right, up, metres), with `sides`.
fn tube(mesh: &mut MeshData, line: &[(Vec3, Vec3, Vec3, f32)], sides: u16, more: f32) {
    let first = mesh.vertices.len() as u16;
    for &(at, right, up, s) in line {
        for k in 0..=sides {
            let (sin, cos) = (f32::from(k) / f32::from(sides) * TAU).sin_cos();
            let out = right * cos + up * sin;
            mesh.vertices.push(Vertex::new(
                (at + out * RADIUS).to_array(),
                out.to_array(),
                [more + f32::from(k) / f32::from(sides), s],
            ));
        }
    }
    let row = sides + 1;
    for j in 0..(line.len() as u16).saturating_sub(1) {
        for k in 0..sides {
            let p = first + j * row + k;
            (mesh.indices).extend([p, p + 1, p + row, p + 1, p + row + 1, p + row]);
        }
    }
}

/// Where a hoop round `at` is, across `on`.
fn round(at: Vec3, on: Vec3) -> Mat4 {
    let right = on.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(on);
    Mat4::from_cols(
        on.extend(0.0),
        up.extend(0.0),
        right.extend(0.0),
        at.extend(1.0),
    )
}

/// A hoop round nothing, across `X`.
fn hoop(sides: (u16, u16), thick: f32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..=sides.0 {
        let (sin, cos) = (f32::from(k) / f32::from(sides.0) * TAU).sin_cos();
        let out = Vec3::Z * cos + Vec3::Y * sin;
        for m in 0..=sides.1 {
            let (s, c) = (f32::from(m) / f32::from(sides.1) * TAU).sin_cos();
            let n = out * c + Vec3::X * s;
            let p = out * (RADIUS + thick) + n * thick;
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [0.0; 2]));
        }
    }
    let row = sides.1 + 1;
    for k in 0..sides.0 {
        for m in 0..sides.1 {
            let p = k * row + m;
            (mesh.indices).extend([p, p + 1, p + row, p + 1, p + row + 1, p + row]);
        }
    }
    mesh
}

/// The rider's own steel hoop: the ring itself plus four bolted clamp lugs round its rim.
fn own_hoop(sides: (u16, u16), thick: f32) -> MeshData {
    let mut batch = Batch::new();
    batch.append(&hoop(sides, thick), Mat4::IDENTITY);
    for k in 0..4 {
        let a = k as f32 * PI * 0.5 + PI * 0.25;
        let out = Vec3::Z * a.cos() + Vec3::Y * a.sin();
        let center = out * (RADIUS + thick * 1.45);
        batch.rod(
            center - Vec3::X * (thick * 2.2),
            center + Vec3::X * (thick * 2.2),
            thick * 1.15,
            8,
        );
    }
    batch.finish().into_iter().next().unwrap_or_default()
}

/// All the glass, as the nodes that show it.
pub struct Glass {
    panes: Vec<NodeId>,
}

impl Glass {
    pub fn new(scene: &mut Scene, rail: &Rail) -> Self {
        let sun = SUN.normalize().extend(12.0).to_array();
        let look = |own: f32, dew: (f32, f32)| {
            noisy(GLASS_WGSL)
                .with_uniform(0, sun)
                .with_uniform(1, [0.18, own, dew.0, dew.1])
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true)
        };
        let own = look(1.0, (MOUTH + 7.0, SHUT - 6.5));
        let others = look(0.0, (-100.0, 900.0));
        let steel = plain(0xe2e6e6, 0.24, 0.35);
        let mut all = Self { panes: Vec::new() };
        let mut add = |mesh: MeshData, look: &ShaderMaterial, to: &mut Vec<NodeId>| {
            if !mesh.indices.is_empty() {
                to.push(
                    scene.add(
                        Mesh::from_shader(Geometry::custom(mesh), look.clone())
                            .with_name("rope-glass")
                            .with_cast_shadow(false)
                            .with_receive_shadow(false)
                            .with_pickable(false),
                    ),
                );
            }
        };
        let empty = || MeshData::new(Vec::new(), Vec::new());
        let line = |i: Option<usize>, from: f32, to: f32| -> Vec<(Vec3, Vec3, Vec3, f32)> {
            let rows = ((to - from) / 1.5).round().max(1.0) as u32;
            (0..=rows)
                .map(|k| from + (to - from) * k as f32 / rows as f32)
                .filter(|s| i.is_none_or(|i| there(i, *s)))
                .map(|s| {
                    let (_, right, up) = rail.level_frame(s);
                    (
                        i.map_or(rail.position(s), |i| place(rail, i, s)),
                        right,
                        up,
                        s,
                    )
                })
                .collect()
        };
        const PIECE: f32 = 12.0;
        let pieces = ((SHUT - MOUTH) / PIECE).round();
        let [mut own_hoops, mut other_hoops] = [Vec::new(), Vec::new()];
        for piece in 0..pieces as u32 {
            let at = |k: f32| MOUTH + (SHUT - MOUTH) * k / pieces;
            let (from, to) = (at(piece as f32), at(piece as f32 + 1.0));
            let mut mesh = empty();
            tube(&mut mesh, &line(None, from, to), 36, 0.0);
            add(mesh, &own, &mut all.panes);
            let mut mesh = empty();
            for i in 0..ALL {
                tube(
                    &mut mesh,
                    &line(Some(i), from, to),
                    if i < INNER { 32 } else { 20 },
                    if i < INNER { 0.0 } else { 2.0 },
                );
            }
            add(mesh, &others, &mut all.panes);
            let first = ((from - MOUTH) / HOOPS).ceil() as u32;
            for k in first..((to - MOUTH) / HOOPS).ceil() as u32 {
                let s = MOUTH + HOOPS * k as f32;
                own_hoops.push(round(rail.position(s), rail.tangent(s)));
                for i in (0..ALL).filter(|i| k % 2 == 0 && there(*i, s)) {
                    let on = place(rail, i, s + 0.2) - place(rail, i, s - 0.2);
                    let on = on.normalize_or(Vec3::X);
                    other_hoops.push(round(place(rail, i, s), on));
                }
            }
        }
        for (shape, places) in [
            (own_hoop((56, 8), 0.013), own_hoops),
            (hoop((32, 5), 0.011), other_hoops),
        ] {
            add_copies(scene, shape, places, steel, "rope-steel");
        }
        all
    }

    /// At `time`, where one sees so `far`. `robes` is where the first are in the inner and the outer tubes, and how
    /// far behind them the next.
    pub fn show(&self, scene: &mut Scene, far: f32, robes: [f32; 3], time: f32) {
        for node in &self.panes {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0][3] = far;
                shader.uniforms[2] = [time % 512.0, robes[0], robes[1], robes[2]];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::mist::far;
    use super::super::tests::rail;
    use super::*;

    /// No tube touches another, nor one's own.
    #[test]
    fn there_is_room_between_them() {
        let rail = rail();
        for k in 0..900 {
            let s = MOUTH + 1.0 + k as f32 * 0.2;
            if s > SHUT - 1.0 {
                break;
            }
            let here: Vec<_> = (0..ALL)
                .filter(|i| there(*i, s))
                .map(|i| (i, place(&rail, i, s)))
                .collect();
            for (n, (i, a)) in here.iter().enumerate() {
                assert!(a.distance(rail.position(s)) > 2.0 * RADIUS + 0.25);
                for (j, b) in &here[n + 1..] {
                    let room = a.distance(*b) - 2.0 * RADIUS;
                    assert!(room > 0.2, "{i} and {j} at {s}: {room}");
                }
            }
        }
    }

    /// Nothing goes round one fast, and the first robe is on the right in the end.
    #[test]
    fn it_winds_slowly() {
        for i in 0..ALL {
            for k in 0..1700 {
                let s = 20.0 + k as f32 * 0.1;
                let fast = (strand(i, s + 0.1).1 - strand(i, s).1).to_degrees() * 10.0 * 4.6;
                assert!(fast.abs() < 24.0, "{i} at {s}: {fast} degrees a second");
            }
        }
        for s in [156.0, 170.0, 186.0] {
            assert!((strand(0, s).1.to_degrees() - 180.0).abs() < 5.0);
        }
    }

    /// For a while there is nothing but rope: as far as one sees, everything is in its place.
    #[test]
    fn it_is_a_rope_for_a_while() {
        let whole = |s: f32| {
            (0..ALL).all(|i| {
                [s - 8.0, s, s + 0.5 * far(s), s + 0.95 * far(s)]
                    .iter()
                    .all(|s| strand(i, *s).0 < SLOTS.1 + 1.2)
            })
        };
        let (from, to) = (112..165).fold((999, 0), |(a, b), s| {
            if whole(s as f32) {
                (a.min(s), b.max(s))
            } else {
                (a, b)
            }
        });
        println!("a whole rope from {from} m to {to} m");
        assert!(from <= 116 && to >= 126, "{from} {to}");
    }

    /// In the beginning there is only one of them to be seen.
    #[test]
    fn the_first_is_alone() {
        let rail = rail();
        for s in 20..=44 {
            let s = s as f32;
            for i in 1..ALL {
                for k in 0..60 {
                    let there_ = s + k as f32 * 0.5;
                    if there(i, there_) {
                        let off = place(&rail, i, there_).distance(rail.position(s));
                        assert!(off > 0.9 * far(s), "{i} at {there_} from {s}: {off}");
                    }
                }
            }
        }
    }
}
