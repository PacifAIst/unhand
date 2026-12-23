//! Windows made of nothing but a picture, so that they can have soft edges and a shadow.

use std::ffi::c_void;
use std::thread::sleep;
use std::time::Duration;
use std::{ptr, slice};

use tiny_skia::Pixmap;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, SIZE};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, CreateSolidBrush, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    HBITMAP, HDC, SelectObject,
};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, GWLP_USERDATA, GetForegroundWindow, GetSystemMetrics,
    GetWindowThreadProcessId, HWND_TOPMOST, IsHungAppWindow, LWA_ALPHA, RegisterClassW,
    SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetForegroundWindow,
    SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, ShowWindow, ULW_ALPHA,
    UpdateLayeredWindow, WINDOW_EX_STYLE, WINDOW_STYLE, WNDCLASSW, WNDPROC, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{Error, HSTRING, PCWSTR, Result, w};

use crate::event::{Pane, on_hub, on_pane};

/// A window that shows a picture. It closes when it is dropped.
#[derive(Debug)]
pub struct Glass {
    pub window: HWND,
}

impl Glass {
    /// Makes a window that nobody sees yet. A screen reader reads its `title` aloud.
    pub fn new(pane: Pane, title: &str, above: Option<HWND>) -> Result<Self> {
        let look = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let window = make(w!("UnhandPane"), Some(on_pane), look, title, above)?;
        // SAFETY: the window was just made, and `on_pane` reads this number.
        unsafe { SetWindowLongPtrW(window, GWLP_USERDATA, pane as isize) };
        Ok(Self { window })
    }

    /// Shows a picture with its top left corner at `place`.
    pub fn show(&self, picture: &Pixmap, place: POINT) -> Result<()> {
        self.paint(picture, place, 255)?;
        // SAFETY: the window exists.
        let _ = unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
        Ok(())
    }

    /// Shows a picture that rises into place.
    pub fn rise(&self, picture: &Pixmap, place: POINT) -> Result<()> {
        const STEPS: [(i32, u8); 6] = [(12, 40), (8, 90), (5, 140), (3, 190), (1, 230), (0, 255)];
        for (down, share) in STEPS {
            let y = place.y + down;
            self.paint(picture, POINT { y, ..place }, share)?;
            // SAFETY: the window exists.
            let _ = unsafe { ShowWindow(self.window, SW_SHOWNOACTIVATE) };
            sleep(Duration::from_millis(14));
        }
        Ok(())
    }

    fn paint(&self, picture: &Pixmap, place: POINT, share: u8) -> Result<()> {
        let sheet = Sheet::new(picture)?;
        let mix = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER.try_into().unwrap_or_default(),
            BlendFlags: 0,
            SourceConstantAlpha: share,
            AlphaFormat: AC_SRC_ALPHA.try_into().unwrap_or_default(),
        };
        let corner = POINT::default();
        // SAFETY: the window exists, and everything else outlives the call.
        unsafe {
            UpdateLayeredWindow(
                self.window,
                None,
                Some(&raw const place),
                Some(&raw const sheet.size),
                Some(sheet.memory),
                Some(&raw const corner),
                COLORREF(0),
                Some(&raw const mix),
                ULW_ALPHA,
            )
        }
    }

    /// Brings the window to the front and gives it the keyboard.
    ///
    /// Windows only lets the program in front do this. A warning can't wait for
    /// that, so it borrows the place of whoever is in front.
    pub fn take_over(&self) {
        // SAFETY: the call takes nothing.
        let front = unsafe { GetForegroundWindow() };
        // SAFETY: the window exists.
        if front == self.window || unsafe { SetForegroundWindow(self.window) }.as_bool() {
            return;
        }
        // SAFETY: the call checks the window. Whoever is stuck would hold Unhand up too.
        if unsafe { IsHungAppWindow(front) }.as_bool() {
            return;
        }
        // SAFETY: a window that is gone gives 0, and then nothing below happens.
        let theirs = unsafe { GetWindowThreadProcessId(front, None) };
        // SAFETY: the call takes nothing.
        let ours = unsafe { GetCurrentThreadId() };
        // SAFETY: both threads were just named by Windows.
        if theirs != 0 && unsafe { AttachThreadInput(ours, theirs, true) }.as_bool() {
            // SAFETY: the window exists.
            let _ = unsafe { SetForegroundWindow(self.window) };
            // SAFETY: undoes the call above.
            let _ = unsafe { AttachThreadInput(ours, theirs, false) };
        }
    }
}

/// Puts a window above all others again, without taking the keyboard.
pub fn raise(window: HWND) {
    let how = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    // SAFETY: the call checks the window. If it fails, the next try is a second away.
    let _ = unsafe { SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, how) };
}

impl Drop for Glass {
    fn drop(&mut self) {
        // SAFETY: the window was made by this thread and is closed only here.
        let _ = unsafe { DestroyWindow(self.window) };
    }
}

