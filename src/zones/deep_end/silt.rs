//! Sand and weed that have drifted over the glass of the vault. They keep the sun off the far end
//! and the wall pool, and let it through where the glass is still clear.

use relic::prelude::*;

use super::kit::Sheet;
use super::skin::NOISE_WGSL;
use super::{Baths, HALL_Z, SPRING, VAULT};

/// Where the drifts lie on the glass: the middle (`x` and `z`) and how far each reaches.
const DRIFTS: [[f32; 4]; 6] = [
    [-1.7, -5.3, 2.5, 2.1],
    [2.2, -6.9, 2.3, 1.9],
    [-2.9, -9.9, 2.3, 2.3],
    [3.6, -11.2, 1.9, 1.7],
    [3.5, 3.9, 1.3, 1.5],
    [-3.4, 1.7, 1.1, 1.4],
];

/// How thick the sand lies: below 0 not at all. `silted` says how much of the sun it keeps from
/// `p`. Needs `noise` and the place of the vault.
pub(super) const SILT_WGSL: &str = r#"
fn drifted(q: vec2<f32>) -> f32 {
    var k = -1.0;
    for (var i = 0; i < DRIFTS_COUNT; i++) {
        let d = DRIFTS[i];
        k = max(k, 1.0 - length((q - d.xy) / d.zw));
    }
    return k + (noise(q * 1.3 + 4.0) - 0.5) * 0.62 + (noise(q * 4.1 + 9.0) - 0.5) * 0.24;
}
fn silted(p: vec3<f32>, sun: vec3<f32>) -> f32 {
    let o = vec2<f32>(p.x, p.y - VAULT.w);
    let a = dot(sun.xy, sun.xy);
    let b = dot(o, sun.xy);
    let far = (-b + sqrt(max(b * b - a * (dot(o, o) - VAULT.z * VAULT.z), 0.0))) / a;
    let h = p + sun * far;
    let soft = 0.03 + 0.014 * far;
    return smoothstep(-soft, soft, drifted(h.xz));
}
"#;

/// The drifts as the shaders take them.
pub(super) fn facts() -> String {
    format!(
        "{}const DRIFTS_COUNT = {};\n{SILT_WGSL}",
        super::skin::places("DRIFTS", &DRIFTS),
        DRIFTS.len()
    )
}

/// The twins of `hash` and `noise` in [`NOISE_WGSL`].
pub(super) fn hash(p: Vec2) -> f32 {
    let mut q = (Vec3::new(p.x, p.y, p.x) * 0.1031).map(|v| v - v.floor());
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.z, q.x) + 33.33));
    let h = (q.x + q.y) * q.z;
    h - h.floor()
}

pub(super) fn noise(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let row = |y: f32| {
        let (a, b) = (hash(i + Vec2::new(0.0, y)), hash(i + Vec2::new(1.0, y)));
        a + (b - a) * u.x
    };
    let (low, high) = (row(0.0), row(1.0));
    low + (high - low) * u.y
}

/// The twin of `drifted`.
fn drifted(q: Vec2) -> f32 {
    let mut k = -1.0_f32;
    for d in &DRIFTS {
        let off = (q - Vec2::new(d[0], d[1])) / Vec2::new(d[2], d[3]);
        k = k.max(1.0 - off.length());
    }
    k + (noise(q * 1.3 + 4.0) - 0.5) * 0.62 + (noise(q * 4.1 + 9.0) - 0.5) * 0.24
}

// Seen from below: rippled sand, thin and lit through at its edge, weed lying in it, and a few
// shells and a crab's back. Uniform 0 is the sun.
const SAND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = in.world_pos.xz;
    let thick = drifted(q);
    let px = max(length(fwidth(q)), 0.0005);
    let body = smoothstep(-0.03 - px, 0.05 + px, thick);
    if (body <= 0.002) { return vec4<f32>(0.0); }
    let t = scene.time.x;
    let grain = noise(q * 90.0) * exp(-900.0 * px * px);
    let patchy = noise(q * 2.6 + 3.0) * 0.6 + noise(q * 8.3) * 0.4;
    // The swell has combed it.
    let comb = sin(q.x * 21.0 + q.y * 7.0 + 5.0 * noise(q * 1.9)) * 0.5 + 0.5;
    // The light comes through where it lies thin.
    let thin = exp(-max(thick, 0.0) * 7.0);
    var rgb = mix(vec3<f32>(0.016, 0.026, 0.022), vec3<f32>(0.20, 0.24, 0.15), thin);
    rgb *= 0.62 + 0.45 * patchy + 0.20 * comb + 0.16 * grain;
    // Weed: dark ribbons that lie with the current, and stir.
    let way = normalize(vec2<f32>(0.5, 1.0));
    let along = dot(q, way);
    let across = dot(q, vec2<f32>(way.y, -way.x)) + 0.16 * sin(along * 1.6 + t * 0.22 + noise(q * 0.7) * 5.0);
    let strand = abs(fract(across * 3.1) - 0.5) / 3.1;
    let there = smoothstep(0.50, 0.70, noise(vec2<f32>(floor(across * 3.1) * 3.7, along * 0.42)));
    let weed = (1.0 - smoothstep(0.020, 0.026 + px, strand + 0.012 * noise(vec2<f32>(along * 16.0, across * 3.0)))) * there
        * smoothstep(-0.34, -0.12, thick);
    rgb = mix(rgb, vec3<f32>(0.010, 0.030, 0.014) * (0.7 + grain), weed);
    let a = max(body * mix(0.80, 1.0, smoothstep(0.0, 0.20, thick)), weed * 0.94);
    return vec4<f32>(rgb, a);
}
"#;

