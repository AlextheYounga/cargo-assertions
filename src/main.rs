use std::env;

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(name = "cargo-assertions")]
struct Args;

fn main() -> Result<()> {
    let _args = Args::parse();
    let root = env::current_dir()?;
    cargo_assertions::write_assertions_file(&root)
}
