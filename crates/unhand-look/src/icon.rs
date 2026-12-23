//! The icon by the clock, and its disguise.

use std::f32::consts::TAU;

use tiny_skia::{Path, PathBuilder, Pixmap, Transform};

use crate::canvas::{Area, Canvas, Ink};
use crate::color::{Color, DEEP_GOLD, GOLD, PLUM, WHITE};

/// The face Unhand shows by the clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    /// Its own: a hand.
    #[default]
    Hand,
    /// A disguise: the weather.
    Weather,
}

/// What the icon has to tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Unhand is on guard, by day or by night.
    Guarding {
        /// Whether it is dark outside. A disguise that shows the sun at midnight fools nobody.
        night: bool,
    },
    /// Unhand is resting.
    Resting,
}

/// Draws the icon by the clock, `size` pixels wide.
#[must_use]
pub fn icon(face: Face, mood: Mood, size: u16) -> Pixmap {
    let mut canvas = Canvas::new(16.0, 16.0, f32::from(size) / 16.0);
    let all = Area::new(0.0, 0.0, 16.0, 16.0);
    match (face, mood) {
        (Face::Weather, Mood::Guarding { night: true }) => moon(&mut canvas, all),
        (Face::Weather, _) => sun(&mut canvas, all),
        (Face::Hand, Mood::Resting) => badge(&mut canvas, all, RESTING),
        (Face::Hand, _) => badge(&mut canvas, all, Ink::Dawn(all)),
    }
    canvas.finish()
}

/// Turns a picture into the bytes that Windows keeps an icon in.
#[must_use]
pub fn icon_image(picture: &Pixmap) -> Vec<u8> {
    let (width, height) = (picture.width(), picture.height());
    let row = width as usize;
    let mut bytes = Vec::new();
    // The height counts twice: the picture, and an old-fashioned mask below it.
    for number in [40, width, 2 * height, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
        bytes.extend(number.to_le_bytes());
    }
    for line in picture.pixels().chunks(row).rev() {
        for pixel in line {
            let color = pixel.demultiply();
            bytes.extend([color.blue(), color.green(), color.red(), color.alpha()]);
        }
    }
    let mask = row.div_ceil(32) * 4 * height as usize;
    bytes.resize(bytes.len() + mask, 0);
    bytes
}

const RESTING: Ink = Ink::Flat(Color::hex(0x9A_84_90));
const MOON: Color = Color::hex(0xF7_C9_5E);

/// The hand on a square with round corners.
pub fn badge(canvas: &mut Canvas, area: Area, ground: impl Into<Ink>) {
    let unit = area.width / 16.0;
    canvas.round(area, 3.9 * unit, ground);
    let size = 0.129 * unit;
    let place =
        Transform::from_scale(size, size).post_translate(area.x + 6.55 * unit, area.y + 2.1 * unit);
    canvas.fill_moved(&hand(), WHITE, place);
}

/// A sun with eight rays.
pub fn sun(canvas: &mut Canvas, area: Area) {
    let unit = area.width / 16.0;
    let (x, y) = area.middle();
    let mut rays = PathBuilder::new();
    for ray in 0..8_u8 {
        let (sin, cos) = (f32::from(ray) * TAU / 8.0).sin_cos();
        rays.move_to(x + cos * 5.9 * unit, y + sin * 5.9 * unit);
        rays.line_to(x + cos * 7.1 * unit, y + sin * 7.1 * unit);
    }
    if let Some(rays) = rays.finish() {
        canvas.line(&rays, 1.5 * unit, DEEP_GOLD);
    }
    canvas.circle(x, y, 3.9 * unit, GOLD);
}

/// A crescent moon.
pub fn moon(canvas: &mut Canvas, area: Area) {
    let unit = area.width / 16.0;
    let mut path = PathBuilder::new();
    // The outer edge from the upper tip round to the lower one, then back along the inner edge.
    path.move_to(9.6, 1.7);
    path.cubic_to(5.4, 1.1, 1.5, 4.3, 1.5, 8.4);
    path.cubic_to(1.5, 12.0, 4.4, 14.8, 8.0, 14.8);
    path.cubic_to(10.8, 14.8, 13.2, 13.1, 14.2, 10.6);
    path.cubic_to(12.9, 11.2, 11.3, 11.3, 9.9, 10.6);
    path.cubic_to(6.4, 9.0, 6.2, 4.2, 9.6, 1.7);
    path.close();
    if let Some(path) = path.finish() {
        let place = Transform::from_scale(unit, unit).post_translate(area.x, area.y);
        canvas.fill_moved(&path, MOON, place);
    }
}

/// Unhand's hand, with an outline and the lines between the fingers. Its
/// fingertip is at `x`, `y`, and it is `height` units tall.
pub fn drawn_hand(canvas: &mut Canvas, x: f32, y: f32, height: f32) {
    let size = height / 91.0;
    let place = Transform::from_scale(size, size).post_translate(x, y);
    let hand = hand();
    canvas.fill_moved(&hand, WHITE, place);
    canvas.line_moved(&hand, 4.4, None, PLUM, place);
    let mut fingers = PathBuilder::new();
    for (x, from, to) in [(8.5, 38.0, 53.0), (24.5, 43.0, 55.0), (39.5, 48.0, 57.0)] {
        fingers.move_to(x, from);
        fingers.line_to(x, to);
    }
    if let Some(fingers) = fingers.finish() {
        canvas.line_moved(&fingers, 4.0, None, PLUM, place);
    }
}

/// The outline of a pointing hand, 91 units tall with its fingertip at 0, 0.
pub fn hand() -> Path {
    let mut path = PathBuilder::new();
    path.move_to(-8.5, 8.5);
    path.cubic_to(-8.5, 3.81, -4.69, 0.0, 0.0, 0.0);
    path.cubic_to(4.69, 0.0, 8.5, 3.81, 8.5, 8.5);
    path.line_to(8.5, 37.0);
    path.cubic_to(10.2, 33.2, 14.0, 30.1, 18.0, 30.1);
    path.cubic_to(21.9, 30.6, 24.5, 34.0, 24.5, 38.0);
    path.line_to(24.5, 42.0);
    path.cubic_to(26.2, 38.3, 29.6, 35.9, 33.0, 36.0);
    path.cubic_to(36.7, 36.4, 39.5, 39.4, 39.5, 43.0);
    path.line_to(39.5, 47.0);
    path.cubic_to(41.1, 43.6, 44.0, 41.5, 47.2, 41.5);
    path.cubic_to(50.7, 41.8, 53.5, 44.6, 53.5, 48.0);
    path.line_to(53.5, 63.0);
    path.cubic_to(53.5, 80.0, 44.0, 91.0, 28.0, 91.0);
    path.line_to(15.0, 91.0);
    path.cubic_to(3.0, 91.0, -5.0, 85.0, -11.0, 75.0);
    path.line_to(-26.0, 52.0);
    path.cubic_to(-31.0, 44.0, -21.0, 36.0, -14.0, 43.0);
    path.line_to(-8.5, 49.0);
    path.close();
    path.finish().expect("the hand is a valid shape")
}
