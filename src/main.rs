//! `slidepark`: renders the current state of the demo to a PNG without opening a window.
//!
//! ```text
//! cargo run --release -- --out out/observatory.png
//! ```

mod observatory;

use std::error::Error;
use std::path::{Path, PathBuf};

use relic::prelude::*;

struct Args {
    out: PathBuf,
    width: u32,
    height: u32,
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let mut args = Args {
        out: PathBuf::from("out/observatory.png"),
        width: 1344,
        height: 756,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--out" => args.out = PathBuf::from(value()?),
            "--size" => {
                let v = value()?;
                let (w, h) = v.split_once('x').ok_or("--size expects WxH")?;
                args.width = w.parse::<u32>()?.max(1);
                args.height = h.parse::<u32>()?.max(1);
            }
            "-h" | "--help" => {
                println!("slidepark [--out PATH] [--size WxH]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    Ok(args)
}

fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), Box<dyn Error>> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = parse_args()?;
    let gpu = GpuContext::headless()?;
    let target = OffscreenTarget::new(
        &gpu.device,
        args.width,
        args.height,
        TargetFormats::default(),
    );
    let mut renderer = Renderer::new(&gpu.device, target.formats());

    let scene = observatory::build();
    let camera = observatory::camera(target.aspect());
    renderer.render(&gpu.device, &gpu.queue, &scene, &camera, &target);

    let rgba = target.read_rgba(&gpu.device, &gpu.queue)?;
    write_png(&args.out, target.width(), target.height(), &rgba)?;
    println!("wrote {}", args.out.display());
    Ok(())
}
