//! Neon in the scenery: big glowing things that turn slowly, each on an axis of its own. They are what
//! the last lap has for visions: lattices, cobwebs, tunnels and spirals, the shapes people see when they
//! close their eyes, but built and hung there like the lights of a fair.
//!
//! A shape is a bundle of glass tubes, straight pieces with a colour at either end. [`Neon`] keeps the
//! shapes of a room and turns them. Nothing here flashes: how bright they are and how fast they turn
//! only ever glides, and none goes round faster than [`FASTEST`].
//!
//! Tubes light nothing by themselves. [`Neon::shine`] gives a shape lamps of its own, in the colours of
//! the tubes round them, that go round with it: so its light wanders over walls, floors and faces.

use std::f32::consts::TAU;

use relic::core::{LineSegments, LineVertexData};
use relic::prelude::*;

/// Seconds the quickest of them takes to go round once.
pub const FASTEST: f32 = 12.0;

/// How bright a tube is that is fully lit: enough for the glow round it, and not white.
const GLOW: f32 = 1.7;

/// Seconds in which all of the light of a room can come or go.
const GLIDES: f32 = 3.0;

/// The halo round a tube, and how hot its middle is.
const GLASS: LineGlow = LineGlow {
    reach: 9.0,
    strength: 0.22,
    heat: 0.55,
};

/// The colours of the tubes, linear light, one running into the next round a wheel.
const WHEEL: [[f32; 3]; 5] = [
    [0.0, 0.62, 1.0],
    [0.02, 1.0, 0.28],
    [1.0, 0.32, 0.01],
    [1.0, 0.02, 0.22],
    [0.34, 0.03, 1.0],
];

/// The colour at `turn` round the wheel, `1.0` being once round.
pub fn hue(turn: f32) -> [f32; 4] {
    let at = turn.rem_euclid(1.0) * WHEEL.len() as f32;
    let (from, k) = (at as usize % WHEEL.len(), at.fract());
    let (a, b) = (WHEEL[from], WHEEL[(from + 1) % WHEEL.len()]);
    let mix = |i: usize| a[i] + (b[i] - a[i]) * k;
    [mix(0), mix(1), mix(2), 1.0]
}

/// A bundle of tubes round its own middle.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    ends: Vec<LineVertexData>,
}

impl Shape {
    /// One tube through `points`, whose colour is `from` at its beginning and `to` at its end.
    pub fn tube(&mut self, points: &[Vec3], from: f32, to: f32) {
        let last = points.len().saturating_sub(1).max(1) as f32;
        for (i, pair) in points.windows(2).enumerate() {
            let colour = |k: usize| hue(from + (to - from) * k as f32 / last);
            self.ends.push(LineVertexData {
                pos: pair[0],
                color: colour(i),
            });
            self.ends.push(LineVertexData {
                pos: pair[1],
                color: colour(i + 1),
            });
        }
    }

