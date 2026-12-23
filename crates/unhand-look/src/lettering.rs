//! Letters, words and lines.

use ab_glyph::{Font, FontRef, FontVec, Glyph, GlyphId, PxScale, ScaleFont, point};

use crate::canvas::Canvas;
use crate::color::Color;

/// How a piece of text looks.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub size: f32,
    pub bold: bool,
    pub color: Color,
}

impl Style {
    pub const fn plain(size: f32, color: Color) -> Self {
        Self {
            size,
            bold: false,
            color,
        }
    }

    pub const fn bold(size: f32, color: Color) -> Self {
        Self {
            size,
            bold: true,
            color,
        }
    }
}

/// The letters Unhand carries with it: Atkinson Hyperlegible, which was made
/// for people with low vision, and the Chinese characters that its own words need.
pub struct Fonts {
    plain: [FontRef<'static>; 2],
    bold: [FontRef<'static>; 2],
    spare: Option<FontVec>,
}

impl Default for Fonts {
    fn default() -> Self {
        let read = |bytes| FontRef::try_from_slice(bytes).expect("the fonts are part of Unhand");
        Self {
            plain: [
                read(include_bytes!("../fonts/atkinson-regular.ttf")),
                read(include_bytes!("../fonts/noto-sans-sc-regular.otf")),
            ],
            bold: [
                read(include_bytes!("../fonts/atkinson-bold.ttf")),
                read(include_bytes!("../fonts/noto-sans-sc-bold.otf")),
            ],
            spare: None,
        }
    }
}

impl Fonts {
    /// Whether a name needs letters that Unhand doesn't carry.
    #[must_use]
    pub fn lacks(&self, text: &str) -> bool {
        text.chars()
            .filter(|letter| !letter.is_whitespace())
            .any(|letter| self.carried(letter, false).is_none())
    }

    /// Adds a font of the computer's own, for names that need other letters.
    #[must_use]
    pub fn with_spare(self, file: Vec<u8>) -> Self {
        let spare = FontVec::try_from_vec_and_index(file, 0).ok();
        Self { spare, ..self }
    }

    fn carried(&self, letter: char, bold: bool) -> Option<(&FontRef<'static>, GlyphId)> {
        let fonts = if bold { &self.bold } else { &self.plain };
        fonts
            .iter()
            .map(|font| (font, font.glyph_id(letter)))
            .find(|(_, glyph)| glyph.0 != 0)
    }

    /// Hands every letter to `each`, with its font and where it starts.
    /// Returns where the last one ends.
    fn lay(&self, text: &str, size: f32, bold: bool, mut each: impl FnMut(&dyn Drawn)) -> f32 {
        let mut x = 0.0;
        let mut before: Option<(usize, GlyphId)> = None;
        for letter in text.chars() {
            let (font, glyph): (&dyn Face, GlyphId) = match self.carried(letter, bold) {
                Some((font, glyph)) => (font, glyph),
                None => match &self.spare {
                    Some(font) => (font, font.glyph_id(letter)),
                    None => (&self.plain[0], GlyphId(0)),
                },
            };
            let which = std::ptr::from_ref(font).cast::<()>() as usize;
            if let Some((last_font, last)) = before
                && last_font == which
            {
                x += font.kern(last, glyph, size);
            }
            each(&Letter {
                font,
                glyph,
                size,
                x,
            });
            x += font.advance(glyph, size);
            before = Some((which, glyph));
        }
        x
    }

    /// How wide a line of text is.
    pub(crate) fn measure(&self, text: &str, style: Style) -> f32 {
        self.lay(text, style.size, style.bold, |_| ())
    }

    /// Writes one line and returns where it ends.
    pub(crate) fn write(
        &self,
        on: &mut Canvas,
        text: &str,
        x: f32,
        baseline: f32,
        style: Style,
    ) -> f32 {
        let scale = on.scale();
        let ground = (baseline * scale).round();
        let end = self.lay(text, style.size * scale, style.bold, |letter| {
            letter.draw(on, x * scale, ground, style.color);
        });
        x + end / scale
    }

    /// Breaks text into lines no wider than `width`, of about the same length.
    pub(crate) fn lines<'t>(&self, text: &'t str, width: f32, style: Style) -> Vec<&'t str> {
        let breaks = |width: f32| {
            let mut lines = Vec::new();
            let (mut start, mut end) = (0, 0);
            for stop in stops(text) {
                let longer = text[start..stop].trim_end();
                if end > start && self.measure(longer, style) > width {
                    lines.push(text[start..end].trim_end());
                    start = end;
                }
                end = stop;
            }
            lines.push(text[start..].trim_end());
            lines
        };
        let fewest = breaks(width);
        // The narrowest column that needs no extra line leaves no lonely last word.
        let mut narrow = width;
        while narrow > width * 0.5 && breaks(narrow - 4.0).len() == fewest.len() {
            narrow -= 4.0;
        }
        breaks(narrow)
    }
}

