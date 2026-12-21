//! Class C: a real RAW outside the repository (`PSM_APPLE_TESTS=1`, `PSM_TEST_RAW=<file>`).
//! Rule 13: nothing here names a camera model, a file name or a pixel value of the photo.

use crate::{recipe, test_raw};
use psm_apple_engine::{AppleAnalysis, AppleEngine};
use psm_core::domain::develop::{
    DevelopRequest, FinishRequest, Finished, FinishedPixels, LinearFrame, MaskInput, RenderPurpose,
    ResolvedBaseline, ResolvedRecipe,
};
use psm_core::mechanisms::develop::camera_key;
use psm_core::ports::develop::{Analysis, DevelopEngine};
use serde_json::json;
use std::path::Path;

fn develop(raw: &Path, recipe: &ResolvedRecipe, purpose: RenderPurpose) -> LinearFrame {
    AppleEngine::new()
        .unwrap()
        .develop(&DevelopRequest {
            raw: raw.to_path_buf(),
            recipe: recipe.clone(),
            purpose,
        })
        .unwrap()
}

fn render(raw: &Path, recipe: &ResolvedRecipe, purpose: RenderPurpose) -> Finished {
    let frame = develop(raw, recipe, purpose);
    AppleEngine::new()
        .unwrap()
        .finish(
            frame,
            &FinishRequest {
                recipe: recipe.clone(),
                studio_cleanup: "off".into(),
                purpose,
                mask: None,
                warp: None,
            },
        )
        .unwrap()
}

/// The largest difference between two finished renders, per channel value.
fn max_difference(a: &Finished, b: &Finished) -> u32 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    match (&a.pixels, &b.pixels) {
        (FinishedPixels::Rgba8(a), FinishedPixels::Rgba8(b)) => a
            .iter()
            .zip(b)
            .map(|(x, y)| u32::from(x.abs_diff(*y)))
            .max()
            .unwrap(),
        (FinishedPixels::Rgba16(a), FinishedPixels::Rgba16(b)) => a
            .iter()
            .zip(b)
            .map(|(x, y)| u32::from(x.abs_diff(*y)))
            .max()
            .unwrap(),
        _ => panic!("the two renders have different depths"),
    }
}

fn look() -> ResolvedRecipe {
    recipe(&[("exposure", json!(31)), ("temperature", json!(4500))])
}

#[test]
fn ne3_c5a_raw_info_reads_the_cameras_facts() {
    let Some(raw) = test_raw() else { return };
    let info = AppleEngine::new().unwrap().raw_info(&raw).unwrap();
    assert_ne!(
        camera_key(info.make.as_deref(), info.model.as_deref()),
        "UNKNOWN"
    );
    assert!(info.f35.is_some_and(|f35| f35 > 0.0), "f35 {:?}", info.f35);
    assert!((1..=8).contains(&info.orientation));
    assert!(
        info.as_shot_temperature.is_some_and(|kelvin| kelvin > 0.0),
        "as shot {:?}",
        info.as_shot_temperature
    );
}

#[test]
fn ne3_c5b_preview_is_2560_on_the_long_edge() {
    let Some(raw) = test_raw() else { return };
    let info = AppleEngine::new().unwrap().raw_info(&raw).unwrap();
    let preview = render(&raw, &recipe(&[]), RenderPurpose::Preview);
    let (long, short) = (info.width.max(info.height), info.width.min(info.height));
    let expected_short = (2560.0 * f64::from(short) / f64::from(long)).round() as u32;
    assert_eq!(preview.width.max(preview.height), 2560);
    assert_eq!(preview.width.min(preview.height), expected_short);
    assert_eq!(preview.width > preview.height, info.width > info.height);
    let FinishedPixels::Rgba8(pixels) = &preview.pixels else {
        panic!("a preview is 8-bit")
    };
    assert_eq!(pixels.len(), (preview.width * preview.height * 4) as usize);
}

#[test]
fn ne3_c5c_output_frame_is_the_native_size() {
    let Some(raw) = test_raw() else { return };
    let info = AppleEngine::new().unwrap().raw_info(&raw).unwrap();
    let frame = develop(&raw, &recipe(&[]), RenderPurpose::Output);
    assert_eq!((frame.width, frame.height), (info.width, info.height));
}

