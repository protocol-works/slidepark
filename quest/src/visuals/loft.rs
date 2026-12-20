//! Smooth organic lofted mesh builder for studio-grade anatomical leather gloves.
//!
//! Supports curved metacarpal arches (so knuckles step down realistically from middle to pinky),
//! concave palmar cups, convex dorsal arches, muscular thenar/hypothenar swells, elastic wrist
//! gather pleats, 3-phalanx fingers with dorsal accordion crease grooves, and beveled conformal
//! leather armor/grip panels — all with smooth area-weighted normals and mirrored winding.

use std::f32::consts::TAU;

use relic::prelude::*;

/// One anatomical cross-sectional ring along local `Z` (authored for right hand; mirrored when
/// `side < 0.0`).
#[derive(Clone, Copy, Debug)]
pub struct RingSpec {
    /// Base local Z coordinate (metres; `+Z` toward wrist, `-Z` toward fingertips).
    pub z: f32,
    /// Cross-section centre `(x, y)` in metres.
    pub center: Vec2,
    /// Horizontal half-width along `X` (metres).
    pub rx: f32,
    /// Vertical half-thickness along `Y` (metres).
    pub ry: f32,
    /// Transverse dorsal arch convexity (`+Y` center rises, edges curve palmar).
    pub dorsal_arch: f32,
    /// Palmar concavity factor (`0.0..=0.55` scoops the palm hollow inward).
    pub palm_cup: f32,
    /// Superellipse squareness (`0.0` ellipse .. `0.55` soft organic palm).
    pub squircle: f32,
    /// Linear Z sweep across `X` (positive shifts pinky `+X` back toward `+Z` for real MCP arch).
    pub z_slope_x: f32,
    /// Quadratic Z arch across `X` (curves outer edges back relative to middle finger).
    pub z_arch_x: f32,
    /// Muscular thenar mound swell on thumb-palm side (`-X, -Y`, metres).
    pub thenar: f32,
    /// Hypothenar heel pad swell on pinky-palm side (`+X, -Y`, metres).
    pub hypothenar: f32,
    /// Fine elastic wrist gather pleats amplitude (metres).
    pub pleats: f32,
}

impl RingSpec {
    /// Plain elliptical ring with no hand-specific sculpting.
    pub const fn oval(z: f32, center: Vec2, rx: f32, ry: f32) -> Self {
        Self {
            z,
            center,
            rx,
            ry,
            dorsal_arch: 0.0,
            palm_cup: 0.0,
            squircle: 0.0,
            z_slope_x: 0.0,
            z_arch_x: 0.0,
            thenar: 0.0,
            hypothenar: 0.0,
            pleats: 0.0,
        }
    }
}

/// Evaluates one surface point on `r` at circumferential angle `theta` (right-hand local space).
pub fn eval_ring_point(r: &RingSpec, theta: f32) -> Vec3 {
    let (ct, st) = (theta.cos(), theta.sin());
    let exp = 2.0 / (2.0 + r.squircle.clamp(0.0, 1.0) * 1.15);
    let sx = ct.signum() * ct.abs().powf(exp);
    let sy = st.signum() * st.abs().powf(exp);

    let mut x = r.center.x + sx * r.rx;
    let mut y = r.center.y + sy * r.ry;

    // Transverse arch: center of backhand rises, pinky & thumb edges droop gently palmar.
    if r.dorsal_arch > 0.0 {
        y += r.dorsal_arch * (1.0 - 1.35 * sx * sx);
    }
    // Palmar concavity: scoops the center of the palm inward (-Y side rises toward +Y).
    if st < 0.0 && r.palm_cup > 0.0 {
        let mid_x = (1.0 - sx * sx).max(0.0);
        y += r.ry * r.palm_cup * (-st).powf(1.2) * mid_x;
    }
    // Muscular thenar eminence (thumb-base teardrop mound at -X, -Y).
    if r.thenar > 0.0 {
        let thumb_w = ((-sx + 0.15).clamp(0.0, 1.0)).powf(1.4);
        let palm_w = ((-st + 0.2).clamp(0.0, 1.0)).powf(1.3);
        let mound = thumb_w * palm_w;
        y -= r.thenar * mound;
        x -= r.thenar * 0.45 * mound;
    }
    // Hypothenar heel pad on pinky-palm side (+X, -Y).
    if r.hypothenar > 0.0 {
        let pinky_w = ((sx - 0.1).clamp(0.0, 1.0)).powf(1.5);
        let palm_w = ((-st + 0.15).clamp(0.0, 1.0)).powf(1.4);
        y -= r.hypothenar * pinky_w * palm_w;
    }
    // Subtle elastic wrist gathers (4–5 fine leather pleat ripples).
    if r.pleats > 0.0 {
        let ripple = (theta * 5.0).sin() * r.pleats;
        x += ct * ripple;
        y += st * ripple;
    }

    // Curved metacarpal arch along Z: pinky (+X) steps back ~1.8 cm behind middle finger.
    let nx = sx;
    let z = r.z + r.z_slope_x * nx + r.z_arch_x * nx * nx;
    Vec3::new(x, y, z)
}

