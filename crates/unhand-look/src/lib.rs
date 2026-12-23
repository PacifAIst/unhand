//! Everything Unhand shows, drawn in plain Rust with no operating-system code.
//!
//! The program hands over what it knows and gets back a picture and the places
//! in it that can be pressed. The same picture comes out on every computer, so
//! all of it can be checked without a Windows PC:
//!
//! ```text
//! cargo run -p unhand-look --example gallery
//! ```

#![forbid(unsafe_code)]

mod canvas;
mod card;
mod color;
mod icon;
mod lettering;
mod panel;
mod scene;
mod words;

pub use canvas::Area;
pub use card::{Card, Outcome};
pub use icon::{Face, Mood, icon, icon_image};
pub use lettering::Fonts;
pub use panel::{Page, Panel};
pub use scene::{Press, Scene, Spot};
pub use words::Language;
