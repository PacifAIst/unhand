//! The warning. Large, calm, and it never asks for money: that is what scammers do.

use tiny_skia::{PathBuilder, Transform};

use crate::canvas::{Area, Canvas, Ink, rounded};
use crate::color::{GOLD, PLUM, Palette, WHITE};
use crate::icon::hand;
use crate::lettering::Style;
use crate::words::Words;
use crate::{Fonts, Language, Press, Scene, Spot};

const MARGIN: f32 = 36.0;
const CARD: Area = Area::new(MARGIN, MARGIN, 788.0, 516.0);
const CORNER: f32 = 26.0;
/// The part with the picture.
const PICTURE: f32 = 244.0;
const LEFT: f32 = CARD.x + PICTURE + 44.0;
const WIDE: f32 = CARD.x + CARD.width - 44.0 - LEFT;

/// How it ended for the stranger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outcome {
    /// The internet is cut.
    #[default]
    Cut,
    /// The internet should be cut, and isn't.
    NotCut,
    /// The stranger's hand is stopped. Cutting the internet is switched off.
    HandOnly,
    /// Nothing happened: somebody wants to see what the warning looks like.
    Preview,
}

/// All that the warning shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Card<'a> {
    /// The language it speaks.
    pub language: Language,
    /// The person to call.
    pub friend: &'a str,
    /// How it ended for the stranger.
    pub outcome: Outcome,
    /// What the mouse is over.
    pub hover: Option<Press>,
    /// What the keyboard has reached.
    pub focus: Option<Press>,
}

impl Card<'_> {
    /// How wide the picture is, in units of 1/96 inch.
    pub const WIDTH: f32 = CARD.width + 2.0 * MARGIN;
    /// How tall the picture is, in units of 1/96 inch.
    pub const HEIGHT: f32 = CARD.height + 2.0 * MARGIN;

    /// Draws the warning, with one unit taking `scale` pixels.
    #[must_use]
    pub fn draw(&self, fonts: &Fonts, scale: f32) -> Scene {
        let words = self.language.words();
        let size = CARD.grown(MARGIN);
        let mut canvas = Canvas::new(size.width, size.height, scale);
        canvas.shadow(
            Area {
                y: CARD.y + 9.0,
                ..CARD
            },
            CORNER,
            26.0,
            PLUM.faded(0.4),
        );
        canvas.round(CARD, CORNER, WHITE);
        self.picture(&mut canvas);
        self.text(&mut canvas, fonts, words);
        let button = self.button(&mut canvas, fonts, words);
        Scene {
            picture: canvas.finish(),
            spots: vec![button],
            scale,
        }
    }

    /// The warning in one breath, for a screen reader.
    #[must_use]
    pub fn aloud(&self) -> String {
        let words = self.language.words();
        format!(
            "{}. {} {}. {}.",
            words.title,
            self.explanation(words),
            words.hang_up,
            words.call(self.friend)
        )
    }

    const fn explanation(&self, words: &Words) -> &'static str {
        match self.outcome {
            Outcome::Cut | Outcome::Preview => words.cut,
            Outcome::NotCut => words.not_cut,
            Outcome::HandOnly => words.stopped,
        }
    }

    fn picture(&self, canvas: &mut Canvas) {
        let side = Area {
            width: PICTURE,
            ..CARD
        };
        let shape = rounded(side, [CORNER, 0.0, 0.0, CORNER]);
        canvas.fill(&shape, Ink::Dawn(side));
        canvas.within(&shape, |canvas| match self.outcome {
            Outcome::Cut | Outcome::Preview => plug(canvas, side),
            Outcome::NotCut | Outcome::HandOnly => stopped_hand(canvas, side),
        });
    }

    fn text(&self, canvas: &mut Canvas, fonts: &Fonts, words: &Words) {
        let title = Style::bold(35.0, PLUM);
        let mut y = CARD.y + 74.0;
        for line in fonts.lines(words.title, WIDE, title) {
            fonts.write(canvas, line, LEFT, y, title);
            y += 42.0;
        }
        let body = Style::plain(20.0, Palette::DAY.quiet);
        y += 4.0;
        for line in fonts.lines(self.explanation(words), WIDE, body) {
            fonts.write(canvas, line, LEFT, y, body);
            y += 29.0;
        }
        y += 27.0;
        let step = Style::bold(26.0, PLUM);
        let call = words.call(self.friend);
        for (number, text) in [("1", words.hang_up), ("2", call.as_str())] {
            let badge = Area::new(LEFT, y - 27.0, 36.0, 36.0);
            canvas.circle(badge.x + 18.0, badge.y + 18.0, 18.0, Ink::Dawn(badge));
            let small = Style::bold(19.0, PLUM);
            let x = badge.x + 18.0 - fonts.measure(number, small) / 2.0;
            fonts.write(canvas, number, x, y - 2.4, small);
            let text = shortened(fonts, text, WIDE - 52.0, step);
            fonts.write(canvas, &text, LEFT + 52.0, y, step);
            y += 50.0;
        }
    }

    fn button(&self, canvas: &mut Canvas, fonts: &Fonts, words: &Words) -> Spot {
        let (label, hint) = match self.outcome {
            Outcome::Cut => (words.reconnect, words.reconnect_hint),
            Outcome::Preview => (words.close, words.only_preview),
            Outcome::NotCut | Outcome::HandOnly => (words.close, words.reconnect_hint),
        };
        let style = Style::bold(18.0, PLUM);
        let width = fonts.measure(label, style) + 48.0;
        let bottom = CARD.y + CARD.height - 36.0;
        let area = Area::new(LEFT, bottom - 54.0, width, 54.0);
        let press = Press::Reconnect;
        let ground = if self.hover == Some(press) {
            Palette::DAY.tint_hover
        } else {
            Palette::DAY.tint
        };
        canvas.round(area, 14.0, ground);
        canvas.outline(area, 14.0, 1.0, Palette::DAY.line);
        fonts.write(canvas, label, LEFT + 24.0, area.y + 33.4, style);
        if self.focus == Some(press) {
            canvas.outline(area.grown(3.5), 17.0, 2.0, Palette::DAY.ring);
        }

        let small = Style::plain(16.0, Palette::DAY.quiet);
        let x = area.x + width + 18.0;
        let lines = fonts.lines(hint, CARD.x + CARD.width - 32.0 - x, small);
        let mut y = area.y + if lines.len() > 1 { 22.0 } else { 32.5 };
        for line in lines {
            fonts.write(canvas, line, x, y, small);
            y += 21.0;
        }
        Spot { press, area }
    }
}

