// The sea of the Pier. It is level: a film on the floor of the tank that runs out from what fell in,
// comes up between the plywood, and gets waves of its own once the first of them has gone through. No
// side of it is ever drawn: where it ends it is as thin as a film. What it mirrors is worked out, not
// rendered. `noise2` and `hash21` are put before this.

struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
@group(1) @binding(1) var tex_sampler: sampler;
@group(1) @binding(2) var tex0: texture_2d<f32>;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
};

const TOWER: vec2<f32> = vec2<f32>(4.4, -4.0);
const CLOTH: f32 = -14.0;
const FLOOR: f32 = -1.3;
const NONE: f32 = 1e5;

// custom: 0 level, time, front, how far the film has run; 1..3 pools (x, z, radius, how high they
// stand); 4 moon and its light; 5 lamp and its light; 6 where the beam ends, how hard it blows;
// 7 rain, thunder, whether the sky is open, how fast the sea rises; 8 boat (x, z, there), key light;
// 9 the light of the canvas, of the hall, of the tower, how green the first water is; 10 where the film runs out from (x, z), and
// the raft of a guest (x, z); 11 how far that is afloat, and seconds since a splash at (z, w); 12 who
// has the moon (x, z), and the way from them past it.

fn front_at(p: vec2<f32>) -> f32 { return distance(p, TOWER) - model.custom[0].z; }
// How much of a sea there is at `p`: none of it before the first wave.
fn alive_at(p: vec2<f32>) -> f32 { return smoothstep(0.6, -2.2, front_at(p)) * step(0.01, model.custom[0].z); }

// Height of the swell over the level, and its slope.
fn swell(p: vec2<f32>, t: f32) -> vec3<f32> {
    let deep = clamp((model.custom[0].x - FLOOR) * 1.2, 0.0, 1.0);
    let wild = (1.0 + 1.5 * model.custom[6].w + min(abs(model.custom[7].w) * 1.4, 0.9)) * deep * mix(0.30, 1.0, alive_at(p));
    var sum = vec3<f32>(0.0);
    var ways = array<vec4<f32>, 6>(
        vec4<f32>(0.12, 0.99, 1.4, 0.040), vec4<f32>(-0.45, 0.89, 2.2, 0.022), vec4<f32>(0.71, 0.70, 3.6, 0.0105),
        vec4<f32>(-0.88, 0.47, 5.9, 0.0058), vec4<f32>(0.33, 0.94, 9.3, 0.0030), vec4<f32>(0.95, -0.31, 13.7, 0.0017));
    for (var i = 0; i < 6; i++) {
        let w = ways[i];
        let phase = dot(p, w.xy) * w.z + t * sqrt(9.8 * w.z) * 0.42 + f32(i) * 1.7;
        sum += vec3<f32>(sin(phase), w.xy * (w.z * cos(phase))) * w.w * wild;
    }
    // Calmer round the boat, so that none of it comes in.
    let b = max(abs(p - model.custom[8].xy) - vec2<f32>(0.75, 1.3), vec2<f32>(0.0));
    return sum * mix(1.0, smoothstep(-0.5, 1.4, length(b)), model.custom[8].z);
}

// The first wave, and the ones that come up behind it where the plywood stood.
fn crest(p: vec2<f32>) -> f32 {
    let front = model.custom[0].z;
    if (front <= 0.0 || front > 26.5) { return 0.0; }
    let off = front_at(p);
    let first = 0.44 * exp(-(off + 0.35) * (off + 0.35) * 2.0);
    let behind = max(-off - 1.0, 0.0);
    let rows = 0.17 * exp(-behind * 0.30) * smoothstep(-0.9, -2.0, off) * sin((p.y - 10.2) * 2.99 + 1.57 - behind * 1.1);
    let hull = max(abs(p - model.custom[8].xy) - vec2<f32>(0.75, 1.3), vec2<f32>(0.0));
    return (first + rows) * mix(1.0, smoothstep(0.0, 1.6, length(hull)), 0.8 * model.custom[8].z);
}

// How high the water stands at `p` without its waves.
fn stand(p: vec2<f32>) -> f32 {
    let pot = model.custom[1];
    return max(model.custom[0].x, select(FLOOR - 0.02, pot.w, distance(p, pot.xy) < pot.z + 0.45));
}

