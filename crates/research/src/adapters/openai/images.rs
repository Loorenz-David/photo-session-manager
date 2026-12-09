//! OpenAI image-edit adapter, using the same recording HTTP seam as model calls.

use std::sync::Arc;

use base64::Engine;
use psm_core::ports::secrets::SecretStore;
use serde_json::json;

use super::errors;
use crate::{
    adapters::http::{Body, HttpRequest, Part, ResearchHttp, reply_record, request_record},
    config::DEFAULT_MODEL_PROVIDER,
    domain::{CallFailure, FailureKind},
    files::{ResearchFiles, sha256_hex},
    ports::{Exchange, ImageEditProvider, ImageEditReply, ImageEditRequest},
    service::MODEL_ACCOUNT,
};

pub const IMAGES_EDITS_URL: &str = "https://api.openai.com/v1/images/edits";

pub struct OpenAiImages {
    http: Arc<dyn ResearchHttp>,
    secrets: Arc<dyn SecretStore>,
    files: ResearchFiles,
}
impl OpenAiImages {
    pub fn new(
        http: Arc<dyn ResearchHttp>,
        secrets: Arc<dyn SecretStore>,
        files: ResearchFiles,
    ) -> Self {
        Self {
            http,
            secrets,
            files,
        }
    }
}
fn field(name: &str, value: &str) -> Part {
    Part {
        name: name.into(),
        filename: None,
        content_type: None,
        data: value.as_bytes().to_vec(),
    }
}
fn image_part(bytes: Vec<u8>, filename: &str) -> Part {
    Part {
        name: "image[]".into(),
        filename: Some(filename.into()),
        content_type: Some("image/jpeg".into()),
        data: bytes,
    }
}
impl ImageEditProvider for OpenAiImages {
    fn id(&self) -> String {
        DEFAULT_MODEL_PROVIDER.into()
    }
    fn edit(&self, request: &ImageEditRequest) -> Result<ImageEditReply, CallFailure> {
        let local_error = |text| CallFailure {
            sent: false,
            status: None,
            kind: FailureKind::Status,
            quota: false,
            text,
            usage: None,
        };
        let key = self
            .secrets
            .get(MODEL_ACCOUNT)
            .ok()
            .flatten()
            .unwrap_or_default();
        let photo = match &request.source {
            crate::ports::EditSource::Photo(photo) => photo.bytes(),
            crate::ports::EditSource::File(sha) => std::fs::read(self.files.path(sha)),
        }
        .map_err(|e| local_error(format!("research copy could not be read: {e}")))?;
        let mut parts = vec![image_part(photo, "photo.jpg")];
        for (index, sha) in request.examples.iter().enumerate() {
            let bytes = std::fs::read(self.files.path(sha))
                .map_err(|e| local_error(format!("example {sha} could not be read: {e}")))?;
            parts.push(image_part(bytes, &format!("example-{index}.jpg")));
        }
        parts.extend([
            field("model", &request.model),
            field("prompt", &request.prompt),
            field("output_format", "png"),
            field("quality", &request.quality),
            field("size", "auto"),
            field("n", "1"),
        ]);
        let http = HttpRequest::post(IMAGES_EDITS_URL, Body::Multipart(parts))
            .header("authorization", &format!("Bearer {}", key.trim()));
        let seen = request_record(
            &http,
            json!({
                "model": request.model, "prompt": request.prompt, "quality": request.quality,
                "output_format": "png", "size": "auto", "n": "1",
                "images": std::iter::once(match &request.source {
                    crate::ports::EditSource::Photo(photo) => photo.sha256().to_owned(),
                    crate::ports::EditSource::File(sha) => sha.clone(),
                }).chain(request.examples.iter().cloned())
                    .map(|sha| json!({ "image_sha256": sha })).collect::<Vec<_>>(),
            }),
        );
        let reply = self.http.send(&http).map_err(|e| e.into_call_failure())?;
        if !reply.ok() {
            return Err(errors::status_failure(&reply));
        }
        let mut body = reply.body_json();
        let encoded = body["data"][0]["b64_json"].as_str().ok_or_else(|| {
            errors::reply_failure(FailureKind::Schema, "the answer had no image", None)
        })?;
        let png = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|e| {
                errors::reply_failure(
                    FailureKind::Schema,
                    format!("the image was not base64: {e}"),
                    None,
                )
            })?;
        body["data"][0]["b64_json"] = json!({ "image_sha256": sha256_hex(&png) });
        let usage = body.get("usage").map(|u| {
            [
                ("input_token", u["input_tokens"].as_i64().unwrap_or(0)),
                ("output_token", u["output_tokens"].as_i64().unwrap_or(0)),
            ]
            .into_iter()
            .map(|(name, count)| (name.into(), count))
            .collect()
        });
        Ok(ImageEditReply {
            png,
            usage,
            exchange: Exchange {
                request: seen,
                response: reply_record(&reply, body),
            },
        })
    }
}
