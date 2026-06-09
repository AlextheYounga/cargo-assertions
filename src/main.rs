use std::env;
use std::ffi::OsString;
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
    let args = Args::parse_from(normalized_args(env::args_os().collect()));
    let root = env::current_dir()?;
    cargo_assertions::write_assertions_file(&root, &args.output)
}

fn normalized_args(mut args: Vec<OsString>) -> Vec<OsString> {
    if args.get(1).is_some_and(|arg| arg == "assertions") {
        args.remove(1);
    }

    args
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::normalized_args;

    #[test]
    fn keeps_direct_invocation_args_unchanged() {
        let args = vec![
            OsString::from("cargo-assertions"),
            OsString::from("--output"),
            OsString::from("docs/ASSERTIONS.md"),
        ];

        assert_eq!(
            normalized_args(args),
            vec![
                OsString::from("cargo-assertions"),
                OsString::from("--output"),
                OsString::from("docs/ASSERTIONS.md")
            ]
        );
    }

    #[test]
    fn removes_cargo_subcommand_token() {
        let args = vec![
            OsString::from("cargo-assertions"),
            OsString::from("assertions"),
            OsString::from("--output"),
            OsString::from("docs/ASSERTIONS.md"),
        ];

        assert_eq!(
            normalized_args(args),
            vec![
                OsString::from("cargo-assertions"),
                OsString::from("--output"),
                OsString::from("docs/ASSERTIONS.md")
            ]
        );
    }
}
