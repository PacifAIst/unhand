//! Builds <https://unhand.pages.dev> into `site/public`, a folder that Cloudflare Pages
//! can publish as it is.
//!
//! It needs [Zola](https://www.getzola.org) and the browser target:
//! `rustup target add wasm32-unknown-unknown`.

use std::error::Error;
use std::{env, fs, path::Path};

use crate::{run, start_over};

const BROWSER: &str = "wasm32-unknown-unknown";

/// Compiles the demo, gathers the pictures and runs Zola.
pub fn build() -> Result<(), Box<dyn Error>> {
    env::set_current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))?;
    run(
        "cargo",
        &[
            "build",
            "--release",
            "--package",
            "unhand-demo",
            "--target",
            BROWSER,
            "--target-dir",
            "target",
        ],
    )?;

    let made = Path::new("site/static/made");
    start_over(made)?;
    let demo = Path::new("target")
        .join(BROWSER)
        .join("release/unhand_demo.wasm");
    fs::copy(demo, made.join("unhand.wasm"))?;
    for picture in fs::read_dir("assets")? {
        let picture = picture?;
        fs::copy(picture.path(), made.join(picture.file_name()))?;
    }
    run("zola", &["--root", "site", "build"])
}
