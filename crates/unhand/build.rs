//! Gives the program its icon, which Unhand draws itself, and asks Windows to
//! run it as administrator: nobody else may cut the network.

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use unhand_look::{Face, Mood, icon, icon_image};

const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="PacifAIst.Unhand" version="1.0.0.0"/>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <activeCodePage xmlns="http://schemas.microsoft.com/SMI/2019/WindowsSettings">UTF-8</activeCodePage>
    </windowsSettings>
  </application>
</assembly>
"#;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=build.rs");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return Ok(());
    }
    let file = PathBuf::from(env::var("OUT_DIR")?).join("unhand.ico");
    fs::write(&file, icon_file(&[16, 20, 24, 32, 40, 48, 64, 128])?)?;
    winresource::WindowsResource::new()
        .set_icon(
            file.to_str()
                .ok_or("the build folder has an unusual name")?,
        )
        .set_manifest(MANIFEST)
        .set("ProductName", "Unhand")
        .set("FileDescription", "Unhand")
        .set("LegalCopyright", "AGPL-3.0, github.com/PacifAIst/unhand")
        .compile()?;
    Ok(())
}

/// An `.ico` file: a list of contents, then every picture in it.
fn icon_file(sizes: &[u16]) -> Result<Vec<u8>, Box<dyn Error>> {
    const HEAD: usize = 6;
    const ENTRY: usize = 16;
    let pictures = sizes
        .iter()
        .map(|&size| icon_image(&icon(Face::Hand, Mood::Guarding { night: false }, size)));
    let mut contents = Vec::new();
    let mut body = Vec::new();
    for (&size, picture) in sizes.iter().zip(pictures) {
        let start = HEAD + ENTRY * sizes.len() + body.len();
        let side = u8::try_from(size)?;
        contents.extend([side, side, 0, 0, 1, 0, 32, 0]);
        contents.extend(u32::try_from(picture.len())?.to_le_bytes());
        contents.extend(u32::try_from(start)?.to_le_bytes());
        body.extend(picture);
    }
    let count = u16::try_from(sizes.len())?.to_le_bytes();
    let head = [0, 0, 1, 0, count[0], count[1]];
    Ok([head.as_slice(), &contents, &body].concat())
}