/// Dims everything on every screen, and catches every click that misses the warning.
#[derive(Debug)]
pub struct Shade(pub HWND);

impl Shade {
    pub fn new() -> Result<Self> {
        /// How dark it gets, from 0 to 255.
        const DARK: u8 = 165;
        let look = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        let window = make(w!("UnhandShade"), Some(on_pane), look, "", None)?;
        let shade = Self(window);
        // SAFETY: the window was just made with the layered style.
        unsafe { SetLayeredWindowAttributes(window, COLORREF(0), DARK, LWA_ALPHA) }?;
        let [x, y, width, height] = [
            SM_XVIRTUALSCREEN,
            SM_YVIRTUALSCREEN,
            SM_CXVIRTUALSCREEN,
            SM_CYVIRTUALSCREEN,
        ]
        // SAFETY: the call only reads a number.
        .map(|what| unsafe { GetSystemMetrics(what) });
        // SAFETY: the window exists.
        unsafe {
            SetWindowPos(
                window,
                Some(HWND_TOPMOST),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE,
            )
        }?;
        // SAFETY: the window exists.
        let _ = unsafe { ShowWindow(window, SW_SHOWNOACTIVATE) };
        Ok(shade)
    }
}

impl Drop for Shade {
    fn drop(&mut self) {
        // SAFETY: the window was made by this thread and is closed only here.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// Makes the hidden window that belongs to the icon by the clock.
pub fn hub() -> Result<HWND> {
    make(
        w!("UnhandHub"),
        Some(on_hub),
        WS_EX_TOOLWINDOW,
        "Unhand",
        None,
    )
}

fn make(
    class: PCWSTR,
    procedure: WNDPROC,
    look: WINDOW_EX_STYLE,
    title: &str,
    above: Option<HWND>,
) -> Result<HWND> {
    /// The color of the shade, written as Windows does: blue, green, red.
    const PLUM: COLORREF = COLORREF(0x26_12_35);
    // SAFETY: the call only takes a color.
    let brush = unsafe { CreateSolidBrush(PLUM) };
    let kind = WNDCLASSW {
        lpfnWndProc: procedure,
        lpszClassName: class,
        hbrBackground: brush,
        ..WNDCLASSW::default()
    };
    // SAFETY: `kind` holds a valid procedure and a constant name.
    if unsafe { RegisterClassW(&raw const kind) } == 0 {
        // SAFETY: the class is already there, with a brush of its own, so this one is spare.
        let _ = unsafe { DeleteObject(brush.into()) };
    }
    let title = HSTRING::from(title);
    let style = WINDOW_STYLE(WS_POPUP.0);
    // SAFETY: the class exists, and `title` outlives the call.
    unsafe {
        CreateWindowExW(
            look, class, &title, style, 0, 0, 0, 0, above, None, None, None,
        )
    }
}

/// A picture in the form that Windows wants it.
struct Sheet {
    memory: HDC,
    bitmap: HBITMAP,
    size: SIZE,
}

impl Sheet {
    fn new(picture: &Pixmap) -> Result<Self> {
        let size = SIZE {
            cx: picture.width().cast_signed(),
            cy: picture.height().cast_signed(),
        };
        let form = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or_default(),
                biWidth: size.cx,
                // Less than zero: the first row is the top one.
                biHeight: -size.cy,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..BITMAPINFOHEADER::default()
            },
            ..BITMAPINFO::default()
        };
        let mut bits: *mut c_void = ptr::null_mut();
        // SAFETY: `form` is complete and `bits` is writable.
        let bitmap = unsafe {
            CreateDIBSection(
                None,
                &raw const form,
                DIB_RGB_COLORS,
                &raw mut bits,
                None,
                0,
            )
        }?;
        if bits.is_null() {
            return Err(Error::from_thread());
        }
        let source = picture.data();
        // SAFETY: Windows made room for width x height pixels of four bytes, which is
        // the size of `source`, and nobody else knows about it yet.
        let target = unsafe { slice::from_raw_parts_mut(bits.cast::<u8>(), source.len()) };
        for (to, from) in target.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
            to.copy_from_slice(&[from[2], from[1], from[0], from[3]]);
        }
        // SAFETY: no other device is needed to copy from.
        let memory = unsafe { CreateCompatibleDC(None) };
        // SAFETY: both were just made. What was there before is not ours to free.
        unsafe { SelectObject(memory, bitmap.into()) };
        Ok(Self {
            memory,
            bitmap,
            size,
        })
    }
}

impl Drop for Sheet {
    fn drop(&mut self) {
        // SAFETY: made in `new` and freed only here. This lets go of the bitmap.
        let _ = unsafe { DeleteDC(self.memory) };
        // SAFETY: made in `new` and freed only here.
        let _ = unsafe { DeleteObject(self.bitmap.into()) };
    }
}
