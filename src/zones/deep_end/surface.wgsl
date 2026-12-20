// The surface of a pool. The facts of the pool itself (POOL, BED, ROOM, ...) and `noise` are put
// before this, and `caustic` after it.

struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
@group(1) @binding(1) var tex_sampler: sampler;
@group(1) @binding(2) var tex0: texture_2d<f32>;
@group(1) @binding(3) var tex1: texture_2d<f32>;
@group(1) @binding(4) var tex2: texture_2d<f32>;
@group(1) @binding(5) var tex3: texture_2d<f32>;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
};
@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    var p = (model.world * vec4<f32>(pos, 1.0)).xyz;
    p.y -= sunk(p.xz - DRAIN.xz);
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    out.world_pos = p;
    return out;
}

// The shape of the surface.

// How far the gulp that is under way has got, from 0 to 1.
fn gulped() -> f32 {
    var gulps = GULPS;
    for (var i = 0; i < 3; i++) {
        let k = (model.custom[11].y - gulps[i].x) / gulps[i].y;
        if (k > 0.0 && k < 1.0) { return k; }
    }
    return 1.0;
}
// How far the pull of the drain takes the surface down, `q` from its middle.
fn sunk(q: vec2<f32>) -> f32 {
    let f = model.custom[0];
    let r2 = dot(q, q);
    var heap = 0.0;
    let gulp = model.custom[1].w;
    if (gulp > 0.0 && r2 < 1.0) {
        // Out of the sump first, then up: a bubble lifts a dome, which bursts and falls back as a ring.
        let k = gulped();
        let r = sqrt(r2);
        let dome = exp(-pow(r / LEAK.z, 4.0));
        let off = (r - 0.10 - 0.22 * k) / 0.085;
        let mound = mix(dome, 0.55 * exp(-off * off), smoothstep(0.45, 0.95, k));
        // Never smooth, and torn once it has burst.
        let t = scene.time.x;
        let torn = mix(0.22, 1.1, smoothstep(0.25, 0.7, k));
        let rough = noise(q * 7.0 + vec2<f32>(t * 1.1, -t * 0.8)) - 0.5 + 0.5 * torn * (noise(q * 19.0 + vec2<f32>(-t * 2.3, t * 1.9)) - 0.5);
        heap = (max(DRAIN.y - f.x, 0.0) + 0.015) * min(gulp / 0.05, 1.0) * (1.0 - smoothstep(0.34, 0.56, r))
            + gulp * mound * (1.0 + rough * (0.5 + torn * 0.5));
    }
    if (f.w + model.custom[1].x < 0.0005 || r2 > DISH.z * DISH.z) { return -heap; }
    let a = DRAIN.w;
    let pull = f.w / (1.0 + r2 / DISH.x) + model.custom[1].x / pow(1.0 + r2 / (a * a), 1.35);
    return pull * (1.0 - smoothstep(DISH.y, DISH.z, sqrt(r2))) - heap;
}
// Where `q` from the drain would be had the whirl not turned: what it carries round keeps to that.
fn unturned(q: vec2<f32>) -> vec2<f32> {
    let a = model.custom[0].z;
    let c = cos(a); let s = sin(a);
    return vec2<f32>(c * q.x - s * q.y, s * q.x + c * q.y);
}
// The ridges the turning winds about the throat, as a height: three broad ones, and finer ones that
// run ahead of them. As high as they are far out, so they are equally steep everywhere; `stray` is
// how much they wander, the same for neighbouring points.
fn ridges(q: vec2<f32>, stray: vec2<f32>) -> f32 {
    let r2 = dot(q, q);
    let l = 0.5 * log(r2 + 0.002);
    let a = atan2(q.y, q.x);
    let turned = model.custom[0].z;
    let one = 3.0 * (a + turned) - 7.0 * l + 3.2 * stray.x;
    let two = 5.0 * (a + 1.42 * turned) - 15.0 * l + 4.0 * stray.y;
    let three = 9.0 * (a + 1.95 * turned) - 30.0 * l + 5.0 * stray.x;
    let crest = 0.5 + 0.5 * cos(one);
    return exp(l) * (0.036 * crest * crest + 0.0085 * cos(two) + 0.0034 * cos(three) * smoothstep(1.4, 0.5, r2));
}
// Bubbles, where `k` of the water at `p` is froth: how much of it they cover, and how light they are.
// Single ones where there is little, lying close where there is much; from afar only their tone.
fn froth(p: vec2<f32>, k: f32, px: f32) -> vec2<f32> {
    var cover = 0.0;
    var shade = 0.0;
    for (var i = 0; i < 3; i++) {
        let scale = 34.0 * pow(1.9, f32(i));
        let g = p * scale + f32(i) * vec2<f32>(17.3, 5.9);
        let c = floor(g);
        let h = vec3<f32>(hash(c + 1.7), hash(c + 9.1), hash(c + 23.9));
        let off = g - c - 0.5 - (h.xy - 0.5) * 0.46;
        let size = 0.12 + 0.17 * h.z;
        let soft = clamp(px * scale, 0.02, 0.6);
        let d = length(off);
        let there = step(hash(c + 41.0), k * 1.5) * smoothstep(0.6, 0.25, px * scale);
        let one = there * smoothstep(size + soft * 0.5, size - soft * 0.5, d);
        // A shell with a bright side: thin in the middle.
        let ball = 0.50 + 0.55 * smoothstep(size * 0.35, size, d) + 0.9 * smoothstep(size * 0.45, 0.0, length(off + size * vec2<f32>(0.35, 0.30)));
        if (one > cover) { cover = mix(cover, 1.0, one); shade = ball; }
    }
    // Packed, they close into a skin with a grain.
    let grain = noise(p * 61.0) * 0.6 + noise(p * 137.0) * 0.4;
    let skin = smoothstep(0.52, 1.05, k + 0.55 * (grain - 0.5));
    let from_afar = k * k * 0.55 * smoothstep(0.004, 0.012, px);
    return vec2<f32>(max(max(cover * 0.9, skin), from_afar), mix(max(shade, 0.8), 0.62 + 0.75 * grain, skin));
}
const RIPPLES = array<vec4<f32>, 10>(
    vec4<f32>(2.3, 1.1, 0.8, 0.0026), vec4<f32>(-1.4, 3.1, 1.0, 0.0032), vec4<f32>(4.6, -2.3, 1.3, 0.0042),
    vec4<f32>(1.2, -6.1, 1.6, 0.0056), vec4<f32>(-7.3, -3.7, 1.9, 0.0058), vec4<f32>(8.9, 6.2, 2.2, 0.0052),
    vec4<f32>(-5.1, 12.7, 2.6, 0.0050), vec4<f32>(17.3, -4.9, 3.1, 0.0046), vec4<f32>(-13.1, -17.9, 3.6, 0.0040),
    vec4<f32>(21.7, 19.3, 4.2, 0.0034));
