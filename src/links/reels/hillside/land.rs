//! The land round the ride: a height field that lies just under the flume wherever that goes, its
//! relief as large as everything else there is, and the shadows that lie on it.

use relic::core::Vertex;
use relic::prelude::*;

use super::plants::Tree;
use super::{Made, Open, look, put, size};
use crate::assets::TexKind;
use crate::links::meshkit::{fbm, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// How far the land reaches from the ride, and how fine it is.
const REACH: f32 = 44.0;
const CELL: f32 = 0.52;
/// Pixels of the map of shadows, each way.
const SHADES: usize = 1536;

/// What the land is like at one place.
#[derive(Clone, Copy, Debug)]
pub(super) struct Near {
    /// How high the ride passes, on the average of its pieces close by.
    ride: f32,
    /// How large the world is.
    pub(super) size: f32,
    /// How far off the ride is.
    pub(super) away: f32,
    /// How far along the ride that is.
    pub(super) x: f32,
}

pub(super) struct Land {
    /// The ride at every half metre: where, and how large the world is there.
    rides: Vec<(Vec3, f32, f32)>,
    /// The least and the greatest `x` and `z`.
    pub(super) low: Vec2,
    pub(super) high: Vec2,
    /// The middle of the table's edge, and the way over it.
    pub(super) edge: Vec3,
    pub(super) over: Vec3,
}

impl Land {
    pub(super) fn new(open: &Open) -> Self {
        let long = open.length();
        let count = (long * 2.0) as u32;
        let rides: Vec<(Vec3, f32, f32)> = (0..=count)
            .map(|i| {
                let x = i as f32 * 0.5;
                (open.rail.position(x), size(x), x)
            })
            .collect();
        let (mut low, mut high) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
        for (p, _, _) in &rides {
            low = low.min(Vec2::new(p.x, p.z));
            high = high.max(Vec2::new(p.x, p.z));
        }
        let edge = open.rail.position(long - 5.0);
        let over = open.rail.level_frame(long - 5.0).0.with_y(0.0);
        Self {
            rides,
            low: low - REACH,
            high: high + REACH,
            edge,
            over: over.normalize_or(Vec3::X),
        }
    }

    pub(super) fn near(&self, x: f32, z: f32) -> Near {
        let (mut sum, mut ride, mut scale) = (0.0, 0.0, 0.0);
        let (mut away, mut along) = (f32::MAX, 0.0);
        for (p, size, s) in &self.rides {
            let d2 = (p.x - x).powi(2) + (p.z - z).powi(2);
            let w = 1.0 / (d2 + 0.4).powi(3);
            sum += w;
            ride += w * p.y;
            scale += w * size;
            if d2 < away {
                (away, along) = (d2, *s);
            }
        }
        Near {
            ride: ride / sum,
            size: scale / sum,
            away: away.sqrt(),
            x: along,
        }
    }

    /// How high the ground is where the land is like `near`.
    pub(super) fn level(near: &Near, x: f32, z: f32) -> f32 {
        let s = near.size;
        let under = near.ride - 0.92 - 0.12 - 2.1 * s;
        // Hills as large as the rest: long ones first, then more and smaller.
        let hills = 7.0 * s * (fbm(x * 0.045, z * 0.045, 31) - 0.42)
            + 1.5 * s.powf(0.45) * (fbm(x * 0.17, z * 0.17, 32) - 0.45)
            + 0.30 * s.powf(0.15) * (fbm(x * 0.6, z * 0.6, 33) - 0.45);
        let off = smooth(1.3, 3.0 + 9.0 * s, near.away);
        under + hills * off + off * (near.away * 0.10 * s).min(3.0)
    }

    pub(super) fn ground(&self, x: f32, z: f32) -> f32 {
        Self::level(&self.near(x, z), x, z)
    }

    /// How far a place is over the edge of the table; less than nothing is on it.
    pub(super) fn beyond(&self, x: f32, z: f32) -> f32 {
        (Vec3::new(x, 0.0, z) - self.edge.with_y(0.0)).dot(self.over)
    }

    /// Where a place is on the map of shadows.
    fn on_the_map(&self, x: f32, z: f32) -> [f32; 2] {
        let p = (Vec2::new(x, z) - self.low) / (self.high - self.low);
        p.to_array()
    }

    fn mesh(&self) -> Vec<MeshData> {
        let wide = ((self.high.x - self.low.x) / CELL) as usize + 1;
        let deep = ((self.high.y - self.low.y) / CELL) as usize + 1;
        let points: Vec<(Vec3, f32, f32)> = (0..deep * wide)
            .map(|k| {
                let x = self.low.x + (k % wide) as f32 * CELL;
                let mut p = Vec3::new(x, 0.0, self.low.y + (k / wide) as f32 * CELL);
                // The last row on the table lies exactly at its edge.
                let beyond = self.beyond(p.x, p.z);
                if beyond > 0.0 && beyond < CELL * 1.5 {
                    p -= self.over * beyond;
                }
                let near = self.near(p.x, p.z);
                p.y = Self::level(&near, p.x, p.z);
                (p, near.size, near.away)
            })
            .collect();
        let at = |i: usize, j: usize| points[j.min(deep - 1) * wide + i.min(wide - 1)].0;
        let mut meshes = Vec::new();
        let rows = 60_000 / wide;
        let mut start = 0;
        while start + 1 < deep {
            let end = (start + rows).min(deep - 1);
            let mut mesh = MeshData::new(Vec::new(), Vec::new());
            for j in start..=end {
                for i in 0..wide {
                    let (p, size, away) = points[j * wide + i];
                    let across = at(i + 1, j) - at(i.saturating_sub(1), j);
                    let down = at(i, j + 1) - at(i, j.saturating_sub(1));
                    let n = down.cross(across).normalize_or(Vec3::Y);
                    // Packed: how large the world is, and how far off the ride.
                    mesh.vertices
                        .push(Vertex::new(p.to_array(), n.to_array(), [size, away]));
                }
            }
            for j in 0..end - start {
                for i in 0..wide - 1 {
                    let a = j * wide + i;
                    let on = |k: usize| {
                        let p = points[start * wide + k].0;
                        self.beyond(p.x, p.z) < 0.02
                    };
                    for tri in [[a, a + wide, a + 1], [a + 1, a + wide, a + wide + 1]] {
                        if tri.into_iter().all(on) {
                            mesh.indices.extend(tri.map(|k| k as u16));
                        }
                    }
                }
            }
            meshes.push(mesh);
            start = end;
        }
        meshes
    }

    /// The shadows of the trees and the flume: white is lit.
    fn shadows(&self, open: &Open, trees: &[Tree]) -> Texture2D {
        let mut lit = vec![1.0_f32; SHADES * SHADES];
        let sun = open.sunward();
        // A thing `h` over the ground throws its shadow this far.
        let throw = |h: f32| Vec2::new(-sun.x, -sun.z) * (h / sun.y.max(0.15));
        let span = self.high - self.low;
        let pixel = span / SHADES as f32;
        let mut blot = |at: Vec2, along: Vec2, long: f32, wide: f32, dark: f32| {
            let reach = long.max(wide) * 1.3;
            let from = ((at - reach - self.low) / pixel).max(Vec2::ZERO);
            let to = ((at + reach - self.low) / pixel).min(Vec2::splat(SHADES as f32 - 1.0));
            for j in from.y as usize..=to.y.max(0.0) as usize {
                for i in from.x as usize..=to.x.max(0.0) as usize {
                    let p = self.low + Vec2::new(i as f32 + 0.5, j as f32 + 0.5) * pixel - at;
                    let q = Vec2::new(p.dot(along) / long, p.perp_dot(along) / wide);
                    let d = q.length() + 0.35 * (fbm(p.x * 2.5 / wide, p.y * 2.5 / wide, 5) - 0.5);
                    let k = 1.0 - dark * (1.0 - smooth(0.72, 1.08, d));
                    lit[j * SHADES + i] *= k;
                }
            }
        };
        let way = throw(1.0).normalize_or(Vec2::X);
        let stretch = 1.0 / sun.y.max(0.15);
        for tree in trees {
            let at = Vec2::new(tree.foot.x, tree.foot.z);
            let crown = at + throw(tree.high * 0.62);
            blot(
                crown,
                way,
                tree.high * 0.36 * stretch.min(2.6),
                tree.wide * 0.95,
                0.80,
            );
            let trunk = at + throw(tree.high * 0.2);
            blot(
                trunk,
                way,
                tree.high * 0.24 * stretch.min(2.6),
                tree.high * 0.02,
                0.6,
            );
            // And the dark at its foot.
            blot(at, way, tree.wide * 0.5, tree.wide * 0.5, 0.35);
        }
        for (p, _, x) in &self.rides {
            let over = p.y - self.ground(p.x, p.z) - 0.4;
            let at = Vec2::new(p.x, p.z) + throw(over);
            if *x > 0.0 {
                blot(at, way, 0.9, 0.9, 0.30);
            }
            blot(Vec2::new(p.x, p.z), way, 1.2, 1.2, 0.05);
        }
        let rgba = lit
            .iter()
            .flat_map(|k| {
                let v = (k.clamp(0.0, 1.0) * 255.0) as u8;
                [v, v, v, 255]
            })
            .collect::<Vec<u8>>();
        Texture2D::from_rgba8(SHADES as u32, SHADES as u32, rgba)
            .with_wrap(TextureWrap::ClampToEdge)
            .with_filter(TextureFilter::Linear)
    }
}

pub(super) fn build(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    made: &Made<'_>,
    trees: &[Tree],
    nodes: &mut Vec<NodeId>,
) -> BuildResult<()> {
    let land = made.land;
    let shadows = scene.add_texture(land.shadows(made.open, trees));
    let meadow = look::picture(scene, ctx, "ground_meadow_albedo.jpg", TexKind::Color)?;
    let flock = look::picture(scene, ctx, "reel_flock_albedo.jpg", TexKind::Color)?;
    let map = |at: Vec2| land.on_the_map(at.x, at.y);
    let (low, high) = (map(Vec2::ZERO), map(Vec2::ONE));
    let look = (made.shared)(GROUND_WGSL)
        .with_uniform(11, [low[0], low[1], high[0] - low[0], high[1] - low[1]])
        .with_texture(0, meadow)
        .with_texture(1, flock)
        .with_texture(2, made.brush)
        .with_texture(3, shadows);
    for mesh in land.mesh() {
        nodes.push(put(scene, mesh, look.clone(), "outside-land"));
    }
    Ok(())
}

/// Meadow, then flock glued on brown paint, then paint alone. 11 = the map of shadows.
const GROUND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let size = in.uv.x;
    let away = in.uv.y;
    let model_ = made(size);
    let shade = textureSample(tex3, tex_sampler, model.custom[11].xy + p.xz * model.custom[11].zw).r;
    let grass = textureSample(tex0, tex_sampler, p.xz / 3.7).rgb;
    let broad = textureSample(tex0, tex_sampler, p.xz / 17.0 + 0.3).rgb;
    let flock = textureSample(tex1, tex_sampler, p.xz / 1.9).rgb;
    let wind = p.xz * mat2x2<f32>(0.85, 0.53, -0.53, 0.85);
    let q = wind / 1.3;
    let stroke = textureSample(tex2, tex_sampler, q).r;
    let hue = fbm3(p.xz * 0.35);

    let real = grass * (0.55 + 2.2 * broad.g) * vec3<f32>(0.95, 1.18, 0.62) * 1.5;
    // Painted: two greens and an ochre, put on wet in wet.
    let paint = mix(mix(vec3<f32>(0.130, 0.170, 0.048), vec3<f32>(0.23, 0.235, 0.070), smoothstep(0.35, 0.6, hue + (stroke - 0.45) * 0.7)),
        vec3<f32>(0.32, 0.22, 0.095), smoothstep(0.60, 0.72, hue + (stroke - 0.45) * 0.5)) * (0.75 + 0.6 * stroke);
    let bare = smoothstep(0.46, 0.60, fbm3(p.xz * 1.1 + 5.0) + 0.25 * smoothstep(0.35, 0.10, size));
    let glued = mix(flock * vec3<f32>(0.85, 1.05, 0.62) * 1.7, paint, bare);
    var c = mix(real, glued, model_);
    let dx = textureSample(tex2, tex_sampler, q + dpdx(q)).r - stroke;
    let dy = textureSample(tex2, tex_sampler, q + dpdy(q)).r - stroke;
    let n = dented(normalize(in.world_normal), p, dx, dy, dpdx(p), dpdy(p), 0.035 * model_ * bare);
    c = c * daylight(n, shade);
    let v = normalize(scene.camera_pos.xyz - p);
    c += vec3<f32>(1.0, 0.72, 0.42) * shone(n, v, 0.5) * model_ * bare * shade * 0.6;
    // Grass lets the low sun through.
    let l = model.custom[4].xyz;
    c += real * vec3<f32>(1.3, 1.0, 0.35) * pow(max(dot(-v, l), 0.0), 3.0) * shade * (1.0 - model_) * 0.9;
    c = aired(c, p, size);
    return vec4<f32>(c, 1.0);
}
fn fbm3(p: vec2<f32>) -> f32 {
    return noise2(p) * 0.57 + noise2(p * 2.1 + 7.3) * 0.29 + noise2(p * 4.3 - 2.0) * 0.14;
}
"#;

#[cfg(test)]
mod tests {
    use super::super::{STRAIGHTS, course};
    use super::*;
    use crate::links::rail::Rail;

    /// The ground never comes up into the flume.
    #[test]
    fn the_land_stays_under_the_ride() {
        let rail = Rail::from_curve(&CatmullRomCurve::new(course()), 0.3);
        let from = 7.0 + 7.0 * 46.0_f32.to_radians() + 2.5;
        let long: f32 = STRAIGHTS.iter().map(|s| s.0).sum::<f32>() + 38.0;
        let open = Open {
            rail: super::super::piece(&rail, (from, from + long)),
            sun: Vec3::new(90.0, 6.0, 20.0),
        };
        let land = Land::new(&open);
        for i in 0..(long * 2.0) as u32 {
            let s = i as f32 * 0.5;
            let p = open.rail.position(s);
            let (_, right, _) = open.rail.level_frame(s);
            for side in [-0.9, 0.0, 0.9] {
                let q = p + right * side;
                let ground = land.ground(q.x, q.z);
                assert!(ground < p.y - 0.9, "{s}: {ground} under {}", p.y);
            }
        }
    }
}
