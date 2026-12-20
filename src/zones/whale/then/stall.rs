//! The stall with the cans, and the lifeguards' reaching pole by the locker, which falls against the
//! gong as the ladder falls against the hooter.

use super::*;
use crate::zones::whale::{ladder, tins};

/// Builds them. The last of `toys` is the ladder, which gets the pole as its part here.
pub(super) fn stall(past: &mut Past<'_>, props: &Props, toys: &mut [Toy]) {
    let stuff = &props.stuff;
    let [body, white, top] = tins::counter();
    past.coat(body, 0xce4230);
    past.thin(white, 0xf3efe3);
    past.coat(top, 0x1e4a70);

    // Beside the locker's doors, leaning on the wall: a long pole with a padded ring at its end.
    let aside = Vec3::X * 0.285;
    let head = Vec3::new(0.0, 3.9, -WALL_Z + 0.10 - ladder::FOOT.z) + aside;
    let on = |k: f32| aside + (head - aside) * k;
    let (mut pole, mut red) = (Parts::new(), Parts::new());
    pole.rod(on(0.0), on(1.0), 0.019, 16);
    for k in 0..7 {
        let k = 0.30 + 0.10 * k as f32;
        red.rod(on(k), on(k + 0.05), 0.0198, 16);
    }
    red.ring(
        head + Vec3::Y * 0.20,
        Vec3::new(0.0, 0.36, 1.0).normalize(),
        0.20,
        0.032,
    );
    for (mesh, look, name) in [
        (pole.mesh(), stuff.paint(0xf3efe3), "then-pole"),
        (red.mesh(), stuff.paint(0xce4230), "then-pole-ring"),
    ] {
        let mesh = Mesh::new(Geometry::custom(mesh), look)
            .with_name(name)
            .with_cast_shadow(false);
        let node = kit::child(past.scene, props.site.ladder.rattles, mesh);
        past.show(node);
        if let Some(toy) = toys.last_mut() {
            toy.parts.push(node);
        }
    }
}
