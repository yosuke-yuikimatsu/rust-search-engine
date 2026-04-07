use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rust-search-engine", )]
/// Search engine in Rust 
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Creates embeddings for all files int the given directory and stores them in a provided database
    Index(IndexArgs),
    /// Searches for files relevant to provided query in the given directory
    Search(SearchArgs),
    /// Serves a local web app with interfaces for searching
    Serve(ServeArgs),
}

#[derive(Args, Debug)]
pub struct IndexArgs {
    #[arg(long)]
    pub dir_path: String,
    #[arg(long, default_value_t = String::from("lancedb_data"))]
    pub db_name: String,
}

#[derive(Args, Debug)]
pub struct SearchArgs {
    #[arg(long)]
    pub dir_path: String,
    #[arg(long, default_value_t = String::from("lancedb_data"))]
    pub db_name: String,
    #[arg(long)]
    pub query: String,
}

#[derive(Args, Debug)]
pub struct ServeArgs {
    #[arg(long, default_value_t = String::from("lancedb_data"))]
    pub db_name: String,
    #[arg(long, default_value_t = 8080)]
    pub address: u16,
}
