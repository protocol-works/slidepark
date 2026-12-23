//! Her heart: a lantern of ribbed glass as large as a room, in an iron cage, that hangs from her spine by
//! its great vessels. Somebody sits on a swing beside it and warms their hands.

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

/// How many times as large as it was drawn it is: its cage is five and a half metres high.
const LARGE: f32 = 1.72;
/// The swing: how far behind the heart it hangs, how high its seat is, and how long its ropes are.
const SWING: Vec3 = Vec3::new(7.0, -0.55, 0.0);
const ROPES: f32 = 6.2;
/// How high somebody's seat is over their feet.
const SEAT: f32 = 0.46;

const WARMS: [Outfit; 1] = [Outfit::new(Top::Print(0xffe2b8), Bottom::Shorts(0x3a4a78)).socks()];

/// Two chambers that lean on each other, fluted like a pumpkin.
fn lobe(turn: f32, v: f32, reach: f32) -> Vec3 {
    let a = turn * TAU;
    let flute = 1.0 + 0.055 * (a * 9.0).cos().abs();
    let y = (v * PI).cos();
    let r =
        (v * PI).sin().max(0.0).powf(0.82) * reach * flute * (1.0 - 0.26 * (0.5 - 0.5 * y).powi(2));
    Vec3::new(a.sin() * r, y * reach * 1.22, a.cos() * r)
}

pub struct Heart {
    lantern: NodeId,
    cage: Option<Parts>,
    middle: Vec3,
    swing: NodeId,
    hangs: Vec3,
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
        for (off, reach) in [
            (Vec3::new(-0.24, 0.05, 0.3), 0.98),
            (Vec3::new(0.22, 0.12, -0.42), 0.80),
        ] {
            lantern.sheet(108, 40, |u, v| (off + lobe(u, v, reach), [u, v]));
        }
        let look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{HEART_WGSL}"))
            .with_double_sided(true);
        let mut mesh = unseen(Geometry::custom(lantern.mesh()), look, "her-heart");
        mesh.transform = Transform::from_translation(middle).with_scale(Vec3::splat(LARGE));
        let lantern = scene.add(mesh);

        let own = |p: Vec3| middle + p * LARGE;
        let mut cage = Parts::new();
        for k in 0..12 {
            let turn = (k as f32 + 0.5) / 12.0;
            let bar: Vec<Vec3> = (0..=12)
                .map(|j| own(lobe(turn, 0.03 + 0.94 * j as f32 / 12.0, 1.36)))
                .collect();
            cage.bent(&bar, 0.036, 8);
        }
        for (y, r) in [
            (1.62, 0.20),
            (0.72, 1.24),
            (0.0, 1.39),
            (-0.82, 1.07),
            (-1.52, 0.18),
        ] {
            cage.ring(own(Vec3::Y * y), Vec3::Y, r * LARGE, 0.045);
        }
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

        // The swing, about where its ropes are made fast.
        let hangs = middle + SWING + Vec3::Y * ROPES;
        let mut ropes = Parts::new();
        for side in [-0.27_f32, 0.27] {
            ropes.rod(
                Vec3::new(0.0, 1.6, side),
                Vec3::new(0.0, -ROPES, side),
                0.014,
                8,
            );
            ropes.bead(0.035, Vec3::new(0.0, -ROPES + 0.03, side), Quat::IDENTITY);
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
            Pose3::new(hangs, Quat::IDENTITY),
        );
        // It looks along `-X`, at the heart.
        let mut guest = Casual::new(
            middle + SWING - Vec3::Y * SEAT,
            FRAC_PI_2,
            crate::zones::guests::Bearing::Seated,
        );
        guest.act(Act::Raise(middle + Vec3::new(4.0, -0.2, 0.0)));
        Ok(Self {
            lantern,
            cage: Some(cage),
            middle,
            swing,
            hangs,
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
        let turn = Quat::from_rotation_z(0.055 * (time * 1.2).sin());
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
