//! The neon of the Deep Sky (`crate::neon`): a funnel that winds up from the balloon stand to the hole
//! in her belly and one that winds down into her back, webs as large as houses that hang between the islands
//! further out, the ribbons that rise from the end of the jetty once she is to come there, and the wheel of stars
//! that opens round her when she wakes.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::plan;
use super::super::state::Sky;
use super::super::state::show::ease;
use super::sparks::{self, Spark};
use super::{ground, hash, unseen};
use crate::neon::{Neon, Shape, Turns};

/// Seconds it takes something to wake.
const WAKES: f32 = 4.0;

/// One that hangs far out: its tubes, and where they meet, so that a star can hang there.
struct Hung {
    /// Which of them it goes with: see [`Webs`].
    group: usize,
    shape: fn() -> (Shape, Vec<Vec3>),
    thick: f32,
    at: Vec3,
    /// Heading and pitch of its axis, radians.
    turned: (f32, f32),
    /// Seconds in which it goes round once, and by which far islands it is held if it does not.
    seconds: f32,
    held: &'static [usize],
}

/// Something that is tied to something does not go round.
const STILL: f32 = f32::INFINITY;

const FAR: [Hung; 5] = [
    // A pinwheel behind her, as wide as the park.
    Hung {
        group: 1,
        shape: || (winds((2.3, 58.0), 5, 2.4, 26.0, 0.02), Vec::new()),
        thick: 0.50,
        at: Vec3::new(-34.0, 44.0, -150.0),
        turned: (0.22, 0.30),
        seconds: 96.0,
        held: &[],
    },
    // The one she sails through, with whoever is on her back: it winds the way she goes.
    Hung {
        group: 2,
        shape: gate,
        thick: 0.26,
        at: Vec3::new(-28.0, 13.5, 44.0),
        turned: (-FRAC_PI_2, 0.06),
        seconds: 60.0,
        held: &[],
    },
    Hung {
        group: 0,
        shape: || cobweb(21.0, 17, 11),
        thick: 0.13,
        at: Vec3::new(58.0, 17.0, -44.0),
        turned: (-0.85, 0.12),
        seconds: STILL,
        held: &[2, 12, 16, 10, 0],
    },
    Hung {
        group: 0,
        shape: || cobweb(15.0, 13, 8),
        thick: 0.12,
        at: Vec3::new(88.0, 27.0, 35.0),
        turned: (-2.0, 0.3),
        seconds: STILL,
        held: &[18, 10, 7, 0, 22],
    },
    Hung {
        group: 0,
        shape: || cobweb(24.0, 15, 9),
        thick: 0.15,
        at: Vec3::new(-82.0, 25.0, 20.0),
        turned: (1.25, 0.06),
        seconds: STILL,
        held: &[5, 11, 17, 19, 1, 13],
    },
];

/// [`Shape::spiral`] with four times as many pieces: one stands close to these, or they fill the sky.
/// `from` one radius `to` another.
fn winds((from, to): (f32, f32), arms: u32, turns: f32, depth: f32, hue: f32) -> Shape {
    let steps = (turns * 110.0) as u32;
    let mut shape = Shape::default();
    for arm in 0..arms {
        let points: Vec<Vec3> = (0..=steps)
            .map(|i| {
                let k = i as f32 / steps as f32;
                let turn = (arm as f32 / arms as f32 + turns * k) * TAU;
                let out = from + (to - from) * k * k.sqrt();
                (Vec2::from_angle(turn) * out).extend(depth * k)
            })
            .collect();
        let tint = hue + 0.12 * arm as f32;
        shape.tube(&points, tint, tint + 0.45);
    }
    shape
}

