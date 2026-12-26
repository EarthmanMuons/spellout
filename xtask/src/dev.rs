use anyhow::Result;
use xshell::cmd;

use crate::Config;
use crate::commands::run_cargo;
use crate::utils::project_shell;

pub fn install_rust_deps(config: &Config) -> Result<()> {
    let sh = project_shell()?;

    cmd!(sh, "rustup toolchain add stable --component clippy").run()?;
    cmd!(sh, "rustup toolchain add nightly --component rustfmt").run()?;

    run_cargo(
        config,
        &sh,
        &[
            "install",
            "cargo-insta",
            "cargo-llvm-cov",
            "cargo-nextest",
            "cargo-watch",
        ],
    )
}

pub fn test_with_snapshots(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &["insta", "test", "--test-runner", "nextest"])
}

pub fn watch_clippy(config: &Config) -> Result<()> {
    let sh = project_shell()?;

    println!("\nPress Ctrl-C to stop the program.");
    run_cargo(
        config,
        &sh,
        &["watch", "--why", "-x", "clippy --locked --all-targets"],
    )
}

pub fn watch_doc(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &["doc", "--no-deps", "--open"])?;

    println!("\nPress Ctrl-C to stop the program.");
    run_cargo(
        config,
        &sh,
        &["watch", "--postpone", "--why", "-x", "doc --no-deps"],
    )
}
