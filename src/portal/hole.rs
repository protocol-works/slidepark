//! An opening of a room through which one sees the ride that begins in it, and goes in: no picture of the
//! ride, but the ride's own scene, filmed from where the eye is ([`crate::zone::Gate::Open`]).
//!
//! A room hangs a [`Hole`] where its [`Gap`] is, keeps a clone of it for its `animate` and says there what
//! is to be seen of the ride with [`Hole::set`]. The game does the rest (`game/open.rs`): it lends the ride's
//! scene to the film, moves it on to its first moment, and takes it back. No second copy of it is made in
//! main memory, and nothing is filmed while the opening is shut, behind the player or out of the picture.
//!
//! Where the ride is not loaded (`--zone`) the opening is a soft dark.

use std::sync::Arc;

use relic::core::{Camera, RefreshPolicy, RenderTarget, RenderTargetId, ShaderMaterial};
use relic::prelude::*;

use crate::links::join::Placement;
use crate::shared::Shared;
use crate::zone::{Gap, blank_scene};

/// Picture elements of the film: as many as the player's own picture has, so that nothing gets sharper or
/// softer when the scenes are exchanged.
const FILM: (u32, u32) = (1920, 1080);
/// The film while nothing is filmed.
const NO_FILM: (u32, u32) = (16, 9);
/// How much more than the player's own view is filmed: as much as a picture of 2.2 to 1 shows.
const SPARE: f32 = 1.24;
/// Half the angle that is filmed for a headset, which sees more than the player's camera does.
const HEADSET: f32 = 1.05;
/// How near and how far the film sees at most, as the player does.
const DEPTH: (f32, f32) = (0.05, 900.0);

const PANE_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let off = in.uv * 2.0 - 1.0;
    if (dot(off, off) > 1.0) { discard; }
    let film = mat4x4<f32>(model.custom[0], model.custom[1], model.custom[2], model.custom[3]);
    let at = film * vec4<f32>(in.world_pos, 1.0);
    let uv = at.xy / max(at.w, 1e-4) * vec2<f32>(0.5, -0.5) + 0.5;
    let seen = textureSampleLevel(tex0, tex_sampler, clamp(uv, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0);
    // Without a ride it is a hollow in which one sees nothing yet.
    let dark = vec3<f32>(0.0045, 0.0050, 0.0080) * (1.0 - 0.6 * dot(off, off));
    return vec4<f32>(mix(dark, seen.rgb, model.custom[4].x), 1.0);
}
";

/// What there is to be seen in an opening.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shows {
    /// Nothing, not even the dark: it is shut, or not there yet. Costs nothing.
    #[default]
    Nothing,
    /// Nothing yet, but soon: the ride is filmed now and then already, so that everything it needs is on the
    /// GPU by the time it is seen, and stays there. Say so a few seconds before.
    Soon,
    /// The ride, so far lit: `0.0` is the soft dark, `1.0` all of it.
    Ride(f32),
}

/// Whoever looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looker {
    /// Where their eye is, in the room.
    pub at: Vec3,
    /// How the head is turned: it looks along `-Z`.
    pub turn: Quat,
    /// Their vertical field of view, radians.
    pub fov: f32,
}

/// An opening that shows a ride.
#[derive(Clone, Debug)]
pub struct Hole {
    pane: NodeId,
    film: RenderTargetId,
    gap: Gap,
    /// Which of the zone's ways out goes through it.
    pub exit: usize,
    shows: Shared<Shows>,
}

