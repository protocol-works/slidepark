//! 13-ring anatomical leather glove profile, recessed cuff lining, and antique brass wrist snap.

use relic::prelude::*;
use slidepark::interact::kit::Parts;

use super::super::loft::{RingSpec, loft_rings};
use super::super::MeshMemo;
use super::add_hidden;

/// 13-ring anatomical hand profile (tailored cuff -> pleated wrist -> thenar/hypothenar swell ->
/// cupped palm -> curved metacarpal arch stepping back `1.8 cm` from middle to pinky).
pub(super) fn hand_profile_rings() -> [RingSpec; 13] {
    let base = RingSpec::oval(0.0, Vec2::ZERO, 0.03, 0.02);
    [
        RingSpec {
            z: 0.092,
            center: Vec2::new(0.0, -0.002),
            rx: 0.0335,
            ry: 0.0240,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.082,
            center: Vec2::new(0.0, -0.0015),
            rx: 0.0330,
            ry: 0.0235,
            squircle: 0.24,
            ..base
        },
        RingSpec {
            z: 0.072,
            center: Vec2::new(0.0, -0.001),
            rx: 0.0318,
            ry: 0.0225,
            squircle: 0.26,
            ..base
        },
        RingSpec {
            z: 0.060,
            center: Vec2::new(-0.0005, -0.001),
            rx: 0.0305,
            ry: 0.0212,
            squircle: 0.28,
            pleats: 0.0014,
            ..base
        },
        RingSpec {
            z: 0.044,
            center: Vec2::new(-0.002, -0.001),
            rx: 0.0345,
            ry: 0.0195,
            dorsal_arch: 0.0015,
            palm_cup: 0.14,
            squircle: 0.34,
            thenar: 0.0040,
            hypothenar: 0.0025,
            pleats: 0.0008,
            ..base
        },
        RingSpec {
            z: 0.026,
            center: Vec2::new(-0.0045, -0.0005),
            rx: 0.0400,
            ry: 0.0178,
            dorsal_arch: 0.0025,
            palm_cup: 0.24,
            squircle: 0.38,
            z_slope_x: 0.002,
            thenar: 0.0072,
            hypothenar: 0.0038,
            ..base
        },
        RingSpec {
            z: 0.008,
            center: Vec2::new(-0.005, 0.0),
            rx: 0.0435,
            ry: 0.0162,
            dorsal_arch: 0.0035,
            palm_cup: 0.30,
            squircle: 0.42,
            z_slope_x: 0.0045,
            z_arch_x: 0.003,
            thenar: 0.0060,
            hypothenar: 0.0028,
            ..base
        },
        RingSpec {
            z: -0.010,
            center: Vec2::new(-0.002, 0.0005),
            rx: 0.0415,
            ry: 0.0148,
            dorsal_arch: 0.0045,
            palm_cup: 0.34,
            squircle: 0.44,
            z_slope_x: 0.0070,
            z_arch_x: 0.0055,
            thenar: 0.0020,
            hypothenar: 0.0015,
            ..base
        },
        RingSpec {
            z: -0.026,
            center: Vec2::new(0.0, 0.001),
            rx: 0.0405,
            ry: 0.0142,
            dorsal_arch: 0.0052,
            palm_cup: 0.28,
            squircle: 0.46,
            z_slope_x: 0.0085,
            z_arch_x: 0.0075,
            ..base
        },
        RingSpec {
            z: -0.039,
            center: Vec2::new(0.0005, 0.001),
            rx: 0.0392,
            ry: 0.0134,
            dorsal_arch: 0.0048,
            palm_cup: 0.20,
            squircle: 0.44,
            z_slope_x: 0.0092,
            z_arch_x: 0.0088,
            ..base
        },
        RingSpec {
            z: -0.046,
            center: Vec2::new(0.0005, 0.0005),
            rx: 0.0372,
            ry: 0.0122,
            dorsal_arch: 0.0038,
            palm_cup: 0.12,
            squircle: 0.40,
            z_slope_x: 0.0095,
            z_arch_x: 0.0092,
            ..base
        },
        RingSpec {
            z: -0.051,
            center: Vec2::new(0.0, 0.0),
            rx: 0.0332,
            ry: 0.0094,
            dorsal_arch: 0.0024,
            squircle: 0.34,
            z_slope_x: 0.0092,
            z_arch_x: 0.0086,
            ..base
        },
        RingSpec {
            z: -0.0535,
            center: Vec2::new(-0.001, 0.0),
            rx: 0.0210,
            ry: 0.0046,
            dorsal_arch: 0.0012,
            squircle: 0.24,
            z_slope_x: 0.0082,
            z_arch_x: 0.0076,
            ..base
        },
    ]
}

/// Slim recessed dark interior cuff lining (dark shadowed void inside the tailored wrist cuff).
pub(super) fn build_cuff_lining_mesh(side: f32) -> MeshData {
    let base = RingSpec::oval(0.0, Vec2::new(0.0, -0.002), 0.03, 0.02);
    let rings = [
        RingSpec {
            z: 0.064,
            rx: 0.024,
            ry: 0.016,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.091,
            rx: 0.0305,
            ry: 0.0212,
            squircle: 0.22,
            ..base
        },
        RingSpec {
            z: 0.093,
            rx: 0.0334,
            ry: 0.0239,
            squircle: 0.22,
            ..base
        },
    ];
    loft_rings(&rings, 28, side, 3.0, true, false)
}

/// Small `10 mm` diameter dark burnished antique bronze-brass snap stud on the dorsal wrist strap.
pub(super) fn spawn_cuff_snap(
    scene: &mut Scene,
    memo: &mut MeshMemo,
    prefix: &str,
    side: f32,
    brass: StandardMaterial,
) -> NodeId {
    let snap = || {
        let mut parts = Parts::new();
        let x = -side * 0.009;
        let y = 0.0252;
        let z = 0.072;
        parts
            .cone(
                Vec3::new(x, y, z),
                Vec3::new(x, y + 0.0024, z),
                0.0052,
                0.0044,
                14,
            )
            .ring(Vec3::new(x, y + 0.0012, z), Vec3::Y, 0.0050, 0.0009);
        parts.mesh()
    };
    add_hidden(scene, memo, snap, brass, format!("{prefix}-snap"))
}