    /// A ball of triangles, `radius` metres to its corners: a lattice bent round on itself.
    pub fn cage(radius: f32, hue: f32) -> Self {
        let phi = f32::midpoint(1.0, 5.0_f32.sqrt());
        let mut corners: Vec<Vec3> = Vec::new();
        for (a, b) in [(1.0, phi), (-1.0, phi), (1.0, -phi), (-1.0, -phi)] {
            corners.extend([
                Vec3::new(0.0, a, b),
                Vec3::new(a, b, 0.0),
                Vec3::new(b, 0.0, a),
            ]);
        }
        // The edges of the twenty-sided solid are 2 long; halved and pushed out they make eighty faces.
        let mut points = corners.clone();
        for (i, a) in corners.iter().enumerate() {
            for b in &corners[i + 1..] {
                if (a.distance(*b) - 2.0).abs() < 0.01 {
                    points.push((*a + *b) * 0.5);
                }
            }
        }
        let points: Vec<Vec3> = points.iter().map(|p| p.normalize() * radius).collect();
        let mut shape = Self::default();
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                if a.distance(*b) < radius * 0.66 {
                    let tint = |p: &Vec3| hue + 0.22 * p.y / radius;
                    shape.tube(&[*a, *b], tint(a), tint(b));
                }
            }
        }
        shape
    }

    /// A block of cells of `cell` metres, `count` of them each way, as scaffolding is.
    pub fn lattice(count: [u32; 3], cell: f32, hue: f32) -> Self {
        let mut shape = Self::default();
        let [nx, ny, nz] = count;
        let middle = Vec3::new(nx as f32, ny as f32, nz as f32) * 0.5;
        let at = |x: u32, y: u32, z: u32| (Vec3::new(x as f32, y as f32, z as f32) - middle) * cell;
        let around = nx.max(ny).max(nz).max(1) as f32;
        let mut bar = |a: (u32, u32, u32), b: (u32, u32, u32)| {
            let tint = |p: (u32, u32, u32)| hue + 0.25 * (p.0 + p.1 + p.2) as f32 / around;
            shape.tube(&[at(a.0, a.1, a.2), at(b.0, b.1, b.2)], tint(a), tint(b));
        };
        for x in 0..=nx {
            for y in 0..=ny {
                for z in 0..=nz {
                    if x < nx {
                        bar((x, y, z), (x + 1, y, z));
                    }
                    if y < ny {
                        bar((x, y, z), (x, y + 1, z));
                    }
                    if z < nz {
                        bar((x, y, z), (x, y, z + 1));
                    }
                }
            }
        }
        shape
    }

    /// A cobweb in the plane of X and Y: `spokes` threads, and `rounds` of others that sag between them,
    /// wound inwards as a spider winds them.
    pub fn web(radius: f32, spokes: u32, rounds: u32, hue: f32) -> Self {
        let mut shape = Self::default();
        // No spider is exact.
        let angle = |s: u32| {
            let k = s % spokes;
            (k as f32 + 0.22 * (k as f32 * 2.4).sin()) / spokes as f32 * TAU
        };
        let reach = |s: u32| radius * (0.9 + 0.1 * ((s % spokes) as f32 * 1.7).cos());
        let on = |s: u32, k: f32| Vec2::from_angle(angle(s)).extend(0.0) * reach(s) * k;
        for s in 0..spokes {
            shape.tube(&[Vec3::ZERO, on(s, 0.5), on(s, 1.0)], hue, hue + 0.2);
        }
        for step in 0..rounds * spokes {
            let out = |step: u32| 0.94 - 0.86 * step as f32 / (rounds * spokes) as f32;
            let (a, b) = (on(step, out(step)), on(step + 1, out(step + 1)));
            let sag = |k: f32| a.lerp(b, k) * (1.0 - 0.34 * k * (1.0 - k));
            let tint = hue + 0.2 * out(step);
            shape.tube(&[a, sag(0.33), sag(0.67), b], tint, tint);
        }
        shape
    }

    /// A length of tunnel along Z, to go through: `rings` round it with `sides` corners, and between
    /// them bars that lean by `lean` sides from ring to ring, so that it winds.
    pub fn tunnel(radius: f32, length: f32, rings: u32, sides: u32, lean: f32, hue: f32) -> Self {
        let mut shape = Self::default();
        let gaps = rings.saturating_sub(1).max(1) as f32;
        let at = |ring: u32, side: f32| {
            let k = ring as f32 / gaps;
            let turn = Vec2::from_angle((side + lean * ring as f32) / sides as f32 * TAU);
            (turn * radius).extend((k - 0.5) * length)
        };
        for ring in 0..rings {
            let tint = hue + 0.5 * ring as f32 / gaps;
            let round: Vec<Vec3> = (0..=sides).map(|s| at(ring, s as f32)).collect();
            shape.tube(&round, tint, tint);
            if ring + 1 < rings {
                for side in 0..sides {
                    let next = tint + 0.5 / gaps;
                    shape.tube(
                        &[at(ring, side as f32), at(ring + 1, side as f32)],
                        tint,
                        next,
                    );
                }
            }
        }
        shape
    }

    /// `arms` that wind outwards from the middle, `turns` times round, and come `depth` metres out of
    /// the plane of X and Y as they do: flat it is a pinwheel, deep it is a funnel.
    pub fn spiral(radius: f32, arms: u32, turns: f32, depth: f32, hue: f32) -> Self {
        let mut shape = Self::default();
        let steps = (turns * 36.0).ceil().max(8.0) as u32;
        for arm in 0..arms {
            let points: Vec<Vec3> = (0..=steps)
                .map(|i| {
                    let k = i as f32 / steps as f32;
                    let turn = (arm as f32 / arms as f32 + turns * k) * TAU;
                    // Wider and wider, as a snail's shell.
                    let out = radius * (0.04 + 0.96 * k * k.sqrt());
                    (Vec2::from_angle(turn) * out).extend(depth * k)
                })
                .collect();
            let tint = hue + 0.12 * arm as f32;
            shape.tube(&points, tint, tint + 0.45);
        }
        shape
    }

    /// `count` places on it far from one another, each with the colour of the tubes near it.
    fn lamps(&self, count: usize) -> Vec<(Vec3, [f32; 3])> {
        let mut places: Vec<Vec3> = Vec::with_capacity(count);
        // The outermost first, and then always the one that is farthest from all there are.
        let apart = |places: &[Vec3], p: Vec3| {
            (places.iter())
                .map(|q| q.distance_squared(p))
                .fold(f32::MAX, f32::min)
        };
        for _ in 0..count {
            let next = self.ends.iter().map(|end| end.pos).max_by(|a, b| {
                if places.is_empty() {
                    a.length_squared().total_cmp(&b.length_squared())
                } else {
                    apart(&places, *a).total_cmp(&apart(&places, *b))
                }
            });
            places.extend(next);
        }
        let mut sums = vec![([0.0; 3], 0.0_f32); places.len()];
        for end in &self.ends {
            let nearest = (places.iter().enumerate())
                .min_by(|(_, a), (_, b)| {
                    (a.distance_squared(end.pos)).total_cmp(&b.distance_squared(end.pos))
                })
                .map_or(0, |(i, _)| i);
            if let Some((sum, n)) = sums.get_mut(nearest) {
                for (k, part) in sum.iter_mut().enumerate() {
                    *part += end.color[k];
                }
                *n += 1.0;
            }
        }
        (places.into_iter().zip(sums))
            .map(|(at, (sum, n))| (at, sum.map(|part| part / n.max(1.0))))
            .collect()
    }

    /// Straight pieces it is made of: 80 bytes each on the graphics card.
    pub fn pieces(&self) -> usize {
        self.ends.len() / 2
    }
}

