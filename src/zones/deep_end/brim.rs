//! What comes in where it should not: the tap coughs up rust before it runs clear, and the water
//! finds its way over the deck from joint to joint; and behind the door of one locker stands a
//! lit pool, upright, with a duck on it.

use relic::prelude::*;

use super::aged;
use super::fittings::{self, LOCKERS, LOOSE_DOORS};
use super::plumbing::{self, TAP, TROUGH, TROUGH_WATER};
use super::skin::{self, NOISE_WGSL};
use super::water::CAUSTIC_WGSL;
use super::{Mats, ROOM_A};
use crate::interact::kit::{Parts, find};
use crate::interact::spec::{Gameplay, Pose3};

/// When the tap has coughed up the last of the rust, seconds after it was turned on.
const CLEAR: f32 = 2.1;
/// When the water comes out from under the trough, how fast it gets on and how far it gets.
const LEAKS: f32 = 1.3;
const CREEPS: f32 = 0.78;
const FAR: f32 = 2.7;
/// Metres the wet draws back in a second once the tap is shut.
const DRIES: f32 = 0.09;
/// How far the door of the locker turns, as its toy has it.
const WIDE_OPEN: f32 = 1.85;

/// Water on the deck, before the trough. Uniform 10: how far it has got, where it comes from
/// (`x`, `z`) and how much rust is in it.
const SPILL_WGSL: &str = r#"
// The changing room as a puddle in it mirrors it.
fn room(p: vec3<f32>, d: vec3<f32>, sun: vec3<f32>) -> vec3<f32> {
    let dz = select(d.z, 1e-4, abs(d.z) < 1e-4);
    let dx = select(d.x, 1e-4, abs(d.x) < 1e-4);
    let to_z = (select(ROOMS[0].y, ROOMS[0].z, dz > 0.0) - p.z) / dz;
    let to_x = (select(-ROOMS[0].x, ROOMS[0].x, dx > 0.0) - p.x) / dx;
    let to_y = (HEIGHTS[0] - p.y) / max(d.y, 0.02);
    let far = min(to_y, min(to_x, to_z));
    let h = p + d * far;
    var n = vec3<f32>(0.0, -1.0, 0.0);
    if (to_z < min(to_x, to_y)) { n = vec3<f32>(0.0, 0.0, -sign(dz)); } else if (to_x < to_y) { n = vec3<f32>(-sign(dx), 0.0, 0.0); }
    let white = mix(vec3<f32>(0.06, 0.13, 0.09), vec3<f32>(0.62, 0.62, 0.55), smoothstep(1.17, 1.22, h.y));
    return white * (relic_probe_light(h + n * 0.6, n) + vec3<f32>(1.97, 1.86, 1.80) * max(dot(n, sun), 0.0) * sunlit(h + n * 0.02, sun));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let eye = normalize(scene.camera_pos.xyz - p);
    let px = max(length(fwidth(p.xz)) * 0.7, 0.0003);
    let off = p.xz - model.custom[10].yz;
    // It keeps to the joints and gets from crossing to crossing.
    // The deck falls a little towards the middle of the room.
    let way = abs(off.x) * select(0.74, 1.9, off.x > 0.0) + abs(off.y) * select(0.95, 2.6, off.y > 0.0) + 1.15 * (layers(p.xz * 1.5 + 4.0) - 0.5) + 0.10 * noise(p.xz * 21.0);
    let lead = model.custom[10].x - way;
    if (lead < -0.02) { discard; }
    let cell = floor(p.xz / 0.10);
    let f = abs(fract(p.xz / 0.10) - 0.5);
    let joint = (0.5 - max(f.x, f.y)) * 0.10;
    let wide = 0.0034 + 0.0040 * noise(p.xz * 30.0) + 0.0015 * smoothstep(0.0, 0.5, lead);
    let thread = smoothstep(wide + px, wide - px, joint) * smoothstep(0.0, 0.06, lead);
    // Then it climbs over the tiles, one by one and from the edges in; some stay dry in the middle.
    let over = (lead - 0.14 - 0.34 * hash(cell + 3.0)) * 0.26 + 0.014 * (noise(p.xz * 40.0) - 0.5);
    let sheet = smoothstep(joint - 0.0012 - px * 0.5, joint + 0.0012 + px * 0.5, over);
    let water = max(thread, sheet);
    if (water < 0.01) { discard; }
    let rim = exp(-pow((over - joint) / (0.0035 + px), 2.0)) * step(0.004, over);
    let w = vec2<f32>(noise(p.xz * 13.0 + t * 0.9), noise(p.xz * 13.0 - t * 0.8 + 4.0)) - 0.5;
    let m = normalize(vec3<f32>(w.x * 0.035, 1.0, w.y * 0.035) + vec3<f32>(0.16 * rim, 0.0, -0.16 * rim));
    let back = reflect(-eye, m);
    let fresnel = 0.20 + 0.80 * pow(1.0 - max(dot(m, eye), 0.0), 2.6);
    let light = relic_probe_light(p + vec3<f32>(0.0, 0.4, 0.0), vec3<f32>(0.0, 1.0, 0.0)) + vec3<f32>(1.97, 1.86, 1.80) * sun.y * sunlit(p, sun);
    let image = room(p, vec3<f32>(back.x, max(back.y, 0.02), back.z), sun);
    let rust = model.custom[10].w;
    var out = coat(vec4<f32>(0.0), light * mix(vec3<f32>(0.016, 0.026, 0.020), vec3<f32>(0.16, 0.062, 0.018), rust), water * mix(0.74, 0.80, rust));
    out = vec4<f32>(out.rgb + (image * fresnel * 1.5 + light * rim * 0.22) * water, out.a);
    let a = max(out.a, 0.004);
    return vec4<f32>(out.rgb / a, a);
}
"#;

