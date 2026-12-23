//! Unhand takes a stranger's hand off your mum's mouse.
//!
//! This is the program that sits beside the clock. The decisions are in
//! `unhand-core`, the watching in `unhand-eye`, the cutting in `unhand-gate`
//! and the drawing in `unhand-look`.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod event;
#[cfg(windows)]
mod glass;
#[cfg(windows)]
mod settings;
#[cfg(windows)]
mod startup;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod tray;

#[cfg(windows)]
fn main() {
    if !system::is_alone() {
        return;
    }
    // Over Remote Desktop every hand is a remote one, and the first move of the
    // mouse would lock its owner out.
    if system::is_remote_session() {
        return system::say(system::language().not_over_remote_desktop());
    }
    let is_quiet = std::env::args().any(|word| word == "--quiet");
    match app::App::start(is_quiet) {
        Ok(app) => app.run(),
        Err(error) => system::say(&format!("Unhand: {error}")),
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Unhand guards Windows PCs. On this system, try the gallery in unhand-look.");
}