/// How a shape turns: round which axis of its own, and how many seconds it takes to go round once,
/// the other way round if there are fewer than none.
#[derive(Clone, Copy, Debug)]
pub struct Turns {
    /// The axis, in the shape's own directions.
    pub round: Vec3,
    /// Seconds for once round.
    pub seconds: f32,
}

#[derive(Clone, Debug)]
struct Hung {
    node: NodeId,
    rests: Quat,
    turns: Turns,
    angle: f32,
    lamps: Vec<Lamp>,
    dress: Vec<(NodeId, f32)>,
}

/// A light that hangs in a shape: where in it, and which of the scene's point lights it is.
#[derive(Clone, Debug)]
struct Lamp {
    at: Vec3,
    light: usize,
    bright: f32,
}

/// The neon of a room or a ride.
#[derive(Clone, Debug, Default)]
pub struct Neon {
    hung: Vec<Hung>,
    /// How much of its light and its pace it has, `0.0..=1.0`.
    lit: f32,
    /// The clock when it was last run.
    ran: Option<f32>,
}

impl Neon {
    /// Hangs `shape` at `place`, of tubes `thick` metres through. It is dark until [`Self::step`].
    pub fn hang(
        &mut self,
        scene: &mut Scene,
        shape: &Shape,
        thick: f32,
        place: Transform,
        turns: Turns,
    ) -> NodeId {
        let node = scene.add_lines(
            LineSegments::from_colored_vertices(shape.ends.clone())
                .with_name("neon")
                .with_width_world(thick)
                .with_glow(GLASS)
                .with_emissive(0.0)
                .with_transform(place),
        );
        self.hung.push(Hung {
            node,
            rests: place.rotation,
            turns: Turns {
                round: turns.round.normalize_or(Vec3::Y),
                seconds: turns.seconds.signum() * turns.seconds.abs().max(FASTEST),
            },
            angle: 0.0,
            lamps: Vec::new(),
            dress: Vec::new(),
        });
        node
    }