/// Rust in the trough. Uniform 0: the foot of the stream (`x`, `z`), how much there is and how far
/// it has spread.
const CLOUD_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let off = in.world_pos.xz - model.custom[0].xy;
    let t = scene.time.x;
    let curl = vec2<f32>(noise(off * 9.0 + t * 0.35), noise(off * 9.0 + 7.0 - t * 0.30)) - 0.5;
    let q = off + curl * 0.14;
    let plume = noise(q * 22.0 - t * 0.25) * 0.5 + noise(q * 9.0 + 3.0) * 0.5;
    let reach = model.custom[0].w;
    let a = smoothstep(reach, reach * 0.35, length(q)) * smoothstep(0.18, 0.62, plume + 0.25) * model.custom[0].z;
    let light = relic_probe_light(in.world_pos + vec3<f32>(0.0, 0.5, -0.3), vec3<f32>(0.0, 1.0, 0.0));
    return vec4<f32>(vec3<f32>(0.34, 0.125, 0.030) * (light + 0.12), a);
}
"#;

/// The surface of the pool in the locker. Uniform 0: the opening (`z` and `y`, from and to);
/// 1: seconds since the door opened, how deep the pool is, and where the duck is (`z`, `y`).
const POOL_WGSL: &str = r#"
fn waves(q: vec2<f32>, t: f32) -> f32 {
    let stir = 0.10 + exp(-t * 0.50);
    let r = length((q - model.custom[1].zw) * vec2<f32>(1.0, 0.85));
    var h = cos(r * 46.0 - t * 12.0) * exp(-r * 2.4) * smoothstep(0.0, 0.05, r) * 0.0042 * stir;
    h += (noise(q * 11.0 + vec2<f32>(t * 0.9, -t * 1.3)) - 0.5) * 0.0065 * (0.35 + stir);
    // It slaps to and fro between the sides of the locker.
    h += 0.0048 * stir * cos((q.x - model.custom[0].x) * 21.0) * cos(t * 6.1) + 0.0060 * stir * sin(q.y * 7.0 - t * 4.2);
    return h;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let q = p.zy;
    let t = model.custom[1].x;
    let e = 0.004;
    let h = waves(q, t);
    let s = vec2<f32>(waves(q + vec2<f32>(e, 0.0), t) - h, waves(q + vec2<f32>(0.0, e), t) - h) / e;
    let edge = min(min(q.x - model.custom[0].x, model.custom[0].y - q.x), min(q.y - model.custom[0].z, model.custom[0].w - q.y));
    let n = normalize(vec3<f32>(-1.0, -s.y, -s.x));
    let ray = normalize(p - scene.camera_pos.xyz);
    let d = refract(ray, n, 0.752);
    // The basin goes back far further than the locker.
    let deep = model.custom[1].y;
    let dz = select(d.z, 1e-4, abs(d.z) < 1e-4);
    let dy = select(d.y, 1e-4, abs(d.y) < 1e-4);
    let back = deep / max(d.x, 0.05);
    let side = (select(model.custom[0].x, model.custom[0].y, dz > 0.0) - p.z) / dz;
    let end = (select(model.custom[0].z, model.custom[0].w, dy > 0.0) - p.y) / dy;
    let far = min(back, min(side, end));
    let hit = p + d * far;
    let down = (hit.x - p.x) / deep;
    var at = hit.zy;
    var face = 1.0;
    if (side < min(back, end)) { at = vec2<f32>(hit.x, hit.y); face = 0.74; } else if (end < back) { at = vec2<f32>(hit.x, hit.z); face = 0.60; }
    var tile = textureSampleLevel(tex0, tex_sampler, at / 1.2, 1.0).rgb;
    // A lane runs down the middle of its floor.
    if (back <= min(side, end)) {
        let mid = 0.5 * (model.custom[0].x + model.custom[0].y);
        tile = mix(tile, vec3<f32>(0.022, 0.040, 0.13), smoothstep(0.034, 0.028, abs(hit.z - mid)));
    }
    // Daylight is at the far end, and the waves at this one throw it about.
    let net = caustic(at * 2.6 + vec2<f32>(0.0, t * 0.05), scene.time.x * 1.5, 1.0);
    let light = mix(0.55, 2.5, down * down) * (0.45 + 0.55 * net) * face;
    let through = exp(-far * vec3<f32>(1.10, 0.20, 0.24));
    var rgb = tile * light * through + vec3<f32>(0.05, 0.40, 0.37) * (1.0 - through) * 0.75;
    let fresnel = 0.03 + 0.97 * pow(1.0 - clamp(dot(n, -ray), 0.0, 1.0), 4.0);
    let seen = reflect(ray, n);
    rgb = mix(rgb, relic_probe_ambient(p - vec3<f32>(1.0, 0.0, 0.0)) * 0.6 + vec3<f32>(0.5) * smoothstep(0.35, 0.8, seen.y), fresnel * 0.8);
    // The edge of it, drawn up the steel.
    rgb += vec3<f32>(0.45, 0.75, 0.68) * exp(-pow((edge - 0.004) / 0.0028, 2.0)) * 0.55;
    let crest = max(dot(s, vec2<f32>(0.35, 0.9)), 0.0);
    rgb += vec3<f32>(0.55, 0.85, 0.78) * pow(crest, 1.6) * 0.8;
    return vec4<f32>(rgb, 1.0);
}
"#;

