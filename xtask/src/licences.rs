//! Gathers the licence of everything that ends up inside the program.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

/// Every licence, each followed by whatever comes under it.
type Licences = BTreeMap<String, BTreeSet<String>>;

/// The text that goes with the download. `which` tells Cargo what is inside.
pub fn gather(which: &[&str]) -> Result<String, Box<dyn Error>> {
    let mut licences = Licences::new();
    add_fonts(&mut licences)?;
    add_crates(&mut licences, which)?;
    Ok(written_out(&licences))
}

fn add_fonts(licences: &mut Licences) -> Result<(), Box<dyn Error>> {
    let folder = Path::new("crates/unhand-look/fonts");
    for (font, file) in [
        ("The font Atkinson Hyperlegible", "atkinson-license.txt"),
        ("The font Noto Sans SC", "noto-sans-sc-license.txt"),
    ] {
        let text = fs::read_to_string(folder.join(file))?;
        licences.entry(tidy(&text)).or_default().insert(font.into());
    }
    Ok(())
}

/// Looks up the licence of every crate that ends up in the programs.
fn add_crates(licences: &mut Licences, which: &[&str]) -> Result<(), Box<dyn Error>> {
    let listed = Command::new("cargo")
        .args(["tree", "--locked", "--edges", "normal", "--prefix", "none"])
        .args(["--format", "{p}"])
        .args(which)
        .output()?;
    if !listed.status.success() {
        return Err(String::from_utf8_lossy(&listed.stderr).into());
    }
    let library = library()?;
    for line in String::from_utf8(listed.stdout)?.lines() {
        // A line reads `tiny-skia v0.12.0`, sometimes with a remark behind it.
        let mut words = line.split(' ');
        let (Some(name), Some(version)) = (words.next(), words.next()) else {
            continue;
        };
        if name.starts_with("unhand") {
            continue;
        }
        let folder = library.join(format!("{name}-{}", version.trim_start_matches('v')));
        let texts = licence_of(&folder)?;
        if texts.is_empty() {
            return Err(format!("{} has no licence", folder.display()).into());
        }
        for text in texts {
            licences
                .entry(text)
                .or_default()
                .insert(format!("{name} {version}"));
        }
    }
    Ok(())
}

/// Where Cargo keeps the source of every crate that it fetched from crates.io.
fn library() -> Result<PathBuf, Box<dyn Error>> {
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::home_dir().map(|home| home.join(".cargo")))
        .ok_or("Cargo has no home")?;
    fs::read_dir(home.join("registry/src"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.to_string_lossy().contains("crates.io"))
        .ok_or_else(|| "Cargo hasn't fetched anything yet".into())
}

/// The licence files of a crate, or else the notice at the top of its code.
fn licence_of(folder: &Path) -> Result<Vec<String>, Box<dyn Error>> {
    let mut texts = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_ascii_lowercase();
        let name = name.to_string_lossy();
        if path.is_file()
            && ["licen", "copying", "notice"]
                .iter()
                .any(|word| name.starts_with(word))
        {
            texts.push(tidy(&fs::read_to_string(path)?));
        }
    }
    if texts.is_empty() {
        let code = fs::read_to_string(folder.join("src/lib.rs"))?;
        if let Some((notice, _)) = code
            .strip_prefix("/*")
            .and_then(|rest| rest.split_once("*/"))
        {
            let lines = notice
                .lines()
                .map(|line| line.trim_start_matches([' ', '*']));
            texts.push(tidy(&lines.collect::<Vec<_>>().join("\n")));
        }
    }
    Ok(texts)
}

/// The same text whatever system it was written on, so that equal ones meet.
fn tidy(text: &str) -> String {
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
    lines.join("\n").trim_matches('\n').to_owned()
}

fn written_out(licences: &Licences) -> String {
    const THANKS: &str = "Unhand is built with the work of others. Thank you.\n";
    const LINE: &str = "----------------------------------------------------------------";
    licences
        .iter()
        .map(|(licence, works)| {
            let works: Vec<&str> = works.iter().map(String::as_str).collect();
            format!("\n{LINE}\n{}\n{LINE}\n\n{licence}\n", works.join("\n"))
        })
        .fold(THANKS.to_owned(), |all, part| all + &part)
}
