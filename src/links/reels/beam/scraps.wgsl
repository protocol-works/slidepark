// What is left of the frame: scraps of film that tumble about in the light.
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) light: f32,
    @location(2) there: f32,
};
@vertex
fn vs_main(in: VertIn) -> VertOut {
    let t = model.custom[3].w;
    let h = in.uv.y;
    let drift = vec3<f32>(sin(t * 0.21 + h * 40.0), sin(t * 0.27 + h * 71.0), cos(t * 0.17 + h * 113.0)) * 0.30;
    let middle = (model.world * vec4<f32>(in.pos + drift, 1.0)).xyz;
    let away = distance(middle, scene.camera_pos.xyz);
    // Each tumbles its own way.
    let a = t * (0.35 + 0.6 * h) + h * 90.0;
    let b = t * (0.25 + 0.5 * fract(h * 7.0)) + h * 50.0;
    let side = vec3<f32>(cos(a), sin(a) * sin(b), sin(a) * cos(b));
    let up = normalize(cross(side, vec3<f32>(sin(b), cos(b), 0.31)));
    let corner = vec2<f32>(select(-1.0, 1.0, fract(in.uv.x * 0.5) > 0.25), select(-1.0, 1.0, in.uv.x > 1.5));
    let size = 0.035 + 0.13 * fract(h * 13.0) * fract(h * 13.0);
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(middle + (side * corner.x * 1.3 + up * corner.y) * size, 1.0);
    out.at = corner;
    out.light = h;
    // Only once the film has burnt.
    out.there = smoothstep(-1.0, 1.2, model.custom[3].x - model.custom[6].x) * smoothstep(0.25, 0.9, away) * smoothstep(30.0, 20.0, away);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    // A torn piece: a ragged outline, a row of holes if it is from the edge, embers along the tear.
    let h = in.light;
    let a = atan2(in.at.y, in.at.x);
    let r = length(in.at) / (0.72 + 0.14 * sin(a * 3.0 + h * 40.0) + 0.09 * sin(a * 7.0 + h * 91.0));
    let px = max(fwidth(r), 1e-3);
    let hole = max(abs(fract(in.at.x * 1.6 + 0.2) - 0.5) - 0.24, abs(in.at.y + 0.42) - 0.13);
    let open = select(1.0, smoothstep(0.0, 0.04, hole), fract(h * 31.0) > 0.45);
    let ember = smoothstep(0.80, 1.0, r) * (0.4 + 0.6 * fract(h * 17.0));
    let c = mix(vec3<f32>(0.060, 0.032, 0.018), vec3<f32>(0.42, 0.24, 0.10), fract(h * 5.0) * 0.5) + vec3<f32>(1.0, 0.36, 0.07) * ember * 0.8;
    return vec4<f32>(c, smoothstep(1.0, 1.0 - px * 1.5, r) * open * in.there);
}
