//! The air of the hall has a surface. Nothing says so; what falls stops there, what is light stays
//! there, and whatever goes through it sends a ring across the room. How high it stands changes
//! from one visit to the next: see [`level`](super::level).
//!
//! [`Air`] keeps the rings. The same formula lifts what floats, bends what is seen through the
//! surface ([`glass`]) and, in two shaders ([`look`]), shows the surface itself and the light that
//! the lamps throw through it.

mod glass;
mod look;

use relic::core::WaterRippleImpulse;
use relic::prelude::*;

use self::glass::Glass;
pub(super) use self::glass::Wake;
use super::ceiling::{self, height};
use super::geo::{Point, Sheets, smooth};
use super::shell::{BASIN, BASIN_FLOOR, COLUMNS, holed, inside_basin};
use super::trough::{self, END, LIP};
use super::wet::{lay, shader};
use super::{BACK, HALF_X, MOUTH_HEIGHT, NEAR, mouth, panes};
use crate::route::MOUTHS;

/// Height of the surface above the floor when the player first comes: the paint on the walls ends
/// there too.
pub(super) const AIR: f32 = 0.8;
/// Most rings at once.
pub(super) const RINGS: usize = 10;
/// Height of a ring of force `1.0` as it sets out, and how wide it is for its radius.
const HIGH: f32 = 0.03;
const WIDE: f32 = 0.1;
/// Seconds for which what floats goes on nodding once a ring has gone.
const NODS: f32 = 3.0;

/// The surface across a ring, `u` widths out from its crest: the crest, and the trough behind it.
/// Also how that rises.
fn across(u: f32) -> (f32, f32) {
    let crest = (-u * u).exp();
    let v = (u + 1.7) / 1.3;
    let trough = 0.55 * (-v * v).exp();
    (crest - trough, -2.0 * u * crest + 2.0 * v / 1.3 * trough)
}

/// A ring that runs out from `at`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Ring {
    at: Vec2,
    since: f32,
    force: f32,
    /// Whether the real water in the room has not felt it yet.
    news: bool,
}

impl Ring {
    /// Seconds until it has gone, and the metres it gets by then: what is small is soon over.
    fn span(&self) -> (f32, f32) {
        (1.1 + 0.95 * self.force, 0.75 + 2.1 * self.force)
    }

    /// How far it has run: fast at first, and slower and slower.
    fn radius(&self) -> f32 {
        let (life, reach) = self.span();
        0.05 + reach * (1.0 - (-1.7 * self.since / life).exp()) / (1.0 - (-1.7_f32).exp())
    }

    /// How high it stands now.
    fn high(&self) -> f32 {
        let (life, _) = self.span();
        let left = (1.0 - self.since / life).max(0.0);
        HIGH * self.force.sqrt() * smooth(0.0, 0.12, self.since) * left.powf(1.4)
    }
}

/// How something that floats is moved: up, and the way the surface leans under it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Lift {
    pub up: f32,
    pub lean: Vec2,
}

/// The look of something that shows the lamps of this room: `body` may call everything in
/// [`look`], and reads the lamps from the uniforms that [`light_up`] sets.
pub(super) fn mirroring(body: &str) -> ShaderMaterial {
    shader(&look::with_lamps(body, false))
}

/// The same for what stands in the room of 1988: no uniform is taken.
pub(super) fn mirroring_then(body: &str) -> ShaderMaterial {
    shader(&look::with_lamps(body, true))
}

/// Tells `shader` what shines.
pub(super) fn light_up(shader: &mut ShaderMaterial, shine: &Shine) {
    let warm = [look::WARM; look::LAMPS - TUBES];
    for (k, level) in shine.tubes.iter().chain(&warm).enumerate() {
        shader.uniforms[RINGS + k / 4][k % 4] = *level;
    }
    shader.uniforms[RINGS + 2] = shine.glass;
}

