mod cli;
mod connection;
mod commands;
mod fetch;
mod node;

use clap::Parser;
use cli::{Cli, Command};
use connection::Ctx;
use std::time::Duration;


#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Node => run_node(&cli.redis).await,
        Command::Submit { urls } => submit(&cli.redis, urls).await,
        Command::Status { job, follow } => status(&cli.redis, &job, follow).await,
        Command::Stats { job } => stats(&cli.redis, &job).await,
    }
}

async fn run_node(redis_addr: &str) -> anyhow::Result<()> {
    let ctx = Ctx::new(redis_addr).await?;
    println!("node started");

    let _ = ctx;
    Ok(())
}

async fn submit(redis_addr: &str, urls: Vec<String>) -> anyhow::Result<()> {
    let ctx = Ctx::new(redis_addr).await?;
    let mut conn = ctx.redis.clone();
    for url in urls {

        let job_id = "TODO";
        println!("job {job_id} {url}");
    }
    let _ = &mut conn;
    Ok(())
}

async fn status(redis_addr: &str, job: &str, follow: bool) -> anyhow::Result<()> {
    let ctx = Ctx::new(redis_addr).await?;
    let mut conn = ctx.redis.clone();
    let mut last = String::new();

    loop {

        let line = format!("crawled {} frontier {} in flight {} {}", 0, 0, 0, "running");
        let done = false;


        if line != last {
            println!("{line}");
            last = line;
        }

        if !follow || done {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let _ = (&mut conn, job);
    Ok(())
}

async fn stats(redis_addr: &str, job: &str) -> anyhow::Result<()> {
    let ctx = Ctx::new(redis_addr).await?;
    let mut conn = ctx.redis.clone();

    println!("files: {} extensions: {} words: {}", 0, 0, 0);
    let _ = (&mut conn, job);
    Ok(())
}