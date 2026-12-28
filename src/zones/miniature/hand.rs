//! The hand that taps on the skylight: twenty times too large, in a white cotton glove like those
//! of the guests, and the shadow it throws over the table and the boards before it comes.

use relic::prelude::*;

use super::ground;
use super::scale::{LOFT_BACK, LOFT_FRONT, LOFT_X, TABLE_MAX, TABLE_MIN};
use super::small::woven;
use crate::interact::kit::Parts;

const LEVEL: Quat = Quat::IDENTITY;

/// One finger: a chain of joints with the radius at each, with creases across it where it bends.
fn finger(cotton: &mut Parts, seam: &mut Parts, joints: &[(Vec3, f32)]) {
    for pair in joints.windows(2) {
        let ((a, ra), (b, rb)) = (pair[0], pair[1]);
        // A glove is a little too large: it is full between the joints and pinched at them.
        let mid = a.lerp(b, 0.5);
        let full = (ra + rb) * 0.5 * 1.06;
        cotton.cone(a, mid, ra, full, 24);
        cotton.cone(mid, b, full, rb, 24);
        cotton.egg(Vec3::splat(rb * 1.005), b, LEVEL);
    }
    if let Some((tip, r)) = joints.first() {
        cotton.egg(Vec3::splat(*r), *tip, LEVEL);
    }
    let last = joints.len().saturating_sub(1);
    for k in 1..last {
        let (at, r) = joints[k];
        let way = (joints[k + 1].0 - joints[k - 1].0).normalize_or(Vec3::Y);
        for off in [-0.0036, 0.0, 0.0034] {
            seam.ring(at + way * off, way, r * 1.012, 0.00095);
        }
    }
    // The seam down its side, where front and back are sewn together.
    for pair in joints.windows(2) {
        let ((a, ra), (b, rb)) = (pair[0], pair[1]);
        let side = Vec3::X;
        let full = (ra + rb) * 0.5 * 1.06;
        seam.bent(
            &[
                a + side * ra,
                a.lerp(b, 0.5) + side * (full + 0.0002),
                b + side * rb,
            ],
            0.0016,
            6,
        );
    }
}

/// The hand, modelled in the size of a hand: the tip of its finger is the origin, the hand lies
/// along `+Y` from there with its palm towards `+Z`. The glove, its seams, the shirt's cuff, and
/// the sleeve.
pub fn hand() -> [Parts; 4] {
    let mut cotton = Parts::new();
    let mut seam = Parts::new();
    // The one that taps: it stands upright on the glass, arches at both joints, and goes back to the
    // hand from there. The next is curled up beside it.
    let points = [
        (Vec3::new(0.0, 0.0056, -0.0050), 0.0074),
        (Vec3::new(0.0, 0.0215, -0.0215), 0.0089),
        (Vec3::new(0.0005, 0.0500, -0.0285), 0.0098),
        (Vec3::new(0.001, 0.0960, 0.0010), 0.0112),
    ];
    finger(&mut cotton, &mut seam, &points);
    let second = [
        (Vec3::new(0.0190, 0.0600, 0.0290), 0.0078),
        (Vec3::new(0.0195, 0.0450, 0.0130), 0.0090),
        (Vec3::new(0.0205, 0.0570, -0.0120), 0.0100),
        (Vec3::new(0.0215, 0.0990, 0.0025), 0.0113),
    ];
    finger(&mut cotton, &mut seam, &second);
    for (x, low, r) in [(0.0405, 0.070, 0.0094), (0.0585, 0.080, 0.0084)] {
        let folded = [
            (Vec3::new(x - 0.002, low + 0.018, 0.029), r * 0.94),
            (Vec3::new(x - 0.001, low, 0.020), r * 0.98),
            (Vec3::new(x, low + 0.002, 0.001), r * 1.05),
            (Vec3::new(x, 0.104, 0.002), r * 1.18),
        ];
        finger(&mut cotton, &mut seam, &folded);
    }
    let thumb = [
        (Vec3::new(-0.0150, 0.0480, 0.0120), 0.0092),
        (Vec3::new(-0.0230, 0.0700, 0.0100), 0.0106),
        (Vec3::new(-0.0190, 0.1140, 0.0080), 0.0128),
    ];
    finger(&mut cotton, &mut seam, &thumb);
    // The palm, and the glove's own cuff with its roll.
    cotton.block(
        Vec3::new(0.078, 0.078, 0.030),
        0.0145,
        Vec3::new(0.028, 0.132, 0.004),
        LEVEL,
    );
    let wrist = Vec3::new(0.027, 0.160, 0.004);
    let oval = |parts: &mut Parts, profile: &[(f32, f32)]| {
        let mut round = Parts::new();
        round.turned(profile, 36, Vec3::ZERO, LEVEL);
        let flat = Mat4::from_scale_rotation_translation(Vec3::new(1.0, 1.0, 0.72), LEVEL, wrist);
        parts.add(&round.mesh(), flat);
    };
    oval(
        &mut cotton,
        &[
            (0.031, -0.012),
            (0.029, 0.006),
            (0.031, 0.022),
            (0.0335, 0.024),
            (0.0335, 0.029),
            (0.031, 0.030),
        ],
    );
    // Three lines of stitching on the back of the hand.
    for x in [0.011, 0.029, 0.046] {
        seam.bent(
            &[
                Vec3::new(x, 0.108, -0.0118),
                Vec3::new(x * 0.9 + 0.002, 0.130, -0.0116),
                Vec3::new(x * 0.8 + 0.005, 0.150, -0.0112),
            ],
            0.0018,
            8,
        );
    }
    let mut shirt = Parts::new();
    oval(
        &mut shirt,
        &[
            (0.030, 0.026),
            (0.0375, 0.024),
            (0.0385, 0.027),
            (0.0390, 0.050),
        ],
    );
    shirt.egg(
        Vec3::new(0.005, 0.005, 0.0022),
        wrist + Vec3::new(0.022, 0.036, -0.0235),
        LEVEL,
    );
    let mut sleeve = Parts::new();
    oval(
        &mut sleeve,
        &[
            (0.037, 0.040),
            (0.0465, 0.040),
            (0.0480, 0.043),
            (0.0500, 0.120),
            (0.0560, 0.300),
            (0.0600, 0.520),
        ],
    );
    [cotton, seam, shirt, sleeve]
}

/// How many metres of the loft the picture of the shadow covers.
pub const COVERS: f32 = 13.0;

/// What the shadow falls on: the boards, and the hills of the model. Its picture lies over both
/// from above, and slides along with its texture.
pub fn shade() -> [MeshData; 2] {
    let uv = |x: f32, z: f32| [0.5 + x / COVERS, 0.5 + (z - 0.4) / COVERS];
    let boards = woven(1, 1, |i, j| {
        let x = LOFT_X * (2.0 * f32::from(i) - 1.0);
        let z = LOFT_BACK.max(LOFT_FRONT) - (LOFT_BACK - LOFT_FRONT).abs() * f32::from(j);
        (Vec3::new(x, 0.008, z), uv(x, z))
    });
    let (low, high) = (TABLE_MIN + 0.004, TABLE_MAX - 0.004);
    let hills = woven(48, 28, |i, j| {
        let x = low.x + (high.x - low.x) * f32::from(i) / 48.0;
        let z = high.y + (low.y - high.y) * f32::from(j) / 28.0;
        (Vec3::new(x, ground::height(x, z) + 0.006, z), uv(x, z))
    });
    [boards, hills]
}
