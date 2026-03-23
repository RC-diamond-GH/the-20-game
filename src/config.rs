use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub asker_providers: HashMap<String, AskerProviderConfig>,
    pub judge: OpenAiLikeConfig,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AskerProviderConfig {
    Openai(OpenAiLikeConfig),
    Gemini(GeminiConfig),
}

#[derive(Debug, Deserialize, Clone)]
pub struct OpenAiLikeConfig {
    pub base_url: String,
    pub api_key_env: String,
    pub default_model: Option<String>,
    pub system_prompt: Option<String>,
    pub timeout_secs: Option<u64>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct GeminiConfig {
    pub api_key_env: String,
    pub base_url: Option<String>,
    pub system_prompt: Option<String>,
    pub timeout_secs: Option<u64>,
}