impl Hole {
    /// Hangs it in `gap`, the way out `exit` of the zone. It shows [`Shows::Nothing`] until [`Self::set`].
    pub fn hang(scene: &mut Scene, gap: Gap, exit: usize) -> Self {
        let still = Camera::perspective(Vec3::Y, Vec3::ZERO, Vec3::X, 1.0, 1.0, DEPTH.0, DEPTH.1);
        let film = scene.add_render_target(
            RenderTarget::new(NO_FILM.0, NO_FILM.1, still)
                .with_scene(blank_scene(0x000000))
                .with_refresh(RefreshPolicy::Once),
        );
        let glass = ShaderMaterial::from_fragment(PANE_WGSL).with_texture(0, film.texture());
        // The plane faces its own Y.
        let stands = Quat::from_mat3(&relic::glam::Mat3::from_cols(
            gap.through.cross(Vec3::Y),
            -gap.through,
            Vec3::NEG_Y,
        ));
        let wide = gap.radius * 2.0;
        let pane = scene.add(
            Mesh::from_shader(PlaneGeometry::new(wide, wide), glass)
                .with_name("hole")
                .with_position(gap.middle)
                .with_rotation(stands)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
        scene.set_visible(pane, false);
        Self {
            pane,
            film,
            gap,
            exit,
            shows: Shared::default(),
        }
    }

    /// Says what there is to be seen in it from now on. For the zone's `animate`.
    pub fn set(&self, shows: Shows) {
        self.shows.replace(shows);
    }

    /// What the zone wants to be seen in it.
    pub fn shows(&self) -> Shows {
        *self.shows.borrow()
    }

    /// The angle to its rim, from `eye`, and the way to its middle.
    fn spread(&self, eye: Vec3) -> (Vec3, f32) {
        let Gap {
            middle,
            through,
            radius,
            ..
        } = self.gap;
        let to = (middle - eye).normalize_or(through);
        let across = through.cross(Vec3::Y);
        let half = (0..12)
            .map(|k| Vec2::from_angle(k as f32 / 12.0 * std::f32::consts::TAU) * radius)
            .map(|p| middle + across * p.x + Vec3::Y * p.y - eye)
            .map(|rim| rim.normalize_or(to).angle_between(to))
            .fold(0.0_f32, f32::max);
        (to, half)
    }

    /// Whether `looker` stands before it and has it in the picture.
    pub fn in_view(&self, looker: &Looker) -> bool {
        // From the middle of a wide picture to its corner.
        const CORNER: f32 = 1.05;
        let (to, half) = self.spread(looker.at);
        let ahead = looker.turn * Vec3::NEG_Z;
        (looker.at - self.gap.middle).dot(self.gap.through) < 0.0
            && ahead.angle_between(to) < half + CORNER
    }

    /// The camera in the ride's scene, which `place` carries into this room. From afar it looks through the opening
    /// as through a window: straight on, with just the opening in its picture, from whatever side the eye sees it.
    /// Once that would be more than what `looker` sees it is their own view. Either way it sees nothing of the ride
    /// that is on this side of the opening. (The engine's clip plane would do that too, but takes some of
    /// what is far away along with it.)
    fn camera(&self, looker: &Looker, place: &Placement) -> Camera {
        // A little beyond the rim.
        const RIM: f32 = 1.02;
        let Gap {
            middle,
            through,
            radius,
            ..
        } = self.gap;
        let home = place.inverse();
        let there = home.point(looker.at);
        let aspect = FILM.0 as f32 / FILM.1 as f32;
        let wide = if cfg!(feature = "streaming") {
            HEADSET.tan()
        } else {
            (looker.fov * 0.5).tan() * SPARE
        };
        let to = middle - looker.at;
        let off = to.dot(through).max(1e-3);
        let half = radius * RIM / off;
        if half < wide {
            let right = through.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = right.cross(through);
            let (x, y) = (to.dot(right) / off, to.dot(up) / off);
            let fov = XrFov {
                angle_left: (x - half * aspect).atan(),
                angle_right: (x + half * aspect).atan(),
                angle_up: (y + half).atan(),
                angle_down: (y - half).atan(),
            };
            let ahead = there + home.direction(through);
            let near = off.max(DEPTH.0);
            return Camera::asymmetric_perspective(there, ahead, home.direction(up), fov, near, DEPTH.1)
                .with_aspect(aspect);
        }
        // How far ahead of them the nearest is that they see of the opening's plane.
        let most = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .map(|(x, y)| looker.turn * Vec3::new(x * wide * aspect, y * wide, -1.0))
            .map(|ray| ray.dot(through))
            .into_iter()
            .fold(1.0, f32::max);
        Camera::perspective(
            there,
            there + home.direction(looker.turn * Vec3::NEG_Z),
            home.direction(looker.turn * Vec3::Y),
            wide.atan() * 2.0,
            aspect,
            (off / most).max(DEPTH.0),
            DEPTH.1,
        )
    }

    /// Exchanges the scene behind it, an empty one, and `ride`; and once more, back again. Whether it did:
    /// it can not while somebody else holds on to what is behind it.
    #[must_use]
    pub fn trade(&self, scene: &mut Scene, ride: &mut Scene) -> bool {
        let Some(film) = scene.render_target_mut(self.film) else {
            return false;
        };
        let Some(held) = film.scene.take() else {
            return false;
        };
        match Arc::try_unwrap(held) {
            Ok(mut held) => {
                std::mem::swap(&mut held, ride);
                film.scene = Some(Arc::new(held));
                true
            }
            Err(held) => {
                film.scene = Some(held);
                false
            }
        }
    }

    /// The scene behind it: the ride's own while that is lent to it.
    pub fn behind<'a>(&self, scene: &'a Scene) -> Option<&'a Scene> {
        scene.render_target(self.film)?.scene.as_deref()
    }

    /// Lets the picture show `shows`, with the ride's scene that is behind it now, as `looker` sees it: `film`
    /// is them and what carries the ride into this room, or `None` if there is no ride to be filmed.
    pub fn draw(&self, scene: &mut Scene, shows: Shows, film: Option<(Looker, Placement)>) {
        let light = match shows {
            Shows::Ride(light) if film.is_some() => light.clamp(0.0, 1.0),
            _ => 0.0,
        };
        let there = matches!(shows, Shows::Ride(_));
        if scene.graph().world_visible(self.pane) != there {
            scene.set_visible(self.pane, there);
        }
        let camera = film.map(|(looker, place)| (self.camera(&looker, &place), place));
        if let Some(target) = scene.render_target_mut(self.film) {
            // It stays as large as it is while one only looks the other way: to change that is to fetch
            // everything again.
            match (shows, camera) {
                (Shows::Nothing, _) => (target.width, target.height) = NO_FILM,
                (_, Some(_)) => (target.width, target.height) = FILM,
                _ => {}
            }
            target.refresh = match camera {
                Some((camera, _)) => {
                    target.camera = camera;
                    RefreshPolicy::EveryFrame
                }
                None => RefreshPolicy::Once,
            };
        }
        if let Some(glass) = scene.shader_mut(self.pane) {
            if let Some((camera, place)) = camera {
                let home = place.inverse();
                let carries = Mat4::from_rotation_translation(home.rotation, home.shift);
                let onto = camera.view_proj() * carries;
                for (slot, column) in onto.to_cols_array_2d().into_iter().enumerate() {
                    glass.uniforms[slot] = column;
                }
            }
            glass.uniforms[4] = [light, 0.0, 0.0, 0.0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hole() -> (Scene, Hole, Placement) {
        let mut scene = Scene::new();
        let gap = Gap::new(Vec3::new(3.0, 1.1, -2.0), Vec3::NEG_X).with_radius(1.2);
        let hole = Hole::hang(&mut scene, gap, 0);
        let begins = Vec3::new(40.0, 20.0, 8.0);
        let place = Placement::align(begins, Vec3::Z, gap.middle, gap.through);
        (scene, hole, place)
    }

    fn looker(at: Vec3, to: Vec3) -> Looker {
        Looker {
            at,
            turn: Quat::from_rotation_y(crate::zone::yaw_towards(at, to)),
            fov: 1.08,
        }
    }

    /// Whatever of the opening is in the player's picture is on the film, from afar as from a hand's width.
    #[test]
    fn the_film_has_all_of_the_opening_that_is_seen() {
        let (_, hole, place) = hole();
        let Gap { middle, radius, .. } = hole.gap;
        let mut seen = 0;
        for eye in [
            Vec3::new(14.0, 1.6, -2.0),
            Vec3::new(9.0, 1.6, 4.0),
            Vec3::new(4.4, 1.5, -1.6),
            Vec3::new(3.1, 1.3, -2.0),
        ] {
            let looker = looker(eye, middle.with_y(eye.y));
            assert!(hole.in_view(&looker));
            let film = hole.camera(&looker, &place);
            let own = Camera::perspective(
                eye,
                eye + looker.turn * Vec3::NEG_Z,
                Vec3::Y,
                looker.fov,
                2.1,
                0.05,
                900.0,
            );
            for k in 0..200 {
                let p = Vec2::from_angle(k as f32 * 2.4) * radius * (k as f32 / 200.0).sqrt();
                let p = middle + Vec3::new(0.0, p.x, p.y);
                let on = |camera: &Camera, p: Vec3| {
                    let at = camera.view_proj() * p.extend(1.0);
                    (at.w > 0.0).then(|| (at.truncate() / at.w).truncate())
                };
                let Some(mine) = on(&own, p).filter(|q| q.abs().max_element() <= 1.0) else {
                    continue;
                };
                let there = on(&film, place.inverse().point(p)).expect("before the camera");
                assert!(there.abs().max_element() <= 1.0, "{eye}: {mine} {there}");
                seen += 1;
            }
        }
        assert!(seen > 400, "{seen}");
        let behind = looker(Vec3::new(1.0, 1.6, -2.0), middle);
        assert!(!hole.in_view(&behind), "from behind there is nothing to see");
        let away = looker(Vec3::new(9.0, 1.6, -2.0), Vec3::new(20.0, 1.6, -2.0));
        assert!(!hole.in_view(&away));
    }

    #[test]
    fn a_ride_is_lent_whole_and_comes_back_whole() {
        let (mut scene, hole, _) = hole();
        let mut ride = Scene::new();
        ride.time = 7.0;
        ride.add(Mesh::new(BoxGeometry::new(1.0, 1.0, 1.0), StandardMaterial::default()));
        assert!(hole.trade(&mut scene, &mut ride));
        assert!(ride.meshes().is_empty(), "it is with the film");
        assert_eq!(hole.behind(&scene).map(|s| (s.time, s.meshes().len())), Some((7.0, 1)));
        // The renderer keeps a weak hold of what it has drawn.
        let drawn = (scene.render_target(hole.film)).and_then(|film| film.scene.as_ref().map(Arc::downgrade));
        assert!(hole.trade(&mut scene, &mut ride));
        assert_eq!((ride.time, ride.meshes().len()), (7.0, 1));
        assert!(drawn.is_some_and(|drawn| drawn.upgrade().is_none()));
        assert_eq!(hole.behind(&scene).map(|s| s.meshes().len()), Some(0));
    }

    #[test]
    fn it_costs_nothing_while_it_is_shut() {
        let (mut scene, hole, place) = hole();
        assert_eq!(hole.shows(), Shows::Nothing);
        let looks = looker(Vec3::new(9.0, 1.6, -2.0), hole.gap.middle);
        let film = |scene: &Scene| {
            let film = scene.render_target(hole.film).expect("its film");
            (film.width, film.refresh, scene.graph().world_visible(hole.pane))
        };
        hole.draw(&mut scene, Shows::Nothing, None);
        assert_eq!(film(&scene), (NO_FILM.0, RefreshPolicy::Once, false));
        hole.draw(&mut scene, Shows::Soon, Some((looks, place)));
        assert_eq!(film(&scene), (FILM.0, RefreshPolicy::EveryFrame, false));
        hole.draw(&mut scene, Shows::Ride(1.0), Some((looks, place)));
        assert_eq!(film(&scene), (FILM.0, RefreshPolicy::EveryFrame, true));
        // Out of the picture, or without a ride.
        hole.draw(&mut scene, Shows::Ride(1.0), None);
        assert_eq!(film(&scene), (FILM.0, RefreshPolicy::Once, true));
    }
}