/// Cuts a name that is too long, rather than letting it run off the card.
fn shortened(fonts: &Fonts, text: &str, width: f32, style: Style) -> String {
    if fonts.measure(text, style) <= width {
        return text.to_owned();
    }
    let mut kept = text.to_owned();
    while kept.pop().is_some() {
        let short = format!("{}…", kept.trim_end());
        if fonts.measure(&short, style) <= width {
            return short;
        }
    }
    String::new()
}

/// The network plug, out of its socket.
fn plug(canvas: &mut Canvas, side: Area) {
    let x = side.x + side.width / 2.0;
    let wall = Area::new(x - 8.0, side.y + 104.0, 92.0, 92.0);
    canvas.round(
        Area {
            y: wall.y + 4.0,
            ..wall
        },
        18.0,
        PLUM.faded(0.14),
    );
    canvas.round(wall, 18.0, WHITE);
    let hole = Area::new(wall.x + 25.0, wall.y + 27.0, 42.0, 38.0);
    canvas.round(hole, 7.0, PLUM);

    let turned =
        Transform::from_rotate_at(-24.0, x - 40.0, side.y + 272.0).pre_translate(0.0, 26.0);
    let mut cable = PathBuilder::new();
    cable.move_to(x - 78.0, side.y + 288.0);
    cable.cubic_to(
        side.x + 6.0,
        side.y + 318.0,
        side.x + 66.0,
        side.y + 390.0,
        side.x + 48.0,
        side.y + side.height + 8.0,
    );
    if let Some(cable) = cable.finish() {
        canvas.line(&cable, 9.0, PLUM);
    }
    let neck = rounded(Area::new(x - 84.0, side.y + 234.0, 22.0, 24.0), [6.0; 4]);
    canvas.fill_moved(&neck, PLUM, turned);
    let body = rounded(Area::new(x - 66.0, side.y + 224.0, 66.0, 44.0), [9.0; 4]);
    canvas.fill_moved(&body, WHITE, turned);
    canvas.line_moved(&body, 5.0, None, PLUM, turned);
    let clip = rounded(Area::new(x - 40.0, side.y + 236.0, 28.0, 20.0), [4.0; 4]);
    canvas.fill_moved(&clip, GOLD, turned);
}

/// A stranger's hand, drawn as if it were hardly there.
fn stopped_hand(canvas: &mut Canvas, side: Area) {
    let (x, y) = (side.x + side.width / 2.0 - 22.0, side.y + 150.0);
    let place = Transform::from_scale(2.2, 2.2).post_translate(x, y);
    let hand = hand();
    canvas.fill_moved(&hand, WHITE.faded(0.32), place);
    canvas.line_moved(&hand, 4.0, Some([8.0, 7.5]), PLUM, place);
}
