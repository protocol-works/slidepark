//! Whoever lives behind one of the doors, in 1936 only: the door opens a little, somebody in a hat
//! looks out at what is coming, thinks better of it, and politely shuts it again.

use relic::prelude::*;

use super::super::line::Line;
use super::super::look;
use super::{GROUND, HALF, PITCH, fittings, sunk, turned};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::{Bearing, Dress, Figure, Hat, Manner, Posture};

/// How far off the rider is, in metres, when the door starts to open and is open, and when it
/// starts to shut and is shut.
const OPENS: (f32, f32) = (13.5, 9.5);
const SHUTS: (f32, f32) = (4.4, 2.2);
/// How far it opens, in radians.
const AJAR: f32 = 0.72;
/// How far the guest stands out of the wall, looking out and gone.
const OUT: (f32, f32) = (0.14, -0.40);

pub(super) struct Guest {
    figure: Figure,
    /// The guest in the corridor as if it had never been turned.
    manner: Manner,
    leaf: NodeId,
    room: NodeId,
    lamp: usize,
    then: f32,
}

/// Where the door is along the corridor.
fn along() -> f32 {
    fittings::OPENS as f32 * PITCH
}

/// How far the door is open with the rider that far off.
fn open(ahead: f32) -> f32 {
    smooth(OPENS.0, OPENS.1, ahead) * (1.0 - smooth(SHUTS.0, SHUTS.1, ahead))
}

impl Guest {
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        stuff: &Stuff,
        line: &Line,
    ) -> BuildResult<Self> {
        let light = include_str!("light.wgsl");
        let look = super::shaped(
            look::shader(line, &format!("{light}{}", include_str!("fittings.wgsl"))),
            line.length(),
        )
        .with_texture(
            0,
            look::picture(scene, ctx, "reel_door.jpg", TexKind::Color)?,
        )
        .with_texture(
            1,
            look::picture(scene, ctx, "reel_numbers.png", TexKind::Data)?,
        )
        .with_texture(
            2,
            look::picture(scene, ctx, "reel_wainscot_albedo.jpg", TexKind::Color)?,
        )
        .with_double_sided(true);
        let leaf = scene.add(
            Mesh::from_shader(Geometry::custom(fittings::leaf()), look)
                .with_name("guest-door")
                .with_cast_shadow(false)
                .with_pickable(false),
        );
        // The room behind it is a picture of a room: nobody gets a longer look.
        let (wide, high) = fittings::LEAF;
        let mut parts = Parts::new();
        parts.card(
            Vec3::new(0.0, high * 0.5, 0.006),
            Vec3::X * wide,
            Vec3::Y * high,
            [0.0, 0.0, 1.0, 1.0],
        );
        let mut mesh = parts.mesh();
        for v in &mut mesh.vertices {
            v.pos = place(Vec3::from(v.pos)).to_array();
        }
        let room = line.put(
            scene,
            mesh,
            look::shader(line, ROOM_WGSL).with_double_sided(true),
            "guest-room",
        );
        let manner = Manner::new(place(Vec3::Z * OUT.1), 0.0, Bearing::Standing);
        let dress = Dress {
            hat: Hat::Cloche,
            coat: 0xb98a7c,
            felt: 0xd8c096,
        };
        let figure = Figure::new(scene, stuff, dress, &manner);
        let lamp = scene.point_lights().len();
        let at = line
            .transform(turn_with(place(Vec3::new(0.1, 1.7, 0.55))))
            .position;
        scene.add_point_light(PointLight::new(at, 0xffd29a, 0.0, 2.6));
        let mut guest = Self {
            figure,
            manner,
            leaf,
            room,
            lamp,
            then: 0.0,
        };
        guest.step(scene, line, -20.0, 0.0);
        Ok(guest)
    }

    pub(super) fn step(&mut self, scene: &mut Scene, line: &Line, x: f32, time: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let ahead = along() - x;
        let open = if scene.film.is_some() {
            open(ahead)
        } else {
            0.0
        };
        let there = open > 0.0;
        scene.set_visible(self.room, there);
        for node in self.figure.nodes() {
            scene.set_visible(node, there);
        }
        if let Some(lamp) = scene.point_lights_mut().get_mut(self.lamp) {
            lamp.intensity = 2.4 * open;
        }
        // The hinge is on the far side, so nobody rides into the edge of the door.
        let hinge = line.transform(turn_with(place(Vec3::X * -0.5 * fittings::LEAF.0)));
        if let Some(transform) = scene.transform_mut(self.leaf) {
            transform.position = hinge.position;
            transform.rotation = hinge.rotation
                * Quat::from_rotation_x(turned(along()))
                * Quat::from_rotation_y(std::f32::consts::PI - AJAR * open);
        }
        if !there {
            return;
        }
        // Out after the door, and back before it.
        let out = smooth(0.35, 1.0, open);
        let feet = place(Vec3::new(0.05, 0.0, OUT.1 + (OUT.0 - OUT.1) * out));
        self.manner.stand_at(feet, 0.0);
        self.manner.watch(Some(Vec3::new(x, 0.0, 0.0)));
        self.manner.bow(0.16 * out);
        self.manner.step(dt);
        let own = self.manner.posture();
        let turn = line.transform(Vec3::ZERO).rotation * Quat::from_rotation_x(turned(along()));
        let there = |(at, way): (Vec3, Quat)| (line.transform(turn_with(at)).position, turn * way);
        self.figure.pose(
            scene,
            &Posture {
                bearing: own.bearing,
                body: there(own.body),
                hat: there(own.hat),
                upper: there(own.upper),
                fore: there(own.fore),
                palm: own.palm,
            },
        );
    }
}

