use clap::{CommandFactory, Parser};
use crate::cli::Cli;

pub mod cli;
pub mod parser;
pub mod error;
pub mod macros;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    match cli.exec().await {
        Ok(_) => (),
        Err(e) => {
            let mut cmd = Cli::command();
            cmd.error(e.kind, e.message).exit();
        }
    }
}