@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    var p = (model.world * vec4<f32>(pos, 1.0)).xyz;
    p.y = stand(p.xz) + swell(p.xz, model.custom[0].y).x + crest(p.xz);
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    out.world_pos = p;
    return out;
}

// The floor under `p`, if the water is over it: a step of the lighthouse, a landing, or the tank.
fn floor_at(p: vec2<f32>, level: f32) -> f32 {
    let d = p - TOWER;
    let a = abs(d);
    if (max(a.x, a.y) > 2.6 || max(a.x, a.y) < 1.5) { return FLOOR; }
    // How far round one has come: three metres of steps and a landing, three times.
    var s = 0.0;
    if (d.y > 1.5 && d.x > -1.5) { s = d.x + 1.5; }
    else if (d.x > 1.5) { s = 5.6 - d.y; }
    else if (d.y < -1.5) { s = 9.7 - d.x; }
    else { return select(FLOOR, 0.0, level > 0.0); }
    let flight = min(floor(s / 4.1), 2.0);
    let tread = min(floor((s - flight * 4.1) / 3.0 * 7.0) + 1.0, 8.0);
    let top = 1.4 * flight + 1.4 * tread / 8.0;
    return select(FLOOR, top, top < level);
}

// How near `p` is to something of the lighthouse that stands in the water at `level`: the tower, a
// post of the stairs, or the step they go under at. `0.0` is far.
fn stands_at(p: vec2<f32>, level: f32) -> f32 {
    let d = p - TOWER;
    let k = clamp(level / 5.6, 0.0, 1.0);
    let girth = 1.45 - 0.43 * ((1.0 - (1.0 - k) * (1.0 - k)) * 0.9 + 0.1 * k);
    var near = exp(-abs(length(d) - girth) * 6.0) * step(-0.1, level);
    var turned = array<vec2<f32>, 3>(d, vec2<f32>(-d.y, d.x), -d);
    for (var i = 0; i < 3; i++) {
        let a = turned[i];
        let base = 1.4 * f32(i);
        let n = clamp(round((a.x + 1.5) / 3.0 * 7.0 - 0.5), 0.0, 6.0);
        let foot = base + 1.4 * (n + 1.0) / 8.0;
        let post = length(vec2<f32>(a.x - (n + 0.5) * 3.0 / 7.0 + 1.5, a.y - 2.55)) - 0.05;
        near = max(near, exp(-max(post, 0.0) * 9.0) * step(foot - 0.14, level) * step(level, foot + 1.0));
        // Where the flight goes under, right across it.
        let under = floor((level - base) / 1.4 * 8.0) * 3.0 / 7.0 - 1.5;
        let over = step(1.46, a.y) * step(a.y, 2.66) * step(base, level) * step(level, base + 1.45);
        near = max(near, exp(-abs(a.x - under) * 6.5) * over);
    }
    return near;
}

// How far inside the edge of the water `p` is, in metres.
fn inside(p: vec2<f32>) -> f32 {
    let rough = (noise2(p * 1.1 + 3.0) - 0.5) * 1.1 + (noise2(p * 3.3) - 0.5) * 0.42 + (noise2(p * 9.7) - 0.5) * 0.10;
    let pot = model.custom[1];
    let puddle = pot.z - distance(p, pot.xy) + rough * 0.45;
    let ran = model.custom[0].w;
    // It runs ahead in fingers, the further the longer.
    let film = select(-9.0, ran - distance(p, model.custom[10].xy) + rough * clamp(ran * 0.5, 0.3, 2.2), ran > 0.0);
    return max(max(puddle, film), select(-9.0, 9.0, model.custom[0].z > 0.0));
}

fn canvas(at: vec3<f32>, soft: f32) -> vec3<f32> {
    let horizon = 4.75;
    let up = 0.775 * (1.0 - (at.y - horizon) / 4.85);
    let down = 0.775 + 0.225 * (horizon - at.y) / 6.05;
    let uv = vec2<f32>((at.x + 10.0) / 20.0, select(down, up, at.y > horizon));
    let c = textureSampleLevel(tex0, tex_sampler, clamp(uv, vec2<f32>(0.002), vec2<f32>(0.998)), soft).rgb;
    return c * model.custom[9].x * smoothstep(10.4, 9.0, at.y);
}

