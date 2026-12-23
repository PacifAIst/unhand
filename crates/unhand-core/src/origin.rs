/// Where a mouse event came from. This is the one bit Unhand learns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A mouse or touchpad that somebody is touching.
    Device,
    /// Another program, which is how a remote hand arrives.
    Software,
}

/// What kind of mouse event it was. Never where on the screen it happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    /// The pointer moved.
    Move,
    /// A button went down or up.
    Click,
    /// The wheel turned.
    Scroll,
}
