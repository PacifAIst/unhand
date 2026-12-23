use crate::{Motion, Origin};

/// A program may jump the pointer once, to a default button for example. This
/// many moves in one go is no longer a jump but a hand.
const HAND: u8 = 8;

/// Moves further apart than this, in milliseconds, belong to separate gestures.
const PAUSE: u64 = 1_000;

/// Her hand counts as being on the mouse for this long after a real event.
const NEAR: u64 = 5_000;

/// What to do after a mouse event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Action {
    /// Nothing is wrong.
    LetThrough,
    /// A stranger's hand is on the mouse: cut this PC's network now.
    PullThePlug,
}

/// Notices when a stranger's hand is on the mouse.
///
/// ```
/// use unhand_core::{Action, Guard, Motion, Origin};
///
/// let mut guard = Guard::default();
/// assert_eq!(guard.see(Origin::Device, Motion::Click, 0), Action::LetThrough);
/// assert_eq!(guard.see(Origin::Software, Motion::Move, 1), Action::LetThrough);
/// assert_eq!(guard.see(Origin::Software, Motion::Click, 2), Action::PullThePlug);
/// ```
#[derive(Clone, Debug, Default)]
pub struct Guard {
    /// How many moves in a row a program has made, and when it made the last one.
    moves: u8,
    his: Option<u64>,
    /// When a real mouse was last used.
    hers: Option<u64>,
}

impl Guard {
    /// Weighs one mouse event that happened at `now`, in milliseconds.
    pub fn see(&mut self, origin: Origin, motion: Motion, now: u64) -> Action {
        let is_a_stranger = match (origin, motion) {
            (Origin::Device, _) => {
                self.hers = Some(now);
                false
            }
            (Origin::Software, Motion::Move) => self.is_a_hand(now),
            (Origin::Software, Motion::Click) => !self.is_her_side_button(now),
            // The programs that come with many mice scroll like this, and nobody
            // empties an account by scrolling.
            (Origin::Software, Motion::Scroll) => false,
        };
        if is_a_stranger {
            self.moves = 0;
            Action::PullThePlug
        } else {
            Action::LetThrough
        }
    }

    fn is_a_hand(&mut self, now: u64) -> bool {
        if self.his.is_none_or(|his| now.saturating_sub(his) > PAUSE) {
            self.moves = 0;
        }
        self.his = Some(now);
        self.moves += 1;
        self.moves >= HAND
    }

    /// Some mice bring a program that clicks for them, once a side button is set
    /// to do that. It clicks where she has just put the pointer. A stranger's
    /// click follows a move of his own, or comes while her mouse lies still.
    fn is_her_side_button(&self, now: u64) -> bool {
        let is_within = |moment: Option<u64>, time| {
            moment.is_some_and(|moment| now.saturating_sub(moment) <= time)
        };
        is_within(self.hers, NEAR) && !is_within(self.his, PAUSE) && self.his < self.hers
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{LetThrough, PullThePlug};
    use Motion::{Click, Move, Scroll};
    use Origin::{Device, Software};

    #[test]
    fn her_own_mouse_is_never_stopped() {
        let mut guard = Guard::default();
        for now in 0..10_000 {
            for motion in [Move, Click, Scroll] {
                assert_eq!(guard.see(Device, motion, now), LetThrough);
            }
        }
    }

    #[test]
    fn a_click_out_of_nowhere_pulls_the_plug_at_once() {
        assert_eq!(Guard::default().see(Software, Click, 0), PullThePlug);

        let mut guard = Guard::default();
        assert_eq!(guard.see(Device, Move, 0), LetThrough);
        assert_eq!(guard.see(Software, Click, 6_000), PullThePlug);
    }

    #[test]
    fn a_click_after_a_move_of_his_own_pulls_the_plug_at_once() {
        let mut guard = Guard::default();
        assert_eq!(guard.see(Device, Move, 0), LetThrough);
        assert_eq!(guard.see(Software, Move, 10), LetThrough);
        assert_eq!(guard.see(Software, Click, 3_000), PullThePlug);

        // It doesn't help him that she moves the mouse in between.
        assert_eq!(guard.see(Software, Move, 10_000), LetThrough);
        assert_eq!(guard.see(Device, Move, 10_001), LetThrough);
        assert_eq!(guard.see(Software, Click, 10_002), PullThePlug);
    }

    #[test]
    fn a_side_button_that_clicks_is_hers() {
        let mut guard = Guard::default();
        for now in (0..100_000).step_by(1_000) {
            assert_eq!(guard.see(Device, Move, now), LetThrough);
            assert_eq!(guard.see(Software, Click, now + 900), LetThrough);
        }
    }

    #[test]
    fn scrolling_alone_is_never_stopped() {
        let mut guard = Guard::default();
        for now in 0..10_000 {
            assert_eq!(guard.see(Software, Scroll, now), LetThrough);
        }
    }

    #[test]
    fn a_remote_drag_pulls_the_plug_on_the_eighth_move() {
        let mut guard = Guard::default();
        for now in 0..7 {
            assert_eq!(guard.see(Software, Move, now * 10), LetThrough);
        }
        assert_eq!(guard.see(Software, Move, 70), PullThePlug);
    }

    #[test]
    fn single_jumps_never_add_up() {
        let mut guard = Guard::default();
        for jump in 0..1_000 {
            assert_eq!(guard.see(Software, Move, jump * 1_500), LetThrough);
        }
    }

    #[test]
    fn her_moving_the_mouse_does_not_hide_him() {
        let mut guard = Guard::default();
        for now in 0..7 {
            assert_eq!(guard.see(Software, Move, now * 10), LetThrough);
            assert_eq!(guard.see(Device, Move, now * 10 + 5), LetThrough);
        }
        assert_eq!(guard.see(Software, Move, 70), PullThePlug);
    }

    #[test]
    fn he_is_stopped_again_if_he_comes_back() {
        let mut guard = Guard::default();
        for _ in 0..3 {
            assert_eq!(guard.see(Software, Click, 0), PullThePlug);
        }
    }
}
