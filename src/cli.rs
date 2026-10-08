use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
pub enum Command {
    Node {
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..=10))]
        concurrency: u32,
    },


    Submit {
        #[arg(required = true, num_args = 1..)]
        urls: Vec<String>,
    },


    Status {
        job: String,


        #[arg(short = 'f', long)]
        follow: bool,
    },

    Stats {
        job: String,
    },
}

#[derive(Parser, Debug)]
#[command(name = "crawl", about = "Distributed web crawler")]
pub struct Cli {
    #[arg(long, global = true, env = "REDIS_ADDR", default_value = "127.0.0.1:6379")]
    pub redis: String,

    #[command(subcommand)]
    pub command: Command,
}


