use anyhow::{Context, Result, anyhow};
use async_trait::async_trait;
use serde_json::json;
use std::env;

use crate::adapters::AskerAdapter;
use crate::config::OpenAiLikeConfig;
use crate::http::build_client;
use crate::models::OpenAiChatCompletionResponse;
use crate::prompts::default_asker_prompt;
use crate::types::QaTurn;

pub struct OpenAiAskerAdapter {
    client: reqwest::Client,
    cfg: OpenAiLikeConfig,
}

impl OpenAiAskerAdapter {
    pub fn new(cfg: OpenAiLikeConfig) -> Result<Self> {
        Ok(Self {
            client: build_client(cfg.timeout_secs)?,
            cfg,
        })
    }
}

#[async_trait]
impl AskerAdapter for OpenAiAskerAdapter {
    async fn ask_next_question(&self, history: &[QaTurn], rounds_left: u8, model: &str) -> Result<String> {
        let api_key = env::var(&self.cfg.api_key_env)
            .with_context(|| format!("缺少环境变量: {}", self.cfg.api_key_env))?;
        let url = format!(
            "{}/chat/completions",
            self.cfg.base_url.trim_end_matches('/')
        );

        let mut messages = vec![json!({
            "role": "system",
            "content": self.cfg.system_prompt.clone().unwrap_or_else(default_asker_prompt),
        })];

        for turn in history {
            messages.push(json!({
                "role": "assistant",
                "content": turn.question,
            }));
            messages.push(json!({
                "role": "user",
                "content": turn.answer.as_cn(),
            }));
        }

        messages.push(json!({
            "role": "user",
            "content": format!(
                "请提出下一条问题。剩余轮数: {rounds_left}。只输出一个问题句，不要解释。"
            ),
        }));

        let chosen_model = if model.is_empty() {
            self.cfg
                .default_model
                .clone()
                .ok_or_else(|| anyhow!("asker_model 为空且配置中无 default_model"))?
        } else {
            model.to_string()
        };

        let req_body = json!({
            "model": chosen_model,
            "temperature": 0.4,
            "messages": messages,
        });

        let resp: OpenAiChatCompletionResponse = self
            .client
            .post(url)
            .bearer_auth(api_key)
            .json(&req_body)
            .send()
            .await
            .context("请求 OpenAI 兼容接口失败")?
            .error_for_status()
            .context("OpenAI 兼容接口返回错误状态")?
            .json()
            .await
            .context("解析 OpenAI 兼容响应失败")?;

        let content = resp
            .choices
            .first()
            .and_then(|c| c.message.content.clone())
            .unwrap_or_default();
        Ok(content)
    }
}
