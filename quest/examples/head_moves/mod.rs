//! Whether anything is missing, or comes a frame late, when the GPU leaves out what lies behind
//! something else: the same frames with and without it, while the head moves as heads do.

use std::path::Path;

use relic::prelude::{Quat, Vec3};
use relic_xr::{XrPose, XrStereoViews};
use slidepark::render::{FrameView, write_png};
use slidepark::vr::VrConfig;
use slidepark::zone::{BuildError, BuildResult};
use slidepark_quest::draw::{Finish, Painter};

use crate::both_eyes::OnePass;

/// By how much a colour may differ, of 255: the order of drawing alone changes the last places.
const SAME: u8 = 8;

/// Two painters of the same scene, one of which leaves out what cannot be seen.
pub struct Moves {
    culled: Painter,
    whole: Painter,
}

impl Moves {
    /// `occlusion`: what the first of them leaves out (see [`Painter::with_occlusion`]).
    pub fn new(finish: Finish, vr: Option<&VrConfig>, occlusion: Option<bool>) -> BuildResult<Self> {
        let painter = |occlusion| {
            let painter = Painter::new(finish)?.with_occlusion(occlusion);
            Ok::<_, BuildError>(match vr {
                Some(cfg) => painter
                    .with_prepass(cfg.depth_prepass)
                    .with_shadow_quality(cfg.shadow_quality)
                    .with_shadow_atlas_size(cfg.shadow_atlas_size),
                None => painter,
            })
        };
        Ok(Self {
            culled: painter(occlusion)?,
            whole: painter(Some(false))?,
        })
    }

    /// Moves the head about from `eyes` and says how the frames of both painters differ; the worst
    /// pair, of the eye that differs more, goes beside `out`, if anything can be seen in it.
    pub fn compare(
        &mut self,
        pass: &OnePass,
        view: &FrameView<'_>,
        eyes: &XrStereoViews,
        out: &Path,
    ) -> BuildResult<String> {
        let (mut frames, mut unlike, mut worst) = (0, 0, (0, String::new()));
        let (mut submitted, mut left_out, mut late) = (0, 0, 0);
        for (name, eyes) in path(eyes) {
            let culled = pass.draw(&mut self.culled, view, &eyes)?;
            if let Some(stats) = (self.culled).read_occlusion(&pass.gpu.device, &pass.gpu.queue) {
                submitted += stats.submitted_draws;
                left_out += stats.culled_draws;
                late += stats.late_disoccluded_draws;
            }
            let (Some(culled), Some(whole)) = (culled, pass.draw(&mut self.whole, view, &eyes)?)
            else {
                return Ok("needs two passes".into());
            };
            frames += 1;
            let (left, right) = (apart(&culled.0, &whole.0), apart(&culled.1, &whole.1));
            let pixels = left + right;
            unlike += u32::from(pixels > 0);
            if pixels > worst.0 {
                worst = (pixels, format!("{name}, {left} left and {right} right"));
                let [w, h] = pass.extent;
                let pair = if left >= right {
                    [("culled", &culled.0), ("whole", &whole.0)]
                } else {
                    [("culled", &culled.1), ("whole", &whole.1)]
                };
                for (kind, eye) in pair {
                    let file = out.with_extension(format!("{kind}.png"));
                    write_png(&file, w, h, eye)?;
                }
            }
        }
        let (mean, submitted) = (left_out / frames.max(1), submitted / frames.max(1));
        Ok(format!(
            "{frames} frames, {unlike} differ, most {} pixels ({}); the GPU left out {mean} of \
             {submitted} draws, {late} came back in the same frame",
            worst.0, worst.1
        ))
    }
}

/// Where the head goes, one entry a frame.
fn path(eyes: &XrStereoViews) -> Vec<(String, XrStereoViews)> {
    let centre = (eyes.left.pose.position + eyes.right.pose.position) / 2.0;
    let facing = eyes.left.pose.orientation;
    let (right, ahead) = (facing * Vec3::X, facing * Vec3::NEG_Z);
    let at = |by: Vec3, turned: f32| {
        let turn = Quat::from_rotation_y(turned.to_radians());
        eyes.transformed_by(XrPose::new(centre - turn * centre + by, turn))
    };
    let mut path = Vec::new();
    let mut add = |name: &str, step: usize, by, turned| {
        path.push((format!("{name} {step}"), at(by, turned)));
    };
    for step in 0..3 {
        add("still", step, Vec3::ZERO, 0.0);
    }
    for step in 1..=5 {
        add("to the side", step, right * 0.06 * step as f32, 0.0);
    }
    add("jump back", 0, right * -0.35, 0.0);
    for step in 1..=5 {
        add("turning", step, Vec3::ZERO, 14.0 * step as f32);
    }
    add("snap turn", 0, Vec3::ZERO, -45.0);
    add("snap turn", 1, Vec3::ZERO, 180.0);
    add("ducking", 0, Vec3::Y * -0.5, 0.0);
    for step in 1..=3 {
        add(
            "leaning in",
            step,
            ahead * 0.2 * step as f32,
            5.0 * step as f32,
        );
    }
    add("a step away", 0, ahead * -1.0, 0.0);
    path
}

/// How many pixels differ visibly.
fn apart(one: &[u8], other: &[u8]) -> usize {
    if one == other {
        return 0;
    }
    let (one, other) = (one.as_chunks::<4>().0, other.as_chunks::<4>().0);
    (one.iter().zip(other))
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > SAME))
        .count()
}
