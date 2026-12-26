#![deny(clippy::all)]
#![warn(clippy::nursery, clippy::pedantic)]

use std::collections::HashMap;
use std::io::{self, BufRead, BufWriter, IsTerminal, Write};

use anyhow::{Context, Result};
use clap::error::{ContextKind, ContextValue, ErrorKind};
use clap::{CommandFactory, Parser};
use clap_complete::Shell;
use spellabet::{PhoneticConverter, SpellingAlphabet};

use crate::cli::{Alphabet, Asset, Cli};

mod cli;

fn main() -> Result<()> {
    let mut writer = stdout_writer();
    let result = run(Cli::parse(), &mut writer).and_then(|()| Ok(writer.flush()?));

    match result {
        Err(err) if is_broken_pipe(&err) => Ok(()),
        result => result,
    }
}

// Flush each line for interactive use, but buffer when redirected.
fn stdout_writer() -> Box<dyn Write> {
    let stdout = io::stdout().lock();
    if stdout.is_terminal() {
        Box::new(stdout)
    } else {
        Box::new(BufWriter::new(stdout))
    }
}

fn is_broken_pipe(err: &anyhow::Error) -> bool {
    err.downcast_ref::<io::Error>()
        .is_some_and(|err| err.kind() == io::ErrorKind::BrokenPipe)
}

fn run(cli: Cli, writer: &mut impl Write) -> Result<()> {
    if let Some(asset) = cli.generate {
        match asset {
            Asset::ManPage => generate_man_page(writer)?,
            Asset::Bash => generate_completions(Shell::Bash, writer)?,
            Asset::Elvish => generate_completions(Shell::Elvish, writer)?,
            Asset::Fish => generate_completions(Shell::Fish, writer)?,
            Asset::Powershell => generate_completions(Shell::PowerShell, writer)?,
            Asset::Zsh => generate_completions(Shell::Zsh, writer)?,
        }
        return Ok(());
    }

    let alphabet = match cli.alphabet {
        Alphabet::Jan => SpellingAlphabet::Jan,
        Alphabet::Lapd => SpellingAlphabet::Lapd,
        Alphabet::Nato => SpellingAlphabet::Nato,
        Alphabet::RoyalNavy => SpellingAlphabet::RoyalNavy,
        Alphabet::UsFinancial => SpellingAlphabet::UsFinancial,
        Alphabet::WesternUnion => SpellingAlphabet::WesternUnion,
    };

    let mut converter = PhoneticConverter::new(&alphabet).nonce_form(cli.nonce_form);

    if let Some(overrides_str) = cli.overrides {
        let overrides_map = parse_overrides(&overrides_str).context("Failed to parse overrides")?;
        converter = converter.with_overrides(overrides_map);
    }

    if cli.dump_alphabet {
        converter.dump_alphabet(writer, cli.verbose)?;
        return Ok(());
    }

    if cli.input.is_empty() {
        // Check standard input
        if io::stdin().is_terminal() {
            // No data was provided to stdin
            let mut cmd = Cli::command();
            eprintln!("{}\n", cmd.render_usage());
            let mut err = clap::Error::new(ErrorKind::MissingRequiredArgument).with_cmd(&cmd);
            err.insert(
                ContextKind::InvalidArg,
                ContextValue::Strings(vec!["[STRING]...".to_string()]),
            );
            err.exit();
        }
        // Data was provided to stdin
        let lines = io::stdin().lock().lines();
        for line in lines {
            let input = line.context("Failed to read line from stdin")?;
            process_input(&input, &converter, cli.verbose, writer)?;
        }
        return Ok(());
    }

    for input in cli.input {
        process_input(&input, &converter, cli.verbose, writer)?;
    }

    Ok(())
}

fn process_input(
    input: &str,
    converter: &PhoneticConverter,
    verbose: bool,
    writer: &mut impl Write,
) -> io::Result<()> {
    if verbose {
        write!(writer, "{input} -> ")?;
    }
    writeln!(writer, "{}", converter.convert(input))
}

fn parse_overrides(input: &str) -> Result<HashMap<char, String>> {
    let mut overrides_map = HashMap::new();

    for s in input.split(',') {
        let (key_str, value) = s
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("Invalid override (missing '='): {s}"))?;

        if value.contains('=') {
            anyhow::bail!("Invalid override (extra '='): {s}");
        }

        if key_str.chars().count() != 1 {
            anyhow::bail!("Key in override is not a single character: {s}");
        }

        let key = key_str.chars().next().unwrap(); // safe to unwrap because we checked the length

        if value.is_empty() {
            anyhow::bail!("Empty value in override: {s}");
        }

        overrides_map.insert(key, value.to_string());
    }

    Ok(overrides_map)
}

fn generate_completions(shell: Shell, writer: &mut impl Write) -> io::Result<()> {
    let mut cmd = Cli::command();
    let bin_name = env!("CARGO_BIN_NAME");

    // clap_complete panics on write errors, so render to memory first.
    let mut buf = Vec::new();
    clap_complete::generate(shell, &mut cmd, bin_name, &mut buf);
    writer.write_all(&buf)
}

fn generate_man_page(writer: &mut impl Write) -> io::Result<()> {
    let cmd = Cli::command();
    clap_mangen::Man::new(cmd).render(writer)
}

#[test]
fn verify_cli() {
    Cli::command().debug_assert();
}
