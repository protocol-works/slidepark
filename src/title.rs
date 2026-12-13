//! The start moment: the game opens on a slow drift around a logo floating over the
//! telescope, and on Enter the camera glides, in one eased move with no cut and no fade, to
//! the player's eyes while the logo lifts away and dissolves.
//!
//! [`Title`] is a small state machine stepped with an explicit `dt`. The logo is real 3D
//! text (the engine's TrueType outlines, extruded and bevelled) added to the zone's scene
//! after its bake, with a soft lamp of its own; both are gone once the game has started.

use std::path::Path;

use relic::core::load_font_from_path;
use relic::prelude::*;

use crate::interact::spec::TitleSpot;
use crate::zone::Zone;

/// The logo's lettering and the line under it.
const NAME: &str = "SLIDEPARK";
const TAGLINE: &str = "CLOSED FOR THE SEASON";
/// Where the font lives under the assets directory.
const FONT: &str = "shared/fonts/Inter-SemiBold.ttf";
/// Seconds the glide from the title to the player's eyes takes.
pub const GLIDE_SECONDS: f32 = 3.6;
/// Vertical field of view of the title camera, radians.
const TITLE_FOV: f32 = 0.86;
/// Intensity of the logo's lamp.
const LAMP: f32 = 9.0;

/// Where the title is in its life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stage {
    /// Waiting for Enter; `t` seconds shown so far.
    Showing {
        /// Seconds since the title appeared.
        t: f32,
    },
    /// Enter was pressed: gliding to the player.
    Starting {
        /// Seconds since the title appeared (the drift goes on underneath the glide).
        t: f32,
        /// Seconds since Enter.
        since: f32,
    },
    /// Over: the player has control.
    Done,
}

/// The pure part of the title: its stage and the camera that goes with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Title {
    stage: Stage,
    spot: TitleSpot,
}

/// A camera pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// Eye position.
    pub eye: Vec3,
    /// Unit view direction.
    pub dir: Vec3,
    /// Vertical field of view, radians.
    pub fov: f32,
}

/// Smootherstep: zero speed and zero acceleration at both ends.
fn glide(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}

impl Title {
    /// A title at its first moment.
    pub fn new(spot: TitleSpot) -> Self {
        Self {
            stage: Stage::Showing { t: 0.0 },
            spot,
        }
    }

    /// The stage.
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Whether the title is over.
    pub fn done(&self) -> bool {
        self.stage == Stage::Done
    }

    /// Advances by `dt`; `start` is the Enter key or a click.
    pub fn step(&mut self, dt: f32, start: bool) {
        self.stage = match self.stage {
            Stage::Showing { t } if start => Stage::Starting {
                t: t + dt,
                since: 0.0,
            },
            Stage::Showing { t } => Stage::Showing { t: t + dt },
            Stage::Starting { t, since } if since + dt >= GLIDE_SECONDS => {
                let _ = t;
                Stage::Done
            }
            Stage::Starting { t, since } => Stage::Starting {
                t: t + dt,
                since: since + dt,
            },
            Stage::Done => Stage::Done,
        };
    }

    /// Progress of the glide, `0.0` while showing and `1.0` when done.
    pub fn progress(&self) -> f32 {
        match self.stage {
            Stage::Showing { .. } => 0.0,
            Stage::Starting { since, .. } => (since / GLIDE_SECONDS).clamp(0.0, 1.0),
            Stage::Done => 1.0,
        }
    }

    /// How visible the title prompt is: `1.0` while showing, gone early in the glide.
    pub fn prompt_fade(&self) -> f32 {
        1.0 - glide(self.progress() * 3.0)
    }

    /// How far the logo has dissolved: `0.0` whole, `1.0` gone (before the glide ends).
    pub fn dissolve(&self) -> f32 {
        glide(self.progress() / 0.62)
    }

    /// The drifting title camera at `t` seconds: a slow arc in front of the logo.
    fn drift(&self, t: f32) -> Shot {
        let spot = &self.spot;
        let facing = spot.facing.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let side = Vec3::new(-facing.z, 0.0, facing.x);
        let swing = 0.34 * (t * 0.17).sin();
        let out = facing * swing.cos() + side * swing.sin();
        let eye = spot.logo.with_y(spot.eye_height + 0.1 * (t * 0.23).sin()) + out * spot.distance;
        let target = spot.logo - Vec3::Y * 0.3;
        Shot {
            eye,
            dir: (target - eye).normalize_or(-facing),
            fov: TITLE_FOV,
        }
    }

