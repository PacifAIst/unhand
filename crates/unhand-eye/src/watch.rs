use std::cell::RefCell;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{Sender, channel};
use std::thread::{self, JoinHandle};

use unhand_core::{Motion, Mouse, Origin};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::HRAWINPUT;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostThreadMessageW, RegisterClassW, SetTimer, WINDOW_EX_STYLE, WINDOW_STYLE, WM_INPUT, WM_QUIT,
    WM_TIMER, WNDCLASSW,
};
use windows::core::{Error, Result, w};

use crate::mark::MarkHook;
use crate::source::{self, Mice};
use crate::state::{self, FAKE, HELD, MARKED, RESTING};

/// Windows quietly drops a listener that was once too slow, for example while
/// the PC woke up. So the eye takes its place again this often, in milliseconds.
const BLINK: u32 = 20_000;

/// Watches the mouse from its own thread until it is dropped.
#[derive(Debug)]
pub struct Eye {
    thread: u32,
    worker: Option<JoinHandle<()>>,
}

impl Eye {
    /// Starts watching. When a stranger's hand is on the mouse, the eye stops
    /// that hand and then calls `alarm` once.
    ///
    /// `alarm` runs while Windows waits for an answer, so it has to be quick.
    ///
    /// # Errors
    ///
    /// Fails if Windows refuses either of the two questions the eye asks.
    pub fn open(alarm: impl Fn() + Send + 'static) -> Result<Self> {
        HELD.store(false, Relaxed);
        RESTING.store(false, Relaxed);
        let (ready, started) = channel();
        let worker = thread::spawn(move || watch(Box::new(alarm), &ready));
        let thread = started.recv().map_err(|_| Error::from_thread())??;
        Ok(Self {
            thread,
            worker: Some(worker),
        })
    }

    /// Lets the pointer go after an alarm. The next stranger raises a new one.
    pub fn release(&self) {
        HELD.store(false, Relaxed);
    }

    /// Lets remote hands in, or stops doing so.
    pub fn rest(&self, resting: bool) {
        RESTING.store(resting, Relaxed);
    }

    /// Whether the last mouse event came from a person at this computer.
    #[must_use]
    pub fn by_hand(&self) -> bool {
        !MARKED.load(Relaxed) && !FAKE.load(Relaxed)
    }
}

impl Drop for Eye {
    fn drop(&mut self) {
        // SAFETY: posting to a thread has no memory requirements. If the thread is
        // already gone the call fails, and there is nothing left to stop.
        let _ = unsafe { PostThreadMessageW(self.thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn watch(alarm: Box<dyn Fn()>, ready: &Sender<Result<u32>>) {
    state::begin(alarm);
    let opened = hidden_window().and_then(|window| {
        source::follow(window)?;
        // SAFETY: the window belongs to this thread. Without a procedure of its own,
        // the timer arrives as a message in the loop below.
        unsafe { SetTimer(Some(window), 1, BLINK, None) };
        MarkHook::install()
    });
    let mut hook = match opened {
        Ok(hook) => hook,
        Err(error) => return drop(ready.send(Err(error))),
    };
    // SAFETY: the call takes nothing and cannot fail.
    let thread = unsafe { GetCurrentThreadId() };
    if ready.send(Ok(thread)).is_err() {
        return;
    }
    let mut message = MSG::default();
    // SAFETY: `message` is writable for the whole loop.
    while unsafe { GetMessageW(&raw mut message, None, 0, 0) }.0 > 0 {
        if message.message == WM_TIMER
            && let Ok(fresh) = MarkHook::install()
        {
            hook = fresh;
        }
        // SAFETY: `message` was just filled in by GetMessageW.
        unsafe { DispatchMessageW(&raw const message) };
    }
    drop(hook);
}

/// A window that never appears. Windows delivers news about mice to windows only.
fn hidden_window() -> Result<HWND> {
    let name = w!("UnhandEye");
    let class = WNDCLASSW {
        lpfnWndProc: Some(on_message),
        lpszClassName: name,
        ..Default::default()
    };
    // SAFETY: `class` holds a valid procedure and a name that lives forever. A second
    // eye finds the class already registered, which is just as good.
    unsafe { RegisterClassW(&raw const class) };
    let (look, style) = (WINDOW_EX_STYLE(0), WINDOW_STYLE(0));
    // SAFETY: the class exists, and HWND_MESSAGE needs no size, menu or owner.
    unsafe {
        CreateWindowExW(
            look,
            name,
            None,
            style,
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    }
}

unsafe extern "system" fn on_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    thread_local!(static MICE: RefCell<Mice> = RefCell::default());
    if message == WM_INPUT {
        let input = HRAWINPUT(lparam.0 as *mut _);
        if let Some(mouse) = MICE.with_borrow_mut(|mice| mice.behind(input)) {
            FAKE.store(mouse == Mouse::Fake, Relaxed);
            // A mouse that only a driver made up is a remote hand in disguise. It
            // is too late to stop this event, but not to raise the alarm.
            if mouse == Mouse::Fake {
                state::must_stop(Origin::Software, Motion::Move);
            }
        }
    }
    // SAFETY: these are the arguments Windows passed in, handed on unchanged.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}