/// A wheel with room in the middle for a whale: arms that wind out of a ring, and a star where each
/// begins and along it.
fn gate() -> (Shape, Vec<Vec3>) {
    const ARMS: u32 = 12;
    const INNER: f32 = 22.0;
    let mut shape = Shape::default();
    let mut joints = Vec::new();
    for arm in 0..ARMS {
        let on = |k: f32| {
            let turn = (arm as f32 / ARMS as f32 + 0.42 * k) * TAU;
            let out = INNER + 19.0 * k * k.sqrt();
            (Vec2::from_angle(turn) * out).extend(-16.0 * k)
        };
        let points: Vec<Vec3> = (0..=40).map(|i| on(i as f32 / 40.0)).collect();
        let tint = 0.78 + 0.5 * (arm as f32 / ARMS as f32 - 0.5).abs();
        shape.tube(&points, tint, tint + 0.35);
        joints.extend([0.0, 0.33, 0.66, 1.0].map(on));
    }
    for (k, wide) in [INNER, INNER + 0.9].into_iter().enumerate() {
        let round: Vec<Vec3> = (0..=96)
            .map(|i| (Vec2::from_angle(i as f32 / 96.0 * TAU) * wide).extend(0.5 * k as f32))
            .collect();
        shape.tube(&round, 0.80, 1.80);
    }
    (shape, joints)
}

/// [`Shape::web`] in the blue and violet of the whale, and where its threads meet.
fn cobweb(radius: f32, spokes: u32, rounds: u32) -> (Shape, Vec<Vec3>) {
    let mut shape = Shape::default();
    // No spider is exact.
    let angle = |s: u32| {
        let k = (s % spokes) as f32;
        (k + 0.22 * (k * 2.4).sin()) / spokes as f32 * TAU
    };
    let reach = |s: u32| radius * (0.9 + 0.1 * ((s % spokes) as f32 * 1.7).cos());
    let on = |s: u32, k: f32| Vec2::from_angle(angle(s)).extend(0.0) * reach(s) * k;
    let tint = |k: f32| 0.98 - 0.17 * k;
    for s in 0..spokes {
        shape.tube(&[Vec3::ZERO, on(s, 0.5), on(s, 1.0)], tint(0.0), tint(1.0));
    }
    let out = |step: u32| 0.94 - 0.86 * step as f32 / (rounds * spokes) as f32;
    let mut joints = vec![Vec3::ZERO];
    // Close to the middle the threads are short, and hardly sag.
    for step in 0..rounds * spokes {
        let (a, b) = (on(step, out(step)), on(step + 1, out(step + 1)));
        let sag = |k: f32| a.lerp(b, k) * (1.0 - 0.34 * k * (1.0 - k));
        let hue = tint(out(step));
        if out(step) < 0.62 {
            shape.tube(&[a, sag(0.5), b], hue, hue);
        } else {
            shape.tube(&[a, sag(0.33), sag(0.67), b], hue, hue);
        }
        joints.push(a);
    }
    (shape, joints)
}

/// What a web of so many metres that hangs at `place` is held by: two long threads to each of `to`, from where its
/// outermost knots nearest to that. `joints` are where its threads meet.
fn ties(shape: &mut Shape, joints: &[Vec3], place: Transform, to: &[Vec3]) {
    let wide = joints.iter().map(|at| at.length()).fold(0.0, f32::max);
    let rim = joints.iter().filter(|at| at.length() > 0.84 * wide);
    let back = place.rotation.inverse();
    for to in to {
        let there = back * (*to - place.position);
        let mut nearest: Vec<Vec3> = rim.clone().copied().collect();
        nearest.sort_by(|a, b| a.distance(there).total_cmp(&b.distance(there)));
        for from in nearest.iter().take(2) {
            let low = back * Vec3::NEG_Y * (from.distance(there) * 0.10);
            let line: Vec<Vec3> = (0..=PIECES)
                .map(|i| {
                    let k = i as f32 / PIECES as f32;
                    from.lerp(there, k) + low * (4.0 * k * (1.0 - k))
                })
                .collect();
            shape.tube(&line, 0.81, 0.98);
        }
    }
}

/// Of how many pieces a long thread is.
const PIECES: u32 = 6;

/// How much of the light of a thread is left `k` of the way along it in the sea, where the rocks that hold it by night
/// are not there: it goes out before it gets to where they would be.
fn runs_out(k: f32) -> f32 {
    (1.0 - k / 0.8).clamp(0.0, 1.0).powi(2)
}

