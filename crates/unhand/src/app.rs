//! What happens after what.

use std::time::{Duration, Instant};

use tiny_skia::Pixmap;
use unhand_eye::Eye;
use unhand_gate::Cut;
use unhand_look::{Card, Face, Fonts, Mood, Outcome, Page, Panel, Press, Scene};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_ESCAPE, VK_RETURN, VK_SHIFT, VK_SPACE, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, DispatchMessageW, GetMessageW, KillTimer, MSG, MSGFLT_ALLOW,
    PostMessageW, SetTimer, TranslateMessage,
};
use windows::core::Result;

use crate::event::{self, Event, Pane, Pointer};
use crate::glass::{self, Glass, Shade};
use crate::settings::Settings;
use crate::startup;
use crate::system::{self, Screen};
use crate::tray::Tray;

const DONATE: &str =
    "https://whydonate.com/fundraising/support-100-free-open-source-github-repositories";

/// Timers, by number. The first looks whether night has fallen.
const MINUTE: usize = 1;
/// Ends a pause.
const REST: usize = 2;
/// Keeps the warning above everything else.
const PULSE: usize = 3;

/// Once the internet is cut, keys count after this long. What a stranger typed
/// before may still be arriving.
const KEYS_LATER: Duration = Duration::from_secs(3);
const HALF_AN_HOUR: Duration = Duration::from_mins(30);

/// Nothing is drawn smaller than this, whatever Windows says about the screen.
const SMALLEST: f32 = 0.5;

/// The whole program.
pub struct App {
    hub: HWND,
    eye: Eye,
    tray: Tray,
    settings: Settings,
    /// While Unhand rests: the time at which it guards again.
    back_at: Option<String>,
    panel: Option<Open>,
    /// When the panel last closed because somebody pressed something else.
    /// Pressing the icon does that too, and must not open it again at once.
    left: Option<Instant>,
    alarm: Option<Alarm>,
    done: bool,
}

/// The panel, while it is open.
struct Open {
    glass: Glass,
    since: Instant,
    fonts: Fonts,
    page: Page,
    writing: bool,
    touch: Touch,
}

/// A warning, from the moment a stranger is stopped until she closes it.
struct Alarm {
    glass: Option<Glass>,
    /// Dropped after the glass, which belongs to it.
    shade: Option<Shade>,
    fonts: Fonts,
    outcome: Outcome,
    /// Nobody reads this. The internet comes back when it is dropped.
    _cut: Option<Cut>,
    since: Instant,
    touch: Touch,
}

/// Where the mouse and the keyboard are in a picture.
#[derive(Default)]
struct Touch {
    scene: Option<Scene>,
    hover: Option<Press>,
    focus: Option<Press>,
    down: Option<Press>,
    shift: bool,
}

impl App {
    pub fn start(quiet: bool) -> Result<Self> {
        let hub = glass::hub()?;
        // Unhand runs as administrator and the taskbar doesn't, so Windows would
        // keep these two messages from it.
        for message in [event::ICON, event::new_taskbar(), event::another()] {
            // SAFETY: the window exists.
            unsafe { ChangeWindowMessageFilterEx(hub, message, MSGFLT_ALLOW, None) }?;
        }
        let window = hub.0 as isize;
        let eye = Eye::open(move || {
            let hub = Some(HWND(window as *mut _));
            // SAFETY: posting needs no memory, and doesn't keep the mouse waiting.
            let _ = unsafe { PostMessageW(hub, event::STRANGER, WPARAM(0), LPARAM(0)) };
        })?;
        let mut app = Self {
            hub,
            eye,
            tray: Tray::new(hub),
            settings: Settings::load(),
            back_at: None,
            panel: None,
            left: None,
            alarm: None,
            done: false,
        };
        app.ring(MINUTE, Duration::from_mins(1));
        app.show_icon();
        startup::refresh();
        if !quiet {
            app.open_panel();
        }
        Ok(app)
    }

