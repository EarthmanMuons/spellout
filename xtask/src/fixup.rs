use anyhow::Result;

use crate::Config;
use crate::commands::{actionlint_cmd, prettier_cmd, run_cargo, typos_cmd};
use crate::utils::{find_files, project_shell, to_relative_paths};

pub fn everything(config: &Config) -> Result<()> {
    spelling(config)?; // affects all file types; run this first
    github_actions(config)?;
    markdown(config)?;
    rust(config)?;
    Ok(())
}

pub fn spelling(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    if let Some(cmd) = typos_cmd(config, &sh) {
        cmd.arg("--write-changes").run()?;
    }
    Ok(())
}

pub fn github_actions(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    if let Some(cmd) = actionlint_cmd(config, &sh) {
        cmd.run()?;
    }
    Ok(())
}

pub fn markdown(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    if let Some(cmd) = prettier_cmd(config, &sh) {
        let markdown_files = find_files(sh.current_dir(), "md")?;
        let relative_paths = to_relative_paths(markdown_files, sh.current_dir());
        cmd.args(["--prose-wrap", "always", "--write"])
            .args(relative_paths)
            .run()?;
    }
    Ok(())
}

pub fn rust(config: &Config) -> Result<()> {
    lint_rust(config)?;
    format_rust(config)?;
    Ok(())
}

fn lint_rust(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(
        config,
        &sh,
        &["fix", "--allow-no-vcs", "--all-targets", "--edition-idioms"],
    )?;
    run_cargo(
        config,
        &sh,
        &["clippy", "--fix", "--allow-no-vcs", "--all-targets"],
    )?;
    run_cargo(
        config,
        &sh,
        &["clippy", "--all-targets", "--", "-D", "warnings"],
    )
}

fn format_rust(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &["+nightly", "fmt"])
}
