use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Instant;

use unhand_core::{Action, Guard, Motion, Origin};

/// Nothing but a real mouse can move the pointer.
///
/// Windows calls the eye without saying which eye it means, so these have to
/// live where any call can find them.
pub static HELD: AtomicBool = AtomicBool::new(false);
/// Somebody asked the guard to let a helper in for a while.
pub static RESTING: AtomicBool = AtomicBool::new(false);
/// The last mouse event was sent by a program.
pub static MARKED: AtomicBool = AtomicBool::new(false);
/// The last mouse that Windows named is one that a driver made up.
pub static FAKE: AtomicBool = AtomicBool::new(false);

/// What the eye's own thread keeps to itself.
struct Watch {
    guard: Guard,
    since: Instant,
    alarm: Box<dyn Fn()>,
}

thread_local!(static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) });

/// Starts guarding on this thread.
pub fn begin(alarm: Box<dyn Fn()>) {
    WATCH.set(Some(Watch {
        guard: Guard::default(),
        since: Instant::now(),
        alarm,
    }));
}

/// Weighs one event. The answer says whether it must be stopped.
pub fn must_stop(origin: Origin, motion: Motion) -> bool {
    if RESTING.load(Relaxed) {
        return false;
    }
    if HELD.load(Relaxed) {
        return origin == Origin::Software;
    }
    WATCH.with_borrow_mut(|watch| {
        let Some(watch) = watch else { return false };
        let now = u64::try_from(watch.since.elapsed().as_millis()).unwrap_or(u64::MAX);
        let action = watch.guard.see(origin, motion, now);
        if action == Action::PullThePlug {
            HELD.store(true, Relaxed);
            (watch.alarm)();
        }
        action == Action::PullThePlug
    })
}
