//! The panel that opens beside the clock.

use tiny_skia::PathBuilder;

use crate::canvas::{Area, Canvas, Ink, rounded};
use crate::color::{Color, GOLD, PLUM, Palette, WHITE};
use crate::icon::{badge, drawn_hand, sun};
use crate::lettering::Style;
use crate::words::Words;
use crate::{Face, Fonts, Language, Press, Scene, Spot};

/// The panel itself, without its shadow.
const PANEL: Area = Area::new(MARGIN, MARGIN, 360.0, 478.0);
/// Room around the panel for its shadow.
const MARGIN: f32 = 28.0;
const CORNER: f32 = 18.0;
const LEFT: f32 = PANEL.x + 22.0;
const RIGHT: f32 = PANEL.x + PANEL.width - 22.0;
const WIDE: f32 = RIGHT - LEFT;
const TOP: f32 = PANEL.y;

/// A page of the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    /// Whether Unhand is on guard, and what it does about a stranger.
    #[default]
    Home,
    /// Everything that is chosen once.
    Settings,
}

/// All that the panel shows.
#[derive(Clone, Copy, Debug, Default)]
#[expect(clippy::struct_excessive_bools, reason = "each one is a switch")]
pub struct Panel<'a> {
    /// The open page.
    pub page: Page,
    /// The language it speaks.
    pub language: Language,
    /// Whether Windows is set to dark colors.
    pub dark: bool,
    /// If Unhand is resting, the time at which it guards again.
    pub back_at: Option<&'a str>,
    /// Whether it cuts the internet when a stranger takes the mouse.
    pub cuts: bool,
    /// The person to call.
    pub friend: &'a str,
    /// Whether that name is being written.
    pub writing: bool,
    /// The icon by the clock.
    pub face: Face,
    /// Whether Unhand starts together with Windows.
    pub starts: bool,
    /// What the mouse is over.
    pub hover: Option<Press>,
    /// What the keyboard has reached.
    pub focus: Option<Press>,
}

impl Panel<'_> {
    /// Room for the shadow on every side of the picture, in units of 1/96 inch.
    pub const MARGIN: f32 = MARGIN;
    /// How tall the picture is, in units of 1/96 inch.
    pub const HEIGHT: f32 = PANEL.height + 2.0 * MARGIN;

    /// Draws the panel, with one unit taking `scale` pixels.
    #[must_use]
    pub fn draw(&self, fonts: &Fonts, scale: f32) -> Scene {
        let size = PANEL.grown(MARGIN);
        let mut draft = Draft {
            view: self,
            words: self.language.words(),
            look: if self.dark {
                Palette::NIGHT
            } else {
                Palette::DAY
            },
            fonts,
            canvas: Canvas::new(size.width, size.height, scale),
            spots: Vec::new(),
        };
        draft.sheet();
        match self.page {
            Page::Home => draft.home(),
            Page::Settings => draft.settings(),
        }
        draft.focus_ring();
        Scene {
            picture: draft.canvas.finish(),
            spots: draft.spots,
            scale,
        }
    }
}

struct Draft<'a> {
    view: &'a Panel<'a>,
    words: &'static Words,
    look: Palette,
    fonts: &'a Fonts,
    canvas: Canvas,
    spots: Vec<Spot>,
}

