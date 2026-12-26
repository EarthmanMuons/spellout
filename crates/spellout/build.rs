#![deny(clippy::all)]
#![warn(clippy::nursery, clippy::pedantic)]

use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    emit_rerun_rules();

    let pkg_name = env!("CARGO_PKG_NAME").to_ascii_uppercase();

    let commit_hash = git_command(&["rev-parse", "HEAD"]).map(|hash| {
        println!("cargo::rustc-env={pkg_name}_COMMIT_HASH={hash}");
        hash[..12].to_string()
    });

    let commit_date = git_command(&["show", "-s", "--format=%cs"]).map(|date| {
        println!("cargo::rustc-env={pkg_name}_COMMIT_DATE={date}");
        date
    });

    let is_dirty = Command::new("git")
        .args(["diff", "--quiet", "HEAD", "--"])
        .status()
        .is_ok_and(|status| !status.success());

    if let (Some(hash), Some(date)) = (commit_hash, commit_date) {
        let dirty_flag = if is_dirty { ".dirty" } else { "" };
        let version = format!(
            "{} ({}{} {})",
            env!("CARGO_PKG_VERSION"),
            hash,
            dirty_flag,
            date
        );
        println!("cargo::rustc-env={pkg_name}_VERSION={version}");
    }
}

fn emit_rerun_rules() {
    println!("cargo::rerun-if-changed=.");
    println!("cargo::rerun-if-changed=../spellabet");

    // HEAD only changes on checkout, while its log also changes on commit.
    for git_file in ["HEAD", "logs/HEAD"] {
        if let Some(path) = git_command(&["rev-parse", "--git-path", git_file])
            // Cargo always reruns the build script when a watched path is missing.
            .filter(|path| Path::new(path).exists())
        {
            println!("cargo::rerun-if-changed={path}");
        }
    }
}

fn git_command(args: &[&str]) -> Option<String> {
    Command::new("git")
        .args(args)
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}
