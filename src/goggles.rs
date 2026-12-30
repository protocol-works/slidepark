//! The then-and-now goggles: a viewer that shows the park as it was, on an old television tube.
//!
//! Pure state and a look. They say themselves what they show ([`View`]); the route says what there
//! is to be seen where the player is. The game switches them ([`Goggles::toggle`]), tells each zone
//! what they show ([`crate::interact::spec::Trigger::Then`]), and passes the picture through
//! [`Goggles::look`], which bends and bands 1988 like a worn cathode-ray tube, makes a film of 1936
//! and leaves the place next door as it is. The switch is drawn by a [`screen`] over everything in
//! the scene: a line that bursts open into a picture which rolls once and finds its colours, or a
//! picture that falls in on a line, and that on a dot. Next door there is no tube: it is a blink.

use relic::core::Vertex;
use relic::prelude::*;

use crate::sea::MODULE_WGSL;

/// Seconds the tube takes to settle after it is switched on.
const WARM_UP: f32 = 0.64;
/// When the line is as wide as the picture, and when the picture has opened.
const LINE: f32 = 0.07;
const OPEN: f32 = 0.25;
/// Switched off: when the picture is a line again and when that is a dot, when the eye sees
/// past the tube, and when the dot has gone out.
const FALLEN: f32 = 0.09;
const DOT: f32 = 0.17;
const PAST: f32 = 0.30;
const COOL_DOWN: f32 = 0.68;
/// How long the blink takes to open that the diamond is put before the eye with.
const LIDS: f32 = 0.34;
/// How long after they are switched on another switch may follow at the earliest.
const LANDS: f32 = 0.14;
/// Seconds between two switches where the whole world changes with them.
const REST: f32 = 1.0;
/// What the [`screen`] is called.
pub const SCREEN: &str = "goggles-screen";
/// Scanlines down the height of the picture, as on a television of the time.
const LINES: f32 = 240.0;

/// What the goggles show besides the park as it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// August 1988, on a television tube.
    #[default]
    Then,
    /// The summer of 1936, through the lens: a grey film.
    Film,
    /// The world next door, through the diamond, in full colour: which one it is depends on the place.
    Beside,
}

/// The goggles: not found yet, or worn and off or on. `since` is seconds since the switch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Goggles {
    /// The player has not found them.
    #[default]
    Lost,
    /// Worn, showing the park as it is.
    Off {
        /// What they showed last.
        was: View,
        /// Seconds since they were switched off.
        since: f32,
    },
    /// Showing something else.
    On {
        /// What.
        shows: View,
        /// Seconds since they were switched to it.
        since: f32,
    },
}

/// What the HUD shows of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Viewer {
    /// Not found yet: nothing.
    #[default]
    None,
    /// Ready to be switched on.
    Now,
    /// On.
    Then,
    /// On, with the lens of 1936.
    Film,
    /// On, with the diamond.
    Beside,
}

impl Goggles {
    /// Goggles the player already has, switched off long ago.
    pub const fn worn() -> Self {
        Self::Off {
            was: View::Then,
            since: 1e3,
        }
    }

    /// Goggles that have just been switched to `shows`.
    pub const fn put_on(shows: View) -> Self {
        Self::On { shows, since: 0.0 }
    }

    /// Goggles with a settled picture of `shows`.
    pub const fn settled(shows: View) -> Self {
        Self::On { shows, since: 1e3 }
    }

    /// Whether the player has them.
    pub fn found(self) -> bool {
        self != Self::Lost
    }

    /// Whether they show anything but the park as it is.
    pub fn on(self) -> bool {
        matches!(self, Self::On { .. })
    }

    /// What there is still to be seen of something else: switched off, the picture falls in with the
    /// old room in it.
    pub fn shows(self) -> Option<View> {
        match self {
            Self::Lost => None,
            Self::Off { was, since } => (since < FALLEN).then_some(was),
            Self::On { shows, .. } => Some(shows),
        }
    }

    /// Whether they were switched long enough ago for tired eyes to have it done again.
    pub fn rested(self) -> bool {
        match self {
            Self::Lost => true,
            Self::Off { since, .. } | Self::On { since, .. } => since >= REST,
        }
    }

    /// Whether what they were switched to last is there to be seen: before that another switch would be lost, or would
    /// tear the lids open over a room that is just changing.
    pub fn landed(self) -> bool {
        match self {
            Self::Lost => true,
            Self::Off { since, .. } => since >= FALLEN,
            Self::On { since, .. } => since >= LANDS,
        }
    }

