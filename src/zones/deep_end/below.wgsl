// What is seen through the surface of a pool where the water has to bend it: its bottom and sides
// with what lies on them, and the mouth of the slide behind its grating. A shader cannot look at
// what is behind it, so this draws them over again, as `basin.wgsl` and the tiles' material do.
// Put after `surface.wgsl`, whose facts and helpers it uses.

fn depth_at(z: f32) -> f32 {
    return mix(BED.x, BED.y, clamp((BED.z - z) / (BED.z - BED.w), 0.0, 1.0));
}
// Where a ray from the surface meets the pool: how far on, and 0 floor, 1 side or 2 end.
fn bed(p: vec3<f32>, way: vec3<f32>) -> vec2<f32> {
    let d = vec3<f32>(way.x, min(way.y, -0.02), way.z);
    var floor_ = (depth_at(p.z) - p.y) / d.y;
    for (var i = 0; i < 3; i++) { floor_ = (depth_at(p.z + d.z * floor_) - p.y) / d.y; }
    floor_ = max(floor_, 0.0);
    let x = select(1e5, (select(POOL.x, POOL.y, d.x > 0.0) - p.x) / d.x, abs(d.x) > 1e-4);
    let z = select(1e5, (select(POOL.z, POOL.w, d.z > 0.0) - p.z) / d.z, abs(d.z) > 1e-4);
    if (floor_ < min(x, z)) { return vec2<f32>(floor_, 0.0); }
    return select(vec2<f32>(max(z, 0.0), 2.0), vec2<f32>(max(x, 0.0), 1.0), x < z);
}
// The colour of the water itself, and how soon a metre of it hides what is behind: green and full of
// dust today, clear in 1988.
fn deep() -> vec3<f32> {
    return mix(vec3<f32>(0.010, 0.270, 0.330), vec3<f32>(0.046, 0.190, 0.140), model.custom[1].z);
}
// Pale over the shallow end, and darker and bluer the deeper it gets.
fn deep_at(y: f32) -> vec3<f32> {
    let k = smoothstep(-0.8, -2.5, y);
    return deep() * mix(vec3<f32>(1.35, 1.22, 1.18), vec3<f32>(0.52, 0.80, 0.98), k);
}
fn murk() -> f32 { return mix(0.10, 0.34, model.custom[1].z); }
// The tiles and the lanes on them at `q` on the bottom or a side, for a pixel `wide` metres across.
fn pattern(q: vec3<f32>, which: f32, wide: f32) -> vec3<f32> {
    var at = vec2<f32>(q.x, -q.z);
    if (which > 1.5) { at = q.xy; } else if (which > 0.5) { at = q.zy; }
    let level = max(log2(wide * 1024.0 / 1.2), 0.0);
    var tile = textureSampleLevel(tex0, tex_sampler, at / 1.2, level).rgb;
    if (which < 0.5 && LEAK.w > 0.5) {
        let x = abs(abs(q.x) - 1.5);
        let soft = 0.006 + wide * 0.5;
        let lane = line(x, 0.15, soft) * step(-8.55, q.z) + line(x, 0.45, soft) * step(-8.85, q.z) * step(q.z, -8.55);
        tile = mix(tile, tile * vec3<f32>(0.10, 0.17, 0.46), lane);
    }
    return tile;
}
// The mouth of the slide behind its grating, seen from `q` on the wall it is in along `d`: what is
// there, and how much further on.
fn mouth(q: vec3<f32>, d: vec3<f32>) -> vec4<f32> {
    let steel = vec3<f32>(0.22, 0.23, 0.205);
    let c = q.xy - MOUTH.xy;
    let off = length(c);
    // The lip turns in as far as the lining of the ride.
    if (off > TUBE.x - 0.053) {
        let lip = mix(vec3<f32>(0.46, 0.35, 0.13), steel, smoothstep(0.045, 0.055, off - TUBE.x));
        let round = fract(atan2(c.y, c.x) / 6.28319 * 20.0) - 0.5;
        let bolt = smoothstep(0.018, 0.012, length(vec2<f32>(round * 6.28319 / 20.0 * off, off - TUBE.x - 0.105)));
        return vec4<f32>(lip * (1.0 - 0.45 * smoothstep(0.0, 0.02, abs(off - TUBE.x - 0.055) * -1.0 + 0.02)) * (1.0 + 0.5 * bolt), 0.0);
    }
    let back = max(-d.z, 0.02);
    // The grating, a hand further in.
    let g = c + d.xy * (TUBE.z / back);
    let bars = abs(fract((abs(g.x) - 0.018) / 0.101 + 0.5) - 0.5) * 0.101;
    let flats = min(abs(g.y), abs(abs(g.y) - 0.42));
    let iron = max(max(smoothstep(0.0125, 0.0075, bars), smoothstep(0.020, 0.014, flats)), smoothstep(0.030, 0.018, abs(length(g) - TUBE.x + 0.02)));
    // The inside of the tube: where the view meets it.
    let a2 = max(dot(d.xy, d.xy), 1e-5);
    let half = dot(c, d.xy);
    let on = (-half + sqrt(max(half * half - a2 * (off * off - TUBE.x * TUBE.x), 0.0))) / a2;
    let h = q + d * min(on, 5.0);
    let n = normalize(vec3<f32>(MOUTH.xy - h.xy, 0.0) + vec3<f32>(0.0, 0.0, 1e-4));
    let deep_ = max(MOUTH.w - h.z, 0.0);
    let round = fract(atan2(h.y - MOUTH.y, h.x - MOUTH.x) / 6.28319 + 0.25);
    let skin = textureSampleLevel(tex1, tex_sampler, vec2<f32>(deep_ / 2.4, round), 2.0).rgb;
    let way = LAMP.xyz - h;
    let d2 = dot(way, way);
    let facing = 0.35 + 0.65 * max(dot(n, way) / sqrt(d2), 0.0);
    var light = vec3<f32>(1.0, 0.80, 0.40) * (0.10 + 1.15 * facing / (d2 + 0.55));
    light += vec3<f32>(0.42, 0.44, 0.42) * exp(-deep_ * 2.1);
    light *= 1.5 * smoothstep(3.3, 1.6, deep_) * 0.88 + 0.12 * smoothstep(3.6, 2.9, deep_);
    let seam = 1.0 - smoothstep(0.004, 0.014, 0.33 - abs(fract(deep_ / 0.66 + 0.35) - 0.5) * 0.66);
    return vec4<f32>(mix(skin * light * (1.0 - 0.6 * seam), steel * 0.40, iron), mix(min(on, 5.0), 0.05, iron));
}
const GRIME = vec3<f32>(0.085, 0.078, 0.056);
const ALGAE = vec3<f32>(0.055, 0.105, 0.030);
// The sun on the bottom of the long pool as the tiles there have it: through the arc of the vault,
// past its bars.
fn sun_below(p: vec3<f32>) -> f32 {
    let rim = p.x + SUN.x * ((ROOF.y - p.y) / SUN.y);
    let o = vec2<f32>(p.x, p.y - VAULT.w);
    let a = dot(SUN.xy, SUN.xy);
    let b = dot(o, SUN.xy);
    let far = (-b + sqrt(max(b * b - a * (dot(o, o) - VAULT.z * VAULT.z), 0.0))) / a;
    let h = p + SUN.xyz * far;
    let soft = 0.008 + 0.0045 * far;
    var open = inside(h.xz, PANE, soft) * (1.0 - smoothstep(VAULT.x - soft, VAULT.x + soft, abs(rim)));
    let top = p.xz - SUN.xz * (p.y / SUN.y);
    open *= (1.0 - smoothstep(-0.03, 0.03, top.x - POOL.y)) * smoothstep(-0.03, 0.03, top.y - POOL.z);
    if (open <= 0.0) { return 0.0; }
    let bay = abs(fract((h.z - PANE.z) / 1.755 + 0.5) - 0.5) * 1.755;
    let third = abs(fract((h.z - PANE.z) / 0.585 + 0.5) - 0.5) * 0.585;
    let iron = max(1.0 - smoothstep(0.07 - soft, 0.07 + soft, bay), 0.7 - 0.7 * smoothstep(0.018 - soft, 0.018 + soft, third));
    return open * (1.0 - iron) * (1.0 - silted(p, SUN.xyz) * model.custom[1].z);
}
fn coat(under: vec3<f32>, colour: vec3<f32>, a: f32) -> vec3<f32> {
    return mix(under, colour, clamp(a, 0.0, 1.0));
}
fn layers(p: vec2<f32>) -> f32 {
    return 0.56 * noise(p) + 0.29 * noise(p * 2.3 + 5.1) + 0.15 * noise(p * 5.1 + 11.7);
}
// The tiles down there with what lies on them, as `basin.wgsl` has it but for the finest of it.
fn dirty(tile: vec3<f32>, q: vec3<f32>, floor_: bool, top: f32) -> vec3<f32> {
    var rgb = tile;
    let at = select(select(q.xy, q.zy, abs(q.z - POOL.z) > 0.01), q.xz, floor_);
    let edge = min(min(q.x - POOL.x, POOL.y - q.x), min(q.z - POOL.z, POOL.w - q.z));
    if (model.custom[1].z > 0.5) {
        let mid = layers(at * 2.3 + 3.0);
        rgb = coat(rgb, GRIME, 0.05);
        if (floor_) {
            let silt = smoothstep(0.35, 0.75, layers(at * 0.7 + 9.0) * 0.8 + 0.34 * exp(-max(edge, 0.0) / 0.35));
            rgb = coat(rgb, vec3<f32>(0.17, 0.155, 0.095), silt * 0.34 * smoothstep(-0.9, -1.9, q.y + 0.3 * mid));
            rgb = coat(rgb, ALGAE, smoothstep(0.45, 0.95, 0.75 * mid + 0.6 * exp(-max(edge, 0.0) / 0.16)) * 0.66);
        } else {
            rgb = coat(rgb, ALGAE, smoothstep(0.48, 0.98, 0.72 * mid + 0.62 * exp(-max(q.y - depth_at(q.z), 0.0) / 0.22) + 0.08) * 0.72);
        }
    }
    let soon = exp(-max(top - q.y, 0.0) / select(0.10, 0.22, floor_));
    return coat(rgb, vec3<f32>(0.012, 0.030, 0.024), (select(0.40, 0.52, floor_) + select(0.28, 0.18, floor_) * soon) * smoothstep(0.0, 5.0, model.custom[11].y));
}
// What is seen down there from `p` along `d`.
fn below(p: vec3<f32>, way: vec3<f32>) -> vec3<f32> {
    let d = vec3<f32>(way.x, min(way.y, -0.02), way.z);
    let hit = bed(p, d);
    let q = p + d * hit.x;
    var at = vec2<f32>(q.x, -q.z);
    if (hit.y > 1.5) { at = q.xy; } else if (hit.y > 0.5) { at = q.zy; }
    var tile = textureSampleLevel(tex0, tex_sampler, at / 1.2, 1.0).rgb * vec3<f32>(0.95, 1.0, 0.92);
    var lit = sunlit(q);
    if (hit.y > 1.5 || (hit.y > 0.5 && d.x > 0.0)) { lit = 0.0; }
    if (hit.y < 0.5) {
        let x = abs(abs(q.x) - 1.5);
        let lane = line(x, 0.15, 0.01) * step(-8.55, q.z) + line(x, 0.45, 0.01) * step(-8.85, q.z) * step(q.z, -8.55);
        tile = mix(tile, tile * vec3<f32>(0.10, 0.17, 0.46), lane);
        let c = abs(q.xz - DRAIN.xz);
        if (max(c.x, c.y) < 0.3) {
            let bar = smoothstep(0.25, 0.4, abs(fract((q.x - DRAIN.x) / 0.047 + 0.5) - 0.5));
            tile = vec3<f32>(0.16, 0.18, 0.15) * (1.0 - bar) + vec3<f32>(0.004);
        }
    }
    let thick = 1.0 - exp(-hit.x * murk());
    let scatter = deep_at(q.y) * mix(0.85, 1.5, lit);
    // The window of the plant room.
    if (LEAK.w > 0.5 && hit.y > 0.5 && hit.y < 1.5 && d.x > 0.0) {
        let off = length(q.yz - WINDOW[0].yz) - WINDOW[0].w;
        let glass = mix(vec3<f32>(0.60, 0.48, 0.26), vec3<f32>(0.010, 0.026, 0.024), model.custom[1].z);
        tile = mix(mix(glass, vec3<f32>(0.30, 0.34, 0.31), smoothstep(-0.005, 0.005, off)), tile, smoothstep(0.065, 0.075, off));
    }
    if (hit.y > 1.5 && length(q.xy - MOUTH.xy) < TUBE.y) {
        // Water takes the red first, then the rest: a yellow tube two metres down is olive.
        // No more light gets down to it than to the tiles round it, and there is less dust in the
        // water between two lights than in the open pool: it stays dark beside them. Just under the
        // surface it is what it is above.
        let found = mouth(q, d);
        let path = hit.x + found.w;
        let down = smoothstep(0.1, 1.9, hit.x);
        let takes = mix(vec3<f32>(0.40, 0.09, 0.08), vec3<f32>(0.62, 0.28, 0.40), model.custom[1].z);
        let inside_ = length(q.xy - MOUTH.xy) < TUBE.x - 0.053;
        let dim = mix(1.0, select(mix(1.0, 0.62, down), mix(2.3, 0.8, down), inside_), model.custom[1].z);
        let dust = mix(1.0, 0.50, model.custom[1].z);
        return found.rgb * exp(-path * takes) * dim + scatter * (1.0 - exp(-path * murk())) * dust;
    }
    var sun = 0.0;
    if (lit > 0.0) { sun = sun_below(q); }
    // The lamp in the slide lights the tiles before its mouth.
    let glow = q - vec3<f32>(MOUTH.x, MOUTH.y - 0.7, MOUTH.w + 0.4);
    let shade = vec3<f32>(0.54, 0.54, 0.51) + vec3<f32>(0.62, 0.36, 0.08) * exp(-dot(glow, glow) / 1.3);
    tile = dirty(tile, q, hit.y < 0.5, p.y) * mix(shade, vec3<f32>(3.3, 2.5, 2.4), sun);
    return tile * (1.0 - thick) + scatter * thick;
}
