// Tiles that have come off: which, what is left of those at the edge, and the bed behind them,
// looked into as deep as it is. `GONE`, `noise`, `layers` and the sampler are put before this.
//
// tex2 is the bed, 0.9 m across on the grid of the tiles, tex3 the brick; their alpha is height.

// How thick a tile is, and how deep the deepest hole, in metres.
const THICK = 0.016;
const WELL = 0.046;
// How far a patch may reach, as a share of its radius.
const SPREAD = 2.05;

// How far `m` is from the middle of the patch `c`, its edge being at 1. No two patches have the
// same shape: each is drawn out its own way, and has spread from a second place beside the first.
fn from_middle(m: vec2<f32>, c: vec4<f32>) -> f32 {
    let q = m - c.yz;
    let a = 6.2831 * hash(c.yz * 5.0 + 1.0);
    let way = vec2<f32>(cos(a), sin(a));
    let drawn = hash(c.zy * 3.0 + 2.0);
    let along = dot(q, way);
    let across = dot(q, vec2<f32>(-way.y, way.x));
    let first = length(vec2<f32>(along / (1.0 + 0.50 * drawn), across * (1.0 + 0.55 * drawn)));
    let b = a + 1.2 + 3.6 * hash(c.yz * 2.0 + 7.0);
    let second = length(q - vec2<f32>(cos(b), sin(b)) * c.w * 0.95) * (1.55 + 1.1 * hash(c.zy + 4.0));
    return min(first, second) / c.w;
}
// How firmly the tile in `cell` still holds: below 0 it has gone, above 1 it is whole.
fn holds(cell: vec2<f32>, c: vec4<f32>, size: f32) -> f32 {
    let m = (cell + 0.5) * size;
    let lobes = noise(m * 3.1 + c.yz * 7.0) - 0.5;
    let luck = hash(cell + c.yz * 3.0) - 0.5;
    let far = from_middle(m, c);
    let k = (far + 0.62 * lobes + 0.34 * luck - 0.84) / 0.24;
    // Here and there one sticks to its bed in the middle of it all.
    if (c.w > 0.3 && k <= 0.0 && far > 0.25 && hash(cell + c.zy * 2.0 + 23.0) > 0.93) { return 1.2; }
    // Most come off whole or not at all.
    if (k > 0.0 && k < 1.0 && hash(cell + 51.0) > 0.45) { return select(-0.01, 1.01, k > 0.5); }
    return k;
}

// How far inside what is left of its tile `q` is, in metres; below 0 nothing is left there.
fn left(q: vec2<f32>, c: vec4<f32>, size: f32) -> f32 {
    let cell = floor(q / size);
    let k = holds(cell, c, size);
    if (k <= 0.0) { return -1.0; }
    if (k >= 1.0) { return 1.0; }
    let f = q / size - cell - 0.5;
    let way = (cell + 0.5) * size - c.yz + vec2<f32>(1e-4, 0.0);
    // The piece that stays is the one by the tiles that stay.
    let a = atan2(way.y, way.x) + (hash(cell + 17.0) - 0.5) * 1.9;
    let out_ = vec2<f32>(cos(a), sin(a));
    let s = dot(f, vec2<f32>(-out_.y, out_.x));
    let tooth = 0.07 * (noise(q * 4.5 / size) - 0.5) + 0.028 * (noise(q * 21.0 / size) - 0.5);
    var d = dot(f, out_) + (hash(cell + 5.0) - 0.5) * 0.9 * s * s + tooth - mix(0.44, -0.46, k);
    if (hash(cell + 9.0) > 0.4) {
        // It broke twice.
        let b = a + select(-1.25, 1.25, hash(cell + 13.0) > 0.5);
        d = min(d, dot(f, vec2<f32>(cos(b), sin(b))) + tooth + mix(0.02, 0.50, k));
    }
    return d * size;
}

// How wide the glaze has flaked off the clay along a break.
fn flaked(q: vec2<f32>) -> f32 {
    return 0.0016 + 0.0105 * smoothstep(0.52, 0.86, noise(q * 58.0));
}

// Above 0 the render has come away too, and the brick is bare.
fn bared(q: vec2<f32>, c: vec4<f32>) -> f32 {
    if (c.w < 0.3 || c.x > 19.0) { return -1.0; }
    return 0.30 - from_middle(q, c) + 0.95 * (layers(q * 4.7 + c.zy * 3.0) - 0.5);
}

// Where the picture of the bed is read: another part of it at every patch.
fn bed_at(q: vec2<f32>, c: vec4<f32>) -> vec2<f32> {
    let shift = floor(vec2<f32>(hash(c.yz), hash(c.zy + 3.0)) * 6.0) / 6.0;
    return vec2<f32>(q.x, -q.y) / 0.9 + shift;
}
fn brick_at(q: vec2<f32>) -> vec2<f32> { return vec2<f32>(q.x, -q.y) / 0.465; }

// How far under the glaze the surface is at `q`.
fn depth_of(q: vec2<f32>, c: vec4<f32>, size: f32, lod: f32) -> f32 {
    let l = left(q, c, size);
    if (l > 0.0) {
        let flake = flaked(q);
        return select(0.0, 0.0012 + 0.0030 * (1.0 - l / flake), l < flake);
    }
    let bed = THICK + 0.010 * (1.0 - textureSampleLevel(tex2, tex_sampler, bed_at(q, c), lod).a);
    let k = bared(q, c);
    var d = bed;
    if (k > 0.0) {
        let brick = 0.031 + 0.013 * (1.0 - textureSampleLevel(tex3, tex_sampler, brick_at(q), lod).a);
        d = mix(bed, brick, smoothstep(0.0, 0.05, k));
    }
    // The grout often stays standing where the tiles have gone.
    let j = (0.5 - abs(fract(q / size) - 0.5)) * size;
    let stands = step(0.50, noise(q * 17.0 + 3.0)) * step(k, -0.04);
    return mix(d, 0.0034 + 0.004 * noise(q * 90.0), stands * (1.0 - smoothstep(0.0013, 0.0024, min(j.x, j.y))));
}

