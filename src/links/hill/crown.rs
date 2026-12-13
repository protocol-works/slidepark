//! Leaf and branch: the parts of a plant that are built rather than photographed whole. A tree
//! is a photograph on crossed cards; what makes it stand in space is a shell of leafy branch
//! ends round its crown, each a close-up of real leaves, and limbs reaching into it. A thicket
//! is the same branch ends growing from the ground.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::hash1;

/// Adds one card of the spray atlas, drawn from both sides with the same `normal`: centre,
/// half-extents along `right` and `up`, and which of the four clusters it shows.
fn spray_card(mesh: &mut MeshData, centre: Vec3, right: Vec3, up: Vec3, normal: Vec3, cell: u32) {
    let (u0, v0) = ((cell % 2) as f32 * 0.5, (cell / 2 % 2) as f32 * 0.5);
    let base = mesh.vertices.len() as u16;
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let p = centre + right * sx + up * sy;
        let uv = [u0 + (sx * 0.5 + 0.5) * 0.5, v0 + (0.5 - sy * 0.5) * 0.5];
        mesh.vertices
            .push(Vertex::new(p.to_array(), normal.to_array(), uv));
    }
    mesh.indices.extend(
        [0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2]
            .iter()
            .map(|i| base + i),
    );
}

/// The shell of branch ends round a broadleaf crown, in the space of a tree one unit tall and
/// one unit wide standing on the origin.
pub(super) fn crown_shell(cards: u32, seed: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let centre = Vec3::new(0.0, 0.62, 0.0);
    for i in 0..cards {
        let h = |k: u32| hash1(i, seed + k);
        // Spread over the crown from its skirt to near the top, more of them low and outside.
        let lift = -0.75 + 1.6 * h(0);
        let around = (i as f32 + h(1)) / cards as f32 * TAU * 2.0;
        let ring = (1.0 - lift * lift * 0.55).max(0.2).sqrt();
        let out = Vec3::new(around.cos() * ring, lift, around.sin() * ring);
        let reach = 0.78 + 0.26 * h(2);
        let at = centre + Vec3::new(out.x * 0.37, out.y * 0.31, out.z * 0.37) * reach;
        let size = 0.13 + 0.07 * h(3);
        // The spray grows outward and a little up; the card turns about that axis.
        let up = (Vec3::new(out.x, 0.0, out.z) * 0.75 + Vec3::Y * (0.5 + 0.5 * h(4))).normalize();
        let turn = Quat::from_axis_angle(up, (h(5) - 0.5) * 2.4);
        let right = turn
            * up.cross(Vec3::new(-out.z, 0.0, out.x))
                .normalize_or(Vec3::X);
        let right = right.cross(up).normalize_or(Vec3::X);
        let normal = (out + Vec3::Y * 0.45).normalize();
        spray_card(
            &mut mesh,
            at,
            right * size,
            up * size,
            normal,
            (h(6) * 4.0) as u32,
        );
    }
    mesh
}

/// A thicket about one unit tall and somewhat wider: branch ends growing up and out of a
/// clump, taller on one side than the other so no two read as the same ball.
pub(super) fn thicket(cards: u32, seed: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let lean = hash1(0, seed + 20) * TAU;
    for i in 0..cards {
        let h = |k: u32| hash1(i, seed + k);
        let around = (i as f32 + h(1)) / cards as f32 * TAU;
        let far = 0.12 + 0.42 * h(2).sqrt();
        let out = Vec3::new(around.cos(), 0.0, around.sin());
        // One side of the clump stands higher.
        let tall = 0.62 + 0.38 * (0.5 + 0.5 * (around - lean).cos());
        let size = (0.3 + 0.22 * h(3)) * tall;
        let up = (Vec3::Y + out * (0.15 + 0.5 * far)).normalize();
        let yaw = Quat::from_axis_angle(up, h(4) * TAU);
        let right = (yaw * up.cross(out).normalize_or(Vec3::X)).normalize();
        let at = out * far + up * (size * 0.86);
        let normal = (out * (0.5 + far) + Vec3::Y).normalize();
        spray_card(&mut mesh, at, right * size, up * size, normal, i + seed);
    }
    mesh
}

/// Limbs reaching from the trunk into the crown of the unit tree: tapering, kinked once.
pub(super) fn limbs(count: u32, seed: u32) -> MeshData {
    const SIDES: u32 = 4;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..count {
        let h = |k: u32| hash1(i, seed + k);
        let around = (i as f32 + 0.7 * h(0)) / count as f32 * TAU;
        let out = Vec3::new(around.cos(), 0.0, around.sin());
        let foot = Vec3::Y * (0.24 + 0.2 * i as f32 / count as f32);
        let tip = out * (0.2 + 0.12 * h(1)) + Vec3::Y * (0.58 + 0.3 * h(2));
        let knee = foot.lerp(tip, 0.45) + Vec3::Y * 0.03 + out * 0.035;
        let path = [(foot, 0.016), (knee, 0.011), (tip, 0.003)];
        let base = mesh.vertices.len() as u16;
        for (j, (p, radius)) in path.iter().enumerate() {
            let along = (path[(j + 1).min(2)].0 - path[j.saturating_sub(1)].0).normalize();
            let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
            let over = side.cross(along);
            for s in 0..=SIDES {
                let a = s as f32 / SIDES as f32 * TAU;
                let n = side * a.cos() + over * a.sin();
                mesh.vertices.push(Vertex::new(
                    (*p + n * *radius).to_array(),
                    n.to_array(),
                    [a * 0.2, j as f32 * 2.5],
                ));
            }
        }
        let stride = (SIDES + 1) as u16;
        for j in 0..2 {
            for s in 0..SIDES as u16 {
                let a = base + j * stride + s;
                let (b, c, d) = (a + 1, a + stride, a + stride + 1);
                mesh.indices.extend([a, c, b, b, c, d]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crown_shell_stays_inside_the_unit_tree() {
        let shell = crown_shell(18, 7);
        assert_eq!(shell.vertices.len(), 18 * 4);
        for v in &shell.vertices {
            assert!(v.pos[1] > 0.1 && v.pos[1] < 1.25, "{:?}", v.pos);
            assert!(
                v.pos[0].abs() < 0.75 && v.pos[2].abs() < 0.75,
                "{:?}",
                v.pos
            );
        }
    }

    #[test]
    fn a_thicket_stands_on_the_ground() {
        let mesh = thicket(9, 3);
        let low = mesh
            .vertices
            .iter()
            .map(|v| v.pos[1])
            .fold(f32::MAX, f32::min);
        assert!(low > -0.35 && low < 0.2, "lowest point {low}");
    }
}
