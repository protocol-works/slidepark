//! Head-tracked 3D VR loading indicator shown while the background thread builds the park.
//!
//! Replaces a black `end_empty_frame` void with a soft twilight space (`#0c161c`) and a floating
//! antique-brass dial of 16 segments (`1.85 m` ahead at the viewer's initial gaze height/heading)
//! that lights up warmly with lock-free atomic build progress, accompanied by a gently orbiting
//! warm-gold inner spinner so 6-DoF head tracking feels immediately alive at 72/80 Hz.
//!
//! Compatible with `VK_KHR_multiview`, `XR_FB_foveation_vulkan` (`VK_IMAGE_CREATE_SUBSAMPLED_BIT_EXT`),
//! and `XR_FB_space_warp`.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::atomic::{AtomicU32, Ordering};

use relic::prelude::*;
use relic::render::{MultiviewColor, ShadowQuality, SpaceWarpMotionTarget, TargetFormats};
use relic_xr::{Renderer, StereoTarget, XrStereoViews, wgpu};
use slidepark::interact::kit::Parts;

use crate::layers::EyeLayers;
use crate::rig::Head;

/// Number of discrete progress segments around the antique-brass loading dial.
const SEGMENTS: usize = 16;
/// Number of orbiting inner spinner pips.
const SPINNER_PIPS: usize = 3;
/// Distance ahead of the viewer's initial eye position (metres).
const DIAL_DISTANCE: f32 = 1.85;
/// Radius of the progress segment ring (metres).
const DIAL_RADIUS: f32 = 0.16;

/// Lock-free atomic progress shared between the background world-builder thread and the render loop.
#[derive(Debug)]
pub struct LoadProgress {
    done: AtomicU32,
    total: AtomicU32,
}

impl LoadProgress {
    /// Creates a progress counter expecting `total` steps (`>= 1`).
    pub fn new(total: u32) -> Self {
        Self {
            done: AtomicU32::new(0),
            total: AtomicU32::new(total.max(1)),
        }
    }

    /// Updates the total expected step count once `Builder::remaining()` is known.
    pub fn set_total(&self, total: u32) {
        self.total.store(total.max(1), Ordering::Relaxed);
    }

    /// Marks one build step complete.
    pub fn advance(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }

    /// Normalized completion fraction in `0.0..=1.0`.
    pub fn fraction(&self) -> f32 {
        let done = self.done.load(Ordering::Relaxed) as f32;
        let total = self.total.load(Ordering::Relaxed).max(1) as f32;
        (done / total).clamp(0.0, 1.0)
    }
}

/// Self-contained 3D VR loading scene and stereo/multiview renderer.
pub struct LoadingScreen {
    scene: Scene,
    bezel: NodeId,
    segments: [NodeId; SEGMENTS],
    spinner: [NodeId; SPINNER_PIPS],
    anchor: Option<(Vec3, Quat)>,
    phase: f32,
    renderer: Option<Renderer>,
    multiview: Option<EyeLayers>,
}

impl Default for LoadingScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl LoadingScreen {
    /// Builds the lightweight 3D antique-brass loading dial scene.
    pub fn new() -> Self {
        let mut scene = Scene::new().with_background(0x0c161c);
        scene.add_directional_light(
            DirectionalLight::new(Vec3::new(-0.4, -0.7, -0.6), 2.6).with_color_hex(0xfff0d4),
        );
        scene.add_directional_light(
            DirectionalLight::new(Vec3::new(0.5, 0.3, 0.7), 1.1).with_color_hex(0x7aa4c8),
        );

        // Outer antique-brass bezel ring framing the 16 progress ticks.
        let mut bezel_parts = Parts::new();
        bezel_parts
            .ring(Vec3::ZERO, Vec3::Z, DIAL_RADIUS + 0.032, 0.0055)
            .ring(Vec3::ZERO, Vec3::Z, DIAL_RADIUS - 0.032, 0.0040);
        let brass = StandardMaterial::from_hex(0x9a7d44)
            .with_roughness(0.34)
            .with_metallic(0.88);
        let bezel = scene.add(
            Mesh::new(Geometry::custom(bezel_parts.mesh()), brass)
                .with_name("vr-loading-bezel")
                .with_cast_shadow(false),
        );

        // 16 radial brass/amber segment bars arranged clockwise from 12 o'clock.
        let segments = std::array::from_fn(|i| {
            let mut seg = Parts::new();
            seg.cuboid(Vec3::new(0.014, 0.036, 0.008), Vec3::ZERO, Quat::IDENTITY);
            let mat = StandardMaterial::from_hex(0x3a3228)
                .with_roughness(0.48)
                .with_metallic(0.55);
            scene.add(
                Mesh::new(Geometry::custom(seg.mesh()), mat)
                    .with_name(format!("vr-loading-seg-{i}"))
                    .with_cast_shadow(false),
            )
        });

        // 3 warm-gold orbiting inner spinner pips so motion is visible between build steps.
        let spinner = std::array::from_fn(|i| {
            let mut pip = Parts::new();
            let r = 0.010 - i as f32 * 0.0022;
            pip.rod(Vec3::Z * -0.004, Vec3::Z * 0.004, r.max(0.004), 10);
            let brightness = 4.2 - i as f32 * 1.2;
            let mat = StandardMaterial::emissive_hex(0xffd27d, brightness);
            scene.add(
                Mesh::new(Geometry::custom(pip.mesh()), mat)
                    .with_name(format!("vr-loading-pip-{i}"))
                    .with_cast_shadow(false),
            )
        });

        Self {
            scene,
            bezel,
            segments,
            spinner,
            anchor: None,
            phase: 0.0,
            renderer: None,
            multiview: None,
        }
    }

