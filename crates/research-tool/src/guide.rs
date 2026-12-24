//! Developer import for the per-item-type Dimension guide until its Settings screen ships.
use psm_core::{
    domain::dimension_guide::{
        DimensionGuide, DrawnAt, GuideDimension, GuideLine, GuideLineSpec, GuideView,
    },
    mechanisms::template::type_key,
    ports::store::Store,
    services::dimension_guide::DimensionGuideService,
};
use psm_infra::{paths::AppPaths, sqlite::store::SqliteStore};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io::Write, path::PathBuf};

#[derive(Deserialize, Serialize)]
struct FileGuide {
    dimensions: Vec<FileDimension>,
    views: Vec<FileView>,
}
#[derive(Deserialize, Serialize)]
struct FileDimension {
    key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
    #[serde(default = "yes")]
    required: bool,
}
fn yes() -> bool {
    true
}
#[derive(Deserialize, Serialize)]
struct FileView {
    name: String,
    shot: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    detail_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    drawn_at: Option<DrawnAt>,
    lines: Vec<FileLine>,
}
#[derive(Deserialize, Serialize)]
struct FileLine {
    dimension: String,
    #[serde(flatten)]
    spec: GuideLineSpec,
}

pub fn run(args: &[String], out: &mut dyn Write) -> Result<(), String> {
    let command = args.first().ok_or("guide command missing")?;
    let mut data_dir = None;
    let mut item_type = None;
    let mut file = None;
    let mut words = args[1..].iter();
    while let Some(word) = words.next() {
        let value = words
            .next()
            .ok_or_else(|| format!("{word} needs a value"))?;
        match word.as_str() {
            "--data-dir" => data_dir = Some(PathBuf::from(value)),
            "--item-type" => item_type = Some(value.clone()),
            "--file" => file = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {word}")),
        }
    }
    let data_dir = data_dir.ok_or("--data-dir is required")?;
    let item_type = item_type.ok_or("--item-type is required")?;
    let paths = AppPaths::for_dir(data_dir);
    paths.create().map_err(|e| e.to_string())?;
    let store = SqliteStore::open(&paths).map_err(|e| e.to_string())?;
    let service = DimensionGuideService::new(&store);
    let output = if command == "guide-set" {
        let file = file.ok_or("--file is required")?;
        let input: FileGuide =
            serde_json::from_slice(&std::fs::read(&file).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let eligible: std::collections::HashSet<_> = service
            .fields()
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|field| field.key)
            .collect();
        for dimension in &input.dimensions {
            if !eligible.contains(&dimension.key) {
                return Err(format!(
                    "dimension key {} is not a Dimension field",
                    dimension.key
                ));
            }
        }
        let previous = service.get(&item_type).map_err(|e| e.to_string())?;
        let template = store
            .template_get(&type_key(&item_type))
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("no shooting template for {item_type}"))?;
        let shots: HashMap<_, _> = template
            .containers
            .iter()
            .map(|container| (container.shoot_no, container.id))
            .collect();
        let mut guide = DimensionGuide::empty(&item_type);
        for (index, dimension) in input.dimensions.iter().enumerate() {
            let id = previous
                .dimensions
                .iter()
                .find(|old| old.attribute_key == dimension.key)
                .map(|old| old.id)
                .unwrap_or(-(index as i64 + 1));
            guide.dimensions.push(GuideDimension {
                id,
                item_type: item_type.clone(),
                position: index as i64,
                attribute_key: dimension.key.clone(),
                label: dimension.label.clone(),
                hint: dimension.hint.clone(),
                required: dimension.required,
                field_missing: false,
                count_key: None,
            });
        }
        for (index, view) in input.views.iter().enumerate() {
            let id = previous
                .views
                .iter()
                .find(|old| old.name == view.name)
                .map(|old| old.id)
                .unwrap_or(-(index as i64 + 1));
            let container_id = *shots
                .get(&view.shot)
                .ok_or_else(|| format!("shot {} is not in the template", view.shot))?;
            guide.views.push(GuideView {
                id,
                item_type: item_type.clone(),
                position: index as i64,
                name: view.name.clone(),
                container_id: Some(container_id),
                detail_of: None,
                drawn_at: view.drawn_at.clone(),
            });
        }
        for (index, view) in input.views.iter().enumerate() {
            if let Some(name) = &view.detail_of {
                guide.views[index].detail_of = Some(
                    guide
                        .views
                        .iter()
                        .find(|candidate| candidate.name == *name)
                        .ok_or_else(|| format!("detail_of view {name} is missing"))?
                        .id,
                );
            }
            for (position, line) in view.lines.iter().enumerate() {
                let dimension_id = guide
                    .dimensions
                    .iter()
                    .find(|dimension| dimension.attribute_key == line.dimension)
                    .ok_or_else(|| format!("dimension key {} is unknown", line.dimension))?
                    .id;
                let old_id = previous
                    .lines
                    .iter()
                    .find(|old| {
                        old.view_id == guide.views[index].id && old.dimension_id == dimension_id
                    })
                    .map(|old| old.id);
                guide.lines.push(GuideLine {
                    id: old_id.unwrap_or(-((index * 1000 + position + 1) as i64)),
                    view_id: guide.views[index].id,
                    dimension_id,
                    position: position as i64,
                    spec: line.spec.clone(),
                });
            }
        }
        guide.references = previous
            .references
            .into_iter()
            .filter(|reference| guide.views.iter().any(|view| view.id == reference.view_id))
            .collect();
        service.replace(&guide).map_err(|e| e.to_string())?
    } else if command == "guide-show" {
        service.get(&item_type).map_err(|e| e.to_string())?
    } else {
        return Err(format!("unknown guide command {command}"));
    };
    let template = store
        .template_get(&type_key(&item_type))
        .map_err(|e| e.to_string())?;
    let shots: HashMap<_, _> = template
        .into_iter()
        .flat_map(|template| template.containers)
        .map(|container| (container.id, container.shoot_no))
        .collect();
    let file = FileGuide {
        dimensions: output
            .dimensions
            .iter()
            .map(|dimension| FileDimension {
                key: dimension.attribute_key.clone(),
                label: dimension.label.clone(),
                hint: dimension.hint.clone(),
                required: dimension.required,
            })
            .collect(),
        views: output
            .views
            .iter()
            .map(|view| FileView {
                name: view.name.clone(),
                shot: view
                    .container_id
                    .and_then(|id| shots.get(&id).copied())
                    .unwrap_or_default(),
                detail_of: view.detail_of.and_then(|id| {
                    output
                        .views
                        .iter()
                        .find(|other| other.id == id)
                        .map(|other| other.name.clone())
                }),
                drawn_at: view.drawn_at.clone().filter(|drawn| {
                    drawn
                        .horizontal
                        .iter()
                        .chain(&drawn.vertical)
                        .all(|key| output.dimensions.iter().any(|d| d.attribute_key == *key))
                }),
                lines: output
                    .lines
                    .iter()
                    .filter(|line| line.view_id == view.id)
                    .map(|line| FileLine {
                        dimension: output
                            .dimensions
                            .iter()
                            .find(|dimension| dimension.id == line.dimension_id)
                            .map(|dimension| dimension.attribute_key.clone())
                            .unwrap_or_default(),
                        spec: line.spec.clone(),
                    })
                    .collect(),
            })
            .collect(),
    };
    writeln!(
        out,
        "{}",
        serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?
    )
    .map_err(|e| e.to_string())
}

