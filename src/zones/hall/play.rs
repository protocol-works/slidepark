//! What there is to play with: things that float, and things to hit. What is worked by hand is in [`toys`] and [`tap`].

use relic::prelude::*;

use super::air::AIR;
use super::clues::Kit;
use super::geo::{Cut, Sheets, facing};
use super::paint::Paint;
use super::{gear, level, lost, tap, tenth, toys};
use crate::interact::Gameplay;
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Item, Mark, Pose3, Trigger};
use crate::interact::things::{self, Stuff};
use crate::interact::viewer;

/// The sign that hangs on two chains: the pin line it swings about, and how far down it hangs.
const SIGN: Vec3 = Vec3::new(-7.5, 3.15, -1.5);
const SIGN_DROP: f32 = 0.78;

/// Loose things. All of them float on the air, but for what is put away dry.
fn items(scene: &mut Scene, stuff: &Stuff) -> Vec<Item> {
    let posed = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, AIR + y, z), Quat::from_rotation_y(yaw))
    };
    let mut list = Vec::new();
    for (x, z, yaw, colour) in [(-2.35, 1.75, 0.6, 0x2c7fb0), (3.4, 2.4, -0.8, 0xe0aa2e)] {
        let home = posed(x, 0.097, z, yaw);
        list.push(things::swim_ring(scene, stuff, colour, home));
    }
    for (x, z, yaw, colour) in [
        (-4.9, 0.5, 2.5, 0xd9772e),
        (4.3, 0.75, -2.6, 0x3b86a8),
        (-9.0, 2.4, 1.2, 0xd9d2bd),
    ] {
        // Upright, with the seat just out of it.
        let home = posed(x, 0.0, z, yaw);
        let mut chair = things::chair(scene, stuff, colour, home);
        chair.nature = chair.nature.with_density(0.5).with_keel().kicked();
        list.push(chair);
    }
    list.push(things::beach_ball(
        scene,
        stuff,
        [0xc4382c, 0x2f6f9a],
        Pose3::new(
            Vec3::new(1.55, AIR + 0.152, 2.75),
            Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.5),
        ),
    ));
    for (x, z, yaw, colour) in [(-3.7, 2.6, 0.5, 0x2c6f9e), (6.6, 0.1, 0.9, 0xd9772e)] {
        let home = posed(x, 0.016, z, yaw);
        list.push(things::kickboard(scene, stuff, colour, home));
    }
    list.push(things::lifebuoy(scene, stuff, posed(5.0, 0.025, 5.75, 0.3)));
    // It floats on its side.
    let mut lying = posed(-1.9, 0.0, 5.6, 0.4);
    lying.rotation *= Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    list.push(things::bottle(scene, lying));
    list.push(things::bucket(scene, stuff, posed(3.35, -0.013, 6.5, 0.6)));
    list.push(things::swim_ring(
        scene,
        stuff,
        0xc4382c,
        posed(12.3, 0.097, 1.9, 0.0),
    ));
    // Over the basin, whose water they were made for, and which holds only their pictures.
    for (x, z, yaw, size) in [
        (6.5, 2.0, 2.1, 1.0),
        (6.95, 2.35, 1.2, 1.0),
        (7.15, 1.75, 2.9, 0.85),
        (10.7, 4.5, -0.4, 1.0),
        (9.75, 4.75, 0.6, 4.2),
    ] {
        let home = posed(x, 0.025 * size, z, yaw);
        list.push(things::duck(scene, stuff, size, home));
    }
    list
}

