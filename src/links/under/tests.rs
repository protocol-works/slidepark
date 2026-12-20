//! The rides under the hill, joined to their rooms.

use super::super::tube::TubeStyle;
use crate::bake::BakeQuality;
use crate::world::{LoadOptions, World};
use relic::prelude::*;

/// What is outside a ride's tube, every mesh whose name starts with `outside-`, stays outside it
/// all the way from one room to the next: seen from inside, it would cut the tube in two.
#[test]
fn the_scenery_never_comes_into_the_tube() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    })
    .expect("the park builds");
    let reach = TubeStyle::default().radius + 0.15;
    let (mut rides, mut checked, mut seen) = (0, 0, Vec::new());
    for (index, def) in crate::links::LINKS.iter().enumerate() {
        let link = &world.link(index).expect("it is loaded").link;
        let length = link.rail.length();
        let before = checked;
        for mesh in link.scene.meshes() {
            let name = link.scene.graph().node(mesh.node).map(|n| n.name.clone());
            let Some(name) = name.filter(|name| name.starts_with("outside-")) else {
                continue;
            };
            checked += 1;
            let shape = mesh.geometry.to_mesh_data();
            for s in (0..=(length / 0.5) as u32).map(|i| i as f32 * 0.5) {
                let up = Ray::new(link.rail.position(s) - Vec3::Y * reach, Vec3::Y);
                if let Some(hit) = shape.raycast_sided(&up, true)
                    && hit.distance < 2.0 * reach
                {
                    let off = hit.distance - reach;
                    seen.push(format!(
                        "{}: {name} {off:+.1} m at {s:.1} of {length:.0} m",
                        def.name
                    ));
                }
            }
        }
        rides += usize::from(checked > before);
    }
    assert!(rides >= 1, "no ride has anything outside");
    assert!(seen.is_empty(), "{seen:?}");
}
