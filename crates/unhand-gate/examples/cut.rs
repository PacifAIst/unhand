//! Cuts this PC's network for ten seconds, to see that it goes and comes back.
//! Run it as administrator.
//!
//! ```text
//! cargo run -p unhand-gate --example cut
//! ```

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use std::{thread::sleep, time::Duration};

    let cut = unhand_gate::Cut::now()?;
    println!("The network is cut. Try to open a page.");
    sleep(Duration::from_secs(10));
    drop(cut);
    println!("The network is back.");
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The gate only runs on Windows.");
}
