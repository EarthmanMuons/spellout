use anyhow::Result;
use xshell::cmd;

use crate::Config;
use crate::commands::{bacon_cmd, run_cargo};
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
            "bacon",
            "cargo-insta",
            "cargo-llvm-cov",
            "cargo-nextest",
        ],
    )
}

pub fn test_with_snapshots(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &["insta", "test", "--test-runner", "nextest"])
}

pub fn watch_clippy(config: &Config) -> Result<()> {
    run_bacon(config, "clippy-all")
}

pub fn watch_doc(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &["doc", "--no-deps", "--open"])?;
    run_bacon(config, "doc")
}

fn run_bacon(config: &Config, job: &str) -> Result<()> {
    let sh = project_shell()?;
    if let Some(cmd) = bacon_cmd(config, &sh) {
        cmd.arg(job).run()?;
    }
    Ok(())
}
