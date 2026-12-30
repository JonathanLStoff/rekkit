//! `/dev/null` (`ItemDevNull`): what may go in and where the block in it is placed.

/// How deep the stack in it may be nested (`DevNullInventory#isItemValidForSlot`).
const DEEPEST: usize = 6;
/// From this depth on, putting it in is an achievement (`checkStack`).
const OVERFLOW: usize = 6;

/// How deep a stack is nested: 1, and one more for each `/dev/null` on the way in, empty or not.
/// `inside` gives what is in a stack: None for anything but a `/dev/null`.
pub fn depth<T>(stack: T, inside: impl Fn(&T) -> Option<Option<T>>) -> usize {
    let mut depth = 1;
    let mut now = stack;
    // The game itself saves nothing nested deeper than 512.
    while depth < 512 {
        match inside(&now) {
            None => break,
            Some(None) => return depth + 1,
            Some(Some(next)) => {
                depth += 1;
                now = next;
            }
        }
    }
    depth
}

pub fn fits(depth: usize) -> bool {
    depth <= DEEPEST
}

pub fn overflows(depth: usize) -> bool {
    depth >= OVERFLOW
}

/// The block that was clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clicked {
    Snow,
    Replaceable,
    Other,
}

/// Where the block goes and the face it is placed by: into snow or a plant that was clicked, else
/// beside the clicked face.
pub fn cell(pos: [i32; 3], face: [i32; 3], clicked: Clicked) -> ([i32; 3], [i32; 3]) {
    match clicked {
        Clicked::Snow => (pos, [0, 1, 0]),
        Clicked::Replaceable => (pos, face),
        Clicked::Other => (std::array::from_fn(|i| pos[i] + face[i]), face),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stack as `n` nested `/dev/null`s, with something in the innermost one or nothing.
    fn deep(nulls: usize, filled: bool) -> usize {
        depth((nulls, filled), |&(left, filled)| match left {
            0 => None,
            1 if !filled => Some(None),
            _ => Some(Some((left - 1, filled))),
        })
    }

    #[test]
    fn each_null_is_a_step_deeper() {
        assert_eq!([deep(0, true), deep(1, false), deep(1, true)], [1, 2, 2]);
        assert_eq!([deep(5, false), deep(5, true)], [6, 6]);
        assert_eq!(deep(9999, true), 512);
    }

    #[test]
    fn six_fit_into_each_other() {
        assert!(fits(deep(5, true)) && !fits(deep(6, false)));
        assert!(!overflows(deep(4, true)) && overflows(deep(5, false)));
    }

    #[test]
    fn the_block_goes_beside_or_into_what_was_clicked() {
        let east = [1, 0, 0];
        let up = [0, 1, 0];
        assert_eq!(cell([5, 6, 7], east, Clicked::Snow), ([5, 6, 7], up));
        assert_eq!(
            cell([5, 6, 7], east, Clicked::Replaceable),
            ([5, 6, 7], east)
        );
        assert_eq!(cell([5, 6, 7], east, Clicked::Other), ([6, 6, 7], east));
    }
}
