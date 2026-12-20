//! Things that hang rather than lie about: a bell to throw at, and strings of flags.

use super::*;

/// A brass bell on a bracket, to throw things at: it swings and dies down. `at` is the pin it
/// hangs from and `out` the way the bracket reaches from the wall. `index` is the place the
/// returned [`Mark`] gets in [`Gameplay::marks`](super::spec::Gameplay::marks).
pub fn bell(
    scene: &mut Scene,
    stuff: &Stuff,
    at: Vec3,
    out: Vec3,
    index: usize,
) -> (Mark, Vec<Effect>) {
    /// Its size, as a multiple of a hand bell: a ship's bell.
    const SIZE: f32 = 1.55;
    let out = out.with_y(0.0).normalize_or(Vec3::Z);
    let across = Vec3::Y.cross(out);
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut arm = Parts::new();
    let wall = at - out * 0.2;
    let upright = Quat::from_rotation_arc(Vec3::Z, out);
    arm.block(
        Vec3::new(0.07, 0.24, 0.012),
        0.004,
        wall - Vec3::Y * 0.03,
        upright,
    )
    .bent(
        &[
            wall - Vec3::Y * 0.12,
            wall + out * 0.06 - Vec3::Y * 0.035,
            wall + out * 0.13 + Vec3::Y * 0.015,
            at + Vec3::Y * 0.03,
            at + out * 0.03 + Vec3::Y * 0.012,
        ],
        0.009,
        10,
    )
    .rod(wall + Vec3::Y * 0.03, at + Vec3::Y * 0.03, 0.008, 10);
    let arm = arm.spawn(scene, stuff.metal(0x3b3a38, 0.6), "bell-arm", still);
    tiny(scene, arm);

    let hung = Pose3::new(at, Quat::IDENTITY);
    let mut cup = Parts::new();
    cup.ring(Vec3::ZERO, across, 0.014 * SIZE, 0.0045 * SIZE)
        .turned(
            &[
                (0.0, -0.016),
                (0.018, -0.018),
                (0.03, -0.028),
                (0.046, -0.042),
                (0.053, -0.062),
                (0.057, -0.1),
                (0.066, -0.132),
                (0.082, -0.158),
                (0.0875, -0.17),
                (0.0845, -0.174),
                (0.078, -0.168),
                (0.06, -0.132),
                (0.05, -0.1),
                (0.046, -0.062),
                (0.0, -0.034),
            ]
            .map(|(r, y)| (r * SIZE, y * SIZE))
            .into_iter()
            .rev()
            .collect::<Vec<_>>(),
            40,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
    let brass = stuff.metal(0xc79a4b, 0.26).with_double_sided(true);
    let cup = cup.spawn(scene, brass, "bell-cup", hung);
    let mut clapper = Parts::new();
    let down = |y: f32| Vec3::NEG_Y * (y * SIZE);
    clapper
        .rod(down(0.03), down(0.15), 0.006, 8)
        .egg(Vec3::splat(0.022), down(0.158), Quat::IDENTITY)
        .rod(down(0.17), down(0.33), 0.004, 6)
        .egg(Vec3::new(0.015, 0.023, 0.015), down(0.335), Quat::IDENTITY);
    let clapper = clapper.spawn(scene, stuff.metal(0x57524a, 0.6), "bell-clapper", hung);
    tiny(scene, clapper);

    let swing = |node: NodeId, angle: f32, swings: f32| {
        Effect::new(
            Trigger::Struck(index),
            3.2,
            EffectKind::Swing {
                node,
                base: Quat::IDENTITY,
                axis: across,
                angle,
                swings,
            },
        )
    };
    let mark = Mark {
        name: "bell",
        centre: at - Vec3::Y * (0.1 * SIZE),
        radius: 0.16 * SIZE,
        step: None,
        parts: vec![cup],
    };
    // The clapper goes with the cup and a little further each time, as far as the rim lets it.
    (mark, vec![swing(cup, 0.5, 5.0), swing(clapper, 0.75, 5.0)])
}

/// Paper flags on sagging strings, `(from, to, sag)` each, for the day the park was full. Any
/// number of strings costs no more to draw than one, and they are too light to cast a shadow
/// worth its passes. Returns the nodes: show them while [`Trigger::Then`].
pub fn buntings(scene: &mut Scene, stuff: &Stuff, strings: &[(Vec3, Vec3, f32)]) -> Vec<NodeId> {
    const COLOURS: [u32; 4] = [0xc4382c, 0xe8e0cc, 0x2f6f9a, 0xe0aa2e];
    let mut flags = COLOURS.map(|_| Parts::new());
    let mut cord = Parts::new();
    for &(a, b, sag) in strings {
        string_of_flags(&mut flags, &mut cord, a, b, sag);
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let cord = cord.spawn(scene, stuff.matt(0xcfc6b0), "bunting-cord", still);
    let mut nodes = vec![tiny(scene, cord)];
    for (flag, colour) in flags.into_iter().zip(COLOURS) {
        let cloth = stuff
            .matt(colour)
            .with_double_sided(true)
            .with_translucency(0.35, colour);
        let flag = flag.spawn(scene, cloth, "bunting-flags", still);
        nodes.push(unshadowed(scene, flag));
    }
    nodes
}

/// Adds one string to the flags of each colour and to the cord.
fn string_of_flags(flags: &mut [Parts; 4], cord: &mut Parts, a: Vec3, b: Vec3, sag: f32) {
    let hang = |t: f32| a.lerp(b, t) - Vec3::Y * (4.0 * sag * t * (1.0 - t));
    let count = ((b - a).length() / 0.27).floor().clamp(2.0, 120.0) as u32;
    for k in 0..count {
        let t = (k as f32 + 0.5) / count as f32;
        let step = 0.095 / (b - a).length();
        let (left, right) = (hang(t - step), hang(t + step));
        let side = (right - left).normalize_or(Vec3::X);
        // Each hangs at its own angle, and its point curls.
        let turn = (k as f32 * 2.399).sin() * 0.35;
        let down = Quat::from_axis_angle(side, turn) * Vec3::NEG_Y;
        let out = side.cross(down).normalize_or(Vec3::Z);
        let mut flag = MeshData::new(Vec::new(), Vec::new());
        const ROWS: u16 = 5;
        for row in 0..=ROWS {
            let v = f32::from(row) / f32::from(ROWS);
            let curl = out * (0.05 * v * v * (k as f32 * 1.3).cos());
            let mid = left.lerp(right, 0.5) + down * (0.22 * v) + curl;
            let half = (right - left) * (0.5 * (1.0 - v).max(0.02));
            for (p, u) in [(mid - half, 0.0), (mid + half, 0.19)] {
                flag.vertices
                    .push(Vertex::new(p.to_array(), out.to_array(), [u, v * 0.22]));
            }
        }
        for row in 0..ROWS {
            let i = row * 2;
            flag.indices.extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
        }
        flags[k as usize % flags.len()].add(&flag, Mat4::IDENTITY);
    }
    let line: Vec<Vec3> = (0..=24).map(|i| hang(i as f32 / 24.0)).collect();
    cord.bent(&line, 0.003, 6);
}
