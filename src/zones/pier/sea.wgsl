// The sea of the Pier. Where there is no water yet nothing is drawn, and the plywood shows. What it
// mirrors is worked out, not rendered: the painted sky, the moon, the lamp, the lighthouse and the
// black drapes. `noise2`, `hash21` and `net` are put before this.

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

// custom: 0 level, time, front, where the lane ends; 1..3 pools (x, z, radius, how high they stand);
// 4 moon and its light; 5 lamp and its light; 6 where the beam ends, how hard it blows;
// 7 rain, thunder, whether the sky is open, how fast the sea rises; 8 boat (x, z, there), key light;
// 9 the light of the canvas, of the hall, of the tower, foam of the boards.

fn front_at(p: vec2<f32>) -> f32 { return distance(p, TOWER) - model.custom[0].z; }

// Height of the swell over the level, and its slope.
fn swell(p: vec2<f32>, t: f32) -> vec3<f32> {
    let wild = 1.0 + 1.6 * model.custom[6].w + min(abs(model.custom[7].w) * 1.5, 1.0);
    var sum = vec3<f32>(0.0);
    var ways = array<vec4<f32>, 5>(
        vec4<f32>(0.12, 0.99, 1.5, 0.034), vec4<f32>(-0.45, 0.89, 2.3, 0.021),
        vec4<f32>(0.71, 0.70, 3.7, 0.011), vec4<f32>(-0.88, 0.47, 5.9, 0.0060), vec4<f32>(0.33, 0.94, 8.7, 0.0036));
    for (var i = 0; i < 5; i++) {
        let w = ways[i];
        let phase = dot(p, w.xy) * w.z + t * sqrt(9.8 * w.z) * 0.42 + f32(i) * 1.7;
        sum += vec3<f32>(sin(phase), w.xy * (w.z * cos(phase))) * w.w * wild;
    }
    // Calmer round the boat, so that none of it comes in.
    let b = max(abs(p - model.custom[8].xy) - vec2<f32>(0.75, 1.3), vec2<f32>(0.0));
    return sum * mix(1.0, smoothstep(-0.5, 1.4, length(b)), model.custom[8].z);
}
fn crest(p: vec2<f32>) -> f32 {
    let front = model.custom[0].z;
    if (front <= 0.0 || front > 26.5) { return 0.0; }
    let off = front_at(p) + 0.7;
    return 0.42 * exp(-off * off * 1.7) + 0.10 * exp(-(off + 2.1) * (off + 2.1) * 1.4);
}

// How high the water stands at `p` without its waves: at the level of the sea where there is one, and
// where it ends it goes down to the floor in a round edge, like a drop's.
fn stand(p: vec2<f32>) -> f32 {
    let level = model.custom[0].x;
    var y = mix(FLOOR, level, 1.0 - smoothstep(-0.9, 0.35, front_at(p)));
    for (var i = 1; i < 4; i++) {
        let pool = model.custom[i];
        let k = 1.0 - smoothstep(pool.z - 0.5, pool.z + 0.15, distance(p, pool.xy));
        y = max(y, mix(FLOOR, max(pool.w, FLOOR), k));
    }
    let lane = (1.0 - smoothstep(0.75, 1.35, abs(p.x - 0.9))) * (1.0 - smoothstep(-0.4, 0.5, p.y - model.custom[0].w));
    return max(y, mix(FLOOR, level, lane));
}

@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    var p = (model.world * vec4<f32>(pos, 1.0)).xyz;
    let y = stand(p.xz);
    let deep = smoothstep(FLOOR, FLOOR + 0.7, y);
    p.y = y + swell(p.xz, model.custom[0].y).x * deep + crest(p.xz);
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    out.world_pos = p;
    return out;
}

// How much water there is at `p`.
fn wet(p: vec2<f32>) -> f32 {
    let rough = (noise2(p * 2.3) - 0.5) * 0.7 + (noise2(p * 7.1) - 0.5) * 0.22;
    var there = 0.0;
    for (var i = 1; i < 4; i++) {
        let pool = model.custom[i];
        there = max(there, 1.0 - smoothstep(pool.z - 0.16, pool.z, distance(p, pool.xy) + rough * 0.45));
    }
    let lane = 1.0 - smoothstep(1.05, 1.25, abs(p.x - 0.9) + rough * 0.4);
    let open = 1.0 - smoothstep(-0.2, 0.2, p.y - model.custom[0].w + rough * 1.6);
    there = max(there, lane * open);
    return max(there, 1.0 - smoothstep(-0.15, 0.15, front_at(p) + rough * 0.8));
}

fn canvas(at: vec3<f32>, soft: f32) -> vec3<f32> {
    let horizon = 4.75;
    let up = 0.775 * (1.0 - (at.y - horizon) / 4.85);
    let down = 0.775 + 0.225 * (horizon - at.y) / 6.05;
    let uv = vec2<f32>((at.x + 10.0) / 20.0, select(down, up, at.y > horizon));
    let c = textureSampleLevel(tex0, tex_sampler, clamp(uv, vec2<f32>(0.002), vec2<f32>(0.998)), soft).rgb;
    return c * model.custom[9].x * smoothstep(10.4, 9.0, at.y);
}