    /// What a switch leads to where `cycle` is what there is to be seen, one after the other and then
    /// the park as it is: `None` for that.
    pub fn next(self, cycle: &[View]) -> Option<View> {
        match self {
            Self::Lost => None,
            Self::Off { .. } => cycle.first().copied(),
            Self::On { shows, .. } => {
                let at = cycle.iter().position(|view| *view == shows)?;
                cycle.get(at + 1).copied()
            }
        }
    }

    /// Switches them on to the next of `cycle`, if the player has them. Returns whether anything
    /// changed.
    pub fn toggle(&mut self, cycle: &[View]) -> bool {
        *self = match (*self, self.next(cycle)) {
            (Self::Lost, _) | (Self::Off { .. }, None) => return false,
            (_, Some(shows)) => Self::put_on(shows),
            (Self::On { shows, .. }, None) => Self::Off {
                was: shows,
                since: 0.0,
            },
        };
        true
    }

    /// Shuts the diamond's lids and opens them again on whatever there is, whether they are on or off.
    pub fn blinks(&mut self) {
        match self {
            Self::On {
                shows: View::Beside,
                since,
            } => *since = 0.0,
            Self::Off { was, since }
                if *since >= COOL_DOWN || (*was == View::Beside && *since >= FALLEN) =>
            {
                (*was, *since) = (View::Beside, FALLEN);
            }
            _ => {}
        }
    }

    /// Whether the lids of the diamond are shut: nobody sees whatever happens now.
    #[cfg(test)]
    pub fn shut(self) -> bool {
        let next_door = matches!(self.glass(), Some(View::Beside));
        next_door
            && self
                .blink()
                .is_some_and(|sweep| sweep.high < LINE_HIGH + 0.02)
    }

    /// Takes them off for good: the picture goes first, as when they are switched off, and then they are gone.
    pub fn lay_down(&mut self) {
        match *self {
            Self::On { .. } => self.lose_picture(),
            Self::Off { since, .. } if since < PAST => {}
            Self::Off { .. } | Self::Lost => *self = Self::Lost,
        }
    }

    /// Loses the picture, as when a ride takes the player out of range.
    pub fn lose_picture(&mut self) {
        if let Self::On { shows, .. } = *self {
            *self = Self::Off {
                was: shows,
                since: 0.0,
            };
        }
    }

    /// Advances by `dt` seconds.
    pub fn step(&mut self, dt: f32) {
        if let Self::Off { since, .. } | Self::On { since, .. } = self {
            *since += dt;
        }
    }

    /// What the HUD shows.
    pub fn viewer(self) -> Viewer {
        match self {
            Self::Lost => Viewer::None,
            Self::Off { .. } => Viewer::Now,
            Self::On { shows, .. } => match shows {
                View::Then => Viewer::Then,
                View::Film => Viewer::Film,
                View::Beside => Viewer::Beside,
            },
        }
    }

    /// How much of the tube is in the picture: `0.0` is the naked eye, `1.0` a settled picture,
    /// and how much of the jolt of switching.
    fn tube(self) -> (f32, f32) {
        match self {
            Self::Lost => (0.0, 0.0),
            Self::On { since, .. } => (1.0, 1.0 - ease(LINE, WARM_UP, since)),
            Self::Off { since, .. } => {
                let left = 1.0 - ease(0.0, (FALLEN + DOT) * 0.5, since);
                (left, left)
            }
        }
    }

    /// What is in the glass now, or was until it was switched off.
    fn glass(self) -> Option<View> {
        match self {
            Self::Lost => None,
            Self::Off { was: view, .. } | Self::On { shows: view, .. } => Some(view),
        }
    }

    /// `post` as seen through them, in a room or, if not `room`, on a ride. The rest is as in
    /// [`Self::picture`].
    pub fn look(
        self,
        post: PostProcessConfig,
        room: bool,
        time: f32,
        gain: f32,
    ) -> PostProcessConfig {
        match self.glass() {
            None => post,
            // The tube has nothing to show of a ride.
            Some(View::Then) if !room => post,
            Some(View::Then) => self.picture(post, time, gain),
            Some(View::Film) => self.film(post, time, gain),
            Some(View::Beside) => self.beside(post),
        }
    }

