//! What is written about the late tram: the board in its gate, the bracket on its nose with the one
//! that belongs there, and the poster in the office.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::queue;
use super::state::ENDS;
use super::{Kit, sheet};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};

/// The route board: how wide, how high and how thick.
pub const SIZE: Vec3 = Vec3::new(0.64, 0.2, 0.014);

/// The middle of the poster on the pier beside the nose of the car.
pub const POSTER: Vec3 = Vec3::new(6.712, 2.02, -5.0);

/// Where the board is in the bracket on that end of the car while the car is `lift` metres off the ground.
pub fn hung(end: usize, lift: f32) -> Pose3 {
    let end = end.min(1);
    Pose3::new(ENDS[end] + Vec3::Y * lift, Quat::from_rotation_y(PI * end as f32))
}

/// The back of the board that sends riders on to the trams, which hangs in the middle of the shed: to whoever comes
/// from there it says where the slide ends. It has the size and the place `landing.rs` gives it.
pub fn way(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut face = Parts::new();
    face.card(Vec3::new(0.3, 4.55, -0.0225), Vec3::NEG_X * 1.6, Vec3::Y * 0.51, [0.0, 0.5, 1.0, 1.0]);
    face.spawn(scene, kit.way, "late-way", Pose3::new(Vec3::ZERO, Quat::IDENTITY))
}

/// The board that says SKY, on both sides. It is a prop of the film.
pub fn sky(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    let mut face = Parts::new();
    for side in [1.0_f32, -1.0] {
        face.card(
            Vec3::Z * side * (SIZE.z * 0.5 + 0.0006),
            Vec3::X * side * (SIZE.x - 0.006),
            Vec3::Y * (SIZE.y - 0.006),
            sheet::SKY,
        );
    }
    let mut back = Parts::new();
    back.block(SIZE, 0.004, Vec3::ZERO, Quat::IDENTITY);
    for x in [-1.0_f32, 1.0] {
        back.ring(
            Vec3::new(x * 0.24, SIZE.y * 0.5 + 0.009, 0.0),
            Vec3::Z,
            0.011,
            0.0028,
        );
    }
    let parts = vec![
        back.spawn(scene, kit.stuff.paint(0x2a2a2c), "sky-back", home),
        face.spawn(scene, kit.sheet, "sky-face", home),
    ];
    Item {
        name: "tram board",
        parts,
        half: SIZE * 0.5,
        home,
        mass: 1.4,
        hold: Quat::from_rotation_y(0.12),
        nature: Nature::PLAIN,
    }
}

/// The empty brackets on either end of tram 14: two hooks, two feet for a board to stand on, and the pale place where one
/// kept the sun off the paint for fifty years.
pub fn bracket(scene: &mut Scene, kit: &Kit) -> Vec<NodeId> {
    let (w, h) = (SIZE.x * 0.5, SIZE.y * 0.5);
    let mut iron = Parts::new();
    for side in [-1.0_f32, 1.0] {
        // Where the rings of the board are.
        let x = side * 0.24;
        iron.block(Vec3::new(0.052, 0.040, 0.006), 0.002, Vec3::new(x, h + 0.040, -0.008), Quat::IDENTITY);
        iron.bent(
            &[
                Vec3::new(x, h + 0.046, -0.006),
                Vec3::new(x, h + 0.030, 0.008),
                Vec3::new(x, h + 0.006, 0.018),
                Vec3::new(x, h + 0.004, 0.034),
                Vec3::new(x, h + 0.020, 0.046),
                Vec3::new(x, h + 0.036, 0.047),
            ],
            0.0065,
            8,
        );
        for off in [-0.018_f32, 0.018] {
            iron.bead(0.005, Vec3::new(x + off, h + 0.040, -0.004), Quat::IDENTITY);
        }
        let x = side * (w - 0.05);
        iron.strap(
            &[
                Vec3::new(x, -h - 0.040, -0.008),
                Vec3::new(x, -h - 0.014, -0.006),
                Vec3::new(x, -h - 0.014, 0.034),
                Vec3::new(x, -h - 0.006, 0.038),
                Vec3::new(x, -h + 0.018, 0.038),
            ],
            Vec3::X,
            0.040,
            0.005,
        );
    }
    let mut ghost = Parts::new();
    ghost.block(SIZE.with_z(0.002) + Vec3::new(0.012, 0.012, 0.0), 0.001, Vec3::Z * -0.012, Quat::IDENTITY);
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut both = |part: Parts, look, name: &str| {
        let one = part.mesh();
        let mut all = Parts::new();
        for end in 0..ENDS.len() {
            let Pose3 { position, rotation } = hung(end, 0.0);
            all.add(&one, Mat4::from_rotation_translation(rotation, position + rotation * Vec3::Z * -0.018));
        }
        all.spawn(scene, look, name, still)
    };
    vec![
        both(iron, kit.brass, "nose-bracket"),
        both(ghost, kit.stuff.matt(0x9a7768), "nose-ghost"),
    ]
}

/// The gates that shut the platforms off again, one at either end, and the board that hangs in the first.
pub struct Gate {
    pub lattice: NodeId,
    pub board: NodeId,
}

/// The near jamb of the gate and how wide it is.
const JAMB: Vec3 = Vec3::new(
    TRACKS[1] - tram::HALF_WID - 0.075,
    tram::FLOOR + 0.012,
    TRAM_Z + tram::DOORWAY.0,
);
const WIDTH: f32 = tram::DOORWAY.1 - tram::DOORWAY.0;

