use crate::{
    clear::clear_white,
    compose::{ComposeOptions, compose},
    cutout::Cutout,
    encode::{MAX_COLOURS, reduce_colours, webp_lossless},
    error::IllustrateError,
    label::cm_label,
    layer::DrawnLine,
    lines::{GapPick, LineSpec, NormEnds, Placement, Rule, SpotRef, place},
    spots::{SpotAnswer, accept},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::HashMap, path::Path};
#[derive(Deserialize)]
struct View {
    lines: Vec<LineSpec>,
}
#[derive(Deserialize)]
struct ValueInput {
    value: String,
    unit_dmm: Option<u32>,
}
fn options(args: &[String]) -> Result<HashMap<String, String>, IllustrateError> {
    let mut o = HashMap::new();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if key == "--no-numbers" {
            o.insert(key.clone(), String::new());
            i += 1;
            continue;
        }
        if !key.starts_with("--") || i + 1 >= args.len() {
            return Err(IllustrateError::BadInput(format!(
                "expected value for {key}"
            )));
        }
        o.insert(key.clone(), args[i + 1].clone());
        i += 2;
    }
    Ok(o)
}
fn path<'a>(o: &'a HashMap<String, String>, name: &str) -> Result<&'a Path, IllustrateError> {
    o.get(name)
        .map(Path::new)
        .ok_or_else(|| IllustrateError::BadInput(format!("missing {name}")))
}
fn load_json(path: &Path) -> Result<Value, IllustrateError> {
    serde_json::from_slice(&std::fs::read(path)?)
        .map_err(|e| IllustrateError::BadInput(format!("{}: {e}", path.display())))
}
fn validate(spec: &LineSpec) -> Result<(), IllustrateError> {
    match &spec.rule {
        Rule::Gap { at, pick } if !(*at > 0.0 && *at < 1.0) || matches!(pick, GapPick::Nth(0)) => {
            Err(IllustrateError::BadInput(format!(
                "line {}: gap at must be between 0 and 1, nth at least 1",
                spec.id
            )))
        }
        Rule::Spots {
            a: SpotRef::Floor,
            b: SpotRef::Floor,
        } => Err(IllustrateError::BadInput(format!(
            "line {}: both spots cannot be floor",
            spec.id
        ))),
        Rule::Extent | Rule::Gap { .. } if spec.direction == crate::lines::Direction::Aligned => {
            Err(IllustrateError::BadInput(format!(
                "line {}: aligned needs two spots",
                spec.id
            )))
        }
        _ => Ok(()),
    }
}
fn draw(o: &HashMap<String, String>) -> Result<(), IllustrateError> {
    let drawing_path = path(o, "--drawing")?;
    let view_path = path(o, "--view")?;
    let out_path = path(o, "--out")?;
    let rgb = image::open(drawing_path)?.to_rgb8();
    let cleared = clear_white(&rgb);
    let view: View = serde_json::from_value(load_json(view_path)?)
        .map_err(|e| IllustrateError::BadInput(format!("view: {e}")))?;
    let values: HashMap<String, ValueInput> = if let Some(p) = o.get("--values") {
        serde_json::from_value(load_json(Path::new(p))?)
            .map_err(|e| IllustrateError::BadInput(format!("values: {e}")))?
    } else {
        HashMap::new()
    };
    let human: HashMap<String, NormEnds> = if let Some(p) = o.get("--human") {
        serde_json::from_value(load_json(Path::new(p))?)
            .map_err(|e| IllustrateError::BadInput(format!("human: {e}")))?
    } else {
        HashMap::new()
    };
    let spots: Vec<SpotAnswer> = if let Some(p) = o.get("--spots") {
        let v = load_json(Path::new(p))?;
        serde_json::from_value(v.get("answer").cloned().unwrap_or(v))
            .map_err(|e| IllustrateError::BadInput(format!("spots: {e}")))?
    } else {
        Vec::new()
    };
    let model = accept(&cleared.silhouette, &spots);
    let mut lines = Vec::new();
    let mut report = Vec::new();
    for spec in view.lines {
        validate(&spec)?;
        let placement = place(
            &cleared.silhouette,
            &spec,
            &model,
            human.get(&spec.id).copied(),
        );
        let label = values
            .get(&spec.id)
            .and_then(|v| v.unit_dmm.and_then(|unit| cm_label(&v.value, unit)));
        let (placed, a, b, origin, unplaced) = match &placement {
            Placement::Placed(e) => (
                true,
                json!([e.a.0, e.a.1]),
                json!([e.b.0, e.b.1]),
                serde_json::to_value(e.origin).unwrap(),
                Value::Null,
            ),
            Placement::Unplaced(reason) => (
                false,
                Value::Null,
                Value::Null,
                Value::Null,
                json!(format!("{reason:?}")),
            ),
        };
        report.push(json!({"id":spec.id,"placed":placed,"a":a,"b":b,"origin":origin,"label":label,"unplaced":unplaced}));
        if values.contains_key(&spec.id) {
            lines.push(DrawnLine {
                highlight: o.get("--highlight") == Some(&spec.id),
                spec,
                placement,
                label,
                group: None,
                total: false,
            });
        }
    }
    let output = compose(
        &cleared.drawing,
        &lines,
        ComposeOptions {
            numbers: !o.contains_key("--no-numbers"),
            max_edge: 1600,
            frame: crate::compose::Frame::AsDrawn,
        },
    );
    let reduced = reduce_colours(&output, MAX_COLOURS);
    let bytes = webp_lossless(&reduced);
    std::fs::write(out_path, &bytes)?;
    if let Some(p) = o.get("--report") {
        std::fs::write(p,serde_json::to_vec_pretty(&json!({"width":reduced.width(),"height":reduced.height(),"bytes":bytes.len(),"lines":report})).unwrap())?;
    }
    Ok(())
}
pub fn run(args: &[String]) -> Result<(), IllustrateError> {
    let Some((command, rest)) = args.split_first() else {
        return Err(IllustrateError::BadInput(
            "expected draw, clear, or cutout".into(),
        ));
    };
    let o = options(rest)?;
    match command.as_str() {
        "draw" => draw(&o),
        "clear" => {
            let rgb = image::open(path(&o, "--drawing")?)?.to_rgb8();
            clear_white(&rgb).drawing.save(path(&o, "--out")?)?;
            Ok(())
        }
        "cutout" => {
            #[cfg(target_os = "macos")]
            {
                let cut = crate::vision::VisionCutout
                    .cut(path(&o, "--photo")?, &crate::choose::CutHint::default())?;
                cut.mask.to_gray().save(path(&o, "--out")?)?;
                Ok(())
            }
            #[cfg(not(target_os = "macos"))]
            {
                Err(IllustrateError::BadInput("cutout requires macOS".into()))
            }
        }
        _ => Err(IllustrateError::BadInput(format!(
            "unknown command {command}"
        ))),
    }
}
pub fn run_env() -> Result<(), IllustrateError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    run(&args)
}