    /// The camera now, given the player's own camera to arrive at.
    pub fn camera(&self, player: Shot) -> Shot {
        match self.stage {
            Stage::Showing { t } => self.drift(t),
            Stage::Starting { t, .. } => {
                let from = self.drift(t);
                let k = glide(self.progress());
                Shot {
                    eye: from.eye.lerp(player.eye, k),
                    dir: from.dir.lerp(player.dir, k).normalize_or(player.dir),
                    fov: from.fov + (player.fov - from.fov) * k,
                }
            }
            Stage::Done => player,
        }
    }
}

/// The logo in the scene.
pub struct Logo {
    /// The lettering meshes with their offsets from the logo's centre.
    parts: Vec<(NodeId, Vec3)>,
    /// Index of its lamp among the scene's point lights.
    lamp: usize,
    spot: TitleSpot,
    rotation: Quat,
}

/// One line of extruded lettering, centred on its own middle.
fn lettering(
    font: &Font,
    text: &str,
    size: f32,
    spacing: f32,
    depth: f32,
    bevel: f32,
) -> (Geometry, Vec3) {
    let options = TextOptions::default()
        .with_size(size)
        .with_letter_spacing(spacing)
        .with_align(TextAlign::Center)
        .with_depth(depth)
        .with_bevel(Bevel::new(bevel, bevel).with_segments(2))
        .with_curve_segments(6);
    let geometry = TextGeometry::new(text, font, &options);
    let centre = geometry
        .local_aabb()
        .map_or(Vec3::ZERO, |b| (b.min + b.max) * 0.5);
    (geometry, centre)
}

impl Logo {
    /// Adds the logo to `zone`'s scene at its title spot. Returns `None`, with a warning,
    /// when the zone has no title spot or the font cannot be read: the game then starts
    /// with the camera move alone.
    pub fn install(zone: &mut Zone) -> Option<Self> {
        let spot = zone.gameplay.title?;
        // The assets directory, found the way `Assets::new` finds it.
        let local = Path::new("assets");
        let assets = if local.is_dir() {
            local.to_path_buf()
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
        };
        let path = assets.join(FONT);
        let font = match load_font_from_path(&path) {
            Ok(font) => font,
            Err(error) => {
                eprintln!("warning: no title logo: {}: {error}", path.display());
                return None;
            }
        };
        let facing = spot.facing.with_y(0.0).normalize_or(Vec3::NEG_Z);
        let rotation = Quat::from_rotation_arc(Vec3::Z, facing);
        // Tarnished brass letters and a paler enamel line under them.
        let brass = StandardMaterial::from_hex(0xd9b060)
            .with_metallic(0.9)
            .with_roughness(0.34)
            .with_rim(0.0);
        let enamel = StandardMaterial::from_hex(0xe9e2d0)
            .with_roughness(0.5)
            .with_rim(0.0);
        let scene = &mut zone.scene;
        let mut parts = Vec::new();
        let lines = [
            (
                NAME,
                0.62,
                0.14,
                0.1,
                0.012,
                brass,
                Vec3::new(0.0, 0.12, 0.0),
            ),
            (
                TAGLINE,
                0.105,
                0.42,
                0.02,
                0.003,
                enamel,
                Vec3::new(0.0, -0.36, 0.0),
            ),
        ];
        for (text, size, spacing, depth, bevel, material, offset) in lines {
            let (geometry, centre) = lettering(&font, text, size, spacing, depth, bevel);
            let local = offset - centre;
            let node = scene.add(
                Mesh::new(geometry, material)
                    .with_name("title-logo")
                    .with_position(spot.logo + rotation * local)
                    .with_rotation(rotation)
                    .with_cast_shadow(false),
            );
            parts.push((node, local));
        }
        let lamp = scene.add_point_light(PointLight::new(
            spot.logo + facing * 2.4 + Vec3::Y * 0.5,
            0xffd6a0,
            LAMP,
            7.0,
        ));
        Some(Self {
            parts,
            lamp,
            spot,
            rotation,
        })
    }

