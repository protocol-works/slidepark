//! What is on, as pieces of scenery that stand in the beam one behind the other: painted card, cut
//! out along its outline, and moved the way stagehands move it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::line::Line;
use super::{HALF, LENS, LENS_HIGH, PIT, Show};
use crate::interact::kit::Parts;
use crate::links::meshkit::smooth;

/// A part of the picture with the pieces: left, top, right, bottom.
type Part = [f32; 4];

const WAVES: Part = [0.0, 0.0, 0.6543, 0.2222];
const PIER: Part = [0.0, 0.2539, 0.6543, 0.5767];
const BOAT: Part = [0.0, 0.6006, 0.6543, 0.7529];
const LIGHT: Part = [0.6641, 0.0, 0.8862, 0.3164];
const MOON: Part = [0.6641, 0.5664, 0.9141, 0.8164];
const CLOUDS: [Part; 2] = [
    [0.6641, 0.3223, 0.9961, 0.4219],
    [0.6641, 0.4395, 0.9961, 0.5386],
];
const DOME: Part = [0.0020, 0.0020, 0.4980, 0.4980];
const PIANO: Part = [0.5020, 0.0020, 0.9609, 0.4946];
const BALUSTRADE: Part = [0.0, 0.5078, 0.6543, 0.6851];
const PALM: Part = [0.6836, 0.5176, 0.9429, 0.9961];
const HILL: Part = [0.0, 0.0, 0.6543, 0.3237];
const TRAM: Part = [0.0, 0.3906, 0.6543, 0.6724];
const BALL: Part = [0.6641, 0.3906, 0.9961, 0.7227];
const DAY_CLOUDS: [Part; 2] = [
    [0.6641, 0.0, 0.9961, 0.0762],
    [0.6641, 0.1270, 0.9961, 0.1978],
];

/// How a piece moves. Places are `x` along the straight, `y` up and `z` to the right.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Stands(Vec3),
    /// Swings about its place, so far to the side and up, once in so many seconds.
    Sways {
        at: Vec3,
        by: Vec2,
        every: f32,
        rolls: f32,
    },
    /// Turns about the middle of the beam, so many radians a second, from an angle on.
    Turns {
        x: f32,
        from: f32,
        rate: f32,
    },
    /// Goes round it at a distance and stays upright.
    Rounds {
        x: f32,
        far: f32,
        from: f32,
        rate: f32,
    },
    /// Stands closed before the rider and is drawn aside, so far, as they come.
    Parts {
        at: Vec3,
        aside: f32,
    },
    /// Goes across on `z`, while the rider goes from one place to the other. It rolls if it has a
    /// radius, and comes down by so much.
    Crosses {
        at: Vec2,
        z: (f32, f32),
        while_at: (f32, f32),
        radius: f32,
        falls: f32,
    },
}

/// The middle of whatever turns about the rider.
const HUB: f32 = LENS_HIGH;

impl Way {
    /// Where it is, and how far it is turned about the way of the ride, for a rider at `x` and at
    /// that `time`.
    fn place(self, x: f32, time: f32) -> (Vec3, f32) {
        match self {
            Self::Stands(at) => (at, 0.0),
            Self::Sways {
                at,
                by,
                every,
                rolls,
            } => {
                let t = time / every * TAU + at.x * 0.9 + at.z;
                let off = Vec3::new(0.0, by.y * (t * 1.31 + 0.7).sin(), by.x * t.sin());
                (at + off, rolls * (t * 0.83 + 1.1).sin())
            }
            Self::Turns { x, from, rate } => (Vec3::new(x, HUB, 0.0), from + rate * time),
            Self::Rounds { x, far, from, rate } => {
                let (s, c) = (from + rate * time).sin_cos();
                (Vec3::new(x, HUB + far * c, far * s), 0.0)
            }
            Self::Parts { at, aside } => {
                let open = smooth(15.0, 4.5, at.x - x);
                (at + Vec3::Z * aside * open, 0.0)
            }
            Self::Crosses {
                at,
                z,
                while_at,
                radius,
                falls,
            } => {
                let k = ((x - while_at.0) / (while_at.1 - while_at.0)).clamp(0.0, 1.0);
                let across = z.0 + (z.1 - z.0) * k;
                let roll = if radius > 0.0 { across / radius } else { 0.0 };
                (Vec3::new(at.x, at.y - falls * k, across), roll)
            }
        }
    }

