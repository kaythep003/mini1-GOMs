use clap::{Parser, Subcommand};

#[derive(Subcommand, Debug)]
pub enum Command {
    Node,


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


