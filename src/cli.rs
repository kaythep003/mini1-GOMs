use clap::{Parser, Subcommand};
use std::collections::HashMap;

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
    /// Redis address (host:port)
    #[arg(long, global = true, env = "REDIS_ADDR", default_value = "127.0.0.1:6379")]
    pub redis: String,

    #[command(subcommand)]
    pub command: Command,
}


pub struct WebStats {
    // the total number of (unique) files found
    pub num_files: usize,
    // the total number of (unique) file extensions (.jpg is different from .jpeg)
    pub num_exts: usize,
    // the total number of files for each extension
    pub ext_counts: HashMap<String, usize>,
    // the total number of words in all HTML files combined, excluding
    // all HTML tags, attributes, and HTML comments
    pub total_word_count: u64,
}