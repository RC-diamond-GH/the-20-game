use anyhow::{Context, Result, anyhow, bail};
use async_trait::async_trait;
use serde_json::json;
use std::env;

use crate::config::OpenAiLikeConfig;
use crate::http::build_client;
use crate::models::{JudgeToolArgs, OpenAiChatCompletionResponse};
use crate::prompts::default_judge_prompt;
use crate::types::JudgeAnswer;

#[async_trait]
pub trait Judge {
    async fn judge_question(&self, target: &str, question: &str) -> Result<JudgeAnswer>;
}

pub struct DeepSeekJudge {
    client: reqwest::Client,
    cfg: OpenAiLikeConfig,
}

impl DeepSeekJudge {
    pub fn new(cfg: OpenAiLikeConfig) -> Result<Self> {
        Ok(Self {
            client: build_client(cfg.timeout_secs)?,
            cfg,
        })
    }
}

#[async_trait]
impl Judge for DeepSeekJudge {
    async fn judge_question(&self, target: &str, question: &str) -> Result<JudgeAnswer> {
        let api_key = env::var(&self.cfg.api_key_env)
            .with_context(|| format!("缺少环境变量: {}", self.cfg.api_key_env))?;
        let url = format!(
            "{}/chat/completions",
            self.cfg.base_url.trim_end_matches('/')
        );
        let model = self
            .cfg
            .default_model
            .clone()
            .unwrap_or_else(|| "deepseek-chat".to_string());

        let req_body = json!({
            "model": model,
            "temperature": 0.0,
            "messages": [
                {
                    "role": "system",
                    "content": self.cfg.system_prompt.clone().unwrap_or_else(default_judge_prompt),
                },
                {
                    "role": "user",
                    "content": format!("目标事物: {target}\n当前问题: {question}")
                }
            ],
            "tools": [
                {
                    "type": "function",
                    "function": {
                        "name": "answer_20q",
                        "description": "返回20问判定结果",
                        "parameters": {
                            "type": "object",
                            "properties": {
                                "result": {
                                    "type": "string",
                                    "enum": ["是", "否", "或许是", "或许不是", "不知道", "你赢了"]
                                }
                            },
                            "required": ["result"],
                            "additionalProperties": false
                        }
                    }
                }
            ],
            "tool_choice": {
                "type": "function",
                "function": {
                    "name": "answer_20q"
                }
            }
        });

        let resp: OpenAiChatCompletionResponse = self
            .client
            .post(url)
            .bearer_auth(api_key)
            .json(&req_body)
            .send()
            .await
            .context("请求 DeepSeek 判定接口失败")?
            .error_for_status()
            .context("DeepSeek 判定接口返回错误状态")?
            .json()
            .await
            .context("解析 DeepSeek 判定响应失败")?;

        let choice = resp
            .choices
            .first()
            .ok_or_else(|| anyhow!("DeepSeek 未返回候选结果"))?;

        if let Some(tc) = choice.message.tool_calls.as_ref().and_then(|v| v.first()) {
            let args: JudgeToolArgs =
                serde_json::from_str(&tc.function.arguments).context("解析 tool arguments 失败")?;
            return JudgeAnswer::from_cn(&args.result);
        }

        if let Some(content) = choice.message.content.as_deref() {
            return JudgeAnswer::from_cn(content);
        }

        bail!("DeepSeek 判定响应既无 tool_calls 也无 content");
    }
}
