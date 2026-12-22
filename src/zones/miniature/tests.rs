//! The room by itself: its rules without its pictures.

use super::*;

fn faces(mesh: &MeshData) -> usize {
    mesh.indices.len() / 3
}

/// The model hangs in the scene twice, so it has to be light.
#[test]
fn the_model_is_light() {
    let track = park::Track::new();
    let mut all = 0;
    let mut count = |name: &str, faces: usize, times: usize| {
        println!("{name:>10} {faces:>7} x {times}");
        all += faces * times;
    };
    for (kind, mesh) in park::build(&track) {
        count(&format!("{kind:?}"), faces(&mesh), 1);
    }
    for (kind, mesh) in movers::tram() {
        count(&format!("tram {kind:?}"), faces(&mesh), 1);
    }
    count("ground", faces(&ground::mesh()), 1);
    count("fallen", faces(&movers::fallen()), 1);
    for kind in [0, 1] {
        let trees = movers::grove(&track, kind).len();
        count("sponge", faces(&movers::sponge(kind)), trees);
    }
    for colour in 0..3 {
        let flowers = movers::meadow(&track, colour).len();
        count(
            "flower",
            faces(&movers::flower(small::Swatch::Red, true)),
            flowers,
        );
    }
    let shell = loft::build();
    for (name, part) in [
        ("boards", shell.boards),
        ("plaster", shell.plaster),
        ("beams", shell.beams),
        ("frame", shell.frame),
        ("slates", shell.slates),
    ] {
        count(name, faces(&part.mesh()), 1);
    }
    println!("{all} triangles");
    assert!(all < 200_000, "{all} triangles");
}
