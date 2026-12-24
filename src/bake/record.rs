//! What a light of 1936 was made of, in words, to lie beside it: its lamps, how much of today's light
//! is in it, and the shape of the room. A light that is shipped looks right for a room that has
//! changed since, but for a lamp that is no longer where the wall shows it. A test compares.

use std::fmt::Write as _;
use std::path::Path;

use relic::prelude::*;

use super::BakedLight;
use super::film::casters;
use crate::zone::BuildResult;

/// The record of the light of the lamps in `lit`, laid out as `day`, of which it has the share
/// `daylight`.
pub(super) fn of_lamps(lit: &Scene, daylight: f32, day: &BakedLight) -> String {
    let mut out = format!("daylight {daylight:.4}\n");
    let levels = day.rgba.as_chunks::<4>().0.iter().map(|t| f64::from(t[1]));
    let mean = levels.sum::<f64>() / f64::from((day.width * day.height).max(1));
    line(&mut out, "day", [f64::from(day.intensity), mean]);
    let bounds = day.volume_min.into_iter().chain(day.volume_max);
    line(&mut out, "probes", bounds.map(f64::from));
    for lamp in lit.spot_lights().iter().filter(|l| l.intensity > 0.0) {
        let numbers = (lamp.position.to_array().into_iter())
            .chain(lamp.direction.to_array())
            .chain(lamp.color)
            .chain([lamp.intensity, lamp.range, lamp.shadow_bias])
            .chain([lamp.inner_angle, lamp.outer_angle])
            .chain([f32::from(u8::from(lamp.cast_shadow))]);
        line(&mut out, "spot", numbers.map(f64::from));
    }
    for lamp in lit.point_lights().iter().filter(|l| l.intensity > 0.0) {
        let numbers = (lamp.position.to_array().into_iter())
            .chain(lamp.color)
            .chain([lamp.intensity, lamp.range]);
        line(&mut out, "point", numbers.map(f64::from));
    }
    laid_out(&mut out, day);
    line(&mut out, "shape", shape(lit, &casters(lit)));
    out
}

/// The record of the `light` of a model whose meshes `nodes` of `scene` wear it.
pub(super) fn of_model(scene: &Scene, nodes: &[NodeId], light: &BakedLight) -> String {
    let mut out = String::new();
    // By their numbers they get their light.
    let numbers = (scene.meshes().iter().enumerate())
        .filter(|(_, mesh)| nodes.contains(&mesh.node))
        .map(|(at, _)| at as f64);
    line(&mut out, "wear", numbers);
    laid_out(&mut out, light);
    line(&mut out, "shape", shape(scene, nodes));
    out
}

/// How many meshes `light` is for, which, and where they are in it.
fn laid_out(out: &mut String, light: &BakedLight) {
    let mut sums = [0.0_f64; 5];
    for (index, scale, offset) in &light.placements {
        let numbers = [f64::from(*index)]
            .into_iter()
            .chain(scale.iter().chain(offset).map(|n| f64::from(*n)));
        for (sum, number) in sums.iter_mut().zip(numbers) {
            *sum += number;
        }
    }
    let count = light.placements.len() as f64;
    line(out, "meshes", [count].into_iter().chain(sums));
}

/// How many corners the meshes `nodes` of `scene` have, and about where those are.
fn shape(scene: &Scene, nodes: &[NodeId]) -> [f64; 4] {
    let mut sums = [0.0_f64; 4];
    for mesh in scene.meshes().iter().filter(|m| nodes.contains(&m.node)) {
        let world = scene.world_matrix(mesh.node);
        for vertex in &mesh.geometry.to_mesh_data().vertices {
            let at = world.transform_point3(Vec3::from(vertex.pos)).abs();
            for (sum, number) in sums.iter_mut().zip([1.0, at.x, at.y, at.z]) {
                *sum += f64::from(number);
            }
        }
    }
    sums
}

fn line(out: &mut String, what: &str, numbers: impl IntoIterator<Item = f64>) {
    out.push_str(what);
    for number in numbers {
        // Writing to a string does not fail.
        let _ = write!(out, " {number:.4}");
    }
    out.push('\n');
}

