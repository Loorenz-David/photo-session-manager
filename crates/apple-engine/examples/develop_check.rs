//! `develop_check <RAW> <out dir> [--full]`: the owner's and the orchestrator's check of the Apple
//! engine on a real RAW (master plan native §7.4). Prints the engine identity, the RAW's facts and
//! the milliseconds of each step; writes `preview.jpg`, `mask.png` and, with `--full`, `full.jpg`
//! into the out dir. The RAW is only read.

#[cfg(target_os = "macos")]
fn main() {
    if let Err(error) = run() {
        eprintln!("develop_check: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("develop_check: the Apple engine needs macOS");
    std::process::exit(1);
}

#[cfg(target_os = "macos")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use psm_apple_engine::{AppleAnalysis, AppleEngine};
    use psm_core::domain::develop::{
        DevelopRequest, FinishRequest, Finished, FinishedPixels, RecipeLayers, RenderPurpose,
    };
    use psm_core::mechanisms::develop::{camera_key, resolve};
    use psm_core::ports::develop::{Analysis, DevelopEngine};
    use std::path::PathBuf;
    use std::time::Instant;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let full = args.iter().any(|arg| arg == "--full");
    let paths: Vec<&String> = args.iter().filter(|arg| *arg != "--full").collect();
    let [raw, out] = paths.as_slice() else {
        return Err("usage: develop_check <RAW> <out dir> [--full]".into());
    };
    let (raw, out) = (PathBuf::from(raw), PathBuf::from(out));
    std::fs::create_dir_all(&out)?;

    let engine = AppleEngine::new()?;
    let analysis = AppleAnalysis::new()?;
    let identity = engine.identity()?;
    println!("identity: {identity}");
    println!(
        "decoder: {}",
        identity["raw_decoder"].as_str().unwrap_or("?")
    );

    let step = |name: &str, started: Instant| {
        println!("{name}: {} ms", started.elapsed().as_millis());
    };
    let started = Instant::now();
    engine.warm_up()?;
    step("warm up", started);

    let started = Instant::now();
    let info = engine.raw_info(&raw)?;
    step("raw info", started);
    println!(
        "size: {} × {} · orientation {} · camera {} · f35 {:?} · as shot {:?} K / tint {:?}",
        info.width,
        info.height,
        info.orientation,
        camera_key(info.make.as_deref(), info.model.as_deref()),
        info.f35,
        info.as_shot_temperature,
        info.as_shot_tint,
    );

    let none = RecipeLayers::default();
    let recipe = resolve(
        &camera_key(info.make.as_deref(), info.model.as_deref()),
        None,
        [&none, &none, &none],
        None,
        identity.clone(),
        String::new(),
    );
    let render = |purpose: RenderPurpose, label: &str| -> Result<Finished, psm_core::Error> {
        let started = Instant::now();
        let frame = engine.develop(&DevelopRequest {
            raw: raw.clone(),
            recipe: recipe.clone(),
            purpose,
        })?;
        step(&format!("{label} develop"), started);
        let started = Instant::now();
        let finished = engine.finish(
            frame,
            &FinishRequest {
                recipe: recipe.clone(),
                studio_cleanup: "off".into(),
                purpose,
            },
        )?;
        step(&format!("{label} finish"), started);
        Ok(finished)
    };
    let save = |finished: &Finished, name: &str| -> Result<(), Box<dyn std::error::Error>> {
        let rgb: Vec<u8> = match &finished.pixels {
            FinishedPixels::Rgba8(values) => {
                values.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
            }
            FinishedPixels::Rgba16(values) => values
                .chunks(4)
                .flat_map(|p| [p[0], p[1], p[2]].map(|v| ((u32::from(v) + 128) / 257) as u8))
                .collect(),
        };
        let image =
            image::RgbImage::from_raw(finished.width, finished.height, rgb).ok_or("pixel count")?;
        image.save(out.join(name))?;
        println!("wrote {name} ({} × {})", finished.width, finished.height);
        Ok(())
    };

    let preview = render(RenderPurpose::Preview, "preview")?;
    save(&preview, "preview.jpg")?;
    let again = render(RenderPurpose::Preview, "preview (again)")?;
    println!(
        "preview repeats byte-equal: {}",
        again.pixels == preview.pixels
    );

    let started = Instant::now();
    let rendition = analysis.rendition(&raw)?;
    step("analysis rendition", started);
    let started = Instant::now();
    let mask = analysis.subject_mask(&rendition)?;
    step("subject mask", started);
    image::GrayImage::from_raw(mask.width, mask.height, mask.pixels.clone())
        .ok_or("mask pixel count")?
        .save(out.join("mask.png"))?;
    println!(
        "wrote mask.png ({} × {}, {} of {} pixels set)",
        mask.width,
        mask.height,
        mask.pixels.iter().filter(|value| **value != 0).count(),
        mask.pixels.len()
    );

    if full {
        let output = render(RenderPurpose::Output, "full size")?;
        save(&output, "full.jpg")?;
    }
    Ok(())
}
