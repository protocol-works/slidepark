use super::*;

/// A sheet of `n` by `n` fields, a metre wide, bent by `rise`.
fn sheet(n: u32, rise: impl Fn(f32, f32) -> f32) -> MeshData {
    let mut vertices = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            let (x, z) = (i as f32 / n as f32, j as f32 / n as f32);
            vertices.push(Vertex::new([x, rise(x, z), z], [0.0, 1.0, 0.0], [x, z]));
        }
    }
    let mut indices = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let a = j * (n + 1) + i;
            let quad = [a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2];
            indices.extend(quad.map(|v| v as u16));
        }
    }
    let light = vertices.iter().map(|v| v.uv.map(|c| c * 0.5)).collect();
    MeshData::new(vertices, indices).with_lightmap_uvs(light)
}

fn area(mesh: &MeshData) -> f32 {
    let at = |i: u16| Vec3::from_array(mesh.vertices[usize::from(i)].pos);
    (mesh.indices.as_chunks::<3>().0.iter())
        .map(|t| facing([at(t[0]), at(t[1]), at(t[2])]).1)
        .sum()
}

#[test]
fn a_flat_sheet_needs_two_triangles_and_keeps_its_edges_and_textures() {
    let thin = thin(&sheet(20, |_, _| 0.0), |_| 0.001).expect("lighter");
    assert!(thin.triangle_count() <= 6, "{}", thin.triangle_count());
    assert!((area(&thin) - 1.0).abs() < 1e-4);
    for (vertex, light) in thin.vertices.iter().zip(&thin.lightmap_uvs) {
        assert_eq!(vertex.uv, [vertex.pos[0], vertex.pos[2]]);
        assert_eq!(*light, vertex.uv.map(|c| c * 0.5));
    }
}

#[test]
fn a_ball_stays_round_to_within_the_error() {
    let ball = MeshData::unit_sphere(48, 64);
    for error in [0.02, 0.004] {
        let thin = thin(&ball, |_| error).expect("lighter");
        assert!(thin.triangle_count() < ball.triangle_count() / 2);
        let at = |i: u16| Vec3::from_array(thin.vertices[usize::from(i)].pos);
        for t in thin.indices.as_chunks::<3>().0 {
            let middle = (at(t[0]) + at(t[1]) + at(t[2])) / 3.0;
            assert!(middle.length() > 1.0 - 4.0 * error, "{}", middle.length());
        }
    }
}

#[test]
fn a_hill_is_kept() {
    let hill = |x: f32, z: f32| 0.3 * (-((x - 0.5).powi(2) + (z - 0.5).powi(2)) * 40.0).exp();
    let thin = thin(&sheet(40, hill), |_| 0.004).expect("lighter");
    let top = thin.vertices.iter().map(|v| v.pos[1]).fold(0.0, f32::max);
    assert!(top > 0.29, "{top}");
}

#[test]
fn what_is_far_away_is_coarser_than_what_is_near() {
    let waves = |x: f32, z: f32| 0.01 * ((x * 40.0).sin() + (z * 40.0).cos());
    let thin = thin(&sheet(60, waves), |p| 0.0002 + 0.01 * p.x).expect("lighter");
    let near = thin.vertices.iter().filter(|v| v.pos[0] < 0.5).count();
    assert!(
        near * 2 > thin.vertices.len() * 3 / 2,
        "{near} of {}",
        thin.vertices.len()
    );
}

#[test]
fn corners_with_two_faces_keep_both() {
    // Two sheets that meet at an edge, each with its own corners there.
    let mut mesh = sheet(10, |_, _| 0.0);
    let first = mesh.vertices.len() as u16;
    let wall: Vec<_> = (mesh.vertices.iter())
        .map(|v| Vertex::new([v.pos[0], v.pos[2], 0.0], [0.0, 0.0, 1.0], v.uv))
        .collect();
    let more: Vec<u16> = mesh.indices.iter().map(|i| i + first).collect();
    let light = mesh.lightmap_uvs.clone();
    mesh.vertices.extend(wall);
    mesh.indices.extend(more);
    mesh.lightmap_uvs.extend(light);
    let thin = thin(&mesh, |_| 0.001).expect("lighter");
    assert!(thin.triangle_count() <= 12, "{}", thin.triangle_count());
    assert!((area(&thin) - 2.0).abs() < 1e-3);
    let at = |i: u16| thin.vertices[usize::from(i)];
    for t in thin.indices.as_chunks::<3>().0 {
        let (normal, _) = facing([t[0], t[1], t[2]].map(|i| Vec3::from_array(at(i).pos)));
        for i in t {
            assert!(Vec3::from_array(at(*i).normal).dot(normal).abs() > 0.99);
        }
    }
}