/// The surface of the air.
pub(super) struct Air {
    rings: [Ring; RINGS],
    /// The surface itself, and the light on the floor, the walls, the columns and the ceiling.
    nodes: [NodeId; 2],
    glass: Glass,
    /// How high it stands.
    pub level: f32,
    /// Whether there is water on the floor under it, and whether it has been over all of this.
    pub awash: bool,
    pub drained: bool,
    /// The eyes of whoever looks at it.
    pub eye: Option<Vec3>,
    /// What somebody who wades leaves behind them.
    pub wake: Option<Wake>,
}

impl Air {
    /// Adds the surface and its light to `scene`.
    /// `floor`, `wall` and `dado` are what it throws its light on.
    pub fn build(scene: &mut Scene, [floor, wall, dado]: [Option<TextureId>; 3]) -> Self {
        let mut flat = Sheets::new();
        flat.flat(
            Vec3::new(-HALF_X, 0.0, NEAR),
            Vec3::X * (2.0 * HALF_X),
            Vec3::Z * (BACK - NEAR),
            Vec2::ZERO,
        );
        let mut show = mirroring(look::SURFACE)
            .transparent()
            .with_double_sided(true);
        show.textures[0] = floor;
        let surface = lay(scene, flat, show, "air-surface", Vec3::Y * AIR);
        let mut light = mirroring(look::LIGHT).transparent();
        light.textures = [floor, wall, dado, None];
        let light = lay(scene, lit(), light, "air-light", Vec3::ZERO);
        for node in [surface, light] {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.reflect_in_mirrors = false;
            }
        }
        let mut air = Self {
            rings: [Ring::default(); RINGS],
            nodes: [surface, light],
            glass: Glass::build(scene),
            level: AIR,
            awash: false,
            drained: false,
            eye: None,
            wake: None,
        };
        // Before anybody is here to see, somebody has just been.
        air.rings[0] = Ring {
            at: Vec2::new(-0.4, 3.4),
            since: 0.8,
            force: 1.2,
            news: false,
        };
        air
    }

    /// The meshes, which take no part in the bake.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> {
        self.nodes.into_iter().chain(self.glass.nodes())
    }

    /// Sends out a ring from `at`. A step has a `force` of about `0.2`, a thrown ball `1.0`.
    pub fn stir(&mut self, at: Vec2, force: f32) {
        let weakest = self
            .rings
            .iter_mut()
            .min_by(|a, b| a.high().total_cmp(&b.high()));
        if let Some(ring) = weakest
            && ring.high() < HIGH * force.sqrt()
        {
            *ring = Ring {
                at,
                since: 0.0,
                force,
                news: true,
            };
        }
    }

    /// Lets `dt` seconds pass.
    pub fn step(&mut self, dt: f32) {
        for ring in &mut self.rings {
            ring.since += dt;
            if ring.since > ring.span().0 + NODS {
                ring.force = 0.0;
            }
        }
    }

    /// What the surface does to something about a metre across at `at`: up with each ring that
    /// comes by, over its crest, and a few more nods until it is still.
    pub fn lift(&self, at: Vec2) -> Lift {
        let mut lift = Lift::default();
        for ring in self.rings.iter().filter(|ring| ring.force > 0.0) {
            let way = at - ring.at;
            let far = way.length();
            let radius = ring.radius();
            // Nothing that floats is as quick as the crest of a small ring.
            let (high, rise) = across((far - radius) / (WIDE * radius).max(0.3));
            let toward = way.normalize_or(Vec2::X);
            lift.up += 1.6 * ring.high() * high;
            lift.lean += toward * (3.2 * ring.high() * rise);
            // When the crest was here, as if it had run evenly.
            let (life, reach) = ring.span();
            let since = ring.since - life * 0.75 * far / reach;
            if since > 0.0 && far < reach * 1.15 {
                let nod = ring.force.sqrt() * (-1.2 * since).exp() * (since * 6.2).sin();
                let nod = nod * smooth(reach * 1.15, reach * 0.4, far) * smooth(0.0, 0.3, since);
                lift.up += 0.014 * nod;
                lift.lean += toward * (0.09 * nod);
            }
        }
        lift.up = lift.up.clamp(-0.1, 0.22);
        lift.lean = lift.lean.clamp_length_max(0.5);
        lift
    }

    /// Shows all of it, or with `then` none: in 1988 there was nothing in the air.
    pub fn show(&mut self, scene: &mut Scene, shine: &Shine, then: bool) {
        let seen = if then { 0.0 } else { 1.0 };
        let full = smooth(1.2, 2.2, self.level) * seen;
        if let Some(t) = scene.transform_mut(self.nodes[0]) {
            t.position.y = self.level;
        }
        for node in self.nodes {
            let Some(shader) = scene.shader_mut(node) else {
                continue;
            };
            for (slot, ring) in shader.uniforms.iter_mut().zip(&self.rings) {
                let high = ring.high() * seen;
                *slot = [ring.at.x, ring.at.y, ring.radius(), high];
            }
            light_up(shader, shine);
            let drained = if self.drained { seen } else { 0.0 };
            // The full hall has a real surface: see `Brim`.
            let there = if node == self.nodes[0] && full > 0.5 {
                0.0
            } else {
                seen
            };
            shader.uniforms[RINGS + 3] = [self.level, full, there, drained];
            let wake = self.wake.unwrap_or_default();
            shader.uniforms[RINGS + 4] = [wake.at.x, wake.at.y, wake.way.x, wake.way.y];
            let [x, y, z] = shine.way;
            shader.uniforms[RINGS + 5] = [wake.high * seen, x, y, z];
        }
        for ring in &mut self.rings {
            if std::mem::take(&mut ring.news) {
                let (wide, push) = (0.09 + 0.07 * ring.force, 0.25 + 0.5 * ring.force);
                scene.push_water_ripple(WaterRippleImpulse::new(ring.at.to_array(), wide, -push));
            }
        }
        // What bends the light has no picture of the water on the floor to bend.
        let clear = !then && !self.awash && full == 0.0;
        let rings = self.rings.map(|ring| {
            let high = if clear { ring.high() } else { 0.0 };
            (ring.at, ring.radius(), high)
        });
        let wake = self.wake.filter(|_| clear);
        self.glass.show(scene, self.level, &rings, wake, self.eye);
    }
}