/// Builds a smooth lofted mesh through `rings` (`rings` ordered from higher `Z` to lower `Z`).
/// Mirrors `X` and flips triangle winding when `side < 0.0`.
pub fn loft_rings(
    rings: &[RingSpec],
    segs: usize,
    side: f32,
    uv_scale: f32,
    cap_start: bool,
    cap_end: bool,
) -> MeshData {
    let mirror = side < 0.0;
    let ring_stride = segs + 1;
    let mut positions: Vec<Vec3> = Vec::with_capacity(rings.len() * ring_stride + 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(rings.len() * ring_stride + 2);

    let mut v_acc = 0.0_f32;
    for (r_idx, r) in rings.iter().enumerate() {
        if r_idx > 0 {
            let prev = rings[r_idx - 1];
            let dz = r.z - prev.z;
            let dc = r.center - prev.center;
            v_acc += (dz * dz + dc.length_squared()).sqrt();
        }
        let perim = std::f32::consts::PI
            * (3.0 * (r.rx + r.ry) - ((3.0 * r.rx + r.ry) * (r.rx + 3.0 * r.ry)).max(0.0).sqrt());
        for s in 0..=segs {
            let u_frac = s as f32 / segs as f32;
            let mut p = eval_ring_point(r, u_frac * TAU);
            if mirror {
                p.x = -p.x;
            }
            positions.push(p);
            uvs.push([u_frac * perim * uv_scale, v_acc * uv_scale]);
        }
    }

    let mut indices: Vec<u16> = Vec::with_capacity(rings.len() * segs * 6 + segs * 6);
    let mut push_tri = |a: u16, b: u16, c: u16| {
        if mirror {
            indices.extend_from_slice(&[a, b, c]);
        } else {
            indices.extend_from_slice(&[a, c, b]);
        }
    };

    for r_idx in 0..rings.len().saturating_sub(1) {
        let row0 = r_idx * ring_stride;
        let row1 = (r_idx + 1) * ring_stride;
        for s in 0..segs {
            let a = (row0 + s) as u16;
            let b = (row0 + s + 1) as u16;
            let c = (row1 + s) as u16;
            let d = (row1 + s + 1) as u16;
            push_tri(a, b, d);
            push_tri(a, d, c);
        }
    }

    if cap_start && let Some(first) = rings.first() {
        let mut cx = first.center.x;
        if mirror {
            cx = -cx;
        }
        let center_idx = positions.len() as u16;
        positions.push(Vec3::new(cx, first.center.y, first.z));
        uvs.push([0.5, 0.0]);
        for s in 0..segs {
            push_tri(center_idx, (s + 1) as u16, s as u16);
        }
    }

    if cap_end && let Some(last) = rings.last() {
        let mut cx = last.center.x;
        if mirror {
            cx = -cx;
        }
        let center_idx = positions.len() as u16;
        let last_row = (rings.len() - 1) * ring_stride;
        positions.push(Vec3::new(cx, last.center.y, last.z));
        uvs.push([0.5, v_acc * uv_scale]);
        for s in 0..segs {
            push_tri(center_idx, (last_row + s) as u16, (last_row + s + 1) as u16);
        }
    }

    finish_smooth_mesh(positions, uvs, indices, rings.len(), ring_stride, true)
}

/// Builds a raised, beveled conformal leather patch (knuckle guard, palm grip pad, wrist strap)
/// hugging a slice of `rings` over angular span `[theta_start, theta_end]` with smooth beveled
/// thickness `lift` (metres) tapering cleanly to `0` at the perimeter.
#[expect(
    clippy::too_many_arguments,
    reason = "conformal leather patch needs rings, angular span, thickness, and UV scale"
)]
pub fn loft_patch(
    rings: &[RingSpec],
    theta_start: f32,
    theta_end: f32,
    segs: usize,
    lift: f32,
    side: f32,
    uv_scale: f32,
    knuckle_domes: bool,
) -> MeshData {
    let mirror = side < 0.0;
    let ring_stride = segs + 1;
    let mut positions: Vec<Vec3> = Vec::with_capacity(rings.len() * ring_stride);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(rings.len() * ring_stride);

    let last_r = (rings.len().saturating_sub(1)).max(1) as f32;
    for (r_idx, r) in rings.iter().enumerate() {
        let v_frac = r_idx as f32 / last_r;
        // Smooth bevel taper at front/back edges of the patch.
        let v_edge = (v_frac * 5.0).min((1.0 - v_frac) * 5.0).clamp(0.0, 1.0);
        let v_bevel = v_edge * v_edge * (3.0 - 2.0 * v_edge);
        for s in 0..=segs {
            let u_frac = s as f32 / segs as f32;
            let u_edge = (u_frac * 6.0).min((1.0 - u_frac) * 6.0).clamp(0.0, 1.0);
            let u_bevel = u_edge * u_edge * (3.0 - 2.0 * u_edge);
            let theta = theta_start + (theta_end - theta_start) * u_frac;
            let base = eval_ring_point(r, theta);
            // Outward radial normal of the ring at theta (theta runs CCW around +Z).
            let p_plus = eval_ring_point(r, theta + 0.04);
            let p_minus = eval_ring_point(r, theta - 0.04);
            let tang = (p_plus - p_minus).normalize_or(Vec3::X);
            let out = Vec3::NEG_Z.cross(tang).normalize_or(Vec3::Y);

            let mut local_lift = lift * v_bevel * u_bevel;
            if knuckle_domes {
                // 4 subtle molded knuckle domes across the dorsal guard.
                let dome = ((u_frac * 4.0 * std::f32::consts::PI).sin().max(0.0)).powf(1.4);
                local_lift += lift * 0.55 * dome * v_bevel * u_bevel;
            }
            let mut p = base + out * (local_lift + 0.0005);
            if mirror {
                p.x = -p.x;
            }
            positions.push(p);
            uvs.push([u_frac * 0.10 * uv_scale, v_frac * 0.05 * uv_scale]);
        }
    }

    let mut indices: Vec<u16> = Vec::with_capacity(rings.len() * segs * 6);
    let mut push_tri = |a: u16, b: u16, c: u16| {
        if mirror {
            indices.extend_from_slice(&[a, b, c]);
        } else {
            indices.extend_from_slice(&[a, c, b]);
        }
    };
    for r_idx in 0..rings.len().saturating_sub(1) {
        let row0 = r_idx * ring_stride;
        let row1 = (r_idx + 1) * ring_stride;
        for s in 0..segs {
            let a = (row0 + s) as u16;
            let b = (row0 + s + 1) as u16;
            let c = (row1 + s) as u16;
            let d = (row1 + s + 1) as u16;
            push_tri(a, b, d);
            push_tri(a, d, c);
        }
    }

    finish_smooth_mesh(positions, uvs, indices, rings.len(), ring_stride, false)
}