/// The line printed when no line of any guide has advice (MV.5).
pub const NO_ADVICE: &str = "No advice: every line already follows the suggestions.";

/// `guide-advice --data-dir <dir>` (UCc MV.5): per item type (the shooting templates' types, in
/// their order), view and line in the guide's order, one line
/// `<item type> · <view> · <line label>: <advice>` from `illustrator::advice::spec_advice`; the
/// label is the dimension's, else its field's, else the key. Nothing is written to the guides.
pub fn advice(args: &[String], out: &mut dyn Write) -> Result<(), String> {
    let mut data_dir = None;
    let mut words = args[1..].iter();
    while let Some(word) = words.next() {
        let value = words
            .next()
            .ok_or_else(|| format!("{word} needs a value"))?;
        match word.as_str() {
            "--data-dir" => data_dir = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {word}")),
        }
    }
    let paths = AppPaths::for_dir(data_dir.ok_or("--data-dir is required")?);
    if !paths.db().is_file() {
        return Err(format!("no data in {}", paths.root.display()));
    }
    let store = SqliteStore::open(&paths).map_err(|e| e.to_string())?;
    let service = DimensionGuideService::new(&store);
    let fields: HashMap<String, String> = service
        .fields()
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|field| (field.key, field.label))
        .collect();
    let mut lines = Vec::new();
    for template in store.template_list().map_err(|e| e.to_string())? {
        let guide = service
            .get(&template.item_type)
            .map_err(|e| e.to_string())?;
        for view in &guide.views {
            let mut view_lines: Vec<&GuideLine> = guide
                .lines
                .iter()
                .filter(|l| l.view_id == view.id)
                .collect();
            view_lines.sort_by_key(|l| (l.position, l.id));
            for line in view_lines {
                let Some(dimension) = guide.dimensions.iter().find(|d| d.id == line.dimension_id)
                else {
                    continue;
                };
                let key = dimension.attribute_key.as_str();
                let label = dimension
                    .label
                    .clone()
                    .or_else(|| fields.get(key).cloned())
                    .unwrap_or_else(|| key.to_owned());
                if let Some(text) =
                    psm_research::illustrator::advice::spec_advice(&label, key, &line.spec)
                {
                    lines.push(format!(
                        "{} · {} · {label}: {text}",
                        template.item_type, view.name
                    ));
                }
            }
        }
    }
    if lines.is_empty() {
        lines.push(NO_ADVICE.to_owned());
    }
    writeln!(out, "{}", lines.join("\n")).map_err(|e| e.to_string())
}
