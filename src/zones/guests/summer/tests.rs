//! Tests of the guests of 1988.

use super::*;

const DT: f32 = 1.0 / 60.0;

fn wait(guest: &mut Casual, seconds: f32) {
    for k in 0..(seconds / DT) as u32 {
        guest.step(DT, k as f32 * DT * 2.0);
    }
}

#[test]
fn somebody_who_is_sent_gets_there_and_never_jumps() {
    let mut guest = Casual::new(Vec3::ZERO, 0.4, Bearing::Standing);
    let to = Vec3::new(3.0, 0.4, -4.0);
    guest.go(to, 1.1, 2.0);
    let mut last = guest.pose();
    for _ in 0..1_200 {
        guest.step(DT, 0.0);
        let now = guest.pose();
        for i in 0..2 {
            for (a, b) in [
                (now.feet[i].0, last.feet[i].0),
                (now.thighs[i].0, last.thighs[i].0),
                (now.shins[i].0, last.shins[i].0),
                (now.arms[i].fore.0, last.arms[i].fore.0),
            ] {
                assert!(a.distance(b) < 0.09, "{a} was {b} a frame ago");
            }
        }
        last = now;
    }
    assert!(guest.there());
    assert!(guest.manner.feet().distance(to) < 0.02);
    assert!(arc(guest.facing() - 2.0).abs() < 0.05);
}

#[test]
fn legs_are_as_long_as_their_trousers() {
    for bearing in [Bearing::Standing, Bearing::Seated] {
        let mut guest = Casual::new(Vec3::ZERO, 0.0, bearing);
        wait(&mut guest, 1.0);
        let pose = guest.pose();
        for i in 0..2 {
            let thigh = pose.thighs[i].0.distance(pose.shins[i].0);
            assert!((thigh - LEG.0).abs() < 0.01, "{bearing:?}: {thigh}");
            let shin = pose.shins[i];
            let ankle = shin.0 + shin.1 * Vec3::NEG_Y * LEG.1;
            let foot = pose.feet[i].0;
            assert!(ankle.distance(foot) < 0.12, "{bearing:?}: {ankle} {foot}");
            assert!(foot.y.abs() < 1e-3, "they stand on the floor");
        }
    }
}

#[test]
fn whoever_spins_on_their_head_has_room_for_one_and_comes_back() {
    let mut guest = Casual::new(Vec3::new(1.0, 0.0, 2.0), 0.7, Bearing::Standing);
    guest.topple(true);
    wait(&mut guest, 4.0);
    let pose = guest.pose();
    let collar = pose.body.0 + pose.body.1 * Vec3::Y * 1.478;
    assert!((0.15..0.35).contains(&collar.y), "{collar}");
    assert!(pose.feet[0].0.y > 1.2, "the feet are up");
    guest.topple(false);
    wait(&mut guest, 3.0);
    assert!(guest.toppled() == 0.0);
    assert!(guest.pose().feet[0].0.y.abs() < 1e-3);
}

/// The gloves of the lifeguard are joined to him, whatever he does with them: he has sleeves down to them, and each half
/// of one begins where the last ends.
#[test]
fn the_lifeguard_has_arms_to_his_gloves() {
    let who = 1;
    let outfit = aboard::OUTFITS[who];
    assert!(outfit.gloves.is_some() && outfit.sleeves.is_some());
    let (upper, fore) = super::super::ARM;
    let ahead = Vec3::new(0.3, 1.9, -0.8);
    for bearing in [Bearing::Seated, Bearing::Standing] {
        let mut guest = aboard::like(Casual::new(Vec3::ZERO, 0.6, bearing), who);
        for act in [Act::Raise(ahead), Act::Hang, Act::Want(ahead), Act::Wave, Act::Hang, Act::Raise(Vec3::Y * 4.0)] {
            guest.act(act);
            for tick in 0..150 {
                guest.step(DT, 0.0);
                let pose = guest.pose();
                for arm in pose.arms {
                    let end = |(at, turn): (Vec3, Quat), long: f32| at + turn * Vec3::NEG_Y * long * pose.size;
                    let (elbow, palm) = (end(arm.upper, upper), end(arm.fore, fore));
                    assert!(elbow.distance(arm.fore.0) < 0.02, "{act:?} {tick}: the elbow is open");
                    assert!(palm.distance(arm.palm) < 0.02, "{act:?} {tick}: the glove is off");
                }
            }
        }
    }
}

/// Nobody's ice cream floats, and nobody's glove hangs beside a short sleeve.
#[test]
fn what_is_held_has_a_hand_and_every_hand_an_arm() {
    for (who, outfit) in aboard::OUTFITS.iter().enumerate() {
        let long = outfit.sleeves.is_some() || matches!(outfit.top, Top::Blouson { .. } | Top::Uniform(_));
        let hands = outfit.gloves.is_some() || matches!(outfit.top, Top::Uniform(_));
        let in_hand = matches!(outfit.holds, Some((Held::Cone | Held::Ball | Held::Radio, _)));
        assert!(!in_hand || hands, "{who} holds something with no hand");
        assert_eq!(long, hands, "{who} has gloves without sleeves, or sleeves with nothing at their end");
    }
}

fn shown(scene: &Scene, node: NodeId) -> bool {
    scene
        .graph()
        .node(node)
        .is_some_and(|node| node.transform.visible)
}

