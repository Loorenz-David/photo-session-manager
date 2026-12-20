//! Class A: the recipe → RAW filter mapping and the engine identity, no framework call.

use crate::recipe;
use psm_apple_engine::params::{preview_size, raw_stage, scale_for};
use psm_apple_engine::{AppleEngine, DEVELOP_ENGINE_VERSION};
use psm_core::domain::develop::{RawInfo, RenderPurpose};
use psm_core::ports::develop::DevelopEngine;
use serde_json::json;

fn info(width: u32, height: u32) -> RawInfo {
    RawInfo {
        width,
        height,
        orientation: 1,
        make: Some("SONY".into()),
        model: Some("ILCE-7RM5".into()),
        f35: Some(30.0),
        as_shot_temperature: Some(4788.0),
        as_shot_tint: Some(-3.6),
    }
}

#[test]
fn ne3_c1a_raw_stage_maps_recipe_units() {
    let recipe = recipe(&[
        ("exposure", json!(31)),
        ("temperature", json!(4500)),
        ("tint", json!(-20)),
    ]);
    assert!(recipe.baseline.is_none());
    let params = raw_stage(&recipe, &info(9504, 6336), RenderPurpose::Preview);
    assert_eq!(params.exposure_ev, 31.0_f32 / 100.0);
    assert_eq!(params.temperature, Some(4500.0_f32));
    assert_eq!(params.tint, Some(-2.0_f32));
    assert_eq!(params.decoder, "8");
    assert!(params.lens_correction);
    assert!(!params.draft);
}

#[test]
fn ne3_c1b_absent_white_balance_is_as_shot() {
    let recipe = recipe(&[("exposure", json!(31))]);
    assert_eq!(recipe.develop["temperature"], json!(null));
    assert_eq!(recipe.develop["tint"], json!(null));
    let params = raw_stage(&recipe, &info(9504, 6336), RenderPurpose::Preview);
    assert_eq!(params.temperature, None);
    assert_eq!(params.tint, None);
}

#[test]
fn ne3_c1c_preview_and_output_geometry() {
    let native = (9504, 6336);
    assert_eq!(
        scale_for(RenderPurpose::Preview, native),
        2560.0_f32 / 9504.0_f32
    );
    assert_eq!(preview_size(native), (2560, 1707));
    assert_eq!(scale_for(RenderPurpose::Output, native), 1.0_f32);
    let recipe = recipe(&[]);
    let preview = raw_stage(&recipe, &info(9504, 6336), RenderPurpose::Preview);
    assert_eq!(
        (preview.scale, preview.size),
        (2560.0_f32 / 9504.0_f32, (2560, 1707))
    );
    let output = raw_stage(&recipe, &info(9504, 6336), RenderPurpose::Output);
    assert_eq!((output.scale, output.size), (1.0_f32, (9504, 6336)));
}

#[test]
fn ne3_c1d_portrait_preview_size() {
    assert_eq!(preview_size((6336, 9504)), (1707, 2560));
    let params = raw_stage(&recipe(&[]), &info(6336, 9504), RenderPurpose::Preview);
    assert_eq!(params.size, (1707, 2560));
}

#[cfg(target_os = "macos")]
#[test]
fn ne3_c2a_identity_is_the_adapters() {
    let identity = AppleEngine::new().unwrap().identity().unwrap();
    let os_build = std::process::Command::new("sw_vers")
        .arg("-buildVersion")
        .output()
        .expect("sw_vers");
    let os_build = String::from_utf8(os_build.stdout).unwrap();
    assert!(!os_build.trim().is_empty());
    assert_eq!(
        identity,
        json!({
            "adapter": DEVELOP_ENGINE_VERSION,
            "raw_decoder": "8",
            "vision": "VNGenerateForegroundInstanceMaskRequest@1",
            "os_build": os_build.trim(),
        })
    );
}