/// Merges multiple [`MeshData`] parts into one single draw call, applying an optional `(pos, rot)`
/// local transform to each part's vertices and normals.
pub fn merge_meshes(parts: &[(MeshData, Vec3, Quat)]) -> MeshData {
    let total_v: usize = parts.iter().map(|(m, _, _)| m.vertices.len()).sum();
    let total_i: usize = parts.iter().map(|(m, _, _)| m.indices.len()).sum();
    let mut vertices = Vec::with_capacity(total_v);
    let mut indices = Vec::with_capacity(total_i);
    for (mesh, offset, rot) in parts {
        let base = vertices.len() as u16;
        for v in &mesh.vertices {
            let p = *offset + *rot * Vec3::from_array(v.pos);
            let n = (*rot * Vec3::from_array(v.normal)).normalize_or(Vec3::Y);
            vertices.push(Vertex {
                pos: p.to_array(),
                normal: n.to_array(),
                uv: v.uv,
            });
        }
        for &idx in &mesh.indices {
            indices.push(base + idx);
        }
    }
    MeshData::new(vertices, indices)
}

/// Builds a smoothly pre-curved combined middle+distal finger loft (2 bones welded seamlessly
/// with PIP/DIP crease grooves and a hemispherical fingertip) so each finger needs only 2 draw
/// calls instead of 3 while retaining authentic 3-phalanx anatomy.
pub fn loft_mid_distal(
    mid_len: f32,
    dist_len: f32,
    rx_base: f32,
    ry_base: f32,
    rx_tip: f32,
    ry_tip: f32,
    side: f32,
) -> MeshData {
    let mid = loft_phalanx(
        mid_len,
        rx_base,
        ry_base,
        (rx_base + rx_tip) * 0.52,
        (ry_base + ry_tip) * 0.52,
        side,
        false,
    );
    let dist = loft_phalanx(
        dist_len,
        (rx_base + rx_tip) * 0.50,
        (ry_base + ry_tip) * 0.50,
        rx_tip,
        ry_tip,
        side,
        true,
    );
    // Gentle 16° natural DIP flexion between middle and distal phalanges.
    let dip_rot = Quat::from_rotation_x(-0.28);
    merge_meshes(&[
        (mid, Vec3::ZERO, Quat::IDENTITY),
        (dist, Vec3::NEG_Z * mid_len, dip_rot),
    ])
}

