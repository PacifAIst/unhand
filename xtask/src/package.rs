//! Makes the download, `target/unhand.zip`: the program, once it has passed the
//! zero-data check, and the licence of everything inside it. It also describes
//! the download for [`winget`](crate::winget).
//!
//! On Windows, `cargo xtask package` does it. Elsewhere it has to know which
//! system to build for: `cargo xtask package x86_64-pc-windows-gnu`.

use std::error::Error;
use std::io::{Cursor, Write};
use std::path::Path;
use std::{env, fs};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::{licences, run, winget, zero_data};

pub fn build(system: Option<&str>) -> Result<(), Box<dyn Error>> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?;
    let mut which = vec!["--package", "unhand"];
    which.extend(system.iter().flat_map(|system| ["--target", system]));
    let build = ["build", "--release", "--locked", "--target-dir", "target"];
    run("cargo", &[&build, which.as_slice()].concat())?;

    let program = Path::new("target")
        .join(system.unwrap_or_default())
        .join("release/unhand.exe");
    zero_data::check(&program.display().to_string())?;

    let files = [
        ("unhand.exe", fs::read(program)?),
        ("LICENSE.txt", fs::read("LICENSE")?),
        ("THIRD-PARTY.txt", licences::gather(&which)?.into_bytes()),
    ];
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        zip.start_file(format!("Unhand/{name}"), SimpleFileOptions::default())?;
        zip.write_all(&bytes)?;
    }
    let download = zip.finish()?.into_inner();
    fs::write("target/unhand.zip", &download)?;
    winget::describe(&download)?;
    println!("target/unhand.zip");
    Ok(())
}