/// How much of the light of what turns through the great cloud is left at the height `y`: it goes out over it, and is
/// not cut off by it.
fn over_the_cloud(y: f32) -> f32 {
    let k = ((y - plan::CLOUD - CLEARS.0) / CLEARS.1).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// How far over the top of the cloud that begins, and over how many metres it goes on.
const CLEARS: (f32, f32) = (1.5, 9.0);

/// The ribbons that rise from the end of the jetty: as high as a church tower, to be seen over every island.
fn beacon() -> (Shape, Vec<Vec3>) {
    const ARMS: u32 = 4;
    const STEPS: u32 = 72;
    const HIGH: f32 = 24.0;
    let mut shape = Shape::default();
    let mut joints = Vec::new();
    for arm in 0..ARMS {
        let on = |k: f32| {
            let turn = (arm as f32 / ARMS as f32 + 1.7 * k) * TAU;
            let out = 0.25 + 3.4 * k * k.sqrt();
            (Vec2::from_angle(turn) * out).extend(HIGH * k)
        };
        let points: Vec<Vec3> = (0..=STEPS).map(|i| on(i as f32 / STEPS as f32)).collect();
        // Gold, like her lamps and stars: everything else that glows out there is green, blue or pink.
        let tint = 0.355 + 0.02 * (arm % 2) as f32;
        shape.tube(&points, tint, tint + 0.02);
        joints.extend((1..=9).map(|i| on(i as f32 / 9.0)));
    }
    (shape, joints)
}

/// Everything that turns here.
pub struct Webs {
    /// Those that wake with her second star, with her last, and the one she goes through.
    far: [Neon; 3],
    /// The stars that hang in them, and in which.
    dew: Vec<(NodeId, usize)>,
    /// What is tied to something, with where its long threads begin in it, and whether they are drawn as in the sea.
    tied: Vec<(NodeId, usize)>,
    run_out: bool,
    /// What turns through the great cloud, and which of [`Self::far`] it is.
    dips: Vec<(NodeId, usize)>,
    funnels: Neon,
    /// What rises from the end of the jetty, and the stars in it.
    beacon: Neon,
    beads: NodeId,
    /// How far each of her stars has woken what goes with it, `0.0..=1.0`.
    awake: [f32; 3],
    /// How far the rest stands back while she is under way.
    aside: f32,
    wheel: NodeId,
    turn: f32,
    then: f32,
}

impl Webs {
    pub fn new(scene: &mut Scene) -> Self {
        let mut far = [Neon::default(), Neon::default(), Neon::default()];
        let (mut dew, mut tied, mut dips) = (Vec::new(), Vec::new(), Vec::new());
        let turns = |seconds: f32| Turns {
            round: Vec3::Z,
            seconds,
        };
        for (n, one) in FAR.iter().enumerate() {
            let (yaw, pitch) = one.turned;
            let place = Transform::from_translation(one.at)
                .with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch));
            let (mut shape, joints) = (one.shape)();
            let to: Vec<Vec3> = one.held.iter().map(|k| ground::rock(*k)).collect();
            let own = shape.pieces() * 2;
            ties(&mut shape, &joints, place, &to);
            let neon = &mut far[one.group];
            let node = neon.hang(scene, &shape, one.thick, place, turns(one.seconds));
            glow(scene, node);
            if one.held.is_empty() {
                dips.push((node, one.group));
            } else {
                tied.push((node, own));
            }
            if joints.is_empty() {
                continue;
            }
            let stars: Vec<Spark> = (joints.iter().enumerate())
                .map(|(k, at)| Spark {
                    at: *at,
                    size: one.thick * (5.0 + 9.0 * hash(k as u32, 720 + n as u32).powi(3)),
                    warm: 0.35 * hash(k as u32, 730 + n as u32),
                })
                .collect();
            let look = sparks::lit(0.0, 0.30, 0.35);
            let stars = scene.add(unseen(Geometry::custom(sparks::mesh(&stars)), look, "dew"));
            neon.dress(scene, stars, 0.0);
            dew.push((stars, one.group));
        }
        // The way of what rises off the stand, and of what runs through the beach.
        let mut funnels = Neon::default();
        for (hole, wide, long, hue) in [(plan::BELLY, 1.9, 6.6, 0.46), (plan::BACK, 1.7, 6.4, 0.34)]
        {
            let (own, out) = plan::hole(hole);
            let at = plan::ROOST.place(own) + out * 0.7;
            let place = Transform::from_translation(at)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, out));
            let shape = winds((wide * 0.04, wide), 3, 2.6, long, hue);
            let node = funnels.hang(scene, &shape, 0.026, place, turns(30.0));
            glow(scene, node);
        }
        let mut beacon_neon = Neon::default();
        let (shape, joints) = beacon();
        let place = Transform::from_translation(plan::MOUTH + Vec3::new(-1.3, -0.9, 0.0))
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, Vec3::Y));
        let node = beacon_neon.hang(scene, &shape, 0.14, place, turns(36.0));
        glow(scene, node);
        let stars: Vec<Spark> = (joints.iter().enumerate())
            .map(|(k, at)| Spark {
                at: *at,
                size: 0.9 + 1.1 * hash(k as u32, 760),
                warm: 0.7 + 0.3 * hash(k as u32, 761),
            })
            .collect();
        let look = sparks::lit(0.0, 0.30, 0.35);
        let beads = scene.add(unseen(
            Geometry::custom(sparks::mesh(&stars)),
            look,
            "beads",
        ));
        beacon_neon.dress(scene, beads, 0.0);
        let look = sparks::lit(0.0, 0.30, 0.45);
        let wheel = scene.add(unseen(
            Geometry::custom(sparks::mesh(&arms())),
            look,
            "her-wheel",
        ));
        Self {
            far,
            dew,
            tied,
            run_out: false,
            dips,
            funnels,
            beacon: beacon_neon,
            beads,
            awake: [0.0; 3],
            aside: 0.0,
            wheel,
            turn: 0.0,
            then: 0.0,
        }
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let galaxy = sky.show.galaxy();
        // Every star she gets wakes a part of the night, slowly.
        let lit = sky.lit();
        for (k, awake) in self.awake.iter_mut().enumerate() {
            let to = f32::from(u8::from(lit > k));
            *awake += (to - *awake).clamp(-dt / WAKES, dt / WAKES);
        }
        let [first, second, last] = self.awake.map(ease);
        // While she is under way nothing else is to be looked at.
        let aside = f32::from(u8::from(sky.show.under_way()));
        self.aside += (aside - self.aside) * (1.0 - (-dt * 0.8).exp());
        let calm = (if sky.wet { 0.42 } else { 0.50 }) * (1.0 - 0.6 * self.aside);
        let full = (0.62 + 0.38 * galaxy) * (1.0 - 0.6 * self.aside);
        for (webs, share) in self.far.iter_mut().zip([
            second * (calm + 0.2 * galaxy * (1.0 - self.aside)),
            last * galaxy * full,
            // It goes out as her mouth opens: from there on that is what there is to see.
            last * galaxy * 0.85 * (1.0 - sky.show.gape()),
        ]) {
            webs.run(scene, time, share);
            // Until they wake they would only cost what they are made of.
            webs.show(scene, webs.lit() > 0.0);
        }
        self.ends(scene, sky.wet);
        for (stars, group) in &self.dew {
            let much = self.far[*group].lit();
            scene.set_visible(*stars, much > 0.01);
            if let Some(shader) = scene.shader_mut(*stars) {
                shader.uniforms[0][0] = 0.9 * much;
            }
        }
        // They show the way in from the start, faintly; full light comes with the first star. Once she
        // has all of them there is nothing for them to lead to.
        let hint = 0.26 + 0.54 * first;
        self.funnels.run(scene, time, hint * (1.0 - galaxy));
        // Instead there is one where she comes to, from the moment she wakes until her mouth is what is seen.
        self.beacon.run(scene, time, sky.show.beckons());
        let much = self.beacon.lit();
        if let Some(shader) = scene.shader_mut(self.beads) {
            shader.uniforms[0][0] = 1.1 * much;
        }
        self.funnels.show(scene, self.funnels.lit() > 0.0);
        self.beacon.show(scene, much > 0.0);
        self.turn = (self.turn + dt * TAU / 150.0) % TAU;
        scene.set_visible(self.wheel, galaxy > 0.0);
        let berth = sky.berth();
        let opens = galaxy * galaxy * (3.0 - 2.0 * galaxy);
        if let Some(place) = scene.transform_mut(self.wheel) {
            // Its plane goes through her, a little tilted, and turns round her middle.
            place.position = berth.at;
            place.rotation = berth.turn
                * Quat::from_rotation_z(0.16)
                * Quat::from_rotation_x(0.08)
                * Quat::from_rotation_y(self.turn);
            place.scale = Vec3::splat(0.12 + 0.88 * opens);
        }
        if let Some(shader) = scene.shader_mut(self.wheel) {
            shader.uniforms[0][0] = 0.95 * opens;
        }
    }
}

