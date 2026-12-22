//! `Debug` output never shows a secret; the field and the JSON keep it.

use graphann::generated::{
    CreateApiKeyResponse, LlmSettings, LlmSettingsPatch, SwitchEmbeddingModelRequest,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

const SECRET: &str = "ak_secret_0123456789";

fn check<T: DeserializeOwned + Serialize + std::fmt::Debug>(field: &str, mut body: Value) {
    body[field] = json!(SECRET);
    let value: T = serde_json::from_value(body).unwrap();
    for text in [format!("{value:?}"), format!("{value:#?}")] {
        assert!(!text.contains(SECRET), "{text}");
        assert!(text.contains("<redacted>"), "{text}");
    }
    assert_eq!(serde_json::to_value(&value).unwrap()[field], SECRET);
}

#[test]
fn debug_output_hides_secrets() {
    check::<CreateApiKeyResponse>(
        "plaintext",
        json!({"id": "key_1", "name": "n", "user_id": "u", "created_at": "2026-12-22T00:00:00Z"}),
    );
    check::<LlmSettings>("api_key", json!({}));
    check::<LlmSettingsPatch>("api_key", json!({}));
    check::<SwitchEmbeddingModelRequest>(
        "api_key",
        json!({"embedding_backend": "openai", "model": "m", "dimension": 8}),
    );
}

#[test]
fn debug_output_keeps_the_other_fields() {
    let settings: LlmSettings = serde_json::from_value(json!({"model": "m-1"})).unwrap();
    let text = format!("{settings:?}");
    assert!(
        text.contains("m-1") && text.contains("api_key: None"),
        "{text}"
    );
}