// How much further than they ought to the ripples bend what is under them: so small, they would
// hardly be seen to.
const BENDS = 3.4;
// The slope of the slow ripples no larger water is ever without: the longest are the flattest, or
// they would tear the image of the vault into patches. `px` is the size of a pixel.
fn ripples(p: vec2<f32>, px: f32) -> vec2<f32> {
    let t = scene.time.x;
    let w = p + 0.16 * vec2<f32>(sin(p.y * 1.7 + t * 0.31), sin(p.x * 1.3 - t * 0.27));
    var s = vec2<f32>(0.0);
    for (var i = 0; i < 10; i++) {
        let r = RIPPLES[i];
        let k = length(r.xy);
        let seen = exp(-k * k * px * px * 0.5);
        s += r.xy / k * (r.w * seen * cos(dot(r.xy, w) + r.z * t + f32(i) * 2.1));
    }
    // Ruffled here, calm there.
    let patchy = 0.75 + 0.45 * sin(p.x * 0.9 + t * 0.11) * sin(p.y * 0.7 - t * 0.09 + 1.0);
    // Somebody has only just got out, in 1988.
    return s * patchy * (1.0 + 3.6 * model.custom[0].y) * mix(3.4, 1.0, model.custom[1].z);
}
// The bell's three strokes, running over the whole pool from its edge.
fn strokes(way: vec2<f32>, since: f32, px: f32) -> vec2<f32> {
    let r = max(length(way), 0.05);
    var sum = 0.0;
    for (var i = 0; i < 3; i++) {
        let age = since - TOLL.x * f32(i);
        if (age <= 0.0) { continue; }
        let off = r - TOLL.y * age;
        sum += (1.0 - 0.2 * f32(i)) * cos(off * 8.0) * exp(-off * off / 0.30) * (1.0 - age / 6.0);
    }
    return way / r * sum * 0.46 / (1.0 + 0.07 * r) * exp(-64.0 * px * px * 0.4);
}
// Rings running outwards from where something touched the water.
fn rings(p: vec2<f32>, px: f32) -> vec2<f32> {
    var s = vec2<f32>(0.0);
    for (var i = 12; i < 16; i++) {
        let ring = model.custom[i];
        let age = model.custom[1].y - ring.z;
        // A ring of less than no force is the bell.
        if (ring.w < 0.0 && age > 0.0 && age < 6.0) { s += strokes(p - ring.xy, age, px); continue; }
        if (ring.w <= 0.0 || age < 0.0 || age > 4.5) { continue; }
        let way = p - ring.xy;
        let r = max(length(way), 0.001);
        let off = r - 0.46 * age;
        let wide = 0.07 + 0.075 * age;
        let k = 46.0 / (1.0 + 0.35 * age);
        let seen = exp(-k * k * px * px * 0.4);
        let fade = (1.0 - age / 4.5) / (1.0 + 2.2 * r);
        s += way / r * (ring.w * seen * fade * cos(off * k) * exp(-off * off / (wide * wide)));
    }
    return s;
}