/// Where a line may end: after a space, or between two Chinese characters
/// unless the next one is a punctuation mark.
fn stops(text: &str) -> impl Iterator<Item = usize> {
    let wide = |letter: char| letter >= '\u{2E80}';
    let mark = |letter: char| "，。、：；？！）》”".contains(letter);
    text.char_indices()
        .zip(text.chars().skip(1).map(Some).chain([None]))
        .filter(move |&((_, letter), next)| match next {
            None => true,
            Some(next) if letter.is_whitespace() => !next.is_whitespace(),
            Some(next) => (wide(letter) || wide(next)) && !mark(next),
        })
        .map(|((at, letter), _)| at + letter.len_utf8())
}

/// The few questions Unhand asks a font.
trait Face {
    fn advance(&self, glyph: GlyphId, size: f32) -> f32;
    fn kern(&self, left: GlyphId, right: GlyphId, size: f32) -> f32;
    fn outline(&self, glyph: Glyph) -> Option<ab_glyph::OutlinedGlyph>;
    fn scale(&self, size: f32) -> PxScale;
}

impl<F: Font> Face for F {
    fn advance(&self, glyph: GlyphId, size: f32) -> f32 {
        self.as_scaled(self.scale(size)).h_advance(glyph)
    }

    fn kern(&self, left: GlyphId, right: GlyphId, size: f32) -> f32 {
        self.as_scaled(self.scale(size)).kern(left, right)
    }

    fn outline(&self, glyph: Glyph) -> Option<ab_glyph::OutlinedGlyph> {
        self.outline_glyph(glyph)
    }

    /// Turns the size of the letters into the height of a line, which `ab_glyph` wants.
    fn scale(&self, size: f32) -> PxScale {
        let units = self.units_per_em().unwrap_or(1_000.0);
        PxScale::from(size * self.height_unscaled() / units)
    }
}

trait Drawn {
    fn draw(&self, on: &mut Canvas, x: f32, baseline: f32, color: Color);
}

struct Letter<'f> {
    font: &'f dyn Face,
    glyph: GlyphId,
    size: f32,
    x: f32,
}

impl Drawn for Letter<'_> {
    #[expect(clippy::cast_possible_truncation, reason = "a pixel of the picture")]
    fn draw(&self, on: &mut Canvas, x: f32, baseline: f32, color: Color) {
        let place = point(x + self.x, baseline);
        let scale = self.font.scale(self.size);
        let glyph = self.glyph.with_scale_and_position(scale, place);
        let Some(outline) = self.font.outline(glyph) else {
            return;
        };
        let corner = outline.px_bounds().min;
        let (left, top) = (corner.x as i32, corner.y as i32);
        outline.draw(|across, down, share| {
            // A touch more ink at the edges keeps small letters from looking thin.
            let share = share.clamp(0.0, 1.0).powf(0.82);
            on.dot(
                left + across.cast_signed(),
                top + down.cast_signed(),
                color,
                share,
            );
        });
    }
}
