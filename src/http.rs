use anyhow::{Context, Result};
use reqwest::Client;
use std::time::Duration;

pub fn build_client(timeout_secs: Option<u64>) -> Result<Client> {
    let timeout = Duration::from_secs(timeout_secs.unwrap_or(60));
    Client::builder()
        .timeout(timeout)
        .build()
        .context("创建 HTTP 客户端失败")
}
