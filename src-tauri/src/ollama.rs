use crate::error::CommandError;
use crate::models::{OllamaModel, OllamaStatus, OllamaTagsResponse};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use std::time::Instant;
use tokio::sync::Mutex;
use url::{Host, Url};

pub struct OllamaClient {
    client: Client,
}

impl OllamaClient {
    pub fn new() -> Result<Self, CommandError> {
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(2))
            .timeout(Duration::from_secs(6))
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| {
                CommandError::new(
                    "ollama_client_error",
                    "Could not initialise the local AI connection.",
                )
            })?;
        Ok(Self { client })
    }

    pub async fn status(&self, endpoint: &str) -> Result<OllamaStatus, CommandError> {
        let base = loopback_url(endpoint)?;
        let url = base.join("api/tags").map_err(|_| invalid_endpoint())?;
        match self.client.get(url).send().await {
            Ok(response) if response.status().is_success() => Ok(OllamaStatus {
                connected: true,
                endpoint: base.to_string().trim_end_matches('/').to_string(),
                version: None,
                message: "Ollama is connected and available locally.".into(),
            }),
            Ok(response) => Ok(OllamaStatus {
                connected: false,
                endpoint: base.to_string().trim_end_matches('/').to_string(),
                version: None,
                message: format!("Ollama responded with status {}.", response.status()),
            }),
            Err(_) => Ok(OllamaStatus {
                connected: false,
                endpoint: base.to_string().trim_end_matches('/').to_string(),
                version: None,
                message: "Ollama was not detected. Start Ollama, then try again.".into(),
            }),
        }
    }

    pub async fn models(&self, endpoint: &str) -> Result<Vec<OllamaModel>, CommandError> {
        let base = loopback_url(endpoint)?;
        let response = self
            .client
            .get(base.join("api/tags").map_err(|_| invalid_endpoint())?)
            .send()
            .await
            .map_err(|_| {
                CommandError::new(
                    "ollama_unavailable",
                    "Ollama is not available on this computer.",
                )
            })?;
        if !response.status().is_success() {
            return Err(CommandError::new(
                "ollama_response_error",
                "Ollama could not return the local model list.",
            ));
        }
        let payload: OllamaTagsResponse = response.json().await.map_err(|_| {
            CommandError::new(
                "ollama_invalid_response",
                "Ollama returned an unreadable model list.",
            )
        })?;
        let mut models = Vec::new();
        for model in payload.models {
            // Capabilities are returned by /api/show, not reliably by /api/tags.
            let details = self
                .client
                .post(base.join("api/show").map_err(|_| invalid_endpoint())?)
                .json(&serde_json::json!({"model": model.name}))
                .send()
                .await;
            let details: serde_json::Value = match details {
                Ok(response) if response.status().is_success() => {
                    response.json().await.unwrap_or_default()
                }
                _ => serde_json::Value::Null,
            };
            let capabilities = details["capabilities"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or(model.capabilities);
            let context_length = details["model_info"].as_object().and_then(|info| {
                info.iter()
                    .find(|(key, _)| key.ends_with(".context_length"))
                    .and_then(|(_, value)| value.as_u64())
            });
            let local = !details["remote_model"].is_string()
                && !details["remote_host"].is_string()
                && !model.name.to_lowercase().contains("cloud")
                && model.size > 0
                && !details.is_null();
            models.push(OllamaModel {
                name: model.name,
                size: model.size,
                modified_at: model.modified_at,
                family: model.details.and_then(|details| details.family),
                capabilities,
                context_length,
                local,
            });
        }
        Ok(models)
    }

    pub async fn answer(
        &self,
        endpoint: &str,
        model: &str,
        system: &str,
        prompt: &str,
    ) -> Result<String, CommandError> {
        let base = loopback_url(endpoint)?;
        let response = self.client.post(base.join("api/chat").map_err(|_| invalid_endpoint())?)
            .timeout(Duration::from_secs(600))
            .json(&serde_json::json!({
                "model": model, "stream": false, "keep_alive": "2m",
                "messages": [{"role":"system","content":system},{"role":"user","content":prompt}],
                "options": {"temperature": 0.2, "num_ctx": 8192, "num_predict": 2400}
            })).send().await.map_err(|_| CommandError::new("generation_failed",
                "Local AI could not finish within ten minutes. Check Ollama or choose a smaller model."))?;
        if !response.status().is_success() {
            return Err(CommandError::new("generation_failed",
                format!("Ollama could not run this model ({}). Check available memory or select a smaller model.", response.status())));
        }
        let body: serde_json::Value = response.json().await.map_err(|_| {
            CommandError::new("invalid_response", "Ollama returned an unreadable answer.")
        })?;
        let answer = body["message"]["content"].as_str().unwrap_or("").trim();
        if answer.is_empty() {
            return Err(CommandError::new(
                "empty_answer",
                "The model returned no answer. Try a shorter question or another model.",
            ));
        }
        Ok(answer.into())
    }

    pub async fn pull(
        &self,
        endpoint: &str,
        model: &str,
        mut on_progress: impl FnMut(&ModelPullProgress),
    ) -> Result<(), CommandError> {
        validate_library_model(model)?;
        let base = loopback_url(endpoint)?;
        let _download = MODEL_DOWNLOAD.try_lock().map_err(|_| {
            CommandError::new(
                "download_busy",
                "A model download is already running in GrantOrbit.",
            )
        })?;
        let mut response = self
            .client
            .post(base.join("api/pull").map_err(|_| invalid_endpoint())?)
            .timeout(Duration::from_secs(60 * 60))
            .json(&serde_json::json!({ "model": model, "stream": true }))
            .send()
            .await
            .map_err(|_| {
                pull_error(
                    "Could not start the download. Check Ollama and your internet connection.",
                )
            })?;
        if !response.status().is_success() {
            return Err(pull_error(format!(
                "Ollama returned HTTP {}. Check the model tag, your connection and free disk space.",
                response.status().as_u16()
            )));
        }

        let mut pending = Vec::new();
        let mut last_update: Option<Instant> = None;
        while let Some(chunk) = response.chunk().await.map_err(|_| {
            pull_error("The download was interrupted. Check Ollama and retry the same model.")
        })? {
            for part in chunk.split_inclusive(|&byte| byte == b'\n') {
                if pending.len() + part.len() > 64 * 1024 {
                    return Err(pull_error("Ollama returned an oversized status message."));
                }
                pending.extend_from_slice(part);
                if part.ends_with(b"\n") {
                    let event = parse_pull_event(&pending)?;
                    pending.clear();
                    if event.status == "success" {
                        on_progress(&event);
                        return Ok(());
                    }
                    if last_update.is_none_or(|last| last.elapsed() >= Duration::from_millis(150)) {
                        on_progress(&event);
                        last_update = Some(Instant::now());
                    }
                }
            }
        }
        if !pending.is_empty() {
            let event = parse_pull_event(&pending)?;
            if event.status == "success" {
                on_progress(&event);
                return Ok(());
            }
        }
        Err(pull_error(
            "Ollama did not confirm installation. Refresh your models or retry.",
        ))
    }
}