// What a ray from the water sees.
fn mirrored(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let ceiling = 8.7;
    var t = (ceiling - p.y) / max(r.y, 0.02);
    var seen = vec3<f32>(0.007) * model.custom[9].y;
    let side = (select(-9.3, 9.3, r.x > 0.0) - p.x) / select(-max(abs(r.x), 1e-4), max(abs(r.x), 1e-4), r.x > 0.0);
    if (side < t) {
        t = side;
        let z = p.z + r.z * side;
        let fold = 0.5 + 0.5 * sin(z * 6.1);
        seen = vec3<f32>(0.010 + 0.022 * fold * fold) * model.custom[9].y;
    }
    let back = (CLOTH - p.z) / min(r.z, -1e-4);
    let cloth = canvas(p + r * back, soft);
    if (r.z < 0.0 && back < t) { t = back; seen = cloth; }
    // The lighthouse, white with dark bands.
    let flat_r = normalize(r.xz + vec2<f32>(1e-5));
    let to = TOWER - p.xz;
    let ahead = dot(to, flat_r);
    let off = abs(to.x * flat_r.y - to.y * flat_r.x);
    let run = ahead / max(length(r.xz), 1e-3);
    let y = p.y + r.y * run;
    if (ahead > 0.0 && run < t) {
        let there = (1.0 - smoothstep(1.05, 1.35, off)) * (1.0 - smoothstep(5.6, 6.1, y));
        let band = smoothstep(0.4, 0.6, abs(fract(y / 2.3) - 0.5) * 2.0);
        let round = 0.55 + 0.45 * smoothstep(1.4, 0.2, off);
        seen = mix(seen, vec3<f32>(mix(0.16, 0.55, band) * round) * model.custom[9].z, there);
    }
    // The moon and the lamp.
    let moon = model.custom[4];
    let m = moon.xyz - p;
    let md = length(m - r * max(dot(m, r), 0.0));
    let blur = 0.25 + soft * 0.14;
    seen += vec3<f32>(0.98, 0.97, 0.93) * moon.w * (1.0 - smoothstep(1.08 - blur, 1.08 + blur, md));
    seen += vec3<f32>(0.5, 0.55, 0.62) * moon.w * 0.12 * exp(-md * 0.7);
    let lamp = model.custom[5];
    let l = lamp.xyz - p;
    let ld = length(l - r * max(dot(l, r), 0.0));
    seen += vec3<f32>(1.0, 0.86, 0.6) * lamp.w * (1.6 * exp(-ld * ld * 7.0) + 0.05 * exp(-ld * 1.3));
    return seen;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = model.custom[0].y;
    let p = in.world_pos;
    let eye = scene.camera_pos.xyz;
    let far = distance(p, eye);
    let here = wet(p.xz);
    let open = model.custom[7].z;
    if (here < 0.02 || (p.z < CLOTH + 0.02 && open < 0.5)) { discard; }

    // The small waves are worked out here, finer than the grid; far away they are too small to see.
    let big = swell(p.xz, t);
    let fine = 1.0 / (1.0 + far * 0.10);
    let e = 0.03;
    let q = p.xz;
    let drift = vec2<f32>(t * 0.21, t * 0.33);
    let r0 = noise2(q * 5.0 + drift) + 0.55 * noise2(q * 11.0 - drift * 1.7);
    let rx = noise2((q + vec2<f32>(e, 0.0)) * 5.0 + drift) + 0.55 * noise2((q + vec2<f32>(e, 0.0)) * 11.0 - drift * 1.7);
    let rz = noise2((q + vec2<f32>(0.0, e)) * 5.0 + drift) + 0.55 * noise2((q + vec2<f32>(0.0, e)) * 11.0 - drift * 1.7);
    var slope = big.yz + vec2<f32>(rx - r0, rz - r0) / e * 0.021 * fine * (1.0 + 1.3 * model.custom[6].w);
    let c0 = crest(q);
    slope += vec2<f32>(crest(q + vec2<f32>(e, 0.0)) - c0, crest(q + vec2<f32>(0.0, e)) - c0) / e;
    let s0 = stand(q);
    slope += vec2<f32>(stand(q + vec2<f32>(e, 0.0)) - s0, stand(q + vec2<f32>(0.0, e)) - s0) / e;

    // Rings: rain, and what the boat sends out.
    let rain = model.custom[7].x;
    let cell = floor(q * 3.2);
    let h = vec2<f32>(hash21(cell), hash21(cell + 17.0));
    let age = fract(t * 1.3 + h.x * 7.0);
    let drop = (fract(q * 3.2) - 0.25 - 0.5 * h) / 3.2;
    let dl = max(length(drop), 1e-4);
    let ring = (dl - age * 0.22) / 0.018;
    slope += drop / dl * exp(-ring * ring) * (1.0 - age) * 0.8 * rain * fine;
    let boat = model.custom[8];
    let b = max(abs(q - boat.xy) - vec2<f32>(0.74, 1.28), vec2<f32>(0.0));
    let bd = length(b);
    slope += normalize(b + vec2<f32>(1e-4)) * 0.07 * sin(bd * 13.0 - t * 5.0) * exp(-bd * 2.2) * boat.z;

    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let look = normalize(p - eye);
    let facing = clamp(dot(-look, n), 0.02, 1.0);
    let fresnel = 0.03 + 0.97 * pow(1.0 - facing, 5.0);
    var r = reflect(look, n);
    r = normalize(vec3<f32>(r.x, abs(r.y) + 0.015, r.z));
    let soft = clamp(1.0 + far * 0.10, 1.0, 4.5);
    var light = mirrored(p, r, soft) * mix(0.55, 1.0, fresnel);
    light *= min(fresnel * 1.5 + 0.10, 1.0);

    // Where something of today's lies it is as clear and as green as a sea in August.
    var alive = 0.0;
    for (var i = 1; i < 4; i++) {
        let pool = model.custom[i];
        alive = max(alive, step(0.1, pool.z) * smoothstep(2.6, 0.7, distance(q, pool.xy)));
    }
    alive = max(alive, 0.7 * boat.z * smoothstep(1.6, 0.2, bd));
    // Glitter from the hard lamp over the set.
    let key = normalize(vec3<f32>(8.2, 7.7, 12.4) - p);
    let half_way = normalize(key - look);
    light += vec3<f32>(1.0, 0.95, 0.86) * boat.w * (pow(max(dot(n, half_way), 0.0), 420.0) * 5.0 + alive * pow(max(dot(n, half_way), 0.0), 90.0) * 0.5);

    // And from the moon, wherever it is: its path.
    let to_moon = model.custom[4].xyz - p;
    let half_moon = normalize(normalize(to_moon) - look);
    light += vec3<f32>(0.86, 0.92, 1.0) * model.custom[4].w * pow(max(dot(n, half_moon), 0.0), 240.0) * 2.6 / (1.0 + 0.05 * dot(to_moon, to_moon));

    // The water itself.
    let glow = exp(-distance(p, model.custom[5].xyz) * 0.22) * model.custom[5].w;
    var body = mix(vec3<f32>(0.003, 0.012, 0.014), vec3<f32>(0.010, 0.165, 0.175), alive) * (0.55 + 0.45 * smoothstep(-0.05, 0.05, big.x)) * (0.35 + 0.8 * model.custom[9].y + 1.2 * glow + 1.5 * model.custom[7].y);
    let moonlit = exp(-distance(p.xz, model.custom[4].xz) * 0.16) * model.custom[4].w;
    body += vec3<f32>(0.010, 0.030, 0.036) * moonlit;

    // Foam: on the first wave, along whatever stands in it, and where the water ends.
    let bits = noise2(q * 6.0 + vec2<f32>(t * 0.3, -t * 0.22)) * 0.6 + noise2(q * 17.0 - t * 0.4) * 0.4;
    let front = front_at(q);
    let rolling = select(0.0, 1.0, model.custom[0].z > 0.0 && model.custom[0].z < 26.5);
    var foam = rolling * smoothstep(-2.4, -0.5, front) * smoothstep(0.30, 0.62, bits + 0.12);
    let rock = max(abs(q - TOWER) - vec2<f32>(2.5), vec2<f32>(0.0));
    foam = max(foam, exp(-length(rock) * 9.0) * smoothstep(0.35, 0.7, bits + 0.2) * smoothstep(0.35, -0.2, model.custom[0].x));
    let jetty = max(abs(q - vec2<f32>(-1.5, 6.5)) - vec2<f32>(1.1, 5.5), vec2<f32>(0.0));
    foam = max(foam, exp(-length(jetty) * 12.0) * smoothstep(0.4, 0.75, bits + 0.18) * 0.8 * smoothstep(0.1, -0.1, model.custom[0].x));
    foam = max(foam, exp(-bd * 10.0) * smoothstep(0.4, 0.75, bits + 0.12) * boat.z * 0.6);
    foam = max(foam, (1.0 - smoothstep(0.02, 0.5, here)) * smoothstep(0.2, 0.5, bits + 0.15));
    // The brush of whoever painted the plywood is still in it: a white edge on every swell.
    let ridge = big.x + 0.012 * (noise2(q * vec2<f32>(1.3, 3.1) + 7.0) - 0.5);
    let brush = noise2(q * vec2<f32>(3.0, 11.0) + vec2<f32>(t * 0.12, t * 0.25));
    foam = max(foam, smoothstep(0.026, 0.060, ridge) * smoothstep(0.42, 0.74, brush) * 0.55);
    let white = vec3<f32>(0.42, 0.45, 0.46) * (0.45 * model.custom[9].y + 0.7 * moonlit + 0.8 * glow + 0.25);
    let color = mix(body * (1.0 - fresnel) + light, white, foam * 0.85);
    let clear = mix(0.90, 1.0, fresnel);
    let deep = clamp((model.custom[0].x + 1.3) * 0.5, 0.0, 1.0);
    let alpha = max(mix(clear, 1.0, deep * 0.7), foam) * smoothstep(0.02, 0.30, here);
    return vec4<f32>(color, alpha);
}
