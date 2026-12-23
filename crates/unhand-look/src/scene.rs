use tiny_skia::Pixmap;

use crate::{Area, Face, Language, Page};

/// Something that can be pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// Stop guarding for half an hour.
    Rest,
    /// Guard again, now.
    Wake,
    /// Choose the icon by the clock.
    Wear(Face),
    /// Write the name of the person to call.
    Name,
    /// Start together with Windows, or stop doing so.
    Startup,
    /// Cut the internet when a stranger takes the mouse, or not.
    Cut,
    /// Open another page of the panel.
    Turn(Page),
    /// Choose a language.
    Speak(Language),
    /// Show what the warning looks like.
    Preview,
    /// Open the donation page.
    Donate,
    /// Close Unhand.
    TurnOff,
    /// Give this PC its network back.
    Reconnect,
}

/// A place in a picture that can be pressed.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// What pressing it does.
    pub press: Press,
    /// Where it is, in units of 1/96 inch.
    pub area: Area,
}

/// A picture, with the places in it that can be pressed.
#[derive(Clone, Debug)]
pub struct Scene {
    /// The picture. Its colors are already multiplied by their alpha.
    pub picture: Pixmap,
    /// The places that can be pressed, in reading order.
    pub spots: Vec<Spot>,
    /// How many pixels one unit takes.
    pub scale: f32,
}

impl Scene {
    /// What lies under a pixel of the picture.
    #[must_use]
    pub fn at(&self, x: f32, y: f32) -> Option<Press> {
        let (x, y) = (x / self.scale, y / self.scale);
        self.spots
            .iter()
            .find(|spot| spot.area.contains(x, y))
            .map(|spot| spot.press)
    }

    /// The place that comes after `from` in reading order, or before it.
    #[must_use]
    pub fn next(&self, from: Option<Press>, back: bool) -> Option<Press> {
        let count = self.spots.len();
        let here = self.spots.iter().position(|spot| Some(spot.press) == from);
        let next = match (here, back) {
            (None, false) => 0,
            (None, true) => count.checked_sub(1)?,
            (Some(here), false) => (here + 1) % count,
            (Some(here), true) => (here + count - 1) % count,
        };
        self.spots.get(next).map(|spot| spot.press)
    }
}
