//! The cloud Terminus lies in: banks of it all round the setts, near ones that lap at the rim and far
//! ones as high as hills. They have a body: the last light comes through their edges, the lamps of the
//! station warm what is near, and behind every arch the cloud has the colour of the room.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::{END, MIDDLE, ROUND, STRIP, THROUGH, arch, arrival};
use crate::sea::COMMON_WGSL;
use crate::zones::cinema::hash;

/// Uniform 0 = (towards the last light, how much of the night there is), 1 = (seconds, how bright the
/// lamps are, 0, 0), 2 to 4 = where the light behind each arch is.
const BANK_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let night = model.custom[0].w;
    let late = model.custom[1].x * 0.012;
    let big = clamp(far / 40.0, 1.0, 4.0);
    let p = in.world_pos * 0.34 / big + vec3<f32>(late, 0.0, late * 0.6);
    let wool = noise2(p.xy + p.z * vec2<f32>(0.7, 0.3)) * 0.42 + noise2(p.zy * 2.3 + p.x) * 0.27 + noise2(p.xz * 5.1 + p.y * 2.0) * 0.18 + noise2(p.xy * 11.0 + p.z * 7.0) * 0.13;
    let slope = vec3<f32>(noise2(p.zy * 2.3 + p.x + 0.35), noise2(p.xy + p.z * 0.7 + 0.35), noise2(p.xz * 2.1 + 0.35)) - 0.5 + (vec3<f32>(noise2(p.zy * 7.0 + p.x * 3.0), noise2(p.xy * 6.1 + p.z * 4.0), noise2(p.xz * 6.7 + p.y * 3.0)) - 0.5) * 0.7;
    let n = normalize(normalize(in.world_normal) + slope * 1.5);
    let last = normalize(vec3<f32>(model.custom[0].x, 0.16, model.custom[0].z));
    let open = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    // Between two swells it is dark.
    let deep = smoothstep(-0.15, 0.55, dot(normalize(in.world_normal), vec3<f32>(in.uv.x, sqrt(max(1.0 - dot(in.uv, in.uv), 0.0)), in.uv.y)));
    let edge = max(dot(normalize(in.world_normal), view), 0.0);
    // The night from above, blue, and nearly nothing from below.
    var color = mix(vec3<f32>(0.010, 0.010, 0.026), vec3<f32>(0.046, 0.046, 0.112), open * open * (0.55 + 0.7 * wool));
    // What is left of the day: on the side that faces it, and through every edge against it.
    let faces = clamp(dot(n, last) * 0.7 + 0.25, 0.0, 1.0);
    let through = pow(max(dot(-view, last), 0.0), 3.0) * (1.0 - edge);
    let rose = vec3<f32>(0.62, 0.22, 0.21) * (1.25 - night);
    color += rose * (faces * faces * (0.15 + 0.9 * wool) * 0.48 + through * 1.5);
    // The lamps of the station.
    let lamp = vec3<f32>(-13.0, 4.5, 8.0) - in.world_pos;
    let near = 1.0 / (1.0 + dot(lamp, lamp) * 0.0045);
    color += vec3<f32>(1.0, 0.54, 0.23) * model.custom[1].y * near * near * (0.4 + 0.7 * wool) * clamp(dot(n, normalize(lamp)) * 0.7 + 0.3, 0.0, 1.0);
    // And what falls out behind the arches.
    for (var k = 0; k < 3; k++) {
        let off = model.custom[2 + k].xyz - in.world_pos;
        var tint = vec3<f32>(0.10, 0.52, 0.72);
        if (k == 1) { tint = vec3<f32>(0.85, 0.36, 0.12); }
        if (k == 2) { tint = vec3<f32>(0.42, 0.66, 0.66); }
        color += tint * 0.13 * (0.4 + 0.8 * wool) * clamp(dot(n, normalize(off)) * 0.6 + 0.4, 0.0, 1.0) / (1.0 + dot(off, off) * 0.028);
    }
    color *= 0.45 + 0.55 * deep;
    // Far off it goes over into the evening.
    let west = dot(normalize(-view.xz + vec2<f32>(1e-4, 0.0)), normalize(last.xz)) * 0.5 + 0.5;
    color = mix(color, vec3<f32>(0.034, 0.026, 0.066) + vec3<f32>(0.20, 0.070, 0.080) * pow(west, 2.0) * (1.3 - night), smoothstep(30.0, 230.0, far) * 0.75);
    // Thick towards its middle, frayed at its edges, and lost in the top of the cloud below.
    let out = vec3<f32>(in.uv.x, sqrt(max(1.0 - dot(in.uv, in.uv), 0.0)), in.uv.y);
    let thick = max(dot(out, view), 0.0);
    // One swell goes over into the next: where it turns away from whoever looks there is little of it.
    let fray = noise2(p.xy * 23.0 + p.z * 13.0) - 0.5;
    let turns = smoothstep(0.10, 0.72, edge + (wool - 0.5) * 0.8 + fray * 0.22);
    let alpha = smoothstep(0.08, 1.0, thick + (wool - 0.5) * 1.3) * turns * smoothstep(1.2, 9.0, far) * smoothstep(-6.4, -2.6, in.world_pos.y);
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// From where the station stands to where it was built. Uniform 5 = where that is, 6 = the turn back.
const HOME_WGSL: &str = r#"
fn homeward(way: vec3<f32>) -> vec3<f32> {
    let q = model.custom[6];
    return way + 2.0 * cross(q.xyz, cross(q.xyz, way) + q.w * way);
}
fn home(at: vec3<f32>) -> vec3<f32> { return homeward(at - model.custom[5].xyz); }
"#;