    /// Where along the straight it stands.
    fn along(self) -> f32 {
        match self {
            Self::Stands(at) | Self::Sways { at, .. } | Self::Parts { at, .. } => at.x,
            Self::Turns { x, .. } | Self::Rounds { x, .. } => x,
            Self::Crosses { at, .. } => at.x,
        }
    }
}

/// A piece of scenery.
pub(super) struct Cut {
    node: NodeId,
    way: Way,
    /// Whether a row of seats would stand in it.
    seats: bool,
}

impl Cut {
    /// Whether there is no room for a row of seats at `x`.
    pub(super) fn stands_at(&self, x: f32) -> bool {
        self.seats && (self.way.along() - x).abs() < 0.42
    }
}

/// Puts every piece where it is for a rider at `x`.
pub(super) fn step(scene: &mut Scene, line: &Line, cuts: &[Cut], x: f32, time: f32) {
    for cut in cuts {
        let (at, roll) = cut.way.place(x, time);
        let place = line.transform(at);
        if let Some(transform) = scene.transform_mut(cut.node) {
            transform.position = place.position;
            transform.rotation = place.rotation * Quat::from_rotation_x(roll);
        }
    }
}

/// Collects the pieces as they are made.
struct Shop<'a> {
    scene: &'a mut Scene,
    line: &'a Line,
    /// Of these the shader knows how bright they are, how much the lamp behind them shows at their
    /// edges, and which way the picture is up.
    look: &'a dyn Fn(f32, f32) -> ShaderMaterial,
    cuts: Vec<Cut>,
    nodes: &'a mut Vec<NodeId>,
}

impl Shop<'_> {
    fn hang(&mut self, mesh: MeshData, way: Way, (gain, rim): (f32, f32), seats: bool) {
        let (at, roll) = way.place(0.0, 0.0);
        let mut place = self.line.transform(at);
        place.rotation *= Quat::from_rotation_x(roll);
        let node = self.scene.add(
            Mesh::from_shader(Geometry::custom(mesh), (self.look)(gain, rim))
                .with_name("cut-out")
                .with_transform(place)
                .with_cast_shadow(false)
                .with_pickable(false),
        );
        self.nodes.push(node);
        self.cuts.push(Cut { node, way, seats });
    }

    /// A card across the beam, `wide` metres, standing on its place.
    fn card(&mut self, part: Part, wide: f32, way: Way, look: (f32, f32)) {
        self.hang(card(part, wide, 0.0), way, look, false);
    }
}

/// A card `wide` metres across whose lower edge is `sunk` metres under its place; a negative width
/// shows it the other way round.
fn card(part: Part, wide: f32, sunk: f32) -> MeshData {
    // The pictures are square.
    let high = wide.abs() * (part[3] - part[1]) / (part[2] - part[0]);
    let part = if wide < 0.0 {
        [part[2], part[1], part[0], part[3]]
    } else {
        part
    };
    let mut parts = Parts::new();
    parts.card(
        Vec3::Y * (high * 0.5 - sunk),
        Vec3::Z * wide.abs(),
        Vec3::Y * high,
        part,
    );
    parts.mesh()
}

/// A ring from `inner` to `outer`, with `part` round it `times` times, every other time the other
/// way round so that it has no joints; its top edge is inside.
fn ring(part: Part, (inner, outer): (f32, f32), times: u32) -> MeshData {
    let mut parts = Parts::new();
    for k in 0..times {
        let (a, b) = (k as f32 / times as f32, (k + 1) as f32 / times as f32);
        parts.sheet(1, 14, |u, v| {
            let turn = (a + (b - a) * v) * TAU;
            let r = outer + (inner - outer) * u;
            let across = if k % 2 == 0 { v } else { 1.0 - v };
            let uv = [
                part[0] + (part[2] - part[0]) * across,
                part[3] + (part[1] - part[3]) * u,
            ];
            (Vec3::new(0.0, r * turn.cos(), r * turn.sin()), uv)
        });
    }
    parts.mesh()
}

