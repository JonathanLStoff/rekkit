pub const MAIN: &str = "main";

const BAG: usize = 36;

pub trait Bag {
    type Stack;

    fn is_free(&self, slot: usize) -> bool;
    fn holds(&self, slot: usize, stack: &Self::Stack) -> bool;
    fn swap(&mut self, slot: usize, stack: Self::Stack)
        -> Result<Option<Self::Stack>, Self::Stack>;
}

pub fn restore<B: Bag>(saved: Vec<(usize, B::Stack)>, bag: &mut B) -> Vec<B::Stack> {
    let mut homeless = Vec::new();
    for (slot, stack) in saved {
        if bag.holds(slot, &stack) {
            continue;
        }
        match bag.swap(slot, stack) {
            Ok(before) => homeless.extend(before),
            Err(stack) => homeless.push(stack),
        }
    }
    let mut left = Vec::new();
    for mut stack in homeless {
        let mut free = (0..BAG)
            .filter(|&slot| bag.is_free(slot))
            .collect::<Vec<_>>();
        free.reverse();
        loop {
            let Some(slot) = free.pop() else {
                left.push(stack);
                break;
            };
            match bag.swap(slot, stack) {
                Ok(before) => {
                    left.extend(before);
                    break;
                }
                Err(refused) => stack = refused,
            }
        }
    }
    left
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    All,
    Slot(usize),
}

impl Wanted {
    pub fn parse(index: Option<&str>) -> Option<Self> {
        match index.map(str::parse::<i32>) {
            None => Some(Self::All),
            Some(Ok(slot)) => Some(Self::Slot(usize::try_from(slot).unwrap_or(usize::MAX))),
            Some(Err(_)) => None,
        }
    }

    pub fn of<S>(self, saved: Vec<(usize, S)>) -> Option<Vec<S>> {
        let mut stacks = saved.into_iter();
        match self {
            Self::All => Some(stacks.map(|(_, stack)| stack).collect()),
            Self::Slot(wanted) => stacks
                .find(|&(slot, _)| slot == wanted)
                .map(|(_, stack)| vec![stack]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Player(Vec<Option<&'static str>>);

    impl Player {
        fn new(carried: &[(usize, &'static str)]) -> Self {
            let mut slots = vec![None; 41];
            for &(slot, stack) in carried {
                slots[slot] = Some(stack);
            }
            Self(slots)
        }

        fn carried(&self) -> Vec<(usize, &'static str)> {
            let slots = self.0.iter().enumerate();
            slots
                .filter_map(|(at, stack)| Some((at, (*stack)?)))
                .collect()
        }
    }

    impl Bag for Player {
        type Stack = &'static str;

        fn is_free(&self, slot: usize) -> bool {
            self.0[slot].is_none()
        }

        fn holds(&self, slot: usize, stack: &&'static str) -> bool {
            self.0.get(slot).is_some_and(|there| there == &Some(*stack))
        }

        fn swap(
            &mut self,
            slot: usize,
            stack: &'static str,
        ) -> Result<Option<&'static str>, &'static str> {
            match self.0.get_mut(slot) {
                Some(place) if slot != 10 && (!(36..40).contains(&slot) || stack == "helmet") => {
                    Ok(place.replace(stack))
                }
                _ => Err(stack),
            }
        }
    }

    #[test]
    fn everything_comes_back_to_its_slot() {
        let saved = vec![(0, "sword"), (35, "dirt"), (39, "helmet"), (40, "shield")];
        let mut player = Player::new(&[]);
        assert!(restore(saved.clone(), &mut player).is_empty());
        assert_eq!(player.carried(), saved);
    }

    #[test]
    fn a_second_time_changes_nothing() {
        let saved = vec![(0, "sword"), (35, "dirt"), (39, "helmet")];
        let mut player = Player::new(&[(4, "bread")]);
        for _ in 0..2 {
            assert!(restore(saved.clone(), &mut player).is_empty());
            let now = [&[saved[0], (4, "bread")], &saved[1..]].concat();
            assert_eq!(player.carried(), now);
        }
    }

    #[test]
    fn what_the_player_carries_by_now_moves_on() {
        let mut player = Player::new(&[(0, "stick"), (1, "bread")]);
        let left = restore(vec![(0, "sword")], &mut player);
        assert!(left.is_empty());
        let expected = [(0, "sword"), (1, "bread"), (2, "stick")];
        assert_eq!(player.carried(), expected);
    }

    #[test]
    fn what_has_no_room_is_given_back() {
        let full: Vec<_> = (0..36).map(|slot| (slot, "stick")).collect();
        let full = [&full[..10], &full[11..]].concat();
        let mut player = Player::new(&full);
        let left = restore(vec![(0, "sword"), (36, "dirt"), (200, "bone")], &mut player);
        assert_eq!(left, ["stick", "dirt", "bone"]);
        assert_eq!(player.carried()[0], (0, "sword"));
    }

    #[test]
    fn a_slot_that_refuses_is_passed_over() {
        let mut full: Vec<_> = (0..36).map(|slot| (slot, "stick")).collect();
        full.retain(|&(slot, _)| slot != 10 && slot != 20);
        let mut player = Player::new(&full);
        assert!(restore(vec![(0, "sword")], &mut player).is_empty());
        assert_eq!(player.0[20], Some("stick"));
        assert_eq!(player.0[10], None);
    }

    #[test]
    fn a_slot_named_twice_loses_nothing() {
        let mut player = Player::new(&[]);
        assert!(restore(vec![(5, "a"), (5, "b")], &mut player).is_empty());
        assert_eq!(player.carried(), [(0, "a"), (5, "b")]);
    }

    #[test]
    fn one_slot_or_all_of_them() {
        let saved = vec![(0, "sword"), (7, "dirt")];
        let wanted = |index| Wanted::parse(index).unwrap().of(saved.clone());
        assert_eq!(wanted(None), Some(vec!["sword", "dirt"]));
        assert_eq!(wanted(Some("7")), Some(vec!["dirt"]));
        for empty in ["1", "-1", "4000"] {
            assert_eq!(wanted(Some(empty)), None);
        }
        for no_number in ["", "x", "1.5", "99999999999"] {
            assert_eq!(Wanted::parse(Some(no_number)), None);
        }
    }
}
