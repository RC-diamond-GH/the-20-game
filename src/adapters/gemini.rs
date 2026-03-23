use anyhow::{Context, Result};
use async_trait::async_trait;
use serde_json::json;
use std::env;

use crate::adapters::AskerAdapter;
use crate::config::GeminiConfig;
use crate::http::build_client;
use crate::models::GeminiGenerateContentResponse;
use crate::prompts::default_asker_prompt;
use crate::types::QaTurn;

pub struct GeminiAskerAdapter {
    client: reqwest::Client,
    cfg: GeminiConfig,
}

impl GeminiAskerAdapter {
    pub fn new(cfg: GeminiConfig) -> Result<Self> {
        Ok(Self {
            client: build_client(cfg.timeout_secs)?,
            cfg,
        })
    }
}

#[async_trait]
impl AskerAdapter for GeminiAskerAdapter {
    async fn ask_next_question(&self, history: &[QaTurn], rounds_left: u8, model: &str) -> Result<String> {
        let api_key = env::var(&self.cfg.api_key_env)
            .with_context(|| format!("缺少环境变量: {}", self.cfg.api_key_env))?;
        let base = self
            .cfg
            .base_url
            .clone()
            .unwrap_or_else(|| "https://generativelanguage.googleapis.com".to_string());
        let url = format!(
            "{}/v1beta/models/{}:generateContent?key={}",
            base.trim_end_matches('/'),
            model,
            api_key
        );

        let mut contents = Vec::new();
        for turn in history {
            contents.push(json!({
                "role": "model",
                "parts": [{ "text": turn.question }],
            }));
            contents.push(json!({
                "role": "user",
                "parts": [{ "text": turn.answer.as_cn() }],
            }));
        }
        contents.push(json!({
            "role": "user",
            "parts": [{
                "text": format!("请提出下一条问题。剩余轮数: {rounds_left}。只输出一个问题句，不要解释。")
            }],
        }));

        let req_body = json!({
            "systemInstruction": {
                "parts": [{
                    "text": self.cfg.system_prompt.clone().unwrap_or_else(default_asker_prompt)
                }]
            },
            "contents": contents,
            "generationConfig": {
                "temperature": 0.4
            }
        });

        let resp: GeminiGenerateContentResponse = self
            .client
            .post(url)
            .json(&req_body)
            .send()
            .await
            .context("请求 Gemini 接口失败")?
            .error_for_status()
            .context("Gemini 接口返回错误状态")?
            .json()
            .await
            .context("解析 Gemini 响应失败")?;

        let text = resp
            .candidates
            .and_then(|mut cands| cands.drain(..).next())
            .and_then(|cand| cand.content)
            .and_then(|content| content.parts)
            .map(|parts| {
                parts
                    .into_iter()
                    .filter_map(|p| p.text)
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_default();

        Ok(text)
    }
}