// How far along `r` from `p` a box begins.
fn box(p: vec3<f32>, r: vec3<f32>, low: vec3<f32>, high: vec3<f32>) -> f32 {
    let way = select(r, vec3<f32>(1e-5), abs(r) < vec3<f32>(1e-5));
    let a = (low - p) / way;
    let b = (high - p) / way;
    let near = max(max(min(a.x, b.x), min(a.y, b.y)), min(a.z, b.z));
    let last = min(min(max(a.x, b.x), max(a.y, b.y)), max(a.z, b.z));
    return select(NONE, near, near > 0.0 && near < last);
}

// How much of a light at `at` comes off the water: a long path to whoever looks, as rough water has it.
fn path(p: vec3<f32>, n: vec3<f32>, look: vec3<f32>, at: vec3<f32>, wide: f32) -> f32 {
    let to = normalize(at - p);
    let h = normalize(to - look);
    let c = max(dot(n, h), 0.02);
    return exp((1.0 - 1.0 / (c * c)) / wide) / (0.35 + 3.0 * max(-look.y, 0.04));
}

// Dashes of light, `k` how close together: of one size to the eye, however far they are.
fn dashes(k: f32, aside: f32, on: f32, t: f32) -> f32 {
    let up = log(1.0 + max(on, 0.0)) * 26.0;
    let dash = noise2(vec2<f32>(aside / (0.10 + 0.035 * max(on, 0.0)) + 40.0, up + t * 0.7)) * 0.72 + noise2(vec2<f32>(aside * 9.0 - 17.0, up * 2.1 - t * 1.6)) * 0.28;
    let least = mix(0.92, 0.36, k);
    return smoothstep(least, least + 0.13, dash) * smoothstep(0.02, 0.25, k) + 0.10 * k;
}

// The long path of a light at `at` over the water to whoever looks from `eye`: dashes of light on the
// backs of the waves, close together down the middle and scattered at its sides, as far as the water
// goes. `sway` is how far the waves push it aside here.
fn column(q: vec2<f32>, eye: vec3<f32>, at: vec3<f32>, level: f32, sway: f32, t: f32) -> f32 {
    let to = at.xz - eye.xz;
    let long = max(length(to), 1e-3);
    let way = to / long;
    let on = dot(q - eye.xz, way);
    let aside = dot(q - eye.xz, vec2<f32>(-way.y, way.x)) + sway;
    let high = max(eye.y - level, 0.1);
    // Where flat water would show it.
    let mirror = long * high / (high + max(at.y - level, 0.1));
    let wide = 0.16 + 0.075 * max(on, 0.0);
    let there = smoothstep(mirror * 0.25, mirror * 0.95, on) * mix(1.0, 0.62, smoothstep(mirror, long + 2.0, on)) * smoothstep(1.2, 3.0, long);
    return dashes(exp(-aside * aside / (wide * wide)) * there, aside, on, t);
}

// The path of a moon in somebody's hands. It is too near for the lie of the water to say where: it
// begins under the moon and leads on past it, the way they look.
fn trail(q: vec2<f32>, from_: vec2<f32>, way: vec2<f32>, moon: vec2<f32>, sway: f32, t: f32) -> f32 {
    let on = dot(q - from_, way);
    let long = dot(moon - from_, way);
    let aside = dot(q - from_, vec2<f32>(-way.y, way.x)) + sway;
    let wide = 0.26 + 0.10 * max(on, 0.0);
    // A moon that lies somewhere has it on this side only.
    let last = long + mix(11.0, 1.6, smoothstep(1.5, 4.5, long));
    let there = smoothstep(-0.2, 0.7, on) * smoothstep(last, last * 0.35, on);
    return dashes(exp(-aside * aside / (wide * wide)) * there, aside, on, t);
}