// The knock of the plug: a shiver that runs out from the drain over the whole pool, and the short
// chop it leaves between the walls.
fn shivers(p: vec2<f32>, px: f32) -> vec2<f32> {
    // Before that it only stirs, as far as the sluice is wound.
    let stir = model.custom[2].w;
    let k = model.custom[11].x + 0.13 * stir * stir;
    if (k < 0.004) { return vec2<f32>(0.0); }
    let since = model.custom[11].y + scene.time.x * step(0.001, stir) + 4.0 * stir;
    let way = p - DRAIN.xz;
    let r = max(length(way), 0.05);
    let front = 2.9 * model.custom[11].y + 6.5 * stir;
    let here = smoothstep(front + 0.35, front - 0.25, r);
    let run = cos(27.0 * r - 34.0 * since) * exp(-27.0 * 27.0 * px * px * 0.5) / (1.0 + 0.18 * r);
    // No two of its little waves are alike.
    let e = 0.02;
    let a = p * 9.0 + vec2<f32>(since * 2.1, -since * 1.7);
    let b = p * 15.0 - vec2<f32>(since * 2.9, since * 2.3);
    let height = noise(a) + 0.6 * noise(b);
    let chop = vec2<f32>(noise(a + vec2<f32>(e * 9.0, 0.0)) + 0.6 * noise(b + vec2<f32>(e * 15.0, 0.0)),
                         noise(a + vec2<f32>(0.0, e * 9.0)) + 0.6 * noise(b + vec2<f32>(0.0, e * 15.0))) - height;
    let patchy = (0.35 + 1.1 * noise(p * 1.7 + 11.0)) * exp(-300.0 * px * px);
    return (way / r * run * 0.15 + chop / e * 0.020 * patchy) * k * here;
}

// What floats: its outline on the water and its colour in the mirror.

