//! The shape of the site: the hillside's height field with a levelled terrace under each
//! building, the bench the tram track runs on, and the terrain meshes.

use std::sync::LazyLock;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{fbm, smooth};
use super::{CINEMA, DEPOT, GREENHOUSE, OBSERVATORY};

/// West, east, north and south edges of the terrain mesh.
pub(in super::super) const BOUNDS: (f32, f32, f32, f32) = (-240.0, 240.0, -120.0, 440.0);

/// Soft maximum of two heights, rounded over about `sqrt(k)` metres.
fn soft_max(a: f32, b: f32, k: f32) -> f32 {
    0.5 * (a + b + ((a - b) * (a - b) + k).sqrt())
}

/// The natural hillside before anything was built on it.
fn natural(x: f32, z: f32) -> f32 {
    // The spur the park stands on, the valley floor and the slope across the valley.
    let spur = if z < 0.0 {
        60.0 - 0.0032 * z * z
    } else {
        60.0 - 0.29 * z
    };
    let upper = smooth(215.0, 110.0, z);
    let crown = 0.00075 * x * x * upper + 0.03 * (x.abs() - 120.0).max(0.0) * upper;
    let far = 3.2 + 0.21 * (z - 262.0);
    let profile = soft_max(soft_max(spur - crown, 3.6, 14.0), far, 30.0);
    let rough = fbm(x / 46.0, z / 46.0, 11) * 2.3
        + fbm(x / 13.0, z / 13.0, 17) * 0.55
        + fbm(x / 4.0, z / 4.0, 23) * 0.12;
    // The valley floor is an old flood plain: nearly flat.
    let calm = 0.25 + 0.75 * smooth(6.0, 14.0, profile);
    let ridge = fbm(x / 110.0, z / 110.0, 31) * 9.0 * smooth(280.0, 380.0, z);
    profile + rough * calm + ridge
}

/// How much of the ground at `(x, z)` belongs to a building's levelled terrace, with the
/// terrace height: `(weight, height)`.
fn terrace(x: f32, z: f32) -> (f32, f32) {
    let rect = |site: Vec3, cx: f32, half_x: f32, half_z: f32| {
        let dx = ((x - cx).abs() - half_x).max(0.0);
        let dz = ((z - site.z).abs() - half_z).max(0.0);
        (1.0 - smooth(0.0, 9.0, (dx * dx + dz * dz).sqrt()), site.y)
    };
    let round = {
        let d = Vec2::new(x - OBSERVATORY.x, z - OBSERVATORY.z).length();
        (1.0 - smooth(11.0, 21.0, d), OBSERVATORY.y)
    };
    let all = [
        round,
        rect(GREENHOUSE, GREENHOUSE.x, 18.5, 11.0),
        rect(CINEMA, CINEMA.x, 10.0, 14.5),
        // The depot's yard reaches east, where the track leaves.
        rect(DEPOT, DEPOT.x + 6.0, 30.0, 10.5),
    ];
    all.into_iter()
        .fold((0.0, 0.0), |best, t| if t.0 > best.0 { t } else { best })
}

/// How much of the ground at `(x, z)` is a building's terrace: `1.0` on it, `0.0` well clear.
pub(in super::super) fn terrace_weight(x: f32, z: f32) -> f32 {
    terrace(x, z).0
}

/// The hillside with its terraces but without the track bench.
fn graded(x: f32, z: f32) -> f32 {
    let (weight, height) = terrace(x, z);
    let base = natural(x, z);
    base + (height - base) * weight
}

/// Plan of the tram track, depot to observatory: `(x, z)`. It leaves the depot by the east
/// doors, runs along the edge of the valley floor, climbs the east flank of the spur with the
/// park spread out on its left against the evening sun, swings round the north of the summit
/// and comes in to the observatory heading straight into the sunset.
const TRACK_PLAN: [[f32; 2]; 21] = [
    [30.0, 192.0],
    [46.0, 192.0],
    [64.0, 192.2],
    [84.0, 190.5],
    [102.0, 183.0],
    [115.0, 168.0],
    [121.0, 148.0],
    [120.0, 126.0],
    [114.0, 104.0],
    [105.0, 82.0],
    [95.0, 60.0],
    [86.0, 38.0],
    [79.0, 16.0],
    [73.0, -4.0],
    [64.0, -22.0],
    [50.0, -34.5],
    [35.0, -36.5],
    [25.3, -28.7],
    [17.4, -19.7],
    [10.8, -12.2],
    [4.2, -4.7],
];