    /// `post` as seen through the diamond: nothing is done to the picture but to cover it for the
    /// blink.
    fn beside(self, mut post: PostProcessConfig) -> PostProcessConfig {
        let clear = self.clear();
        post.light_shafts.intensity *= clear;
        post.lens_flare.intensity *= clear;
        post.ssao.intensity *= clear;
        post.ssao.gi_intensity *= clear;
        post.contact_shadows.intensity *= clear;
        post
    }

    /// `post` as seen through the tube. `time` is the game's clock, for the hum in the picture, and
    /// `gain` how far the room has its camera turned up.
    pub fn picture(self, mut post: PostProcessConfig, time: f32, gain: f32) -> PostProcessConfig {
        let (tube, jolt) = self.tube();
        // What the room's haze and the lens add lies over everything, so over the black as well.
        let clear = self.clear();
        post.light_shafts.intensity *= clear;
        post.lens_flare.intensity *= clear;
        // So does what is worked out from the depths of the room behind the black.
        post.ssao.intensity *= clear;
        post.ssao.gi_intensity *= clear;
        post.contact_shadows.intensity *= clear;
        if tube <= 0.0 {
            return post;
        }
        // Mains hum: the brightness breathes a little and a slow beat rides on it.
        let hum = 1.0 + 0.018 * (time * 37.0).sin() + 0.012 * (time * 2.3).sin();
        post.exposure *= 1.0 + (1.14 * gain * hum * (1.0 + 0.5 * jolt) - 1.0) * tube;
        // The colours part only towards the corners, and what is in the middle stays sharp.
        post.cinematic = CinematicPostConfig::disabled()
            .with_chromatic_aberration((0.0036 + 0.030 * jolt) * tube)
            .with_scanline_intensity((0.42 + 0.35 * jolt) * tube)
            .with_scanline_density(2.0 * LINES / 900.0)
            .with_phosphor_grid(0.6 * tube)
            .with_crt_curvature((0.021 + 0.05 * jolt) * tube);
        // Little more glow than the room has: what is written on a sunlit wall must stay legible.
        post.bloom.intensity += (0.04 + 0.10 * jolt) * tube;
        post.film_grain.enabled = true;
        post.film_grain.intensity += (0.016 + 0.07 * jolt) * tube;
        // The corners of the tube are round, and the glass is dark towards them.
        post.vignette = VignetteConfig::new()
            .with_intensity(0.3 + 0.66 * tube)
            .with_radius(0.5 + 0.27 * tube)
            .with_softness(0.6 - 0.38 * tube);
        post
    }

    /// `post` as seen through them with the lens of 1936. That it is grey the engine sees to, in
    /// the headset as well; the shafts of light take the colour of their lamps, so a room of the
    /// film lights them white. `time` is the game's clock, for the lamp of the projector, and
    /// `gain` how far the room has its camera opened.
    pub fn film(self, mut post: PostProcessConfig, time: f32, gain: f32) -> PostProcessConfig {
        let (reel, jolt) = self.tube();
        let clear = self.clear();
        post.light_shafts.intensity *= clear;
        post.ssao.intensity *= clear;
        post.ssao.gi_intensity *= clear;
        post.contact_shadows.intensity *= clear;
        if reel <= 0.0 {
            return post;
        }
        post.lens_flare.intensity *= 1.0 - reel;
        // The lamp is not quite steady: slow enough, and faint enough, for tired eyes.
        let lamp = 1.0 + 0.010 * (time * 5.3).sin() + 0.008 * (time * 1.7).sin();
        post.exposure *= 1.0 + (gain * lamp * (1.0 + 0.35 * jolt) - 1.0) * reel;
        // Bright things bleed into the dark round them, as they do on old stock.
        post.bloom.intensity += 0.05 * reel;
        post.film_grain.enabled = true;
        post.film_grain.intensity += (0.022 + 0.05 * jolt) * reel;
        post.vignette = VignetteConfig::new()
            .with_intensity(0.3 + 0.32 * reel)
            .with_radius(0.62)
            .with_softness(0.55);
        post
    }

    /// How grey the picture is, `0.0..=1.0`: only the film of 1936 is.
    pub fn greyness(self) -> f32 {
        if self.glass() != Some(View::Film) {
            return 0.0;
        }
        match self {
            Self::Lost => 0.0,
            Self::On { since, .. } => ease(LINE, OPEN, since),
            Self::Off { since, .. } => 1.0 - ease(0.0, FALLEN, since),
        }
    }