// What a ray from the water sees.
fn mirrored(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let hall = model.custom[9].y;
    var t = (8.7 - p.y) / max(r.y, 0.02);
    var seen = vec3<f32>(0.006, 0.0065, 0.007) * hall;
    // The black drapes down both sides, in their folds, and the front of the hall with its lamp.
    let side = (select(-9.3, 9.3, r.x > 0.0) - p.x) / select(min(r.x, -1e-4), max(r.x, 1e-4), r.x > 0.0);
    if (side < t) {
        t = side;
        // No two of them are as wide or as deep, and rough water runs them together.
        let z = p.z + r.z * side;
        let fold = 0.5 + 0.5 * sin(z * 4.3 + 2.6 * sin(z * 0.83) + 1.7 * sin(z * 1.9 + 1.0));
        let deep = noise2(vec2<f32>(z * 0.7, 3.0)) * (1.0 - smoothstep(0.8, 3.0, soft));
        seen = vec3<f32>(0.007 + 0.014 * fold * fold * deep) * hall;
    }
    let shore = (19.0 - p.z) / max(r.z, 1e-4);
    if (r.z > 0.0 && shore < t) {
        t = shore;
        let y = p.y + r.y * shore;
        seen = vec3<f32>(0.050, 0.043, 0.035) * hall * (0.25 + 0.75 * smoothstep(5.5, 0.5, y));
    }
    let edge = (12.0 - p.z) / max(r.z, 1e-4);
    if (r.z > 0.0 && edge < t && p.y + r.y * edge < 0.0) { t = edge; seen = vec3<f32>(0.022, 0.022, 0.021) * hall; }
    let back = (CLOTH - p.z) / min(r.z, -1e-4);
    let cloth = canvas(p + r * back, soft);
    if (r.z < 0.0 && back < t) { t = back; seen = cloth; }
    // The lighthouse, white with dark bands, and the plaster it stands on.
    let flat_r = normalize(r.xz + vec2<f32>(1e-5));
    let to = TOWER - p.xz;
    let ahead = dot(to, flat_r);
    let off = abs(to.x * flat_r.y - to.y * flat_r.x);
    let run = ahead / max(length(r.xz), 1e-3);
    let y = p.y + r.y * run;
    if (ahead > 0.0 && run < t) {
        let thick = mix(1.45, 1.0, clamp(y / 6.0, 0.0, 1.0));
        let there = (1.0 - smoothstep(thick - 0.12, thick + 0.12, off)) * (1.0 - smoothstep(6.0, 6.3, y));
        let band = smoothstep(0.42, 0.58, abs(fract(y / 2.3) - 0.5) * 2.0);
        let round = 0.45 + 0.55 * smoothstep(1.45, 0.2, off);
        seen = mix(seen, vec3<f32>(mix(0.10, 0.52, band) * round) * model.custom[9].z, there);
        t = mix(t, run, there);
    }
    let rock = box(p, r, vec3<f32>(1.85, FLOOR, -6.55), vec3<f32>(6.95, 0.0, -1.45));
    if (rock < t) { t = rock; seen = vec3<f32>(0.060, 0.058, 0.054) * hall; }
    // The jetty: its deck against the light, and its posts.
    let deck = box(p, r, vec3<f32>(-2.62, -0.32, 1.0), vec3<f32>(-0.38, 0.0, 12.1));
    if (deck < t) {
        t = deck;
        let plank = 0.7 + 0.3 * step(0.16, fract((p.z + r.z * deck) * 4.8));
        seen = vec3<f32>(0.066, 0.053, 0.040) * hall * plank;
    }
    let rail = box(p, r, vec3<f32>(-2.66, -0.4, 1.0), vec3<f32>(-0.34, 0.9, 12.1));
    if (rail < t) {
        let z = p.z + r.z * rail;
        let post = 1.0 - smoothstep(0.05, 0.10, abs(fract((z - 11.4) / 3.1 + 0.5) - 0.5) * 3.1);
        seen = mix(seen, vec3<f32>(0.085, 0.070, 0.052) * hall, post);
    }
    let boat = model.custom[8];
    let deep = model.custom[0].x;
    let hull = box(p, r, vec3<f32>(boat.x - 0.76, deep - 0.3, boat.y - 1.32), vec3<f32>(boat.x + 0.76, deep + 0.36, boat.y + 1.32));
    if (hull < t && boat.z > 0.5) { t = hull; seen = vec3<f32>(0.20, 0.035, 0.022) * hall; }
    // The moon and the lamp, which nothing here is in front of.
    let moon = model.custom[4];
    let m = moon.xyz - p;
    let md = length(m - r * max(dot(m, r), 0.0));
    let big = select(1.08, 0.30, moon.w < 0.9);
    let blur = 0.16 + soft * 0.10;
    seen += vec3<f32>(0.98, 0.97, 0.93) * moon.w * (1.0 - smoothstep(big - blur, big + blur, md));
    seen += vec3<f32>(0.5, 0.55, 0.62) * moon.w * 0.10 * exp(-md * 0.7);
    let lamp = model.custom[5];
    let l = lamp.xyz - p;
    let ld = length(l - r * max(dot(l, r), 0.0));
    seen += vec3<f32>(1.0, 0.86, 0.6) * lamp.w * (2.2 * exp(-ld * ld * 7.0) + 0.05 * exp(-ld * 1.3));
    return seen;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = model.custom[0].y;
    let p = in.world_pos;
    let q = p.xz;
    let eye = scene.camera_pos.xyz;
    let far = distance(p, eye);
    let level = model.custom[0].x;
    let reach = inside(q);
    if (reach < -0.34 || (p.z < CLOTH + 0.02 && model.custom[7].z < 0.5)) { discard; }

    // The small waves are worked out here, finer than the grid; far away they are too small to see.
    let big = swell(q, t);
    let sea = alive_at(q);
    let fine = 1.0 / (1.0 + far * 0.16);
    let e = 0.03;
    let drift = vec2<f32>(t * 0.21, t * 0.33);
    let r0 = noise2(q * 4.0 + drift) + 0.5 * noise2(q * 9.0 - drift * 1.7);
    let rx = noise2((q + vec2<f32>(e, 0.0)) * 4.0 + drift) + 0.5 * noise2((q + vec2<f32>(e, 0.0)) * 9.0 - drift * 1.7);
    let rz = noise2((q + vec2<f32>(0.0, e)) * 4.0 + drift) + 0.5 * noise2((q + vec2<f32>(0.0, e)) * 9.0 - drift * 1.7);
    let gale = 1.0 + 1.6 * model.custom[6].w;
    var slope = big.yz + vec2<f32>(rx - r0, rz - r0) / e * 0.017 * fine * gale * mix(0.35, 1.0, sea);
    let c0 = crest(q);
    slope += vec2<f32>(crest(q + vec2<f32>(e, 0.0)) - c0, crest(q + vec2<f32>(0.0, e)) - c0) / e;

    // Rings: rain, what the boat sends out, and the raft.
    let rain = model.custom[7].x;
    let cell = floor(q * 3.2);
    let h = vec2<f32>(hash21(cell), hash21(cell + 17.0));
    let age = fract(t * 1.3 + h.x * 7.0);
    let drop = (fract(q * 3.2) - 0.25 - 0.5 * h) / 3.2;
    let dl = max(length(drop), 1e-4);
    let ring = (dl - age * 0.22) / 0.018;
    slope += drop / dl * exp(-ring * ring) * (1.0 - age) * 0.9 * rain * fine;
    let boat = model.custom[8];
    let b = max(abs(q - boat.xy) - vec2<f32>(0.74, 1.28), vec2<f32>(0.0));
    let bd = length(b);
    slope += normalize(b + vec2<f32>(1e-4)) * 0.06 * sin(bd * 13.0 - t * 5.0) * exp(-bd * 2.2) * boat.z;
    let raft = q - model.custom[10].zw;
    let rd = max(length(raft), 1e-3);
    slope += raft / rd * 0.13 * sin(rd * 15.0 - t * 4.2) * exp(-max(rd - 0.35, 0.0) * 1.5) * model.custom[11].x;

    let since = model.custom[11].y;
    let hit = q - model.custom[11].zw;
    let hd = max(length(hit), 1e-3);
    let wave = (hd - 0.08 - since * 0.75) / 0.075;
    let rolls_out = exp(-wave * wave) * exp(-since * 1.9);
    slope += hit / hd * rolls_out * 1.1 * sin(wave * 2.0);

    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let look = normalize(p - eye);
    let facing = clamp(dot(-look, n), 0.02, 1.0);
    let fresnel = 0.022 + 0.978 * pow(1.0 - facing, 5.0);
    var r = reflect(look, n);
    r = normalize(vec3<f32>(r.x, abs(r.y) + 0.012, r.z));
    let soft = clamp(0.6 + far * 0.10, 0.6, 4.0);
    // Black water in the dark mirrors far more than one thinks.
    var light = mirrored(p, r, soft) * min(fresnel * 1.7 + 0.09, 1.0);

    // Where something of today's lies it is as clear and as green as a sea in August.
    var tint = 0.0;
    for (var i = 1; i < 4; i++) {
        let pool = model.custom[i];
        tint = max(tint, step(0.1, pool.z) * smoothstep(pool.z * 1.5 + 0.01, pool.z * 0.4, distance(q, pool.xy)));
    }
    tint = max(tint, model.custom[9].w);
    tint = max(tint, 0.55 * boat.z * smoothstep(1.5, 0.1, bd));

    // The paths of the lights: a faint one off the lie of the water, and in it the flashes of the
    // small waves that happen to stand right.
    let calm = normalize(vec3<f32>(-slope.x * 0.5, 1.0, -slope.y * 0.5));
    let chop = q * 19.0 + vec2<f32>(t * 0.9, -t * 1.3);
    let tilt = vec2<f32>(noise2(chop), noise2(chop + 31.0)) - 0.5;
    let small = 1.0 / (1.0 + far * 0.05);
    let quick = normalize(vec3<f32>(-slope.x * 1.1 - tilt.x * 0.24 * small, 1.0, -slope.y * 1.1 - tilt.y * 0.24 * small));
    let moon = model.custom[4];
    light += vec3<f32>(0.80, 0.90, 1.0) * moon.w * (path(p, calm, look, moon.xyz, 0.030) * 0.16 + path(p, quick, look, moon.xyz, 0.0035) * 0.9);
    let lamp = model.custom[5];
    light += vec3<f32>(1.0, 0.72, 0.38) * lamp.w * (path(p, calm, look, lamp.xyz, 0.022) * 0.10 + path(p, quick, look, lamp.xyz, 0.0030) * 0.8);
    light += vec3<f32>(1.0, 0.95, 0.86) * boat.w * path(p, quick, look, vec3<f32>(8.2, 7.7, 12.4), 0.0014) * 0.35;

    let sway = slope.x * 1.6;
    let uneven = 0.40 + 0.60 * smoothstep(-0.22, 0.20, tilt.x);
    let whole = smoothstep(0.5, 0.9, moon.w);
    let who = model.custom[12];
    let led = trail(q, who.xy, who.zw, moon.xz, sway, t) * (1.0 - whole) * step(0.05, moon.w);
    let gleam = column(q, eye, moon.xyz, level, sway, t) * whole + led;
    // One in somebody's hands is too near for a path: it lies in a ring of splinters.
    let under = p - moon.xyz;
    let ring_k = exp(-dot(under, under) * 0.22) * (1.0 - whole) * step(0.05, moon.w);
    let splinter = noise2(vec2<f32>(q.x * 5.6 + slope.x * 6.0, q.y * 13.0 + slope.y * 9.0 - t * 0.8)) * 0.62 + noise2(q * vec2<f32>(13.0, 29.0) + t) * 0.38;
    let least = mix(0.90, 0.42, ring_k);
    let near_moon = smoothstep(least, least + 0.24, splinter) * smoothstep(0.02, 0.2, ring_k);
    light += vec3<f32>(0.80, 0.88, 0.95) * (gleam * 0.95 + near_moon * 0.30) * uneven * sea;
    light += vec3<f32>(1.0, 0.74, 0.42) * column(q, eye, lamp.xyz, level, sway, t) * min(lamp.w, 1.0) * 0.45 * uneven * sea;

    // The water itself: next to nothing, but for what comes back out of a crest with a light behind it.
    let glow = exp(-distance(p, lamp.xyz) * 0.22) * lamp.w;
    let moonlit = exp(-distance(q, moon.xz) * 0.16) * moon.w;
    let thin = smoothstep(0.02, 0.09, big.x + c0 * 0.35);
    var body = mix(vec3<f32>(0.0095, 0.0250, 0.0310), vec3<f32>(0.006, 0.105, 0.115), tint);
    body *= 0.7 + 0.6 * glow + 1.6 * model.custom[7].y;
    body += vec3<f32>(0.004, 0.016, 0.019) * thin * (0.4 + moonlit + glow);
    // Near the moon its light goes in and comes back, on the sides of the swell that face it.
    let faces = clamp(0.5 - 1.6 * dot(slope, normalize(moon.xz - q + vec2<f32>(1e-4))), 0.0, 1.0);
    body += vec3<f32>(0.010, 0.026, 0.031) * faces * min(moonlit * 2.2, 1.0) * sea;

    // Foam: on the first wave, and a line of it where something stands in the water.
    let bits = noise2(q * 5.0 + vec2<f32>(t * 0.3, -t * 0.22)) * 0.55 + noise2(q * 15.0 - t * 0.4) * 0.45;
    let front = front_at(q);
    let rolls = step(0.01, model.custom[0].z) * step(model.custom[0].z, 26.5);
    // It breaks along its lip, and what breaks is drawn out down its back.
    let round = atan2(q.y - TOWER.y, q.x - TOWER.x);
    let lip = front + 0.45 + 0.16 * (noise2(vec2<f32>(round * 9.0, t * 0.6)) - 0.5);
    let threads = noise2(vec2<f32>(round * 75.0, front * 1.5 + t * 0.5)) * 0.5 + noise2(vec2<f32>(round * 190.0, front * 4.3 - t * 0.3)) * 0.5;
    let cap = exp(-lip * lip * 60.0) * (0.45 + 0.55 * smoothstep(0.25, 0.5, threads));
    let back = smoothstep(-2.6, -0.5, front) * smoothstep(0.12, -0.05, lip) * smoothstep(0.48, 0.86, threads) * 0.42;
    var foam = rolls * max(cap, back);
    let low = smoothstep(0.30, -0.15, level) * smoothstep(-0.95, -0.6, level);
    let rock = length(max(abs(q - TOWER) - vec2<f32>(2.5), vec2<f32>(0.0)));
    foam = max(foam, exp(-rock * 13.0) * smoothstep(0.38, 0.66, bits + 0.1) * 0.7 * low);
    let at_post = vec2<f32>(abs(q.x + 1.5) - 1.08, (fract((q.y - 11.4) / 1.55 + 0.5) - 0.5) * 1.55);
    let post = max(length(at_post) - 0.09, 0.0) + max(0.8 - q.y, 0.0) * 9.0;
    foam = max(foam, exp(-post * 16.0) * smoothstep(0.3, 0.6, bits + 0.12) * 0.6 * low);
    // The lighthouse has its line at whatever level there is, and a broad one while that changes.
    let stir = min(abs(model.custom[7].w) * 1.6, 1.0);
    let stands = stands_at(q, level) * sea;
    let lace = smoothstep(0.80 - 0.42 * stands - 0.10 * stir, 1.04 - 0.42 * stands, bits + 0.22);
    foam = max(foam, lace * smoothstep(0.12, 0.42, stands) * (0.62 + 0.38 * stir));
    foam = max(foam, exp(-bd * 16.0) * smoothstep(0.4, 0.7, bits + 0.12) * boat.z * 0.45);
    foam = max(foam, rolls_out * exp(-since * 1.5) * smoothstep(0.25, 0.6, bits + 0.1));
    // The hard lamp of the studio lies on the lighthouse and the end of the jetty.
    let key = boat.w * smoothstep(8.5, 3.0, distance(q, vec2<f32>(1.2, -1.5)));
    let white = vec3<f32>(0.34, 0.375, 0.385) * (0.50 * model.custom[9].y + 0.6 * moonlit + 0.6 * glow + 1.1 * key);
    let color = mix(body * (1.0 - fresnel) + light, white, foam);

    // Through a film of it one sees the floor, darker for being wet, and ahead of it runs a dark rim.
    let deep = max(p.y - FLOOR, 0.0);
    // The steps can be made out under it for as long as there is little of it over them.
    let under_ = floor_at(q, level);
    let steps = 0.42 + 0.58 * (1.0 - exp(-max(p.y - under_, 0.0) * 2.4));
    let film = select(0.60 + 0.40 * (1.0 - exp(-deep * 4.5)), steps, under_ > FLOOR);
    let shine = clamp(max(light.r, max(light.g, light.b)) * 1.5, 0.0, 1.0);
    let there = smoothstep(0.0, 0.07, reach);
    let rim = smoothstep(-0.34, -0.02, reach) * 0.55;
    let alpha = mix(rim, max(max(film, shine), foam), there);
    // A bead of light along the edge itself, where the film is round.
    let bead = exp(-(reach - 0.05) * (reach - 0.05) * 900.0) * step(-0.02, reach) * smoothstep(0.35, 0.1, deep);
    return vec4<f32>(mix(vec3<f32>(0.004), color, there) + vec3<f32>(0.045, 0.05, 0.05) * bead * model.custom[9].y, alpha);
}