/// Tubes that show in the surface and throw their light through it.
pub(super) const TUBES: usize = 5;

/// What shines at the moment, for everything here that mirrors it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shine {
    /// How bright each tube is that can burn, as [`ceiling::burning`] lists them.
    pub tubes: [f32; TUBES],
    /// The light in the windows, and the strength of the sun behind them.
    pub glass: [f32; 4],
    /// The way to that sun.
    pub way: [f32; 3],
}

/// Everything the light plays on, a little before the surfaces themselves.
fn lit() -> Sheets {
    const OFF: f32 = 0.012;
    let mut sheet = Sheets::new();
    let (lo, hi) = BASIN;
    let mut floor = |x0: f32, z0: f32, x1: f32, z1: f32| {
        sheet.flat(
            Vec3::new(x0, 0.0075, z1),
            Vec3::X * (x1 - x0),
            Vec3::Z * (z0 - z1),
            Vec2::ZERO,
        );
    };
    floor(-HALF_X, BACK, HALF_X, lo.y - 0.3);
    floor(-HALF_X, lo.y - 0.3, lo.x - 0.3, hi.y + 0.3);
    floor(hi.x + 0.3, lo.y - 0.3, HALF_X, hi.y + 0.3);
    floor(-HALF_X, hi.y + 0.3, HALF_X, NEAR);
    let up = |low: f32| Vec3::Y * (3.2 - low);
    for at in COLUMNS {
        let low = if inside_basin(at) { BASIN_FLOOR } else { 0.0 };
        let half = 0.21 + OFF;
        for (out, along) in [
            (Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_X, Vec3::Z),
            (Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::NEG_X),
        ] {
            let corner = Vec3::new(at.x, low, at.y) + (out - along) * half;
            sheet.flat(corner, along * (2.0 * half), up(low), Vec2::ZERO);
        }
    }
    // The wall of the mouths, which stay open: a rider goes through them.
    for index in 0..MOUTHS {
        let x = mouth(index).x;
        holed(
            &mut sheet,
            |p| Vec3::new(p.x, p.y, BACK + OFF),
            (Vec2::new(x, MOUTH_HEIGHT), 1.0),
            (Vec2::new(x - 1.5, 0.0), Vec2::new(x + 1.5, 3.2)),
        );
    }
    // The slides: told from the rest by where in the picture they say they are.
    for index in 0..MOUTHS {
        let mut inside = trough::basin(mouth(index).x, (LIP, END), 0.006);
        for (_, uv) in inside.iter_mut().flatten() {
            uv.x = 100.0;
        }
        sheet.whole(&inside, true);
    }
    let deep = Vec3::Z * (NEAR - BACK);
    panes::around(0.0, 3.2, |(a, b), (lo, hi)| {
        let corner = Vec3::new(-HALF_X + OFF, lo, b);
        sheet.flat(corner, Vec3::Z * (a - b), Vec3::Y * (hi - lo), Vec2::ZERO);
    });
    for (corner, along) in [
        (Vec3::new(HALF_X - OFF, 0.0, BACK), deep),
        // The near wall, either side of the arriving tube.
        (Vec3::new(HALF_X, 0.0, NEAR - OFF), Vec3::X * (1.2 - HALF_X)),
        (Vec3::new(-1.2, 0.0, NEAR - OFF), Vec3::X * (1.2 - HALF_X)),
    ] {
        sheet.flat(corner, along, up(0.0), Vec2::ZERO);
    }
    let rows: Vec<Vec<Point>> = (0..=ceiling::ROWS)
        .map(|r| {
            (0..=ceiling::COLS)
                .map(|c| {
                    let p = ceiling::START + Vec2::new(c as f32, r as f32) * ceiling::TILE;
                    let p = p.clamp(Vec2::new(-HALF_X, BACK), Vec2::new(HALF_X, NEAR));
                    (Vec3::new(p.x, height(p) - 0.016, p.y), Vec2::ZERO)
                })
                .collect()
        })
        .collect();
    sheet.sheet(&rows, false, |r, c| ceiling::missing(c, r));
    sheet
}