/// Builds what is on. `art` is the picture with the pieces and the one with their outlines.
pub(super) fn build(
    scene: &mut Scene,
    line: &Line,
    show: Show,
    shared: &dyn Fn(&str) -> ShaderMaterial,
    art: (TextureId, TextureId),
    nodes: &mut Vec<NodeId>,
) -> Vec<Cut> {
    let look = |gain: f32, rim: f32| {
        shared(include_str!("cuts.wgsl"))
            .with_uniform(7, [gain, rim, 0.0, 0.0])
            .with_texture(0, art.0)
            .with_texture(1, art.1)
            .transparent()
            .with_double_sided(true)
    };
    let mut shop = Shop {
        scene,
        line,
        look: &look,
        cuts: Vec::new(),
        nodes,
    };
    match show {
        Show::Pier => pier(&mut shop),
        Show::Hotel => hotel(&mut shop),
        Show::Miniature => miniature(&mut shop),
    }
    shop.cuts
}

/// Rows of cardboard sea that swing against each other, the pier along one side, and over it all
/// the moon on its wire.
fn pier(shop: &mut Shop<'_>) {
    for i in 0..8_u32 {
        let x = 11.6 + i as f32 * 4.4;
        for side in [-1.0_f32, 1.0] {
            let at = Vec3::new(
                x + 0.1 * side,
                PIT - 0.8 + 0.06 * (i % 3) as f32,
                side * 4.1,
            );
            let way = Way::Sways {
                at,
                by: Vec2::new(0.42 * side, 0.10),
                every: 4.6,
                rolls: 0.012,
            };
            let wide = if i % 2 == 0 { -5.8 } else { 5.8 };
            shop.hang(card(WAVES, wide, 0.0), way, (0.82, 0.9), true);
        }
        // Lower, so that the trolley goes over it.
        let way = Way::Sways {
            at: Vec3::new(x + 0.35, PIT - 1.25, 0.0),
            by: Vec2::new(-0.6, 0.05),
            every: 5.3,
            rolls: 0.0,
        };
        shop.hang(card(WAVES, 5.8, 0.0), way, (0.70, 0.8), false);
    }
    let long = 7.6;
    for i in 0..4_u32 {
        let high = long * (PIER[3] - PIER[1]) / (PIER[2] - PIER[0]);
        let part = if i % 2 == 0 {
            PIER
        } else {
            [PIER[2], PIER[1], PIER[0], PIER[3]]
        };
        let mut parts = Parts::new();
        parts.card(Vec3::Y * high * 0.5, Vec3::X * long, Vec3::Y * high, part);
        let at = Vec3::new(13.5 + (i as f32 + 0.5) * long, PIT + 0.35, -4.75);
        shop.hang(parts.mesh(), Way::Stands(at), (1.0, 0.12), false);
    }
    let floats = |at: Vec3, by: Vec2, rolls: f32| Way::Sways {
        at,
        by,
        every: 6.5,
        rolls,
    };
    let up = |x, y, z| Vec3::new(x, y, z);
    shop.card(
        BOAT,
        3.3,
        floats(up(20.8, -1.32, 2.75), Vec2::new(0.25, 0.09), 0.07),
        (0.9, 0.8),
    );
    shop.card(
        BOAT,
        -2.7,
        floats(up(38.4, -1.25, -2.4), Vec2::new(0.2, 0.09), 0.07),
        (0.9, 0.8),
    );
    shop.card(LIGHT, 2.5, Way::Stands(up(34.2, -1.55, 4.0)), (1.05, 0.8));
    shop.card(
        MOON,
        2.5,
        floats(up(29.0, 1.3, 1.9), Vec2::new(0.10, 0.03), 0.03),
        (1.25, 0.4),
    );
    let mut wire = Parts::new();
    wire.card(
        Vec3::Y * 1.2,
        Vec3::Z * 0.012,
        Vec3::Y * 2.4,
        [0.27, 0.55, 0.28, 0.56],
    );
    shop.hang(
        wire.mesh(),
        Way::Stands(up(29.0, 3.75, 1.9)),
        (0.3, 0.0),
        false,
    );
    for (i, at) in [
        up(15.5, 2.3, 2.7),
        up(18.4, 3.0, -2.4),
        up(24.4, 2.5, -1.9),
        up(32.6, 2.9, 3.6),
        up(36.6, 2.2, -2.9),
        up(41.0, 2.7, 1.9),
    ]
    .into_iter()
    .enumerate()
    {
        let wide = if i % 3 == 0 { -3.7 } else { 3.4 };
        shop.card(
            CLOUDS[i % 2],
            wide,
            floats(at, Vec2::new(0.35, 0.05), 0.0),
            (0.85, 1.0),
        );
    }
}