#[test]
fn a_whole_queue_is_drawn_with_one_mesh_for_each_piece_of_clothing() {
    let cast = [
        Outfit::new(
            Top::Blouson {
                cloth: 0xf2b8c4,
                trim: 0x9fd8c8,
            },
            Bottom::Trousers(0x4a6a92),
        ),
        Outfit::new(Top::Dress(0xffffff), Bottom::Nothing),
        Outfit::new(Top::Print(0xffffff), Bottom::Shorts(0xffee33)).socks(),
    ];
    let mut scene = Scene::new();
    let all = Holiday::new(&mut scene, &cast);
    let nodes: Vec<_> = all.nodes().collect();
    assert!(nodes.iter().all(|node| !shown(&scene, *node)));
    let guest = Casual::new(Vec3::ZERO, 0.0, Bearing::Standing);
    all.draw(&mut scene, |who| (who < 2).then_some(guest));
    let seen = (nodes.iter()).filter(|node| shown(&scene, **node)).count();
    assert!((10..=16).contains(&seen), "{seen} meshes for two");
    let mut triangles = 0;
    for node in &nodes {
        if let Some(mesh) = scene.instanced_mesh_mut(*node) {
            triangles += mesh.geometry().to_mesh_data().indices.len() / 3;
        }
    }
    assert!(triangles < 60_000, "{triangles} triangles of clothes");
}

/// Whoever points has a finger out, and no open hand beside it: one mesh takes the place of the other.
#[test]
fn whoever_points_does_it_with_a_finger() {
    let gloves = Outfit::new(
        Top::Blouson { cloth: 0xf2b8c4, trim: 0x9fd8c8 },
        Bottom::Trousers(0x4a6a92),
    )
    .gloves(0xffffff);
    let staff = Outfit::new(Top::Uniform(0x2a3350), Bottom::Trousers(0x2a3350));
    for wears in [gloves, staff] {
        let mut scene = Scene::new();
        let all = Holiday::new(&mut scene, &[wears]);
        let nodes: Vec<_> = all.nodes().collect();
        let mut drawn = |act: Act| {
            let mut guest = Casual::new(Vec3::ZERO, 0.0, Bearing::Standing);
            guest.act(act);
            wait(&mut guest, 1.0);
            all.draw(&mut scene, |_| Some(guest));
            nodes.iter().map(|node| shown(&scene, *node)).collect::<Vec<_>>()
        };
        let (hangs, points) = (drawn(Act::Hang), drawn(Act::Point(Vec3::new(0.0, 1.5, -6.0))));
        let count = |all: &[bool]| all.iter().filter(|one| **one).count();
        assert_eq!(count(&hangs), count(&points), "{wears:?}");
        let other = hangs.iter().zip(&points).filter(|(a, b)| a != b).count();
        assert_eq!(other, 2, "{wears:?}");
    }
}

/// Writes portraits of the clothes from a metre and a half to `out/studio`: standing, seated and
/// with an arm raised, one of each cloth. `cargo test studio -- --ignored`
#[test]
#[ignore = "writes pictures"]
fn studio() {
    use crate::quality::{QualityPreset, Rendering, TemporalAa};
    use crate::render::{FrameView, Headless, write_png};
    let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
    let mut headless = Headless::new(1600, 900, rendering).expect("a GPU");
    let who = [13_usize, 3, 4, 11, 9, 10];
    let cast = who.map(|who| aboard::OUTFITS[who]);
    for (name, bearing, act) in [
        ("standing", Bearing::Standing, Act::Hang),
        ("seated", Bearing::Seated, Act::Rest),
        (
            "raised",
            Bearing::Seated,
            Act::Point(Vec3::new(0.3, 3.4, -0.6)),
        ),
    ] {
        let mut scene = Scene::new();
        let floor = Mesh::new(
            Geometry::Box(Vec3::new(20.0, 0.1, 20.0)),
            StandardMaterial::from_hex(0x6a625a).with_roughness(0.9),
        );
        scene.add(floor.with_position(Vec3::NEG_Y * 0.05));
        scene.directional_light =
            DirectionalLight::new(Vec3::new(-0.75, 0.62, -0.62), 2.6).with_color_hex(0xffe2b8);
        scene.hemisphere_light = Some(HemisphereLight::new(0xb8c4d8, 0x6a5a4c, 0.75));
        let all = Holiday::new(&mut scene, &cast);
        let mut guests: Vec<Casual> = (0..cast.len())
            .map(|k| {
                let x = (k as f32 - 2.5) * 0.78;
                let guest = Casual::new(Vec3::X * x, -0.45, bearing);
                let mut guest = aboard::like(guest, who[k]);
                guest.act(match act {
                    Act::Point(at) => Act::Point(at + Vec3::X * x),
                    act => act,
                });
                guest
            })
            .collect();
        for guest in &mut guests {
            wait(guest, 3.0);
        }
        all.draw(&mut scene, |who| guests.get(who).copied());
        let high = if bearing == Bearing::Standing {
            1.0
        } else {
            0.78
        };
        // From a metre and a half, and four of them from as far as an arm reaches.
        let far = [("a", -1.4_f32), ("b", 0.0), ("c", 1.45)].map(|(part, x)| (part, x, -1.55));
        let near = [("d", -1.95_f32), ("e", -1.17), ("f", -0.39), ("g", 1.17)].map(|(part, x)| (part, x, -0.95));
        for (part, x, back) in far.into_iter().chain(near) {
            let eye = Vec3::new(x, high + 0.42 + 0.2 * f32::from(back > -1.0), back);
            let camera = Camera::perspective(
                eye,
                Vec3::new(x, high - 0.06, 0.0),
                Vec3::Y,
                62.0_f32.to_radians(),
                16.0 / 9.0,
                0.05,
                50.0,
            );
            let view = FrameView {
                scene: &scene,
                camera,
                post: crate::look::base(),
                slot: 0,
                next: None,
                cut: 0,
            };
            let picture = headless.capture(&view).expect("drawn");
            let path = std::path::PathBuf::from(format!("out/studio/{name}-{part}.png"));
            write_png(&path, 1600, 900, &picture).expect("written");
        }
    }
}