/// Writes the `record` of the light called `name` beside it.
pub(super) fn write(folder: &Path, name: &str, record: &str) -> BuildResult<()> {
    let path = folder.join(format!("{name}.txt"));
    std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&path, record))
        .map_err(|e| format!("cannot write {}: {e}", path.display()).into())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::{BakeQuality, SecondLight};
    use super::*;
    use crate::files::Files;
    use crate::world::{LoadOptions, World, zone_index};

    /// Where the two records differ by more than another machine would make of it.
    fn differs(now: &str, then: &str) -> Option<String> {
        if now.lines().count() != then.lines().count() {
            return Some(format!("other lamps:\n{now}\nand not\n{then}"));
        }
        let other = |(a, b): &(&str, &str)| {
            let words = |line: &str| line.split(' ').map(str::to_owned).collect::<Vec<_>>();
            let (a, b) = (words(a), words(b));
            // Tracing the light of the day again gives almost the same.
            let most = if a[0] == "day" { 0.01 } else { 1e-5 };
            let near = |(a, b): (&String, &String)| match (a.parse::<f64>(), b.parse::<f64>()) {
                (Ok(a), Ok(b)) => (a - b).abs() <= 2e-4 + most * b.abs(),
                _ => a == b,
            };
            a.len() != b.len() || !a.iter().zip(&b).all(near)
        };
        (now.lines().zip(then.lines()).find(other)).map(|(a, b)| format!("{a}\nand not\n{b}"))
    }

    #[test]
    fn a_lamp_that_was_moved_is_noticed() {
        let mut scene = crate::zone::blank_scene(0);
        scene.add_point_light(PointLight::new(Vec3::Y, 0xffffff, 1.0, 10.0));
        let day = BakedLight {
            width: 1,
            height: 1,
            rgba: vec![9; 4],
            intensity: 1.0,
            bicubic: false,
            placements: vec![(0, [1.0; 2], [0.0; 2])],
            volume_min: [0.0; 3],
            volume_max: [1.0; 3],
            volume_counts: [2; 3],
            probes: Vec::new(),
        };
        let then = of_lamps(&scene, 0.5, &day);
        assert_eq!(differs(&then, &then), None);
        assert!(differs(&of_lamps(&scene, 0.4, &day), &then).is_some());
        scene.point_lights_mut()[0].position.y += 0.01;
        assert!(differs(&of_lamps(&scene, 0.5, &day), &then).is_some());
        scene.point_lights_mut()[0].intensity = 0.0;
        assert!(differs(&of_lamps(&scene, 0.5, &day), &then).is_some());
    }

    /// The asset files as `quest/run.sh` puts them together, without a copy of them.
    #[cfg(unix)]
    fn staged(folder: &Path) -> std::io::Result<()> {
        use std::os::unix::fs::symlink;
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        std::fs::create_dir_all(folder.join("bake"))?;
        for (from, to) in [
            ("assets", ""),
            ("web/bake", "bake"),
            ("quest/light", "bake"),
        ] {
            for entry in std::fs::read_dir(root.join(from))? {
                let entry = entry?;
                symlink(entry.path(), folder.join(to).join(entry.file_name()))?;
            }
        }
        Ok(())
    }

    /// If this fails, a room has changed since its light of 1936 was baked. Bake that again, as
    /// `quest/README.md` says.
    #[cfg(unix)]
    #[test]
    fn the_shipped_lights_of_1936_are_those_of_the_rooms() {
        let dir = std::env::temp_dir().join(format!("slidepark-record-{}", std::process::id()));
        staged(&dir.join("assets")).expect("staged");
        let shipped = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("quest/light");
        let mut records = 0;
        for room in ["house", "pier", "hotel", "miniature"] {
            World::load(&LoadOptions {
                quality: BakeQuality::Shipped,
                cache_dir: dir.join("cache"),
                only_zone: zone_index(room),
                max_texels: Some(64 * 64),
                files: Files::disk(&dir.join("assets")),
                second_light: SecondLight::Export(dir.join("now")),
                ..LoadOptions::default()
            })
            .expect("the room loads");
        }
        for entry in std::fs::read_dir(dir.join("now")).expect("records") {
            let path = entry.expect("a record").path();
            let name = path.file_name().expect("a name");
            let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
            let differs = differs(&read(&path), &read(&shipped.join(name)));
            assert!(
                differs.is_none(),
                "{name:?}: {}",
                differs.unwrap_or_default()
            );
            records += 1;
        }
        let lights = std::fs::read_dir(&shipped).expect("lights").flatten();
        let lights = lights.filter(|e| e.path().extension().is_some_and(|e| e == "bin"));
        assert_eq!(records, lights.count());
        let _ = std::fs::remove_dir_all(dir);
    }
}
