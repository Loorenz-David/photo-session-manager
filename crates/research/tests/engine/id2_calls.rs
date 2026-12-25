//! ID2 provider and gateway behavior at the HTTP seam and persistent call boundary.

use std::sync::{Arc, Mutex};

use base64::Engine;
use psm_core::ports::secrets::SecretStore;
use psm_research::{
    adapters::{
        http::{Body, HttpReply},
        openai::{OpenAiImages, OpenAiModel, images::IMAGES_EDITS_URL},
    },
    config::{FallbackSnapshot, PriceSnapshot, ResearchConfig},
    domain::{RunState, Stage},
    fakes::{self, FakeImageEdit, FakeModel, FakeResearchHttp, ModelScript},
    gateway::{Answer, CallGateway, CallRequest, GatewayOutcome},
    illustrator::config::IllustratorSettings,
    ports::{ImageEditProvider, ImageEditRequest, ModelProvider, ModelRequest},
    rules::cost::{NextCall, call_cost, next_call},
    store as rstore,
};
use serde_json::{Value as Json, json};

use crate::harness::Harness;

fn fixture(path: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../illustrate/fixtures")
            .join(path),
    )
    .unwrap()
}
fn styled_reply() -> (Vec<u8>, HttpReply) {
    let png = fixture("drawings/sideboard_front.png");
    let mut body: Json =
        serde_json::from_slice(&fixture("responses/sideboard_front.style.json")).unwrap();
    body["data"][0]["b64_json"] = json!(base64::engine::general_purpose::STANDARD.encode(&png));
    (
        png,
        HttpReply {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&body).unwrap(),
        },
    )
}
fn image_request(h: &Harness, run: i64, photo: i64) -> ImageEditRequest {
    ImageEditRequest {
        unit_key: "style:1".into(),
        source: psm_research::ports::EditSource::Photo(
            h.images.render_whole(photo, run, 1024).unwrap(),
        ),
        examples: vec![],
        prompt: psm_illustrate::ports::style_prompt(psm_illustrate::ports::STYLE_INSTRUCTION, None),
        model: "gpt-image-2".into(),
        quality: "medium".into(),
    }
}
fn image_adapter(h: &Harness, http: &Arc<FakeResearchHttp>) -> OpenAiImages {
    OpenAiImages::new(
        http.clone(),
        h.app.secrets.clone() as Arc<dyn SecretStore>,
        h.files(),
    )
}
fn image_gateway(h: &Harness, image: Arc<FakeImageEdit>) -> CallGateway {
    let mut providers = h.providers();
    providers.image = Some(image);
    CallGateway::new(
        h.store().clone(),
        h.app.clock.clone(),
        providers,
        h.secret_values(),
        h.files(),
        h.waiter(),
    )
}
fn priced() -> ResearchConfig {
    let mut cfg = ResearchConfig::default().with_illustrator(IllustratorSettings::default());
    cfg.prices.push(PriceSnapshot {
        provider: FakeImageEdit::ID.into(),
        model: "gpt-image-2".into(),
        unit: "input_token".into(),
        micro_usd_per_million: 8_000_000,
    });
    cfg.prices.push(PriceSnapshot {
        provider: FakeImageEdit::ID.into(),
        model: "gpt-image-2".into(),
        unit: "output_token".into(),
        micro_usd_per_million: 30_000_000,
    });
    cfg.fallbacks.push(FallbackSnapshot {
        provider: FakeImageEdit::ID.into(),
        model: "gpt-image-2".into(),
        micro_usd: 100_000,
    });
    cfg
}

