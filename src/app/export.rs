//! The native side of the web build: exporting what the browser needs that only a native run
//! can make (the final bakes, and the list of files the game reads), and playing a built site
//! from its folder to check it before it is deployed.

use std::path::Path;

use crate::app::boot::{self, FolderSource, Park, SOUND_GROUP, Start};
use crate::audio::Bank;
use crate::bake::BakeQuality;
use crate::files::Files;
use crate::render::write_png;
use crate::world::{LoadOptions, Part, World};
use crate::zone::BuildResult;

/// The file list's name inside the export folder.
pub const FILE_LIST: &str = "files.txt";

/// Builds the whole park at final quality from `assets/`, writes every scene's bake to
/// `<dir>/bake/<name>.{png,bin}` and the files the game reads, grouped by the scene that
/// reads each first, to `<dir>/files.txt`.
pub fn export_web(dir: &Path) -> BuildResult<()> {
    let files = Files::default().record();
    let options = LoadOptions {
        quality: BakeQuality::Final,
        files: files.clone(),
        export: Some(dir.to_path_buf()),
        ..LoadOptions::default()
    };
    World::load(&options)?;
    files.set_group(SOUND_GROUP);
    Bank::load(&files)?;

    let reads = files.reads();
    let mut list = String::from(
        "# Written by `cargo run --release -- --export-web web`: every file the game reads, in\n\
         # load order, after the scene (or `sound`) that reads it first. Paths under bake/ are\n\
         # in this folder; the rest are under assets/.\n",
    );
    let groups = Part::all()
        .map(Part::name)
        .chain(std::iter::once(SOUND_GROUP));
    for group in groups {
        for read in reads.iter().filter(|r| r.group == group) {
            list.push_str(&format!("{group}\t{}\n", read.path));
        }
        for ext in ["bin", "png"] {
            let rel = format!("bake/{group}.{ext}");
            if dir.join(&rel).is_file() {
                list.push_str(&format!("{group}\t{rel}\n"));
            }
        }
    }
    let path = dir.join(FILE_LIST);
    std::fs::write(&path, list).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    println!(
        "export: {} files and the bakes listed in {}",
        reads.len(),
        path.display()
    );
    Ok(())
}

/// Bytes read from a site folder per frame: a quick but visible loading screen.
const SITE_BYTES_PER_FRAME: u64 = 6_000_000;

/// Plays a built site from its folder in a window, through the loading screen.
pub fn play_site(site: &Path, start: Start, vsync: bool) -> BuildResult<()> {
    let source = FolderSource::open(site, SITE_BYTES_PER_FRAME)?;
    boot::app(Box::new(source), start)?
        .vsync(vsync)
        .args(Vec::new())
        .try_run()
        .map_err(Into::into)
}

/// Frame step of the headless loading capture, seconds.
const STEP: f64 = 1.0 / 30.0;

/// Runs the loading screen over a built site headlessly and writes a frame to `out` every
/// few loading steps, then frames of the curtain lifting off the title.
pub fn loading_shots(site: &Path, out: &Path, start: Start, size: (u32, u32)) -> BuildResult<()> {
    use rune::tooling::HeadlessStepperConfig;

    let source = FolderSource::open(site, SITE_BYTES_PER_FRAME * 4)?;
    let config = HeadlessStepperConfig {
        size: Some((size.0 as f32, size.1 as f32)),
        scale: 1.0,
        gpu_timestamps: false,
        ..HeadlessStepperConfig::default()
    };
    let mut stepper = boot::app(Box::new(source), start)?.headless_stepper(config)?;
    let mut count = 0;
    let mut save =
        |stepper: &mut rune::tooling::HeadlessStepper<Park>, name: &str| -> BuildResult<()> {
            count += 1;
            let frame = stepper.read_rgba_buffer()?;
            let path = out.join(format!("{count:02}-{name}.png"));
            write_png(&path, frame.width, frame.height, &frame.bytes)?;
            println!("{}", path.display());
            Ok(())
        };
    let mut frame = 0_u32;
    loop {
        stepper.step_by(STEP)?;
        frame += 1;
        let failure = match stepper.state() {
            Park::Loading(loading) => loading.failure().map(str::to_owned),
            Park::Playing { .. } => break,
            Park::Lost { .. } => Some("the graphics device was lost".to_owned()),
        };
        if let Some(why) = failure {
            save(&mut stepper, "failed")?;
            return Err(why.into());
        }
        if frame % 4 == 1 {
            save(&mut stepper, "loading")?;
        }
    }
    for index in 0..8 {
        save(&mut stepper, &format!("start-{index}"))?;
        for _ in 0..6 {
            stepper.step_by(STEP)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assets::Assets;
    use crate::audio::cue::Sound;
    use crate::zone::BuildCtx;
    use crate::zones::ZONES;

    /// The web build ships what `web/files.txt` lists and nothing else, so a room, a sound or a
    /// picture added since the last export would be missing in the browser alone.
    #[test]
    fn the_web_build_knows_every_room_and_every_sound() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let list = std::fs::read_to_string(root.join("web").join(FILE_LIST)).expect("a file list");
        let rows: Vec<(&str, &str)> = list
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split_once('\t').expect("a group and a path"))
            .collect();
        let mut wrong = Vec::new();
        for (_, path) in &rows {
            let folder = if path.starts_with("bake/") {
                "web"
            } else {
                "assets"
            };
            if !root.join(folder).join(path).is_file() {
                wrong.push(format!("{path} is listed and not there"));
            }
        }
        let listed = |group: &str, path: &str| rows.contains(&(group, path));
        let mut assets = Assets::new().with_max_texels(Some(64));
        for zone in &ZONES {
            let missing = |ext| !listed(zone.name, &format!("bake/{}.{ext}", zone.name));
            if !missing("bin") && !missing("png") {
                continue;
            }
            // Some rooms are lit by their lamps alone, and have no light to ship.
            let mut ctx = BuildCtx {
                assets: &mut assets,
                dir: zone.name,
            };
            if (zone.build)(&mut ctx).expect("a room").bake.enabled {
                wrong.push(format!("no light of '{}'", zone.name));
            }
        }
        for sound in Sound::ALL {
            let (stem, variants) = sound.file();
            let names = match variants {
                0 => vec![format!("audio/{stem}.")],
                n => (1..=n).map(|k| format!("audio/{stem}_{k}.")).collect(),
            };
            for name in names {
                if !rows
                    .iter()
                    .any(|row| row.0 == SOUND_GROUP && row.1.starts_with(&name))
                {
                    wrong.push(format!("no {name}*"));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "run `cargo run --release -- --export-web web`: {wrong:#?}"
        );
    }
}