/// A point of the wall at the door (`x` to the right for whoever faces it, `z` out from it) in the
/// corridor as if it had never been turned.
fn place(p: Vec3) -> Vec3 {
    Vec3::new(along() - p.x, GROUND + p.y, HALF - p.z)
}

/// Turned with the corridor at the door: all of it alike, so that nobody is bent.
fn turn_with(p: Vec3) -> Vec3 {
    Quat::from_rotation_x(turned(along())) * (p - Vec3::Y * sunk(along()))
}

/// A lamp on a night table, a striped wall, and the end of a bed.
const ROOM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv;
    let lamp = length((p - vec2<f32>(0.30, 0.42)) * vec2<f32>(0.86, 2.06));
    let glow = 1.0 / (1.0 + lamp * lamp * 7.0);
    let stripe = 0.86 + 0.14 * smoothstep(0.3, 0.7, abs(fract(p.x * 9.0) - 0.5) * 2.0);
    var c = vec3<f32>(0.80, 0.56, 0.34) * stripe * glow * 1.25;
    c = mix(c, vec3<f32>(0.10, 0.055, 0.03) * (0.6 + glow), smoothstep(0.700, 0.705, p.y));
    let bed = step(0.50, p.x) * smoothstep(0.61, 0.62, p.y + 0.03 * sin(p.x * 9.0)) * smoothstep(0.86, 0.85, p.y);
    c = mix(c, vec3<f32>(0.75, 0.68, 0.56) * glow * (0.8 + 0.3 * sin(p.x * 40.0 + p.y * 12.0)), bed);
    let shade = slot((p - vec2<f32>(0.30, 0.42)) * vec2<f32>(0.86, 2.06), vec2<f32>(0.085, 0.07), 0.02);
    c = mix(c, vec3<f32>(1.0, 0.76, 0.46) * 1.2, smoothstep(0.004, -0.004, shade));
    let foot = slot((p - vec2<f32>(0.30, 0.53)) * vec2<f32>(0.86, 2.06), vec2<f32>(0.02, 0.13), 0.01);
    c = mix(c, vec3<f32>(0.25, 0.16, 0.08) * glow, smoothstep(0.004, -0.004, foot));
    return vec4<f32>(c, 1.0);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_door_is_shut_before_anybody_is_there() {
        assert_eq!(open(20.0), 0.0);
        assert!(open(7.5) > 0.99);
        assert_eq!(open(2.1), 0.0);
    }
}
