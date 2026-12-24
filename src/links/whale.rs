//! The whale, alive: one animal in the three places where she is seen. She keeps pace with the
//! first slide, she goes by over the beach with two straps round her, and she comes over the palm
//! house at the end. `whale/shape.rs` is her body, `whale/straps.rs` what she wears on the way to
//! Phase Two, `whale/skin.rs` how she swims and what her skin looks like.
//!
//! In her own space she is sixteen metres long and swims along `-Z` with her back to `+Y`. All of
//! her is one mesh in one material; the place she is in gives the water and the light.

pub(crate) mod shape;
pub(crate) mod skin;
pub(crate) mod straps;

use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::zones::whale::body::{self, GROWN};
use shape::{Held, Weave};

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What is not skin has its own range of `u`, by which the shader knows it.
const EYE: f32 = 2.0;
const PLATES: f32 = 4.0;

/// What she is made of in one of the places.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Make<'a> {
    pub weave: Weave,
    /// How her right and her left flipper are held.
    pub held: [Held; 2],
    /// Where straps go round her, as shares of her length.
    pub straps: &'a [f32],
    /// What has settled on her back is left out: nobody sees it.
    pub from_below: bool,
    /// Her left eye and the plates on her left are left out: nobody sees that side.
    pub one_side: bool,
}

/// `mesh` with its texture coordinates changed by `to`.
fn recoded(mut mesh: MeshData, to: impl Fn([f32; 2]) -> [f32; 2]) -> MeshData {
    for v in &mut mesh.vertices {
        v.uv = to(v.uv);
    }
    mesh
}

/// All of her that is drawn. Her right eye is a ball about its own middle, which her shader puts
/// in its place and turns.
pub(crate) fn whole(make: &Make<'_>) -> MeshData {
    let mut all = eyeless(make);
    let mut add = |mesh: &MeshData| {
        all.add(mesh, Mat4::IDENTITY);
    };
    let sides: &[f32] = if make.one_side { &[1.0] } else { &[1.0, -1.0] };
    for side in sides {
        add(&body::lids(*side));
    }
    let mut ball = Parts::new();
    ball.egg(
        Vec3::new(0.070, 0.062, 0.048) * GROWN,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    add(&recoded(ball.mesh(), |[u, v]| [EYE + u, v]));
    for at in make.straps {
        add(&straps::strap(*at, make.straps));
    }
    all.mesh()
}

/// All of her but her eyes, their lids and what she wears.
pub(crate) fn eyeless(make: &Make<'_>) -> Parts {
    let mut all = Parts::new();
    let mut add = |mesh: &MeshData| {
        all.add(mesh, Mat4::IDENTITY);
    };
    let weave = &make.weave;
    add(&shape::hull(weave, make.straps));
    let [right, left] = make.held;
    add(&shape::flipper(weave, right));
    add(&shape::mirrored(&shape::flipper(weave, left)));
    add(&shape::flukes(weave));
    add(&shape::back_fin(weave));
    for (_, knob) in body::knobs() {
        let high = knob.vertices.first().map_or(0.0, |v| v.pos[1]);
        if !make.from_below || high < 0.25 {
            add(&knob);
        }
    }
    for plates in body::baleen() {
        let right = plates.vertices.first().is_some_and(|v| v.pos[0] > 0.0);
        if right || !make.one_side {
            add(&recoded(plates, |[u, v]| [PLATES + 0.25 * u, v]));
        }
    }
    all
}