impl Draft<'_> {
    fn sheet(&mut self) {
        let shadow = Area {
            y: PANEL.y + 7.0,
            ..PANEL
        };
        self.canvas.shadow(
            shadow,
            CORNER,
            20.0,
            PLUM.faded(if self.view.dark { 0.5 } else { 0.26 }),
        );
        self.canvas
            .round(PANEL.grown(1.0), CORNER + 1.0, PLUM.faded(0.12));
        self.canvas.round(PANEL, CORNER, self.look.paper);
    }

    fn home(&mut self) {
        self.banner();
        let (press, label) = match self.view.back_at {
            None => (Press::Rest, self.words.rest),
            Some(_) => (Press::Wake, self.words.wake),
        };
        let button = Area::new(LEFT, TOP + 188.0, WIDE, 46.0);
        if press == Press::Wake {
            self.main_button(press, label, button);
        } else {
            self.button(press, label, button);
        }

        let heading = Style::bold(13.5, self.look.quiet);
        self.write(self.words.when, LEFT, TOP + 268.0, heading);
        let row = Area::new(LEFT, TOP + 280.0, WIDE, 48.0);
        self.switch(row, self.words.cut_switch, Press::Cut, self.view.cuts);
        let row = Area {
            y: row.bottom(),
            height: 60.0,
            ..row
        };
        self.rule(row.y);
        self.label(row, self.words.friend);
        self.name_field(row);

        let foot = TOP + PANEL.height - 58.0;
        self.pill(
            Press::Turn(Page::Settings),
            self.words.settings,
            LEFT,
            foot,
            false,
        );
        self.pill(Press::Donate, self.words.donate, RIGHT, foot, true);
    }

    /// The wide band in gold and pink, with her hand on it.
    fn banner(&mut self) {
        const TALL: f32 = 168.0;
        let band = Area {
            height: TALL,
            ..PANEL
        };
        let shape = rounded(band, [CORNER, CORNER, 0.0, 0.0]);
        let resting = self.view.back_at.is_some();
        let ground = if resting {
            Ink::Flat(Color::hex(0xD9_C6_CF))
        } else {
            Ink::Dawn(band)
        };
        self.canvas.fill(&shape, ground);

        let (x, y) = (RIGHT - 60.0, TOP + 66.0);
        self.canvas.within(&shape, |canvas| {
            // Rings spread from the fingertip, as if she had just touched the glass.
            if !resting {
                for (radius, share) in [(64.0, 0.10), (43.0, 0.16), (24.0, 0.28)] {
                    canvas.circle(x, y, radius, WHITE.faded(share));
                }
            }
            drawn_hand(canvas, x, y, 118.0);
        });

        let (title, line) = match self.view.back_at {
            None => (self.words.on, self.words.on_more.to_owned()),
            Some(time) => (
                self.words.resting,
                self.words.resting_more.replace("{}", time),
            ),
        };
        let ink = PLUM;
        self.write("Unhand", LEFT, TOP + 36.0, Style::bold(15.0, ink));
        self.write(title, LEFT, TOP + 101.0, Style::bold(33.0, ink));
        let small = Style::plain(15.0, ink);
        for (line, y) in self
            .fonts
            .lines(&line, 206.0, small)
            .into_iter()
            .zip([TOP + 129.0, TOP + 149.0])
        {
            self.write(line, LEFT, y, small);
        }
    }

    fn settings(&mut self) {
        self.top_bar(self.words.settings);
        let row = |index: u8| Area::new(LEFT, TOP + 74.0 + f32::from(index) * 60.0, WIDE, 60.0);

        self.label(row(0), self.words.icon);
        self.faces(row(0));
        self.rule(row(1).y);

        self.switch(row(1), self.words.startup, Press::Startup, self.view.starts);
        self.rule(row(2).y);

        self.languages(Area::new(LEFT, row(2).y + 16.0, WIDE, 42.0));

        let foot = TOP + PANEL.height - 114.0;
        let preview = Area::new(LEFT, foot, WIDE, 44.0);
        self.button(Press::Preview, self.words.preview, preview);
        let off = Area::new(LEFT, foot + 50.0, WIDE, 40.0);
        self.quiet_button(Press::TurnOff, self.words.off, off);
    }

    fn top_bar(&mut self, title: &str) {
        let band = Area {
            height: 60.0,
            ..PANEL
        };
        let shape = rounded(band, [CORNER, CORNER, 0.0, 0.0]);
        self.canvas.fill(&shape, Ink::Dawn(band));
        let press = Press::Turn(Page::Home);
        let back = Area::new(PANEL.x + 10.0, TOP + 10.0, 40.0, 40.0);
        if self.view.hover == Some(press) {
            self.canvas.round(back, 20.0, WHITE.faded(0.4));
        }
        let (x, y) = back.middle();
        let mut arrow = PathBuilder::new();
        arrow.move_to(x + 3.0, y - 7.0);
        arrow.line_to(x - 4.0, y);
        arrow.line_to(x + 3.0, y + 7.0);
        if let Some(arrow) = arrow.finish() {
            self.canvas.line(&arrow, 2.4, PLUM);
        }
        self.spot(press, back);
        self.write(
            title,
            back.right() + 6.0,
            TOP + 36.5,
            Style::bold(18.0, PLUM),
        );
    }

    fn name_field(&mut self, row: Area) {
        let field = Area::new(RIGHT - 164.0, row.y + 11.0, 164.0, 38.0);
        let active = self.view.writing;
        self.canvas.round(field, 10.0, self.look.tint);
        let (width, edge) = if active {
            (2.0, self.look.ring)
        } else {
            (1.0, self.look.line)
        };
        self.canvas.outline(field, 10.0, width, edge);
        let baseline = field.y + 24.5;
        let left = field.x + 13.0;
        let mut end = left;
        if self.view.friend.is_empty() && !active {
            let hint = Style::plain(15.0, self.look.quiet);
            self.write(self.words.friend_hint, left, baseline, hint);
        } else {
            let style = Style::bold(15.0, self.look.ink);
            // A long name keeps its end in sight, which is where the writing happens.
            let mut name = self.view.friend;
            while self.fonts.measure(name, style) > field.width - 28.0 {
                let Some((next, _)) = name.char_indices().nth(1) else {
                    break;
                };
                name = &name[next..];
            }
            end = self.write(name, left, baseline, style);
        }
        if active {
            let caret = Area::new(end + 1.5, field.y + 10.0, 1.6, 18.0);
            self.canvas.round(caret, 0.8, self.look.ring);
        }
        self.spot(Press::Name, field);
    }

    /// The two icons to choose from, each as it looks by the clock.
    fn faces(&mut self, row: Area) {
        for (face, x) in [(Face::Hand, RIGHT - 98.0), (Face::Weather, RIGHT - 44.0)] {
            let press = Press::Wear(face);
            let tile = Area::new(x, row.y + 8.0, 44.0, 44.0);
            let ground = if self.view.hover == Some(press) {
                self.look.tint_hover
            } else {
                self.look.tint
            };
            self.canvas.round(tile, 11.0, ground);
            let inside = tile.grown(-11.0);
            match face {
                Face::Hand => badge(&mut self.canvas, inside, Ink::Dawn(inside)),
                Face::Weather => sun(&mut self.canvas, inside.grown(1.5)),
            }
            if self.view.face == face {
                self.canvas.outline(tile, 11.0, 2.4, Ink::Dawn(tile));
            }
            self.spot(press, tile);
        }
    }

    fn languages(&mut self, area: Area) {
        self.canvas.round(area, 12.0, self.look.tint);
        let wide = (area.width - 8.0) / 3.0;
        for (language, index) in Language::ALL.into_iter().zip(0_u8..) {
            let press = Press::Speak(language);
            let part = Area::new(
                area.x + 4.0 + f32::from(index) * wide,
                area.y + 4.0,
                wide,
                area.height - 8.0,
            );
            let chosen = self.view.language == language;
            if chosen {
                let lift = Area {
                    y: part.y + 1.0,
                    ..part
                };
                self.canvas.round(lift, 9.0, PLUM.faded(0.10));
                self.canvas.round(part, 9.0, self.look.chosen);
            } else if self.view.hover == Some(press) {
                self.canvas.round(part, 9.0, self.look.tint_hover);
            }
            let style = Style {
                size: 14.5,
                bold: chosen,
                color: if chosen {
                    self.look.ink
                } else {
                    self.look.quiet
                },
            };
            self.write_centered(language.name(), part, style);
            self.spot(press, part);
        }
    }

    /// A row with a switch at its end.
    fn switch(&mut self, row: Area, label: &str, press: Press, on: bool) {
        self.label(row, label);
        let track = Area::new(RIGHT - 46.0, row.middle().1 - 13.0, 46.0, 26.0);
        let ground = if on {
            Ink::Dawn(track)
        } else {
            Ink::Flat(self.look.off)
        };
        self.canvas.round(track, 13.0, ground);
        let x = if on {
            track.right() - 13.0
        } else {
            track.x + 13.0
        };
        let y = track.middle().1;
        let radius = if self.view.hover == Some(press) {
            10.5
        } else {
            9.5
        };
        self.canvas.circle(x, y + 0.8, radius, PLUM.faded(0.16));
        self.canvas.circle(x, y, radius, WHITE);
        self.spot(press, track);
    }

    fn label(&mut self, row: Area, text: &str) {
        let baseline = row.middle().1 + 5.4;
        self.write(text, LEFT, baseline, Style::plain(16.0, self.look.ink));
    }

    fn rule(&mut self, y: f32) {
        let line = Area::new(LEFT, y - 0.5, WIDE, 1.0);
        self.canvas.round(line, 0.0, self.look.line);
    }

    fn button(&mut self, press: Press, label: &str, area: Area) {
        let ground = if self.view.hover == Some(press) {
            self.look.tint_hover
        } else {
            self.look.tint
        };
        self.canvas.round(area, 13.0, ground);
        self.write_centered(label, area, Style::bold(15.5, self.look.ink));
        self.spot(press, area);
    }

    fn main_button(&mut self, press: Press, label: &str, area: Area) {
        self.canvas.round(area, 13.0, Ink::Dawn(area));
        if self.view.hover == Some(press) {
            self.canvas.round(area, 13.0, WHITE.faded(0.18));
        }
        self.write_centered(label, area, Style::bold(15.5, PLUM));
        self.spot(press, area);
    }

    fn quiet_button(&mut self, press: Press, label: &str, area: Area) {
        if self.view.hover == Some(press) {
            self.canvas.round(area, 13.0, self.look.tint);
        }
        self.write_centered(label, area, Style::bold(15.0, self.look.quiet));
        self.spot(press, area);
    }

    /// A small button. A golden one ends at `x`, a plain one starts there.
    fn pill(&mut self, press: Press, label: &str, x: f32, y: f32, golden: bool) {
        let ink = if golden { PLUM } else { self.look.ink };
        let style = Style::bold(14.5, ink);
        let width = self.fonts.measure(label, style) + 34.0;
        let left = if golden { x - width } else { x };
        let area = Area::new(left, y, width, 36.0);
        let hot = self.view.hover == Some(press);
        let ground = match (golden, hot) {
            (true, false) => GOLD,
            (true, true) => Color::hex(0xFF_D3_74),
            (false, false) => self.look.tint,
            (false, true) => self.look.tint_hover,
        };
        self.canvas.round(area, 18.0, ground);
        self.write_centered(label, area, style);
        self.spot(press, area);
    }

    fn focus_ring(&mut self) {
        let Some(focus) = self.view.focus else { return };
        if let Some(spot) = self.spots.iter().find(|spot| spot.press == focus) {
            let area = spot.area.grown(3.0);
            let radius = (area.height / 2.0).min(15.0);
            self.canvas.outline(area, radius, 2.0, self.look.ring);
        }
    }

    fn write(&mut self, text: &str, x: f32, baseline: f32, style: Style) -> f32 {
        self.fonts.write(&mut self.canvas, text, x, baseline, style)
    }

    fn write_centered(&mut self, text: &str, area: Area, style: Style) {
        let (x, y) = area.middle();
        let x = x - self.fonts.measure(text, style) / 2.0;
        self.write(text, x, y + style.size * 0.345, style);
    }

    fn spot(&mut self, press: Press, area: Area) {
        self.spots.push(Spot { press, area });
    }
}