fn box(p: vec2<f32>, at: vec2<f32>, yaw: f32, half: vec2<f32>, soft: f32) -> f32 {
    let d = p - at;
    let c = cos(yaw); let s = sin(yaw);
    let q = abs(vec2<f32>(c * d.x - s * d.y, s * d.x + c * d.y)) - half + soft;
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - soft;
}
// Distance from the nearest outline, and which it is.
fn afloat(p: vec2<f32>) -> vec2<f32> {
    var near = vec2<f32>(50.0, 0.0);
    let bed = model.custom[2];
    let mid = bed.xy + vec2<f32>(sin(bed.z), cos(bed.z)) * -0.06;
    let b = box(p, mid, bed.z, vec2<f32>(0.301, 0.85), 0.06);
    if (b < near.x) { near = vec2<f32>(b, 1.0); }
    for (var k = 0; k < 5; k++) {
        // The tube, two guests, the ring and the board.
        let i = select(k + 3, k + 6, k > 2);
        let g = model.custom[i];
        var d = length(p - g.xy) - g.z;
        if (g.w > 0.0) { d = max(d, g.w - length(p - g.xy)); }
        if (g.w < 0.0) { d = box(p, g.xy, -g.w - 8.0, vec2<f32>(g.z * 0.64, g.z), 0.05); }
        if (d < near.x) { near = vec2<f32>(d, f32(i)); }
    }
    let duck = length(p - model.custom[11].zw) - 0.056;
    if (duck < near.x) { near = vec2<f32>(duck, 11.0); }
    // The lane floats, four at a time; one that is not there is far away.
    let size = (POOL.yw - POOL.xz) / 4095.0;
    var least = 1e4;
    var which = 0.0;
    for (var i = 0; i < 3; i++) {
        let number = model.custom[6 + i];
        let x = floor(number / 4096.0);
        let dx = p.x - POOL.x - x * size.x;
        let dz = p.y - POOL.z - (number - x * 4096.0) * size.y;
        let far = dx * dx + dz * dz + step(number, vec4<f32>(-0.5)) * 1e4;
        let one = min(min(far.x, far.y), min(far.z, far.w));
        if (one < least) {
            least = one;
            which = f32(i * 4) + select(select(select(3.0, 2.0, far.z <= one), 1.0, far.y <= one), 0.0, far.x <= one);
        }
    }
    let d = sqrt(least) - 0.052;
    if (d < near.x) { near = vec2<f32>(d, 22.0 + which); }
    return near;
}
fn tall(id: f32) -> f32 {
    if (id < 1.5) { return 0.10; }
    if (id < 3.5) { return 0.175; }
    if (id < 8.0) { return 0.085; }
    if (id < 9.5) { return 0.18; }
    if (id < 10.5) { return 0.03; }
    if (id < 11.5) { return 0.12; }
    return 0.03;
}
fn paint(id: f32, p: vec2<f32>) -> vec3<f32> {
    if (id < 1.5) {
        let bed = model.custom[2];
        let d = p - bed.xy;
        let x = cos(bed.z) * d.x - sin(bed.z) * d.y;
        return mix(vec3<f32>(0.42, 0.045, 0.02), vec3<f32>(0.62, 0.58, 0.48),
                   step(0.5, fract((x + 0.3125) / 0.25)));
    }
    if (id < 3.5) { return vec3<f32>(0.012); }
    if (id < 8.0) { return vec3<f32>(0.55, 0.45, 0.36); }
    if (id < 9.5) {
        // White, with four bands of orange.
        let off = p - model.custom[9].xy;
        let band = abs(fract(atan2(off.y, off.x) / 1.5708) - 0.5);
        return mix(vec3<f32>(0.46, 0.18, 0.05), vec3<f32>(0.58, 0.54, 0.44), smoothstep(0.19, 0.22, band));
    }
    if (id < 10.5) { return vec3<f32>(0.40, 0.17, 0.09); }
    if (id < 11.5) { return vec3<f32>(0.52, 0.36, 0.06); }
    let k = (id - 22.0) % 3.0;
    if (k < 0.5) { return vec3<f32>(0.42, 0.07, 0.045); }
    if (k < 1.5) { return vec3<f32>(0.62, 0.58, 0.48); }
    return vec3<f32>(0.04, 0.17, 0.30);
}

