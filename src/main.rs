mod cli;
mod connection;
mod commands;
mod node;
mod fetch;

use clap::Parser;
use cli::{Cli, Command};
use connection::Ctx;



#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Node => node::run(Ctx::new(&cli.redis).await?).await,
        Command::Submit { urls } => commands::submit(&cli.redis, urls).await,
        Command::Status { job, follow } => commands::status(&cli.redis, &job, follow).await,
        Command::Stats { job } => commands::stats(&cli.redis, &job).await,
    }
}