#[test]
fn id2_c8a_multipart_photo_before_example() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let mut req = image_request(&h, run, photo);
    let example = fixture("drawings/sideboard_front.png");
    req.examples.push(h.files().put(&example).unwrap());
    let http = Arc::new(FakeResearchHttp::default());
    http.once("POST", IMAGES_EDITS_URL, Ok(styled_reply().1));
    image_adapter(&h, &http).edit(&req).unwrap();
    let seen = http.requests();
    assert_eq!(seen.len(), 1);
    assert_eq!(
        (seen[0].method.as_str(), seen[0].url.as_str()),
        ("POST", IMAGES_EDITS_URL)
    );
    let Body::Multipart(parts) = &seen[0].body else {
        panic!("expected multipart")
    };
    assert_eq!(
        parts
            .iter()
            .map(|p| p.name.as_str())
            .filter(|n| *n == "image[]")
            .count(),
        2
    );
    let psm_research::ports::EditSource::Photo(photo) = &req.source else {
        panic!("session photo")
    };
    assert_eq!(parts[0].data, photo.bytes().unwrap());
    assert_eq!(parts[1].data, example);
    for (name, value) in [
        ("model", "gpt-image-2"),
        ("prompt", req.prompt.as_str()),
        ("output_format", "png"),
        ("quality", "medium"),
        ("size", "auto"),
        ("n", "1"),
    ] {
        assert_eq!(
            std::str::from_utf8(&parts.iter().find(|p| p.name == name).unwrap().data).unwrap(),
            value
        );
    }
}
#[test]
fn id2_c8b_image_reply_usage_and_sha_record() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let req = image_request(&h, run, photo);
    let http = Arc::new(FakeResearchHttp::default());
    let (png, reply) = styled_reply();
    http.once("POST", IMAGES_EDITS_URL, Ok(reply));
    let answer = image_adapter(&h, &http).edit(&req).unwrap();
    assert_eq!(answer.png, png);
    assert_eq!(
        answer.usage,
        Some(vec![
            ("input_token".into(), 1688),
            ("output_token".into(), 2058)
        ])
    );
    let recorded = answer.exchange.response.to_string();
    assert!(recorded.contains(&psm_research::files::sha256_hex(&png)));
    assert!(!recorded.contains(&base64::engine::general_purpose::STANDARD.encode(&png)));
}
#[test]
fn id2_c8c_error_and_empty_reply() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let req = image_request(&h, run, photo);
    let http = Arc::new(FakeResearchHttp::default());
    http.once(
        "POST",
        IMAGES_EDITS_URL,
        Ok(HttpReply {
            status: 400,
            headers: vec![],
            body: br#"{"error":{"message":"bad image"}}"#.to_vec(),
        }),
    );
    assert_eq!(
        image_adapter(&h, &http).edit(&req).unwrap_err().text,
        "bad image"
    );
    http.once(
        "POST",
        IMAGES_EDITS_URL,
        Ok(HttpReply {
            status: 200,
            headers: vec![],
            body: br#"{"data":[]}"#.to_vec(),
        }),
    );
    assert_eq!(
        image_adapter(&h, &http).edit(&req).unwrap_err().text,
        "the answer had no image"
    );
}
fn model_req(h: &Harness, run: i64, photo: i64, stage: Stage) -> ModelRequest {
    let sha = h
        .files()
        .put(&fixture("drawings/sideboard_front.png"))
        .unwrap();
    ModelRequest {
        stage,
        unit_key: "u".into(),
        model: "gpt-6.1-terra".into(),
        effort: "low".into(),
        language: "English".into(),
        instructions: "test".into(),
        input: if stage == Stage::Spots {
            json!(psm_illustrate::ports::spots_input_text(
                &["seat front".into()],
                &[]
            ))
        } else {
            json!({})
        },
        images: if stage == Stage::Check {
            vec![h.images.render_whole(photo, run, 1024).unwrap()]
        } else {
            vec![]
        },
        drawings: vec![sha],
        listing_images: vec![],
    }
}
#[test]
fn id2_c9a_check_request_order_and_schema() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let req = model_req(&h, run, photo, Stage::Check);
    let http = Arc::new(FakeResearchHttp::default());
    http.once(
        "POST",
        "https://api.openai.com/v1/responses",
        Ok(HttpReply {
            status: 400,
            headers: vec![],
            body: vec![],
        }),
    );
    let adapter = OpenAiModel::new(http.clone(), h.app.secrets.clone(), h.files());
    let _ = adapter.call(&req);
    let Body::Json(body) = &http.requests()[0].body else {
        panic!()
    };
    let parts = body["input"][0]["content"].as_array().unwrap();
    assert_eq!(
        parts[0]["text"],
        "Image 1: the photo. Image 2: the drawing."
    );
    assert_eq!(parts[1]["type"], "input_image");
    assert_eq!(parts[2]["type"], "input_image");
    assert!(
        parts[1]["image_url"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    assert!(
        parts[2]["image_url"]
            .as_str()
            .unwrap()
            .starts_with("data:image/jpeg;base64,")
    );
    assert_eq!(body["text"]["format"]["name"], "drawing_check");
    assert_eq!(
        body["text"]["format"]["schema"],
        psm_illustrate::ports::check_schema()
    );
}
#[test]
fn id2_c9b_spots_request_one_drawing_and_schema() {
    let h = Harness::new();
    let run = h.running_run(&priced());
    let req = model_req(&h, run, 0, Stage::Spots);
    let http = Arc::new(FakeResearchHttp::default());
    http.once(
        "POST",
        "https://api.openai.com/v1/responses",
        Ok(HttpReply {
            status: 400,
            headers: vec![],
            body: vec![],
        }),
    );
    let adapter = OpenAiModel::new(http.clone(), h.app.secrets.clone(), h.files());
    let _ = adapter.call(&req);
    let Body::Json(body) = &http.requests()[0].body else {
        panic!()
    };
    let parts = body["input"][0]["content"].as_array().unwrap();
    assert_eq!(parts[0]["text"], req.input);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[1]["type"], "input_image");
    assert_eq!(body["text"]["format"]["name"], "points");
    assert_eq!(
        body["text"]["format"]["schema"],
        psm_illustrate::ports::spots_schema()
    );
}
#[test]
fn id2_c10a_image_call_records_before_send_and_cost() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let req = image_request(&h, run, photo);
    let fake = Arc::new(FakeImageEdit::default());
    fake.reply(
        styled_reply().0,
        Some(vec![
            ("input_token".into(), 1688),
            ("output_token".into(), 2058),
        ]),
    );
    let seen = Arc::new(Mutex::new(Vec::new()));
    let out = seen.clone();
    let store = h.store().clone();
    fake.before_call(move |_| {
        let calls = store
            .research_transaction(|tx| rstore::calls(tx.conn(), Some(run)))
            .unwrap();
        out.lock().unwrap().push(calls[0].state.clone());
    });
    let result = image_gateway(&h, fake.clone())
        .call(
            run,
            Stage::Style,
            "style:1",
            CallRequest::ImageEdit(req.clone()),
        )
        .unwrap();
    assert!(matches!(
        result.outcome,
        GatewayOutcome::Answered(Answer::Image(_))
    ));
    assert_eq!(*seen.lock().unwrap(), vec!["sent"]);
    assert_eq!(fake.requests().len(), 1);
    assert_eq!(h.outbound(run).len(), 1);
    assert_eq!(h.outbound(run)[0].photo_id, photo);
    assert_eq!(h.calls(run)[0].cost_micro_usd, 75244);
    let psm_research::ports::EditSource::Photo(photo) = &req.source else {
        panic!("session photo")
    };
    assert!(h.calls(run)[0].request.contains(photo.sha256()));
}
#[test]
fn id2_c10c_deleted_photo_refused_before_send() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let req = image_request(&h, run, photo);
    h.app.review().delete(photo).unwrap();
    let fake = Arc::new(FakeImageEdit::default());
    let result = image_gateway(&h, fake.clone())
        .call(run, Stage::Style, "style:1", CallRequest::ImageEdit(req))
        .unwrap();
    assert!(matches!(result.outcome, GatewayOutcome::NotDetermined(_)));
    assert!(fake.requests().is_empty());
    assert!(h.outbound(run).is_empty());
}
#[test]
fn id2_c11a_stop_rule_all_three_stages() {
    for stage in [Stage::Style, Stage::Check, Stage::Spots] {
        assert_eq!(next_call(99, 100, 100, stage), NextCall::Call);
        assert_eq!(next_call(100, 100, 0, stage), NextCall::EndAtCap);
    }
}
#[test]
fn id2_c11b_snapshot_models_and_prices() {
    let cfg = ResearchConfig::default().with_illustrator(IllustratorSettings::default());
    assert_eq!(cfg.stage(Stage::Style).model, "gpt-image-2");
    assert_eq!(cfg.stage(Stage::Check).model, "gpt-6.1-terra");
    assert_eq!(cfg.stage(Stage::Spots).model, "gpt-6.1-terra");
    assert_eq!(
        cfg.price_table()
            .price("openai", "gpt-image-2", "input_token"),
        Some(8_000_000)
    );
    assert_eq!(
        cfg.price_table()
            .price("openai", "gpt-image-2", "output_token"),
        Some(30_000_000)
    );
    assert_eq!(
        cfg.price_table().fallback("openai", "gpt-image-2"),
        Some(100_000)
    );
}
#[test]
fn id2_c11c_unknown_usage_uses_fallback() {
    let cfg = ResearchConfig::default().with_illustrator(IllustratorSettings::default());
    assert_eq!(
        call_cost(None, true, "openai", "gpt-image-2", &cfg.price_table()),
        100_000
    );
}
#[test]
fn id2_c12b_fake_fault_fails_run_and_records() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let fake = Arc::new(FakeImageEdit::default());
    fake.fault_for(fakes::status(400, "server error"));
    let result = image_gateway(&h, fake)
        .call(
            run,
            Stage::Style,
            "style:1",
            CallRequest::ImageEdit(image_request(&h, run, photo)),
        )
        .unwrap();
    assert!(matches!(result.outcome, GatewayOutcome::RunFailed { .. }));
    assert_eq!(h.calls(run)[0].state, "failed");
    assert_eq!(h.run_row(run).state, RunState::Failed);
}
#[test]
fn id2_c12c_illustrator_stages_parse_but_not_research_all() {
    for (name, stage) in [
        ("style", Stage::Style),
        ("check", Stage::Check),
        ("spots", Stage::Spots),
    ] {
        assert_eq!(Stage::parse(name), Some(stage));
        assert!(!Stage::ALL.contains(&stage));
    }
}

