//! How the wall of a closed tube is shaded, seen from inside.

/// `uv` is metres along the tube and turns round it from the bottom line; the normal points out
/// of the tube.
///
/// Uniforms: 0 = direction to the sun, `w` = how much light the wall lets through; 1 = sunlight,
/// `w` = how far the light keeps the sun's colour; 2 = wall texture layout (scale along, mirror,
/// offsets); 3 = (1 for the glow of an open flume, 1 for a broken panel, how far its holes are
/// turned, fade); 4 = section centre, `w` = radius; 5 = tangent; 6 = right, `w` = centre's
/// distance along; 7 = up, `w` = 1 for a tube lit by lamps underground; 8 = skylight, `w` = 1 for
/// a section with windows; 9 = gelcoat colour. Last it calls `underground`, for what only the
/// tubes down there have.
pub(super) const LINING_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let tau = 6.2831853;
    let n = normalize(in.world_normal);
    let lay = model.custom[2];
    let glow_only = model.custom[3].x;
    let broken = model.custom[3].y;
    let radius = model.custom[4].w;
    let sun = normalize(model.custom[0].xyz);
    let warm = model.custom[1].rgb;
    let sky = model.custom[8].rgb;
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);

    let hole_uv = vec2<f32>(in.uv.x * lay.x, in.uv.y + model.custom[3].z);
    let crack = textureSample(tex1, tex_sampler, hole_uv);
    var albedo = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * lay.x + lay.z, in.uv.y * lay.y + lay.w)).rgb
        * model.custom[3].w;

    // Where sunlight that came in through a hole lands: follow the ray back towards the sun to
    // where it left the tube, and see whether the wall is missing there.
    let rel = in.world_pos - model.custom[4].xyz;
    let p = vec3<f32>(dot(rel, model.custom[5].xyz), dot(rel, model.custom[6].xyz), dot(rel, model.custom[7].xyz));
    let d = vec3<f32>(dot(sun, model.custom[5].xyz), dot(sun, model.custom[6].xyz), dot(sun, model.custom[7].xyz));
    let a2 = max(dot(d.yz, d.yz), 1e-4);
    let b = dot(p.yz, d.yz);
    let reach = (-b + sqrt(max(b * b - a2 * (dot(p.yz, p.yz) - radius * radius), 0.0))) / a2;
    let out = p + d * reach;
    let out_uv = vec2<f32>((model.custom[6].w + out.x) * lay.x, atan2(out.y, -out.z) / tau + model.custom[3].z);
    let gap = textureSampleLevel(tex1, tex_sampler, out_uv, 4.5).a;

    // The broken edge: glass fibre standing out of the laminate, ragged along the weave.
    let weave = noise(vec2<f32>(in.uv.x * 240.0 + in.uv.y * 900.0, in.uv.y * 380.0))
        * 0.6 + noise(vec2<f32>(in.uv.x * 60.0, in.uv.y * 2400.0)) * 0.4;
    let edge = crack.a + (weave - 0.5) * 0.16;
    if (broken > 0.5 && edge < 0.56) {
        discard;
    }
    let frayed = broken * smoothstep(0.82, 0.64, edge);
    // The cut edge of the laminate itself, a finger thick, in shade.
    let core = broken * smoothstep(0.65, 0.62, edge);
    albedo = albedo * mix(vec3<f32>(1.0), crack.rgb * 1.25, broken);
    // Underground the wall keeps the texture's stains and takes its colour from the section.
    let lamps = model.custom[7].w;
    let pigment = model.custom[9].rgb;
    albedo = mix(albedo, pigment * (0.15 + 2.0 * dot(albedo, vec3<f32>(0.3, 0.5, 0.2))), lamps);

    // How much light a spot lets through: grime and algae block it, chalked gelcoat does not.
    let clear = 0.12 + 0.88 * smoothstep(0.02, 0.4, dot(albedo, vec3<f32>(0.3, 0.5, 0.2)));
    // Light that has crossed the laminate has lost the chalk's white and kept the gelcoat's
    // colour: push the wall's own colour towards the pigment and deepen it.
    let grey = dot(albedo, vec3<f32>(0.3, 0.5, 0.2));
    let vivid = max(mix(vec3<f32>(grey), albedo, 1.9), vec3<f32>(0.0));
    let through = mix(vivid, pigment * (0.35 + 1.5 * grey), 0.55) * 1.5;

    // Trees and trusses outside, as the sun projects them onto the tube.
    let e1 = normalize(cross(sun, vec3<f32>(0.0, 1.0, 0.0)));
    let e2 = cross(e1, sun);
    let q = vec2<f32>(dot(in.world_pos, e1), dot(in.world_pos, e2));
    let leafy = noise(q * 0.55) * 0.55 + noise(q * 1.7 + vec2<f32>(3.1, 7.7)) * 0.3 + noise(q * 4.3) * 0.15;
    let trunks = noise(vec2<f32>(q.x * 1.9, q.y * 0.15));
    let shade = 0.2 + 0.8 * smoothstep(0.42, 0.6, leafy * 0.75 + trunks * 0.25);
    // Lamps hang over the tube every six metres: a pool of light under each, dark between.
    let off = (fract(in.uv.x / 6.0) - 0.5) * 6.0;
    let dapple = mix(shade, 0.07 + 0.93 * exp(-off * off * 0.55), lamps);

    let facing = dot(n, sun);
    let wrap = pow(clamp((facing + 0.45) / 1.45, 0.0, 1.0), 1.7);
    let glow = 0.4 + 0.55 * model.custom[0].w;
    // Sunlight is warm already; `warmth` only says how much of that survives the gelcoat.
    let sunned = mix(vec3<f32>(dot(warm, vec3<f32>(0.33))), warm, 0.5 + 0.5 * model.custom[1].w);
    let tinted = through * sunned;
    var light = tinted * wrap * dapple * clear * glow * 3.4;
    // Looking straight at the sun through the wall: a soft hot spot.
    let at_sun = pow(max(dot(-to_eye, sun), 0.0), 18.0) * smoothstep(0.0, 0.4, facing);
    light += (tinted + warm * 0.12) * at_sun * dapple * clear * glow * 2.6;
    if (glow_only > 0.5) {
        return vec4<f32>(light * 0.4, 1.0);
    }
    // The sky through the wall, and the light that scatters about inside the tube.
    light += through * sky * (0.6 + 0.4 * n.y) * clear * glow * 0.5;
    light += (albedo * 0.5 + through * 0.4 + vec3<f32>(0.04)) * (warm * 0.5 + sky * 0.5) * (0.26 + 0.2 * glow);
    // Sun through a hole.
    let direct = broken * smoothstep(0.96, 0.62, gap) * max(dot(-n, sun), 0.0);
    light += (albedo + vec3<f32>(0.06)) * warm * direct * 2.2;

    // Shade gathers behind the ribs and in the bottom; the lower walls are wet and catch the
    // bright length of tube ahead.
    let step = model.custom[5].w;
    let along = fract(in.uv.x / step) * step;
    let rib = min(along, step - along);
    light *= (1.0 - 0.3 * exp(-rib / 0.07)) * mix(0.72, 1.0, smoothstep(0.0, 0.17, abs(in.uv.y)));
    let grazing = pow(1.0 - max(dot(-n, to_eye), 0.0), 4.0);
    let wet = smoothstep(0.24, 0.08, abs(in.uv.y) + (noise(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.06);
    light += (warm * 0.5 + sky * 0.35) * grazing * (0.04 + 0.3 * wet) * (0.3 + glow);

    light = underground(light, albedo, in.world_pos, in.uv, n, to_eye, wet);

    let fibre = vec3<f32>(0.92, 0.88, 0.74) * (warm * 0.55 + sky * 0.35) * (0.5 + 0.9 * weave);
    light = mix(light, fibre, frayed);
    light = mix(light, fibre * (0.16 + 0.25 * smoothstep(0.45, 0.55, fract(edge * 55.0))), core);
    return vec4<f32>(light, 1.0);
}
"#;

/// In the open there is nothing to add.
pub(super) const IN_THE_OPEN_WGSL: &str = r#"
fn underground(base: vec3<f32>, albedo: vec3<f32>, at: vec3<f32>, uv: vec2<f32>, n: vec3<f32>, to_eye: vec3<f32>, wet: f32) -> vec3<f32> {
    return base;
}
"#;

/// Under the hill: the lamps showing through the crown, the glass fibre in the wall against their
/// light, scratches, and the gloss of the gelcoat, which mirrors the lit tube ahead. A
/// [`Form::Glazed`] section has a hole for a window in each side, and the light of the sea that
/// comes in through it instead of lamps.
///
/// Uniforms 10 = the window: half its length, where its middle is round the tube and half its
/// height in metres, and the radius of its corners. Only the ride that comes out into the evening
/// sets the next three: 11 = the colour of that evening; 12 = a plane the rider comes through, 0 to
/// 1 from where the light in the windows starts to turn to it to where it has; 13 = the way to its
/// sun, `w` = how much of it finds the outside of a closed section. Textures 2 and 3 are the fine
/// wear and the relief of the gelcoat.
pub(super) const UNDERGROUND_WGSL: &str = r#"
// How strongly the lamps light the wall `along` metres down the tube and `high` metres round it
// from the crown: tubes a little over a metre long, lying a hand's breadth above the wall.
fn lamps_through(along: f32, high: f32) -> f32 {
    let off = (fract(along / 6.0) - 0.5) * 6.0;
    let past = max(abs(off) - 0.55, 0.0);
    return exp(-past * past * 5.0 - high * high * 14.0) + 0.9 * exp(-past * past * 16.0 - high * high * 130.0);
}

fn underground(base: vec3<f32>, albedo: vec3<f32>, at: vec3<f32>, uv: vec2<f32>, n: vec3<f32>, to_eye: vec3<f32>, wet: f32) -> vec3<f32> {
    let t = scene.time.x;
    let radius = model.custom[4].w;
    let around = 6.2831853 * radius;
    let pigment = model.custom[9].rgb;
    let warm = model.custom[1].rgb;
    let glazed = model.custom[8].w;
    let frame_x = model.custom[5].xyz;
    let frame_r = model.custom[6].xyz;
    let frame_u = model.custom[7].xyz;
    let high = (0.5 - abs(uv.y)) * around;

    // Scratches and chips, and the chopped strands of the laminate, which the light behind shows.
    let wear = textureSample(tex2, tex_sampler, vec2<f32>(uv.x / 1.2, uv.y * 4.0));
    let mat_a = textureSample(tex2, tex_sampler, vec2<f32>(uv.y * 11.0, uv.x * 2.1) + 0.31).a;
    let mat_b = textureSample(tex2, tex_sampler, vec2<f32>(uv.x * 2.3 + uv.y * 7.0, uv.y * 10.0 - uv.x) + 0.7).a;
    let strands = mat_a * 0.6 + mat_b * 0.6;
    var light = base * (1.0 + 0.22 * strands);
    light = mix(light, base * (0.25 + 1.1 * wear.rgb), wear.a * 0.62);
    let lamp = lamps_through(uv.x, high) * (1.0 - glazed);
    let soot = clamp(0.2 + 2.6 * dot(albedo, vec3<f32>(0.3, 0.5, 0.2)), 0.0, 1.0);
    light += (pigment * 0.8 + vec3<f32>(0.16)) * warm * lamp * soot * (0.50 + 0.3 * strands);

    // Windows: out here the lamps are dark, and what light there is falls in through the glass.
    var sheen = pigment * 0.7 + vec3<f32>(0.1);
    if (glazed > 0.5) {
        let open = model.custom[10];
        let step = model.custom[5].w;
        let along = fract(uv.x / step) * step - 0.5 * step;
        let p = vec2<f32>(along, abs(uv.y) * around - open.y);
        let c = abs(p) - open.xz + open.w;
        let edge = length(max(c, vec2<f32>(0.0))) + min(max(c.x, c.y), 0.0) - open.w;
        if (edge < 0.0) { discard; }
        let rel = at - model.custom[4].xyz;
        // Light comes down through the upper half of both windows: on the lower walls it lies as
        // a moving net, the crown has only what the water below throws back.
        // Where the sea goes down past the windows the evening comes in instead, from the top.
        let turned = smoothstep(0.0, 1.0, dot(scene.camera_pos.xyz, model.custom[12].xyz) + model.custom[12].w + 0.22 * dot(rel, frame_u) / radius);
        let sea = mix(vec3<f32>(0.20, 0.66, 0.66), model.custom[11].rgb, turned);
        let down = smoothstep(0.75, -0.55, dot(rel, frame_u) / radius);
        let q = vec2<f32>(uv.x * 1.25 + t * 0.05, dot(rel, frame_r) * 1.3 + dot(rel, frame_u) * 0.55 + t * 0.07);
        let threads = net(q, t * 0.8) * (1.0 - 0.8 * turned);
        let spill = exp(-edge * 5.0);
        let bright = 0.13 + 0.50 * down + 0.16 * spill + threads * (0.25 + 1.15 * down);
        let grey = dot(albedo, vec3<f32>(0.3, 0.5, 0.2));
        let coat = mix(albedo, vec3<f32>(grey), 0.45) * (1.0 - 0.35 * wear.a * (1.0 - wear.r));
        light = base * 0.06 + coat * sea * bright * 1.25;
        if (turned > 0.0) {
            light += coat * model.custom[11].rgb * sun_in(rel, uv.x, n, step, open) * turned * 4.5;
        }
        // Rust and weed run down from the frame; the frame itself stands in the way of the light.
        let run = noise2(vec2<f32>(uv.x * 34.0, 3.0)) * noise2(vec2<f32>(uv.x * 9.0, abs(uv.y) * 30.0));
        let below = step2(abs(uv.y) * around, open.y - open.z) * exp(-max(edge - 0.05, 0.0) * 5.0);
        light = mix(light, light * vec3<f32>(0.62, 0.42, 0.22), smoothstep(0.18, 0.5, run) * below * 0.8);
        light *= 1.0 - 0.6 * exp(-max(edge - 0.055, 0.0) / 0.022);
        sheen = sea * 0.5;
    }

    // The low sun on the outside of a closed length, past where the tube ran open.
    let sunlit = model.custom[13].w * (1.0 - glazed);
    if (sunlit > 0.0) {
        let toward = clamp((dot(n, model.custom[13].xyz) + 0.35) / 1.35, 0.0, 1.0);
        let shade = 0.45 + 0.75 * noise2(vec2<f32>(uv.x * 0.9, uv.y * 5.0) + 3.0);
        light += (pigment * 1.1 + vec3<f32>(0.03)) * model.custom[11].rgb * toward * toward * shade * soot * (0.8 + 0.4 * strands) * sunlit * 1.7;
    }

    // The gloss. A ray that leaves the wall crosses the bore and lands on the wall further on:
    // what is bright there shows here, the more the flatter the look, broken up by the relief.
    let relief = textureSample(tex3, tex_sampler, vec2<f32>(uv.x / 2.1, uv.y * 2.0)).xy * 2.0 - 1.0;
    let round = normalize(cross(frame_x, n));
    let m = normalize(-n + (frame_x * relief.x + round * relief.y) * (0.16 + 0.12 * wet));
    let facing = max(dot(m, to_eye), 0.0);
    let r = reflect(-to_eye, m);
    let o = vec2<f32>(dot(-n, frame_r), dot(-n, frame_u)) * -radius;
    let d = vec2<f32>(dot(r, frame_r), dot(r, frame_u));
    let far = clamp(-2.0 * dot(o, d) / max(dot(d, d), 0.004), 0.0, 14.0);
    let hit = o + d * far;
    let there = uv.x + dot(r, frame_x) * far;
    let there_high = acos(clamp(hit.y / radius, -1.0, 1.0)) * radius;
    let there_off = (fract(there / 6.0) - 0.5) * 6.0;
    let pool = 0.05 + 0.5 * exp(-there_off * there_off * 0.55) * smoothstep(-0.9, 0.7, hit.y / radius)
        + 1.5 * lamps_through(there, there_high);
    let mirrored = mix(pool, 0.10 + 0.8 * smoothstep(0.1, 0.8, 1.0 - abs(there_high / around - 0.21) * 5.0), glazed);
    let dull = 0.35 + 0.65 * smoothstep(0.15, 0.75, noise2(uv * vec2<f32>(2.3, 21.0)));
    let gloss = (0.045 + 0.75 * pow(1.0 - facing, 5.0)) * mix(dull, 1.5, wet) * (1.0 - 0.6 * wear.a);
    return light + sheen * mix(warm, vec3<f32>(1.0), glazed) * mirrored * gloss;
}

fn step2(v: f32, edge: f32) -> f32 {
    return smoothstep(edge + 0.02, edge - 0.02, v);
}

// How much of the low sun falls on the wall `rel` from the section's middle, `along` metres down
// the tube, through a window on the other side of it: back along its light to where that came in.
fn sun_in(rel: vec3<f32>, along: f32, n: vec3<f32>, step: f32, open: vec4<f32>) -> f32 {
    let radius = model.custom[4].w;
    let sun = model.custom[13].xyz;
    let x = vec3<f32>(dot(rel, model.custom[5].xyz), dot(rel, model.custom[6].xyz), dot(rel, model.custom[7].xyz));
    let d = vec3<f32>(dot(sun, model.custom[5].xyz), dot(sun, model.custom[6].xyz), dot(sun, model.custom[7].xyz));
    let a = max(dot(d.yz, d.yz), 1e-3);
    let far = max(-2.0 * dot(x.yz, d.yz) / a, 0.0);
    let o = x.yz + d.yz * far;
    let came = along + d.x * far;
    let p = vec2<f32>(fract(came / step) * step - 0.5 * step, abs(atan2(o.x, -o.y)) * radius - open.y);
    let c = abs(p) - open.xz + open.w;
    let edge = length(max(c, vec2<f32>(0.0))) + min(max(c.x, c.y), 0.0) - open.w;
    let wet = 0.72 + 0.5 * noise2(vec2<f32>(came * 9.0, o.y * 5.0 + scene.time.x * 0.8)) * noise2(vec2<f32>(came * 31.0, o.y * 9.0));
    return smoothstep(0.03, -0.05, edge) * max(dot(-n, sun), 0.0) * wet * step2(0.08, far);
}
"#;

/// A beam of sunlight through a hole: brightest down its middle, fading as it goes.
pub(super) const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let across = 1.0 - abs(in.uv.x * 2.0 - 1.0);
    let along = in.uv.y;
    let streaks = 0.7 + 0.3 * sin(in.uv.x * 37.0) * sin(in.uv.x * 11.0 + 1.0);
    let a = pow(across, 1.4) * streaks * smoothstep(0.0, 0.05, along) * (1.0 - along * 0.5) * model.custom[0].a;
    return vec4<f32>(model.custom[0].rgb, a);
}
"#;