    /// Fastens `node`, which was added after it, to the shape last hung: it turns with it and is seen
    /// when it is. It shines `glow` when the tubes are fully lit, if that is more than nothing.
    pub fn dress(&mut self, scene: &mut Scene, node: NodeId, glow: f32) {
        if let Some(hung) = self.hung.last_mut() {
            scene.graph_mut().set_parent(node, Some(hung.node));
            if glow > 0.0 {
                hung.dress.push((node, glow));
            }
        }
    }

    /// Gives the shape last hung `count` lamps that go round with it, without shadows: each as bright
    /// as `bright` when it is fully lit, and felt up to `reach` metres away.
    pub fn shine(
        &mut self,
        scene: &mut Scene,
        shape: &Shape,
        count: usize,
        bright: f32,
        reach: f32,
    ) {
        let Some(hung) = self.hung.last_mut() else {
            return;
        };
        for (at, colour) in shape.lamps(count) {
            let mut lamp = PointLight::new(Vec3::ZERO, 0xff_ff_ff, 0.0, reach);
            lamp.color = colour;
            hung.lamps.push(Lamp {
                at,
                light: scene.add_point_light(lamp),
                bright,
            });
        }
    }

    /// Takes the lamps of [`Self::shine`] to where their shapes are now, as bright as the tubes are.
    /// [`Self::step`] does it; call it again after moving shapes, hiding them or changing their light.
    pub fn follow(&self, scene: &mut Scene) {
        for hung in self.hung.iter().filter(|hung| !hung.lamps.is_empty()) {
            let there = scene.graph().world_visible(hung.node);
            let lit = scene.lines_mut(hung.node).map_or(0.0, |t| t.emissive) / GLOW;
            let place = scene.world_matrix(hung.node);
            for lamp in &hung.lamps {
                if let Some(light) = scene.point_lights_mut().get_mut(lamp.light) {
                    light.position = place.transform_point3(lamp.at);
                    light.intensity = if there { lamp.bright * lit } else { 0.0 };
                }
            }
        }
    }

    /// Moves everything on by `dt` seconds, on the way to having `share` of its light and pace.
    pub fn step(&mut self, scene: &mut Scene, dt: f32, share: f32) {
        let far = share.clamp(0.0, 1.0) - self.lit;
        self.lit += far.clamp(-dt / GLIDES, dt / GLIDES);
        for hung in &mut self.hung {
            // Dim things go on turning: a light that stands still looks broken.
            let pace = 0.35 + 0.65 * self.lit;
            hung.angle = (hung.angle + dt * pace * TAU / hung.turns.seconds) % TAU;
            if let Some(place) = scene.transform_mut(hung.node) {
                place.rotation = hung.rests * Quat::from_axis_angle(hung.turns.round, hung.angle);
            }
            if let Some(tubes) = scene.lines_mut(hung.node) {
                tubes.emissive = GLOW * self.lit;
            }
            for &(node, glow) in &hung.dress {
                if let Some(glass) = scene.instanced_mesh_mut(node) {
                    glass.material.emissive = glow * self.lit;
                } else if let Some(stuff) = scene.material_mut(node) {
                    stuff.emissive = glow * self.lit;
                }
            }
        }
        self.follow(scene);
    }

    /// [`Self::step`] for an animator, which is told the time: up to `time`, all the way there at once
    /// the first time.
    pub fn run(&mut self, scene: &mut Scene, time: f32, share: f32) {
        let dt = match self.ran {
            Some(ran) => (time - ran).clamp(0.0, 0.25),
            None => {
                self.lit = share.clamp(0.0, 1.0);
                0.0
            }
        };
        self.ran = Some(time);
        self.step(scene, dt, share);
    }

