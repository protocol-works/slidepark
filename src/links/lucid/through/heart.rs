//! Her heart: as large as a room, two chambers of dark glass with a flame in each, set in gilt like a stone,
//! that hangs from her spine by its great vessels. Somebody sits on a swing beside it and warms their
//! hands.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::her::Her;
use super::shaders::HEART_WGSL;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::sea::COMMON_WGSL;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::deep_sky::looks::unseen;
use crate::zones::guests::Act;
use crate::zones::guests::summer::{Bottom, Casual, Holiday, Outfit, Top};

/// How many times as large as it was drawn it is: four and a half metres high.
const LARGE: f32 = 1.72;
/// The swing: where it hangs beside the heart, as whoever comes down her throat sees it, how high its
/// seat is, and how long its ropes are.
const SWING: Vec3 = Vec3::new(-0.7, -0.45, -3.15);
const ROPES: f32 = 6.2;
/// How high somebody's seat is over their feet.
const SEAT: f32 = 0.46;

const WARMS: [Outfit; 1] = [Outfit::new(Top::Print(0xffe2b8), Bottom::Shorts(0x3a4a78)).socks()];

/// What it is swollen of: two chambers, the one larger than the other, their two porches, and its tip.
const CHAMBERS: [(Vec3, f32); 5] = [
    (Vec3::new(-0.20, -0.12, 0.28), 0.98),
    (Vec3::new(0.18, 0.08, -0.46), 0.78),
    (Vec3::new(-0.10, 0.70, 0.40), 0.50),
    (Vec3::new(0.16, 0.68, -0.36), 0.44),
    (Vec3::new(-0.14, -0.80, 0.12), 0.50),
];

/// Its outside in the direction `turn` round and `v` down from its top, `off` further out: all of
/// [`CHAMBERS`] in one skin, with a groove where they meet.
fn outside(turn: f32, v: f32, off: f32) -> Vec3 {
    const SOFT: f32 = 15.0;
    let a = turn * TAU;
    let (down, level) = ((v * PI).cos(), (v * PI).sin());
    let way = Vec3::new(a.sin() * level, down, a.cos() * level);
    let sum: f32 = (CHAMBERS.iter())
        .filter_map(|(at, wide)| {
            let on = way.dot(*at);
            let root = on * on - at.length_squared() + wide * wide;
            (root > 0.0).then(|| (SOFT * (on + root.sqrt())).exp())
        })
        .sum();
    let out = sum.max(1.0).ln() / SOFT;
    // Bands of muscle wind down to the tip.
    let band = 0.010 * (a * 7.0 + v * 9.0).sin() * level;
    way * (out + band + off)
}

/// The vessels that lie over it: each from where to where, and how thick.
const CORDS: [[f32; 5]; 9] = [
    [0.02, 0.16, 0.10, 0.86, 0.060],
    [0.30, 0.20, 0.17, 0.74, 0.050],
    [0.54, 0.14, 0.60, 0.80, 0.055],
    [0.78, 0.22, 0.90, 0.70, 0.045],
    [0.06, 0.38, 0.22, 0.62, 0.028],
    [0.07, 0.52, 0.93, 0.74, 0.026],
    [0.24, 0.40, 0.38, 0.58, 0.026],
    [0.56, 0.36, 0.46, 0.62, 0.028],
    [0.58, 0.50, 0.72, 0.68, 0.024],
];

pub struct Heart {
    lantern: NodeId,
    cage: Option<Parts>,
    middle: Vec3,
    swing: NodeId,
    hangs: Vec3,
    faces: f32,
    who: Holiday,
    guest: Casual,
}

