//! The soul forge: makes the shards and the corrupted materials.
//!
//! [`Forge::tick`] is one tick of the original's `TESoulForge`. The recipe of what lies in the
//! input is handed in, so nothing here knows an item but the fuel.

use rekkit_core::hooks::ModBlockEntity;
use rekkit_core::inventory::{Inventory, ItemStack};

/// The three slots, in the order of the screen and of the save.
pub const INPUT: usize = 0;
pub const FUEL: usize = 1;
pub const OUTPUT: usize = 2;
pub const SLOTS: usize = 3;

/// The only thing the forge burns, and how many ticks one lasts.
pub const FUEL_ITEM: &str = "oxidized_shards:corrupted_essence";
pub const FUEL_TICKS: u32 = 1600;

/// The most the forge holds in a slot, whatever the item allows.
const SLOT_LIMIT: u32 = 64;

/// Height of the full flame and width of the full arrow, in pixels.
pub const FLAME_HEIGHT: u32 = 14;
pub const ARROW_WIDTH: u32 = 24;

/// What one item of the input becomes, and in how many ticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Smelt {
    /// The output with its count.
    pub output: ItemStack,
    pub ticks: u32,
}

/// What a tick changed that others must hear of.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Changed {
    /// A slot's content.
    pub slots: bool,
    /// Whether the forge is lit: [`Forge::is_lit`] says which way.
    pub lit: bool,
}

/// A soul forge's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forge {
    pub inventory: Inventory,
    /// Ticks of fuel left.
    pub fuel: u32,
    /// Ticks the last essence gave.
    pub fuel_total: u32,
    /// Ticks the input has been smelted.
    pub progress: u32,
    /// Ticks the input needs, 0 without a recipe.
    pub input_time: u32,
    /// Whether the fuel ended in the last tick as it finished a smelt: the front is lit still.
    /// Not saved, as the next tick settles it.
    afterglow: bool,
}

impl Default for Forge {
    fn default() -> Self {
        Self {
            inventory: Inventory::new(SLOTS),
            fuel: 0,
            fuel_total: 0,
            progress: 0,
            input_time: 0,
            afterglow: false,
        }
    }
}

impl Forge {
    /// Whether the front is lit: while there is fuel, and in the tick that ends it by finishing a
    /// smelt. The next tick lights new fuel or goes dark.
    pub fn is_lit(&self) -> bool {
        self.fuel > 0 || self.afterglow
    }

    /// One tick. `recipe` is that of the item now in the input slot, `None` if it has none.
    pub fn tick(&mut self, recipe: Option<&Smelt>) -> Changed {
        let was_lit = self.is_lit();
        self.afterglow = false;
        let slots = self.step(recipe);
        Changed {
            slots,
            lit: self.is_lit() != was_lit,
        }
    }

    /// The tick's steps in the original's order; true if a slot changed.
    fn step(&mut self, recipe: Option<&Smelt>) -> bool {
        let burning = self.fuel > 0;
        let recipe = recipe.filter(|_| self.inventory.slots[INPUT].is_some());
        self.input_time = recipe.map_or(0, |r| r.ticks);
        self.fuel = self.fuel.saturating_sub(1);

        // The port's one change: the original only gave up progress without an input, so more
        // than a swapped input's time never finished.
        if self.progress > self.input_time {
            self.progress = 0;
        }
        let Some(recipe) = recipe.filter(|r| r.ticks > 0 && self.has_room(&r.output)) else {
            self.progress = 0;
            return false;
        };

        if burning {
            self.progress = (self.progress + 1).min(self.input_time);
            if self.progress == self.input_time {
                // Fuel that ends in this tick is only replaced in the next.
                self.finish(&recipe.output);
                self.afterglow = self.fuel == 0;
                return true;
            }
        }
        if self.fuel > 0 {
            return false;
        }
        let lit = self.light();
        if !lit {
            self.progress = 0;
        }
        lit
    }

    /// Whether the output slot takes all of `made`.
    fn has_room(&self, made: &ItemStack) -> bool {
        match &self.inventory.slots[OUTPUT] {
            None => true,
            Some(held) => {
                held.can_merge(made)
                    && held.count + made.count <= held.max_stack_size.min(SLOT_LIMIT)
            }
        }
    }