#[test]
fn cloth_folded_upon_itself_keeps_its_outline() {
    // A sheet and its back, joined all round: no edge of it is open.
    let mut mesh = sheet(20, |_, _| 0.0);
    let back: Vec<u16> = (mesh.indices.as_chunks::<3>().0.iter())
        .flat_map(|t| [t[0], t[2], t[1]])
        .collect();
    mesh.indices.extend(back);
    let thin = thin(&mesh, |_| 0.004).expect("lighter");
    assert!(area(&thin) > 1.98, "{} of two square metres", area(&thin));
}

#[test]
fn light_that_is_squeezed_one_way_stays_where_it_was() {
    // As a gable is lit: every row fills the width of its picture, however short it is.
    let mut mesh = sheet(24, |_, _| 0.0);
    for (vertex, light) in mesh.vertices.iter_mut().zip(&mut mesh.lightmap_uvs) {
        let [x, _, z] = vertex.pos;
        *light = [x, z];
        vertex.pos[0] = (x - 0.5) * (1.0 - z * 0.95);
        vertex.uv = [vertex.pos[0], z];
    }
    let thin = thin(&mesh, |_| 0.004).expect("lighter");
    let lit = |t: &[u16], i: usize| {
        let v = usize::from(t[i]);
        (
            Vec3::from_array(thin.vertices[v].pos),
            Vec2::from_array(thin.lightmap_uvs[v]),
        )
    };
    for t in thin.indices.as_chunks::<3>().0 {
        let [a, b, c] = [0, 1, 2].map(|i| lit(t, i));
        let (at, light) = ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0);
        let wide = 1.0 - at.z * 0.95;
        let off = ((at.x / wide + 0.5) - light.x).abs() * wide;
        assert!(off < 0.05, "{off} m at {at}");
    }
}

#[test]
fn a_shade_at_one_end_does_not_run_down_the_whole_wall() {
    // The last row leans, as the tip of a gable does.
    let mut mesh = sheet(8, |_, _| 0.0);
    for vertex in &mut mesh.vertices {
        if vertex.pos[2] > 0.99 {
            vertex.normal = [0.0, 0.0, 1.0];
        }
    }
    let thin = thin(&mesh, |_| 0.004).expect("lighter");
    let upright = |v: &Vertex| v.pos[2] > 0.8 && v.normal[1] > 0.99;
    assert!(
        thin.vertices.iter().any(upright),
        "the row below it is gone"
    );
}

#[test]
fn nothing_small_is_gone_for_good() {
    // Twenty blades of grass, each two triangles on a stalk of two more.
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for blade in 0..20 {
        let base = mesh.vertices.len() as u16;
        for k in 0..6_u16 {
            let (x, y) = (
                blade as f32 + f32::from(k % 2) * 0.01,
                f32::from(k / 2) * 0.1,
            );
            mesh.vertices
                .push(Vertex::new([x, y, 0.0], [0.0, 0.0, 1.0], [x, y]));
        }
        mesh.indices
            .extend([0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5].map(|i| base + i));
    }
    let thin = thin(&mesh, |_| 0.5).expect("a lighter mesh");
    for blade in 0..20 {
        let there = |v: &Vertex| (v.pos[0] - blade as f32).abs() < 0.1;
        assert!(thin.vertices.iter().any(there), "blade {blade} is gone");
    }
}

#[test]
fn a_corner_that_is_nowhere_takes_nothing_else_with_it() {
    let mut mesh = sheet(16, |x, _| 0.2 * (x * 5.0).sin());
    mesh.vertices[0].pos[1] = f32::NAN;
    let thin = thin(&mesh, |_| 0.002).expect("a lighter mesh");
    let area = |mesh: &MeshData| -> f32 {
        (mesh.indices.as_chunks::<3>().0.iter())
            .map(|t| facing([0, 1, 2].map(|k| Vec3::from(mesh.vertices[t[k] as usize].pos))).1)
            .filter(|area| area.is_finite())
            .sum()
    };
    assert!((area(&thin) - area(&mesh)).abs() < 0.02);
}

#[test]
fn what_is_light_already_is_left_alone() {
    assert!(thin(&sheet(2, |_, _| 0.0), |_| 0.01).is_none());
    assert!(
        thin(
            &sheet(20, |x, z| 0.2 * (x * 9.0).sin() * (z * 7.0).cos()),
            |_| 1e-6
        )
        .is_none()
    );
}