@fragment
fn fs_main(in: VertOut, @builtin(front_facing) above: bool) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let to = p - scene.camera_pos.xyz;
    let far = length(to);
    let ray = to / max(far, 1e-4);
    let px = max(length(fwidth(p.xz)), 0.0004);
    if (!above) {
        // From beneath: a window overhead onto the room, and the pool mirrored round it.
        let bends = ripples(p.xz, px) * 2.6 + rings(p.xz, px) + shivers(p.xz, px);
        let up = normalize(vec3<f32>(-bends.x, 1.0, -bends.y));
        let facing = clamp(dot(up, ray), 0.0, 1.0);
        let window = smoothstep(0.645, 0.72, facing);
        let down = reflect(ray, up);
        var seen = below(p, vec3<f32>(down.x, -abs(down.y), down.z)) * 0.92;
        if (window > 0.0) {
            let out_ = refract(ray, -up, 1.33);
            seen = mix(seen, mirrored(p, select(ray, out_, dot(out_, out_) > 0.5), far) * vec3<f32>(0.78, 0.98, 0.94), window * 0.94);
        }
        let toward_ = max(dot(normalize(ray + vec3<f32>(bends.x, 0.0, bends.y) * 2.0), SUN.xyz), 0.0);
        seen += vec3<f32>(0.95, 1.10, 0.95) * pow(toward_, 60.0) * 1.6 * sunlit(p);
        let through = water_between(p, p.y + 0.001);
        let haze = pool_haze(p, through, model.custom[1].z);
        return vec4<f32>(mix(seen, haze.rgb, haze.a), 1.0);
    }
    let force = model.custom[0].y;
    let q = p.xz - DRAIN.xz;
    let r = length(q);

    // The slope of the surface: the funnel, the ridges on it, the ripples, the rings.
    var slope = vec2<f32>(0.0);
    // How much of the water is air, and where its bubbles are carried.
    var air = 0.0;
    var threads = 0.0;
    let core = model.custom[1].x;
    let carried = unturned(q);
    if (model.custom[0].w + core > 0.001 && r < DISH.z) {
        let e = 0.004 + 0.02 * r;
        let here = sunk(q);
        slope = -vec2<f32>(sunk(q + vec2<f32>(e, 0.0)) - here, sunk(q + vec2<f32>(0.0, e)) - here) / e;
        let reach = (1.0 - smoothstep(1.2, 2.75, r)) * force;
        if (reach > 0.0) {
            let f = 0.006 + 0.012 * r;
            let stray = vec2<f32>(noise(carried * 1.7 + 3.0), noise(carried * 2.9 + 8.0));
            let s = ridges(q, stray);
            let bump = vec2<f32>(ridges(q + vec2<f32>(f, 0.0), stray) - s, ridges(q + vec2<f32>(0.0, f), stray) - s) / f;
            slope += clamp(bump, vec2<f32>(-0.5), vec2<f32>(0.5)) * reach * smoothstep(0.05, 0.30, r);
            // Air is drawn in at the lip of the throat and wound out of it in strings, along the backs
            // of the ridges.
            let open = smoothstep(0.25, 1.0, core);
            let back_ = 0.5 + 0.5 * cos(3.0 * (atan2(q.y, q.x) + model.custom[0].z) - 7.0 * 0.5 * log(r * r + 0.002) + 3.2 * stray.x + 0.9);
            let strings = smoothstep(0.80, 1.0, back_) * smoothstep(0.35, 0.75, noise(carried * 6.0));
            air = strings * exp(-r * 1.15) * 0.72 * reach * open;
            // Down the throat itself it is drawn out into threads.
            let drop = sunk(q) - model.custom[0].w;
            let steep_ = smoothstep(0.7, 1.8, length(slope));
            air *= 1.0 - steep_;
            let spin = 1.6 * model.custom[0].z + 2.4 * drop;
            let round = vec2<f32>(cos(spin) * q.x - sin(spin) * q.y, sin(spin) * q.x + cos(spin) * q.y) / max(r, 0.02);
            let thread = noise(round * 5.0 + 3.0) * 0.55 + noise(round * 13.0) * 0.45;
            threads = smoothstep(0.54, 0.80, thread) * steep_ * force * open * smoothstep(0.07, 0.16, r) * 0.55;
        }
    }
    // The first bubbles from under the plug, as it comes off its seat.
    let stir = model.custom[2].w;
    if (stir > 0.02 && r < 0.75) {
        let t = scene.time.x;
        let rise_ = noise(q * 7.0 + vec2<f32>(t * 0.9, -t * 0.7)) * 0.55 + noise(q * 17.0 - vec2<f32>(t * 1.6, t * 1.1)) * 0.45;
        let patch_ = smoothstep(0.12 + 0.55 * stir, 0.02, r + 0.16 * (noise(q * 4.0 + t * 0.4) - 0.5));
        air = max(air, patch_ * smoothstep(0.62 - 0.22 * stir, 0.78, rise_) * (0.35 + 0.45 * stir));
        // Where they break it wells up and trembles.
        let e = 0.015;
        let w = q * 21.0 + vec2<f32>(0.0, t * 5.0);
        slope += vec2<f32>(noise(w + vec2<f32>(e * 21.0, 0.0)) - noise(w), noise(w + vec2<f32>(0.0, e * 21.0)) - noise(w)) / e * 0.012 * patch_ * stir;
    }
    var foam = 0.0;
    // The gulps: a bubble comes up under the last of the water. Clear until it bursts, then full of
    // air where it is thrown highest and where it falls back; ragged at its foot.
    var spume = vec2<f32>(0.0);
    var skirt = 0.0;
    if (model.custom[1].w > 0.002 && r < 0.6) {
        let t = scene.time.x;
        let k = gulped();
        let e = 0.012;
        let here = sunk(q);
        slope -= vec2<f32>(sunk(q + vec2<f32>(e, 0.0)) - here, sunk(q + vec2<f32>(0.0, e)) - here) / e;
        let grain = noise(q * 26.0 + t * 1.4) * 0.6 + noise(q * 57.0 - t * 2.1) * 0.4;
        let high = p.y - DRAIN.y;
        let crest = smoothstep(0.35, 0.95, high / max(model.custom[1].w, 0.01));
        let burst = smoothstep(0.22, 0.60, k);
        let much = burst * (0.16 + 0.62 * crest) + 0.20 * smoothstep(0.06, 0.02, high);
        spume = froth(q * (1.0 - 0.35 * k), clamp(much * (0.25 + 1.5 * grain), 0.0, 1.0), px);
        skirt = smoothstep(0.004, 0.018, high + 0.022 * (grain - 0.5)) * smoothstep(0.60, 0.46, r);
    }
    let today = model.custom[1].z;
    var trickle = 0.0;
    if (LEAK.w > 0.5 && today > 0.5 && model.custom[0].x > -1.6) {
        // Where the stream from the vault goes in: a ring of froth, and waves running out from it.
        let way = p.xz - LEAK.xy;
        let d = length(way);
        if (d < 1.6) {
            let beat = cos(d * 52.0 - scene.time.x * 17.0) * exp(-d * 2.6) * exp(-52.0 * 52.0 * px * px * 0.3);
            slope += way / max(d, 0.01) * beat * 0.20;
            let ragged = 0.045 + 0.03 * noise(vec2<f32>(atan2(way.y, way.x) * 3.0, scene.time.x * 9.0));
            trickle = smoothstep(ragged + 0.02, ragged - 0.02, d) * (0.5 + 0.5 * noise(way * 130.0 + scene.time.x * 8.0));
            let bubbles = noise(way * 85.0 + vec2<f32>(scene.time.x * 0.3, 0.0)) * smoothstep(0.32, 0.06, d);
            trickle = max(trickle, smoothstep(0.62, 0.8, bubbles) * 0.8);
        }
    }
    let ringing = rings(p.xz, px) + shivers(p.xz, px);
    let steep = length(slope + ringing);
    let calm = ripples(p.xz, px) + ringing;

    // Nearly out, it no longer ends in a straight line: it lies in tongues, draws back to the grate
    // and laps about.
    var shore = 1.0;
    if (LEAK.w > 0.5 && model.custom[0].z > 0.0) {
        let t = scene.time.x;
        let depth = p.y - depth_at(p.z);
        let w = p.xz + 0.16 * vec2<f32>(noise(p.xz * 2.7) - 0.5, noise(p.xz * 2.7 + 9.0) - 0.5);
        let turned_ = vec2<f32>(0.80 * w.x - 0.60 * w.y, 0.60 * w.x + 0.80 * w.y);
        let uneven = 0.62 * noise(w * 1.9 + 7.0) + 0.29 * noise(turned_ * 5.3) + 0.09 * noise(w * 11.7 + turned_ * 3.0);
        let lap = 0.010 * sin(t * 2.1 + 7.0 * noise(p.xz * 1.1)) * smoothstep(0.16, 0.0, depth);
        let left = depth + lap - 0.085 * uneven - 0.030 * smoothstep(0.5, 2.6, r);
        shore = smoothstep(0.0, 0.012 + px * 0.25, left);
        // Bubbles where it laps at the tiles, here and there.
        let torn = noise(p.xz * 4.7 + vec2<f32>(t * 0.21, 3.0));
        // A hand wide, however flat the bottom is there.
        let from_edge = left / mix(0.10, 0.19, smoothstep(BED.w - 0.2, BED.w + 0.2, p.z));
        air = max(air, exp(-pow((from_edge - 0.05) / 0.06, 2.0)) * smoothstep(0.42, 0.75, torn) * 0.60 * min(force * 3.0 + 0.12, 1.0));
        shore = max(shore, skirt);
        if (shore <= 0.0) { discard; }
    }

    // Where it meets the tiles and what floats it climbs a little, and that edge catches the light.
    let wall = min(min(p.x - POOL.x, POOL.y - p.x), min(p.z - POOL.z, POOL.w - p.z));
    foam *= smoothstep(0.1, 1.3, wall);
    air *= smoothstep(0.02, 0.5, wall);
    let thing = afloat(p.xz);
    let d = max(thing.x, 0.0);
    let big = select(0.35, 1.0, thing.y < 10.5);
    let e = 0.01;
    var to_wall = vec2<f32>(0.0);
    if (wall == p.x - POOL.x) { to_wall.x = -1.0; } else if (wall == POOL.y - p.x) { to_wall.x = 1.0; }
    else if (wall == p.z - POOL.z) { to_wall.y = -1.0; } else { to_wall.y = 1.0; }
    slope += calm + to_wall * 0.5 * exp(-max(wall, 0.0) / 0.012);
    if (d < 0.1) {
        let off = vec2<f32>(afloat(p.xz + vec2<f32>(e, 0.0)).x, afloat(p.xz + vec2<f32>(0.0, e)).x) - thing.x;
        slope -= off / e * 0.6 * big * exp(-d / (0.016 * big));
    }
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));

    // The water itself, deeper in colour where it is deep.
    let hit = bed(p, ray);
    let floor_ = p + ray * hit.x;
    let lit = sunlit(floor_);
    let thick = 1.0 - exp(-hit.x * murk());
    var rgb = deep_at(floor_.y) * mix(0.85, 1.5, lit) * thick;
    var a = thick;
    // The ripples bend the tiles and the lanes. What is down there is drawn already, and more may lie
    // on it than tiles: so this only moves their pattern, taking light away where a joint or a lane
    // comes to lie and giving it back where one was.
    let slow = calm * BENDS;
    let bent_ = ray + refract(ray, normalize(vec3<f32>(-slow.x, 1.0, -slow.y)), 0.752) - refract(ray, vec3<f32>(0.0, 1.0, 0.0), 0.752);
    let wide_ = px * (1.0 + hit.x / max(far, 0.5));
    if (wide_ < 0.04 && hit.x > 0.08) {
        let moved = bed(p, bent_);
        let was = pattern(p + ray * hit.x, hit.y, wide_);
        let is = pattern(p + bent_ * moved.x, moved.y, wide_);
        if (moved.y == hit.y) {
            let gives = max(is - was, vec3<f32>(0.0)) * mix(vec3<f32>(0.50), vec3<f32>(2.6, 2.2, 2.1), lit) * (1.0 - thick);
            let keeps = clamp(dot(is, vec3<f32>(0.4)) / max(dot(was, vec3<f32>(0.4)), 1e-3), 0.12, 1.0);
            let fades = smoothstep(0.08, 0.35, hit.x) * smoothstep(0.04, 0.02, wide_);
            rgb += gives * fades;
            a = 1.0 - (1.0 - a) * mix(1.0, keeps, fades);
        }
    }
    // Where the water is not level the view through it is bent, and so is that of the slide's mouth,
    // which the eye would miss most: both are drawn here, over what is really there.
    var cover = smoothstep(0.012, 0.05, steep) * smoothstep(0.05, 0.42, hit.x);
    if (LEAK.w > 0.5 && hit.y > 1.5 && ray.z < 0.0) {
        cover = max(cover, 1.0 - smoothstep(TUBE.y + 0.04, TUBE.y + 0.24, length(floor_.xy - MOUTH.xy)));
    }
    // The sun's light on the bottom, gathered by the swell overhead or, in 1988, by the ripples of
    // the pool itself.
    if (lit > 0.0 && cover < 1.0) {
        let top = floor_.xz + SUN.xz * ((9.0 - floor_.y) / SUN.y);
        let net = mix(max(caustic(top * 2.3, scene.time.x * 1.7, 1.0) - 0.75, 0.0) * 1.5,
                      max(caustic(top, scene.time.x * 0.8, 1.0) - 0.80, 0.0), today);
        let tile = textureSampleLevel(tex0, tex_sampler, floor_.xz / 1.2, 3.0).rgb;
        let facing = select(max(-sign(ray.x) * SUN.x, 0.0), SUN.y, hit.y < 0.5);
        // It takes some depth to gather it.
        rgb += tile * net * facing * lit * (1.0 - thick) * 1.5 * smoothstep(0.05, 0.9, hit.x);
    }

    if (cover > 0.0) {
        let flat_ = refract(ray, vec3<f32>(0.0, 1.0, 0.0), 0.752);
        let bent = normalize(ray + refract(ray, n, 0.752) - flat_);
        rgb = mix(rgb, below(p, bent), cover);
        a = mix(a, 1.0, cover);
    }
    // Nothing lights the throat.
    rgb *= 1.0 - 0.90 * smoothstep(0.15, 0.9, core) * exp(-r * r / (DRAIN.w * DRAIN.w * 1.9));
    // The funnel has a light and a dark side.
    let side = dot(normalize(slope + vec2<f32>(1e-5, 0.0)), normalize(SUN.xz));
    rgb *= 1.0 - 0.42 * side * smoothstep(0.10, 0.55, steep) * force;
    // Round what floats the water lies in its shade.
    let shade = 0.30 * exp(-d / (0.045 * big));
    rgb *= 1.0 - shade;
    a = a + (1.0 - a) * shade;

    let here_lit = sunlit(p);
    // Air in the water is bubbles, and they go round with it.
    var bubbles_ = 1.0;
    foam = max(max(foam, trickle), threads);
    if (air > 0.01) {
        let one = froth(carried, air, px);
        if (one.x > foam) { foam = one.x; bubbles_ = one.y; }
    }
    if (spume.x > foam) { foam = spume.x; bubbles_ = spume.y; }
    foam = clamp(foam, 0.0, 0.92);
    // Its crests have a side in the light and one in the shade.
    let form = clamp(0.36 + 0.66 * dot(n, SUN.xyz), 0.30, 1.15);
    rgb = mix(rgb, mix(vec3<f32>(0.60, 0.70, 0.66), vec3<f32>(1.95, 2.02, 1.88), here_lit) * bubbles_ * form, foam);
    a = mix(a, 1.0, foam);

    // Dust and scum on water nobody has stirred for years: thick in the corners, thin rafts of it
    // further out, all drawn apart once it starts to turn.
    if (today > 0.5) {
        let t = scene.time.x;
        let slowly = p.xz + vec2<f32>(sin(t * 0.05 + p.z * 0.4), cos(t * 0.043 + p.x * 0.5)) * 0.14 + calm * 0.12;
        let sheet_ = 0.6 * noise(slowly * 1.5 + 3.0) + 0.28 * noise(slowly * 4.1) + 0.12 * noise(slowly * 11.0);
        let corner = 0.44 * exp(-max(wall, 0.0) / 0.20) + 0.16 * exp(-max(d, 0.0) / 0.10);
        // Single grains near by, a bloom from afar.
        let grains = smoothstep(0.60, 0.80, noise(slowly * 95.0) * 0.6 + noise(slowly * 41.0) * 0.4);
        var scum = smoothstep(0.52, 1.02, sheet_ + corner) * mix(grains, 0.34, smoothstep(0.002, 0.008, px)) * (1.0 - force) * smoothstep(12.0, 6.0, model.custom[11].y);
        scum *= smoothstep(0.10, 0.6, length(p.xz - LEAK.xy) + 1.0 - LEAK.w);
        let cover_ = scum * 0.55;
        rgb = rgb * (1.0 - cover_) + vec3<f32>(0.20, 0.21, 0.12) * mix(0.75, 2.2, here_lit) * cover_;
        a = a + (1.0 - a) * cover_;
    }

    // The mirror, stronger the flatter one looks.
    let facing = clamp(dot(n, -ray), 0.0, 1.0);
    let mirror = (0.04 + 0.96 * pow(1.0 - facing, 4.1)) * (1.0 - 0.8 * foam);
    let back = reflect(ray, n);
    var image = mirrored(p, back, far);
    // What floats stands on its own image.
    if (d < 1.1) {
        let level_ = max(length(back.xz), 0.01);
        let way = back.xz / level_;
        var s = 0.004;
        var found = thing;
        for (var i = 0; i < 7; i++) {
            found = afloat(p.xz + way * s);
            if (found.x < 0.004 || s > 1.2) { break; }
            s += max(found.x, 0.006);
        }
        let high = max(back.y, 0.0) / level_ * s;
        if (found.x < 0.02) {
            let there = 1.0 - smoothstep(tall(found.y) - 0.01, tall(found.y) + 0.01 + 0.1 * px, high);
            // Its side is in its own shade, the more the closer to the water.
            let side_ = mix(0.30, 0.85, clamp(high / tall(found.y), 0.0, 1.0)) * mix(0.8, 1.35, here_lit);
            image = mix(image, paint(found.y, p.xz + way * (s + 0.05)) * side_, there * 0.9);
        }
    }
    let toward = max(dot(back, SUN.xyz), 0.0);
    let glint = (pow(toward, 1400.0) * 26.0 + pow(toward, 130.0) * 0.5) * here_lit;
    rgb = rgb * (1.0 - mirror) + image * mirror + vec3<f32>(1.0, 0.98, 0.88) * glint * (1.0 - foam);
    a = a * (1.0 - mirror) + mirror;

    // The bright line of the edge, never thinner than it can be drawn.
    let edge = min(max(wall, 0.0), abs(thing.x));
    let width = max(0.007 * select(1.0, big, d < wall), px * select(0.8, 0.8 * big, d < wall));
    let rim = (1.0 - smoothstep(width, width + px, edge)) * min(1.0, 0.010 / px + 0.25)
            * mix(0.50, 0.40 * (1.0 - 0.8 * force), smoothstep(0.0, 0.02, wall - d));
    rgb = mix(rgb, mix(vec3<f32>(0.40, 0.50, 0.46), vec3<f32>(1.0, 1.04, 0.96), here_lit), rim);
    a = mix(a, 1.0, rim);
    return vec4<f32>(rgb / max(a, 0.001), a * shore);
}
