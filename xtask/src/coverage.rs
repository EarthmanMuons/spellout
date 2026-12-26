use anyhow::Result;

use crate::Config;
use crate::commands::run_cargo;
use crate::utils::project_shell;

const REPORT_ARGS: [&str; 4] = ["llvm-cov", "nextest", "--ignore-filename-regex", "xtask"];

pub fn html_report(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &[&REPORT_ARGS[..], &["--open"]].concat())
}

pub fn report_summary(config: &Config) -> Result<()> {
    let sh = project_shell()?;
    run_cargo(config, &sh, &REPORT_ARGS)
}
