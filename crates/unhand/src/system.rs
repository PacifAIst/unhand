//! Small questions for Windows.

use std::ffi::OsStr;
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::{env, fs};

use unhand_look::{Fonts, Language};
use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, RECT, WPARAM};
use windows::Win32::Globalization::{GetTimeFormatEx, GetUserDefaultUILanguage, TIME_NOSECONDS};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromRect,
    MonitorFromWindow,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetSystemMetrics, HWND_BROADCAST, MB_ICONINFORMATION, MessageBoxW,
    PostMessageW, SM_REMOTESESSION,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::event;

/// Starts a program without a black window flashing up.
pub fn quietly(program: impl AsRef<OsStr>) -> Command {
    const NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new(program);
    command.creation_flags(NO_WINDOW);
    command
}

/// Opens a page in the browser. Asking the desktop to do it keeps the browser
/// from running as administrator, as Unhand does.
pub fn browse(address: &str) {
    let _ = Command::new("explorer.exe").arg(address).spawn();
}

/// Shows a plain message, for the few moments when Unhand can't draw its own.
pub fn say(text: &str) {
    let text = HSTRING::from(text);
    // SAFETY: both texts outlive the call.
    unsafe { MessageBoxW(None, &text, w!("Unhand"), MB_ICONINFORMATION) };
}

/// Whether this is the only Unhand. If not, the other one is asked to show itself.
pub fn is_alone() -> bool {
    // SAFETY: the name is a constant. The mark stays until the program ends, on purpose.
    let mark = unsafe { CreateMutexW(None, false, w!(r"Local\UnhandIsRunning")) };
    // SAFETY: the call takes nothing.
    let taken = mark.is_ok() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if taken {
        let all = Some(HWND_BROADCAST);
        // SAFETY: posting needs no memory.
        let _ = unsafe { PostMessageW(all, event::another(), WPARAM(0), LPARAM(0)) };
    }
    !taken
}

/// Whether somebody uses this whole PC from far away, through Remote Desktop.
pub fn is_remote_session() -> bool {
    // SAFETY: the call only reads a number.
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}

/// The language of Windows itself.
pub fn language() -> Language {
    // SAFETY: the call takes nothing. The lower ten bits name the language.
    match unsafe { GetUserDefaultUILanguage() } & 0x3FF {
        0x0A => Language::Spanish,
        0x04 => Language::Chinese,
        _ => Language::English,
    }
}

/// Whether Windows is set to dark colors.
pub fn is_dark() -> bool {
    let mut light = 1_u32;
    let mut size = 4_u32;
    // SAFETY: `light` has room for the four bytes that `size` promises.
    let _ = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&raw mut size),
        )
    };
    light == 0
}

/// Whether the sun is likely to be down.
pub fn is_night() -> bool {
    // SAFETY: the call takes nothing.
    let now = unsafe { GetLocalTime() };
    !(7..20).contains(&now.wHour)
}

/// The time in half an hour, written the way this PC writes it.
pub fn in_half_an_hour() -> String {
    // SAFETY: the call takes nothing.
    let mut time = unsafe { GetLocalTime() };
    let minutes = time.wHour * 60 + time.wMinute + 30;
    (time.wHour, time.wMinute) = (minutes / 60 % 24, minutes % 60);
    let mut text = [0_u16; 32];
    // SAFETY: `time` is complete, and `text` says how long it is.
    let length = unsafe {
        GetTimeFormatEx(
            PCWSTR::null(),
            TIME_NOSECONDS,
            Some(&raw const time),
            None,
            Some(&mut text),
        )
    };
    let end = usize::try_from(length)
        .unwrap_or_default()
        .saturating_sub(1);
    String::from_utf16_lossy(&text[..end])
}

/// The letters for drawing, with one of Windows' own fonts if a name needs it.
pub fn fonts_for(name: &str) -> Fonts {
    let fonts = Fonts::default();
    if !fonts.lacks(name) {
        return fonts;
    }
    let file = if name.chars().any(|letter| letter >= '\u{2E80}') {
        "msyh.ttc"
    } else {
        "segoeui.ttf"
    };
    let folder = env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_owned());
    match fs::read(format!(r"{folder}\Fonts\{file}")) {
        Ok(font) => fonts.with_spare(font),
        Err(_) => fonts,
    }
}

/// A screen: all of it, the part that the taskbar leaves free, and its scale.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub all: RECT,
    pub free: RECT,
    pub scale: f32,
}

impl Screen {
    /// The screen that `place` is on, or else the main one.
    pub fn with(place: Option<RECT>) -> Self {
        let place = place.unwrap_or_default();
        // SAFETY: `place` outlives the call.
        Self::read(unsafe { MonitorFromRect(&raw const place, MONITOR_DEFAULTTOPRIMARY) })
    }

    /// The screen that somebody is looking at.
    pub fn in_use() -> Self {
        // SAFETY: the call takes nothing.
        let front = unsafe { GetForegroundWindow() };
        // SAFETY: a window that is gone gives the main screen.
        Self::read(unsafe { MonitorFromWindow(front, MONITOR_DEFAULTTOPRIMARY) })
    }

    fn read(monitor: HMONITOR) -> Self {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>().try_into().unwrap_or_default(),
            ..MONITORINFO::default()
        };
        // SAFETY: `info` says how long it is.
        let _ = unsafe { GetMonitorInfoW(monitor, &raw mut info) };
        let (mut across, mut down) = (96_u32, 96_u32);
        // SAFETY: both numbers are writable.
        let _ =
            unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &raw mut across, &raw mut down) };
        Self {
            all: info.rcMonitor,
            free: info.rcWork,
            scale: f32::from(u16::try_from(across).unwrap_or(96)) / 96.0,
        }
    }
}