    pub fn run(mut self) {
        let mut message = MSG::default();
        // SAFETY: `message` is writable for the whole loop.
        while !self.done && unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {
            // SAFETY: `message` was just filled in by GetMessageW.
            let _ = unsafe { TranslateMessage(&raw const message) };
            // SAFETY: as above.
            unsafe { DispatchMessageW(&raw const message) };
            while let Some(event) = event::next() {
                self.handle(event);
            }
        }
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Icon if self.panel.is_some() => self.close_panel(),
            Event::Icon if self.left.is_some_and(just_now) => self.left = None,
            Event::Icon | Event::Another => self.open_panel(),
            Event::NewTaskbar | Event::Tick(MINUTE) => self.show_icon(),
            Event::Stranger => self.sound_the_alarm(),
            Event::Tick(REST) => self.wake(),
            Event::Tick(PULSE) => self.stay_on_top(),
            Event::Tick(_) | Event::Away(Pane::Card) => {}
            Event::Over(pane, x, y) => {
                if let Some(touch) = self.touch(pane) {
                    let here = touch.at(x, y);
                    event::point_with(match here {
                        None => Pointer::Arrow,
                        Some(Press::Name) => Pointer::Text,
                        Some(_) => Pointer::Hand,
                    });
                    if std::mem::replace(&mut touch.hover, here) != here {
                        self.draw(pane);
                    }
                }
            }
            Event::Left(pane) => {
                if self
                    .touch(pane)
                    .is_some_and(|touch| touch.hover.take().is_some())
                {
                    self.draw(pane);
                }
            }
            Event::Button(pane, x, y, down) => self.button(pane, x, y, down),
            Event::Key(pane, key, down) => self.key(pane, key, down),
            Event::Letter(letter) => self.letter(letter),
            // Windows moves the focus around while a program starts. That is
            // nobody pressing something else.
            Event::Away(Pane::Panel) => {
                let is_old = |panel: &Open| panel.since.elapsed() > Duration::from_secs(1);
                if self.panel.as_ref().is_some_and(is_old) {
                    self.close_panel();
                    self.left = Some(Instant::now());
                }
            }
        }
    }

    // The mouse and the keyboard

    fn touch(&mut self, pane: Pane) -> Option<&mut Touch> {
        match pane {
            Pane::Panel => self.panel.as_mut().map(|panel| &mut panel.touch),
            Pane::Card => self.alarm.as_mut().map(|alarm| &mut alarm.touch),
        }
    }

    fn button(&mut self, pane: Pane, x: f32, y: f32, down: bool) {
        let Some(touch) = self.touch(pane) else {
            return;
        };
        let here = touch.at(x, y);
        if down {
            touch.down = here;
            touch.focus = None;
            if here != Some(Press::Name) {
                self.stop_writing();
            }
            return;
        }
        // A press counts if it ends where it began.
        let began = touch.down.take();
        if let Some(press) = here.filter(|_| here == began) {
            // The hand that gives the internet back has to be a real one.
            if press != Press::Reconnect || self.eye.by_hand() {
                self.press(press);
            }
        }
    }

    fn key(&mut self, pane: Pane, key: u32, down: bool) {
        let key = VIRTUAL_KEY(u16::try_from(key).unwrap_or_default());
        let is_writing = self.panel.as_ref().is_some_and(|panel| panel.writing);
        let Some(touch) = self.touch(pane) else {
            return;
        };
        match (key, down) {
            (VK_SHIFT, _) => touch.shift = down,
            (VK_RETURN | VK_ESCAPE | VK_TAB, true) if is_writing => self.stop_writing(),
            (VK_TAB, true) => {
                let scene = touch.scene.as_ref();
                touch.focus = scene.and_then(|scene| scene.next(touch.focus, touch.shift));
                self.draw(pane);
            }
            (VK_RETURN | VK_SPACE, true) if !is_writing => {
                let press = touch.focus;
                let is_hers =
                    pane == Pane::Panel || self.alarm.as_ref().is_some_and(Alarm::can_trust_keys);
                if let Some(press) = press.filter(|_| is_hers) {
                    self.press(press);
                }
            }
            (VK_ESCAPE, true) if pane == Pane::Panel => self.close_panel(),
            _ => {}
        }
    }

    fn letter(&mut self, letter: char) {
        const LONGEST: usize = 40;
        if !self.panel.as_ref().is_some_and(|panel| panel.writing) {
            return;
        }
        let friend = &mut self.settings.friend;
        if letter == '\u{8}' {
            friend.pop();
        } else if !letter.is_control() && friend.chars().count() < LONGEST {
            friend.push(letter);
        }
        if let Some(panel) = &mut self.panel {
            panel.fonts = system::fonts_for(friend);
        }
        self.draw(Pane::Panel);
    }

    fn stop_writing(&mut self) {
        if let Some(panel) = &mut self.panel
            && std::mem::take(&mut panel.writing)
        {
            self.settings.friend = self.settings.friend.trim().to_owned();
            self.settings.save();
            self.draw(Pane::Panel);
        }
    }

    fn press(&mut self, press: Press) {
        match press {
            Press::Rest => self.rest(),
            Press::Wake => self.wake(),
            Press::Wear(face) => {
                self.settings.face = face;
                self.show_icon();
            }
            Press::Name => {
                if let Some(panel) = &mut self.panel {
                    panel.writing = true;
                }
            }
            Press::Startup => {
                // If Windows refuses, the switch stays where it was.
                let _ = if startup::is_on() {
                    startup::turn_off()
                } else {
                    startup::turn_on()
                };
            }
            Press::Cut => self.settings.cuts = !self.settings.cuts,
            Press::Turn(page) => self.turn(page),
            Press::Speak(language) => {
                self.settings.language = language;
                self.show_icon();
            }
            Press::Preview => return self.warn(Outcome::Preview, None),
            Press::Donate => {
                self.close_panel();
                return system::browse(DONATE);
            }
            Press::TurnOff => {
                self.done = true;
                return self.close_panel();
            }
            Press::Reconnect => return self.end_the_alarm(),
        }
        self.settings.save();
        self.draw(Pane::Panel);
    }

    // The icon and the panel

    fn show_icon(&mut self) {
        let Settings { language, face, .. } = self.settings;
        let night = system::is_night();
        let mood = if self.back_at.is_some() && face == Face::Hand {
            Mood::Resting
        } else {
            Mood::Guarding { night }
        };
        self.tray
            .show(face, mood, language.tip(face == Face::Weather));
    }

    fn open_panel(&mut self) {
        // During an alarm there is one thing to look at.
        if self.alarm.is_some() || self.panel.is_some() {
            return;
        }
        let Ok(glass) = Glass::new(Pane::Panel, "Unhand", None) else {
            return;
        };
        self.panel = Some(Open {
            glass,
            since: Instant::now(),
            fonts: system::fonts_for(&self.settings.friend),
            page: Page::Home,
            writing: false,
            touch: Touch::default(),
        });
        self.draw(Pane::Panel);
        if let Some(panel) = &self.panel {
            panel.glass.take_over();
        }
    }

    fn close_panel(&mut self) {
        self.stop_writing();
        self.panel = None;
    }

    fn turn(&mut self, page: Page) {
        self.stop_writing();
        if let Some(panel) = &mut self.panel {
            panel.page = page;
            panel.touch.hover = None;
            panel.touch.focus = None;
        }
    }

    // Resting

    fn rest(&mut self) {
        self.eye.rest(true);
        self.back_at = Some(system::in_half_an_hour());
        self.ring(REST, HALF_AN_HOUR);
        self.show_icon();
    }

    fn wake(&mut self) {
        self.eye.rest(false);
        self.back_at = None;
        self.silence(REST);
        self.show_icon();
        self.draw(Pane::Panel);
    }

    // The alarm

    fn sound_the_alarm(&mut self) {
        let is_real = |alarm: &Alarm| alarm.outcome != Outcome::Preview;
        if self.alarm.as_ref().is_some_and(is_real) {
            return;
        }
        // The plug comes first. Everything else can wait a moment.
        let cut = self.settings.cuts.then(Cut::now);
        let outcome = match &cut {
            None => Outcome::HandOnly,
            Some(Ok(_)) => Outcome::Cut,
            Some(Err(_)) => Outcome::NotCut,
        };
        self.warn(outcome, cut.and_then(Result::ok));
        self.ring(PULSE, Duration::from_secs(1));
    }

    fn warn(&mut self, outcome: Outcome, cut: Option<Cut>) {
        self.panel = None;
        // A preview gives way to the real thing.
        self.alarm = None;
        let shade = Shade::new().ok();
        let above = shade.as_ref().map(|shade| shade.0);
        let title = self.card(outcome).aloud();
        self.alarm = Some(Alarm {
            glass: Glass::new(Pane::Card, &title, above).ok(),
            shade,
            fonts: system::fonts_for(&self.settings.friend),
            outcome,
            _cut: cut,
            since: Instant::now(),
            touch: Touch::default(),
        });
        self.draw(Pane::Card);
        if let Some(Alarm {
            glass: Some(glass), ..
        }) = &self.alarm
        {
            glass.take_over();
        }
    }

    fn card(&self, outcome: Outcome) -> Card<'_> {
        Card {
            language: self.settings.language,
            friend: &self.settings.friend,
            outcome,
            ..Card::default()
        }
    }

    /// Nothing may cover the warning, and what a stranger types goes nowhere else.
    fn stay_on_top(&self) {
        if let Some(alarm) = &self.alarm {
            if let Some(shade) = &alarm.shade {
                glass::raise(shade.0);
            }
            if let Some(glass) = &alarm.glass {
                glass::raise(glass.window);
                glass.take_over();
            }
        }
    }

    fn end_the_alarm(&mut self) {
        self.silence(PULSE);
        // The warning goes, and the internet comes back.
        self.alarm = None;
        self.eye.release();
    }

    // Drawing

    fn draw(&mut self, pane: Pane) {
        match pane {
            Pane::Panel => self.draw_panel(),
            Pane::Card => self.draw_card(),
        }
    }

    fn draw_panel(&mut self) {
        let Some(open) = &mut self.panel else { return };
        let screen = Screen::with(self.tray.place());
        let room = pixels(screen.free.bottom - screen.free.top);
        let scale = screen.scale.min(room / Panel::HEIGHT).max(SMALLEST);
        let settings = &self.settings;
        let scene = Panel {
            page: open.page,
            language: settings.language,
            dark: system::is_dark(),
            back_at: self.back_at.as_deref(),
            cuts: settings.cuts,
            friend: &settings.friend,
            writing: open.writing,
            face: settings.face,
            starts: startup::is_on(),
            hover: open.touch.hover,
            focus: open.touch.focus,
        }
        .draw(&open.fonts, scale);
        let place = beside_the_clock(&screen, &scene.picture, scale);
        let is_new = open.touch.scene.is_none();
        let _ = if is_new {
            open.glass.rise(&scene.picture, place)
        } else {
            open.glass.show(&scene.picture, place)
        };
        open.touch.scene = Some(scene);
    }

    fn draw_card(&mut self) {
        let Some(alarm) = &mut self.alarm else { return };
        let Some(glass) = &alarm.glass else { return };
        let screen = Screen::in_use();
        let all = screen.all;
        let (width, height) = (pixels(all.right - all.left), pixels(all.bottom - all.top));
        let scale = screen
            .scale
            .min(width / Card::WIDTH)
            .min(height / Card::HEIGHT)
            .max(SMALLEST);
        let scene = Card {
            language: self.settings.language,
            friend: &self.settings.friend,
            outcome: alarm.outcome,
            hover: alarm.touch.hover,
            focus: alarm.touch.focus,
        }
        .draw(&alarm.fonts, scale);
        let picture = &scene.picture;
        let place = POINT {
            x: (all.left + all.right - picture.width().cast_signed()) / 2,
            y: (all.top + all.bottom - picture.height().cast_signed()) / 2,
        };
        let _ = glass.show(picture, place);
        alarm.touch.scene = Some(scene);
    }

    // Timers

    fn ring(&self, timer: usize, after: Duration) {
        let after = u32::try_from(after.as_millis()).unwrap_or(u32::MAX);
        // SAFETY: the window exists, and the timer speaks through its messages.
        unsafe { SetTimer(Some(self.hub), timer, after, None) };
    }

    fn silence(&self, timer: usize) {
        // SAFETY: the window exists. A timer that isn't running stays that way.
        let _ = unsafe { KillTimer(Some(self.hub), timer) };
    }
}

