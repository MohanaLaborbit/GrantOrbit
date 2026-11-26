use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub setup_complete: bool,
    pub ollama_endpoint: String,
    pub chat_model: Option<String>,
    pub embedding_model: Option<String>,
    pub storage_path: String,
    pub database_path: String,
    pub vector_database_path: String,
    pub privacy_mode: bool,
    pub theme: String,
    pub ai_provider: String,
    pub cloud_model: Option<String>,
    pub cloud_api_base_url: Option<String>,
    #[serde(default = "automatic")]
    pub model_selection: String,
    #[serde(default = "model_budget")]
    pub model_budget_gb: f64,
    #[serde(default)]
    pub cloud_risk_accepted: bool,
}

fn automatic() -> String {
    "automatic".into()
}
fn model_budget() -> f64 {
    12.0
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatus {
    pub provider: String,
    pub configured: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaStatus {
    pub connected: bool,
    pub endpoint: String,
    pub version: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaModel {
    pub name: String,
    pub size: u64,
    pub modified_at: String,
    pub family: Option<String>,
    pub capabilities: Vec<String>,
    pub context_length: Option<u64>,
    pub local: bool,
}

#[derive(Debug, Deserialize)]
pub struct OllamaTagsResponse {
    #[serde(default)]
    pub models: Vec<OllamaTag>,
}

#[derive(Debug, Deserialize)]
pub struct OllamaTag {
    pub name: String,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub modified_at: String,
    pub details: Option<OllamaDetails>,
    #[serde(default)]
    pub capabilities: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct OllamaDetails {
    pub family: Option<String>,
}
