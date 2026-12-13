//! `--icons DIR`: renders the web app's icons ([`crate::hud::icon`]) headlessly with Rune, one
//! PNG per size the page and its manifest link.

use std::path::Path;

use rune::tooling::HeadlessStepperConfig;
use rune::{App, AppSpec, Cx, El};

use crate::app::window::FONTS;
use crate::hud::icon::{self, ICONS, Icon};
use crate::render::write_png;
use crate::zone::BuildResult;

fn view(icon: &Icon, _: &mut Cx<Icon>) -> El {
    icon::view(icon)
}

/// Writes every icon into `out`.
pub fn write(out: &Path) -> BuildResult<()> {
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for icon in ICONS {
        let side = icon.size as f32;
        let mut spec = AppSpec::without_init("slidepark icon", (side, side), view);
        spec.fonts = &FONTS;
        spec.families = ("Inter Variable", "IBM Plex Mono");
        let config = HeadlessStepperConfig {
            size: Some((side, side)),
            scale: 1.0,
            gpu_timestamps: false,
            ..HeadlessStepperConfig::default()
        };
        let mut stepper = App::new(spec).with_state(icon).headless_stepper(config)?;
        stepper.step_by(0.1)?;
        let frame = stepper.read_rgba_buffer()?;
        let path = out.join(icon.file);
        write_png(&path, frame.width, frame.height, &frame.bytes)?;
        println!("{}  ({} px)", path.display(), icon.size);
    }
    Ok(())
}
