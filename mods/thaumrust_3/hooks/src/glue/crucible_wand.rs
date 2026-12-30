use mod_api::*;
use rekkit_core::util::XorShift64;
use rekkit_hooks::Game;
use tc::recipes::crucible_choice::craft;
use tc::research::known::Known;
use tc::research::list::ResearchList;
use tc::research::notes::{Craft, Note, crucible_craft, experiment, experiment_chance};

use super::blocks::crucible;
use super::items::research_items;
use super::named_item::named_item;
use super::{config, recipe_types, research};

const NOT_RECORDED: &str = "Your discover something, but you can't record your findings!";
const LEARNT: &str = "You've learned something new!";

pub fn vis_cost(game: &mut Game, pos: [i32; 3]) -> Option<u32> {
    let held = crucible::get(game, pos)?;
    let book = recipe_types::server_book(&*game.host);
    Some(craft(book.crucible_recipes(), held.aspects()).map_or(0, |made| made.vis))
}

pub fn perform(game: &mut Game, pos: [i32; 3], player: PlayerRef) -> bool {
    let Some(held) = crucible::get(game, pos) else {
        return false;
    };
    let book = recipe_types::server_book(&*game.host);
    let Some(made) = craft(book.crucible_recipes(), held.aspects()) else {
        return crucible::spill(game, pos, None);
    };
    let count = made.output.count;
    if succeeds(game, player, &made.recipe.research, count) {
        let item = named_item(&*game.host, &made.output.item_id);
        match item.and_then(|item| ItemStack::new(item, 1)) {
            Some(item) => crucible::eject(game, player.entity(), pos, &item, count),
            None => log::error!("no item {} for a crucible recipe", made.output.item_id),
        }
    }
    crucible::spill(game, pos, Some(made.left))
}

#[derive(Debug, PartialEq)]
enum Attempt {
    Known,
    Refused,

    NotRecorded,

    Failed {
        loose: Option<Note>,
    },

    Learnt {
        slot: Option<u32>,
        note: Note,
        item: bool,
    },
}

fn attempt(
    list: &ResearchList,
    known: &Known,
    key: &str,
    chance: u32,
    notes: impl FnOnce() -> Option<(Option<u32>, Note)>,
    rng: &mut XorShift64,
) -> Attempt {
    match crucible_craft(list, known, key) {
        Craft::Known => return Attempt::Known,
        Craft::Refused => return Attempt::Refused,
        Craft::Experiment => {}
    }
    let Some((slot, mut note)) = notes() else {
        return Attempt::NotRecorded;
    };
    let done = experiment(list, &mut note, chance, rng);
    if !done.progressed {
        let loose = slot.is_none().then_some(note);
        return Attempt::Failed { loose };
    }
    let item = done.gives_item(rng);
    Attempt::Learnt { slot, note, item }
}

fn succeeds(game: &mut Game, player: PlayerRef, key: &str, count: u32) -> bool {
    let list = research::list(&*game.host);
    let known = research::known(game.host, player.uuid());
    let base = config::current(game.host.config_files()).base_exp_chance;
    let chance = experiment_chance(u32::try_from(base).unwrap_or(0), count);
    let level = game.level;
    let seed = level.with_random(game.host, |random| random.next_long());
    let mut rng = XorShift64::new(seed.unwrap_or(1) as u64);
    let notes = || research_items::find_or_write(game.host, player, key);
    match attempt(&list, &known, key, chance, notes, &mut rng) {
        Attempt::Known => true,
        Attempt::Refused => false,
        Attempt::Failed { loose } => {
            if let Some(note) = loose {
                research_items::put(game.host, player, None, &note);
            }
            false
        }
        Attempt::NotRecorded => {
            tell(game.host, player, NOT_RECORDED);
            false
        }
        Attempt::Learnt { slot, note, item } => {
            if !research_items::put(game.host, player, slot, &note) {
                return false;
            }
            tell(game.host, player, LEARNT);
            item
        }
    }
}