    /// Whether it is there at all: tubes without light still cost what they are made of.
    pub fn show(&self, scene: &mut Scene, there: bool) {
        for hung in &self.hung {
            scene.set_visible(hung.node, there);
        }
    }

    /// How much of its light it has now.
    pub fn lit(&self) -> f32 {
        self.lit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    #[test]
    fn every_shape_fits_its_size_and_is_cheap() {
        let shapes = [
            ("cage", Shape::cage(3.0, 0.0), 3.0, 120..=120),
            (
                "lattice",
                Shape::lattice([4, 4, 4], 1.0, 0.0),
                3.5,
                300..=300,
            ),
            ("web", Shape::web(3.0, 14, 9, 0.0), 3.0, 300..=420),
            (
                "tunnel",
                Shape::tunnel(3.0, 4.0, 5, 12, 0.5, 0.0),
                3.7,
                108..=108,
            ),
            (
                "spiral",
                Shape::spiral(3.0, 3, 4.0, 1.0, 0.0),
                3.3,
                300..=440,
            ),
        ];
        for (name, shape, reach, pieces) in shapes {
            let far = (shape.ends.iter())
                .map(|end| end.pos.length())
                .fold(0.0, f32::max);
            assert!(far <= reach + 0.01 && far > reach * 0.8, "{name}: {far}");
            assert!(
                pieces.contains(&shape.pieces()),
                "{name}: {}",
                shape.pieces()
            );
            assert!(shape.ends.iter().all(|end| end.pos.is_finite()), "{name}");
        }
    }

    #[test]
    fn its_lamps_are_its_colours_and_go_round_with_it() {
        let mut scene = Scene::new();
        let mut neon = Neon::default();
        let turns = Turns {
            round: Vec3::Z,
            seconds: 20.0,
        };
        let shape = Shape::spiral(6.0, 3, 2.0, 0.0, 0.1);
        let place = Transform::from_translation(Vec3::new(0.0, 5.0, -9.0));
        neon.hang(&mut scene, &shape, 0.1, place, turns);
        neon.shine(&mut scene, &shape, 4, 30.0, 12.0);
        neon.step(&mut scene, TICK, 1.0);
        let first: Vec<PointLight> = scene.point_lights_mut().to_vec();
        assert_eq!(first.len(), 4);
        for (i, a) in first.iter().enumerate() {
            assert!(a.position.distance(place.position) < 6.1);
            assert!(a.color.iter().sum::<f32>() > 0.3 && a.intensity < 1.0);
            assert!(
                first[..i]
                    .iter()
                    .all(|b| a.position.distance(b.position) > 3.0)
            );
        }
        for _ in 0..600 {
            neon.step(&mut scene, TICK, 1.0);
        }
        for (a, b) in scene.point_lights_mut().iter().zip(&first) {
            assert!(a.position.distance(b.position) > 2.0, "it stands still");
            assert!((a.intensity - 30.0).abs() < 0.1);
        }
    }

    #[test]
    fn it_glides_and_never_hurries() {
        let mut scene = Scene::new();
        let mut neon = Neon::default();
        let turns = Turns {
            round: Vec3::Z,
            seconds: 0.5,
        };
        let web = Shape::web(3.0, 12, 6, 0.0);
        let node = neon.hang(&mut scene, &web, 0.05, Transform::default(), turns);
        let mut was = (0.0, Quat::IDENTITY);
        for tick in 0..1200 {
            // As restless a room as can be.
            neon.step(&mut scene, TICK, f32::from(u8::from(tick / 30 % 2 == 0)));
            let glow = scene.lines_mut(node).map_or(0.0, |tubes| tubes.emissive);
            let turn = scene
                .transform_mut(node)
                .map_or(was.1, |place| place.rotation);
            assert!(
                (glow - was.0).abs() <= GLOW * TICK / GLIDES + 1e-4,
                "it flashes"
            );
            assert!(
                turn.angle_between(was.1) <= TAU * TICK / FASTEST + 1e-3,
                "it hurries"
            );
            was = (glow, turn);
        }
    }
}
