use crate::aspects::aspect::Aspect;
use crate::aspects::list::AspectList;

const SPACING: i32 = 18;

pub fn shows(shift: bool, display_aspects: bool) -> bool {
    shift != display_aspects
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub aspect: Aspect,
    pub amount: i32,
    pub at: [i32; 2],
}

pub fn unit(gui_scale_option: u32) -> i32 {
    if gui_scale_option == 1 { 2 } else { 1 }
}

pub fn row(aspects: &AspectList, mouse: [f32; 2], unit: i32) -> Vec<Shown> {
    let [x, y] = mouse.map(|v| v as i32);
    let left = (x + 17) / unit;
    let top = (y + 7) / unit - if unit == 1 { 33 } else { 25 };
    let sorted = aspects.sorted_by_name().into_iter();
    sorted
        .zip(0..)
        .map(|((aspect, amount), index)| Shown {
            aspect,
            amount,
            at: [left + index * SPACING, top],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> AspectList {
        let mut list = AspectList::new();
        list.add(Aspect::Weapon, 10).add(Aspect::Crystal, 8);
        list.add(Aspect::Metal, 1);
        list
    }

    #[test]
    fn shift_shows_them_and_hides_them_with_the_option_on() {
        assert!(shows(true, false));
        assert!(!shows(false, false));
        assert!(shows(false, true));
        assert!(!shows(true, true));
    }

    #[test]
    fn icons_stand_right_of_the_cursor_18_apart() {
        let places: Vec<_> = row(&list(), [141.9, 63.5], 1)
            .iter()
            .map(|shown| shown.at)
            .collect();
        assert_eq!(places, [[158, 37], [176, 37], [194, 37]]);
    }

    #[test]
    fn icons_are_sorted_by_name_and_keep_their_amounts() {
        let shown = row(&list(), [0.0, 0.0], 1);
        assert_eq!(shown.len(), 3);
        assert!(shown.is_sorted_by(|a, b| a.aspect.name() < b.aspect.name()));
        for one in shown {
            assert_eq!(one.amount, list().amount(one.aspect));
        }
    }

    #[test]
    fn at_gui_scale_1_they_are_twice_as_large() {
        assert_eq!([0, 1, 2, 3].map(unit), [1, 2, 1, 1]);
        let shown = row(&list(), [140.0, 101.0], 2);

        assert_eq!(shown[0].at, [78, 29]);
        assert_eq!(shown[1].at, [96, 29]);
    }

    #[test]
    fn nothing_for_an_item_without_aspects() {
        assert!(row(&AspectList::new(), [50.0, 50.0], 1).is_empty());
    }
}
