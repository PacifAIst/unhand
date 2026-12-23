//! Describes the download for winget, the package manager of Windows, so that
//! `winget install PacifAIst.Unhand` finds it.

use std::error::Error;
use std::fmt::Write;
use std::fs;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::start_over;

/// Fills in the pages in `packaging/winget` and leaves them in `target/winget`,
/// ready for `wingetcreate submit`.
pub fn describe(download: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut sum = String::new();
    for byte in Sha256::digest(download) {
        write!(sum, "{byte:02X}")?;
    }
    let ready = Path::new("target/winget");
    start_over(ready)?;
    for page in fs::read_dir("packaging/winget")? {
        let page = page?;
        let text = fs::read_to_string(page.path())?
            .replace("{version}", env!("CARGO_PKG_VERSION"))
            .replace("{sha256}", &sum);
        fs::write(ready.join(page.file_name()), text)?;
    }
    Ok(())
}
