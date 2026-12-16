use clap::{Parser, Subcommand};
use std::env;
use std::ffi::OsString;
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(bin_name = "cargo xtask")]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Subcommand)]
enum Task {
    Lint,
}

fn main() -> ExitCode {
    match Cli::parse().task {
        Task::Lint => lint(),
    }
}

fn lint() -> ExitCode {
    let steps: [&[&str]; 2] = [
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        &["fmt", "--all", "--check"],
    ];

    let mut success = true;
    for args in steps {
        success &= cargo(args);
    }

    if success {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn cargo(args: &[&str]) -> bool {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let mut command = Command::new(cargo);

    // TODO: dylib search paths prepended by `cargo run` (PATH, LD_LIBRARY_PATH) are still inherited.
    for (key, _) in env::vars_os() {
        if key.to_str().is_some_and(is_set_by_cargo_run) {
            command.env_remove(key);
        }
    }

    command
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}

fn is_set_by_cargo_run(key: &str) -> bool {
    matches!(key, "CARGO" | "CARGO_MANIFEST_DIR" | "CARGO_MANIFEST_PATH")
        || key.starts_with("CARGO_PKG_")
}
