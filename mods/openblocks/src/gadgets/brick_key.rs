//! The key that makes a player drop a brick (`KeyInputHandler`), and what it tells the server.

use crate::base::config::settings;

/// `PlayerActionEvent.Type.BOO`, the only action there is.
const BOO: u8 = 0;

pub fn write() -> Vec<u8> {
    vec![BOO]
}

/// Whether the bytes, which any client may send, are the action.
pub fn read(bytes: &[u8]) -> bool {
    bytes == [BOO]
}

/// Whether the key does anything (`isNastyStuffAllowed`).
pub fn allowed(in_screen: bool) -> bool {
    let settings = settings();
    let fun = &settings.tomfoolery;
    may(fun.we_are_serious_people, fun.do_it_while_typing, in_screen)
}

fn may(serious: bool, while_typing: bool, in_screen: bool) -> bool {
    !serious && (while_typing || !in_screen)
}

/// One action for each press, however long the key stays down.
#[derive(Debug, Default)]
pub struct Key {
    down: bool,
}

impl Key {
    pub const fn new() -> Self {
        Self { down: false }
    }

    /// The key as it is now: whether it was just pressed.
    pub fn pressed(&mut self, down: bool) -> bool {
        let before = std::mem::replace(&mut self.down, down);
        down && !before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn once_for_each_press() {
        let mut key = Key::new();
        let seen = [true, true, false, true].map(|down| key.pressed(down));
        assert_eq!(seen, [true, false, false, true]);
    }

    #[test]
    fn never_among_serious_people() {
        assert!(!may(true, true, false));
        assert!(may(false, false, false));
        assert!(!may(false, false, true));
        assert!(may(false, true, true));
    }

    #[test]
    fn only_the_one_action_is_read() {
        assert!(read(&write()));
        assert!(!read(&[]) && !read(&[1]) && !read(&[0, 0]));
    }
}
