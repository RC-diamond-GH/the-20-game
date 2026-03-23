use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "LLM 自玩 20 个问题的 CLI 游戏")]
pub struct Cli {
    /// 要猜的目标事物（例如：猫、钢琴、太阳）
    pub target: String,

    /// 配置文件路径
    #[arg(long, default_value = "config.yaml")]
    pub config: PathBuf,

    /// 提问者 LLM 提供商 ID（在 config.asker_providers 里定义）
    #[arg(long)]
    pub asker_provider: String,

    /// 提问者模型 ID
    #[arg(long)]
    pub asker_model: String,

    /// 最大提问轮数（默认 20）
    #[arg(long, default_value_t = 20)]
    pub max_rounds: u8,
}

#[cfg(test)]
mod tests {
    use super::Cli;
    use clap::Parser;

    #[test]
    fn parses_default_max_rounds() {
        let cli = Cli::parse_from([
            "the-20-game",
            "CPU",
            "--asker-provider",
            "openai_compatible",
            "--asker-model",
            "gpt-4.1",
        ]);
        assert_eq!(cli.max_rounds, 20);
    }

    #[test]
    fn parses_custom_max_rounds() {
        let cli = Cli::parse_from([
            "the-20-game",
            "CPU",
            "--asker-provider",
            "openai_compatible",
            "--asker-model",
            "gpt-4.1",
            "--max-rounds",
            "7",
        ]);
        assert_eq!(cli.max_rounds, 7);
    }
}
