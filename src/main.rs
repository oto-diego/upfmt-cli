use std::env;
use std::io::{self, BufRead, BufReader, Write};

use upfmt::{format_compact, format_csv_header, format_csv_row, format_verbose, parse_seconds};

enum CliError {
    Usage(String),
    Io(io::Error),
}

impl From<io::Error> for CliError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

fn main() {
    let code = match run() {
        Ok(()) => 0,
        Err(CliError::Usage(message)) => {
            eprintln!("error: {message}");
            2
        }
        Err(CliError::Io(error)) => {
            eprintln!("error: {error}");
            1
        }
    };
    std::process::exit(code);
}

fn run() -> Result<(), CliError> {
    let mut csv = false;
    let mut verbose = false;
    let mut values = Vec::new();

    for arg in env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            "--csv" => csv = true,
            "--verbose" => verbose = true,
            value if value.starts_with('-') => {
                return Err(CliError::Usage(format!("unknown flag {value}")));
            }
            value => values.push(value.to_string()),
        }
    }

    if csv {
        println!("{}", format_csv_header());
    }

    if values.is_empty() {
        read_stdin(csv, verbose)?;
    } else {
        for value in values {
            emit(&value, csv, verbose)?;
        }
    }

    Ok(())
}

fn read_stdin(csv: bool, verbose: bool) -> Result<(), CliError> {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        emit(&line, csv, verbose)?;
    }

    Ok(())
}

fn emit(raw: &str, csv: bool, verbose: bool) -> Result<(), CliError> {
    let total = parse_seconds(raw)
        .map_err(|error| CliError::Usage(format!("invalid seconds {raw:?}: {error}")))?;

    if csv {
        println!("{}", format_csv_row(total));
    } else if verbose {
        println!("{}", format_verbose(total));
    } else {
        println!("{}", format_compact(total));
    }

    Ok(())
}

fn print_help() {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "upfmt [--csv] [--verbose] [SECONDS ...]");
    let _ = writeln!(out, "With no SECONDS, read one value per line from stdin.");
}
