//! Checks that Unhand cannot do what it promises not to do.
//!
//! It reads the finished program, the file people download. It fails if that
//! file is able to go online, listen to the keyboard, look at the screen or read
//! what other programs show. Then it reads the source, and fails if any part asks
//! where the pointer is or what is typed elsewhere, or could write down what it saw.

use std::error::Error;
use std::{fs, path::Path};

use object::{Object, read::File};

/// What the program must not be able to do, and the names that would let it.
const FORBIDDEN: [(&str, &[&str]); 4] = [
    (
        "go online",
        &[
            "ws2_32",
            "wsock32",
            "mswsock",
            "winhttp",
            "wininet",
            "urlmon",
            "dnsapi",
            "webio",
            "websocket",
            "msquic",
            "rasapi32",
            "iphlpapi",
            "netapi32",
            "WNetAddConnection",
            // With these it could ask another program to go online for it.
            "CoCreateInstance",
            "CoGetObject",
        ],
    ),
    (
        "listen to the keyboard",
        &[
            "GetAsyncKeyState",
            "GetKeyState",
            "GetKeyboardState",
            "ToUnicode",
            "ToUnicodeEx",
        ],
    ),
    (
        "look at the screen",
        &[
            "BitBlt",
            "StretchBlt",
            "PrintWindow",
            "GetDesktopWindow",
            "GetWindowDC",
            "dxgi",
            "d3d11",
        ],
    ),
    (
        "read what other programs show",
        &[
            "GetWindowTextW",
            "InternalGetWindowText",
            "GetClipboardData",
            "ReadProcessMemory",
        ],
    ),
];

/// Every part of the program.
const CRATES: [&str; 5] = [
    "unhand-core",
    "unhand-eye",
    "unhand-gate",
    "unhand-look",
    "unhand",
];

/// A promise about the source: what it must not do, the words that would break
/// it, and the files that are exempt.
struct Promise {
    ability: &'static str,
    words: &'static [&'static str],
    exempt: &'static [&'static str],
}

const PROMISES: [Promise; 2] = [
    Promise {
        ability: "see too much",
        words: &[
            "WH_KEYBOARD",
            "RID_INPUT",
            "RAWKEYBOARD",
            "lLastX",
            "GetCursorPos",
            ").pt",
        ],
        exempt: &[],
    },
    Promise {
        ability: "keep a log",
        words: &[
            "fs::write",
            "fs::copy",
            "File",
            "OpenOptions",
            "RegSet",
            "OutputDebugString",
        ],
        // These two write down what somebody chose, and where Windows finds Unhand.
        exempt: &["unhand/src/settings.rs", "unhand/src/startup.rs"],
    },
];

type Findings = Result<Vec<String>, Box<dyn Error>>;

/// Fails unless the program and the source keep the promise.
pub fn check(program: &str) -> Result<(), Box<dyn Error>> {
    let mut problems = Vec::new();
    let checks = [
        (check_program(Path::new(program)), program),
        (check_source(), "the source"),
    ];
    for (findings, what) in checks {
        match findings {
            Ok(found) if found.is_empty() => println!("ok  {what}"),
            Ok(found) => problems.extend(found.into_iter().map(|bad| format!("{what} {bad}"))),
            Err(error) => problems.push(format!("{what} can't be read: {error}")),
        }
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n").into())
    }
}

/// Looks through everything the program borrows from Windows, and through its
/// text, in case it means to borrow something later.
fn check_program(path: &Path) -> Findings {
    let bytes = fs::read(path)?;
    let borrowed: Vec<(String, String)> = File::parse(&*bytes)?
        .imports()?
        .iter()
        .map(|import| (lossy(import.library()), lossy(import.name())))
        .collect();

    let mut found = Vec::new();
    for (ability, names) in FORBIDDEN {
        for name in names {
            let is_borrowed = borrowed.iter().any(|(library, function)| {
                function == name || library.to_lowercase().starts_with(&format!("{name}."))
            });
            if is_borrowed || mentions(&bytes, name) {
                found.push(format!("could {ability}: it uses {name}"));
            }
        }
    }
    Ok(found)
}

/// Whether the file contains `name`, written the way Rust or Windows writes it.
fn mentions(bytes: &[u8], name: &str) -> bool {
    let wide: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let has = |needle: &[u8]| bytes.windows(needle.len()).any(|part| part == needle);
    has(name.as_bytes()) || has(&wide)
}

fn check_source() -> Findings {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../crates");
    let mut found = Vec::new();
    for name in CRATES {
        for file in fs::read_dir(folder.join(name).join("src"))? {
            let path = file?.path();
            let text = fs::read_to_string(&path)?;
            for promise in PROMISES {
                if promise.exempt.iter().any(|file| path.ends_with(file)) {
                    continue;
                }
                for word in promise.words.iter().filter(|word| text.contains(**word)) {
                    let (ability, path) = (promise.ability, path.display());
                    found.push(format!("could {ability}: {word} appears in {path}"));
                }
            }
        }
    }
    Ok(found)
}

fn lossy(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_source_keeps_the_promise() {
        assert_eq!(check_source().unwrap(), Vec::<String>::new());
    }

    #[test]
    fn names_are_found_in_either_spelling() {
        assert!(mentions(b"..ws2_32.dll..", "ws2_32"));
        assert!(mentions(b"..w\0s\x002\0_\x003\x002\0..", "ws2_32"));
        assert!(!mentions(b"..kernel32.dll..", "ws2_32"));
    }
}