#[test]
fn id2_c7a_defaults_field_by_field() {
    let d = serde_json::to_value(IllustratorSettings::default()).unwrap();
    assert_eq!(d["auto"], json!(true));
    assert_eq!(d["needs_approval"], json!(true));
    assert_eq!(d["quiet_seconds"], json!(1));
    assert_eq!(
        d["style"],
        json!({"instruction": psm_illustrate::ports::STYLE_INSTRUCTION, "examples": []})
    );
    assert_eq!(
        d["models"],
        json!({
            "style": {"model": "gpt-image-2", "quality": "low"},
            "check": {"model": "gpt-6.1-terra", "effort": "low"},
            "spots": {"model": "gpt-6.1-terra", "effort": "low"},
            "example": {"model": "gpt-6.1-terra", "effort": "medium"},
            "setup": {"model": "gpt-6.1-terra", "effort": "medium"},
        })
    );
    assert_eq!(
        d["prices"],
        json!([
            {"provider": "openai", "model": "gpt-image-2", "unit": "input_token", "usd_per_million": "8.00", "fallback_call_usd": null},
            {"provider": "openai", "model": "gpt-image-2", "unit": "output_token", "usd_per_million": "30.00", "fallback_call_usd": null},
            {"provider": "openai", "model": "gpt-image-2", "unit": null, "usd_per_million": null, "fallback_call_usd": "0.10"},
        ])
    );
    assert_eq!(d["max_corrections"], json!(5));
    assert_eq!(d["defaults_version"], json!(3));
    assert_eq!(d["local_fallback"], json!(false));
    // DS8 (08D §32 point 1): the exported shape is no longer a setting.
    assert_eq!(d.as_object().unwrap().len(), 9);
}
#[test]
fn id2_c7b_tolerant_read_and_each_refusal_names_its_field() {
    let read =
        IllustratorSettings::from_slot(Some(&json!({"max_corrections": "five", "auto": false})));
    assert!(!read.auto);
    assert_eq!(
        read,
        IllustratorSettings {
            auto: false,
            ..IllustratorSettings::default()
        }
    );
    for (patch, field) in [
        (
            json!({"models": {"style": {"quality": "ultra"}}}),
            "quality",
        ),
        (json!({"max_corrections": 21}), "max_corrections"),
        (
            json!({"style": {"examples": ["a", "b", "c", "d"]}}),
            "examples",
        ),
        (json!({"models": {"check": {"model": ""}}}), "model"),
    ] {
        let error = IllustratorSettings::validate(&patch).unwrap_err();
        assert!(error.contains(field), "{error} does not name {field}");
    }
}
#[test]
fn id2_c10b_check_call_cost_and_drawing_record() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let mut cfg = priced();
    cfg.prices.push(PriceSnapshot {
        provider: FakeModel::ID.into(),
        model: "gpt-6.1-terra".into(),
        unit: "input_token".into(),
        micro_usd_per_million: 1_000_000,
    });
    cfg.prices.push(PriceSnapshot {
        provider: FakeModel::ID.into(),
        model: "gpt-6.1-terra".into(),
        unit: "output_token".into(),
        micro_usd_per_million: 5_000_000,
    });
    let run = h.running_run(&cfg);
    let checks: Json = serde_json::from_slice(&fixture("responses/checks.json")).unwrap();
    let mut answer = checks["sideboard_front"].clone();
    let usage = answer.as_object_mut().unwrap().remove("usage").unwrap();
    h.model.script(
        Stage::Check,
        "check:1",
        ModelScript {
            output: answer,
            usage: Some(vec![
                ("input_token".into(), usage[0].as_i64().unwrap()),
                ("output_token".into(), usage[1].as_i64().unwrap()),
            ]),
            response: None,
        },
    );
    let mut req = model_req(&h, run, photo, Stage::Check);
    req.unit_key = "check:1".into();
    let drawing = req.drawings[0].clone();
    let result = h
        .gateway()
        .call(run, Stage::Check, "check:1", CallRequest::Model(req))
        .unwrap();
    assert!(matches!(
        result.outcome,
        GatewayOutcome::Answered(Answer::Model(_))
    ));
    let call = &h.calls(run)[0];
    assert_eq!(call.cost_micro_usd, 2945);
    assert_eq!(h.outbound(run).len(), 1);
    assert_eq!(h.outbound(run)[0].photo_id, photo);
    let request: Json = serde_json::from_str(&call.request).unwrap();
    assert_eq!(request["drawings"], json!([{"drawing_sha256": drawing}]));
}
#[test]
fn id2_c12a_export_lists_the_three_calls_without_image_bytes() {
    let h = Harness::new();
    let photo = h.add_main_photo_with_preview(h.session_id);
    let run = h.running_run(&priced());
    let fake = Arc::new(FakeImageEdit::default());
    let (png, _) = styled_reply();
    fake.reply(
        png.clone(),
        Some(vec![
            ("input_token".into(), 1688),
            ("output_token".into(), 2058),
        ]),
    );
    let gateway = image_gateway(&h, fake);
    gateway
        .call(
            run,
            Stage::Style,
            "style:1",
            CallRequest::ImageEdit(image_request(&h, run, photo)),
        )
        .unwrap();
    for stage in [Stage::Check, Stage::Spots] {
        let mut req = model_req(&h, run, photo, stage);
        req.model = "m1".into();
        gateway
            .call(run, stage, stage.as_str(), CallRequest::Model(req))
            .unwrap();
    }
    h.query(|c| {
        c.execute(
            "UPDATE research_runs SET state='finished' WHERE id=?1",
            [run],
        )
        .unwrap()
    });
    let dest = h.app.dir.path().join("export");
    std::fs::create_dir_all(&dest).unwrap();
    let zip = h
        .service
        .export(
            psm_research::api::ExportSelection::Items(vec![h.item_id]),
            &dest,
        )
        .unwrap();
    let folder = zip.with_extension("");
    let mut calls = Vec::new();
    let mut stack = vec![folder.clone()];
    let base64_png = base64::engine::general_purpose::STANDARD.encode(&png);
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let bytes = std::fs::read(&path).unwrap();
            let text = String::from_utf8_lossy(&bytes);
            assert!(
                !text.contains(&base64_png[..64]),
                "{} holds image bytes",
                path.display()
            );
            if path.parent().unwrap().ends_with("calls") {
                calls.push(serde_json::from_slice::<Json>(&bytes).unwrap());
            }
        }
    }
    calls.sort_by_key(|c| c["id"].as_i64());
    let listed: Vec<(String, String, i64)> = calls
        .iter()
        .map(|c| {
            (
                c["stage"].as_str().unwrap().to_owned(),
                c["model"].as_str().unwrap().to_owned(),
                c["cost_micro_usd"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            ("style".into(), "gpt-image-2".into(), 75244),
            ("check".into(), "m1".into(), 0),
            ("spots".into(), "m1".into(), 0)
        ]
    );
}
#[test]
fn id2_c12d_build_gives_the_image_adapter_for_openai_without_reading_the_key() {
    let h = Harness::new();
    h.app
        .secrets
        .set(psm_research::service::MODEL_ACCOUNT, "")
        .unwrap();
    let reads = h.app.secrets.get_count();
    let settings = psm_research::config::ResearchSettings::default();
    let built = psm_research::adapters::build(
        &settings,
        h.app.secrets.clone() as Arc<dyn SecretStore>,
        h.files(),
        h.waiter(),
    );
    assert_eq!(
        built.image.as_ref().map(|p| p.id()),
        Some("openai".to_owned())
    );
    assert_eq!(h.app.secrets.get_count(), reads, "build reads no secret");
    let mut other = psm_research::config::ResearchSettings::default();
    other.providers.model = "nope".into();
    let built = psm_research::adapters::build(
        &other,
        h.app.secrets.clone() as Arc<dyn SecretStore>,
        h.files(),
        h.waiter(),
    );
    assert!(built.image.is_none());
}