/// The light the pool throws on what is near it. Uniform 0: how far the door is open, and seconds.
const GLOW_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let net = caustic(vec2<f32>(p.z + p.x * 0.4, p.y + p.x) * 2.3, scene.time.x * 1.9, 1.0);
    let fade = smoothstep(0.0, 0.16, in.uv.x) * smoothstep(1.0, 0.70, in.uv.x) * exp(-in.uv.y * 2.4) * smoothstep(1.0, 0.75, in.uv.y);
    let grain = 0.7 + 0.5 * noise(p.zx * 40.0 + p.y * 31.0);
    return vec4<f32>(vec3<f32>(0.065, 0.185, 0.165) * (0.35 + net) * fade * grain * model.custom[0].x, 1.0);
}
"#;

/// The nodes the animation looks after, and where things stand.
pub(super) struct Brim {
    stream: NodeId,
    rings: Option<NodeId>,
    spill: NodeId,
    cloud: NodeId,
    leaf: NodeId,
    shut: Quat,
    pool: NodeId,
    glow: [NodeId; 2],
    duck: NodeId,
    home: Pose3,
    /// Seconds the tap has been running, how far the water has got, and seconds since the door
    /// of the locker began to open.
    run: f32,
    reach: f32,
    open: f32,
}

/// A rectangle from `o` along `a` and `b`, with texture coordinates from 0 to 1.
fn quad(o: Vec3, a: Vec3, b: Vec3) -> MeshData {
    let mut parts = Parts::new();
    parts.sheet(1, 1, |u, v| (o + a * u + b * v, [u, v]));
    parts.mesh()
}