impl Webs {
    /// Lets go out what would end in nothing: in the sea the long threads of the webs, by night whatever turns through
    /// the great cloud.
    fn ends(&mut self, scene: &mut Scene, wet: bool) {
        if std::mem::replace(&mut self.run_out, wet) != wet {
            for (node, own) in &self.tied {
                let Some(lines) = scene.lines_mut(*node) else {
                    continue;
                };
                for (n, end) in lines.vertices.iter_mut().skip(*own).enumerate() {
                    // Two ends to a piece, and the second of one is the first of the next.
                    let along = (n % (PIECES as usize * 2)).div_ceil(2) as f32 / PIECES as f32;
                    end.color[3] = if wet { runs_out(along) } else { 1.0 };
                }
            }
        }
        for (node, group) in &self.dips {
            if self.far[*group].lit() <= 0.0 {
                continue;
            }
            let place = scene.world_matrix(*node);
            if let Some(lines) = scene.lines_mut(*node) {
                for end in &mut lines.vertices {
                    let y = place.transform_point3(end.pos).y;
                    end.color[3] = if wet { 1.0 } else { over_the_cloud(y) };
                }
            }
        }
    }
}

fn glow(scene: &mut Scene, node: NodeId) {
    if let Some(lines) = scene.lines_mut(node) {
        lines.blend_mode = BlendMode::Additive;
        lines.depth_write = false;
    }
}