/// Builds an anatomically sculpted finger phalanx along `-Z` (`0` -> `-len`) with:
/// - wider-than-thick cross-section and gently flattened palmar pad,
/// - hemispherical knuckle joint balls at both ends (zero gaps when bending),
/// - 2 subtle dorsal accordion leather crease grooves near the knuckle,
/// - smoothly tapered rounded fingertip when `is_fingertip` is true.
pub fn loft_phalanx(
    len: f32,
    rx_base: f32,
    ry_base: f32,
    rx_tip: f32,
    ry_tip: f32,
    side: f32,
    is_fingertip: bool,
) -> MeshData {
    let tip_cap = if is_fingertip {
        rx_tip * 1.05
    } else {
        rx_tip * 0.72
    };
    let base_cap = rx_base * 0.80;
    let ring = |z: f32, rx: f32, ry: f32, bump: f32, flat: f32| RingSpec {
        z,
        center: Vec2::new(0.0, bump * 0.35),
        rx,
        ry: ry + bump * 0.5,
        dorsal_arch: bump * 0.4,
        palm_cup: flat,
        squircle: 0.22,
        z_slope_x: 0.0,
        z_arch_x: 0.0,
        thenar: 0.0,
        hypothenar: 0.0,
        pleats: 0.0,
    };
    let mid_rx = (rx_base + rx_tip) * 0.5;
    let mid_ry = (ry_base + ry_tip) * 0.5;
    let rings = [
        // Rear hemispherical joint ball inside the knuckle socket.
        ring(base_cap * 0.96, rx_base * 0.28, ry_base * 0.28, 0.0, 0.0),
        ring(base_cap * 0.58, rx_base * 0.78, ry_base * 0.76, 0.0, 0.05),
        ring(base_cap * 0.14, rx_base * 1.02, ry_base * 1.00, 0.0005, 0.10),
        // Subtle leather accordion crease groove #1 just past knuckle.
        ring(-len * 0.14, rx_base * 0.94, ry_base * 0.91, -0.0004, 0.14),
        ring(-len * 0.24, rx_base * 0.99, ry_base * 0.97, 0.0004, 0.14),
        // Smooth anatomical phalanx waist (gently flatter palmar pad).
        ring(-len * 0.52, mid_rx * 0.94, mid_ry * 0.90, 0.0, 0.18),
        // Subtle leather accordion crease groove #2 approaching next joint.
        ring(-len * 0.78, rx_tip * 0.95, ry_tip * 0.92, -0.0003, 0.16),
        ring(-len * 0.90, rx_tip * 1.03, ry_tip * 1.00, 0.0005, 0.12),
        // Front rounded joint ball or smooth hemispherical fingertip.
        ring(-len - tip_cap * 0.28, rx_tip * 0.92, ry_tip * 0.86, 0.0, 0.10),
        ring(-len - tip_cap * 0.68, rx_tip * 0.64, ry_tip * 0.58, 0.0, 0.05),
        ring(-len - tip_cap * 0.96, rx_tip * 0.20, ry_tip * 0.18, 0.0, 0.0),
    ];
    loft_rings(&rings, 14, side, 4.8, true, true)
}

fn finish_smooth_mesh(
    positions: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u16>,
    ring_count: usize,
    ring_stride: usize,
    weld_seam: bool,
) -> MeshData {
    let mut normals = vec![Vec3::ZERO; positions.len()];
    let (tris, _) = indices.as_chunks::<3>();
    for &[i0, i1, i2] in tris {
        let (i0, i1, i2) = (i0 as usize, i1 as usize, i2 as usize);
        let e1 = positions[i1] - positions[i0];
        let e2 = positions[i2] - positions[i0];
        let n = e1.cross(e2);
        normals[i0] += n;
        normals[i1] += n;
        normals[i2] += n;
    }
    if weld_seam {
        let segs = ring_stride - 1;
        for r_idx in 0..ring_count {
            let first = r_idx * ring_stride;
            let last = first + segs;
            let seam = normals[first] + normals[last];
            normals[first] = seam;
            normals[last] = seam;
        }
    }
    let vertices = positions
        .into_iter()
        .zip(normals)
        .zip(uvs)
        .map(|((p, n), uv)| Vertex {
            pos: p.to_array(),
            normal: n.normalize_or(Vec3::Y).to_array(),
            uv,
        })
        .collect();
    MeshData::new(vertices, indices)
}