/// Adds them, unseen. The tap and the lockers must be there.
pub(super) fn build(scene: &mut Scene, mats: &Mats, game: &Gameplay) -> Option<Brim> {
    let stream = *find(scene, "tap-stream").last()?;
    let rings = find(scene, "tap-rings").last().copied();
    let door = game.toys.iter().find(|toy| toy.name == "locker 48")?;
    let leaf = *door.parts.first()?;
    let mut add = |name: &str, mesh: MeshData, shader: ShaderMaterial| {
        let node = scene.add(
            Mesh::from_shader(Geometry::custom(mesh), shader)
                .with_name(name)
                .with_cast_shadow(false),
        );
        scene.set_visible(node, false);
        node
    };

    // The deck before the trough.
    let wall = plumbing::tap_wall();
    let foot = wall.at(TAP.0 + 0.36, 0.0, TROUGH.1 + 0.05);
    let (left, right) = (foot.x - 3.0, (foot.x + 1.8).min(ROOM_A.0));
    let deck = quad(
        Vec3::new(left, 0.0075, ROOM_A.1.1),
        Vec3::X * (right - left),
        Vec3::NEG_Z * 3.0,
    );
    let spill = skin::film(SPILL_WGSL)
        .with_uniform(10, [0.0, foot.x, foot.z, 0.0])
        .with_double_sided(true);
    let spill = add("spill", deck, spill);

    let (a, b) = plumbing::trough_box();
    let lid = quad(
        Vec3::new(a.x, TROUGH_WATER + 0.002, a.z),
        Vec3::X * (b.x - a.x),
        Vec3::Z * (b.z - a.z),
    );
    let under = wall.at(TAP.0, 0.0, 0.2);
    let cloud = ShaderMaterial::from_fragment([NOISE_WGSL, CLOUD_WGSL].concat())
        .with_uniform(0, [under.x, under.z, 0.0, 0.1])
        .with_double_sided(true)
        .transparent();
    let cloud = add("rust-cloud", lid, cloud);

    // The upright pool, just behind the door.
    let row = &LOCKERS;
    let wall = fittings::locker_wall();
    let from = row.from + LOOSE_DOORS[2] as f32 * row.wide;
    let (u0, u1) = (from + 0.007, from + row.wide - 0.007);
    let (v0, v1) = (row.foot + 0.016, row.top - 0.016);
    let out = row.deep - 0.021;
    let duck_at = (0.5 * (u0 + u1) + 0.02, 1.16);
    let mut pool = ShaderMaterial::from_fragment([NOISE_WGSL, CAUSTIC_WGSL, POOL_WGSL].concat())
        .with_uniform(0, [u0, u1, v0, v1])
        .with_uniform(1, [0.0, 1.7, duck_at.0, duck_at.1])
        .with_double_sided(true);
    if let Some(tiles) = mats.pool.albedo_map {
        pool = pool.with_texture(0, tiles);
    }
    let pane = quad(wall.at(u0, v0, out), wall.u * (u1 - u0), wall.v * (v1 - v0));
    let pool = add("locker-pool", pane, pool);
    let light = ShaderMaterial::from_fragment([NOISE_WGSL, CAUSTIC_WGSL, GLOW_WGSL].concat())
        .with_double_sided(true)
        .additive();
    let deck = quad(
        wall.at(u0 - 0.25, 0.0085, row.deep + 0.02),
        wall.u * (u1 - u0 + 0.7),
        wall.n * 1.1,
    );
    // Its lit side is the inner one, which shows once the door stands open.
    let inner = quad(
        Vec3::new(0.02, 0.02, -0.022),
        Vec3::Y * (row.top - row.foot - 0.07),
        Vec3::X * (row.wide - 0.04),
    );
    let glow = [
        add("locker-glow", deck, light.clone()),
        add("locker-glow", inner, light),
    ];

    // It lies on the water as it would on any other.
    const SCALE: f32 = 1.2;
    let sit = Quat::from_mat4(&Mat4::from_cols(
        wall.u.extend(0.0),
        wall.n.extend(0.0),
        (-wall.v).extend(0.0),
        Vec3::ZERO.extend(1.0),
    )) * Quat::from_rotation_y(2.5);
    let home = Pose3::new(wall.at(duck_at.0, duck_at.1, out + 0.024 * SCALE), sit);
    let duck = aged::lone_duck(scene, mats, SCALE, home);
    scene.set_visible(duck, false);
    Some(Brim {
        stream,
        rings,
        spill,
        cloud,
        leaf,
        shut: wall.rotation(),
        pool,
        glow,
        duck,
        home,
        run: 0.0,
        reach: 0.0,
        open: 0.0,
    })
}

/// How much runs out of the tap after `t` seconds: it spits, chokes and then runs.
fn flow(t: f32) -> f32 {
    let spits = (0.62 * (t * 9.3).sin() + 0.55 * (t * 23.0 + 1.0).sin()).clamp(0.0, 1.0);
    let runs = ((t - CLEAR + 0.35) / 0.5).clamp(0.0, 1.0);
    spits * (1.0 - runs) + runs * (1.0 + 0.05 * (t * 31.0).sin())
}

