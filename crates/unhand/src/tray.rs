//! The icon by the clock.

use unhand_look::{Face, Mood, icon, icon_image};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFY_ICON_MESSAGE, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, NOTIFYICONDATAW_0,
    NOTIFYICONIDENTIFIER, Shell_NotifyIconGetRect, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, HICON, LR_DEFAULTCOLOR,
};

use crate::event::ICON;

const NUMBER: u32 = 1;

/// Unhand's place by the clock. It is empty again once this is dropped.
#[derive(Debug)]
pub struct Tray {
    hub: HWND,
    shown: Option<HICON>,
}

impl Tray {
    pub const fn new(hub: HWND) -> Self {
        Self { hub, shown: None }
    }

    /// Shows an icon and what it says when the mouse rests on it.
    ///
    /// Right after the PC starts, Windows may not be ready for icons yet. Then
    /// this does nothing, and the next call tries again.
    pub fn show(&mut self, face: Face, mood: Mood, tip: &str) {
        // SAFETY: the window exists. Icons by the clock are 16 units wide.
        let dpi = unsafe { GetDpiForWindow(self.hub) }.max(96);
        let size = u16::try_from(16 * dpi / 96).unwrap_or(16);
        let bytes = icon_image(&icon(face, mood, size));
        let wide = i32::from(size);
        // SAFETY: `bytes` is a complete icon, in the format that this version number means.
        let Ok(fresh) = (unsafe {
            CreateIconFromResourceEx(&bytes, true, 0x0003_0000, wide, wide, LR_DEFAULTCOLOR)
        }) else {
            return;
        };
        let mut data = self.data();
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = ICON;
        data.hIcon = fresh;
        for (place, unit) in data.szTip.iter_mut().zip(tip.encode_utf16().take(127)) {
            *place = unit;
        }
        if !send(NIM_MODIFY, &data) && send(NIM_ADD, &data) {
            data.Anonymous = NOTIFYICONDATAW_0 {
                uVersion: NOTIFYICON_VERSION_4,
            };
            send(NIM_SETVERSION, &data);
        }
        if let Some(old) = self.shown.replace(fresh) {
            // SAFETY: Windows shows the fresh icon now, and nobody else knows the old one.
            let _ = unsafe { DestroyIcon(old) };
        }
    }

    /// Where the icon is on the screen, if Windows shows it.
    pub fn place(&self) -> Option<RECT> {
        let which = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>().try_into().ok()?,
            hWnd: self.hub,
            uID: NUMBER,
            ..NOTIFYICONIDENTIFIER::default()
        };
        // SAFETY: `which` is complete and outlives the call.
        unsafe { Shell_NotifyIconGetRect(&raw const which) }.ok()
    }

    fn data(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>().try_into().unwrap_or_default(),
            hWnd: self.hub,
            uID: NUMBER,
            ..NOTIFYICONDATAW::default()
        }
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        send(NIM_DELETE, &self.data());
    }
}

fn send(what: NOTIFY_ICON_MESSAGE, data: &NOTIFYICONDATAW) -> bool {
    // SAFETY: `data` is complete and outlives the call.
    unsafe { Shell_NotifyIconW(what, data) }.as_bool()
}