fn tell(host: &mut dyn ServerHost, player: PlayerRef, message: &str) {
    if let Err(error) = player.tell(host, Text::literal(message)) {
        log::error!("a player was not told of a crucible's findings: {error:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::research::entry::Metal;
    use tc::research::research_list;

    const SURE: u32 = 1000;

    fn setup() -> (ResearchList, Known) {
        let list = research_list(&Metal::ALL);
        let mut known = Known::default();
        known.unlock_auto(&list);
        (list, known)
    }

    fn no_notes() -> Option<(Option<u32>, Note)> {
        panic!("notes were asked for")
    }

    #[test]
    fn finished_research_gives_the_item_without_notes_at_any_chance() {
        let (list, mut known) = setup();
        known.complete("NITOR");
        let mut rng = XorShift64::new(1);
        let done = attempt(&list, &known, "NITOR", 0, no_notes, &mut rng);
        assert_eq!(done, Attempt::Known);
    }

    #[test]
    fn missing_requirements_cost_no_paper() {
        let (list, known) = setup();
        let mut rng = XorShift64::new(1);
        let done = attempt(&list, &known, "THAUMIUM", SURE, no_notes, &mut rng);
        assert_eq!(done, Attempt::Refused);
    }

    #[test]
    fn without_notes_nothing_is_made() {
        let (list, known) = setup();
        let mut rng = XorShift64::new(1);
        let done = attempt(&list, &known, "TALLOW", SURE, || None, &mut rng);
        assert_eq!(done, Attempt::NotRecorded);
    }

    #[test]
    fn notes_without_a_slot_are_progressed_and_never_lost() {
        let (list, known) = setup();
        let new = || Note::new(&list, "TALLOW").unwrap();
        let mut rng = XorShift64::new(1);
        let mut try_at = |chance, slot| {
            let notes = || Some((slot, new()));
            attempt(&list, &known, "TALLOW", chance, notes, &mut rng)
        };
        let done = try_at(SURE, None);
        let Attempt::Learnt { slot, note, .. } = done else {
            panic!("{done:?}");
        };
        assert_eq!(slot, None);
        assert!(note.total_progress(&list) > 0.0);

        let loose = Some(new());
        assert_eq!(try_at(0, None), Attempt::Failed { loose });
        assert_eq!(try_at(0, Some(3)), Attempt::Failed { loose: None });
    }

    #[test]
    fn repeated_crafts_finish_the_notes_and_the_last_always_gives_the_item() {
        let (list, known) = setup();
        for seed in 1..50 {
            let mut rng = XorShift64::new(seed);
            let mut note = Note::new(&list, "TALLOW").unwrap();
            while !note.is_finished(&list) {
                let before = note.total_progress(&list);
                let notes = || Some((Some(4), note.clone()));
                let done = attempt(&list, &known, "TALLOW", SURE, notes, &mut rng);
                let Attempt::Learnt {
                    slot,
                    note: new,
                    item,
                } = done
                else {
                    panic!("{done:?}");
                };
                assert_eq!(slot, Some(4));
                assert!(new.total_progress(&list) > before);
                assert!(item || !new.is_finished(&list));
                note = new;
            }
        }
    }

    #[test]
    fn the_item_comes_as_often_as_the_notes_are_complete() {
        let (list, known) = setup();
        let mut rng = XorShift64::new(9);
        let (mut expected, mut items) = (0.0, 0.0);
        for _ in 0..4000 {
            let notes = || Some((Some(0), Note::new(&list, "TALLOW").unwrap()));
            let done = attempt(&list, &known, "TALLOW", SURE, notes, &mut rng);
            let Attempt::Learnt { note, item, .. } = done else {
                panic!("{done:?}");
            };
            expected += note.total_progress(&list);
            items += if item { 1.0 } else { 0.0 };
        }
        assert!(expected > 100.0);
        assert!(
            (items - expected).abs() < expected * 0.15,
            "{items} of {expected}"
        );
    }
}