impl Heart {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        middle: Vec3,
        her: &Her,
    ) -> BuildResult<Self> {
        let mut lantern = Parts::new();
        lantern.sheet(108, 56, |u, v| (outside(u, v, 0.0), [u, v]));
        let mut cords = Parts::new();
        for (k, [turn, v, to, below, thick]) in CORDS.into_iter().enumerate() {
            let way: Vec<Vec3> = (0..=14)
                .map(|j| {
                    let t = j as f32 / 14.0;
                    let sway = 0.022 * (t * 9.0 + k as f32 * 1.7).sin() * (1.0 - t);
                    outside(
                        turn + (to - turn) * t + sway,
                        v + (below - v) * t,
                        -0.2 * thick - 0.8 * thick * t * t,
                    )
                })
                .collect();
            cords.bent(&way, thick, 9);
        }
        let mut cords = cords.mesh();
        for vertex in &mut cords.vertices {
            vertex.uv[0] = 4.0 + vertex.uv[0].fract();
        }
        lantern.add(&cords, Mat4::IDENTITY);
        let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{HEART_WGSL}"))
            .with_double_sided(true);
        let mut mesh = unseen(Geometry::custom(lantern.mesh()), look, "her-heart");
        mesh.transform = Transform::from_translation(middle).with_scale(Vec3::splat(LARGE));
        let lantern = scene.add(mesh);

        let own = |p: Vec3| middle + p * LARGE;
        let mut cage = Parts::new();
        // Set as a stone is: five claws of gilt that keep to its shape, and two rings that hold them.
        for (k, turn) in [0.06, 0.27, 0.44, 0.66, 0.85].into_iter().enumerate() {
            let last = 0.80 + 0.05 * (k % 3) as f32;
            let bar: Vec<Vec3> = (0..=16)
                .map(|j| {
                    let t = j as f32 / 16.0;
                    let v = 0.035 + (last - 0.035) * t;
                    own(outside(turn + 0.07 * t, v, 0.15 - 0.13 * t.powi(6)))
                })
                .collect();
            cage.bent(&bar, 0.034, 8);
            if let Some(end) = bar.last() {
                cage.bead(0.07, *end, Quat::IDENTITY);
            }
        }
        for (v, thick) in [(0.11, 0.036), (0.30, 0.040), (0.66, 0.034)] {
            let ring: Vec<Vec3> = (0..=48)
                .map(|j| own(outside(j as f32 / 48.0, v, 0.15)))
                .collect();
            cage.bent(&ring, thick, 8);
        }
        // Finial drop beneath the tip of the heart cage.
        let tip = own(outside(0.0, 0.99, 0.12));
        cage.bead(0.11, tip, Quat::IDENTITY);
        cage.rod(tip, tip - Vec3::Y * 0.24, 0.032, 8);
        cage.bead(0.065, tip - Vec3::Y * 0.26, Quat::IDENTITY);
        // The great vessels, up to her spine, where they grow fast to it.
        for (k, (along, aside)) in [
            (-0.075, 0.5),
            (-0.022, -0.55),
            (0.030, 0.42),
            (0.085, -0.30),
        ]
        .into_iter()
        .enumerate()
        {
            let foot = own(Vec3::new(along * 7.0, 1.28, aside * 0.55));
            let root = her.skin(her.share(middle.x) + along, 0.0, 0.62);
            let up = root.y - foot.y;
            let way = [
                foot - Vec3::Y * 0.35,
                foot + Vec3::new(along * 9.0, up * 0.30, aside * 1.3),
                foot.lerp(root, 0.62) + Vec3::new(along * 13.0, 0.35, aside * 1.1),
                root + Vec3::new(along * 6.0, -0.35, aside * 0.25),
                root + Vec3::new(along * 26.0, 0.05, 0.0),
            ];
            cage.bent(&way, 0.25 - 0.035 * k as f32, 18);
            for (at, on) in [(foot, Vec3::Y), (foot.lerp(way[1], 0.45), way[1] - foot)] {
                cage.ring(at, on, 0.27 - 0.035 * k as f32, 0.045);
            }
        }

        // The swing, within the round that the ride makes, so that one goes about them both.
        let swing_at = SWING;
        let to = -swing_at.with_y(0.0).normalize_or(Vec3::Z);
        // The way somebody on it looks, at the heart.
        let faces = (-to.x).atan2(-to.z);
        let hangs = middle + swing_at + Vec3::Y * ROPES;
        let mut ropes = Parts::new();
        for side in [-0.27_f32, 0.27] {
            ropes.rod(
                Vec3::new(0.0, 1.6, side),
                Vec3::new(0.0, -ROPES, side),
                0.014,
                8,
            );
            ropes.bead(0.038, Vec3::new(0.0, -ROPES + 0.03, side), Quat::IDENTITY);
            ropes.bead(0.032, Vec3::new(0.0, -ROPES - 0.05, side), Quat::IDENTITY);
            ropes.rod(
                Vec3::new(0.0, -ROPES + 0.05, side),
                Vec3::new(0.0, -ROPES + 0.14, side),
                0.022,
                8,
            );
        }
        ropes.block(
            Vec3::new(0.24, 0.035, 0.66),
            0.012,
            Vec3::Y * (-ROPES - 0.02),
            Quat::IDENTITY,
        );
        let wood = ctx.material(scene, "tram_varnish", 1.0)?;
        let swing = ropes.spawn(
            scene,
            wood,
            "heart-swing",
            Pose3::new(hangs, Quat::from_rotation_y(faces - FRAC_PI_2)),
        );
        let mut guest = Casual::new(
            middle + swing_at - Vec3::Y * SEAT,
            faces,
            crate::zones::guests::Bearing::Seated,
        );
        guest.act(Act::Raise(middle - to * 2.0 - Vec3::Y * 0.1));
        Ok(Self {
            lantern,
            cage: Some(cage),
            middle,
            swing,
            hangs,
            faces,
            who: Holiday::new(scene, &WARMS),
            guest,
        })
    }

    /// Adds its cage and its vessels, in the gilt of her bones.
    pub fn cage(&mut self, scene: &mut Scene, look: ShaderMaterial) -> NodeId {
        let mut mesh = self.cage.take().unwrap_or_default().mesh();
        for vertex in &mut mesh.vertices {
            // None of her ribs.
            vertex.uv[1] = 60.0;
        }
        scene.add(unseen(Geometry::custom(mesh), look, "heart-cage"))
    }

    pub fn show(
        &mut self,
        scene: &mut Scene,
        time: f32,
        dt: f32,
        (beat, swell): (f32, f32),
        there: bool,
    ) {
        scene.set_visible(self.lantern, there);
        if let Some(shader) = scene.shader_mut(self.lantern) {
            shader.uniforms[0] = [beat, swell, time, 0.0];
        }
        if let Some(place) = scene.transform_mut(self.lantern) {
            place.scale = Vec3::splat(LARGE * (0.96 + 0.045 * beat + 0.06 * swell));
        }
        scene.set_visible(self.swing, there);
        let turn = Quat::from_rotation_y(self.faces - FRAC_PI_2)
            * Quat::from_rotation_z(0.055 * (time * 1.2).sin());
        if let Some(place) = scene.transform_mut(self.swing) {
            place.rotation = turn;
        }
        self.guest
            .slide(self.hangs + turn * (Vec3::Y * -ROPES) - Vec3::Y * SEAT);
        self.guest
            .watch(Some(self.middle + Vec3::Y * (0.6 * (time * 0.23).sin())));
        self.guest.step(dt, time * 0.5);
        let guest = self.guest;
        self.who.draw(scene, |_| there.then_some(guest));
    }
}
