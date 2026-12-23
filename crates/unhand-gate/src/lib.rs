//! The gate: it cuts this PC off the network, and gives it back.
//!
//! Every packet that enters or leaves a Windows PC passes the Windows Filtering
//! Platform. A [`Cut`] closes all of its doors at once, as if somebody had
//! pulled the plug, except the one the PC uses to talk to itself.
//!
//! The network comes back when the [`Cut`] is dropped. It also comes back if
//! Unhand crashes, because Windows forgets the rules of a program that ends.
//!
//! This is the only thing Unhand can do with a network. It has no code to use one.

#![cfg(windows)]

use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Foundation::{HANDLE, WIN32_ERROR};
use windows::Win32::NetworkManagement::WindowsFilteringPlatform::{
    FWP_ACTION_BLOCK, FWP_CONDITION_FLAG_IS_LOOPBACK, FWP_CONDITION_VALUE0, FWP_CONDITION_VALUE0_0,
    FWP_MATCH_FLAGS_NONE_SET, FWP_UINT32, FWPM_ACTION0, FWPM_CONDITION_FLAGS, FWPM_DISPLAY_DATA0,
    FWPM_FILTER_CONDITION0, FWPM_FILTER_FLAG_CLEAR_ACTION_RIGHT, FWPM_FILTER0,
    FWPM_LAYER_ALE_AUTH_CONNECT_V4, FWPM_LAYER_ALE_AUTH_CONNECT_V6,
    FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4, FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6,
    FWPM_LAYER_INBOUND_IPPACKET_V4, FWPM_LAYER_INBOUND_IPPACKET_V6,
    FWPM_LAYER_OUTBOUND_IPPACKET_V4, FWPM_LAYER_OUTBOUND_IPPACKET_V6, FWPM_SESSION_FLAG_DYNAMIC,
    FWPM_SESSION0, FWPM_SUBLAYER0, FwpmEngineClose0, FwpmEngineOpen0, FwpmFilterAdd0,
    FwpmSubLayerAdd0, FwpmTransactionBegin0, FwpmTransactionCommit0,
};
use windows::Win32::System::Rpc::RPC_C_AUTHN_WINNT;
use windows::core::{Error, GUID, PCWSTR, PWSTR, Result};

/// Every door: packets out and in, and connections made and accepted, both in
/// the old numbering of the internet and in the new one.
const DOORS: [GUID; 8] = [
    FWPM_LAYER_OUTBOUND_IPPACKET_V4,
    FWPM_LAYER_OUTBOUND_IPPACKET_V6,
    FWPM_LAYER_INBOUND_IPPACKET_V4,
    FWPM_LAYER_INBOUND_IPPACKET_V6,
    FWPM_LAYER_ALE_AUTH_CONNECT_V4,
    FWPM_LAYER_ALE_AUTH_CONNECT_V6,
    FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4,
    FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6,
];

/// The name under which Windows files Unhand's rules. The first number goes up
/// with every cut, so that a new one never meets the rules of the last.
const RULES: GUID = GUID::from_u128(0x7e2b_6c1d_9a54_4f0e_8d13_75c0_a6e4_b219);
static CUTS: AtomicU32 = AtomicU32::new(0);

/// This PC is off the network for as long as this value lives.
#[must_use = "the network comes back as soon as this is dropped"]
#[derive(Debug)]
pub struct Cut {
    session: HANDLE,
    rules: GUID,
}

impl Cut {
    /// Cuts the network now.
    ///
    /// # Errors
    ///
    /// Fails if Windows refuses, which it does unless Unhand runs as administrator.
    pub fn now() -> Result<Self> {
        let cut = Self::open()?;
        // SAFETY: the session is open. All the rules below take effect together.
        check(unsafe { FwpmTransactionBegin0(cut.session, 0) })?;
        cut.make_room()?;
        for door in DOORS {
            cut.close(door)?;
        }
        // SAFETY: the session is open and the rules above belong to it.
        check(unsafe { FwpmTransactionCommit0(cut.session) })?;
        Ok(cut)
    }

    /// Opens a dynamic session. Windows drops its rules when it closes or when this program ends.
    fn open() -> Result<Self> {
        let session = FWPM_SESSION0 {
            flags: FWPM_SESSION_FLAG_DYNAMIC,
            ..FWPM_SESSION0::default()
        };
        let mut engine = HANDLE::default();
        // SAFETY: `session` is complete, `engine` is writable, and both outlive the call.
        let opened = unsafe {
            FwpmEngineOpen0(
                PCWSTR::null(),
                RPC_C_AUTHN_WINNT,
                None,
                Some(&raw const session),
                &raw mut engine,
            )
        };
        let rules = GUID {
            data1: RULES.data1.wrapping_add(CUTS.fetch_add(1, Relaxed)),
            ..RULES
        };
        check(opened).map(|()| Self {
            session: engine,
            rules,
        })
    }

    /// Makes a group for the rules that is asked before everybody else's.
    fn make_room(&self) -> Result<()> {
        let mut name = wide("Unhand");
        let group = FWPM_SUBLAYER0 {
            subLayerKey: self.rules,
            displayData: called(&mut name),
            weight: u16::MAX,
            ..FWPM_SUBLAYER0::default()
        };
        // SAFETY: `group` and the name it points to outlive the call.
        check(unsafe { FwpmSubLayerAdd0(self.session, &raw const group, None) })
    }

    /// Lets nothing through one door, except what the PC sends to itself.
    fn close(&self, door: GUID) -> Result<()> {
        let mut name = wide("Unhand: a stranger was moving the mouse");
        let mut from_outside = FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_FLAGS,
            matchType: FWP_MATCH_FLAGS_NONE_SET,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_UINT32,
                Anonymous: FWP_CONDITION_VALUE0_0 {
                    uint32: FWP_CONDITION_FLAG_IS_LOOPBACK,
                },
            },
        };
        let rule = FWPM_FILTER0 {
            displayData: called(&mut name),
            flags: FWPM_FILTER_FLAG_CLEAR_ACTION_RIGHT,
            layerKey: door,
            subLayerKey: self.rules,
            numFilterConditions: 1,
            filterCondition: &raw mut from_outside,
            action: FWPM_ACTION0 {
                r#type: FWP_ACTION_BLOCK,
                ..FWPM_ACTION0::default()
            },
            ..FWPM_FILTER0::default()
        };
        // SAFETY: `rule` and everything it points to outlive the call.
        check(unsafe { FwpmFilterAdd0(self.session, &raw const rule, None, None) })
    }
}

impl Drop for Cut {
    fn drop(&mut self) {
        // SAFETY: the session came from FwpmEngineOpen0 and is closed only here.
        unsafe { FwpmEngineClose0(self.session) };
    }
}

/// These calls answer with a number, and zero means that all is well.
fn check(answer: u32) -> Result<()> {
    if answer == 0 {
        Ok(())
    } else {
        Err(Error::from(WIN32_ERROR(answer)))
    }
}

/// Windows wants a name on every rule, for whoever lists them later.
fn called(name: &mut [u16]) -> FWPM_DISPLAY_DATA0 {
    FWPM_DISPLAY_DATA0 {
        name: PWSTR(name.as_mut_ptr()),
        description: PWSTR(ptr::null_mut()),
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}