static MODEL_DOWNLOAD: Mutex<()> = Mutex::const_new(());

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ModelPullProgress {
    status: String,
    completed: Option<u64>,
    total: Option<u64>,
}

fn parse_pull_event(bytes: &[u8]) -> Result<ModelPullProgress, CommandError> {
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|_| pull_error("Ollama returned an unreadable download status."))?;
    if let Some(message) = value["error"].as_str() {
        let detail = message
            .chars()
            .filter(|ch| !ch.is_control())
            .take(240)
            .collect::<String>();
        return Err(pull_error(format!("Ollama reported: {detail}")));
    }
    serde_json::from_value(value)
        .map_err(|_| pull_error("Ollama returned an incomplete download status."))
}

fn validate_library_model(model: &str) -> Result<(), CommandError> {
    fn valid_part(part: &str) -> bool {
        part.starts_with(|c: char| c.is_ascii_alphanumeric())
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    }
    let (name, tag) = model.split_once(':').unwrap_or((model, "latest"));
    if model.len() > 120
        || !valid_part(name)
        || !valid_part(tag)
        || tag.to_ascii_lowercase().contains("cloud")
        || name.to_ascii_lowercase().contains("cloud")
    {
        return Err(CommandError::new(
            "invalid_model_name",
            "Enter a local model from the Ollama library, such as qwen2.5:1.5b. Use the model tag without a URL, registry or cloud variant.",
        ));
    }
    Ok(())
}

fn pull_error(message: impl Into<String>) -> CommandError {
    CommandError::new("model_install_failed", message)
}

fn loopback_url(endpoint: &str) -> Result<Url, CommandError> {
    let normalized = format!("{}/", endpoint.trim().trim_end_matches('/'));
    let url = Url::parse(&normalized).map_err(|_| invalid_endpoint())?;
    let allowed_scheme = matches!(url.scheme(), "http" | "https");
    let allowed_host = match url.host() {
        Some(Host::Domain(host)) => host.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    };
    if !allowed_scheme
        || !allowed_host
        || url.username() != ""
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid_endpoint());
    }
    Ok(url)
}

fn invalid_endpoint() -> CommandError {
    CommandError::new(
        "invalid_ollama_endpoint",
        "For privacy, the Ollama address must point to localhost.",
    )
}

#[cfg(test)]
mod tests {
    use super::{loopback_url, parse_pull_event, validate_library_model};

    #[test]
    fn download_errors_return_failure_even_inside_a_successful_http_stream() {
        let progress =
            parse_pull_event(br#"{"status":"pulling layer","completed":25,"total":100}"#).unwrap();
        assert_eq!((progress.completed, progress.total), (Some(25), Some(100)));
        assert_eq!(
            parse_pull_event(br#"{"status":"success"}"#).unwrap().status,
            "success"
        );
        let error = parse_pull_event(br#"{"error":"no space left on device"}"#).unwrap_err();
        assert!(error.message.contains("no space left on device"));
        assert!(parse_pull_event(br#"{"completed":25}"#).is_err());
    }

    #[test]
    fn library_download_accepts_model_tags_and_rejects_urls_and_cloud_variants() {
        for model in ["qwen2.5:0.5b", "llama3.2", "gemma3:1b-it-qat"] {
            assert!(validate_library_model(model).is_ok(), "{model}");
        }
        for model in [
            "https://example.com/model",
            "localhost:9000/model",
            "../model",
            "qwen3:cloud",
            "mistral:",
        ] {
            assert!(validate_library_model(model).is_err(), "{model}");
        }
    }

    #[test]
    fn accepts_loopback_ollama_addresses() {
        assert!(loopback_url("http://localhost:11434").is_ok());
        assert!(loopback_url("http://127.0.0.1:11434").is_ok());
        assert!(loopback_url("http://[::1]:11434").is_ok());
    }

    #[test]
    fn rejects_remote_or_authenticated_addresses() {
        assert!(loopback_url("https://example.com").is_err());
        assert!(loopback_url("http://user:secret@localhost:11434").is_err());
    }
}
