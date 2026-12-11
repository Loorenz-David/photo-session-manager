//! The strict output schema of each stage (R8·U1 task 3): exactly the keys that stage's parser
//! reads in `stages.rs` / `decide.rs`, keyed by the definition keys of `request.input["fields"]`,
//! every property required, `additionalProperties: false` at every level. A value follows 08B
//! MC-A2's core-type table; no field for a confidence exists (MC-A4).
//!
//! [`check`] is the hand-written check of a reply against the schema this module generated.

use serde_json::{Map, Value as Json, json};

use crate::{domain::Stage, ports::ModelRequest};

fn object(properties: Vec<(String, Json)>) -> Json {
    let required: Vec<Json> = properties.iter().map(|(k, _)| json!(k)).collect();
    let properties: Map<String, Json> = properties.into_iter().collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn nullable(schema: Json) -> Json {
    json!({ "anyOf": [schema, { "type": "null" }] })
}

fn string() -> Json {
    json!({ "type": "string" })
}

fn boolean() -> Json {
    json!({ "type": "boolean" })
}

fn measurement(units: &[&str]) -> Json {
    object(vec![
        ("value".to_owned(), json!({ "type": "number" })),
        (
            "unit".to_owned(),
            json!({ "type": "string", "enum": units }),
        ),
    ])
}

/// The value schema of one field descriptor (`key`, `core_type`, `choices`), MC-A2.
fn value_schema(field: &Json) -> Json {
    let choices: Vec<Json> = field["choices"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c.is_string())
        .cloned()
        .collect();
    let choice = || {
        if choices.is_empty() {
            string()
        } else {
            json!({ "type": "string", "enum": choices })
        }
    };
    match field["core_type"].as_str() {
        Some("choice") => choice(),
        Some("multi_choice") => json!({ "type": "array", "items": choice() }),
        Some("integer") => json!({ "type": "integer" }),
        // CR34 LC9 (b): a guide length is answered as a measurement, as a Dimension is.
        Some("decimal") if field["length_cm"] == Json::Bool(true) => {
            measurement(&["mm", "cm", "m", "in"])
        }
        Some("decimal") => json!({ "type": "number" }),
        Some("dimension") => measurement(&["mm", "cm", "m", "in"]),
        Some("weight") => measurement(&["g", "kg", "lb"]),
        Some("boolean") => boolean(),
        _ => string(),
    }
}

/// The field descriptors of a request, in order, by key.
fn fields(request: &ModelRequest) -> Vec<(String, Json)> {
    request.input["fields"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| Some((f["key"].as_str()?.to_owned(), f.clone())))
        .collect()
}

fn per_field(request: &ModelRequest, entry: impl Fn(&Json) -> Json) -> Json {
    object(
        fields(request)
            .into_iter()
            .map(|(key, field)| (key, entry(&field)))
            .collect(),
    )
}

/// `{value, sure}`: a photo read; `value` null = the photo does not show it.
fn photo_read(field: &Json) -> Json {
    object(vec![
        ("value".to_owned(), nullable(value_schema(field))),
        ("sure".to_owned(), boolean()),
    ])
}

/// EK1A: the description of a read's `photos`.
pub const READ_PHOTOS_DESCRIPTION: &str = "The labels of the photos that show this value, as \
    listed in `photos` (for example \"2\" or \"C1\").";
/// EK1A: the description of Observe's `marking_photos`.
pub const MARKING_PHOTOS_DESCRIPTION: &str =
    "The labels of the photos that show a label, stamp or marking, as listed in `photos`.";
/// EK1A: the description of a Condition observation's `photo`.
pub const NOTE_PHOTO_DESCRIPTION: &str =
    "The label of the photo this observation is about, as listed in `photos`.";

/// An array of photo labels (EK1A) with its description.
fn labels_array(description: &str) -> Json {
    json!({ "type": "array", "items": { "type": "string" }, "description": description })
}

/// EK1 (amended): `{value, sure, photos}`: a read over several listed photos also names the labels
/// of the photos that show it.
fn photo_read_naming_photos(field: &Json) -> Json {
    object(vec![
        ("value".to_owned(), nullable(value_schema(field))),
        ("sure".to_owned(), boolean()),
        ("photos".to_owned(), labels_array(READ_PHOTOS_DESCRIPTION)),
    ])
}

/// `{stated, value}`: what a page or a label states.
fn statement(field: &Json) -> Json {
    object(vec![
        ("stated".to_owned(), nullable(string())),
        ("value".to_owned(), nullable(value_schema(field))),
    ])
}

/// W1 (WC1.2): the note of a photo look, an array of observations, each with its text and the
/// `note_fields` keys it bears on; a Condition observation also names its photo by label (EK1A).
fn note(condition: bool) -> Json {
    let mut properties = Vec::new();
    if condition {
        properties.push((
            "photo".to_owned(),
            json!({ "type": "string", "description": NOTE_PHOTO_DESCRIPTION }),
        ));
    }
    properties.push(("text".to_owned(), string()));
    properties.push((
        "keys".to_owned(),
        json!({ "type": "array", "items": string() }),
    ));
    json!({ "type": "array", "items": object(properties) })
}

/// The schema of the request's stage. An Observe request whose input carries `photos` (R12·U1:
/// several photos in one call) answers the labels of the marking photos and (W1) the note; one
/// without it (a replay of a run exported before R12) keeps the one-photo schema. A Condition
/// request answers its reads and (W1) the note.
pub fn schema_for(request: &ModelRequest) -> Json {
    let reads = || ("reads".to_owned(), per_field(request, photo_read));
    let reads_naming_photos = || {
        (
            "reads".to_owned(),
            per_field(request, photo_read_naming_photos),
        )
    };
    match request.stage {
        Stage::Check => psm_illustrate::ports::check_schema(),
        Stage::Spots => psm_illustrate::ports::spots_schema(),
        Stage::Setup => crate::illustrator::setup::setup_schema(),
        Stage::Example => crate::illustrator::example::example_schema(),
        Stage::Style => object(Vec::new()),
        Stage::Observe if request.input.get("photos").is_some() => object(vec![
            reads_naming_photos(),
            (
                "marking_photos".to_owned(),
                labels_array(MARKING_PHOTOS_DESCRIPTION),
            ),
            ("note".to_owned(), note(false)),
        ]),
        Stage::Observe => object(vec![reads(), ("shows_marking".to_owned(), boolean())]),
        Stage::Condition => object(vec![reads_naming_photos(), ("note".to_owned(), note(true))]),
        // A18: "Ask AI…" answering in words also answers the owner's question in `answer`.
        Stage::Read if request.input.get("answer").is_some() => object(vec![
            ("answer".to_owned(), string()),
            ("keys".to_owned(), per_field(request, statement)),
        ]),
        // R12·U3: a Read request whose input carries the `piece` also answers whether the page
        // lists the same kind of piece (null: cannot tell) and the kind it lists.
        Stage::Read if request.input.get("piece").is_some() => object(vec![
            ("keys".to_owned(), per_field(request, statement)),
            ("same_kind".to_owned(), nullable(boolean())),
            ("page_kind".to_owned(), nullable(string())),
        ]),
        Stage::Read => object(vec![("keys".to_owned(), per_field(request, statement))]),
        Stage::Compare => object(vec![(
            "verdict".to_owned(),
            json!({ "type": "string", "enum": ["match", "similar", "different"] }),
        )]),
        Stage::Labels => object(vec![
            ("labels".to_owned(), per_field(request, statement)),
            ("text".to_owned(), string()),
        ]),
        Stage::Decide => object(vec![(
            "reasons".to_owned(),
            per_field(request, |_| string()),
        )]),
        Stage::Find => object(Vec::new()),
        // W2 (WC4.1): exactly the requested texts, the findings and the questions.
        Stage::Write => crate::writer::schema::schema_for_write(&crate::writer::schema::requested(
            &request.input,
        )),
    }
}

fn kind_matches(kind: &str, value: &Json) -> bool {
    match kind {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => value.is_i64() || value.is_u64(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        _ => false,
    }
}

/// Checks `value` against a schema made by [`schema_for`]: required keys present, no extra keys,
/// value kinds and enums. The text names the first path that fails.
pub fn check(schema: &Json, value: &Json) -> Result<(), String> {
    check_at(schema, value, "$")
}

fn check_at(schema: &Json, value: &Json, path: &str) -> Result<(), String> {
    if let Some(any) = schema["anyOf"].as_array() {
        return if any.iter().any(|s| check_at(s, value, path).is_ok()) {
            Ok(())
        } else {
            Err(format!("{path} has an unexpected value"))
        };
    }
    if let Some(kind) = schema["type"].as_str()
        && !kind_matches(kind, value)
    {
        return Err(format!("{path} is not of type {kind}"));
    }
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(value)
    {
        return Err(format!("{path} is not one of the allowed values"));
    }
    if let (Some(properties), Some(given)) = (schema["properties"].as_object(), value.as_object()) {
        for key in schema["required"].as_array().into_iter().flatten() {
            if let Some(key) = key.as_str()
                && !given.contains_key(key)
            {
                return Err(format!("{path}.{key} is missing"));
            }
        }
        for (key, item) in given {
            match properties.get(key) {
                Some(property) => check_at(property, item, &format!("{path}.{key}"))?,
                None if schema["additionalProperties"] == json!(false) => {
                    return Err(format!("{path}.{key} is not expected"));
                }
                None => {}
            }
        }
    }
    if let (Some(items), Some(given)) = (schema.get("items"), value.as_array()) {
        for (i, item) in given.iter().enumerate() {
            check_at(items, item, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_request(input: Json) -> ModelRequest {
        ModelRequest {
            stage: Stage::Read,
            unit_key: "browse".into(),
            model: "m".into(),
            effort: "low".into(),
            language: "English".into(),
            instructions: String::new(),
            input,
            images: Vec::new(),
            drawings: Vec::new(),
            listing_images: Vec::new(),
        }
    }

    fn stage_request(stage: Stage, input: Json) -> ModelRequest {
        ModelRequest {
            stage,
            ..read_request(input)
        }
    }

    fn two_fields() -> Json {
        json!([
            {"key": "custom.wood", "core_type": "choice", "choices": ["Oak", "Teak"]},
            {"key": "custom.maker", "core_type": "text", "choices": []},
        ])
    }

    fn sorted_keys(schema: &Json) -> Vec<String> {
        let mut keys: Vec<String> = schema["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        keys.sort();
        keys
    }

    fn sorted_required(schema: &Json) -> Vec<String> {
        let mut keys: Vec<String> = schema["required"]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| k.as_str().unwrap().to_owned())
            .collect();
        keys.sort();
        keys
    }

    #[test]
    fn w1_c1a_observe_with_photos_answers_a_note_of_texts_and_keys() {
        let schema = schema_for(&stage_request(
            Stage::Observe,
            json!({"photos": [{"label": "1", "role": "wide"}], "fields": two_fields()}),
        ));
        assert_eq!(sorted_keys(&schema), ["marking_photos", "note", "reads"]);
        assert_eq!(
            sorted_required(&schema),
            ["marking_photos", "note", "reads"]
        );
        assert_eq!(schema["properties"]["note"]["type"], json!("array"));
        let item = &schema["properties"]["note"]["items"];
        assert_eq!(item["type"], json!("object"));
        assert_eq!(item["properties"]["text"], json!({"type": "string"}));
        assert_eq!(
            item["properties"]["keys"],
            json!({"type": "array", "items": {"type": "string"}})
        );
        assert_eq!(sorted_keys(item), ["keys", "text"]);
        assert_eq!(sorted_required(item), ["keys", "text"]);
        assert_eq!(item["additionalProperties"], json!(false));
        // CR3 (EK1), CR4 (EK1A): each read names the labels of the photos that show it.
        let read = &schema["properties"]["reads"]["properties"]["custom.wood"];
        assert_eq!(sorted_keys(read), ["photos", "sure", "value"]);
        assert_eq!(sorted_required(read), ["photos", "sure", "value"]);
        assert_eq!(
            read["properties"]["photos"],
            json!({"type": "array", "items": {"type": "string"}, "description": READ_PHOTOS_DESCRIPTION})
        );
    }

    #[test]
    fn w1_c1b_condition_answers_a_note_naming_its_photo() {
        let schema = schema_for(&stage_request(
            Stage::Condition,
            json!({"fields": two_fields()}),
        ));
        assert_eq!(sorted_keys(&schema), ["note", "reads"]);
        assert_eq!(sorted_required(&schema), ["note", "reads"]);
        let item = &schema["properties"]["note"]["items"];
        assert_eq!(
            item["properties"]["photo"],
            json!({"type": "string", "description": NOTE_PHOTO_DESCRIPTION})
        );
        assert_eq!(item["properties"]["text"], json!({"type": "string"}));
        assert_eq!(
            item["properties"]["keys"],
            json!({"type": "array", "items": {"type": "string"}})
        );
        assert_eq!(sorted_keys(item), ["keys", "photo", "text"]);
        assert_eq!(sorted_required(item), ["keys", "photo", "text"]);
        assert_eq!(item["additionalProperties"], json!(false));
        // CR3 (EK1): each read names the photos that show it.
        let read = &schema["properties"]["reads"]["properties"]["custom.wood"];
        assert_eq!(sorted_keys(read), ["photos", "sure", "value"]);
    }

    #[test]
    fn w2_c14b_a_write_request_answers_exactly_its_texts_findings_and_questions() {
        let schema = schema_for(&stage_request(
            Stage::Write,
            json!({"texts": ["title", "description"]}),
        ));
        assert_eq!(sorted_keys(&schema), ["findings", "questions", "texts"]);
        assert_eq!(sorted_required(&schema), ["findings", "questions", "texts"]);
        let texts = &schema["properties"]["texts"];
        assert_eq!(sorted_keys(texts), ["description", "title"]);
        assert_eq!(texts["additionalProperties"], json!(false));
        let title = &texts["properties"]["title"];
        assert_eq!(sorted_keys(title), ["facts", "reason", "text"]);
        assert_eq!(sorted_required(title), ["facts", "reason", "text"]);
        let description = &texts["properties"]["description"];
        // A29: the description is one string, like every other text (one paragraph).
        assert_eq!(sorted_keys(description), ["facts", "reason", "text"]);
        assert_eq!(description["properties"]["text"], json!({"type": "string"}));
        let finding = &schema["properties"]["findings"]["items"];
        assert_eq!(
            finding["properties"]["type"]["enum"],
            json!([
                "field_vs_photos",
                "field_vs_field",
                "field_vs_listings",
                "missing_in_text",
                "text_vs_facts"
            ])
        );
        assert_eq!(sorted_keys(finding), ["keys", "text", "type"]);
        let question = &schema["properties"]["questions"]["items"];
        assert_eq!(sorted_keys(question), ["keys", "text"]);
    }

    #[test]
    fn a18_an_answer_in_words_is_required_only_when_asked_for() {
        let fields = json!([{"key": "maker", "core_type": "text", "choices": []}]);
        let answering = schema_for(&read_request(json!({"fields": fields, "answer": true})));
        let ok = json!({"answer": "Kai is the designer.", "keys": {"maker": {"stated": null, "value": null}}});
        assert_eq!(check(&answering, &ok), Ok(()));
        assert!(check(&answering, &json!({"keys": ok["keys"].clone()})).is_err());
        let plain = schema_for(&read_request(json!({"fields": fields})));
        assert_eq!(check(&plain, &json!({"keys": ok["keys"].clone()})), Ok(()));
        assert!(check(&plain, &ok).is_err(), "no answer outside answer mode");
    }
}