/// A stairwell that turns: ring after ring of balustrade, palms that grow in from all sides, pianos
/// that go round, and the glass dome about the lens.
fn hotel(shop: &mut Shop<'_>) {
    for i in 0..8_u32 {
        let way = Way::Turns {
            x: 11.5 + i as f32 * 4.4,
            from: i as f32 * 0.7,
            rate: if i % 2 == 0 { 0.30 } else { -0.24 },
        };
        shop.hang(ring(BALUSTRADE, (2.35, 3.75), 4), way, (1.15, 0.12), true);
    }
    for i in 0..9_u32 {
        let gap = i / 3;
        let x = 14.0 + gap as f32 * 8.8 + 0.35 * (i % 3) as f32;
        let way = Way::Turns {
            x,
            from: i as f32 * TAU / 3.0 + gap as f32,
            rate: if gap % 2 == 0 { -0.36 } else { 0.32 },
        };
        // It stands on the inside of a wheel.
        let mut palm = card(PALM, 1.35, 0.0);
        for v in &mut palm.vertices {
            v.pos[1] -= 3.9;
        }
        shop.hang(palm, way, (1.15, 0.22), false);
    }
    for (i, x) in [14.9_f32, 19.0, 23.7, 32.2, 40.9].into_iter().enumerate() {
        let way = Way::Rounds {
            x,
            far: 2.95,
            from: 0.9 + i as f32 * 1.9,
            rate: if i % 2 == 0 { 0.34 } else { -0.38 },
        };
        let mut piano = card(PIANO, 2.0, 0.0);
        for v in &mut piano.vertices {
            v.pos[1] -= 1.0;
        }
        shop.hang(piano, way, (1.4, 0.7), false);
    }
    // Its own hole is small; here the glass starts at the rim of the lens.
    let glass = Show::Hotel.glass() - 2.1;
    let mut dome = Parts::new();
    let (inner, outer) = (LENS + 0.12, HALF + 0.4);
    dome.sheet(1, 72, |u, v| {
        let (turn, r) = (v * TAU, outer + (inner - outer) * u);
        let far = 1.0 + (0.17 - 1.0) * u;
        let (s, c) = turn.sin_cos();
        let middle = [(DOME[0] + DOME[2]) * 0.5, (DOME[1] + DOME[3]) * 0.5];
        let half = (DOME[2] - DOME[0]) * 0.5 * 0.985;
        (
            Vec3::new(0.0, r * c, r * s),
            [middle[0] + half * far * s, middle[1] - half * far * c],
        )
    });
    let mesh = dome.mesh();
    shop.hang(
        mesh,
        Way::Turns {
            x: glass,
            from: 0.0,
            rate: 0.06,
        },
        (0.95, 0.0),
        false,
    );
}

