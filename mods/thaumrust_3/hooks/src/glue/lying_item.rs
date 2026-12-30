//! Taking a dropped item out of the world, once.
//!
//! The engine only marks a discarded item and drops it from its lists after the next pass over the items. In that
//! pass the item still merges: one that was melted gave its count to its neighbour, and was melted again with it.
//! An item nobody may ever pick up merges with none, so it becomes that first.

use mod_api::*;

/// `ItemEntity.setNeverPickUp`.
const NEVER: i32 = i16::MAX as i32;

/// The items of a world, as far as [`take_out`] needs them.
trait Items<Id: Copy> {
    /// How many it holds; none for one that was removed.
    fn count(&self, item: Id) -> Option<u32>;
    fn delay(&self, item: Id) -> Option<i32>;
    fn set_delay(&mut self, item: Id, ticks: i32) -> bool;
    fn discard(&mut self, item: Id) -> bool;
}

struct InGame<'a>(&'a mut dyn ServerHost);

impl Items<ItemEntityRef> for InGame<'_> {
    fn count(&self, item: ItemEntityRef) -> Option<u32> {
        if item.entity().is_alive(&*self.0) != Some(true) {
            return None;
        }
        item.stack(&*self.0).map(|stack| stack.count())
    }

    fn delay(&self, item: ItemEntityRef) -> Option<i32> {
        item.pickup_delay(&*self.0)
    }

    fn set_delay(&mut self, item: ItemEntityRef, ticks: i32) -> bool {
        item.set_pickup_delay(self.0, ticks)
    }

    fn discard(&mut self, item: ItemEntityRef) -> bool {
        item.entity().discard(self.0)
    }
}

/// Removes a dropped item whose stack someone takes. False, with nothing changed, if it is gone or empty or cannot
/// be removed: then nothing may be made of its stack.
#[must_use = "the stack may only be used if the item is gone"]
pub fn remove(host: &mut dyn ServerHost, item: ItemEntityRef) -> bool {
    take_out(&mut InGame(host), item)
}

fn take_out<Id: Copy>(items: &mut impl Items<Id>, item: Id) -> bool {
    if items.count(item).is_none_or(|count| count == 0) {
        return false;
    }
    let Some(delay) = items.delay(item) else {
        return false;
    };
    if !items.set_delay(item, NEVER) {
        return false;
    }
    let gone = items.discard(item);
    if !gone {
        items.set_delay(item, delay);
    }
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Item {
        count: u32,
        delay: i32,
        marked: bool,
    }

    /// Items on one spot, which the engine keeps, marked, for one more pass after they are discarded.
    struct World {
        items: Vec<Option<Item>>,
        refuses: bool,
    }

    impl World {
        fn of(counts: &[u32]) -> Self {
            let item = |&count: &u32| {
                Some(Item {
                    count,
                    delay: 0,
                    marked: false,
                })
            };
            Self {
                items: counts.iter().map(item).collect(),
                refuses: false,
            }
        }

        fn item(&mut self, at: usize) -> &mut Item {
            self.items[at].as_mut().unwrap()
        }

        fn merges(&self, at: usize) -> bool {
            self.items[at]
                .as_ref()
                .is_some_and(|item| item.delay != NEVER)
        }

        /// The engine's pass (`merge_with_neighbours`, which does not ask for the mark), then its sweep.
        fn pass(&mut self) {
            for from in 0..self.items.len() {
                let to = (0..self.items.len()).find(|&to| to != from && self.merges(to));
                if let Some(to) = to.filter(|_| self.merges(from)) {
                    let given = self.items[from].take().unwrap().count;
                    self.item(to).count += given;
                }
            }
            for item in &mut self.items {
                item.take_if(|item| item.marked);
            }
        }

        fn melt(&mut self, at: usize) -> u32 {
            let count = self.count(at).unwrap_or(0);
            if take_out(self, at) { count } else { 0 }
        }
    }

    impl Items<usize> for World {
        fn count(&self, at: usize) -> Option<u32> {
            let item = self.items[at].as_ref()?;
            (!item.marked).then_some(item.count)
        }

        fn delay(&self, at: usize) -> Option<i32> {
            Some(self.items[at].as_ref()?.delay)
        }

        fn set_delay(&mut self, at: usize, ticks: i32) -> bool {
            self.item(at).delay = ticks;
            true
        }

        fn discard(&mut self, at: usize) -> bool {
            if !self.refuses {
                self.item(at).marked = true;
            }
            !self.refuses
        }
    }

    #[test]
    fn a_melted_item_gives_nothing_to_its_neighbour() {
        // The first falls in a tick before the others, as in a game run where three melted as four.
        let mut world = World::of(&[1, 1, 1]);
        let mut melted = world.melt(0);
        world.pass();
        for at in 0..3 {
            melted += world.melt(at);
        }
        world.pass();
        assert_eq!(melted, 3);
        assert!(world.items.iter().all(Option::is_none));
    }

    #[test]
    fn an_item_that_merged_into_another_melts_only_there() {
        // Both touched it, then one merged into the other before the crucible's turn.
        let mut world = World::of(&[1, 2]);
        world.pass();
        assert_eq!(world.melt(0) + world.melt(1), 3);
    }

    #[test]
    fn none_is_taken_twice_or_empty() {
        let mut world = World::of(&[5, 0]);
        assert_eq!(world.melt(0), 5);
        assert!(!take_out(&mut world, 0));
        assert!(!take_out(&mut world, 1));
        assert_eq!(world.item(1).delay, 0);
    }

    #[test]
    fn one_that_stays_can_still_be_picked_up() {
        let mut world = World::of(&[5]);
        world.item(0).delay = 7;
        world.refuses = true;
        assert!(!take_out(&mut world, 0));
        assert_eq!(world.item(0).delay, 7);
        assert_eq!(world.count(0), Some(5));
    }
}