/// A gate of brass lattice, from the jamb on.
fn lattice() -> Parts {
    let mut lattice = Parts::new();
    let bars = 7;
    let step = WIDTH / bars as f32;
    for k in 0..=bars {
        let z = step * k as f32;
        lattice.rod(Vec3::new(0.0, 0.04, z), Vec3::new(0.0, 1.24, z), 0.011, 7);
    }
    for k in 0..bars {
        let (a, b) = (step * k as f32, step * (k + 1) as f32);
        for (low, high) in [(0.12, 0.62), (0.68, 1.18)] {
            lattice.rod(
                Vec3::new(0.007, low, a),
                Vec3::new(0.007, high, b),
                0.007,
                5,
            );
            lattice.rod(
                Vec3::new(-0.007, high, a),
                Vec3::new(-0.007, low, b),
                0.007,
                5,
            );
        }
    }
    lattice
}

/// Gates across the two doorways on the far side, which nobody leaves by, for as long as the car hangs in the air.
pub fn other_gates(scene: &mut Scene, kit: &Kit) -> Vec<NodeId> {
    let one = lattice().mesh();
    let mut all = Parts::new();
    let out = tram::HALF_WID + 0.075;
    for (side, end) in [(1.0_f32, 1.0_f32), (1.0, -1.0)] {
        let from = if end > 0.0 { tram::DOORWAY.0 } else { -tram::DOORWAY.1 };
        let at = Vec3::new(TRACKS[1] + side * out, JAMB.y, TRAM_Z + from);
        all.add(&one, Mat4::from_translation(at));
    }
    vec![all.spawn(scene, kit.brass, "late-other-gates", Pose3::new(Vec3::ZERO, Quat::IDENTITY))]
}

impl Gate {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let both = InstancedMesh::new(Geometry::custom(lattice().mesh()), kit.brass, queue::DOORS.len())
            .with_name("late-gate")
            .with_pickable(false);
        let lattice = scene.add_instanced_mesh(both);
        let mut board = Parts::new();
        // It faces the shed, which is towards -X.
        let turn = Quat::from_rotation_y(-PI * 0.5);
        board
            .card(
                Vec3::X * -0.012,
                turn * Vec3::X * 0.62,
                Vec3::Y * 0.194,
                sheet::LATE_TRAM,
            )
            .cuboid(Vec3::new(0.018, 0.2, 0.626), Vec3::ZERO, Quat::IDENTITY);
        for z in [-0.24_f32, 0.24] {
            board.bent(
                &[
                    Vec3::new(0.0, 0.10, z),
                    Vec3::new(0.012, 0.135, z),
                    Vec3::new(0.03, 0.15, z),
                    Vec3::new(0.045, 0.13, z),
                ],
                0.003,
                6,
            );
        }
        let board = board.spawn(
            scene,
            kit.sheet,
            "late-board",
            Pose3::new(JAMB, Quat::IDENTITY),
        );
        let gate = Self { lattice, board };
        gate.draw(scene, 0.0, 0.0);
        gate
    }

    /// Draws them folded by `open`, on a car that is `lift` metres off the ground.
    pub fn draw(&self, scene: &mut Scene, open: f32, lift: f32) {
        let at = JAMB + Vec3::Y * lift;
        let folded = Vec3::new(1.0, 1.0, 1.0 - 0.87 * open);
        if let Some(mesh) = scene.instanced_mesh_mut(self.lattice) {
            mesh.refit_matrices(|end, matrix| {
                // Each folds towards the saloon.
                let (jamb, turned) = if end == 0 { (at.z, 0.0) } else { (2.0 * TRAM_Z - at.z, PI) };
                let turn = Quat::from_rotation_y(turned);
                *matrix = Mat4::from_scale_rotation_translation(folded, turn, at.with_z(jamb));
            });
        }

        // The board goes with it, and ends up beside the door.
        let z = WIDTH * 0.5 + (-0.36 - WIDTH * 0.5) * open;
        if let Some(transform) = scene.transform_mut(self.board) {
            transform.position = at + Vec3::new(-0.045, 0.92, z);
        }
    }
}

/// The papers of the last evening: a film poster and the calendar in the office, and the poster again on the pier
/// beside the nose of the car, for whoever wonders what belongs there.
pub fn papers(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut paper = Parts::new();
    // On the plaster of the east wall, which looks towards -X.
    let right = Vec3::Z;
    let wall = 6.955;
    let lean = |angle: f32, wide: f32, high: f32| {
        let turn = Quat::from_rotation_x(angle);
        (turn * right * wide, turn * Vec3::Y * high)
    };
    let (r, u) = lean(0.012, 0.62, 0.93);
    paper.card(Vec3::new(wall, 1.62, 15.98), r, u, sheet::POSTER);
    let (r, u) = lean(-0.016, 0.70, 1.05);
    paper.card(POSTER, r, u, sheet::POSTER);
    let (r, u) = lean(-0.02, 0.27, 0.36);
    // Pinned over the notices nobody reads, at the end next to the lamp.
    paper.card(Vec3::new(wall - 0.03, 1.72, 16.72), r, u, sheet::CALENDAR);
    paper.spawn(
        scene,
        kit.sheet,
        "late-papers",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}