/// Flat wisps that lap at the rim. The uniforms are those of the banks.
const WISP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let night = model.custom[0].w;
    let t = model.custom[1].x * 0.05;
    let layer = in.uv.y;
    let p = in.world_pos.xz * 0.30 + layer * vec2<f32>(5.3, 9.1);
    let bend = vec2<f32>(noise2(p * 0.8 + t * 0.4), noise2(p * 0.8 + 7.0 - t * 0.3)) * 1.5;
    let wool = noise2(p + bend + vec2<f32>(t, -t * 0.6)) * 0.55 + noise2(p * 2.4 + bend * 1.6 - t) * 0.29 + noise2(p * 6.1 + bend * 2.0) * 0.16;
    // Thin on the setts, thick outside, and gone far out.
    let k = in.uv.x;
    let thick = smoothstep(0.0, 0.16, k) * (1.0 - smoothstep(0.55, 1.0, k));
    // None of them lies in the slide that comes in.
    let along = clamp(dot(in.world_pos.xz - SLIDE.xy, SLIDE.zw) / dot(SLIDE.zw, SLIDE.zw), 0.0, 1.0);
    let clear = smoothstep(1.1, 2.4, distance(in.world_pos.xz, SLIDE.xy + SLIDE.zw * along));
    // Nor in the rooms behind the arches: there it would be cut off along their floors.
    var rooms = ARCHES;
    var room = 1.0;
    for (var n = 0; n < 3; n++) {
        let off = in.world_pos.xz - rooms[n].xy;
        let deep = dot(off, rooms[n].zw);
        let aside = abs(dot(off, vec2<f32>(-rooms[n].w, rooms[n].z)));
        room = min(room, max(1.0 - smoothstep(-1.9, -0.6, deep), smoothstep(2.4, 3.6, aside)));
    }
    // Nor over the landing: what lies there would make glass of it.
    let beside = smoothstep(0.1, 1.7, max(LANDING.x - in.world_pos.x, LANDING.y - in.world_pos.z));
    // And they go over into the heaps the slides are lost in: they would draw a line across both.
    var heaps = LOST;
    var heap = 1.0;
    for (var n = 0; n < 2; n++) { heap = min(heap, smoothstep(1.8, 4.6, distance(in.world_pos.xz, heaps[n]))); }
    let alpha = smoothstep(0.62 - 0.24 * smoothstep(0.02, 0.24, k), 0.92, wool) * thick * smoothstep(0.6, 3.5, far) * heap * select(clear * room * beside, 1.0, layer < 1.5 || layer > 3.5);
    var color = vec3<f32>(0.030, 0.030, 0.072) * (0.5 + wool);
    let last = normalize(vec3<f32>(model.custom[0].x, 0.16, model.custom[0].z));
    let west = max(dot(-to_eye / max(far, 0.01), last), 0.0);
    color += vec3<f32>(0.40, 0.15, 0.15) * (1.2 - night) * (0.10 + west * west) * wool;
    let lamp = vec3<f32>(-13.0, 4.5, 8.0) - in.world_pos;
    color += vec3<f32>(1.0, 0.56, 0.26) * (0.06 + 0.30 * model.custom[1].y) * wool / (1.0 + dot(lamp, lamp) * 0.006);
    for (var k = 0; k < 3; k++) {
        let off = model.custom[2 + k].xyz - in.world_pos;
        var tint = vec3<f32>(0.10, 0.52, 0.72);
        if (k == 1) { tint = vec3<f32>(0.85, 0.36, 0.12); }
        if (k == 2) { tint = vec3<f32>(0.42, 0.66, 0.66); }
        color += tint * 0.20 * wool / (1.0 + dot(off, off) * 0.03);
    }
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0) * 0.72);
}
"#;

