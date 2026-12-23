//! Gold, pink and the few quiet colors around them.

/// A color, and how much of what lies under it still shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: f32,
}

impl Color {
    pub const fn hex(code: u32) -> Self {
        let [_, red, green, blue] = code.to_be_bytes();
        Self {
            red,
            green,
            blue,
            alpha: 1.0,
        }
    }

    pub const fn faded(self, alpha: f32) -> Self {
        Self { alpha, ..self }
    }

    pub fn solid(self) -> tiny_skia::Color {
        let share = |part: u8| f32::from(part) / 255.0;
        tiny_skia::Color::from_rgba(
            share(self.red),
            share(self.green),
            share(self.blue),
            self.alpha,
        )
        .unwrap_or(tiny_skia::Color::BLACK)
    }
}

pub const GOLD: Color = Color::hex(0xFF_C5_4A);
pub const PINK: Color = Color::hex(0xF2_57_8E);
/// Darker versions, for a mark on a pale ground.
pub const DEEP_GOLD: Color = Color::hex(0xE8_9B_1C);
pub const DEEP_PINK: Color = Color::hex(0xD6_33_70);
/// Text and outlines. Almost black, with a little of the pink in it.
pub const PLUM: Color = Color::hex(0x35_12_26);
pub const WHITE: Color = Color::hex(0xFF_FF_FF);

/// The colors of a window, by day or by night.
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub paper: Color,
    pub ink: Color,
    pub quiet: Color,
    /// Buttons and other things that can be pressed.
    pub tint: Color,
    pub tint_hover: Color,
    pub line: Color,
    /// A switch that is off.
    pub off: Color,
    /// The chosen one in a row.
    pub chosen: Color,
    /// The ring around whatever the keyboard has reached.
    pub ring: Color,
}

impl Palette {
    pub const DAY: Self = Self {
        paper: WHITE,
        ink: PLUM,
        quiet: Color::hex(0x7A_5E_6D),
        tint: Color::hex(0xFB_F1_F5),
        tint_hover: Color::hex(0xF7_E3_EB),
        line: Color::hex(0xF0_E2_E9),
        off: Color::hex(0xD3_C1_CA),
        chosen: WHITE,
        ring: DEEP_PINK,
    };
    pub const NIGHT: Self = Self {
        paper: Color::hex(0x24_18_20),
        ink: Color::hex(0xFC_F2_F6),
        quiet: Color::hex(0xC4_A9_B7),
        tint: Color::hex(0x35_25_2F),
        tint_hover: Color::hex(0x43_30_3C),
        line: Color::hex(0x3B_2A_35),
        off: Color::hex(0x63_4D_59),
        chosen: Color::hex(0x55_3E_4C),
        ring: PINK,
    };
}