    fn finish(&mut self, made: &ItemStack) {
        self.progress = 0;
        self.inventory.extract_from_slots(1, &[INPUT]);
        self.inventory.insert_into_slots(made.clone(), &[OUTPUT]);
    }

    /// Burns one essence; false if there is none.
    fn light(&mut self) -> bool {
        let essence = self.inventory.slots[FUEL]
            .as_ref()
            .is_some_and(|s| s.item_id == FUEL_ITEM);
        if essence {
            self.inventory.extract_from_slots(1, &[FUEL]);
            self.fuel = FUEL_TICKS;
        }
        self.fuel_total = self.fuel;
        essence
    }

    /// Height of the flame on the screen, grown up from its bottom edge; 0 when out.
    pub fn flame_height(&self) -> u32 {
        if self.fuel == 0 {
            return 0;
        }
        let total = if self.fuel_total == 0 {
            FUEL_TICKS
        } else {
            self.fuel_total
        };
        (self.fuel.min(total) * 12 / total + 2).min(FLAME_HEIGHT)
    }

    /// Width of the arrow on the screen, grown to the right; 0 when the fuel is out.
    pub fn arrow_width(&self) -> u32 {
        if self.fuel == 0 {
            return 0;
        }
        let time = self.input_time.max(1);
        (self.progress.min(time) * ARROW_WIDTH / time + 1).min(ARROW_WIDTH)
    }

    /// Writes the slots and the four counters, under the original's names.
    pub fn save(&self, to: &mut ModBlockEntity) {
        to.items = self.inventory.slots.clone();
        for (name, value) in [
            ("burnTime", self.fuel),
            ("cookTime", self.progress),
            ("currentItemBurnTime", self.fuel_total),
            ("itemCookTime", self.input_time),
        ] {
            to.nbt.insert(name.to_string(), value.to_string());
        }
    }