    /// Draws the logo for `title` at game time `time`: bobbing while it waits, lifting away
    /// and dissolving once the game starts, hidden after.
    pub fn write(&self, scene: &mut Scene, title: Option<&Title>, time: f32) {
        let gone = title.is_none_or(|t| t.dissolve() >= 1.0);
        let dissolve = title.map_or(1.0, Title::dissolve);
        let bob = Vec3::Y * (0.045 * (time * 0.9).sin());
        let sway = Quat::from_rotation_y(0.05 * (time * 0.5).sin());
        let lift = Vec3::Y * (2.2 * dissolve * dissolve);
        let rotation = sway * self.rotation;
        let scale = Vec3::splat(1.0 + 0.08 * dissolve);
        for (node, local) in &self.parts {
            scene.set_visible(*node, !gone);
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = self.spot.logo + bob + lift + rotation * (*local * scale);
                transform.rotation = rotation;
                transform.scale = scale;
            }
            if let Some(material) = scene.material_mut(*node) {
                material.opacity = 1.0 - dissolve;
                material.blend_mode = if dissolve > 0.0 {
                    BlendMode::Alpha
                } else {
                    BlendMode::Opaque
                };
            }
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.lamp) {
            light.intensity = if gone { 0.0 } else { LAMP * (1.0 - dissolve) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn spot() -> TitleSpot {
        TitleSpot {
            logo: Vec3::new(0.0, 4.2, 0.0),
            facing: Vec3::new(0.6, 0.0, -0.8),
            distance: 4.0,
            eye_height: 3.0,
        }
    }

    fn player() -> Shot {
        Shot {
            eye: Vec3::new(2.6, 1.62, -3.6),
            dir: Vec3::new(-0.4, 0.0, 0.9).normalize(),
            fov: 1.082,
        }
    }

    #[test]
    fn the_title_waits_for_enter() {
        let mut title = Title::new(spot());
        for _ in 0..600 {
            title.step(DT, false);
        }
        assert!(matches!(title.stage(), Stage::Showing { .. }));
        assert_eq!(title.progress(), 0.0);
        assert_eq!(title.prompt_fade(), 1.0);
        assert_eq!(title.dissolve(), 0.0);
    }

    #[test]
    fn enter_glides_to_the_player_without_a_jump() {
        let mut title = Title::new(spot());
        for _ in 0..90 {
            title.step(DT, false);
        }
        let mut last = title.camera(player());
        title.step(DT, true);
        let mut ticks = 0;
        // The largest move of the eye in one tick: nowhere near a cut.
        let mut worst = 0.0_f32;
        while !title.done() {
            let now = title.camera(player());
            worst = worst.max((now.eye - last.eye).length());
            assert!(
                now.dir.dot(last.dir) > 0.999,
                "the view snapped at tick {ticks}"
            );
            last = now;
            title.step(DT, false);
            ticks += 1;
            assert!(ticks < 600, "the glide never ends");
        }
        assert!(worst < 0.06, "the eye moved {worst} m in one tick");
        // The last frame of the glide is, to the eye, the player's own camera.
        assert!((last.eye - player().eye).length() < 0.002);
        assert!(last.dir.dot(player().dir) > 0.999_99);
        assert!((last.fov - player().fov).abs() < 1e-3);
        assert_eq!(title.camera(player()), player());
        assert!((ticks as f32 * DT - GLIDE_SECONDS).abs() < 0.05);
    }

    #[test]
    fn the_glide_starts_from_rest_relative_to_the_drift() {
        let mut title = Title::new(spot());
        for _ in 0..200 {
            title.step(DT, false);
        }
        let a = title.camera(player()).eye;
        title.step(DT, false);
        let b = title.camera(player()).eye;
        title.step(DT, true);
        let c = title.camera(player()).eye;
        title.step(DT, false);
        let d = title.camera(player()).eye;
        let before = (b - a).length();
        let after = (d - c).length();
        assert!(
            (after - before).abs() < 0.002,
            "speed went from {before} to {after} m/tick"
        );
    }

    #[test]
    fn the_logo_is_gone_and_the_prompt_faded_before_the_glide_ends() {
        let mut title = Title::new(spot());
        title.step(DT, true);
        for _ in 0..((GLIDE_SECONDS * 0.7) / DT) as usize {
            title.step(DT, false);
        }
        assert!(!title.done());
        assert_eq!(title.dissolve(), 1.0);
        assert_eq!(title.prompt_fade(), 0.0);
    }

    #[test]
    fn the_same_inputs_give_the_same_camera() {
        let run = || {
            let mut title = Title::new(spot());
            (0..500)
                .map(|i| {
                    title.step(DT, i == 120);
                    title.camera(player())
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}
