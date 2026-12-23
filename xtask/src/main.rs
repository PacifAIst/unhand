//! The jobs that belong to the project rather than to the program.
//!
//! ```text
//! cargo xtask zero-data target/release/unhand.exe
//! cargo xtask package
//! cargo xtask rehearse
//! cargo xtask site
//! ```
//!
//! See [`zero_data`], [`package`], [`rehearse`] and [`site`].

mod licences;
mod package;
mod rehearse;
mod site;
mod winget;
mod zero_data;

use std::error::Error;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::{fs, io};

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let done = match words.as_slice() {
        ["zero-data", program] => zero_data::check(program),
        ["package"] => package::build(None),
        ["package", system] => package::build(Some(system)),
        ["rehearse"] => rehearse::play(),
        ["site"] => site::build(),
        _ => Err("usage: cargo xtask zero-data <program.exe> | package | rehearse | site".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// Makes an empty folder, in the place of whatever an earlier run left there.
fn start_over(folder: &Path) -> io::Result<()> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)
}

fn run(program: &str, arguments: &[&str]) -> Result<(), Box<dyn Error>> {
    let status = Command::new(program)
        .args(arguments)
        .status()
        .map_err(|error| format!("can't start {program}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} failed").into())
    }
}