struct Bed { colour: vec3<f32>, sun: f32, shade: f32, there: bool };

// What is seen of the patch `c` at `q`, looking along `view`, and how the sun along `sun` falls on
// it. All of them are in the plane of the wall, `z` out of it.
fn bed(q: vec2<f32>, view: vec3<f32>, sun: vec3<f32>, c: vec4<f32>, size: f32, px: f32) -> Bed {
    var out: Bed;
    let l = left(q, c, size);
    out.there = l < flaked(q);
    if (!out.there) { return out; }
    let lod = clamp(log2(px / 0.0009), 0.0, 8.0);
    let slide = view.xy / max(view.z, 0.24);
    // Into the hole until something is met. Far away a few steps are enough.
    let steps = select(11, 4, px > 0.005);
    var z = 0.0;
    var at = q;
    var before = 0.0;
    for (var i = 1; i <= steps; i++) {
        let next = WELL * f32(i) / f32(steps);
        let p = q - slide * next;
        let d = depth_of(p, c, size, lod);
        if (d <= next) {
            // Between the last two steps.
            let a = max(before, 1e-5);
            let k = clamp(a / (a + next - d), 0.0, 1.0);
            z = mix(WELL * f32(i - 1) / f32(steps), next, k);
            at = q - slide * z;
            break;
        }
        before = d - next;
        z = next;
        at = p;
    }
    let here = left(at, c, size);
    let grain = noise(at * 210.0);
    let soil = layers(at * 8.0 + c.yz);
    if (here > 0.0) {
        // The clay of a tile, cream under the glaze and stained where it has been open longest.
        out.colour = mix(vec3<f32>(0.60, 0.53, 0.41), vec3<f32>(0.36, 0.27, 0.17), smoothstep(0.35, 0.75, soil) * 0.7);
        out.colour *= 0.80 + 0.35 * grain;
    } else {
        let k = bared(at, c);
        let glue = textureSampleLevel(tex2, tex_sampler, bed_at(at, c), lod);
        out.colour = glue.rgb * vec3<f32>(1.04, 1.0, 0.92);
        if (k > 0.0) {
            let brick = textureSampleLevel(tex3, tex_sampler, brick_at(at), lod).rgb;
            // The broken edge of the render shows fresh sand.
            let rim = smoothstep(0.07, 0.0, k);
            out.colour = mix(brick, vec3<f32>(0.40, 0.31, 0.20) * (0.7 + 0.5 * grain), rim);
        }
        let j = (0.5 - abs(fract(at / size) - 0.5)) * size;
        let fin = (1.0 - smoothstep(0.0012, 0.0024, min(j.x, j.y))) * step(z, 0.0115);
        out.colour = mix(out.colour, vec3<f32>(0.40, 0.385, 0.335), fin);
        out.colour = mix(out.colour, GRIME * 1.4, 0.50 * smoothstep(0.46, 0.80, soil));
        out.colour = mix(out.colour, LIME * 0.9, 0.35 * smoothstep(0.62, 0.80, layers(at * 5.3 + 21.0)));
    }
    // Its slope, how much of the room it sees, and whether something is between it and the sun.
    let e = max(0.0014, px * 0.7);
    let d = depth_of(at, c, size, lod);
    let dx = depth_of(at + vec2<f32>(e, 0.0), c, size, lod) - depth_of(at - vec2<f32>(e, 0.0), c, size, lod);
    let dy = depth_of(at + vec2<f32>(0.0, e), c, size, lod) - depth_of(at - vec2<f32>(0.0, e), c, size, lod);
    let n = normalize(vec3<f32>(clamp(vec2<f32>(dx, dy) / (2.0 * e), vec2<f32>(-1.6), vec2<f32>(1.6)), 1.0));
    var close = 0.0;
    for (var i = 0; i < 5; i++) {
        let a = f32(i) * 1.2566 + 0.4;
        close += max(d - depth_of(at + vec2<f32>(cos(a), sin(a)) * 0.011, c, size, lod + 1.0), 0.0);
    }
    out.shade = (1.0 + 0.45 * n.y - 0.16 * abs(n.x)) / (1.0 + close * 38.0) * (1.0 - 0.30 * z / WELL);
    let rise = sun.xy / max(sun.z, 0.12);
    var lit = 1.0;
    for (var i = 1; i <= 4; i++) {
        let up = d * f32(i) / 4.5;
        lit = min(lit, smoothstep(-0.0022, 0.0004, depth_of(at + rise * up, c, size, lod) - (d - up)));
    }
    out.sun = lit * max(dot(n, sun), 0.0) / max(sun.z, 0.12);
    return out;
}

// Where the corner of a whole tile by the patch `c` has been knocked off, and how near `q` is.
fn chipped(q: vec2<f32>, c: vec4<f32>, size: f32) -> f32 {
    let cell = floor(q / size);
    let k = holds(cell, c, size);
    if (k < 1.0 || k > 2.6 || hash(cell + 61.0) < 0.62) { return 0.0; }
    let f = fract(q / size);
    let corner = floor(vec2<f32>(hash(cell + 67.0), hash(cell + 71.0)) * 2.0);
    let away = length((f - corner) * vec2<f32>(1.0, 1.4)) * size + 0.010 * (noise(q * 70.0) - 0.5);
    let r = 0.007 + 0.020 * hash(cell + 73.0);
    return smoothstep(r, r - 0.0014, away);
}
