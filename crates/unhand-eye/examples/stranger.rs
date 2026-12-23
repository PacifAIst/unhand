//! Uses the mouse without a hand, to try Unhand without a second computer.
//!
//! ```text
//! cargo run -p unhand-eye --example stranger          moves it, as a remote tool does
//! cargo run -p unhand-eye --example stranger scrolls  as the software of a mouse does
//! ```

#[cfg(windows)]
fn main() {
    use std::{thread::sleep, time::Duration};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
    };

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "40 bytes"
    )]
    const SIZE: i32 = size_of::<INPUT>() as i32;

    let scrolls = std::env::args().any(|word| word == "scrolls");
    for step in 0..40 {
        let mi = if scrolls {
            MOUSEINPUT {
                mouseData: 120,
                dwFlags: MOUSEEVENTF_WHEEL,
                ..Default::default()
            }
        } else {
            MOUSEINPUT {
                dx: if step < 20 { 6 } else { -6 },
                dwFlags: MOUSEEVENTF_MOVE,
                ..Default::default()
            }
        };
        let nudge = INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 { mi },
        };
        // SAFETY: `nudge` is a complete mouse INPUT and its size is passed with it.
        unsafe { SendInput(&[nudge], SIZE) };
        sleep(Duration::from_millis(15));
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The eye only runs on Windows.");
}