/// Where the track runs up the east flank at `z`: the `x` of the line, or of its nearest end.
pub(in super::super) fn track_east(z: f32) -> f32 {
    let flank = &TRACK_PLAN[5..=15];
    for pair in flank.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if z <= a[1] && z >= b[1] {
            return a[0] + (b[0] - a[0]) * (a[1] - z) / (a[1] - b[1]);
        }
    }
    if z > flank[0][1] { 116.0 } else { 50.0 }
}

/// The level stretch of the line at the corner of the valley, as indices into [`track`].
const PASSING_PLACE: (usize, usize) = (76, 102);

/// Height of the rail heads above the graded ground.
pub(in super::super) const RAIL_HEIGHT: f32 = 0.32;

/// The centreline of the tram track at the rail heads, about one metre apart.
pub(in super::super) fn track() -> &'static [Vec3] {
    static TRACK: LazyLock<Vec<Vec3>> = LazyLock::new(|| {
        let curve = CatmullRomCurve::new(
            TRACK_PLAN
                .iter()
                .map(|p| Vec3::new(p[0], 0.0, p[1]))
                .collect(),
        );
        let divisions = curve.length().ceil().max(2.0) as u32;
        let mut points = curve.spaced_points(divisions);
        let mut heights: Vec<f32> = points.iter().map(|p| graded(p.x, p.z)).collect();
        // A railway cannot follow every hump: average the profile over a car's length or two,
        // keeping both ends on their terraces.
        let last = heights.len() - 1;
        for _ in 0..6 {
            let previous = heights.clone();
            let until = last.saturating_sub(10);
            for (i, height) in heights.iter_mut().enumerate().take(until).skip(14) {
                let (a, b) = (i.saturating_sub(7), (i + 7).min(last));
                *height = previous[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
            }
        }
        // Nor can it climb a wall: where the hillside steps up, the line starts rising early
        // on an embankment (points are a metre apart, so this is rise per metre).
        const RULING_GRADE: f32 = 0.25;
        for i in (0..last).rev() {
            heights[i] = heights[i].max(heights[i + 1] - RULING_GRADE);
        }
        for i in 1..=last {
            heights[i] = heights[i].max(heights[i - 1] - RULING_GRADE);
        }
        // Round the corner of the valley, where the line looks up at the whole park, it runs
        // level for a car's length or two on an embankment, and the climb to it is eased.
        let (from, to) = (PASSING_PLACE.0.min(last), PASSING_PLACE.1.min(last));
        let level = heights[to];
        for height in &mut heights[from..to] {
            *height = height.max(level);
        }
        for i in (0..from).rev() {
            heights[i] = heights[i].max(heights[i + 1] - 0.21);
        }
        for _ in 0..3 {
            let previous = heights.clone();
            let until = last.saturating_sub(10);
            for (i, height) in heights.iter_mut().enumerate().take(until).skip(14) {
                let (a, b) = (i.saturating_sub(4), (i + 4).min(last));
                *height = previous[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
            }
        }
        for (p, h) in points.iter_mut().zip(heights) {
            p.y = h + RAIL_HEIGHT;
        }
        points
    });
    &TRACK
}

/// Distance in plan from `(x, z)` to the track, and the rail height at the nearest point.
pub(in super::super) fn track_near(x: f32, z: f32) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0);
    if x < -6.0 {
        return best;
    }
    for p in track() {
        let d = (p.x - x) * (p.x - x) + (p.z - z) * (p.z - z);
        if d < best.0 {
            best = (d, p.y);
        }
    }
    (best.0.sqrt(), best.1)
}

/// Height of the ground at `(x, z)`.
pub(in super::super) fn ground(x: f32, z: f32) -> f32 {
    let base = graded(x, z);
    let (distance, rail) = track_near(x, z);
    if distance > 40.0 {
        return base;
    }
    // The higher the bank or the deeper the cutting, the further its slope runs out.
    let bench = rail - RAIL_HEIGHT;
    let reach = 9.0 + 1.7 * (bench - base).abs().min(18.0);
    base + (bench - base) * (1.0 - smooth(2.4, reach, distance))
}

/// The unit normal of the ground at `(x, z)`.
pub(in super::super) fn ground_normal(x: f32, z: f32) -> Vec3 {
    let dx = ground(x + 0.6, z) - ground(x - 0.6, z);
    let dz = ground(x, z + 0.6) - ground(x, z - 0.6);
    Vec3::new(-dx, 1.2, -dz).normalize()
}

