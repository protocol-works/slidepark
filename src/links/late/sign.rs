//! The box over the end windows that says where the car is going: SKY, white on black, with a lamp in it,
//! so that it can be read from the street and from the seats.

use relic::prelude::*;

use crate::assets::{TexKind, register};
use crate::links::meshkit::Batch;
use crate::links::tram::car::HEAD;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::SKY_SIGN;

/// Half its size, and where it hangs: under the head of the middle window of either end.
const HALF: Vec3 = Vec3::new(0.33, 0.104, 0.045);
const END: f32 = 5.22;
const Y: f32 = HEAD - 0.13;

/// Hangs one at either end of the car whose body is `body`.
pub(super) fn hang(scene: &mut Scene, ctx: &mut BuildCtx<'_>, body: NodeId) -> BuildResult<()> {
    let sheet = (ctx.assets).texture("depot/late_albedo.jpg", TexKind::Color)?;
    let sheet = register(scene, &sheet);
    let (mut case, mut trim, mut word) = (Batch::new(), Batch::new(), Batch::new());
    let [left, top, right, bottom] = SKY_SIGN;
    for end in [-1.0_f32, 1.0] {
        let at = Vec3::new(0.0, Y, end * END);
        case.cuboid(at, HALF, Quat::IDENTITY);
        // Twin brass mounting brackets up to the window header and a slim brass bezel round both faces.
        for bx in [-HALF.x + 0.07, HALF.x - 0.07] {
            trim.cuboid(
                at + Vec3::new(bx, HALF.y + 0.028, 0.0),
                Vec3::new(0.014, 0.032, 0.016),
                Quat::IDENTITY,
            );
        }
        for side in [-1.0_f32, 1.0] {
            let face_z = side * (HALF.z + 0.004);
            for sy in [-1.0_f32, 1.0] {
                trim.cuboid(
                    at + Vec3::new(0.0, sy * (HALF.y - 0.005), face_z),
                    Vec3::new(HALF.x + 0.004, 0.007, 0.005),
                    Quat::IDENTITY,
                );
            }
            for sx in [-1.0_f32, 1.0] {
                trim.cuboid(
                    at + Vec3::new(sx * (HALF.x - 0.005), 0.0, face_z),
                    Vec3::new(0.007, HALF.y + 0.004, 0.005),
                    Quat::IDENTITY,
                );
            }
            let p = |x: f32, y: f32| {
                let out = HALF.z + 0.002;
                at + Vec3::new(
                    side * x * (HALF.x - 0.012),
                    y * (HALF.y - 0.010),
                    side * out,
                )
            };
            word.quad(
                [p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)],
                [[left, bottom], [right, bottom], [right, top], [left, top]],
                Vec3::Z * side,
            );
        }
    }
    let paint = (ctx.material(scene, "tram_paint", 1.4)?).with_color_hex(0x2a2620);
    let brass = (ctx.material(scene, "tram_brass", 1.0)?).with_metallic(1.0);
    let lit = StandardMaterial::new([0.5; 3], 0.0, 0.35)
        .with_albedo_map(sheet)
        .with_emissive_map(sheet)
        .with_emissive(1.5);
    for (batch, look, name) in [
        (case, paint, "late-sign-case"),
        (trim, brass, "late-sign-trim"),
        (word, lit, "late-sign"),
    ] {
        for mesh in batch.finish() {
            let mesh = Mesh::new(Geometry::custom(mesh), look).with_name(name);
            scene.add_mesh_to(body, mesh.with_cast_shadow(false));
        }
    }
    Ok(())
}
