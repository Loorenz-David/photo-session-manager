//! Class A: the recipe → RAW filter mapping and the engine identity, no framework call.

use crate::recipe;
use psm_apple_engine::params::{curve_at, curve_table, preview_size, raw_stage, scale_for, tonal};
use psm_apple_engine::{AppleEngine, DEVELOP_ENGINE_VERSION};
use psm_core::domain::develop::{ControlDefault, ControlKind, CurvePoint, RawInfo, RenderPurpose};
use psm_core::mechanisms::develop::{CONTROLS, validate_layers};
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

#[test]
fn ne7_c1a_defaults_translate_to_neutral() {
    let layer = recipe(&[]).develop;
    let p = tonal(&layer).unwrap();
    assert_eq!(p.exposure_ev, 0.0);
    assert_eq!(
        (
            p.contrast,
            p.brightness,
            p.highlights,
            p.shadows,
            p.black,
            p.white,
            p.saturation
        ),
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
    );
    assert_eq!(p.curves, std::array::from_fn::<_, 5, _>(|_| Vec::new()));
    assert_eq!(p.balance, [[0.0; 3]; 3]);
    assert!(p.editor.is_empty());
    assert_eq!(p.sharpening, (0.0, 1.0, 0.0));
}

#[test]
fn ne7_c1b_every_registered_extreme_has_a_mapping() {
    let neutral = tonal(&recipe(&[]).develop).unwrap();
    for spec in CONTROLS {
        if spec.id == "vibrance" {
            continue;
        }
        for extreme in [false, true] {
            let value = match spec.kind {
                ControlKind::Integer | ControlKind::OptionalInteger => {
                    json!(if extreme { spec.max } else { spec.min })
                }
                ControlKind::Curve => {
                    json!([{"x":0,"y":if extreme {1000}else{0}},{"x":250,"y":if extreme {1000}else{0}},{"x":500,"y":if extreme {0}else{1000}},{"x":750,"y":if extreme {1000}else{0}},{"x":1000,"y":if extreme {0}else{1000}}])
                }
                ControlKind::Wheel => {
                    json!({"shadows":[if extreme {100}else{-100},0,0],"midtones":[0,0,0],"highlights":[0,0,0]})
                }
                ControlKind::EditorRanges => {
                    json!([{"hue":if extreme {359}else{0},"shift":if extreme {180}else{-180},"saturation":if extreme {100}else{-100},"lightness":if extreme {100}else{-100}}])
                }
            };
            let p = tonal(&recipe(&[(spec.id, value)]).develop).unwrap();
            let neutral_extreme = matches!(spec.default, ControlDefault::Integer(default) if default == if extreme {spec.max}else{spec.min});
            if !neutral_extreme {
                assert_ne!(
                    p,
                    neutral,
                    "{} at {}",
                    spec.id,
                    if extreme { "max" } else { "min" }
                );
            }
            assert!(
                p.exposure_ev.is_finite()
                    && p.contrast.is_finite()
                    && p.editor.iter().all(|e| e.shift.is_finite())
            );
        }
        assert!(matches!(
            spec.default,
            ControlDefault::Null
                | ControlDefault::EmptyList
                | ControlDefault::ZeroWheel
                | ControlDefault::Integer(_)
        ));
    }
    let mut local = psm_core::domain::develop::RecipeLayers::default();
    local.subject.insert(
        "colour_balance".into(),
        json!({"shadows":[0,0,0],"midtones":[50,0,0],"highlights":[0,0,0]}),
    );
    local.background.insert(
        "colour_editor".into(),
        json!([{"hue":30,"shift":180,"saturation":0,"lightness":0}]),
    );
    validate_layers(&local).unwrap();
    let mut unknown = psm_core::domain::develop::Layer::new();
    unknown.insert("not_a_control".into(), json!(1));
    assert!(
        matches!(tonal(&unknown),Err(psm_core::Error::ControlOutOfRange(id)) if id=="not_a_control")
    );
}

#[test]
fn ne7_c1c_curve_table_is_monotone_and_hits_the_midpoint() {
    let identity = [CurvePoint { x: 0, y: 0 }, CurvePoint { x: 1000, y: 1000 }];
    let table = curve_table(&identity);
    for (i, v) in table.iter().enumerate() {
        assert!((v - i as f32 / 255.0).abs() <= 1e-6);
    }
    let raised = [
        CurvePoint { x: 0, y: 0 },
        CurvePoint { x: 500, y: 700 },
        CurvePoint { x: 1000, y: 1000 },
    ];
    let table = curve_table(&raised);
    assert!((curve_at(&raised, 0.5) - 0.7).abs() <= 1e-3);
    assert!(table.windows(2).all(|p| p[0] <= p[1]));
    assert!(table.iter().all(|v| (0.0..=1.0).contains(v)));
}
