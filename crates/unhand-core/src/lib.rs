//! Every decision Unhand makes, in plain Rust with no operating-system code.
//!
//! Keeping the decisions here means anyone can read and test them without a
//! Windows PC. The demo on <https://unhand.pages.dev> runs this same code.

#![no_std]
#![forbid(unsafe_code)]

mod guard;
mod mouse;
mod origin;

pub use guard::{Action, Guard};
pub use mouse::Mouse;
pub use origin::{Motion, Origin};
