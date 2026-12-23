//! Saves a picture of everything Unhand can show, to look at without Windows.
//! The second word says how many pixels one unit takes.
//!
//! ```text
//! cargo run -p unhand-look --example gallery -- target/gallery 2
//! ```

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use unhand_look::{Card, Face, Fonts, Language, Mood, Outcome, Page, Panel, Press, icon};

fn main() -> Result<(), Box<dyn Error>> {
    let folder = PathBuf::from(env::args().nth(1).unwrap_or("target/gallery".into()));
    let scale = env::args().nth(2).map_or(Ok(1.0), |scale| scale.parse())?;
    fs::create_dir_all(&folder)?;
    let fonts = Fonts::default();

    for language in Language::ALL {
        let friend = if language == Language::Chinese {
            "小安"
        } else {
            "Ana"
        };
        let file = |name: &str| folder.join(format!("{}-{name}.png", language.tag()));
        for (name, panel) in panels(language, friend) {
            panel.draw(&fonts, scale).picture.save_png(file(name))?;
        }
        for (name, card) in cards(language, friend) {
            card.draw(&fonts, scale).picture.save_png(file(name))?;
        }
    }

    for size in [16, 20, 24, 32, 48, 128] {
        for (name, face, mood) in [
            ("hand", Face::Hand, Mood::Guarding { night: false }),
            ("resting", Face::Hand, Mood::Resting),
            ("sun", Face::Weather, Mood::Guarding { night: false }),
            ("moon", Face::Weather, Mood::Guarding { night: true }),
        ] {
            icon(face, mood, size).save_png(folder.join(format!("icon-{name}-{size}.png")))?;
        }
    }
    println!("{}", folder.display());
    Ok(())
}

fn panels(language: Language, friend: &str) -> [(&'static str, Panel<'_>); 5] {
    let home = Panel {
        language,
        friend,
        cuts: true,
        starts: true,
        ..Panel::default()
    };
    let settings = Panel {
        page: Page::Settings,
        ..home
    };
    [
        ("home", home),
        ("home-night", Panel { dark: true, ..home }),
        (
            "resting",
            Panel {
                back_at: Some("18:05"),
                writing: true,
                hover: Some(Press::Donate),
                ..home
            },
        ),
        ("settings", settings),
        (
            "settings-night",
            Panel {
                dark: true,
                face: Face::Weather,
                ..settings
            },
        ),
    ]
}

fn cards(language: Language, friend: &str) -> [(&'static str, Card<'_>); 4] {
    let with = |outcome| Card {
        language,
        friend,
        outcome,
        ..Card::default()
    };
    [
        ("card-cut", with(Outcome::Cut)),
        (
            "card-hand-only",
            Card {
                hover: Some(Press::Reconnect),
                ..with(Outcome::HandOnly)
            },
        ),
        (
            "card-not-cut",
            Card {
                friend: "",
                focus: Some(Press::Reconnect),
                ..with(Outcome::NotCut)
            },
        ),
        ("card-preview", with(Outcome::Preview)),
    ]
}