#[test]
fn ne3_c6a_one_recipe_renders_the_same_twice() {
    let Some(raw) = test_raw() else { return };
    let first = render(&raw, &look(), RenderPurpose::Preview);
    let second = render(&raw, &look(), RenderPurpose::Preview);
    assert!(max_difference(&first, &second) <= 1);
    drop((first, second));
    let first = render(&raw, &look(), RenderPurpose::Output);
    let second = render(&raw, &look(), RenderPurpose::Output);
    assert!(matches!(first.pixels, FinishedPixels::Rgba16(_)));
    // L9: 1 level of 8 bits is 257 of 16 bits.
    assert!(max_difference(&first, &second) <= 257);
}

#[test]
fn ne3_c6b_another_exposure_renders_differently() {
    let Some(raw) = test_raw() else { return };
    let at_31 = render(&raw, &look(), RenderPurpose::Preview);
    let at_32 = render(
        &raw,
        &recipe(&[("exposure", json!(32)), ("temperature", json!(4500))]),
        RenderPurpose::Preview,
    );
    assert_ne!(at_31.pixels, at_32.pixels);
}

#[test]
fn ne3_c6c_the_baseline_matrix_reaches_the_develop() {
    let Some(raw) = test_raw() else { return };
    let without = render(&raw, &look(), RenderPurpose::Preview);
    let mut with = look();
    with.baseline = Some(ResolvedBaseline {
        matrix: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        lut_digest: None,
        tone_curve: vec![],
    });
    let with = render(&raw, &with, RenderPurpose::Preview);
    assert_ne!(without.pixels, with.pixels);
}

#[test]
fn ne3_c7a_the_subject_mask_repeats() {
    let Some(raw) = test_raw() else { return };
    let analysis = AppleAnalysis::new().unwrap();
    let first = analysis.rendition(&raw).unwrap();
    let first_mask = analysis.subject_mask(&first).unwrap();
    let second = analysis.rendition(&raw).unwrap();
    let second_mask = analysis.subject_mask(&second).unwrap();
    assert_eq!(first_mask.pixels, second_mask.pixels);
    assert_eq!(
        (first_mask.width, first_mask.height),
        (first.width, first.height)
    );
    assert_eq!(first.width.max(first.height), 2560);
    assert!(first_mask.pixels.iter().any(|value| *value != 0));
}

#[test]
fn ne7_c8a_adjusted_raw_repeats_within_one_eight_bit_level() {
    let Some(raw) = test_raw() else { return };
    let mut recipe = recipe(&[
        (
            "curve_rgb",
            json!([{"x":0,"y":0},{"x":500,"y":650},{"x":1000,"y":1000}]),
        ),
        (
            "colour_balance",
            json!({"shadows":[0,0,0],"midtones":[20,0,-10],"highlights":[0,0,0]}),
        ),
        (
            "colour_editor",
            json!([{"hue":30,"shift":10,"saturation":20,"lightness":0}]),
        ),
    ]);
    recipe.subject.insert("contrast".into(), json!(25));
    let mut matched = vec![0.0; 30];
    matched[1] = 1.0;
    matched[12] = 1.0;
    matched[23] = 1.0;
    recipe.matched = Some(matched);
    let analysis = AppleAnalysis::new().unwrap();
    let rendition = analysis.rendition(&raw).unwrap();
    let mask = analysis.subject_mask(&rendition).unwrap();
    let request = FinishRequest {
        recipe: recipe.clone(),
        studio_cleanup: "off".into(),
        purpose: RenderPurpose::Preview,
        mask: Some(MaskInput {
            analysis_key: "real-raw-test".into(),
            mask,
        }),
        warp: None,
    };
    let engine = AppleEngine::new().unwrap();
    let first = engine
        .finish(develop(&raw, &recipe, RenderPurpose::Preview), &request)
        .unwrap();
    let second = engine
        .finish(develop(&raw, &recipe, RenderPurpose::Preview), &request)
        .unwrap();
    assert!(max_difference(&first, &second) <= 1);
}