fn flat(p: Vec3) -> Vec2 {
    Vec2::new(p.x, p.z)
}

/// A point `x` along the vault's chord and at `z`, `out` metres outside the glass.
fn on_vault(x: f32, z: f32, out: f32) -> (Vec3, Vec3) {
    let (half, rise) = VAULT;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let centre = SPRING + rise - radius;
    let up = (radius * radius - x * x).max(0.0).sqrt();
    let n = Vec3::new(x, up, 0.0) / radius;
    (Vec3::new(x, centre + up, z) + n * out, n)
}

/// Adds the drifts: what is seen of them from below, and what stops the sun, above the panes.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    let half = VAULT.0 - 0.04;
    let mut seen = Sheet::new();
    seen.grid(40, 1, |i, j| {
        let x = -half + 2.0 * half * i as f32 / 40.0;
        let z = if j == 0 { HALL_Z.0 } else { HALL_Z.1 };
        let (p, n) = on_vault(x, z, 0.026);
        (p, -n, Vec2::new(x, z))
    });
    let vault = {
        let radius = (VAULT.0 * VAULT.0 + VAULT.1 * VAULT.1) / (2.0 * VAULT.1);
        format!(
            "const VAULT = vec4<f32>({:.4}, {SPRING:.4}, {radius:.4}, {:.4});\n",
            VAULT.0,
            SPRING + VAULT.1 - radius
        )
    };
    let source = [NOISE_WGSL, &vault, &facts(), SAND_WGSL].concat();
    let shader = ShaderMaterial::from_fragment(source).transparent();
    baths.skin("silt", seen, &shader);

    // A cell of the glass the sand lies on lets nothing through. Cells in a row are one piece.
    const CELL: f32 = 0.11;
    let mut shade = Sheet::new();
    let (across, along) = (
        (2.0 * half / CELL) as u32,
        ((HALL_Z.1 - HALL_Z.0) / CELL) as u32,
    );
    for i in 0..across {
        let x = -half + i as f32 * CELL;
        let lies = |j: u32| {
            let z = HALL_Z.0 + (j as f32 + 0.5) * CELL;
            j < along && drifted(Vec2::new(x + 0.5 * CELL, z)) > 0.0
        };
        let mut from = None;
        for j in 0..=along {
            match (lies(j), from) {
                (true, None) => from = Some(j),
                (false, Some(first)) => {
                    let (z0, z1) = (HALL_Z.0 + first as f32 * CELL, HALL_Z.0 + j as f32 * CELL);
                    let corners = [(x, z0), (x + CELL, z0), (x + CELL, z1), (x, z1)]
                        .map(|(x, z)| on_vault(x, z, 0.07).0);
                    shade.quad(corners, on_vault(x, z0, 0.0).1, corners.map(flat));
                    from = None;
                }
                _ => {}
            }
        }
    }
    let sand = StandardMaterial::from_hex(0x2a2c20)
        .with_roughness(1.0)
        .with_double_sided(true);
    for mesh in shade.finish() {
        baths.fitting("silt", mesh, sand);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{sun_dir, wrong};
    use super::*;

    /// Where the way from `p` to the sun goes through the glass.
    fn through(p: Vec3) -> Vec2 {
        let sun = sun_dir();
        let mut far = 0.0;
        while far < 20.0 {
            let at = p + sun * far;
            if on_vault(at.x.clamp(-VAULT.0, VAULT.0), at.z, 0.0).0.y < at.y {
                return flat(at);
            }
            far += 0.01;
        }
        flat(p)
    }

    /// The pool in the wall shines by itself, and the swan sits in the sun.
    #[test]
    fn the_sand_leaves_the_swan_in_the_sun() {
        assert!(drifted(through(wrong::UPRIGHT.middle())) > 0.1);
        for high in [0.5, 1.0, 1.5] {
            let at = through(Vec3::new(-4.95, high, -6.5));
            assert!(
                drifted(at) < -0.03,
                "{high} m up the swan is in the shade, {at}"
            );
        }
    }
}