    /// Reads what [`Forge::save`] wrote; what is missing or unreadable is empty or 0.
    pub fn load(from: &ModBlockEntity) -> Self {
        let number = |name: &str| {
            from.nbt
                .get(name)
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0)
        };
        let mut slots = from.items.clone();
        slots.resize(SLOTS, None);
        let input_time = number("itemCookTime");
        Self {
            inventory: Inventory { slots },
            fuel: number("burnTime").min(FUEL_TICKS),
            fuel_total: number("currentItemBurnTime").min(FUEL_TICKS),
            progress: number("cookTime").min(input_time),
            input_time,
            afterglow: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORE: &str = "minecraft:iron_ore";
    const DIAMOND: &str = "minecraft:diamond";
    const FRAGMENT: &str = "oxidized_shards:corrupted_fragment";
    const SHARD: &str = "oxidized_shards:soul_shard";

    fn recipe(item: &str) -> Option<Smelt> {
        let (output, ticks) = match item {
            ORE => (FRAGMENT, 200),
            DIAMOND => (SHARD, 12800),
            _ => return None,
        };
        Some(Smelt {
            output: ItemStack::new(output, 3),
            ticks,
        })
    }

    fn forge(input: (&str, u32), fuel: (&str, u32)) -> Forge {
        let mut f = Forge::default();
        put(&mut f, INPUT, input);
        put(&mut f, FUEL, fuel);
        f
    }

    fn put(f: &mut Forge, slot: usize, (item, count): (&str, u32)) {
        f.inventory.slots[slot] = (count > 0).then(|| ItemStack::new(item, count));
    }

    fn count(f: &Forge, slot: usize) -> u32 {
        f.inventory.slots[slot].as_ref().map_or(0, |s| s.count)
    }

    fn tick(f: &mut Forge) -> Changed {
        let smelt = f.inventory.slots[INPUT]
            .as_ref()
            .and_then(|s| recipe(&s.item_id));
        f.tick(smelt.as_ref())
    }

    fn run(f: &mut Forge, ticks: u32) {
        for _ in 0..ticks {
            tick(f);
        }
    }

    #[test]
    fn the_lighting_tick_cooks_nothing() {
        let mut f = forge((ORE, 1), (FUEL_ITEM, 1));
        let both = Changed {
            slots: true,
            lit: true,
        };
        assert_eq!(tick(&mut f), both);
        assert_eq!((f.fuel, f.progress, count(&f, FUEL)), (1600, 0, 0));
        assert_eq!(tick(&mut f), Changed::default());
        assert_eq!((f.fuel, f.progress), (1599, 1));
        run(&mut f, 198);
        assert_eq!((count(&f, INPUT), count(&f, OUTPUT)), (1, 0));
        let slots = Changed {
            slots: true,
            lit: false,
        };
        assert_eq!(tick(&mut f), slots);
        assert_eq!((count(&f, INPUT), count(&f, OUTPUT)), (0, 3));
    }

    #[test]
    fn one_essence_smelts_eight_ore_and_the_ninth_waits() {
        let mut f = forge((ORE, 9), (FUEL_ITEM, 1));
        run(&mut f, 1600);
        assert_eq!(count(&f, OUTPUT), 21);
        let last = tick(&mut f);
        assert_eq!((count(&f, OUTPUT), count(&f, INPUT)), (24, 1));
        // The front goes dark a tick after the fuel ends.
        assert!(last.slots && !last.lit && f.is_lit());
        assert_eq!((f.fuel, f.flame_height()), (0, 0));
        assert!(tick(&mut f).lit && !f.is_lit());
        run(&mut f, 500);
        assert_eq!((count(&f, OUTPUT), count(&f, INPUT)), (24, 1));
    }

    #[test]
    fn finishing_and_relighting_never_share_a_tick() {
        let mut f = forge((ORE, 9), (FUEL_ITEM, 2));
        run(&mut f, 1601);
        assert_eq!((f.fuel, count(&f, FUEL)), (0, 1));
        assert!(f.is_lit());
        assert!(!tick(&mut f).lit, "the front never went dark");
        assert_eq!((f.fuel, f.progress, count(&f, FUEL)), (1600, 0, 0));
        run(&mut f, 200);
        assert_eq!(count(&f, OUTPUT), 27);
    }

    #[test]
    fn a_diamond_takes_exactly_eight_essence() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 8));
        run(&mut f, 12800);
        assert_eq!((count(&f, OUTPUT), count(&f, FUEL)), (0, 0));
        tick(&mut f);
        assert_eq!((count(&f, INPUT), count(&f, OUTPUT)), (0, 3));
        assert!(f.is_lit());
        tick(&mut f);
        assert!(!f.is_lit());
    }

    #[test]
    fn a_diamond_on_seven_essence_is_not_made() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 7));
        run(&mut f, 11200);
        assert_eq!((f.progress, f.fuel), (11199, 1));
        run(&mut f, 1);
        assert_eq!((f.progress, f.fuel), (0, 0));
        run(&mut f, 3000);
        assert_eq!((count(&f, INPUT), count(&f, OUTPUT)), (1, 0));
    }

    #[test]
    fn nothing_is_lit_without_essence_input_recipe_or_room() {
        let mut coal = forge((ORE, 1), ("minecraft:coal", 1));
        let mut empty = forge((ORE, 0), (FUEL_ITEM, 1));
        let mut wrong = forge(("minecraft:sand", 1), (FUEL_ITEM, 1));
        let mut full = forge((ORE, 1), (FUEL_ITEM, 1));
        put(&mut full, OUTPUT, (FRAGMENT, 62));
        let mut other = forge((ORE, 1), (FUEL_ITEM, 1));
        put(&mut other, OUTPUT, ("minecraft:stick", 1));
        for f in [&mut coal, &mut empty, &mut wrong, &mut full, &mut other] {
            let before = f.inventory.clone();
            for _ in 0..300 {
                assert_eq!(tick(f), Changed::default());
            }
            assert_eq!(f.inventory, before);
            assert!(!f.is_lit());
        }
    }

    #[test]
    fn an_empty_input_ignores_the_recipe_handed_in() {
        let mut f = forge((ORE, 0), (FUEL_ITEM, 1));
        assert_eq!(f.tick(recipe(ORE).as_ref()), Changed::default());
    }

    #[test]
    fn an_input_taken_out_loses_the_progress_and_the_fuel_burns_on() {
        let mut f = forge((ORE, 1), (FUEL_ITEM, 2));
        run(&mut f, 151);
        put(&mut f, INPUT, (ORE, 0));
        tick(&mut f);
        assert_eq!((f.progress, f.fuel), (0, 1449));
        run(&mut f, 1448);
        assert_eq!(f.fuel, 1);
        assert!(tick(&mut f).lit);
        run(&mut f, 100);
        assert_eq!((f.fuel, count(&f, FUEL)), (0, 1));
    }

    #[test]
    fn a_blocked_output_resets_the_progress_until_there_is_room() {
        for blocker in [("minecraft:stick", 1), (FRAGMENT, 64), (FRAGMENT, 62)] {
            let mut f = forge((ORE, 1), (FUEL_ITEM, 1));
            run(&mut f, 101);
            put(&mut f, OUTPUT, blocker);
            run(&mut f, 50);
            assert_eq!((f.progress, f.fuel), (0, 1450));
            put(&mut f, OUTPUT, (FRAGMENT, 61));
            run(&mut f, 199);
            assert_eq!(count(&f, OUTPUT), 61);
            tick(&mut f);
            assert_eq!(count(&f, OUTPUT), 64);
        }
    }

    #[test]
    fn fuel_running_out_resets_the_progress_and_keeps_the_input() {
        let mut f = forge((ORE, 1), (FUEL_ITEM, 0));
        f.fuel = 100;
        run(&mut f, 99);
        assert_eq!(f.progress, 99);
        assert!(tick(&mut f).lit);
        assert_eq!((f.progress, count(&f, INPUT)), (0, 1));
    }

    #[test]
    fn a_swapped_input_keeps_progress_that_fits_its_time() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 1));
        run(&mut f, 101);
        put(&mut f, INPUT, (ORE, 1));
        run(&mut f, 99);
        assert_eq!(count(&f, OUTPUT), 0);
        tick(&mut f);
        assert_eq!(count(&f, OUTPUT), 3);
    }

    #[test]
    fn a_swapped_input_starts_over_past_its_time() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 1));
        run(&mut f, 501);
        put(&mut f, INPUT, (ORE, 1));
        run(&mut f, 199);
        assert_eq!(count(&f, OUTPUT), 0);
        tick(&mut f);
        assert_eq!(count(&f, OUTPUT), 3);
    }

    #[test]
    fn an_input_swapped_at_exactly_its_time_is_done_at_once_only_with_room() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 1));
        run(&mut f, 201);
        put(&mut f, INPUT, (ORE, 1));
        let mut blocked = f.clone();
        tick(&mut f);
        assert_eq!(count(&f, OUTPUT), 3);
        put(&mut blocked, OUTPUT, (SHARD, 1));
        tick(&mut blocked);
        assert_eq!((blocked.progress, count(&blocked, OUTPUT)), (0, 1));
    }

    #[test]
    fn the_gauges_follow_fuel_and_progress() {
        let mut f = forge((ORE, 8), (FUEL_ITEM, 1));
        assert_eq!((f.flame_height(), f.arrow_width()), (0, 0));
        tick(&mut f);
        assert_eq!((f.flame_height(), f.arrow_width()), (14, 1));
        run(&mut f, 100);
        assert_eq!(f.arrow_width(), 13);
        run(&mut f, 99);
        assert_eq!(f.arrow_width(), 24);
        run(&mut f, 601);
        assert_eq!(f.flame_height(), 8);
        run(&mut f, 800);
        assert_eq!((f.flame_height(), f.arrow_width()), (0, 0));
    }

    #[test]
    fn a_saved_forge_goes_on_where_it_was() {
        let mut f = forge((DIAMOND, 1), (FUEL_ITEM, 8));
        run(&mut f, 10001);
        let mut saved = ModBlockEntity::default();
        f.save(&mut saved);
        assert_eq!(saved.nbt["cookTime"], "10000");
        let mut back = Forge::load(&saved);
        assert_eq!(back, f);
        run(&mut back, 2800);
        assert_eq!(count(&back, OUTPUT), 3);
        assert_eq!(Forge::load(&ModBlockEntity::default()), Forge::default());
    }
}