fn show(scene: &mut Scene, node: NodeId, on: bool) {
    if scene.graph().world_visible(node) != on {
        scene.set_visible(node, on);
    }
}

impl Brim {
    /// Steps on by `passed` seconds. `today` is whether any of it is there.
    pub(super) fn pose(&mut self, scene: &mut Scene, passed: f32, today: bool) {
        self.tap(scene, passed, today);
        self.locker(scene, passed, today);
    }

    fn tap(&mut self, scene: &mut Scene, passed: f32, today: bool) {
        // The puzzle shows the stream while the tap is open.
        let on = scene.graph().world_visible(self.stream);
        self.run = if on { self.run + passed } else { 0.0 };
        let step = if self.run > LEAKS {
            CREEPS * (1.0 - self.reach / (FAR * 1.15))
        } else if on {
            0.0
        } else {
            -DRIES
        };
        self.reach = (self.reach + step * passed).clamp(0.0, FAR);
        let flow = flow(self.run);
        let rust = (1.0 - (self.run - CLEAR) / 1.6).clamp(0.0, 1.0);
        if on {
            if let Some(node) = scene.transform_mut(self.stream) {
                let wide = flow.max(1e-3).sqrt() * (1.0 + 0.5 * rust * flow);
                node.scale = Vec3::new(wide, 1.0, wide);
            }
            if let Some(node) = self.rings.and_then(|rings| scene.transform_mut(rings)) {
                node.scale = Vec3::splat(flow.clamp(0.02, 1.0));
            }
            if let Some(water) = scene.material_mut(self.stream) {
                let (clear, brown) = ([0.78, 0.92, 0.87], [0.30, 0.095, 0.022]);
                for (k, part) in water.color.iter_mut().enumerate() {
                    *part = clear[k] + (brown[k] - clear[k]) * rust;
                }
                water.opacity = 0.42 + 0.46 * rust;
            }
        }
        let wet = self.reach > 0.0 && today;
        show(scene, self.spill, wet);
        if wet && let Some(shader) = scene.shader_mut(self.spill) {
            shader.uniforms[10][0] = self.reach;
            shader.uniforms[10][3] = if on { (0.2 + 0.6 * rust) * rust } else { 0.0 };
        }
        let cloudy = (1.0 - (self.run - CLEAR) / 7.0).clamp(0.0, 1.0) * (self.run / 0.8).min(1.0);
        let cloud = on && cloudy > 0.0;
        show(scene, self.cloud, cloud);
        if cloud && let Some(shader) = scene.shader_mut(self.cloud) {
            shader.uniforms[0][2] = 0.92 * cloudy;
            shader.uniforms[0][3] = 0.10 + 0.13 * self.run.min(4.0);
        }
    }

    fn locker(&mut self, scene: &mut Scene, passed: f32, today: bool) {
        let Some(leaf) = scene.graph().node(self.leaf).map(|n| n.transform) else {
            return;
        };
        let ajar = (leaf.rotation.angle_between(self.shut) / WIDE_OPEN).clamp(0.0, 1.0);
        let on = ajar > 0.01 && today;
        self.open = if ajar > 0.01 { self.open + passed } else { 0.0 };
        for node in [self.pool, self.duck, self.glow[0], self.glow[1]] {
            show(scene, node, on);
        }
        if !on {
            return;
        }
        let t = self.open;
        if let Some(shader) = scene.shader_mut(self.pool) {
            shader.uniforms[1][0] = t;
        }
        for node in self.glow {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = ajar * ajar;
            }
        }
        if let Some(node) = scene.transform_mut(self.glow[1]) {
            node.position = leaf.position;
            node.rotation = leaf.rotation;
        }
        // The duck comes up, and bobs.
        let stir = (-t * 0.9).exp();
        let out = self.home.rotation * Vec3::Y;
        let up = self.home.rotation * Vec3::NEG_Z;
        let at = self.home.position - out * (0.075 * stir * (t * 5.2).cos())
            + up * (0.030 * stir * (t * 3.1).sin() + 0.004 * (t * 0.9).sin());
        let rock = Quat::from_rotation_x((0.50 * stir + 0.05) * (t * 5.9).sin())
            * Quat::from_rotation_z((0.36 * stir + 0.05) * (t * 4.7).cos())
            * Quat::from_rotation_y(0.5 * (t * 0.31).sin());
        if let Some(node) = scene.transform_mut(self.duck) {
            node.position = at;
            node.rotation = self.home.rotation * rock;
        }
    }
}
