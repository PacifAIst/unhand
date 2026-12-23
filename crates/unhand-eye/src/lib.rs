//! The eye: it learns one bit per mouse event, device or software.
//!
//! It asks Windows two questions about every event and nothing else:
//!
//! 1. [Did a program send it?](mark) Windows marks events that did not come
//!    from a device.
//! 2. [Is the mouse it came from really there?](source) Some remote tools
//!    install a mouse driver of their own to avoid the mark.
//!
//! If the answer is a stranger's hand, the eye stops that hand on the spot and
//! raises the alarm. It never reads where the pointer is, never listens to the
//! keyboard, never looks at the screen, and it remembers nothing.

#![cfg(windows)]

mod mark;
mod source;
mod state;
mod watch;

pub use watch::Eye;