/// The stars of the wheel: two long arms and two short ones, warm within and blue at their ends, with
/// room in the middle for her.
pub fn arms() -> Vec<Spark> {
    (0..5200_u32)
        .map(|k| {
            let roll = |j: u32| hash(k, 700 + j);
            let arm = k % 4;
            let far = roll(1).powf(0.72);
            let reach = if arm % 2 == 0 { 74.0 } else { 52.0 };
            let r = 9.0 + reach * far;
            let spread = (roll(2) - 0.5) * (roll(3) * 1.5 + 0.12);
            let a = arm as f32 * FRAC_PI_2 + far * 3.7 + spread * (1.2 - 0.55 * far);
            let thick = 5.5 * (1.0 - far) + 1.3;
            let lifts = (roll(4) + roll(5) - 1.0) * thick;
            Spark {
                at: Vec3::new(a.cos() * r, lifts, a.sin() * r),
                size: 0.16 + 0.95 * roll(6).powi(6) + 0.10 * far,
                warm: ((1.0 - far) * 0.9 + 0.35 * (roll(7) - 0.5)).clamp(0.0, 1.0),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// In the sea nothing is left of a long thread before it ends, and of what turns through the great cloud nothing
    /// is left where it goes in.
    #[test]
    fn nothing_ends_in_nothing() {
        assert_eq!((runs_out(0.0), runs_out(1.0)), (1.0, 0.0));
        assert_eq!(over_the_cloud(plan::CLOUD), 0.0);
        assert_eq!(over_the_cloud(plan::CLOUD + 12.0), 1.0);
        let way = |light: fn(f32) -> f32, from: f32, long: f32| {
            (0..40).all(|k| {
                let at = |k: i32| light(from + long * k as f32 / 40.0);
                (at(k + 1) - at(k)).abs() < 0.08
            })
        };
        assert!(way(runs_out, 0.0, 1.0) && way(over_the_cloud, plan::CLOUD, 14.0));
    }
}