    /// Advances spinner animation and updates segment emissive glow for `fraction` (`0.0..=1.0`).
    pub fn step(&mut self, dt: f32, views: &XrStereoViews, fraction: f32) {
        self.phase = (self.phase + dt.clamp(0.0, 0.1) * 2.6) % TAU;

        let (center, rot) = *self.anchor.get_or_insert_with(|| {
            let head = Head::between(views);
            let eye = (views.left.pose.position + views.right.pose.position) * 0.5;
            let rot = Quat::from_rotation_y(head.yaw);
            let forward = rot * Vec3::NEG_Z;
            (eye + forward * DIAL_DISTANCE, rot)
        });

        if let Some(t) = self.scene.transform_mut(self.bezel) {
            t.position = center;
            t.rotation = rot;
        }

        let lit_exact = fraction.clamp(0.0, 1.0) * SEGMENTS as f32;
        for (i, &node) in self.segments.iter().enumerate() {
            // Clockwise starting at 12 o'clock (+Y).
            let angle = FRAC_PI_2 - (i as f32 / SEGMENTS as f32) * TAU;
            let local_pos = Vec3::new(angle.cos() * DIAL_RADIUS, angle.sin() * DIAL_RADIUS, 0.0);
            let local_rot = Quat::from_rotation_z(angle - FRAC_PI_2);
            if let Some(t) = self.scene.transform_mut(node) {
                t.position = center + rot * local_pos;
                t.rotation = (rot * local_rot).normalize();
            }
            let fill = (lit_exact - i as f32).clamp(0.0, 1.0);
            if let Some(m) = self.scene.material_mut(node) {
                if fill > 0.01 {
                    m.color = [1.0, 0.80, 0.42];
                    m.emissive = 0.6 + 3.8 * fill;
                } else {
                    m.color = [0.24, 0.20, 0.16];
                    m.emissive = 0.0;
                }
            }
        }

        let inner_r = DIAL_RADIUS - 0.062;
        for (i, &node) in self.spinner.iter().enumerate() {
            let angle = FRAC_PI_2 - self.phase + i as f32 * 0.42;
            let local_pos = Vec3::new(angle.cos() * inner_r, angle.sin() * inner_r, 0.004);
            if let Some(t) = self.scene.transform_mut(node) {
                t.position = center + rot * local_pos;
                t.rotation = rot;
            }
        }
    }

    /// Encodes the loading scene in a single `VK_KHR_multiview` pass (required for foveated
    /// `D2Array` swapchains).
    #[expect(
        clippy::too_many_arguments,
        reason = "matches Painter::draw_multiview signature for direct OpenXR closure wiring"
    )]
    pub fn draw_multiview(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        color: MultiviewColor<'_>,
        extent: [u32; 2],
        formats: TargetFormats,
        views: &XrStereoViews,
    ) {
        let layers =
            (self.multiview).get_or_insert_with(|| EyeLayers::new(device, extent, formats, false));
        layers.ensure(device, extent, formats);
        let target = layers.target(color);
        let renderer = self
            .renderer
            .get_or_insert_with(|| new_renderer(device, formats));
        renderer.set_direct_exposure(1.0);
        renderer.encode_stereo_multiview_into(device, queue, encoder, &self.scene, views, target);
    }

    /// Encodes SpaceWarp motion vectors for the loading scene when AppSW is active.
    pub fn draw_space_warp(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        views: &XrStereoViews,
        target: SpaceWarpMotionTarget<'_>,
    ) {
        if let Some(renderer) = &mut self.renderer {
            renderer.encode_space_warp_motion_into(device, queue, encoder, views, target);
        }
    }

    /// Fallback 2-pass stereo draw for non-array swapchains (`msaa > 1`).
    pub fn draw_stereo(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        views: &XrStereoViews,
        targets: StereoTarget<'_>,
    ) {
        let formats = targets.formats();
        let renderer = self
            .renderer
            .get_or_insert_with(|| new_renderer(device, formats));
        renderer.set_direct_exposure(1.0);
        renderer.encode_stereo_into(device, queue, encoder, &self.scene, views, targets);
    }
}

/// The dial has a scene of its own and never shows the park, so this renderer does without the film
/// ([`slidepark::film::Stock`]) and is ready the sooner.
fn new_renderer(device: &wgpu::Device, formats: TargetFormats) -> Renderer {
    let mut r = Renderer::new(device, formats);
    r.set_depth_prepass(false);
    r.set_shadow_quality(ShadowQuality::Low);
    r.set_shadow_atlas_size(1024);
    r.set_water_scene_capture(false);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_progress_tracks_fraction_cleanly() {
        let p = LoadProgress::new(4);
        assert_eq!(p.fraction(), 0.0);
        p.advance();
        p.advance();
        assert!((p.fraction() - 0.5).abs() < 1e-5);
        for _ in 0..5 {
            p.advance();
        }
        assert_eq!(p.fraction(), 1.0);
    }
}
