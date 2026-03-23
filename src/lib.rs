use anyhow::{Context, Result};

pub mod adapters;
pub mod cli;
pub mod config;
pub mod game;
pub mod http;
pub mod judge;
pub mod models;
pub mod prompts;
pub mod types;

use adapters::build_asker;
use cli::Cli;
use config::AppConfig;
use judge::DeepSeekJudge;

pub async fn run(cli: Cli) -> Result<()> {
    let cfg_text = std::fs::read_to_string(&cli.config)
        .with_context(|| format!("读取配置文件失败: {}", cli.config.display()))?;
    let config: AppConfig = serde_yaml::from_str(&cfg_text).context("解析 YAML 配置失败")?;

    let provider_cfg = config
        .asker_providers
        .get(&cli.asker_provider)
        .with_context(|| format!("asker_provider 不存在: {}", cli.asker_provider))?;

    let asker = build_asker(provider_cfg)?;
    let judge = DeepSeekJudge::new(config.judge)?;

    game::run_game(
        asker.as_ref(),
        &judge,
        &cli.target,
        &cli.asker_model,
        cli.max_rounds,
    )
    .await
}
