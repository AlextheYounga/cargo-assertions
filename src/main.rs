use std::env;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(name = "cargo-assertions")]
struct Args {
    #[arg(long, default_value = "tests/ASSERTIONS.md")]
    output: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let root = env::current_dir()?;
    cargo_assertions::write_assertions_file(&root, &args.output)
}