    /// How much of the room is to be seen past what the switch covers.
    fn clear(self) -> f32 {
        match self {
            Self::On { since, .. } => ease(LINE, 0.40, since),
            Self::Off { since, .. } => {
                (1.0 - ease(0.0, FALLEN, since)).max(ease(DOT * 0.85, PAST, since))
            }
            Self::Lost => 1.0,
        }
    }

    /// How far the picture jumps upwards while it catches, in radians.
    pub fn jump(self) -> f32 {
        match self {
            Self::On { shows, since }
                if shows != View::Beside && (LINE..WARM_UP).contains(&since) =>
            {
                let k = since - LINE;
                0.15 * (-k * 9.0).exp() * (k * 21.0).cos() * (1.0 - ease(0.3, WARM_UP, since))
            }
            _ => 0.0,
        }
    }

    /// What the [`screen`] shows now, or nothing when there is nothing to cover.
    fn sweep(self) -> Option<Sweep> {
        if self.glass() == Some(View::Beside) {
            return self.blink();
        }
        match self {
            Self::On { since, .. } if since < WARM_UP => {
                let opens = ((since - LINE) / (OPEN - LINE)).clamp(0.0, 1.0);
                Some(Sweep {
                    high: LINE_HIGH + 1.2 * opens.powf(2.4),
                    wide: 0.02 + 1.1 * ease(0.0, LINE, since),
                    black: 1.0,
                    glow: 1.0 - ease(LINE, OPEN, since),
                    flash: ease(LINE, OPEN * 0.7, since) * (1.0 - ease(OPEN * 0.7, 0.40, since)),
                    roll: 1.3 - 2.9 * ((since - 0.17) / 0.30),
                    pale: 1.0 - ease(0.26, WARM_UP, since),
                    since,
                })
            }
            Self::Off { since, .. } if since < COOL_DOWN => {
                let falls = ease(0.0, FALLEN, since);
                let gone = ease(FALLEN * 0.8, DOT, since);
                Some(Sweep {
                    high: LINE_HIGH + 1.2 * (1.0 - falls).powf(2.0),
                    wide: (1.1 * (1.0 - gone)).max(0.007),
                    black: 1.0 - ease(DOT * 0.85, PAST, since),
                    glow: (0.25 + 0.75 * falls) * (1.0 - ease(DOT, COOL_DOWN, since)).powf(1.6),
                    flash: 0.5 * falls * (1.0 - ease(FALLEN, DOT, since)),
                    roll: 9.0,
                    pale: 0.6 * falls * (1.0 - gone),
                    since,
                })
            }
            _ => None,
        }
    }

    /// The same for the diamond: an eye that opens on the place next door, or shuts and opens on this
    /// one. Nothing glows, and nothing lies over the picture while it shows next door: the place itself tells.
    fn blink(self) -> Option<Sweep> {
        let shut = Sweep {
            wide: 1.1,
            roll: 9.0,
            ..Sweep::default()
        };
        match self {
            Self::On { since, .. } if since < LIDS => Some(Sweep {
                high: LINE_HIGH + 1.2 * ease(LINE, LIDS, since),
                black: 1.0 - ease(LIDS * 0.9, LIDS, since),
                since,
                ..shut
            }),
            Self::Off { since, .. } if since < FALLEN + LIDS => Some(Sweep {
                high: LINE_HIGH
                    + 1.2
                        * (1.0 - ease(0.0, FALLEN, since)).max(ease(
                            FALLEN + LINE,
                            FALLEN + LIDS,
                            since,
                        )),
                black: 1.0,
                since,
                ..shut
            }),
            _ => None,
        }
    }

    /// Draws the switch in `scene` on `screen`, for an eye at `eye` that looks along `look` in a
    /// room exposed by `exposure`.
    pub fn draw(self, scene: &mut Scene, screen: NodeId, (eye, look): (Vec3, Vec3), exposure: f32) {
        let sweep = self.sweep();
        let active = sweep.is_some();
        scene.set_visible(screen, active);
        if !active {
            return;
        }
        let Some(mut node) = scene.node_mut_by_id(screen) else {
            return;
        };
        // What one sees through is drawn from the far end to the near one, and some of it is
        // all round the eye. Far behind the eye comes last, and covers everything.
        node.set_position(eye - look * 400.0);
        if let Some(shader) = node.shader_mut()
            && let Some(s) = sweep
        {
            shader.uniforms[0] = [s.high, s.wide, s.black, s.glow];
            shader.uniforms[1] = [s.flash, s.roll, s.pale, s.since];
            shader.uniforms[2][0] = 1.0 / exposure.max(0.05);
        }
    }
}

