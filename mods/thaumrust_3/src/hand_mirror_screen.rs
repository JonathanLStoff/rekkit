//! Hand mirror screen (`GuiHandMirror`, `ContainerHandMirror`): one slot that sends what is put in it to the
//! linked mirror. What cannot go stays, and comes back on closing. The price is in `magic_mirror::transport`.

pub const ITEM: &str = "thaumrust_3:magic_hand_mirror";
pub const MENU: &str = "thaumrust_3:magic_hand_mirror";
pub const SHEET: &str = "thaumrust_3:gui/guihandmirror";
pub const SIZE: [f32; 2] = [176.0, 166.0];
pub const SLOT: [f32; 2] = [80.0, 24.0];
/// The first of the player's own slots.
pub const INVENTORY: [f32; 2] = [8.0, 84.0];

/// What the screen does next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step<T> {
    Nothing,
    /// The mirror was put in its own screen.
    Close,
    /// Try to send this, whole.
    Send(T),
}

/// One open screen; `T` is a stack.
#[derive(Clone, Debug)]
pub struct HandMirror<T> {
    /// The mirror that was used, as it is now.
    pub mirror: T,
    pub input: Option<T>,
    /// What the slot held at the last try. The original tries once for each change of the slot, so that a stack
    /// it lacked the vis for does not leave by itself later.
    tried: Option<T>,
}

impl<T: Clone + PartialEq> HandMirror<T> {
    pub fn new(mirror: T) -> Self {
        Self {
            mirror,
            input: None,
            tried: None,
        }
    }

    pub fn step(&mut self) -> Step<T> {
        if self.input.as_ref() == Some(&self.mirror) {
            return Step::Close;
        }
        if self.input == self.tried {
            return Step::Nothing;
        }
        self.tried.clone_from(&self.input);
        self.input.clone().map_or(Step::Nothing, Step::Send)
    }

    /// `sent` is at the other mirror. False if the slot no longer holds it.
    pub fn gone(&mut self, sent: &T) -> bool {
        let same = self.input.as_ref() == Some(sent);
        if same {
            self.input = None;
            self.tried = None;
        }
        same
    }
}

/// How many of `amount` fit on `held` in a slot that takes `limit`.
pub fn fitting(held: u32, limit: u32, amount: u32) -> u32 {
    amount.min(limit.saturating_sub(held))
}

#[cfg(test)]
mod tests {
    use super::*;

    type Stack = (&'static str, u32);
    const MIRROR: Stack = ("mirror to 1,2,3", 1);

    fn with(input: Stack) -> HandMirror<Stack> {
        let mut screen = HandMirror::new(MIRROR);
        screen.input = Some(input);
        screen
    }

    #[test]
    fn an_empty_screen_does_nothing() {
        assert_eq!(HandMirror::new(MIRROR).step(), Step::Nothing);
    }

    #[test]
    fn a_stack_goes_whole_and_the_next_one_too() {
        let mut screen = with(("stone", 64));
        for _ in 0..2 {
            assert_eq!(screen.step(), Step::Send(("stone", 64)));
            assert!(screen.gone(&("stone", 64)));
            assert_eq!(screen.input, None);
            // The same again, before the empty slot was looked at.
            screen.input = Some(("stone", 64));
        }
    }

    #[test]
    fn a_kept_stack_is_tried_again_only_when_the_slot_changes() {
        let mut screen = with(("stone", 64));
        assert_eq!(screen.step(), Step::Send(("stone", 64)));
        assert_eq!(screen.step(), Step::Nothing);
        screen.input = Some(("stone", 16));
        assert_eq!(screen.step(), Step::Send(("stone", 16)));
        screen.input = None;
        assert_eq!(screen.step(), Step::Nothing);
        screen.input = Some(("stone", 16));
        assert_eq!(screen.step(), Step::Send(("stone", 16)));
    }

    #[test]
    fn only_the_mirror_itself_closes_the_screen() {
        assert_eq!(with(MIRROR).step(), Step::Close);
        let other = ("mirror to 4,5,6", 1);
        assert_eq!(with(other).step(), Step::Send(other));
        // Also after it lost its link.
        let mut screen = with(("mirror", 1));
        screen.mirror = ("mirror", 1);
        assert_eq!(screen.step(), Step::Close);
    }

    #[test]
    fn what_changed_meanwhile_is_not_taken() {
        let mut screen = with(("stone", 3));
        assert!(!screen.gone(&("stone", 2)));
        assert_eq!(screen.input, Some(("stone", 3)));
    }

    #[test]
    fn a_slot_takes_up_to_the_limit() {
        for (held, limit, amount, fits) in [(0, 64, 64, 64), (60, 64, 10, 4), (16, 16, 1, 0)] {
            assert_eq!(fitting(held, limit, amount), fits);
        }
    }
}
