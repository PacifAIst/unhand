//! Windows speaks through one function that it may call at any moment, even
//! while the program is busy. So that function only writes down what happened,
//! and the main loop deals with it when it is ready.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GWLP_USERDATA, GetWindowLongPtrW, IDC_ARROW, IDC_HAND, IDC_IBEAM, LoadCursorW,
    PostMessageW, RegisterWindowMessageW, SetCursor, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_CHAR,
    WM_CLOSE, WM_CONTEXTMENU, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_NULL, WM_SETCURSOR, WM_TIMER, WM_USER,
};
use windows::core::w;

/// The icon by the clock was used.
pub const ICON: u32 = WM_APP + 1;
/// The eye raised the alarm.
pub const STRANGER: u32 = WM_APP + 2;

/// Unhand's windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Panel = 1,
    Card = 2,
}

/// Something that happened.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// The icon by the clock was pressed.
    Icon,
    /// Windows started its taskbar again, without Unhand's icon.
    NewTaskbar,
    /// Somebody started Unhand a second time.
    Another,
    /// A stranger's hand is on the mouse.
    Stranger,
    /// A timer rang.
    Tick(usize),
    /// The mouse is over a pane, at this pixel.
    Over(Pane, f32, f32),
    /// The mouse left a pane.
    Left(Pane),
    /// The mouse button went down or up.
    Button(Pane, f32, f32, bool),
    /// A key went down or up while a pane was in front.
    Key(Pane, u32, bool),
    /// A letter was written while a pane was in front.
    Letter(char),
    /// Another window came to the front.
    Away(Pane),
}

/// The shape of the pointer over a pane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pointer {
    #[default]
    Arrow,
    Hand,
    Text,
}

thread_local! {
    static EVENTS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
    static POINTER: Cell<Pointer> = const { Cell::new(Pointer::Arrow) };
}

/// The next thing that happened, oldest first.
pub fn next() -> Option<Event> {
    EVENTS.with_borrow_mut(VecDeque::pop_front)
}

pub fn point_with(pointer: Pointer) {
    POINTER.set(pointer);
}

/// The message Windows sends to everybody when its taskbar starts again.
pub fn new_taskbar() -> u32 {
    // SAFETY: the name is a constant.
    unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) }
}

/// The message a second Unhand sends to the first.
pub fn another() -> u32 {
    // SAFETY: the name is a constant.
    unsafe { RegisterWindowMessageW(w!("UnhandShowYourself")) }
}

/// The hidden window behind the icon and the timers.
pub unsafe extern "system" fn on_hub(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    /// A click on the icon, and a key press on it.
    const SELECT: [u32; 2] = [WM_USER, WM_USER + 1];
    let event = match message {
        ICON => {
            let what = low(lparam).cast_unsigned().into();
            (SELECT.contains(&what) || what == WM_CONTEXTMENU).then_some(Event::Icon)
        }
        STRANGER => Some(Event::Stranger),
        WM_TIMER => Some(Event::Tick(wparam.0)),
        _ if message == new_taskbar() => Some(Event::NewTaskbar),
        _ if message == another() => Some(Event::Another),
        _ => None,
    };
    if event.is_some() {
        EVENTS.with_borrow_mut(|events| events.extend(event));
        wake(window);
    }
    // SAFETY: these are the arguments Windows passed in, handed on unchanged.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// The panel and the warning.
pub unsafe extern "system" fn on_pane(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: the call only reads a number that `Glass` put there.
    let pane = match unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } {
        1 => Pane::Panel,
        2 => Pane::Card,
        // SAFETY: these are the arguments Windows passed in, handed on unchanged.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    };
    let (x, y) = (f32::from(low(lparam)), f32::from(high(lparam)));
    let key = u32::try_from(wparam.0).unwrap_or_default();
    let event = match message {
        WM_MOUSEMOVE => {
            tell_when_it_leaves(window);
            Event::Over(pane, x, y)
        }
        WM_MOUSELEAVE => Event::Left(pane),
        WM_LBUTTONDOWN => Event::Button(pane, x, y, true),
        WM_LBUTTONUP => Event::Button(pane, x, y, false),
        WM_KEYDOWN => Event::Key(pane, key, true),
        WM_KEYUP => Event::Key(pane, key, false),
        WM_CHAR => Event::Letter(char::from_u32(key).unwrap_or_default()),
        WM_ACTIVATE if key & 0xFFFF == WA_INACTIVE => Event::Away(pane),
        WM_SETCURSOR => {
            show_pointer();
            return LRESULT(1);
        }
        // Alt+F4 must not close a warning.
        WM_CLOSE => return LRESULT(0),
        // SAFETY: these are the arguments Windows passed in, handed on unchanged.
        _ => return unsafe { DefWindowProcW(window, message, wparam, lparam) },
    };
    EVENTS.with_borrow_mut(|events| events.push_back(event));
    if message == WM_ACTIVATE {
        wake(window);
    }
    // SAFETY: these are the arguments Windows passed in, handed on unchanged.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

/// Some messages reach these functions without passing the main loop. An empty
/// message makes it look at what was written down.
fn wake(window: HWND) {
    // SAFETY: posting needs no memory.
    let _ = unsafe { PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0)) };
}

fn tell_when_it_leaves(window: HWND) {
    let mut wish = TRACKMOUSEEVENT {
        cbSize: u32::try_from(size_of::<TRACKMOUSEEVENT>()).unwrap_or_default(),
        dwFlags: TME_LEAVE,
        hwndTrack: window,
        dwHoverTime: 0,
    };
    // SAFETY: `wish` is complete. If it fails, a button stays lit a little longer.
    let _ = unsafe { TrackMouseEvent(&raw mut wish) };
}

fn show_pointer() {
    let shape = match POINTER.get() {
        Pointer::Arrow => IDC_ARROW,
        Pointer::Hand => IDC_HAND,
        Pointer::Text => IDC_IBEAM,
    };
    // SAFETY: these shapes are part of Windows.
    if let Ok(cursor) = unsafe { LoadCursorW(None, shape) } {
        // SAFETY: the cursor was just loaded, and Windows keeps it.
        unsafe { SetCursor(Some(cursor)) };
    }
}

/// The lower half of a message's number, which can be negative.
#[expect(clippy::cast_possible_truncation, reason = "the lower half is wanted")]
const fn low(lparam: LPARAM) -> i16 {
    lparam.0 as i16
}

const fn high(lparam: LPARAM) -> i16 {
    low(LPARAM(lparam.0 >> 16))
}
