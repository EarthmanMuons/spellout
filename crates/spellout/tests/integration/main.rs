#![deny(clippy::all)]
#![warn(clippy::nursery, clippy::pedantic)]
// Miri does not support spawning processes.
#![cfg(not(miri))]

use std::io::Write;
use std::process::{Command, Output, Stdio};

use insta::assert_snapshot;

fn spellout(args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_spellout"));
    cmd.args(args)
        .env_remove("SPELLOUT_ALPHABET")
        .env_remove("SPELLOUT_NONCE_FORM")
        .env_remove("SPELLOUT_OVERRIDES")
        .env_remove("SPELLOUT_VERBOSE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    cmd
}

fn run_with_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = spellout(args).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> &str {
    str::from_utf8(&output.stdout).unwrap()
}

fn stderr(output: &Output) -> &str {
    str::from_utf8(&output.stderr).unwrap()
}

#[test]
fn test_arguments_print_on_separate_lines() {
    let output = spellout(&["Hi", "a1"]).output().unwrap();

    assert!(output.status.success());
    assert_snapshot!(stdout(&output), @r"
    HOTEL india
    alfa One
    ");
}

#[test]
fn test_verbose_arguments() {
    let output = spellout(&["--verbose", "Hi"]).output().unwrap();

    assert!(output.status.success());
    assert_snapshot!(stdout(&output), @"Hi -> HOTEL india");
}

#[test]
fn test_stdin_lines() {
    let output = run_with_stdin(&[], b"ab\r\n\nC");

    assert!(output.status.success());
    assert_eq!(stdout(&output), "alfa bravo\n\nCHARLIE\n");
}

#[test]
fn test_stdin_keeps_output_before_invalid_utf8() {
    let output = run_with_stdin(&[], b"ab\n\xff\n");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "alfa bravo\n");
    assert!(stderr(&output).contains("Failed to read line from stdin"));
}

#[test]
fn test_closed_stdout_exits_cleanly() {
    let mut child = spellout(&[]).spawn().unwrap();
    drop(child.stdout.take());
    // The child may exit before reading all of its input.
    let _ = child
        .stdin
        .take()
        .unwrap()
        .write_all(&b"abc\n".repeat(50_000));
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert_eq!(stderr(&output), "");
}

#[test]
fn test_environment_variables() {
    let output = spellout(&["ab"])
        .env("SPELLOUT_ALPHABET", "lapd")
        .env("SPELLOUT_NONCE_FORM", "1")
        .env("SPELLOUT_OVERRIDES", "b=baker")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert_snapshot!(stdout(&output), @"'a' as in adam, 'b' as in baker");
}

#[test]
fn test_invalid_override_fails() {
    let output = spellout(&["--overrides", "apple", "a"]).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("Failed to parse overrides"));
}

#[test]
fn test_unknown_alphabet_fails() {
    let output = spellout(&["--alphabet", "nope", "a"]).output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
}

#[test]
fn test_dump_alphabet() {
    let output = spellout(&["--dump-alphabet"]).output().unwrap();

    assert!(output.status.success());
    assert_eq!(stdout(&output).lines().count(), 26);
    assert!(stdout(&output).starts_with("a -> Alfa\n"));
}

#[test]
fn test_generate_assets() {
    for asset in ["man-page", "bash", "elvish", "fish", "powershell", "zsh"] {
        let output = spellout(&["--generate", asset]).output().unwrap();

        assert!(output.status.success(), "{asset} failed");
        assert!(!output.stdout.is_empty(), "{asset} is empty");
    }
}
