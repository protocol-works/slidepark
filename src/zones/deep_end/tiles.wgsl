// What the shaders of the tiles share: the sun through the vault, coats of dirt and what a film of
// water mirrors. The places of things, `noise` and `caustic` are put before this.

fn inside(p: vec2<f32>, r: vec4<f32>, soft: f32) -> f32 {
    let a = smoothstep(r.x - soft, r.x + soft, p.x) * (1.0 - smoothstep(r.y - soft, r.y + soft, p.x));
    let b = smoothstep(r.z - soft, r.z + soft, p.y) * (1.0 - smoothstep(r.w - soft, r.w + soft, p.y));
    return a * b;
}
// How much of the sun comes to `p` through a lantern with its glass at `top`: past the three by four
// panes' bars, and past the kerb below them.
fn through(p: vec3<f32>, sun: vec3<f32>, top: f32, r: vec4<f32>) -> f32 {
    let far = (top - p.y) / sun.y;
    let soft = 0.008 + 0.0045 * far;
    let h = p.xz + sun.xz * far;
    let open = inside(h, r, soft) * inside(h - sun.xz * (0.42 / sun.y), r, soft);
    let pane = (r.yw - r.xz) / vec2<f32>(3.0, 4.0);
    let bar = abs(fract((h - r.xz) / pane + 0.5) - 0.5) * pane;
    return open * smoothstep(0.0225 - soft, 0.0225 + soft, min(bar.x, bar.y));
}
// How much of the sun reaches `p` through the glass over its room, past the glazing bars.
fn sunlit(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    if (p.z > 5.78) { return through(p, sun, model.custom[5].y, model.custom[3]); }
    if (p.z < -12.22) { return through(p, sun, model.custom[5].z, model.custom[4]); }
    // The ceilings beside the vault are solid.
    let rim = p.x + sun.x * ((HEIGHTS[1] + 0.1 - p.y) / sun.y);
    let o = vec2<f32>(p.x, p.y - VAULT.w);
    let a = dot(sun.xy, sun.xy);
    let b = dot(o, sun.xy);
    let far = (-b + sqrt(max(b * b - a * (dot(o, o) - VAULT.z * VAULT.z), 0.0))) / a;
    let h = p + sun * far;
    let soft = 0.008 + 0.0045 * far;
    let open = inside(h.xz, model.custom[2], soft) * (1.0 - smoothstep(VAULT.x - soft, VAULT.x + soft, abs(rim)));
    if (open <= 0.0) { return 0.0; }
    let bay = abs(fract((h.z - model.custom[2].z) / 1.755 + 0.5) - 0.5) * 1.755;
    let third = abs(fract((h.z - model.custom[2].z) / 0.585 + 0.5) - 0.5) * 0.585;
    let round = asin(clamp(h.x / VAULT.z, -1.0, 1.0)) / asin(VAULT.x / VAULT.z) * 3.0;
    let purlin = abs(fract(round + 0.5) - 0.5) * 1.41;
    let iron = max(max(1.0 - smoothstep(0.07 - soft, 0.07 + soft, bay), 0.7 - 0.7 * smoothstep(0.018 - soft, 0.018 + soft, third)),
                   1.0 - smoothstep(0.04 - soft, 0.04 + soft, purlin));
    return open * (1.0 - iron) * (1.0 - silted(p, sun) * model.custom[9].x);
}

// Puts a coat of `colour` over what is there.
fn coat(under: vec4<f32>, colour: vec3<f32>, a: f32) -> vec4<f32> {
    let k = clamp(a, 0.0, 1.0);
    return vec4<f32>(colour * k + under.rgb * (1.0 - k), k + under.a * (1.0 - k));
}
fn layers(p: vec2<f32>) -> f32 {
    return 0.56 * noise(p) + 0.29 * noise(p * 2.3 + 5.1) + 0.15 * noise(p * 5.1 + 11.7);
}

// The lamps that still burn, where a mirror at `p` shows them along `d`.
fn lamps_seen(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    var sum = 0.0;
    for (var i = 0; i < LIT_COUNT; i++) {
        let toward = max(dot(d, normalize(LIT[i].xyz - p)), 0.0);
        sum += pow(toward, 900.0) * 9.0 + pow(toward, 70.0) * 0.45;
    }
    return vec3<f32>(1.0, 0.62, 0.30) * sum;
}

const GRIME = vec3<f32>(0.085, 0.078, 0.056);
const MOULD = vec3<f32>(0.030, 0.042, 0.026);
const ALGAE = vec3<f32>(0.055, 0.105, 0.030);
const RUST = vec3<f32>(0.30, 0.115, 0.034);
const LIME = vec3<f32>(0.66, 0.64, 0.55);
const YELLOW = vec3<f32>(0.46, 0.36, 0.18);

// What is mirrored in a film of water at `p`, looking along `d`: the sea or the sky in the vault
// between its ribs, or the wall.
fn mirrored(p: vec3<f32>, d: vec3<f32>, today: f32) -> vec3<f32> {
    let dy = max(d.y, 0.04);
    let o = vec2<f32>(p.x, p.y - VAULT.w);
    let a = d.x * d.x + dy * dy;
    let b = dot(o, vec2<f32>(d.x, dy));
    let far = (-b + sqrt(max(b * b - a * (dot(o, o) - VAULT.z * VAULT.z), 0.0))) / a;
    let h = p + vec3<f32>(d.x, dy, d.z) * far;
    // Or the wall it would meet first: white tiles over green bricks.
    let to_x = (select(-6.0, 6.0, d.x > 0.0) - p.x) / select(d.x, 1e-4, abs(d.x) < 1e-4);
    let to_z = (select(-12.0, 5.55, d.z > 0.0) - p.z) / select(d.z, 1e-4, abs(d.z) < 1e-4);
    let high = p.y + dy * min(abs(to_x), abs(to_z));
    let around = relic_probe_ambient(p + vec3<f32>(0.0, 0.8, 0.0));
    let wall = around * mix(vec3<f32>(0.08, 0.15, 0.11), vec3<f32>(0.42, 0.44, 0.38), smoothstep(1.05, 1.45, high))
        + lamps_seen(p, normalize(vec3<f32>(d.x, dy, d.z)));
    if (abs(h.x) > VAULT.x || h.z < -12.0 || h.z > 5.55 || p.z > 5.6 || p.z < -12.1) { return wall; }
    let bay = abs(fract((h.z + 12.0) / 1.755 + 0.5) - 0.5) * 1.755;
    let third = abs(fract((h.z + 12.0) / 0.585 + 0.5) - 0.5) * 0.585;
    let bar = max(1.0 - smoothstep(0.04, 0.09, bay), 0.7 - 0.7 * smoothstep(0.01, 0.04, third));
    let sun = pow(max(dot(normalize(vec3<f32>(d.x, dy, d.z)), normalize(model.custom[0].xyz)), 0.0), 9.0);
    let sea = (vec3<f32>(0.13, 0.40, 0.42) + vec3<f32>(0.9, 1.1, 1.0) * sun) * (1.0 - 0.86 * smoothstep(-0.03, 0.08, drifted(h.xz)));
    let sky = vec3<f32>(0.40, 0.66, 0.98) + vec3<f32>(1.6, 1.4, 1.1) * sun;
    return mix(mix(sky, sea, today), wall * 0.8, bar);
}