/// NO RUNNING on two chains, to be thrown at.
fn sign(scene: &mut Scene, paint: &Paint, index: usize) -> (Mark, Vec<Effect>) {
    const FACE: Cut = Cut::new(1468.0, 1408.0, 560.0, 300.0);
    let size = Vec2::new(1.12, 0.6);
    let hang = Pose3::new(SIGN, Quat::from_rotation_y(0.32));
    let drop = Vec3::NEG_Y * SIGN_DROP;
    let mut board = Parts::new();
    board.block(
        Vec3::new(size.x + 0.02, size.y + 0.02, 0.022),
        0.008,
        drop,
        Quat::IDENTITY,
    );
    for s in [-1.0, 1.0] {
        let x = s * 0.46;
        let eye = Vec3::new(x, drop.y + size.y * 0.5 + 0.022, 0.0);
        board.ring(eye, Vec3::Z, 0.016, 0.0035);
        chain(&mut board, eye, Vec3::new(x, 0.02, 0.0));
    }
    let back = board.spawn(scene, paint.steel, "sign-board", hang);
    let mut faces = Sheets::new();
    for out in [Vec3::Z, Vec3::NEG_Z] {
        faces.picture(FACE, drop + out * 0.0125, out, size);
    }
    let mut parts = vec![back];
    for mesh in faces.finish() {
        let mesh = Mesh::new(Geometry::custom(mesh), paint.signs)
            .with_name("sign-face")
            .with_position(hang.position)
            .with_rotation(hang.rotation);
        parts.push(scene.add(mesh));
    }
    let effects = parts
        .iter()
        .map(|node| {
            let swing = EffectKind::Swing {
                node: *node,
                base: hang.rotation,
                axis: hang.rotation * Vec3::X,
                angle: 0.75,
                swings: 6.0,
            };
            Effect::new(Trigger::Struck(index), 6.5, swing)
        })
        .collect();
    let mark = Mark {
        name: "sign",
        centre: SIGN + drop,
        radius: 0.4,
        step: None,
        parts,
    };
    (mark, effects)
}

/// Chain from `a` to `b`: straight links, every other one turned.
pub(super) fn chain(parts: &mut Parts, a: Vec3, b: Vec3) {
    let long = (b - a).length();
    let along = (b - a).normalize_or(Vec3::Y);
    let count = (long / 0.03).round().max(1.0) as i32;
    let side = along.any_orthonormal_vector();
    let link = relic::core::torus_mesh(0.0115, 0.0027, 4, 8);
    for k in 0..count {
        let at = a + along * (long * (k as f32 + 0.5) / count as f32);
        let face = if k % 2 == 0 { side } else { along.cross(side) };
        // A link is longer than it is wide.
        let turn = facing(along, face);
        let stretch = Vec3::new(1.55, 1.0, 1.0);
        parts.add(
            &link,
            Mat4::from_scale_rotation_translation(stretch, turn, at),
        );
    }
}

/// Adds everything there is to play with to `play`.
pub(super) fn add(scene: &mut Scene, kit: &Kit, play: &mut Gameplay) {
    let Kit {
        paint,
        stuff,
        cues,
        tenth,
        ..
    } = kit;
    let mut items = items(scene, stuff);
    items.extend(gear::mats(scene, stuff));
    for part in items
        .iter()
        .filter(|item| item.home.position.x < 5.6)
        .flat_map(|item| &item.parts)
    {
        // The work lamp, whose shadows are the only live ones, hardly reaches these.
        things::unshadowed(scene, *part);
    }
    kit.moorings.moor(scene, &items);
    play.items.extend(items);
    level::waters(play, cues);
    // After the waters, which carry only what floats.
    play.items.push(gear::pail(scene, stuff));

    let (mark, effects) = sign(scene, paint, 0);
    play.marks.push(mark);
    play.effects.extend(effects);
    play.effects.push(Effect::new(
        Trigger::Struck(0),
        0.2,
        EffectKind::Move {
            node: cues.sign,
            from: Vec3::ZERO,
            to: Vec3::X,
        },
    ));
    // The tenth slide itself: hit it and the whole curl swings on its cables.
    let (lip, way) = tenth::lip();
    play.marks.push(Mark {
        name: "tenth slide",
        centre: lip - way * 0.3,
        radius: 0.62,
        step: None,
        parts: tenth.skins.to_vec(),
    });
    play.effects.extend(tenth::struck(scene, tenth, 1));
    // For whoever left the observatory's pair on its desk.
    let shelf = Pose3::new(lost::GOGGLES, Quat::from_rotation_y(std::f32::consts::PI));
    play.goggles = Some(viewer::spawn(scene, shelf));

    let (toy, effects) = toys::switch(scene, stuff, cues, 0);
    play.toys.push(toy);
    play.effects.extend(effects);
    let (toy, effects) = tap::tap(scene, stuff, paint, 1);
    play.toys.push(toy);
    play.effects.extend(effects);
    let (toy, effects) = toys::counter(scene, stuff, paint, 2);
    play.toys.push(toy);
    play.effects.extend(effects);
    let (toy, effects) = gear::whistle(scene, stuff, cues, 3);
    play.toys.push(toy);
    play.effects.extend(effects);
    for (trigger, node) in [
        (Trigger::Toy { toy: 1, state: 1 }, cues.tap),
        (Trigger::Used(2), cues.counted),
    ] {
        let tell = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::X,
        };
        play.effects.push(Effect::new(trigger, 0.4, tell));
    }
}
