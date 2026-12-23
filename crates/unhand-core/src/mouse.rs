/// Whether a mouse is really there.
///
/// Some remote tools install a mouse driver of their own, so that their
/// movements look like a real device. That mouse hangs from nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouse {
    /// Attached to the computer by cable, radio or circuit board.
    Attached,
    /// Created by a driver, with no hardware behind it.
    Fake,
}

impl Mouse {
    /// Decides from the names Windows gives the mouse and everything it hangs from.
    ///
    /// Real hardware always leads back to the computer's own buses, which
    /// Windows lists under `PCI` or `ACPI`. A fake mouse leads straight to
    /// `HTREE`, the top of the tree, even when it pretends to be a USB one.
    /// If the names lead to neither, the answer is `None`: a guess here could
    /// lock someone out of their own computer.
    ///
    /// ```
    /// use unhand_core::Mouse;
    ///
    /// let usb = [r"HID\VID_046D", r"USB\VID_046D", r"USB\ROOT_HUB30", r"PCI\VEN_8086"];
    /// assert_eq!(Mouse::from_ancestry(usb), Some(Mouse::Attached));
    ///
    /// let driver = [r"HID\VID_FEED", r"ROOT\VIRTUALMOUSE\0000", r"HTREE\ROOT\0"];
    /// assert_eq!(Mouse::from_ancestry(driver), Some(Mouse::Fake));
    /// ```
    pub fn from_ancestry<I>(names: I) -> Option<Self>
    where
        I: IntoIterator<Item: AsRef<str>>,
    {
        names
            .into_iter()
            .find_map(|name| match name.as_ref().split('\\').next()? {
                "PCI" | "ACPI" => Some(Self::Attached),
                "HTREE" => Some(Self::Fake),
                _ => None,
            })
    }
}

#[cfg(test)]
mod tests {
    use super::Mouse::{self, Attached, Fake};

    #[test]
    fn real_mice_are_attached() {
        for mouse in [
            &[r"HID\ELAN1200&COL01", r"ACPI\ELAN1200\4&1", r"PCI\VEN_8086"][..],
            &[
                r"HID\{00001812}",
                r"BTHLEDEVICE\{00001812}",
                r"USB\VID_8087",
                r"PCI\VEN_8086",
            ],
            &[
                r"ACPI\PNP0F03\4&1",
                r"ACPI\PNP0A08\0",
                r"ACPI_HAL\PNP0C08\0",
            ],
        ] {
            assert_eq!(Mouse::from_ancestry(mouse), Some(Attached), "{mouse:?}");
        }
    }

    #[test]
    fn mice_made_by_a_driver_are_fake() {
        for mouse in [
            &[r"ROOT\RDP_MOU\0000", r"HTREE\ROOT\0"][..],
            &[
                r"HID\VID_045E",
                r"USB\VID_045E",
                r"ROOT\SYSTEM\0001",
                r"HTREE\ROOT\0",
            ],
        ] {
            assert_eq!(Mouse::from_ancestry(mouse), Some(Fake), "{mouse:?}");
        }
    }

    #[test]
    fn it_never_guesses() {
        for mouse in [
            &[][..],
            &[r"HID\VID_046D"],
            &[r"PCIFAKE\MOUSE", r"USB\VID_046D"],
        ] {
            assert_eq!(Mouse::from_ancestry(mouse), None, "{mouse:?}");
        }
    }
}