/// Half the height of the line, in halves of the picture.
const LINE_HIGH: f32 = 0.004;

/// One moment of the switch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sweep {
    /// Half the height and half the width of what is lit, in halves of the picture.
    high: f32,
    wide: f32,
    /// How black it is beside that.
    black: f32,
    /// How bright the line or the dot is, and the whole of the picture.
    glow: f32,
    flash: f32,
    /// How high the bar between two pictures is as they roll by.
    roll: f32,
    /// How much of the colour is still missing.
    pale: f32,
    since: f32,
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Uniforms: 0 and 1 = a [`Sweep`], 2 = what makes one unit of light full white.
const SCREEN_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    var out: VertOut;
    // Nothing to show: no triangle, and not a pixel to pay for.
    let there = step(0.0001, model.custom[0].x);
    out.clip_pos = vec4<f32>(v.uv * there + vec2<f32>(0.0, 2.0) * (1.0 - there), 0.00001, 1.0);
    out.world_pos = v.pos;
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    out.uv = v.uv;
    return out;
}
fn speck(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let a = model.custom[0];
    let b = model.custom[1];
    let unit = model.custom[2].x;
    let wide = scene.proj[1][1] / scene.proj[0][0];
    let p = in.uv;
    let off = max(abs(p) - vec2<f32>(a.y, a.x), vec2<f32>(0.0)) * vec2<f32>(wide, 1.0);
    let away = length(off);
    // Beside what is lit the tube is black, and glows a little next to it.
    let shut = smoothstep(0.0, 0.012, away) * a.z;
    let line = exp(-away * 190.0) * 5.0 + exp(-away * 26.0) * 0.55 + exp(-away * 6.0) * 0.07;
    var light = vec3<f32>(0.74, 0.95, 1.0) * line * a.w * mix(0.05, 1.0, smoothstep(0.5, 0.0, a.x));
    // The burst, brightest along its edges and on the lines.
    let rows = 0.75 + 0.25 * sin(p.y * 377.0);
    let rim = smoothstep(0.35 * a.x, a.x, abs(p.y));
    var veil = b.x * (0.36 + 0.44 * rim) * rows * (1.0 - smoothstep(0.0, 0.01, away));
    light += vec3<f32>(0.72, 0.94, 0.90) * veil * 1.25;
    // Snow, and no colour yet, until it has caught.
    let grain = speck(floor(p * vec2<f32>(wide, 1.0) * 170.0) + floor(b.w * 60.0) * 7.0);
    let pale = b.z * 0.46 * (1.0 - smoothstep(0.0, 0.01, away));
    light += vec3<f32>(0.30, 0.40, 0.36) * pale * (0.5 + 1.0 * grain);
    veil = max(veil, pale);
    // The black bar between one picture and the next goes down through it once.
    let bar = abs(p.y - b.y);
    let gap = smoothstep(0.17, 0.13, bar);
    light = mix(light, vec3<f32>(0.016, 0.020, 0.020), gap) + vec3<f32>(0.5, 0.6, 0.6) * smoothstep(0.012, 0.0, abs(bar - 0.165)) * (1.0 - shut);
    let cover = max(max(shut, veil), gap * step(b.y, 2.0) * (1.0 - smoothstep(0.0, 0.01, away)));
    let alpha = clamp(max(cover, max(light.r, light.g)), 0.0, 1.0);
    return vec4<f32>(light * unit / max(alpha, 0.004), alpha);
}
"#;

/// What covers the whole picture while the tube is struck or goes out: three corners, which the
/// shader puts round the picture, or nowhere.
pub fn screen() -> Mesh {
    let corner = |u: f32, v: f32| Vertex::new([u * 0.01, v * 0.01, 0.0], [0.0, 1.0, 0.0], [u, v]);
    let mesh = MeshData::new(
        vec![corner(-1.0, -1.0), corner(3.0, -1.0), corner(-1.0, 3.0)],
        vec![0, 1, 2],
    );
    let glass = ShaderMaterial::new(format!("{MODULE_WGSL}{SCREEN_WGSL}"))
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false)
        .with_double_sided(true);
    Mesh::from_shader(Geometry::custom(mesh), glass)
        .with_name(SCREEN)
        .with_transform(Transform::IDENTITY.with_visible(false))
        .with_cast_shadow(false)
        .with_pickable(false)
        .with_frustum_culled(false)
        .with_reflect_in_mirrors(false)
}

#[cfg(test)]
mod tests;