/// The terrain as one grid mesh with UVs in metres.
pub(super) fn terrain_mesh() -> MeshData {
    const NX: u32 = 216;
    const NZ: u32 = 252;
    let (west, east, north, south) = BOUNDS;
    let mut heights = Vec::with_capacity(((NX + 1) * (NZ + 1)) as usize);
    let at = |i: u32, k: u32| {
        (
            west + (east - west) * i as f32 / NX as f32,
            north + (south - north) * k as f32 / NZ as f32,
        )
    };
    for k in 0..=NZ {
        for i in 0..=NX {
            let (x, z) = at(i, k);
            heights.push(ground(x, z));
        }
    }
    let h = |i: u32, k: u32| heights[(k.min(NZ) * (NX + 1) + i.min(NX)) as usize];
    let (cell_x, cell_z) = ((east - west) / NX as f32, (south - north) / NZ as f32);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..=NZ {
        for i in 0..=NX {
            let (x, z) = at(i, k);
            let dx = (h(i + 1, k) - h(i.saturating_sub(1), k)) / (2.0 * cell_x);
            let dz = (h(i, k + 1) - h(i, k.saturating_sub(1))) / (2.0 * cell_z);
            let n = Vec3::new(-dx, 1.0, -dz).normalize();
            mesh.vertices
                .push(Vertex::new([x, h(i, k), z], n.to_array(), [x, z]));
        }
    }
    let stride = (NX + 1) as u16;
    for k in 0..NZ as u16 {
        for i in 0..NX as u16 {
            let a = k * stride + i;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// A ring of wooded hills around the site: `(mesh, crest points)`. UVs are in metres.
pub(super) fn far_hills() -> MeshData {
    const SEGMENTS: u32 = 160;
    const RINGS: u32 = 10;
    let center = Vec2::new(0.0, 150.0);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let point = |s: u32, r: u32| {
        let angle = s as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
        let t = r as f32 / RINGS as f32;
        let radius = 250.0 + 380.0 * t;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let p = center + dir * radius;
        // Higher behind the hilltop and to the sides, lower where the valley opens.
        let lift = 46.0 + 36.0 * (-dir.y).max(0.0) + 30.0 * dir.x.abs() * dir.x.abs();
        let rise = smooth(0.0, 0.75, t);
        let wave = fbm(p.x / 150.0, p.y / 150.0, 71) * 26.0 + fbm(p.x / 45.0, p.y / 45.0, 73) * 7.0;
        Vec3::new(p.x, -8.0 + (lift + wave) * rise, p.y)
    };
    for r in 0..=RINGS {
        for s in 0..=SEGMENTS {
            let p = point(s, r);
            let (a, b) = (
                point(s + 1, r) - point(s.saturating_sub(1), r),
                point(s, r + 1) - point(s, r.saturating_sub(1)),
            );
            let mut n = a.cross(b).normalize_or(Vec3::Y);
            if n.y < 0.0 {
                n = -n;
            }
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [p.x, p.z]));
        }
    }
    let stride = (SEGMENTS + 1) as u16;
    for r in 0..RINGS as u16 {
        for s in 0..SEGMENTS as u16 {
            let a = r * stride + s;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_building_stands_on_a_level_terrace() {
        for site in [OBSERVATORY, GREENHOUSE, CINEMA, DEPOT] {
            for (dx, dz) in [(0.0, 0.0), (5.0, 4.0), (-6.0, -5.0)] {
                let h = ground(site.x + dx, site.z + dz);
                assert!((h - site.y).abs() < 0.05, "terrace at {site} is {h}");
            }
        }
    }

    #[test]
    fn the_track_climbs_from_the_depot_to_the_observatory_on_its_bench() {
        let track = track();
        let (first, last) = (track[0], track[track.len() - 1]);
        assert!((first.y - DEPOT.y - RAIL_HEIGHT).abs() < 0.1, "{first}");
        assert!((last.y - OBSERVATORY.y - RAIL_HEIGHT).abs() < 0.1, "{last}");
        for pair in track.windows(2) {
            let step = pair[1] - pair[0];
            assert!(
                step.y.abs() / step.length() < 0.45,
                "too steep at {}",
                pair[0]
            );
        }
        // The ground under the rails is the bench, not the raw hillside.
        for p in track.iter().step_by(9) {
            assert!((ground(p.x, p.z) - (p.y - RAIL_HEIGHT)).abs() < 0.25, "{p}");
        }
    }
}
