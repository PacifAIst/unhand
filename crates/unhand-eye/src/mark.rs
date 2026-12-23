//! Question one: did a program send this event?

use std::sync::atomic::Ordering::Relaxed;

use unhand_core::{Motion, Origin};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetSystemMetrics, HC_ACTION, HHOOK, LLMHF_INJECTED, MSLLHOOKSTRUCT,
    SM_DIGITIZER, SetWindowsHookExW, UnhookWindowsHookEx, WH_MOUSE_LL, WM_MOUSEHWHEEL,
    WM_MOUSEMOVE, WM_MOUSEWHEEL,
};
use windows::core::Result;

use crate::state;

/// Windows signs what it makes of a finger or a pen on the screen like this.
/// The last two digits say which finger.
const TOUCH: usize = 0xFF51_5700;

/// Sees mouse events before any program does, for as long as it lives.
pub struct MarkHook(HHOOK);

impl MarkHook {
    pub fn install() -> Result<Self> {
        // SAFETY: `on_mouse` has the signature that WH_MOUSE_LL expects and lives
        // as long as the program. A thread ID of 0 means every window.
        unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) }.map(Self)
    }
}

impl Drop for MarkHook {
    fn drop(&mut self) {
        // SAFETY: the handle came from SetWindowsHookExW and is released only here.
        // An error means that Windows already removed the hook, which is fine.
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

unsafe extern "system" fn on_mouse(code: i32, kind: WPARAM, event: LPARAM) -> LRESULT {
    if code.cast_unsigned() == HC_ACTION {
        let mouse = event.0 as *const MSLLHOOKSTRUCT;
        // SAFETY: Windows passes a valid MSLLHOOKSTRUCT for WH_MOUSE_LL when the code is
        // HC_ACTION. This line reads its flags, never the pointer's position.
        let flags = unsafe { (*mouse).flags };
        // SAFETY: as above. This line reads the signature of the sender.
        let signature = unsafe { (*mouse).dwExtraInfo };
        let origin = origin(flags, signature);
        state::MARKED.store(origin == Origin::Software, Relaxed);
        if state::must_stop(origin, motion(kind)) {
            // Any answer but zero makes the event disappear.
            return LRESULT(1);
        }
    }
    // SAFETY: these are the arguments Windows passed in, handed on unchanged.
    unsafe { CallNextHookEx(None, code, kind, event) }
}

fn origin(flags: u32, signature: usize) -> Origin {
    let is_marked = flags & LLMHF_INJECTED != 0;
    let is_touch = signature & !0xFF == TOUCH;
    if is_marked && !(is_touch && has_touch()) {
        Origin::Software
    } else {
        Origin::Device
    }
}

/// Whether this PC has a screen that feels fingers or a pen. On any other PC, an
/// event that claims to be a finger is lying.
fn has_touch() -> bool {
    /// Fingers or a pen, on a screen that is built in or plugged in.
    const ANY: i32 = 0b1111;
    // SAFETY: the call only reads a number.
    unsafe { GetSystemMetrics(SM_DIGITIZER) & ANY != 0 }
}

fn motion(kind: WPARAM) -> Motion {
    match u32::try_from(kind.0) {
        Ok(WM_MOUSEMOVE) => Motion::Move,
        Ok(WM_MOUSEWHEEL | WM_MOUSEHWHEEL) => Motion::Scroll,
        _ => Motion::Click,
    }
}