/// How high over the setts each layer of wisps is, and how far in from the rim and out it reaches.
const WISPS: [(f32, f32, f32); 4] = [
    (-1.10, 0.0, 19.0),
    (-0.52, 0.0, 14.0),
    // Outside of all that stands on the rim: a flat sheet would cut through the feet of it.
    (0.07, -0.15, 9.5),
    (0.19, -0.35, 7.5),
];

/// How many heaps there are.
const HEAPS: u32 = 78;

/// The banks.
pub struct Clouds {
    banks: NodeId,
    wisps: NodeId,
}

impl Clouds {
    pub fn new(scene: &mut Scene) -> Self {
        let mut shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{BANK_WGSL}"))
            .transparent()
            .with_depth_write(false);
        for (k, way) in THROUGH.into_iter().enumerate() {
            let at = arch(k) + way * 7.0 + Vec3::Y * 1.5;
            shader = shader.with_uniform(2 + k, [at.x, at.y, at.z, 0.0]);
        }
        let banks = scene.add(
            Mesh::from_shader(Geometry::custom(banks()), shader)
                .with_name("cloud-banks")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        // From the lip of the slide that comes in to where it is gone.
        let come = arrival();
        let ahead = crate::zone::yaw_forward(come.yaw);
        let (lip, off) = (come.position - ahead * 1.2, -ahead * 6.0);
        let slide = format!(
            "const SLIDE = vec4<f32>({:.4}, {:.4}, {:.4}, {:.4});",
            lip.x, lip.z, off.x, off.z
        );
        let arches = std::array::from_fn::<_, 3, _>(|k| {
            let (at, way) = (arch(k), THROUGH[k]);
            format!(
                "vec4<f32>({:.4}, {:.4}, {:.4}, {:.4})",
                at.x, at.z, way.x, way.z
            )
        })
        .join(", ");
        let arches = format!("const ARCHES = array<vec4<f32>, 3>({arches});");
        let landing = format!("const LANDING = vec2<f32>({:.4}, {END:.4});", STRIP.0);
        let lost = lost()
            .map(|at| format!("vec2<f32>({:.4}, {:.4})", at.x, at.z))
            .join(", ");
        let lost = format!("const LOST = array<vec2<f32>, 2>({lost});");
        let mut shader = ShaderMaterial::from_fragment(format!(
            "{COMMON_WGSL}{slide}{arches}{landing}{lost}{WISP_WGSL}"
        ))
        .transparent()
        .with_double_sided(true)
        .with_depth_write(false);
        for (k, way) in THROUGH.into_iter().enumerate() {
            let at = arch(k) + way * 7.0 + Vec3::Y * 1.5;
            shader = shader.with_uniform(2 + k, [at.x, at.y, at.z, 0.0]);
        }
        let wisps = scene.add(
            Mesh::from_shader(Geometry::custom(wisps()), shader)
                .with_name("cloud-wisps")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        Self { banks, wisps }
    }

    /// Puts them somewhere else than round the origin: the tram's line ends where it likes. Their light
    /// is worked out as if they were at home.
    pub fn stand(&self, scene: &mut Scene, place: Transform) {
        let home = place.rotation.inverse();
        for node in [self.banks, self.wisps] {
            if let Some(transform) = scene.transform_mut(node) {
                *transform = place;
            }
            if let Some(shader) = scene.shader_mut(node) {
                let wgsl = shader
                    .wgsl
                    .replace("in.world_pos", "home(in.world_pos)")
                    .replace("scene.camera_pos.xyz", "home(scene.camera_pos.xyz)")
                    .replace("in.world_normal", "homeward(in.world_normal)");
                shader.wgsl = format!("{HOME_WGSL}{wgsl}").into();
                shader.uniforms[5] = place.position.extend(0.0).to_array();
                shader.uniforms[6] = home.to_array();
            }
        }
    }

    /// Shows them, or not.
    pub fn there(&self, scene: &mut Scene, there: bool) {
        for node in [self.banks, self.wisps] {
            scene.set_visible(node, there);
        }
    }

    /// Lights them. `west` is where the last light is, `night` how much of the night has come and
    /// `lamps` how bright the station is.
    pub fn show(&self, scene: &mut Scene, west: Vec3, night: f32, lamps: f32, time: f32) {
        for node in [self.banks, self.wisps] {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [west.x, west.y, west.z, night];
                shader.uniforms[1] = [time, lamps, 0.0, 0.0];
            }
        }
    }
}

/// Smooth noise in `0.0..1.0` with features about one unit across.
pub fn noise(x: f32, z: f32) -> f32 {
    let (ix, iz) = (x.floor(), z.floor());
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (tx, tz) = (ease(x - ix), ease(z - iz));
    let at = |i: f32, k: f32| hash((ix + i) as i32 as u32, (iz + k) as i32 as u32 ^ 0x5bd1);
    let row = |k: f32| at(0.0, k) + (at(1.0, k) - at(0.0, k)) * tx;
    row(0.0) + (row(1.0) - row(0.0)) * tz
}

/// Where the middle of heap `k` is, and how large it is: the farthest first, so that they are drawn from
/// the back to the front from anywhere on the setts.
fn heap(k: u32) -> (Vec3, f32) {
    let roll = |salt: u32| hash(k, 900 + salt);
    let near = k as f32 / (HEAPS - 1) as f32;
    let share = 1.0 - near;
    let radius = 3.2 + 3.0 * roll(1) + 24.0 * share * share * (0.5 + 0.7 * roll(2));
    let out = ROUND + 0.9 + radius * 1.32 + 135.0 * share * share;
    // The rails go off to the north and to the south, and the car comes from there.
    let turn = (k as f32 * 0.618_034 + 0.09 * roll(3)).fract() * TAU;
    let way = Vec3::new(turn.cos(), 0.0, turn.sin());
    let low = -radius * (0.62 - 0.34 * share * roll(4)) - 0.7 - 2.2 * (1.0 - share) * roll(5);
    (MIDDLE + way * out + Vec3::Y * low, radius)
}

/// Where the slides out through the arches go down into the cloud.
fn lost() -> [Vec3; 2] {
    super::arches::mouths().map(|(k, high)| {
        let mouth = arch(k) + Vec3::Y * high;
        (super::arches::course(mouth, THROUGH[k]).into_iter())
            .find(|at| at.y < 0.2)
            .unwrap_or(mouth)
    })
}

/// The heaps they are lost in: flat wisps alone would cut them off along a line. There are three in each
/// other, as one alone is thin enough to see a dark slide through.
fn covers() -> impl Iterator<Item = (Vec3, f32)> {
    (lost().into_iter()).flat_map(|at| [2.6, 2.9, 3.2].map(|large| (at.with_y(-1.3), large)))
}

/// How a heap is lumped: the balls it is made of, by where their middles are and how large they are, in
/// radii of the heap.
fn balls(k: u32) -> [(Vec3, f32); 34] {
    std::array::from_fn(|n| {
        let roll = |salt: u32| hash(k * 64 + n as u32, 950 + salt);
        let turn = roll(1) * TAU;
        let up = 0.02 + 0.98 * roll(2);
        let out = (1.0 - up * up).sqrt();
        let way = Vec3::new(turn.cos() * out, up, turn.sin() * out);
        // A dozen large ones, and small ones that sit on them.
        if n < 12 {
            (way * (0.36 + 0.16 * roll(3)), 0.40 + 0.18 * roll(4))
        } else {
            (way * (0.76 + 0.12 * roll(3)), 0.13 + 0.12 * roll(4))
        }
    })
}

/// How far the surface of `balls` is from the middle of the heap along `way`.
fn surface(balls: &[(Vec3, f32)], way: Vec3) -> f32 {
    (balls.iter())
        .filter_map(|(at, r)| {
            let on = way.dot(*at);
            let left = on * on - at.length_squared() + r * r;
            (left > 0.0).then(|| on + left.sqrt())
        })
        .fold(0.52, f32::max)
}

/// The layers, each a ring round the setts that leaves out where the tram stands.
fn wisps() -> MeshData {
    const SIDES: u16 = 72;
    const RINGS: u16 = 5;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (layer, (high, within, out)) in WISPS.into_iter().enumerate() {
        let base = mesh.vertices.len() as u16;
        for ring in 0..=RINGS {
            let k = f32::from(ring) / f32::from(RINGS);
            for side in 0..=SIDES {
                // From one end of the kerb round to the other.
                let turn = 0.92 + (TAU - 1.84) * f32::from(side) / f32::from(SIDES);
                let r = ROUND - within + (within + out) * k;
                let at = MIDDLE + Vec3::new(turn.cos() * r, high, turn.sin() * r);
                // At either end, by the kerb, it is gone before it stops.
                let end = f32::from(side.min(SIDES - side)) / f32::from(SIDES);
                let uv = [k.max(1.0 - (end / 0.07).min(1.0)), layer as f32];
                mesh.vertices
                    .push(Vertex::new(at.to_array(), [0.0, 1.0, 0.0], uv));
            }
        }
        let across = SIDES + 1;
        for ring in 0..RINGS {
            for side in 0..SIDES {
                let a = base + ring * across + side;
                let (b, c, d) = (a + 1, a + across, a + across + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    // Where the landing ends in the north the cloud has come up over it.
    const ALONG: u16 = 12;
    const ACROSS: u16 = 10;
    for (n, (high, from)) in [(0.10, -9.0), (0.26, -9.4), (0.52, -10.2)]
        .into_iter()
        .enumerate()
    {
        let base = mesh.vertices.len() as u16;
        for i in 0..=ALONG {
            for j in 0..=ACROSS {
                let (v, u) = (
                    f32::from(i) / f32::from(ALONG),
                    f32::from(j) / f32::from(ACROSS),
                );
                let at = Vec3::new(3.0 - 15.5 * u, high + 0.35 * v * v, from - 15.0 * v);
                // As the rings are it is thin where it begins, and gone at its sides and far out.
                let side = ((u - 0.5).abs() * 2.0).powi(2);
                let k = (v * 1.2).min(0.4 + 0.6 * v * v).max(side).min(1.0) * (v / 0.16).min(1.0);
                let uv = [k, 4.0 + n as f32];
                mesh.vertices
                    .push(Vertex::new(at.to_array(), [0.0, 1.0, 0.0], uv));
            }
        }
        for i in 0..ALONG {
            for j in 0..ACROSS {
                let a = base + i * (ACROSS + 1) + j;
                let (b, c, d) = (a + 1, a + ACROSS + 1, a + ACROSS + 2);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

fn banks() -> MeshData {
    const RINGS: u16 = 18;
    const SIDES: u16 = 40;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // The near ones come last, so that they are drawn over the others.
    let all = (0..HEAPS).map(heap).chain(covers());
    for (k, (at, radius)) in (0..).zip(all) {
        // Not over the rails, nor where the tram stands.
        if at.x + radius * 1.3 > -1.0 && at.length() < 60.0 {
            continue;
        }
        // Nor in the rooms behind the arches.
        let near = |k: usize| (at - arch(k) - THROUGH[k] * 2.4).with_y(0.0).length();
        if (0..3).any(|k| near(k) < radius * 1.45 + 2.6) {
            continue;
        }
        let balls = balls(k);
        // What is under the top of the cloud nobody sees. The near ones over the slides go on straight down.
        let skirt = if k < HEAPS { 0.0 } else { 0.45 };
        let place = |polar: f32, a: f32| {
            let below = (polar - PI * 0.5).max(0.0);
            let polar = polar - below;
            let way = Vec3::new(polar.sin() * a.cos(), polar.cos(), polar.sin() * a.sin());
            let rough = noise(way.x * 7.0 + k as f32 * 3.7, way.z * 7.0 + way.y * 3.0);
            let r = radius * (surface(&balls, way) + 0.05 * rough);
            at + way * r * Vec3::new(1.2, 0.86, 1.2) - Vec3::Y * below * 7.0
        };
        let base = mesh.vertices.len() as u16;
        for ring in 0..=RINGS {
            let polar = f32::from(ring) / f32::from(RINGS) * (PI * 0.5 + skirt);
            for side in 0..=SIDES {
                let a = f32::from(side % SIDES) / f32::from(SIDES) * TAU;
                let p = place(polar, a);
                let e = 0.05;
                let round = place(polar.max(0.05), a + e) - place(polar.max(0.05), a - e);
                let down = place(polar + e, a) - place(polar - e, a);
                let out = (p - at).with_y((p - at).y.max(0.0)).normalize_or(Vec3::Y);
                let n = round.cross(down).normalize_or(out);
                let n = if n.dot(out) < 0.0 { -n } else { n };
                // The shader wants to know which way the middle is: that is where it is thick.
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), [out.x, out.z]));
            }
        }
        let across = SIDES + 1;
        for ring in 0..RINGS {
            for side in 0..SIDES {
                let a = base + ring * across + side;
                let (b, c, d) = (a + 1, a + across, a + across + 1);
                mesh.indices.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_bank_lies_on_the_setts() {
        let mesh = banks();
        assert!(mesh.vertices.len() < 65_535);
        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.pos);
            let off = (at - MIDDLE).with_y(0.0).length();
            assert!(off > ROUND + 0.1 || at.y < -0.6, "{at}");
        }
    }

    #[test]
    fn both_slides_out_through_the_arches_end_inside_a_heap() {
        let mesh = banks();
        for (at, large) in covers() {
            let over = (mesh.vertices.iter())
                .map(|vertex| Vec3::from(vertex.pos))
                .filter(|p| (*p - at).with_y(0.0).length() < 0.4)
                .map(|p| p.y)
                .fold(f32::MIN, f32::max);
            assert!(over > 0.2, "{at} {large}: {over}");
        }
    }
}
