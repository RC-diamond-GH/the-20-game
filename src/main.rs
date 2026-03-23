use clap::Parser;
use the_20_game::cli::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    the_20_game::run(cli).await
}
