//! What somebody chose, kept in Windows' registry. Nothing that Unhand sees is ever written here.

use std::ffi::c_void;

use unhand_look::{Face, Language};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    RegSetKeyValueW,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::system;

const PLACE: PCWSTR = w!(r"Software\Unhand");

/// Everything that can be chosen.
#[derive(Clone, Debug)]
pub struct Settings {
    pub language: Language,
    /// The person to call: a name, a number, or both.
    pub friend: String,
    pub face: Face,
    /// Cut the internet when a stranger takes the mouse.
    pub cuts: bool,
}

impl Settings {
    pub fn load() -> Self {
        Self {
            language: read_text(w!("Language"))
                .map_or_else(system::language, |tag| Language::from_tag(&tag)),
            friend: read_text(w!("Friend")).unwrap_or_default(),
            face: if read_switch(w!("Weather"), false) {
                Face::Weather
            } else {
                Face::Hand
            },
            cuts: read_switch(w!("Cut"), true),
        }
    }

    pub fn save(&self) {
        write_text(w!("Language"), self.language.tag());
        write_text(w!("Friend"), &self.friend);
        write_switch(w!("Weather"), self.face == Face::Weather);
        write_switch(w!("Cut"), self.cuts);
    }
}

fn read_text(name: PCWSTR) -> Option<String> {
    let mut text = [0_u16; 256];
    let mut size = u32::try_from(size_of_val(&text)).ok()?;
    let out = text.as_mut_ptr().cast::<c_void>();
    // SAFETY: `out` points at `size` writable bytes, and the names are constants.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PLACE,
            name,
            RRF_RT_REG_SZ,
            None,
            Some(out),
            Some(&raw mut size),
        )
    };
    let end = text.iter().position(|&unit| unit == 0)?;
    let text = String::from_utf16_lossy(&text[..end]);
    (read.is_ok() && !text.is_empty()).then_some(text)
}

fn read_switch(name: PCWSTR, usual: bool) -> bool {
    let mut value = 0_u32;
    let mut size = 4_u32;
    // SAFETY: `value` has room for the four bytes that `size` promises.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PLACE,
            name,
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&raw mut size),
        )
    };
    if read.is_ok() { value != 0 } else { usual }
}

fn write_text(name: PCWSTR, text: &str) {
    let text = HSTRING::from(text);
    let bytes = u32::try_from((text.len() + 1) * 2).unwrap_or_default();
    // SAFETY: an HSTRING ends with a zero, which `bytes` counts. If writing fails,
    // the choice simply lasts until Unhand is closed.
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PLACE,
            name,
            REG_SZ.0,
            Some(text.as_ptr().cast()),
            bytes,
        )
    };
}

fn write_switch(name: PCWSTR, on: bool) {
    let value = u32::from(on);
    // SAFETY: `value` is the four bytes that the last argument promises.
    let _ = unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            PLACE,
            name,
            REG_DWORD.0,
            Some((&raw const value).cast()),
            4,
        )
    };
}