impl Alarm {
    /// Windows doesn't say who pressed a key. As long as the internet is on, it
    /// may be the stranger, and then only a real mouse can close the warning.
    fn can_trust_keys(&self) -> bool {
        match self.outcome {
            Outcome::Preview => true,
            Outcome::Cut => self.since.elapsed() > KEYS_LATER,
            Outcome::NotCut | Outcome::HandOnly => false,
        }
    }
}

impl Touch {
    fn at(&self, x: f32, y: f32) -> Option<Press> {
        self.scene.as_ref().and_then(|scene| scene.at(x, y))
    }
}

fn just_now(then: Instant) -> bool {
    then.elapsed() < Duration::from_millis(400)
}

/// The corner of the screen where the clock is, wherever the taskbar may be.
fn beside_the_clock(screen: &Screen, picture: &Pixmap, scale: f32) -> POINT {
    let (all, free) = (screen.all, screen.free);
    // The picture has room for its shadow around it, which may touch the edge.
    let shadow = whole((Panel::MARGIN - 12.0) * scale);
    let (width, height) = (
        picture.width().cast_signed(),
        picture.height().cast_signed(),
    );
    POINT {
        x: if free.left > all.left {
            free.left - shadow
        } else {
            free.right - width + shadow
        },
        y: if free.top > all.top {
            free.top - shadow
        } else {
            free.bottom - height + shadow
        },
    }
}

#[expect(clippy::cast_precision_loss, reason = "screens are far smaller")]
const fn pixels(length: i32) -> f32 {
    length as f32
}

#[expect(clippy::cast_possible_truncation, reason = "a few pixels")]
fn whole(length: f32) -> i32 {
    length.round() as i32
}
