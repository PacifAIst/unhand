//! Unhand's real decision code, for the demo on <https://unhand.pages.dev>.
//!
//! The page says what the visitor's mouse did, and [`Guard`] answers exactly as
//! it would on a PC.

use std::cell::RefCell;

use unhand_core::{Action, Guard, Motion, Origin};

thread_local!(static GUARD: RefCell<Guard> = RefCell::default());

/// Starts afresh, for the next visitor or the next hand.
#[unsafe(no_mangle)]
pub extern "C" fn begin() {
    GUARD.take();
}

/// Weighs one mouse event at `now`, in milliseconds, and returns whether to pull the plug.
///
/// `by_software` says whether the visitor is playing the stranger. `motion` is
/// 0 for a movement, 1 for a click and 2 for a turn of the wheel.
#[unsafe(no_mangle)]
pub extern "C" fn see(by_software: bool, motion: u32, now: u32) -> bool {
    let origin = if by_software {
        Origin::Software
    } else {
        Origin::Device
    };
    let motion = match motion {
        0 => Motion::Move,
        1 => Motion::Click,
        _ => Motion::Scroll,
    };
    GUARD.with_borrow_mut(|guard| guard.see(origin, motion, now.into())) == Action::PullThePlug
}

#[cfg(test)]
mod tests {
    use super::{begin, see};

    #[test]
    fn the_page_gets_the_same_answers_as_a_pc() {
        assert!(
            (0..50).all(|now| !see(false, 1, now)),
            "her own clicks go through"
        );
        begin();
        assert!(see(true, 1, 60), "his first click does not");
    }
}
