//! Question two: is the mouse that sent this event really there?

use std::collections::HashMap;
use std::ffi::c_void;
use std::iter::successors;

use unhand_core::Mouse;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Device_IDW, CM_Get_Parent, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS,
    MAX_DEVICE_ID_LEN,
};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_HEADER,
    RIDEV_INPUTSINK, RIDI_DEVICENAME, RegisterRawInputDevices,
};
use windows::core::{PCWSTR, Result};

/// "Generic desktop, mouse" in the numbering that every USB device uses.
const MOUSE: (u16, u16) = (0x01, 0x02);

/// Asks Windows to tell `window` which mouse each event came from.
pub fn follow(window: HWND) -> Result<()> {
    let mice = RAWINPUTDEVICE {
        usUsagePage: MOUSE.0,
        usUsage: MOUSE.1,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: window,
    };
    // SAFETY: `mice` is a complete RAWINPUTDEVICE and its size is passed with it.
    unsafe { RegisterRawInputDevices(&[mice], size::<RAWINPUTDEVICE>()) }
}

/// Remembers which mice are real, so that each one is looked up only once.
#[derive(Default)]
pub struct Mice(HashMap<isize, Option<Mouse>>);

impl Mice {
    /// The mouse behind an event, or `None` if Windows doesn't say.
    pub fn behind(&mut self, input: HRAWINPUT) -> Option<Mouse> {
        let device = device_of(input).filter(|device| !device.is_invalid())?;
        *self
            .0
            .entry(device.0 as isize)
            .or_insert_with(|| Mouse::from_ancestry(successors(name_of(device), Name::parent)))
    }
}

/// Reads which device sent an event. `RID_HEADER` asks for the header alone, so
/// Windows never hands over how far the mouse moved.
fn device_of(input: HRAWINPUT) -> Option<HANDLE> {
    const SIZE: u32 = size::<RAWINPUTHEADER>();
    let mut header = RAWINPUTHEADER::default();
    let mut size = SIZE;
    let out = (&raw mut header).cast::<c_void>();
    // SAFETY: `out` points at `size` writable bytes, exactly one header.
    let read = unsafe { GetRawInputData(input, RID_HEADER, Some(out), &raw mut size, SIZE) };
    (read == SIZE).then_some(header.hDevice)
}

/// Asks for a device's name, such as `HID\VID_046D&PID_C52B\7&2A`.
fn name_of(device: HANDLE) -> Option<Name> {
    let mut length = 0;
    // SAFETY: with no buffer, Windows only writes the length it needs.
    unsafe { GetRawInputDeviceInfoW(Some(device), RIDI_DEVICENAME, None, &raw mut length) };
    let mut path = vec![0_u16; length as usize];
    let out = path.as_mut_ptr().cast::<c_void>();
    // SAFETY: `out` points at `length` writable characters, as Windows just asked for.
    unsafe { GetRawInputDeviceInfoW(Some(device), RIDI_DEVICENAME, Some(out), &raw mut length) };
    Name::from_path(&text(&path))
}

/// A device in Windows' own list, with its name.
struct Name {
    node: u32,
    name: String,
}

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.name
    }
}

impl Name {
    /// Raw input writes `\\?\HID#VID_046D#7&2A#{class}` for `HID\VID_046D\7&2A`.
    fn from_path(path: &str) -> Option<Self> {
        let name = path
            .strip_prefix(r"\\?\")?
            .rsplit_once('#')?
            .0
            .replace('#', r"\");
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let mut node = 0;
        // SAFETY: `wide` ends with a zero and outlives the call.
        let found = unsafe {
            CM_Locate_DevNodeW(
                &raw mut node,
                PCWSTR(wide.as_ptr()),
                CM_LOCATE_DEVNODE_NORMAL,
            )
        };
        (found == CR_SUCCESS).then_some(Self { node, name })
    }

    /// Whatever this device hangs from: a hub, a radio, the main board.
    fn parent(&self) -> Option<Self> {
        let mut node = 0;
        // SAFETY: `self.node` came from Windows, and `node` is writable.
        let found = unsafe { CM_Get_Parent(&raw mut node, self.node, 0) };
        let mut name = [0_u16; MAX_DEVICE_ID_LEN as usize + 1];
        // SAFETY: `name` has room for the longest name Windows gives a device.
        let named = unsafe { CM_Get_Device_IDW(node, &mut name, 0) };
        (found == CR_SUCCESS && named == CR_SUCCESS).then(|| Self {
            node,
            name: text(&name),
        })
    }
}

fn text(wide: &[u16]) -> String {
    let end = wide
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}

/// Windows wants sizes in 32 bits.
#[expect(
    clippy::cast_possible_truncation,
    reason = "these types are a few bytes long"
)]
const fn size<T>() -> u32 {
    size_of::<T>() as u32
}
