use crate::{error::CommandError, models::AppSettings};
use serde_json::{json, Value};
use std::time::Duration;
use url::Url;

pub fn endpoint(settings: &AppSettings) -> Result<Url, CommandError> {
    let raw = match settings.ai_provider.as_str() {
        "openai" => "https://api.openai.com/v1/responses",
        "anthropic" => "https://api.anthropic.com/v1/messages",
        "google" => "https://generativelanguage.googleapis.com/v1beta/",
        "openai-compatible" => settings.cloud_api_base_url.as_deref().unwrap_or(""),
        _ => {
            return Err(CommandError::new(
                "invalid_provider",
                "Select an API provider in Settings.",
            ))
        }
    };
    let mut url = Url::parse(raw).map_err(|_| invalid_url())?;
    if url.scheme() != "https"
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid_url());
    }
    if settings.ai_provider == "openai-compatible" {
        url.set_path(&format!(
            "{}/chat/completions",
            url.path().trim_end_matches('/')
        ));
    }
    if settings.ai_provider == "google" {
        let model = settings
            .cloud_model
            .as_deref()
            .unwrap_or("")
            .trim_start_matches("models/");
        if !model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            || model.is_empty()
        {
            return Err(CommandError::new(
                "invalid_model",
                "Enter a valid Gemini model identifier.",
            ));
        }
        url.set_path(&format!("/v1beta/models/{model}:generateContent"));
    }
    Ok(url)
}
fn invalid_url() -> CommandError {
    CommandError::new("invalid_api_url", "Enter an HTTPS API base URL without credentials, query parameters, or fragments (for example https://api.example.com/v1).")
}

pub fn payload(provider: &str, model: &str, system: &str, prompt: &str) -> Value {
    match provider {
        "openai" => {
            json!({"model":model,"instructions":system,"input":prompt,"store":false,"max_output_tokens":3200})
        }
        "anthropic" => {
            json!({"model":model,"system":system,"messages":[{"role":"user","content":prompt}],"max_tokens":3200})
        }
        "google" => {
            json!({"systemInstruction":{"parts":[{"text":system}]},"contents":[{"role":"user","parts":[{"text":prompt}]}],"generationConfig":{"maxOutputTokens":3200}})
        }
        _ => {
            json!({"model":model,"messages":[{"role":"system","content":system},{"role":"user","content":prompt}],"stream":false,"max_tokens":3200})
        }
    }
}
pub fn extract(provider: &str, body: &Value) -> Result<String, CommandError> {
    let text = match provider {
        "openai" => body["output"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|i| i["content"].as_array().into_iter().flatten())
            .filter(|i| i["type"] == "output_text")
            .filter_map(|i| i["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        "anthropic" => body["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i["type"] == "text")
            .filter_map(|i| i["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        "google" => body["candidates"][0]["content"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i["thought"] != true)
            .filter_map(|i| i["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => body["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .into(),
    };
    if text.trim().is_empty() {
        return Err(CommandError::new(
            "empty_api_response",
            "The provider returned no answer. Check the model, permissions, and output limits.",
        ));
    }
    Ok(text)
}
pub async fn answer(
    settings: &AppSettings,
    system: &str,
    prompt: &str,
) -> Result<String, CommandError> {
    if !settings.cloud_risk_accepted {
        return Err(CommandError::new(
            "consent_required",
            "Read and accept the API privacy notice in Settings first.",
        ));
    }
    let endpoint = endpoint(settings)?;
    let model = settings
        .cloud_model
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| CommandError::new("model_required", "Enter your API model in Settings."))?;
    let key = crate::credentials::read(&settings.ai_provider)?;
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(180))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| CommandError::new("api_error", "Could not create the API connection."))?;
    let request =
        client
            .post(endpoint)
            .json(&payload(&settings.ai_provider, model, system, prompt));
    let request = match settings.ai_provider.as_str() {
        "anthropic" => request
            .header("x-api-key", key)
            .header("anthropic-version", "2023-06-01"),
        "google" => request.header("x-goog-api-key", key),
        _ => request.bearer_auth(key),
    };
    let response = request.send().await.map_err(|_| CommandError::new("api_connection", "Could not reach the selected API. Check your connection and endpoint. No other provider was used."))?;
    if !response.status().is_success() {
        let message = match response.status().as_u16() {
            401 | 403 => "The API key or model access was rejected.",
            429 => "The provider quota or rate limit was reached.",
            404 => "The API endpoint or model was not found.",
            _ => "The provider could not complete the request.",
        };
        return Err(CommandError::new(
            "api_rejected",
            format!(
                "{message} HTTP {}. Check Settings; no fallback was used.",
                response.status().as_u16()
            ),
        ));
    }
    let body = response.json::<Value>().await.map_err(|_| {
        CommandError::new("api_response", "The API returned an unreadable response.")
    })?;
    extract(&settings.ai_provider, &body)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> AppSettings {
        serde_json::from_value(json!({"setupComplete":true,"ollamaEndpoint":"http://localhost:11434","chatModel":null,"embeddingModel":null,"storagePath":"","databasePath":"","vectorDatabasePath":"","privacyMode":false,"theme":"system","aiProvider":"openai-compatible","cloudModel":"chosen-model","cloudApiBaseUrl":"https://example.com/v1"})).unwrap()
    }
    #[test]
    fn consent_and_destination_are_validated_before_secrets_or_network() {
        let mut s = settings();
        assert_eq!(
            endpoint(&s).unwrap().as_str(),
            "https://example.com/v1/chat/completions"
        );
        for url in [
            "http://example.com/v1",
            "https://key@example.com/v1",
            "https://example.com/v1?key=bad",
            "file:///tmp/secret",
        ] {
            s.cloud_api_base_url = Some(url.into());
            assert!(endpoint(&s).is_err());
        }
        let denied = tauri::async_runtime::block_on(answer(&s, "system", "confidential test"));
        assert_eq!(denied.unwrap_err().code, "consent_required");
        assert_eq!(
            crate::store_api_key("openai".into(), "synthetic-never-stored".into(), false)
                .unwrap_err()
                .code,
            "consent_required"
        );
    }
    #[test]
    fn parses_all_provider_formats_without_including_reasoning() {
        assert_eq!(extract("openai",&json!({"output":[{"type":"reasoning"},{"content":[{"type":"output_text","text":"Evidence [1]"}]}]})).unwrap(),"Evidence [1]");
        assert_eq!(extract("anthropic",&json!({"content":[{"type":"thinking","thinking":"hidden"},{"type":"text","text":"Answer"}]})).unwrap(),"Answer");
        assert_eq!(extract("google",&json!({"candidates":[{"content":{"parts":[{"thought":true,"text":"hidden"},{"text":"Answer"}]}}]})).unwrap(),"Answer");
        assert!(extract("openai-compatible", &json!({"choices":[]})).is_err());
        assert_eq!(payload("openai", "chosen", "s", "p")["store"], false);
    }
}
