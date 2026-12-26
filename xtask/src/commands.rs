use std::env;

use anyhow::Result;
use which::which;
use xshell::{Cmd, Shell, cmd};

use crate::Config;

pub fn actionlint_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd(
        "actionlint",
        "https://github.com/rhysd/actionlint",
        config,
        sh,
    )
}

pub fn bacon_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd("bacon", "https://dystroy.org/bacon/", config, sh)
}

pub fn cargo_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd(
        "cargo",
        "https://www.rust-lang.org/learn/get-started",
        config,
        sh,
    )
}

pub fn cross_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd("cross", "https://github.com/cross-rs/cross", config, sh)
}

pub fn prettier_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd("prettier", "https://prettier.io", config, sh)
}

pub fn typos_cmd<'a>(config: &Config, sh: &'a Shell) -> Option<Cmd<'a>> {
    create_cmd("typos", "https://github.com/crate-ci/typos", config, sh)
}

pub fn run_cargo(config: &Config, sh: &Shell, args: &[&str]) -> Result<()> {
    if let Some(cmd) = cargo_cmd(config, sh) {
        cmd.args(args).run()?;
    }
    Ok(())
}

fn create_cmd<'a>(
    cmd_name: &str,
    install_url: &str,
    config: &Config,
    sh: &'a Shell,
) -> Option<Cmd<'a>> {
    if check_command(cmd_name, install_url, config).is_err() {
        return None;
    }

    let cmd = cmd!(sh, "{cmd_name}");

    Some(cmd)
}

fn check_command(cmd_name: &str, install_url: &str, config: &Config) -> Result<()> {
    // only ignore missing commands when not running in a CI environment
    let is_ci = env::var_os("CI").is_some();
    match which(cmd_name) {
        Ok(_) => {
            // the command exists, we're good
            Ok(())
        }
        Err(_) if config.ignore_missing_commands && !is_ci => {
            println!("Warning: command not found `{cmd_name}`");
            println!("Install: {install_url}");
            Err(anyhow::Error::msg("command is missing, but ignored"))
        }
        Err(_) if is_ci => {
            println!("Error: command not found `{cmd_name}`");
            println!("Install: {install_url}");
            std::process::exit(1);
        }
        Err(_) => {
            println!("Error: command not found `{cmd_name}`; skip this task with --ignore-missing");
            println!("Install: {install_url}");
            std::process::exit(1);
        }
    }
}