/// The model park, drawn apart: hills like the flats of a stage, clouds of cotton wool, the tram
/// across the way and the ball after it.
fn miniature(shop: &mut Shop<'_>) {
    for i in 0..4_u32 {
        let x = 11.4 + i as f32 * 3.7;
        for side in [-1.0_f32, 1.0] {
            let wide = 5.6 + 0.2 * i as f32;
            let at = Vec3::new(
                x + 0.3 * side,
                PIT - 0.2 + 0.05 * i as f32,
                side * (wide * 0.5 - 0.7),
            );
            let way = Way::Parts {
                at,
                aside: side * 1.75,
            };
            shop.hang(card(HILL, -side * wide, 0.0), way, (1.0, 0.7), true);
        }
    }
    let across = |at, z, while_at, radius, falls| Way::Crosses {
        at,
        z,
        while_at,
        radius,
        falls,
    };
    // Both are gone before anybody gets there.
    shop.card(
        TRAM,
        4.6,
        across(Vec2::new(20.6, -1.25), (-7.5, 9.5), (4.5, 16.8), 0.0, 0.0),
        (1.05, 0.8),
    );
    let mut ball = card(BALL, 2.5, 0.0);
    for v in &mut ball.vertices {
        v.pos[1] -= 1.25;
    }
    shop.hang(
        ball,
        across(Vec2::new(24.4, 1.1), (9.5, -8.5), (7.5, 20.6), 1.25, 1.3),
        (1.1, 0.8),
        false,
    );
    for (i, at) in [
        Vec3::new(13.2, 2.4, -2.3),
        Vec3::new(16.8, 3.0, 2.2),
        Vec3::new(20.4, 2.5, -2.9),
        Vec3::new(23.6, 2.9, 1.6),
    ]
    .into_iter()
    .enumerate()
    {
        let way = Way::Sways {
            at,
            by: Vec2::new(0.3, 0.04),
            every: 9.0,
            rolls: 0.0,
        };
        let wide = if i % 2 == 0 { -3.6 } else { 3.2 };
        shop.card(DAY_CLOUDS[i % 2], wide, way, (0.95, 0.9));
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::{BACK, LINKS};
    use super::*;
    use crate::assets::Assets;
    use crate::zone::BuildCtx;

    /// Whatever swings, turns or rolls: when the rider gets to it, it is out of their way.
    #[test]
    fn every_piece_lets_the_rider_by() {
        for (index, show) in BACK
            .into_iter()
            .zip([Show::Pier, Show::Hotel, Show::Miniature])
        {
            let mut assets = Assets::new();
            let mut ctx = BuildCtx {
                assets: &mut assets,
                dir: "links",
            };
            let link = (LINKS[index].build)(&mut ctx).expect("the ride builds");
            let mut scene = link.scene;
            let straight = if show == Show::Miniature { 57.0 } else { 63.0 };
            let line = Line::find(&link.rail, straight);
            let mut nodes = Vec::new();
            let plain = |_: &str| ShaderMaterial::from_fragment("");
            let ids: Vec<TextureId> = (0..2)
                .map(|_| scene.add_texture(Texture2D::solid_rgba8([255; 4], true)))
                .collect();
            let cuts = build(
                &mut scene,
                &line,
                show,
                &plain,
                (ids[0], ids[1]),
                &mut nodes,
            );
            assert!(cuts.len() > 10);
            for cut in &cuts {
                let entry = scene
                    .meshes()
                    .iter()
                    .find(|m| m.node == cut.node)
                    .expect("it is there");
                let mesh = entry.geometry.to_mesh_data();
                let x = cut.way.along();
                for k in 0..160 {
                    let time = k as f32 * 0.37;
                    let (at, roll) = cut.way.place(x - 0.1, time);
                    let world = Mat4::from_rotation_translation(Quat::from_rotation_x(roll), at);
                    for (y, z) in [
                        (-0.84, 0.0),
                        (-0.6, 0.5),
                        (-0.6, -0.5),
                        (0.0, 0.4),
                        (0.0, -0.4),
                        (0.6, 0.0),
                    ] {
                        let ray = Ray::new(Vec3::new(x - 1.0, y, z), Vec3::X);
                        let hit = mesh
                            .raycast_world(&ray, world, true)
                            .is_some_and(|h| h.distance < 2.0);
                        // The pier stands along the way, not across it.
                        assert!(!hit, "{show:?}: a piece at {x} m is in the way at {time} s");
                    }
                }
            }
        }
    }
}
