//! User-managed OpenAI-compatible inference on this computer. No cloud fallback.
use crate::{advisor, error::CommandError, models::AppSettings};
use keyring::{Entry, Error as KeyringError};
use reqwest::{Client, Response};
use serde::Serialize;
use serde_json::{json, Value};
use std::time::Duration;
use url::{Host, Url};

fn err(code: &'static str, message: impl Into<String>) -> CommandError {
    CommandError::new(code, message)
}
pub fn base_url(raw: &str) -> Result<Url, CommandError> {
    let mut url = Url::parse(raw.trim()).map_err(|_| invalid_endpoint())?;
    let local = match url.host() {
        Some(Host::Domain(host)) => host.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    };
    if !local
        || !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || url.port() == Some(0)
    {
        return Err(invalid_endpoint());
    }
    // Avoid DNS/proxy configuration redirecting a hostname away from this computer.
    if url.host_str() == Some("localhost") {
        url.set_host(Some("127.0.0.1"))
            .map_err(|_| invalid_endpoint())?;
    }
    let path = url.path().trim_end_matches('/');
    if path.ends_with("/chat/completions") || path.ends_with("/models") {
        return Err(err("local_api_base","Enter the API base address, such as http://127.0.0.1:1234/v1, without /models or /chat/completions."));
    }
    url.set_path(&format!("{}/", url.path().trim_end_matches('/')));
    Ok(url)
}
fn invalid_endpoint() -> CommandError {
    err("invalid_local_endpoint","Use an HTTP(S) address on this computer: localhost, 127.0.0.1 or [::1], without credentials, query parameters or fragments. Network and cloud addresses are not local model servers.")
}
fn model_id(raw: Option<&str>) -> Result<&str, CommandError> {
    raw.map(str::trim).filter(|m|!m.is_empty() && m.len()<=300 && !m.chars().any(char::is_control)).ok_or_else(||err("local_model_required","Choose a local chat model or enter its exact server model identifier (up to 300 characters)."))
}
pub fn validate_settings(settings: &AppSettings) -> Result<(), CommandError> {
    base_url(&settings.local_api_base_url)?;
    model_id(settings.local_model.as_deref())?;
    if !settings.local_model_confirmed {
        return Err(err("local_model_confirmation","Confirm that this server uses your locally installed model, with cloud forwarding and server-side tools disabled."));
    }
    Ok(())
}
pub fn route(settings: &AppSettings, task: &str) -> Result<advisor::ModelRoute, CommandError> {
    advisor::task_instruction(task)?;
    validate_settings(settings)?;
    Ok(advisor::ModelRoute{model:model_id(settings.local_model.as_deref())?.into(),task:task.into(),size_gb:0.0,reason:format!("Your manually selected local-server model at {}. Model size, capabilities and context capacity are managed by that server; automatic Ollama routing is not used.",base_url(&settings.local_api_base_url)? )})
}
fn key_entry(endpoint: &str) -> Result<Entry, CommandError> {
    let url = base_url(endpoint)?;
    Entry::new("com.grantorbit.desktop.local-model-keys", url.as_str()).map_err(|_| {
        err(
            "keychain_unavailable",
            "Could not access the local-server credential in Keychain.",
        )
    })
}
fn optional_key(endpoint: &str) -> Result<Option<String>, CommandError> {
    match key_entry(endpoint)?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(_) => Err(err(
            "keychain_error",
            "Could not read the optional local-server token from Keychain.",
        )),
    }
}
#[tauri::command]
pub fn local_server_key_status(endpoint: String) -> Result<bool, CommandError> {
    Ok(optional_key(&endpoint)?.is_some())
}
#[tauri::command]
pub fn store_local_server_key(endpoint: String, key: String) -> Result<(), CommandError> {
    let key = key.trim();
    if key.is_empty() || key.len() > 4096 || key.chars().any(char::is_control) {
        return Err(err(
            "invalid_local_token",
            "Enter a token without line breaks, up to 4,096 characters.",
        ));
    }
    key_entry(&endpoint)?.set_password(key).map_err(|_| {
        err(
            "keychain_error",
            "Could not save the local-server token in Keychain.",
        )
    })
}
#[tauri::command]
pub fn remove_local_server_key(endpoint: String) -> Result<(), CommandError> {
    match key_entry(&endpoint)?.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
        Err(_) => Err(err(
            "keychain_error",
            "Could not remove the local-server token from Keychain.",
        )),
    }
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalServerModels {
    pub connected: bool,
    pub endpoint: String,
    pub message: String,
    pub models: Vec<String>,
}
struct LocalClient {
    client: Client,
    base: Url,
    key: Option<String>,
}
impl LocalClient {
    fn new(endpoint: &str, key: Option<String>) -> Result<Self, CommandError> {
        let base = base_url(endpoint)?;
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(600))
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| {
                err(
                    "local_client_error",
                    "Could not initialise the local model connection.",
                )
            })?;
        Ok(Self { client, base, key })
    }
    fn request(
        &self,
        method: reqwest::Method,
        path: &str,
    ) -> Result<reqwest::RequestBuilder, CommandError> {
        let request = self.client.request(
            method,
            self.base.join(path).map_err(|_| invalid_endpoint())?,
        );
        Ok(if let Some(key) = &self.key {
            request.bearer_auth(key)
        } else {
            request
        })
    }
    async fn models(&self) -> Result<LocalServerModels, CommandError> {
        let response=self.request(reqwest::Method::GET,"models")?.timeout(Duration::from_secs(10)).send().await.map_err(|_|err("local_server_unavailable","Start your local model server and check its address and port. No other provider was used."))?;
        let body = read_response(response).await?;
        let data=body["data"].as_array().ok_or_else(||err("local_model_list","The server did not return an OpenAI-compatible model list. You may enter a model identifier manually if it supports chat completions."))?;
        let mut models = data
            .iter()
            .filter_map(|m| m["id"].as_str())
            .filter(|id| model_id(Some(id)).is_ok())
            .map(String::from)
            .collect::<Vec<_>>();
        models.sort();
        models.dedup();
        Ok(LocalServerModels {
            connected: true,
            endpoint: self.base.to_string().trim_end_matches('/').into(),
            message: if models.is_empty() {
                "Server connected, but no model identifiers were advertised. Load a local chat model in the server or enter its identifier manually.".into()
            } else {
                "Local server connected. Select a locally installed chat model; the server controls model loading and context size.".into()
            },
            models,
        })
    }
    async fn answer(
        &self,
        model: &str,
        system: &str,
        prompt: &str,
    ) -> Result<String, CommandError> {
        let model = model_id(Some(model))?;
        let response=self.request(reqwest::Method::POST,"chat/completions")?.json(&json!({"model":model,"stream":false,"messages":[{"role":"system","content":system},{"role":"user","content":prompt}],"temperature":0.2,"max_tokens":2400})).send().await.map_err(|_|err("local_generation_failed","The local model did not finish within ten minutes. Check the server, available memory and model context size. No fallback was used."))?;
        let body = read_response(response).await?;
        if body["choices"][0]["finish_reason"] == "length" {
            return Err(err("local_output_limit","The local model stopped at its output limit. Ask a shorter question or adjust the server/model context configuration."));
        }
        let answer=body["choices"][0]["message"]["content"].as_str().map(str::trim).filter(|s|!s.is_empty()).ok_or_else(||err("local_empty_answer","The local model returned no text answer. Choose a chat model supporting text chat completions. Tool calls and reasoning-only responses are not executed or saved as answers."))?;
        Ok(answer.into())
    }
}
async fn read_response(mut response: Response) -> Result<Value, CommandError> {
    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message=match status {401|403=>"The local server requires a valid token. Save its optional token in Settings.",404=>"The API path or model was not found. Use the server's base address and exact model identifier.",400|413|422=>"The local server rejected this request. Check that the selected model supports chat, its context size and its server configuration.",300..=399=>"The local server redirected the request. Redirects are blocked; enter its direct local API address.",_=>"The local server could not complete this request. Check its status and available memory."};
        return Err(err(
            "local_server_rejected",
            format!("{message} HTTP {status}. No other provider was used."),
        ));
    }
    if response
        .content_length()
        .is_some_and(|size| size > 4 * 1024 * 1024)
    {
        return Err(err(
            "local_response_limit",
            "The local server response exceeded the 4 MB limit.",
        ));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| {
        err(
            "local_response_error",
            "Could not read the local model response.",
        )
    })? {
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return Err(err(
                "local_response_limit",
                "The local server response exceeded the 4 MB limit.",
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| {
        err(
            "local_response_error",
            "The local server returned an unreadable JSON response.",
        )
    })
}
#[tauri::command]
pub async fn local_server_models(endpoint: String) -> Result<LocalServerModels, CommandError> {
    base_url(&endpoint)?;
    LocalClient::new(&endpoint, optional_key(&endpoint)?)?
        .models()
        .await
}
pub async fn answer(
    settings: &AppSettings,
    system: &str,
    prompt: &str,
) -> Result<String, CommandError> {
    validate_settings(settings)?;
    LocalClient::new(
        &settings.local_api_base_url,
        optional_key(&settings.local_api_base_url)?,
    )?
    .answer(model_id(settings.local_model.as_deref())?, system, prompt)
    .await
}
#[tauri::command]
pub async fn local_server_test(
    endpoint: String,
    model: String,
    confirmed: bool,
) -> Result<String, CommandError> {
    base_url(&endpoint)?;
    model_id(Some(&model))?;
    if !confirmed {
        return Err(err(
            "local_model_confirmation",
            "Confirm local model processing before testing.",
        ));
    }
    if crate::GENERATING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return Err(err(
            "busy",
            "An AI request or backup operation is running. Please wait.",
        ));
    }
    let _guard = crate::GenerationGuard;
    LocalClient::new(&endpoint,optional_key(&endpoint)?)?.answer(&model,"Return a short text answer. Do not use tools.","Reply with a short greeting. This is a synthetic connection test; no user documents are included.").await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        sync::mpsc,
        thread,
    };
    #[test]
    #[ignore = "Requires an explicitly selected running local API server and installed model; sends synthetic text only"]
    fn live_local_api_model_discovery_and_answer() {
        let endpoint=std::env::var("GRANTORBIT_LOCAL_TEST_URL").expect("Set a loopback API base address");
        let model=std::env::var("GRANTORBIT_LOCAL_TEST_MODEL").expect("Set an installed local chat model identifier");
        tauri::async_runtime::block_on(async {
            let client=LocalClient::new(&endpoint,None).unwrap();
            assert!(client.models().await.unwrap().models.contains(&model));
            let answer=client.answer(&model,"Return a short text answer without tools.","Reply with OK. This is a synthetic GrantOrbit connection test.").await.unwrap();
            assert!(!answer.trim().is_empty());
        });
    }
    fn settings() -> AppSettings {
        serde_json::from_value(json!({"setupComplete":true,"ollamaEndpoint":"http://localhost:11434","chatModel":null,"embeddingModel":null,"storagePath":"/tmp/test","databasePath":"/tmp/test.db","vectorDatabasePath":"/tmp/vectors","privacyMode":true,"theme":"system","aiProvider":"local-openai","cloudModel":null,"cloudApiBaseUrl":null,"localModel":"chosen-local","localModelConfirmed":true})).unwrap()
    }
    fn server(
        responses: Vec<(u16, String)>,
    ) -> (String, mpsc::Receiver<Vec<String>>, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}/custom/v1", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, body) in responses {
                let until = std::time::Instant::now() + Duration::from_secs(8);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((s, _)) => break s,
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            if std::time::Instant::now() > until {
                                let _ = tx.send(requests);
                                return;
                            }
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(e) => panic!("{e}"),
                    }
                };
                stream
                    .set_read_timeout(Some(Duration::from_secs(2)))
                    .unwrap();
                let mut bytes = Vec::new();
                let mut chunk = [0; 4096];
                loop {
                    let n = stream.read(&mut chunk).unwrap();
                    if n == 0 {
                        break;
                    }
                    bytes.extend_from_slice(&chunk[..n]);
                    if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&bytes[..end]).to_lowercase();
                        let len = head
                            .lines()
                            .find_map(|line| {
                                line.strip_prefix("content-length:")
                                    .and_then(|s| s.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        if bytes.len() >= end + 4 + len {
                            break;
                        }
                    }
                }
                requests.push(String::from_utf8(bytes).unwrap());
                let location = if status == 302 {
                    "Location: https://must-not-be-contacted.invalid/v1\r\n"
                } else {
                    ""
                };
                let response=format!("HTTP/1.1 {status} Test\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{location}Connection: close\r\n\r\n{body}",body.len());
                let _ = stream.write_all(response.as_bytes());
            }
            let _ = tx.send(requests);
        });
        (url, rx, handle)
    }
    #[test]
    fn only_direct_loopback_api_bases_are_accepted() {
        assert_eq!(
            base_url("http://localhost:1234/v1").unwrap().as_str(),
            "http://127.0.0.1:1234/v1/"
        );
        for url in [
            "http://127.0.0.1:8080/v1/",
            "http://[::1]:8000/custom/",
            "https://localhost:1337/",
        ] {
            assert!(base_url(url).is_ok(), "{url}");
        }
        for url in [
            "https://example.com/v1",
            "http://192.168.1.1/v1",
            "http://0.0.0.0:1234/v1",
            "http://localhost.example.com/v1",
            "http://user:token@localhost:1234/v1",
            "http://127.0.0.1/v1?token=secret",
            "http://127.0.0.1/v1#x",
            "file:///tmp/model",
            "http://127.0.0.1:0/v1",
            "http://127.0.0.1:1234/v1/chat/completions",
            "http://127.0.0.1:1234/v1/models",
        ] {
            assert!(base_url(url).is_err(), "{url}");
        }
    }
    #[test]
    fn local_settings_are_opt_in_and_manual_routing_is_not_ollama_or_cloud() {
        let mut s = settings();
        assert!(s.is_local());
        assert!(validate_settings(&s).is_ok());
        for task in ["question", "summary", "review", "compliance", "gap"] {
            let r = route(&s, task).unwrap();
            assert_eq!(r.model, "chosen-local");
            assert!(r.reason.contains("manually selected"));
        }
        assert!(route(&s, "unknown").is_err());
        s.local_model_confirmed = false;
        assert!(validate_settings(&s).is_err());
        s.local_model_confirmed = true;
        s.local_model = Some(" \n ".into());
        assert!(validate_settings(&s).is_err());
        s.local_model = Some("a\nb".into());
        assert!(validate_settings(&s).is_err());
        s.local_model = Some("chosen".into());
        s.local_api_base_url = "https://cloud.example/v1".into();
        assert!(validate_settings(&s).is_err());
    }
    #[test]
    fn old_settings_get_safe_defaults_and_local_configuration_persists() {
        let mut s = settings();
        s.local_model_confirmed = false;
        s.local_model = None;
        assert_eq!(s.local_api_base_url, "http://127.0.0.1:1234/v1");
        let path = std::env::temp_dir().join(crate::workspaces::new_id("local_settings_test"));
        let db = crate::database::Database::open(&path).unwrap();
        s.local_api_base_url = "http://127.0.0.1:8080/v1".into();
        s.local_model = Some("custom/gguf-chat".into());
        s.local_model_confirmed = true;
        db.save_settings(&s).unwrap();
        drop(db);
        let db = crate::database::Database::open(&path).unwrap();
        let saved = db.settings(settings()).unwrap();
        assert_eq!(saved.local_model, s.local_model);
        assert_eq!(saved.local_api_base_url, s.local_api_base_url);
        assert!(saved.local_model_confirmed);
        drop(db);
        let _ = std::fs::remove_file(path);
    }
    #[test]
    fn discovers_models_and_sends_grounding_as_messages_with_optional_auth() {
        let (url,rx,handle)=server(vec![(200,json!({"data":[{"id":"chosen-local"},{"id":"another/model"},{"id":"chosen-local"}]}).to_string()),(200,json!({"choices":[{"message":{"content":"Synthetic source answer [1]"},"finish_reason":"stop"}]}).to_string())]);
        tauri::async_runtime::block_on(async {
            let client = LocalClient::new(&url, Some("synthetic-test-token".into())).unwrap();
            assert_eq!(
                client.models().await.unwrap().models,
                vec!["another/model", "chosen-local"]
            );
            assert_eq!(
                client
                    .answer(
                        "chosen-local",
                        "Use only source excerpts.",
                        "[1] Synthetic source text."
                    )
                    .await
                    .unwrap(),
                "Synthetic source answer [1]"
            );
        });
        let requests = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        handle.join().unwrap();
        assert!(requests[0].starts_with("GET /custom/v1/models "));
        assert!(requests[1].starts_with("POST /custom/v1/chat/completions "));
        assert!(requests[1].contains("authorization: Bearer synthetic-test-token"));
        let payload: Value =
            serde_json::from_str(requests[1].split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(payload["model"], "chosen-local");
        assert_eq!(payload["stream"], false);
        assert_eq!(payload["messages"][0]["role"], "system");
        assert_eq!(
            payload["messages"][1]["content"],
            "[1] Synthetic source text."
        );
        assert!(payload.get("tools").is_none());
    }
    #[test]
    fn unauthenticated_local_models_do_not_get_authorization_headers() {
        let (url, rx, handle) = server(vec![(200, "{\"data\":[]}".into())]);
        let result = tauri::async_runtime::block_on(async {
            LocalClient::new(&url, None).unwrap().models().await
        });
        assert!(result.unwrap().models.is_empty());
        let requests = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        handle.join().unwrap();
        assert!(!requests[0].to_lowercase().contains("authorization:"));
    }
    #[test]
    fn redirects_auth_failures_bad_json_and_server_errors_do_not_fall_back() {
        for (status, body, code) in [
            (302, "{}", "local_server_rejected"),
            (
                401,
                "{\"error\":\"secret details\"}",
                "local_server_rejected",
            ),
            (500, "failure", "local_server_rejected"),
            (200, "bad JSON", "local_response_error"),
            (200, "{}", "local_model_list"),
        ] {
            let (url, rx, handle) = server(vec![(status, body.into())]);
            let error = tauri::async_runtime::block_on(async {
                LocalClient::new(&url, None).unwrap().models().await
            })
            .unwrap_err();
            assert_eq!(error.code, code);
            assert!(!error.message.contains("secret details"));
            assert_eq!(rx.recv_timeout(Duration::from_secs(10)).unwrap().len(), 1);
            handle.join().unwrap();
        }
    }
    #[test]
    fn empty_tool_only_truncated_and_oversized_answers_are_not_saved_as_complete() {
        for (body, code) in [
            (
                json!({"choices":[{"message":{"content":"","tool_calls":[{}]}}]}).to_string(),
                "local_empty_answer",
            ),
            (
                json!({"choices":[{"message":{"reasoning_content":"hidden reasoning"}}]})
                    .to_string(),
                "local_empty_answer",
            ),
            (
                json!({"choices":[{"message":{"content":"partial"},"finish_reason":"length"}]})
                    .to_string(),
                "local_output_limit",
            ),
            ("x".repeat(4 * 1024 * 1024 + 1), "local_response_limit"),
        ] {
            let (url, rx, handle) = server(vec![(200, body)]);
            let error = tauri::async_runtime::block_on(async {
                LocalClient::new(&url, None)
                    .unwrap()
                    .answer("chosen-local", "system", "synthetic test")
                    .await
            })
            .unwrap_err();
            assert_eq!(error.code, code);
            rx.recv_timeout(Duration::from_secs(10)).unwrap();
            handle.join().unwrap();
        }
    }
}