#[cfg(test)]
mod tests {
    use super::*;

    fn still() -> Air {
        let mut scene = Scene::new();
        let mut air = Air::build(&mut scene, [None; 3]);
        air.rings = [Ring::default(); RINGS];
        air
    }

    #[test]
    fn a_ring_lifts_what_it_passes_one_after_the_other_and_lets_it_settle() {
        let mut air = still();
        air.stir(Vec2::ZERO, 1.0);
        let places = [0.7, 1.3, 2.0].map(|x| Vec2::new(x, 0.0));
        let mut highest = [(0.0_f32, 0.0_f32); 3];
        for tick in 0..600 {
            air.step(1.0 / 60.0);
            for (place, best) in places.iter().zip(&mut highest) {
                let up = air.lift(*place).up;
                if up > best.0 {
                    *best = (up, tick as f32 / 60.0);
                }
            }
        }
        assert!(highest[0].1 < highest[1].1 && highest[1].1 < highest[2].1);
        assert!(highest[0].0 > 0.02 && highest[2].0 > 0.005, "{highest:?}");
        for place in places {
            let lift = air.lift(place);
            assert!(lift.up.abs() < 1e-3 && lift.lean.length() < 1e-2);
        }
    }

    #[test]
    fn a_step_is_soon_gone_and_never_takes_the_place_of_a_throw() {
        let mut air = still();
        air.stir(Vec2::ONE, 1.4);
        for k in 0..20 {
            air.step(0.05);
            air.stir(Vec2::new(k as f32, 0.0), 0.2);
        }
        assert!(air.rings.iter().any(|ring| ring.at == Vec2::ONE));
        for force in [0.2, 1.0, 1.9] {
            let mut ring = Ring {
                force,
                ..Ring::default()
            };
            ring.since = 3.0;
            assert!(ring.high() < 1e-3, "a ring of {force} is still there");
            ring.since = 0.4;
            assert!(ring.high() > 0.004 && ring.radius() < 2.5);
        }
    }
}
